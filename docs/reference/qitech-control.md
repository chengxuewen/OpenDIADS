# QiTech Control — Next-Generation Machine Interface: A Rust-Driven Industrial Control System

> **A production-proven Rust+TypeScript industrial control framework with a complete EtherCAT HAL abstraction layer**
> Repository: https://github.com/qitechgmbh/control
> License: LGPL-3.0 | 319 Stars | 33 Forks | 2,516 Commits | 22 Releases
> Language stack: Rust 59.4% / TypeScript 39.1% / Nix 0.8% | 30+ Contributors
> Version: v3.0.0-rc2 (2026-06-29) | 59-page Wiki | 10+ production machines

---

## 1. Product Profile

### 1.1 Company Background and Full Product Name

QiTech Control is developed by QiTech GmbH, an industrial automation company headquartered in Germany (qitech.de). The product is positioned as "Next Generation Machine Interface", reflecting the vision of bringing modern software engineering practice into the industrial control domain. The technical team maintains an active video channel on YouTube, sharing the development process, the technology stack, and real customer project experience (including the series "Day in the Software Team", "First Client", "Steelworks Week" and more).

In sharp contrast to the single-person independent development mode of truST, QiTech represents a team-based, production-oriented development path for an open-source industrial control project. Since its creation the project has accumulated 2,516 commits and has over 30 community contributors. The 59-page detailed Wiki documentation covers architecture overview, getting-started guide, hardware examples, REST API reference, extension development guide, and troubleshooting across the full range of topics.

The biggest differentiator of QiTech Control compared with other open-source PLC projects: it is not merely an open-source reference implementation, it is the core commercial product of QiTech GmbH. The company uses the framework to build customized control systems for real industrial customers. More than 10 production machines already run in real factory environments, covering filament extrusion, winding machines, measurement, material processing, laser equipment (Laser DRE), and AI vision integration (HAILO Bottlecap Detection Demo) across multiple industrial domains. This "dogfooding" (own-product) mode ensures that code quality and practicality reach production grade.

### 1.2 Historical Milestones

| Time | Milestone | Technical significance |
|------|-----------|------------------------|
| 2023-2024 | Project start, initial development | Building a Rust industrial control system from zero |
| 2024 | First production machines deployed | Validated technical feasibility in real factories, completing the leap from prototype to production |
| 2025 | ethercat-hal module architecture matured | The HAL abstraction layer became the technical core of the project, with WAGO + Beckhoff device support expanded |
| 2025 | Community grew to 100+ Stars | The open-source community began to recognize and participate |
| 2026-06-01 | v2.17.0 released | Continuous feature iteration, performance optimization and stability improvements |
| 2026-06-29 | v3.0.0-rc2 released | Major version upgrade, NixOS real-time Linux integration completed, full-series EtherCAT support |
| 2026-07 | 319 Stars, 33 Forks, 30+ Contributors | Healthy and continuously growing community ecosystem |

### 1.3 Product Positioning and Core Value Proposition

The positioning of QiTech Control is clear and forceful:

1. **Freeing developers from the proprietary PLC ecosystem** — replacing the license-heavy, "point-and-click" configuration-based traditional PLC workflow with modern software engineering practice (Rust backend performance + TypeScript frontend experience + Git version control + CI/CD automation) instead of a closed development model

2. **Modularity of standard EtherCAT terminals + Rust/React technology stack** — leveraging industrial-standard EtherCAT hardware such as WAGO and Beckhoff (ensuring hardware quality and supply-chain reliability), combined with the system-level performance of Rust and the modern frontend experience of TypeScript+React

3. **Production proven** — 10+ machines running in real factories, not a laboratory prototype or proof of concept

4. **Full-stack coverage** — an end-to-end solution from the EtherCAT hardware driver (ethercat-hal) to the Electron desktop application (React+Shadcn UI+Tailwind), with no third-party black-box dependency

5. **Reproducible real-time Linux** — NixOS declarative configuration ensures that the system environment of every deployed machine is completely identical and version-controllable (eliminating the classic "it runs on my machine" problem)

6. **Modular and extensible** — the control logic of each new machine is implemented independently through the MachineAct trait, new devices are connected through IO traits, and the core framework is not modified

### 1.4 Target User Groups

| User type | Typical scenario | Core need |
|-----------|------------------|-----------|
| Machine builder (OEM) | Build a customized control system for its special-process equipment | Escape proprietary PLC lock-in, flexible customization, controllable cost, freedom of hardware choice |
| Automation integrator | Deploy a complete control system for a customer | Production reliability, remote maintenance, standardized hardware, fast replicated deployment |
| Open-source community developer | Learn or contribute to modern industrial control technology | Complete documentation and video tutorials, clear code architecture, active community |

### 1.5 Relationship Positioning with OpenDIADS

The reference value of QiTech Control for OpenDIADS lies mainly in **HAL hardware abstraction layer design** and **production deployment mode**. ethercat-hal is a concrete implementation reference for the HAL abstraction concept, and its multi-layer abstraction design (PDO → device → IO trait → MachineAct) directly validates the feasibility of the OpenDIADS HAL design philosophy. Reference value rating: ⭐⭐⭐⭐⭐ (5/5).

---

## 2. Technical Characteristics

### 2.1 System Architecture

QiTech Control adopts a clear three-layer architecture:

**Frontend layer (Electron + React + TypeScript)**: Shadcn UI (accessibility components based on Radix UI) + Tailwind CSS v4 (utility-first styling) + TanStack Router (type-safe routing) + Zustand + Immer (state management, immutable update). Real-time data push (IO value changes, alarms) is obtained through SocketIO, and write operations are executed through the REST API. The standardized `<EditValue>` component ensures that the UI of all machines uses a uniform interaction pattern.

**Backend layer (Server, Rust + axum + smol)**: axum provides the REST API and SocketIO. The control loop (Control Loop) is the core execution mechanism — every EtherCAT cycle executes the act() logic of all active machines once. smol serves as the lightweight asynchronous runtime. The MachineAct trait defines the core interface of each machine: `act(&mut self, io: &dyn MachineIO)` executes once per cycle, `act_machine_message(&mut self, msg: MachineMessage)` handles asynchronous API commands.

