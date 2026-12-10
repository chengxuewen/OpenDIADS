# OpenDIADS I/O Mapping Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generation date: 2026-07-09
> Design goal: an I/O mapping system with logical-physical separation, supporting MODBUS / EtherCAT / PROFINET / CANopen and other fieldbuses

---

## Design Principles

MODBUS has four address spaces (coil, discrete input, holding register, input register), EtherCAT has structured PDOs, PROFINET has named-device addressing. A single `Array<S32>` cannot handle this heterogeneity.

IoImageTable is **not** part of the HAL protocol — it is an internal routing table of the I/O layer. The HAL protocol layer only sees logical Signals. I/O mapping rules can be changed at any time without affecting upper-layer programs.

```
┌─────────────────────────────────────────────┐
│         PLC Program (%IW0, %QW0, M0)        │
│ (IEC variable names, e.g. "conveyor_start") │
└────────────────────┬────────────────────────┘
                     │ logical <-> physical mapping
┌────────────────────┴────────────────────────┐
│        IoImageTable (routing table)         │
│                                             │
│  "conveyor_start"  →  {                     │
│    domain: "rack0",                         │
│    channel: "coil",                         │
│    address: 0,                              │
│    type: Bool,                              │
│  }                                          │
└───────┬──────────────┬──────────────┬───────┘
        │              │              │
┌───────┴──┐   ┌───────┴──┐   ┌───────┴──────────┐
│ MODBUS   │   │ EtherCAT │   │ PROFINET          │
│ domain:  │   │ domain:  │   │ domain:           │
│  coil    │   │  pdo_1a00│   │  profinet_device_1│
│  discrete│   │  pdo_1a01│   └───────────────────┘
│  holding │   └──────────┘
│  input   │
└──────────┘
```

---

## 1. IoImageTable Core Data Structure

```rust
/// I/O image table: a mapping system from logical addresses to physical I/O
struct IoImageTable {
    domains: HashMap<String, IoDomain>,
    snapshot: RwLock<IoSnapshot>,
}

/// I/O domain: a group of I/O points that share physical transport
struct IoDomain {
    name: String,               // "rack0", "ethercat_bus_1"
    driver: String,             // "modbus-tcp", "ethercat", "profinet"
    channels: Vec<IoChannel>,   // all channels under this domain
    refresh_interval_ms: u64,   // refresh period
    connection: ConnectionConfig,
}

/// I/O channel: one address space (MODBUS has 4, EtherCAT has N PDOs)
struct IoChannel {
    name: String,               // "coil", "holding_register", "pdo_1a00"
    address_space: AddressSpace,
    size: usize,                // number of points in this channel
    direction: IoDirection,
    mappings: Vec<IoMapping>,
}

struct IoMapping {
    /// logical name: HAL Signal name
    logical: String,            // "conveyor_start"

    /// physical address
    physical: PhysicalAddress,

    /// data type
    hal_type: HalPinType,
}

enum AddressSpace {
    Digital,       // bit addressing (MODBUS 0x/1x, PROFINET bit)
    Register,      // 16/32-bit register addressing (MODBUS 3x/4x)
    Structured,    // structured PDO (EtherCAT, CANopen)
    Named,         // named addressing (PROFINET, OPC UA)
}

enum IoDirection { In, Out, Io }

/// physical address: supports multiple addressing modes
struct PhysicalAddress {
    start: usize,
    len: usize,    // >1 when merging multiple registers

    // bus-specific extensions
    subindex: Option<u16>,   // EtherCAT SDO, CANopen subindex
    bit_index: Option<u8>,   // bit offset within a register
    path: Option<String>,    // PROFINET/OPC UA path
}

/// I/O snapshot: a consistent view for the current cycle
struct IoSnapshot {
    /// { "conveyor_start" → HalValue::Bool(true) }
    values: HashMap<String, HalValue>,
    timestamp: Timestamp,
}
```

---

## 2. IoDriver trait

```rust
trait IoDriver: Send + Sync {
    /// driver name ("modbus-tcp", "ethercat", "profinet")
    fn name(&self) -> &str;

    /// read from physical I/O → IoImageTable snapshot
    fn read_inputs(
        &self, domain: &IoDomain, snapshot: &mut IoSnapshot
    ) -> Result<()>;

    /// from IoImageTable snapshot → write to physical I/O
    fn write_outputs(
        &self, domain: &IoDomain, snapshot: &IoSnapshot
    ) -> Result<()>;
}
```