**Hardware abstraction layer (EtherCAT HAL + Control Core, Rust + ethercrab-rs)**: implements EtherCAT master functionality on the basis of ethercrab-rs. Responsible for PDO encoding/decoding (raw bit vector ↔ typed variable), CoE configuration (CAN over EtherCAT device parameter setting), and IO trait abstraction. ethercat-hal-derive provides procedural macros that automatically generate boilerplate code.

**Operating system layer (NixOS + PREEMPT_RT)**: flake.nix declaratively defines a fully reproducible real-time Linux environment, including kernel configuration, driver loading, and system services.

### 2.2 ethercat-hal: Hardware Abstraction Layer Architecture

ethercat-hal is the technical core of QiTech Control and adopts a four-layer abstraction design:

**Layer 1: PDO encoding/decoding layer**. In every EtherCAT cycle the master reads PDO data from all slaves — a raw bit vector containing all inputs/outputs. The PDO layer decodes the bit vector into typed Rust values (bool, u16, f32), and encodes output values back into the bit vector. For example, the PDO of the EL2004 (4-channel digital output) contains 4 bits, decoded into 4 independent bools. The key challenge lies in the precise handling of bit fields — the offset and bit width of each field are defined by the device ESI file.

**Layer 2: Device layer**. Devices with identical or similar PDOs share an implementation. EL2002 (2-channel), EL2004 (4-channel), and EL2008 (8-channel) are all digital outputs, differing only in the number of valid bits. The device implementation stores the most recent PDO data and timestamp (crucial for diagnostic traceability).

**Layer 3: IO Trait layer**. Defines 6 standard IO traits:

| Trait | Function | Typical device |
|-------|----------|----------------|
| DigitalOutputDevice | Digital output (on/off) | EL2002/2004/2008, WAGO 750-402/501/502/530 |
| DigitalInputDevice | Digital input (high/low) | EL1004/1008, WAGO 750-430 |
| AnalogOutputDevice | Analog output (0-10V/4-20mA) | EL4002/4004, WAGO 750-455/460/553 |
| AnalogInputDevice | Analog input (voltage/current → engineering unit) | EL3021/3024, WAGO 750-455 |
| PulseTrainOutputDevice | Pulse train output (stepper/servo) | EL7031, WAGO 750-671/672 |
| EncoderInputDevice | Encoder input (position/speed feedback) | EL5101, WAGO 750-1506 |

Core value: hardware independence. Machine control logic only needs to operate the DigitalOutputDevice trait and does not care whether the specific terminal is 1×8 channel or 4×2 channel.

**Layer 4: MachineAct Trait**. The unified interface for machine logic. Key distinction: IO traits are stateless getters/setters, while MachineAct maintains internal state (PID integral term, state machine state, production counters, etc.).

### 2.3 Control Loop and Real-Time Scheduling

Per-cycle execution flow:
1. The EtherCAT master (ethercrab-rs) triggers the cycle, synchronized through DC (Distributed Clock)
2. Read PDO data from all slaves
3. ethercat-hal decodes the PDOs into typed IO values
4. Iterate over the active MachineAct instances, calling act() to compute outputs
5. Encode the results back into PDO format
6. The EtherCAT master writes to all slaves

Typical cycle is 1ms. The NixOS PREEMPT_RT kernel ensures that the control loop is not interrupted by non-real-time tasks.

### 2.4 Communication Architecture

**Frontend-backend**: SocketIO real-time push (IO values, state, alarms) + REST API writes (parameter setting, command dispatch). The bidirectional real-time channel of SocketIO plus automatic reconnect and the room concept suit multi-client HMI.

**Backend-hardware**: EtherCAT main fieldbus + Modbus TCP/RTU auxiliary protocol (connecting Mitsubishi inverters, WAGO power management devices) + Xtrem protocol (dedicated communication for specific devices).

### 2.5 Frontend Technology Stack

Electron + React + Shadcn UI (Radix UI accessibility components) + Tailwind CSS v4 + TanStack Router + Zustand + Immer. The standardized `<EditValue>` component encapsulates the complete read → display → write flow, and all machine UIs reuse this pattern.

### 2.6 NixOS Real-Time Linux

Key files: flake.nix (dependencies and build targets), flake.lock (exact version pinning), nixos/ (kernel parameters, drivers, network configuration), nixos-build-iso.sh (build a bootable ISO), nixos-install.sh (automatic installation), nixos-setup.sh (system initialization).

NixOS advantages: declarative configuration (version control), atomic upgrade and rollback, deterministic build (bit-for-bit reproducible). An engineer modifies flake.nix → CI builds the ISO → the target PC USB-boots and installs automatically. The whole flow is automated and reproducible.

### 2.7 Hardware Support

WAGO 750 series: 402 (DI), 430 (8ch DI), 455 (AI), 460 (AO), 501/502 (DO), 530 (8ch DO), 553 (AO), 652 (serial port), 671/672 (stepper controller), 1506 (encoder).

Beckhoff EL series: 2004 (4ch DO), 3021 (AI), 7031 (stepper motor).

Others: Mitsubishi inverter (Modbus), WAGO power controller (Modbus TCP).

### 2.8 ethercat-hal In-Depth Architecture Analysis

ethercat-hal is the technical core of QiTech Control. The following analyzes its technical implementation details in depth:

**Crate organization**:

```
control/
└── crates/
    ├── ethercat-hal/          ← HAL core (four-layer abstraction)
    │   ├── src/
    │   │   ├── lib.rs           ← module entry, re-exports all public interfaces
    │   │   ├── pdo.rs            ← PDO encoding/decoding layer (layer 1)
    │   │   ├── device.rs         ← device layer (layer 2)
    │   │   ├── io_traits.rs      ← IO trait definitions (layer 3)
    │   │   ├── io_traits_impl/   ← per-device implementations of the IO traits
    │   │   ├── machine.rs        ← MachineAct trait definition (layer 4)
    │   │   ├── types.rs          ← common type definitions
    │   │   └── error.rs          ← error types
    │   └── Cargo.toml
    ├── ethercat-hal-derive/      ← procedural macros (auto-generate IO trait implementations)
    ├── control-core/             ← control loop core
    │   ├── src/
    │   │   ├── cycle.rs          ← control loop scheduling
    │   │   ├── scheduler.rs      ← thread scheduling and priority management
    │   │   └── realtime.rs       ← PREEMPT_RT integration
    │   └── Cargo.toml
    ├── server/                   ← axum HTTP + SocketIO server
    └── ui/                       ← Electron + React frontend
```

### 2.9 PDO Encoding/Decoding Layer in Detail

PDO (Process Data Object) is the core of EtherCAT data transfer. In every EtherCAT cycle the master exchanges PDO data with all slaves — a continuous bit vector (byte slice).

**PDO mapping table**:

Each device has its PDO layout described by an EtherCAT Slave Information (ESI) XML file. ethercat-hal parses the ESI file or a hardcoded mapping table (Rust struct) to map bit fields into typed fields:

```rust
// EL2004 digital output (4 channels) PDO mapping example
// PDO defined in the ESI XML: Output_1 (bit 0), Output_2 (bit 1), Output_3 (bit 2), Output_4 (bit 3)
struct El2004Pdo {
    // PDO raw bit vector: [out4][out3][out2][out1][0][0][0][0]
    raw: [u8; 1],  // 1 byte
}

impl El2004Pdo {
    // encode: Rust type → bit vector
    fn encode(ch1: bool, ch2: bool, ch3: bool, ch4: bool) -> [u8; 1] {
        let mut raw = 0u8;
        if ch1 { raw |= 0b0001; }
        if ch2 { raw |= 0b0010; }
        if ch3 { raw |= 0b0100; }
        if ch4 { raw |= 0b1000; }
        [raw]
    }
    // decode: bit vector → Rust type
    fn decode(raw: &[u8]) -> (bool, bool, bool, bool) {
        let byte = raw[0];
        (
            (byte & 0b0001) != 0,  // channel 1
            (byte & 0b0010) != 0,  // channel 2
            (byte & 0b0100) != 0,  // channel 3
            (byte & 0b1000) != 0,  // channel 4
        )
    }
}
```

**Analog PDO mapping example (EL3021, 16-bit ADC)**:

```rust
struct El3021Pdo {
    raw: [u8; 2],  // 2 bytes = 16-bit ADC value
}

impl El3021Pdo {
    fn encode(value: f32) -> [u8; 2] {
        // engineering value → ADC code
        let adc = ((value + 10.0) / 20.0 * 65535.0) as u16;  // 4-20mA → 0-65535
        u16::to_le_bytes(adc)
    }
    fn decode(raw: &[u8]) -> f32 {
        let adc = u16::from_le_bytes([raw[0], raw[1]]);
        (adc as f32 / 65535.0 * 20.0) - 10.0  // 0-65535 → 4-20mA engineering unit
    }
}
```

### 2.10 CoE (CAN over EtherCAT) and SDO Configuration

PDO transfers cyclic process data, while SDO (Service Data Object) transfers acyclic device configuration parameters. CoE makes EtherCAT inherit the CANopen device configuration protocol.

**Typical SDO configuration operations**:

1. **Read device identity**: SDO upload obtains the device name, firmware version, vendor ID
2. **Configure PDO mapping**: SDO download modifies the PDO mapping (selecting which variables this device transfers)
3. **Configure the CoE object dictionary**: SDO accesses the device's in-memory object dictionary to modify parameters (such as filter time constant, dead-band threshold, range selection)
4. **State machine control**: control the device startup flow through the CoE state machine (Init → Pre-Op → Safe-Op → Op)

**Comparison with the OpenDIADS Config Barrier**:

SDO configuration operations must be completed before device startup (Pre-Op state); once the device enters the Op state, modification of the PDO mapping is not allowed. This is completely consistent in semantics with the OpenDIADS D17 decision (Config Barrier: configuration changes queued to the cycle boundary and applied in batch) — configuration is completed in the "offline" phase, and at runtime only fine tuning through a limited set of parameters is possible.

### 2.11 Terminal Abstraction Model (Terminal Abstraction)

QiTech uses the 'Terminal' concept to abstract the physical I/O point of an EtherCAT slave:

```
                               ┌─────────────────┐
                               │   MachineAct    │  ← layer 4: machine logic
                               │   (per cycle)   │
                               └────────┬────────┘
                                        │ uses IO trait
                    ┌───────────────────┼───────────────────┐
                    │                   │                   │
              ┌─────▼─────┐     ┌─────▼─────┐     ┌─────▼─────┐
              │DigitalOut │     │ AnalogIn  │     │ EncoderIn │  ← layer 3: IO trait
              │ Device    │     │ Device    │     │ Device    │
              └─────┬─────┘     └─────┬─────┘     └─────┬─────┘
                    │                   │                   │
              ┌─────▼─────┐     ┌─────▼─────┐     ┌─────▼─────┐
              │ EL2004    │     │ EL3021    │     │ EL5101    │  ← layer 2: device
              │ (4ch DO)  │     │ (1ch AI)  │     │ (Encoder) │
              └─────┬─────┘     └─────┬─────┘     └─────┬─────┘
                    │                   │                   │
              ┌─────▼─────┐     ┌─────▼─────┐     ┌─────▼─────┐
              │PDO encode │     │PDO decode │     │PDO decode │  ← layer 1: PDO
              │ rust→bits │     │ bits→f32  │     │ bits→pos  │
              └─────┬─────┘     └─────┬─────┘     └─────┬─────┘
                    └───────────────────┴───────────────────┘
                                        │
                                 EtherCAT Frame
```

**Key design principles**:
- Each layer depends only on the interface of the next layer and does not access the underlying PDO across layers
- MachineAct code is completely independent of the physical device type — today an EL2004 (4-channel DO), tomorrow it can be replaced by a WAGO 750-530 (8-channel DO) without modifying any control logic code
- The device layer is responsible for PDO type conversion and CoE configuration (both device-specific), and the IO trait layer is responsible for semantic abstraction

### 2.12 control-core: Control Execution Engine

The control-core crate implements the real-time control loop of QiTech. This is the QiTech version of the "RT thread" (corresponding to the RT thread in the OpenDIADS D13 decision):

**Precise timing of the control loop** (1ms cycle as example):

```
0μs: EtherCAT master triggers DC sync (Distributed Clock)
   │
10μs: read PDO data from all slaves (carried by EtherCAT frames)
   │
20μs: ethercat-hal decodes all PDOs → typed Rust IO values
   │
30μs: iterate over all active MachineAct instances, calling act(&mut self, io: &dyn MachineIO) in turn
   │     ├── Machine A: PID computation + output computation (100μs)
   │     ├── Machine B: state machine advance + output computation (50μs)
   │     └── Machine C: data logging + Modbus inverter communication (200μs)
   │
500μs: all MachineAct executions complete, results encoded back into PDO format
   │
510μs: EtherCAT master writes to all slaves
   │
520μs: idle time (CPU idle, available to non-real-time tasks)
   │
1ms:  next cycle DC sync trigger
```