---

## 3. MODBUS TCP Configuration Example

```yaml
# io-mapping.yaml
domains:
  - name: rack0
    driver: modbus-tcp
    connection:
      host: 192.168.1.10
      port: 502
      unit_id: 1
      timeout_ms: 500
    refresh_interval_ms: 10
    channels:
      # ──── coil (0x address space, bit output) ────
      - name: coil
        address_space: Digital
        direction: Out
        size: 256
        mappings:
          - logical: conveyor_start       → physical: coil[0]
          - logical: conveyor_stop        → physical: coil[1]
          - logical: vacuum_on            → physical: coil[2]
          - logical: uv_led_on            → physical: coil[3]

      # ──── discrete input (1x address space, bit input) ────
      - name: discrete_input
        address_space: Digital
        direction: In
        size: 256
        mappings:
          - logical: estop_pressed        → physical: discrete_input[0]
          - logical: light_curtain_blocked → physical: discrete_input[1]
          - logical: door_open            → physical: discrete_input[2]

      # ──── holding register (4x address space, 16-bit output) ────
      - name: holding_register
        address_space: Register
        direction: Out
        size: 256
        mappings:
          - logical: uv_power_level       → physical: holding_register[0]
          - logical: target_temperature   → physical: holding_register[1]
          - logical: lift_speed           → physical: holding_register[2]

      # ──── input register (3x address space, 16-bit input) ────
      - name: input_register
        address_space: Register
        direction: In
        size: 256
        mappings:
          - logical: actual_temperature   → physical: input_register[0]
          - logical: z_position           → physical: { start: 1, len: 2 }
          - logical: uv_current           → physical: input_register[3]
```

### MODBUS Driver Implementation

```rust
struct ModbusTcpDriver {
    client: modbus::TcpClient,
}

impl IoDriver for ModbusTcpDriver {
    fn read_inputs(&self, domain: &IoDomain, snapshot: &mut IoSnapshot) -> Result<()> {
        for channel in &domain.channels {
            match channel.name.as_str() {
                "discrete_input" => {
                    let bits = self.client.read_discrete_inputs(
                        0, channel.size as u16
                    )?;
                    for mapping in &channel.mappings {
                        let phys = mapping.physical.start;
                        snapshot.values.insert(
                            mapping.logical.clone(),
                            HalValue::Bool(phys < bits.len() && bits[phys]),
                        );
                    }
                }
                "input_register" => {
                    let regs = self.client.read_input_registers(
                        0, channel.size as u16
                    )?;
                    for mapping in &channel.mappings {
                        let phys = mapping.physical.start;
                        let val = if mapping.physical.len == 1 {
                            HalValue::S32(regs[phys] as i32)
                        } else {
                            // merge multiple registers (e.g. z_position spans 2 16-bit registers)
                            HalValue::S32(
                                ((regs[phys] as i32) << 16) | (regs[phys + 1] as i32)
                            )
                        };
                        snapshot.values.insert(mapping.logical.clone(), val);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn write_outputs(
        &self, domain: &IoDomain, snapshot: &IoSnapshot
    ) -> Result<()> {
        for channel in &domain.channels {
            match channel.name.as_str() {
                "coil" => {
                    let mut bits = vec![false; channel.size];
                    for mapping in &channel.mappings {
                        if let Some(HalValue::Bool(v)) = snapshot.values.get(&mapping.logical) {
                            bits[mapping.physical.start] = *v;
                        }
                    }
                    self.client.write_multiple_coils(0, &bits)?;
                }
                "holding_register" => {
                    let mut regs = vec![0u16; channel.size];
                    for mapping in &channel.mappings {
                        if let Some(val) = snapshot.values.get(&mapping.logical) {
                            match val {
                                HalValue::S32(v) => {
                                    if mapping.physical.len == 1 {
                                        regs[mapping.physical.start] = *v as u16;
                                    } else {
                                        regs[mapping.physical.start] = (*v >> 16) as u16;
                                        regs[mapping.physical.start + 1] = (*v & 0xFFFF) as u16;
                                    }
                                }
                                HalValue::U32(v) => {
                                    regs[mapping.physical.start] = *v as u16;
                                }
                                _ => {}
                            }
                        }
                    }
                    self.client.write_multiple_registers(0, &regs)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
```

---