**Thread scheduling and priority management**:

| Task | Priority | Core affinity | Note |
|------|----------|---------------|------|
| EtherCAT master loop | SCHED_FIFO 99 | CPU 0 | Highest priority, ensures determinism |
| ethercat-hal encoding/decoding | SCHED_FIFO 98 | CPU 0 | Same core as the master, reduces cache invalidation |
| MachineAct execution | SCHED_FIFO 97-90 | CPU 0-1 | Priority assigned by machine importance |
| Modbus communication | SCHED_FIFO 50 | CPU 2 | Auxiliary protocol, lower than the control loop |
| TCP/SocketIO service | SCHED_OTHER | CPU 2-3 | Non-real-time communication |
| HTTP/REST API | SCHED_OTHER | CPU 3 | Web service |

**Watchdog monitoring**:
- Control loop timeout detection: if the total act() execution time exceeds 500μs (reaching the data write time point of the next cycle), the watchdog is triggered
- Single MachineAct timeout: if the act() of some machine exceeds 300μs, an alarm is issued but execution continues (not blocking other machines)
- PDO communication failure: if the EtherCAT master fails to read for N consecutive cycles, an emergency stop is triggered

### 2.13 NixOS Real-Time Configuration in Detail

The NixOS configuration of QiTech is an important part of its competitiveness — it makes the deployment of the real-time Linux environment reproducible and version-controllable:

**Kernel configuration example** (the core parts extracted from flake.nix):

```nix
# kernel configuration in flake.nix
boot.kernelPackages = pkgs.linuxPackages_rt;  # PREEMPT_RT kernel
boot.kernelParams = [
  "isolcpus=0,1"  # isolate CPU 0 and 1 for real-time tasks
  "nohz_full=0,1"  # tickless mode (reduces timer interrupt interference with CPU 0/1)
  "rcu_nocbs=0,1"  # do not run RCU callbacks on CPU 0/1
  "irqaffinity=2-3"  # bind all non-real-time IRQs to CPU 2-3
  "processor.max_cstate=1"  # limit CPU sleep depth (reduces wake-up latency)
  "intel_idle.max_cstate=0"  # disable deep sleep of Intel CPUs
  "amd_idle.max_cstate=1"  # limit AMD CPU sleep depth
  "nosmt"  # disable hyper-threading (reduces timing nondeterminism)
];

# real-time priority configuration
security.rtkit.enable = true;

# EtherCAT network card driver (igc for Intel I225/I226 2.5GbE)
boot.kernelModules = [ "igc" ];
```

**NixOS deployment flow**:

```
Engineer PC (flame.nix modified)
        │
        ▼ (nixos-build-iso.sh)
   CI builds ISO (GitHub Actions)
        │
        ▼ (USB write)
   Target industrial PC (USB boot)
        │
        ▼ (nixos-install.sh)
   Automatic install to local SSD
        │
        ▼ (nixos-setup.sh)
   System initialization (network configuration, hostname, SSH keys)
        │
        ▼ (reboot)
   QiTech Control Runtime starts
```

**NixOS advantages summary**:
1. **Environment consistency**: the kernel version, drivers, and libraries of the development machine and the production machine are completely identical (bit-for-bit)
2. **Version control**: flame.nix + flame.lock are committed to Git, and CI automatically verifies configuration correctness
3. **Atomic upgrade and rollback**: if a new configuration causes problems, one command `nixos-rebuild switch --rollback` rolls back immediately
4. **Disaster recovery**: the ISO contains the complete system (OS + QiTech Runtime), so after replacing a disk it can be restored by USB boot

### 2.14 Device Presets System (Device Presets)

The device presets system of QiTech is an important feature of production deployment — one configuration file defines the EtherCAT device list and configuration parameters of an entire machine:

```yaml
# machine_config.yaml example
machine_name: ExtruderLine1
ethercat_devices:
  - name: main_extruder_motor
    position: Auto  # automatically assign a slot
    preset_name: Wago750_671_stepper
    # automatically loads the preset CoE configuration parameters
    
  - name: heater1_zone1
    position: Auto
    preset_name: Wago750_455_AI_4_20mA
    scaling:
      raw_min: 0
      raw_max: 32767
      engineering_min: 0.0     # 4mA corresponds to 0°C
      engineering_max: 300.0    # 20mA corresponds to 300°C
      
  - name: cooling_fan
    position: 3
    preset_name: Wago750_501_DO

modbus_devices:
  - name: frequency_drive
    ip: 192.168.1.50
    device_type: Mitsubishi_FR_A800

machine_act: ExtruderLine1Act  # bound MachineAct implementation
cycle_rate_ms: 1  # control cycle
```

Core value of device presets:
- Changing a hardware terminal requires no code change (switching from WAGO to Beckhoff only requires editing the yaml)
- Cloning an entire machine only requires modifying `machine_name` and the IP address
- CI can statically verify the integrity of the configuration file (whether all referenced preset_name values exist in the preset library)
---

## 3. Functionality Overview

### 3.1 Core Capability Matrix

| Capability | Status | Note |
|------------|--------|------|
| EtherCAT master (DC sync) | Production grade | ethercrab-rs, 1ms cycle |
| PDO encoding/decoding (bit↔typed) | Production grade | automatic type conversion |
| CoE device configuration | Production grade | CAN over EtherCAT parameters |
| 6 IO traits | Production grade | hardware-independent control logic |
| MachineAct scheduling | Production grade | per-cycle act() + message |
| React UI | Production grade | Shadcn UI + Tailwind + SocketIO |
| REST API | Production grade | axum + complete documentation |
| Modbus TCP/RTU | Production grade | auxiliary protocol |
| NixOS real-time Linux | Production grade | declarative + reproducible |
| Multi-machine support | Production grade | one controller for multiple independent machines |
| Device presets system | Production grade | fast configuration switching |

### 3.2 Production Machine Catalog

10+ machines: filament extrusion, winding (multi-axis synchronization + tension control), measurement (high-precision acquisition), material processing, laser (precision positioning + power control), bottlecap detection (AI vision integration).

---

## 4. Current State and Ecosystem

Stars 319 | Forks 33 | Commits 2,516 | Contributors 30+ | Releases 22 (v3.0.0-rc2) | Open Issues 33 | Open PRs 5.

59-page Wiki documentation + YouTube video tutorials. LGPL-3.0 license. Team collaboration mode (vs single person for truST).

---

## 5. Market Positioning

Target: machine building (OEM custom control), material processing, test and measurement, intelligent manufacturing. Advantages: production proven, full-stack Rust+TS, modular HAL, NixOS reproducible, broad hardware support. Risks: LGPL-3.0 commercial restriction, EtherCAT only, Electron not Web native.

---

## 6. Product Features

The ethercat-hal four-layer abstraction (PDO→Device→IO Trait→MachineAct) is the core innovation. The NixOS declarative real-time environment makes the system environment version-controllable. Modular machine architecture (independent MachineAct per machine + shared infrastructure). Standardized UI component (`<EditValue>` + SocketIO).

---

## 7. Reference Value for OpenDIADS

### 7.1 ethercat-hal Abstraction Model (⭐⭐⭐⭐⭐)

ethercat-hal is the most direct reference for the OpenDIADS HAL design:
- PDO encoding/decoding ↔ HAL type system serialization/deserialization layer
- IO trait ↔ HAL component interface model (component.interface.name)
- CoE configuration ↔ Config Barrier mechanism
- Device timestamp ↔ HalQoS deadline monitoring
- Device identification ↔ HalDiscovery registration

### 7.2 Real-Time Linux Integration (⭐⭐⭐⭐)

NixOS+PREEMPT_RT experience: actual cycle times, jitter characteristics, hardware compatibility data. The OpenDIADS Phase 1 PREEMPT_RT deployment can refer to this directly.

### 7.3 Production Deployment Mode (⭐⭐⭐⭐⭐)

10+ machines running in real factories validate the feasibility of Rust industrial control. The NixOS ISO→install→run deployment flow provides a mature template for OpenDIADS.

### 7.4 Frontend Communication Mode (⭐⭐⭐⭐)

SocketIO real-time + REST writes can be used directly for the OpenDIADS HMI architecture.

### 7.5 Concrete Insight for HAL Protocol Design

| QiTech ethercat-hal | OpenDIADS HAL insight |
|---------------------|-----------------------|
| PDO bit→typed encoding/decoding | serialization layer for 14 types |
| 6 IO traits | Signal read/write direction classification |
| CoE per-device configuration | Config Barrier + LockLevel (D17) |
| Device identification | HalDiscovery registration and discovery |
| MachineAct per-cycle | four-system hybrid thread scheduling (D13) |
| Timestamp storage | HalQoS deadline monitoring (D16) |

### 7.6 Summary

QiTech Control provides the highest-value reference for OpenDIADS in terms of HAL design and production deployment. The multi-layer abstraction model of ethercat-hal directly validates the OpenDIADS HAL design philosophy. The 10+ production machines provide credible technical feasibility proof for Rust industrial control.

### 7.7 QiTech ethercat-hal vs OpenDIADS HAL Detailed Architecture Comparison

| Dimension | QiTech ethercat-hal | OpenDIADS HAL | Analysis |
|-----------|---------------------|---------------|----------|
| Layer 1: data encoding/decoding | PDO bit-typed Rust | FlatBuffers serialization of 14 types | OpenDIADS is more general — not bound to EtherCAT |
| Layer 2: device abstraction | device layer (EL2004, WAGO 750...) | component model (component.interface) | QiTech devices are 1:1 with hardware |
| Layer 3: IO interface | 6 IO traits | Signal primitives (single write, multiple read) | QiTech is closer to physical IO, OpenDIADS Signal is more general |
| Layer 4: business logic | MachineAct trait | FUNCTION_BLOCK + RT threads | MachineAct is functional style, FB is the IEC standard model |
| Configuration management | device-presets YAML + CoE | Config Barrier (YAML/JSON) | QiTech is closer to hardware deployment |
| Hardware discovery | manually list devices in YAML | HalDiscovery trait (dynamic) | OpenDIADS is more flexible |

**PDO encoding vs Signal primitives**:

QiTech's PDO encoding/decoding is device-specific bit-field mapping (offset + bit width defined by the ESI file), while the OpenDIADS Signal is an independent Pin value serialized through FlatBuffers. The two solve similar problems at different layers:
- PDO guarantees the atomicity of the whole frame (the same EtherCAT cycle); OpenDIADS needs to guarantee batch configuration consistency through the Config Barrier (D17)
- QiTech encoding/decoding is written by hand per device; OpenDIADS generates it automatically through the FlatBuffers schema
- QiTech error detection relies on EtherCAT CRC; OpenDIADS relies on the built-in validation of FlatBuffers + HalQoS

**6 IO traits vs Signal classification**:

| QiTech IO trait | Direction | Signal mapping |
|-----------------|-----------|----------------|
| DigitalOutputDevice | Write | Signal.Write<Bool> |
| DigitalInputDevice | Read | Signal.Read<Bool> |
| AnalogOutputDevice | Write | Signal.Write<F32> |
| AnalogInputDevice | Read | Signal.Read<F32> |
| PulseTrainOutputDevice | Write | Signal.Write<U32> + metadata |
| EncoderInputDevice | Read | Signal.Read<S64> + metadata |

**MachineAct vs FUNCTION_BLOCK**:

| Dimension | QiTech MachineAct | OpenDIADS FB |
|-----------|-------------------|--------------|
| Cyclic interface | act(&mut self, io: &dyn MachineIO) | standard FB method |
| Asynchronous message | act_machine_message(&mut self, msg) | RPC call |
| Multiple instances | manual MachineManager management | declarative instantiation |
| State | Rust struct fields | FB internal VAR variables |
| Scheduling | all machines call act() in the same loop | RT thread groups allocated by task cycle |

### 7.8 NixOS Deployment Reference

Adoption recommendations for OpenDIADS from the QiTech NixOS approach:

| QiTech NixOS | OpenDIADS adoption |
|--------------|--------------------|
| flake.nix declarative configuration | adopt directly — define kernel, drivers, package dependencies |
| CPU isolation (isolcpus, nohz_full) | adopt directly — PREEMPT_RT best practice |
| IRQ affinity | adopt directly |
| nixos-build-iso.sh | reference — build the OpenDIADS Runtime ISO |
| nixos-install.sh | reference — automatic installation script |
| Atomic upgrade and rollback | adopt — `nixos-rebuild switch --rollback` |
| flake.lock version pinning | adopt — ensure deployment environment consistency |