## 4. EtherCAT Configuration Example

```yaml
domains:
  - name: ethercat_bus_1
    driver: ethercat
    connection:
      interface: eth0
      cycle_time_us: 1000  # DC sync cycle
    channels:
      # ──── Process Data Object (PDO) 1A00 — drive A ────
      - name: pdo_1a00
        address_space: Structured
        direction: In
        size: 32              # 32 bytes
        mappings:
          - logical: drive_a_status_word    → physical: { start: 0, len: 2 }
          - logical: drive_a_actual_position → physical: { start: 2, len: 4 }
          - logical: drive_a_actual_velocity → physical: { start: 6, len: 4 }
          - logical: drive_a_actual_torque   → physical: { start: 10, len: 2 }

      # ──── PDO 1600 — drive A outputs ────
      - name: pdo_1600
        address_space: Structured
        direction: Out
        size: 32
        mappings:
          - logical: drive_a_control_word    → physical: { start: 0, len: 2 }
          - logical: drive_a_target_position  → physical: { start: 2, len: 4 }
          - logical: drive_a_target_velocity  → physical: { start: 6, len: 4 }

      # ──── SDO — parameter access (acyclic) ────
      - name: sdo
        address_space: Structured
        direction: Io
        size: 0               # unlimited size
        mappings:
          - logical: drive_a_max_current      → physical: { start: 0x8010, subindex: 1, len: 2 }
```

---

## 5. PROFINET Configuration Example

```yaml
domains:
  - name: profinet_cell_1
    driver: profinet
    connection:
      device_name: "plc-cell1"
      rt_class: 1           # 1 = RT, 3 = IRT
      cycle_time_us: 1000
    channels:
      - name: io_data
        address_space: Named
        direction: Io
        mappings:
          - logical: cell1_estop     → physical: { path: "SafetyModule.EStop" }
          - logical: cell1_light     → physical: { path: "SafetyModule.LightCurtain" }
          - logical: robot1_ready    → physical: { path: "Robot1.StatusReady" }
          - logical: robot1_speed    → physical: { path: "Robot1.ActualSpeed" }
```

---

## 6. Relationship with the HAL Protocol

IoImageTable is **not** part of the HAL protocol. The HAL protocol layer only sees logical Signals:

```
IoImageTable internal routing:
  "conveyor_start" ↔ MODBUS rack0.coil[0]
  "z_position"     ↔ MODBUS rack0.input_register[1..2]

HAL Protocol layer:
  Signal "conveyor_start"  (Bool)
  Signal "z_position"      (S32)
```

**Benefits**:
- SCADA developers just use `"conveyor_start"` — no need to know the MODBUS address
- An electrical engineer changes one mapping rule; the HMI / PLC program changes not a single line of code
- The same PLC program switching Modbus → EtherCAT only needs `io-mapping.yaml` swapped

---

## 7. Comparison with the OpenPLC image table

| | OpenPLC image table | OpenDIADS IoImageTable |
|---|---|---|
| Addressing | numeric index only `%IW0` | logical name "conveyor_start" + numeric index |
| Bus support | implicit (handled inside the driver) | explicit domain + channel + address_space |
| Multiple buses | not supported | any number of domains |
| Mapping reconfiguration | requires recompile | hot-reload YAML |
| Structured PDO | not supported | explicit byte offset + len |
| HAL visibility | raw array passes through HAL | independent Signal, HalValue type |

---

## 8. Design Decision Record

| Decision | Rationale |
|------|------|
| IoImageTable not inside the HAL protocol | HAL only transports values, not concerned with the source. Mapping is an internal concern of the driver layer |
| logical-physical separation | zero modification of upper-layer programs when swapping buses |
| AddressSpace enum rather than just Array | MODBUS discrete/coil/register semantics differ; EtherCAT PDO is a structured offset |
| Multi-register merge (len > 1) | a 32-bit value spanning two MODBUS registers is very common |
| SDO / named subindex extension | EtherCAT SDO has a subindex; PROFINET has named paths |
| snapshot rather than per-point transfer | consistency guarantee — a snapshot of the whole domain at the same instant, not pin by pin |

| Multiple resources (Multi-Resource) isolated by security_domain | IEC 61131-3 multiple CPUs (Resources) share the same Configuration. Each Resource maps to an independent Component, naturally isolated by the `security_domain` + keyexpr prefix, with no new HAL primitive needed |