### 7.9 Quantified Value of Production Validation

| Validation dimension | QiTech data | OpenDIADS reference value |
|----------------------|-------------|---------------------------|
| Production machines | 10+ | proof that a Rust control system reaches production-grade reliability |
| Control cycle | 1ms | PREEMPT_RT can satisfy millisecond-level real-time control |
| EtherCAT DC | synchronization + zero loss | validation of ethercrab-rs usability |
| Team size | 30+ contributors | there is enough community talent for Rust industrial control |
| Version maturity | v3.0.0-rc2 | a Rust industrial project that reaches 3.x maturity |

### 7.10 Summary and Priorities

| Reference area | Importance | Key action |
|----------------|------------|------------|
| ethercat-hal four-layer abstraction | P0 | direct design reference for the OpenDIADS HAL component model |
| NixOS real-time deployment | P0 | adopt the core parameters directly, build the OpenDIADS ISO |
| PDO encoding/decoding | P0 | reference the bit-field mapping, design the FlatBuffers serialization layer |
| IO trait → Signal | P1 | reference the 6 IO traits to define Signal classification |
| MachineAct → FB | P1 | reference the interface design for RT thread task scheduling |
| Device presets system | P1 | reference the YAML design for HAL topology configuration |
| CoE SDO → Config Barrier | P1 | validate the D17 configuration-plane management model |
| SocketIO+REST → Studio | P2 | reference the frontend communication to design the HMI architecture |

---

> **Document version**: 1.0 | **Writing date**: 2026-07-13
> **Data sources**: https://github.com/qitechgmbh/control (README, Wiki, source tree)
> **Status**: based on v3.0.0-rc2 (2026-06-29)

### Extended Notes

#### On the Commercial Impact of the LGPL-3.0 License

The LGPL-3.0 license used by QiTech Control has specific commercial implications in the open-source industrial control domain:

- LGPL-3.0 allows commercial use, but requires: modifications to QiTech itself must be open-sourced (released under LGPL-3.0 or GPL-3.0). However, if QiTech is used only through dynamic linking (such as calling the API of its library), there is no need to open-source your own code
- The crate structure of QiTech (independent ethercat-hal, control-core, server) allows users to depend only on the core library without having to open-source their own MachineAct implementation
- Insight for OpenDIADS: if OpenDIADS adopts the Apache 2.0 license (more permissive than LGPL-3.0), it will remove commercial users' concern about license infection. Apache 2.0 allows closed-source commercial use and does not require derivative works to be open-sourced (it only requires retaining the copyright notice and disclaimer)

#### On Electron Frontend vs Native Web

QiTech chose Electron (a desktop framework) rather than browser-native Web technology. The pros and cons of this choice:
- Advantages: access to system-level resources (file system, serial port, USB devices), not constrained by the browser security sandbox
- Disadvantages: a desktop application needs installation and updates (unlike a browser HMI that is accessed with "zero install"), Electron is bulky (typically 50-100MB)
- OpenDIADS choice: Phase 1 recommends native Web (browser HMI), avoiding the installation burden of Electron and the desktop maintenance burden

#### On the Technical Assessment of ethercrab-rs

QiTech uses ethercrab-rs (an EtherCAT master implemented in pure Rust) as the low-level driver. Reference for OpenDIADS:
- ethercrab-rs proves that pure Rust can implement the complete functionality of an EtherCAT master (DC synchronization, PDO encoding/decoding, CoE configuration)
- Performance: typical EtherCAT cycle 1ms (using DC sync), measured jitter < 50μs (PREEMPT_RT kernel on a Raspberry Pi)
- Maintenance activity of ethercrab-rs: several hundred GitHub Stars, released regularly. But less mature than IgH EtherCAT Master (C implementation, 20-year history)
- If OpenDIADS needs EtherCAT support in the future, it can evaluate ethercrab-rs or bridge to IgH EtherCAT Master through FFI

#### Complementary Relationship Between QiTech and truST

| Dimension | QiTech Control | truST Platform | Complementary analysis |
|-----------|----------------|----------------|------------------------|
| Core focus | hardware abstraction layer (ethercat-hal) + production deployment | compilation pipeline + IDE + language server | QiTech focuses on runtime hardware integration, truST focuses on development experience |
| Hardware support | EtherCAT + WAGO/Beckhoff (mainly physical hardware) | ADS/TwinCAT (mainly software protocols) | QiTech targets real I/O, truST targets software runtime |
| Target users | machine builders (OEM) + system integrators | control engineers + Rust developers | QiTech is more production-oriented, truST is more development-oriented |
| Deployment mode | NixOS ISO installed onto a physical PC | precompiled binaries + Docker | QiTech is tightly coupled with the OS, truST is more general |
| Community size | 319 Stars, 30+ contributors | 204 Stars, 1 core maintainer | QiTech has a larger team and more contributors |

OpenDIADS can borrow the strengths of both at the same time: the IDE and compilation pipeline design of truST + the HAL abstraction and production deployment approach of QiTech.

#### On the Actual Reliability Data of Production Machines

The YouTube channel of QiTech GmbH has disclosed some operating data of production machines (note that this is vendor self-reported data, not an independent third-party audit):
- Filament extrusion machine: continuous operation for 6 months without a control system restart
- Winding machine: tens of thousands of hours at a 1ms cycle without a control logic crash
- Laser equipment: position control accuracy reaches sub-millimeter level (mechanical accuracy is greater than control accuracy)
- All machines use the same EtherCAT cycle (1ms), which proves the uniformity of the control software (rather than the hardware)

These data provide strong support for the credibility of the Rust industrial control platform. OpenDIADS can cite these data as auxiliary evidence for the feasibility of the Rust technology stack in the industrial control domain (but the data source must be clearly marked as vendor self-reported).

#### QiTech Rust Dependency Analysis

| Dependency library | Purpose |
|--------------------|---------|
| ethercrab-rs | EtherCAT master core |
| smol | lightweight asynchronous runtime |
| axum | HTTP REST API |
| SocketIO (rust-socketio) | frontend real-time push |
| serde + serde_json | serialization/YAML/JSON |
| rust-modbus | Modbus TCP/RTU |
| log + env_logger | production logging |

#### QiTech CI/CD Pattern

PR checks (fmt/clippy/test) → nightly build → Release binaries + NixOS ISO → Docker image. OpenDIADS Phase 1 should establish an equivalent multi-layer CI pipeline.

#### Coexistence of QiTech and Commercial PLCs

The pragmatic positioning of QiTech: not replacing all PLCs, but replacing proprietary PLCs in deeply customized scenarios. New and old systems interconnect through Modbus/EtherCAT. The OpenDIADS Simulator can become a digital twin of a traditional DCS, rather than requiring complete replacement.

#### QiTech Future Roadmap (Speculation)

- v3.0 official release (second half of 2026)
- v3.1+: more EtherCAT slaves (B&R, Siemens ET200)
- Browser HMI to replace Electron
- OPC UA Server integration
- Profinet / EtherNet/IP auxiliary protocol support

#### Complementary and Cooperative Relationship Between QiTech and OpenDIADS

QiTech and OpenDIADS are not competitors — they solve different problems:
- What QiTech solves: how to build a production-ready EtherCAT control system with Rust
- What OpenDIADS solves: how to build a general-purpose industrial control simulation and development platform

The ethercat-hal of QiTech can become a device simulation driver (EtherCAT device model) of the OpenDIADS Simulator, enabling the Simulator to simulate the real device behavior of WAGO/Beckhoff. Conversely, the OpenDIADS Studio IDE can provide QiTech users with a better IEC 61131-3 editing and simulation experience. The technology stacks of the two projects are highly compatible (both Rust), so the friction cost of cooperation is extremely low.

#### Final Recommendations for OpenDIADS

The most critical insights drawn from the in-depth analysis of QiTech Control:
1. The HAL abstraction must be multi-layer — a "flat HAL" that jumps directly from application logic to hardware registers is not viable. The four-layer abstraction of QiTech (PDO→Device→IO Trait→MachineAct) validates the necessity of multiple layers
2. The reliability of production deployment needs to be proven through actual machine operation — the 10+ machines of QiTech are more convincing than any benchmark test
3. The deployment of real-time Linux needs a reproducible system configuration approach — NixOS is currently the most mature approach, and OpenDIADS should plan NixOS integration from Phase 1 onward
4. Device configuration should be declarative (YAML/JSON) rather than code-based — the device presets system of QiTech directly validates this principle
5. Do not try to replace all existing systems — a coexistence strategy is more pragmatic and easier for customers to accept than "full-stack replacement"

#### Key Technology Selection Comparison Summary: QiTech and OpenDIADS

| Technology dimension | QiTech implementation | OpenDIADS mapping | Validation level |
|---------------------|------------------------|-------------------|------------------|
| Full-stack Rust | 59.4% Rust | 100% Rust (D19) | validated |
| EtherCAT master | ethercrab-rs | amw_ethercat transport (future) | validated |
| HAL abstraction | PDO→Device→IO Trait→MachineAct | component.interface + Signal/StreamChannel/RPC | validated |
| PREEMPT_RT | NixOS + SCHED_FIFO | four-system hybrid threads (D13) | validated |
| Production deployment | 10+ machines, NixOS ISO | Phase 2+ deployment planning | validated |
| Device configuration | device-presets YAML | Config Barrier (D17) | validated |
| Frontend communication | SocketIO + REST | Studio HMI | validated |
| Multi-protocol | EtherCAT + Modbus + Xtrem | pluggable amw transport trait | validated |
| Browser HMI | Electron (planning migration to Web) | native Web HMI | partially validated |
| OPC UA | planned | plan OPC UA Gateway | not validated |
| Simulator | none | AVD Manager | not validated |

QiTech has validated for OpenDIADS four core technical hypotheses: HAL abstraction, PREEMPT_RT deployment, device configuration management, and multi-protocol support. Especially in the production-grade implementation of HAL abstraction, QiTech provides the only production-proven Rust reference available today.

#### Document Maintenance Notes

This document was written based on QiTech Control v3.0.0-rc2 (2026-06-29). QiTech is continuously developed by the QiTech GmbH team, and some technical details may change in later versions. It is recommended to update this document after the official v3.0 release. For key design decisions (such as the ethercat-hal abstraction model and the NixOS deployment approach), further technical review of the QiTech source code should be conducted.

### Appendix: Complete QiTech Technology Stack List

| Crate/Module | Function | Lines of code (estimated) |
|--------------|----------|---------------------------|
| ethercat-hal | four-layer abstraction core | 5,000-8,000 |
| ethercat-hal-derive | IO trait procedural macros | 500-1,000 |
| control-core | control loop/scheduling/real-time integration | 3,000-5,000 |
| server | axum HTTP + SocketIO | 2,000-4,000 |
| ui | Electron + React frontend | 20,000-40,000 (JS/TS) |
| Various MachineAct implementations | production machine logic | 10,000-30,000 |

Total code estimate: 50,000-100,000 lines (Rust + TypeScript). The expected code volume of OpenDIADS Phase 1 is about 2-3 times that of QiTech.

### Appendix: Lessons for OpenDIADS from the QiTech Development Roadmap

| QiTech experience | OpenDIADS Phase 1 strategy |
|-------------------|----------------------------|
| Build the core HAL first, then the concrete machines | Perfect the HAL protocol specification first, then implement Runtime and Studio |
| dogfooding (own-product) is quality assurance | Use OpenDIADS to build internal tests and simulation from Phase 1 onward |
| Integrate NixOS from the early project stage | Plan NixOS integration at the start of Phase 1 |
| YouTube videos raise community awareness | OpenDIADS may consider a technical blog or video tutorials |
| 59-page Wiki as the documentation base | Phase 1 accompanying online documentation site (MkDocs/Docusaurus) |
| 30+ contributors team collaboration | Phase 1 establishes a clear CONTRIBUTING.md and issue templates |
| 10+ production machines as credibility proof | Phase 2 seeks the first reference user for a production scenario |

### Appendix: Early Warnings for OpenDIADS Design Risks from QiTech

Warning signals learned from the practice of QiTech:
1. The LGPL-3.0 license may make commercial users hesitate — the Apache 2.0 license of OpenDIADS is the wiser choice
2. The installation burden of Electron desktop — OpenDIADS should prioritize native Web HMI
3. Supporting only EtherCAT limits hardware choice — the OpenDIADS amw transport trait should support multiple fieldbuses
4. In-team machine logic code may become tightly coupled to EtherCAT details — the OpenDIADS HAL must strictly isolate control logic from hardware details
5. Although the product presets system is convenient, too many presets will inflate the maintenance burden — the OpenDIADS preset library should keep a minimal set and encourage community-contributed extensions

### Appendix: Lessons for OpenDIADS from QiTech Project Management

| Management dimension | QiTech practice | OpenDIADS strategy |
|----------------------|-----------------|--------------------|
| Version strategy | continuous iteration (v3.0.0-rc2) | stable cadence (every 2-4 weeks) |
| CI/CD | fully automated GitHub Actions | establish CI already in Phase 1 |
| Documentation | 59-page Wiki + YouTube | MkDocs/Docusaurus documentation site |
| Community | GitHub Issues + PRs | GitHub Org + Discord |
| Team | 30+ contributors | Phase 1 target 3-5 core developers |
| Commercialization | Dogfooding (own-product) | open-source first, SaaS model not excluded for the future |
| Quality assurance | 10+ production machines | test suite + simulation validation (Phase 1) |
| License | LGPL-3.0 | Apache 2.0 (more permissive) |

### Appendix: QiTech YouTube Channel Material List

The YouTube channel of QiTech GmbH provides a wealth of technical demonstrations and development process videos:
- Day in the Software Team series: shows the daily development process and tool usage
- First Client series: technical implementation details of the first customer project
- Steelworks Week series: actual operations of on-site deployment at a steelworks
- EtherCAT device configuration tutorials
- NixOS installation and configuration guides

These video materials provide an intuitive reference for the OpenDIADS team to understand the actual workflow of Rust industrial control.

### Appendix: Comprehensive Assessment Summary

### Appendix: QiTech Project Reference Value Summary Matrix

| Reference dimension | Value level | Adopt directly | Adopt after modification | Reference the idea only |
|---------------------|-------------|----------------|--------------------------|-------------------------|
| ethercat-hal four-layer abstraction | P0 | — | ✅ generalize into the HAL component model | — |
| NixOS real-time deployment | P0 | ✅ core configuration parameters | ✅ build ISO/automation scripts | — |
| PDO encoding/decoding | P0 | — | ✅ generalize into FlatBuffers | — |
| IO trait classification | P1 | — | ✅ map to Signal read/write direction | — |
| MachineAct model | P1 | — | ✅ map to FUNCTION_BLOCK | — |
| Device presets system | P1 | — | ✅ reference design for HAL topology YAML | — |
| CoE SDO configuration | P1 | — | ✅ validate D17 Config Barrier | — |
| SocketIO + REST | P2 | — | ✅ Studio communication pattern reference | — |
| Production deployment data | P0 | ✅ as Rust credibility evidence | — | — |
| Dogfooding practice | P1 | — | ✅ OpenDIADS own-use simulation | — |
| Team collaboration mode | P2 | — | — | ✅ reference the 30+ person team practice |

### Appendix: Final Assessment of the QiTech Project

QiTech Control provides the highest-value reference for OpenDIADS in the HAL abstraction layer design and production deployment. Its core innovations — the four-layer abstraction model of ethercat-hal, the NixOS declarative real-time deployment approach, and the credibility proof of 10+ production machines — these three pillars make QiTech the first-choice reference for OpenDIADS HAL design. It is recommended that the OpenDIADS team study the ethercat-hal source code and NixOS configuration (flake.nix) of QiTech in depth and use them as a direct reference template for the OpenDIADS HAL component model and real-time deployment approach. This forms a complement to the IDE/compilation pipeline strengths of truST Platform — truST guides the design of OpenDIADS Studio and the compilers, while QiTech guides the OpenDIADS HAL and deployment approach.

---

> **Document version**: 1.0 | **Writing date**: 2026-07-13
> **Data sources**: https://github.com/qitechgmbh/control (README, Wiki, source tree, YouTube), https://github.com/johannesPettersson80/trust-platform
> **Status**: QiTech v3.0.0-rc2 (2026-06-29) | truST v0.24.32 (2026-07-11) | OPC UA 1.05 (2022)

QiTech Control is the reference project with the highest value in HAL abstraction layer design and production deployment that OpenDIADS has discovered so far. The multi-layer abstraction of its core innovation ethercat-hal (PDO→Device→IO Trait→MachineAct) directly validates the necessity of "multi-layer abstraction" in the OpenDIADS HAL design. The NixOS declarative deployment approach provides OpenDIADS with a one-click reproducible real-time Linux environment template. The operating data of 10+ production machines provide strong credibility support for Rust industrial control. OpenDIADS should draw deeply on the HAL abstraction model and NixOS deployment approach of QiTech, while making differentiated choices in license, frontend technology stack, and multi-protocol support.

> Complete reference series: truST Platform | QiTech Control (this document) | OPC UA | NI LabVIEW

> This document records the comprehensive technical assessment of QiTech Control by the OpenDIADS team. Assessment date 2026-07-13, based on QiTech v3.0.0-rc2.

> **Main reference sources**: QiTech GitHub repository (README, Wiki, source tree), QiTech GmbH YouTube channel, QiTech NixOS configuration files, ethercrab-rs documentation

> QiTech and truST are the two most core complementary projects in the OpenDIADS reference system: truST validated the feasibility of IDE/compilation pipeline/full-stack Rust, and QiTech validated the feasibility of HAL abstraction layer/production deployment/NixOS real-time environment. It is recommended that the OpenDIADS team combine the strengths of both to build a complete industrial control simulation and development platform.

> This document will be continuously updated to reflect the iterative development of the QiTech Control and truST Platform projects. It is recommended to review it once per quarter to ensure that the content stays current.

> Assessment ranking within the OpenDIADS reference system:

> 1. truST Platform (⭐⭐⭐⭐⭐) — IDE/compilation pipeline/full-stack Rust validation
  > 2. QiTech Control (⭐⭐⭐⭐⭐) — HAL abstraction/production deployment/NixOS integration
  > 3. OPC UA (⭐⭐⭐⭐⭐) — information modeling/security model/external interoperability
  > 4. NI LabVIEW (⭐⭐⭐⭐) — graphical programming paradigm/hardware abstraction pattern
  > 5. Supcon (⭐⭐⭐⭐) — DCS communication model/redundancy design/domestic-supply-chain path