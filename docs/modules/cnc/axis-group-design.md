# OpenDIADS Axis Group Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-19
> Design goal: define axis group concepts for the motion planner layer — logical axis grouping, coordinate systems, homing sequence, soft limits, and backlash compensation
> Dependencies: D10 HAL protocol primitives, D17 Config Barrier, `docs/modules/hal/hal-protocol-design.md`, `docs/modules/hal/io-mapping-design.md`

---

## Design Principles

1. **An axis group is a logical construct of the motion planner layer**, not a HAL primitive. The axis group is managed by the motion planner component, interacts with lower-layer HAL devices through Signals, and introduces no new communication primitives.
2. **All axis parameter changes follow the Config Barrier (D17)**: parameters are submitted to the pending_config queue via RPC and applied in batches at RT cycle boundaries, guaranteeing RT thread safety.
3. **Signal-driven state machines**: homing, alarm, and enable state machines are implemented through Signal reads/writes, without depending on blocking RPC synchronization.
4. **Phase 1 supports only independent Cartesian axes**: no kinematic transforms are involved (CoreXY, Delta, SCARA, etc. belong to Phase 3).
5. **Naming continues the `axis.N.*` paradigm of the gcode-compiler** (`axis.0`=X, `axis.1`=Y, `axis.2`=Z).

---

## 1. Overview

### 1.1 What an axis group is

An axis group is the concept by which the motion planner layer logically associates multiple physical axes into one work unit. A typical three-axis milling machine contains one axis group `group.0`, which aggregates `axis.0` (X), `axis.1` (Y), and `axis.2` (Z). The A/B/C rotary axes can form an independent axis group `group.1`, or in Phase 3 form a 5-axis coordinated group together with the linear axes.

The three core responsibilities of an axis group:

| Responsibility | Description | Implementation layer |
|------|------|--------|
| **Axis set management** | Defines which physical axes belong to one logical machining unit | Motion planner |
| **Plane constraint** | Binds the G17/G18/G19 plane selection to specific axis pairs within the axis group | Motion planner |
| **Coordinated execution** | Axes within the same axis group execute motion commands synchronously in the same RT cycle | Runtime RT scheduler |

### 1.2 Relationship between axis groups and HAL

An axis group is **not** a native HAL concept. HAL only sees independent Signal reads/writes:

```
┌─────────────────────────────────────────────────────────────┐
│  MotionPlanner Component (RT thread)                        │
│                                                             │
│  AxisGroup {                                                │
│    name: "group.0",                                         │
│    axes: [axis.0, axis.1, axis.2],                          │
│    active_plane: G17,                                       │
│    work_offset: G54,                                        │
│    limits: [soft_min, soft_max],                            │
│    backlashes: [0.05, 0.03, 0.02],                          │
│  }                                                          │
│                                                             │
│  Per cycle:                                                 │
│    ┌─ read axis.N.pos_fb (encoder feedback)                 │
│    ├─ read axis.N.limit_pos / limit_neg (limit state)       │
│    ├─ compute: path planning → next target position         │
│    ├─ apply: backlash compensation                          │
│    ├─ enforce: soft limits check                            │
│    ├─ write axis.N.pos_cmd (target position)                │
│    └─ write axis.N.vel_cmd (target velocity)                │
└──────────────┬──────────────────────────────────────────────┘
               │ Signal reads / writes
               ▼
┌─────────────────────────────────────────────────────────────┐
│  HAL Signal Bus (unaware of the axis group concept)         │
│    axis.0.pos_cmd → read by the servo driver                │
│    axis.0.pos_fb  ← written by the servo driver             │
│    axis.0.limit_pos ← I/O mapping layer                     │
└─────────────────────────────────────────────────────────────┘
```

### 1.3 Reference systems

- **LinuxCNC**: HAL pins `axis.N.*` + `motion.axis-group.*` → OpenDIADS maps them to Signals `axis.N.*`
- **GRBL**: single axis group with 3 fixed axes (N_AXIS=3), no multi-axis-group concept → OpenDIADS generalizes to multi-axis groups
- **Machinekit**: multi-axis group model (trivkins + kinematics) → reference for the Phase 3 kinematics stage

---

## 2. Axis Group Concepts

### 2.1 Axis group definition

```yaml
# YAML configuration form (compiled to FlatBuffers at build time)
axis_groups:
  - name: "group.0"
    label: "three-axis milling machine"
    axes:
      - { index: 0, label: "X", type: linear }
      - { index: 1, label: "Y", type: linear }
      - { index: 2, label: "Z", type: linear }
    kinematics: "trivial"   # Phase 1: trivial only
    default_plane: G17      # XY
    default_unit: G21       # mm

  - name: "group.1"
    label: "rotary table"
    axes:
      - { index: 3, label: "A", type: rotary, min: -360.0, max: 360.0 }
      - { index: 4, label: "B", type: rotary, min: -120.0, max: 120.0 }
    kinematics: "trivial"
    default_plane: null    # rotary axes have no plane constraint
```

**Index convention**: `axis.0`–`axis.2` are the linear axes (X/Y/Z), `axis.3`–`axis.5` are the rotary axes (A/B/C). Phase 1 supports only `axis.0`–`axis.2`.

### 2.2 Plane selection — G17 / G18 / G19

In G-code, `G17` (XY), `G18` (ZX), and `G19` (YZ) select the arc interpolation plane and the cutter compensation plane. In OpenDIADS, plane selection is resolved into a binding of axis indices within the axis group:

| G-code | Plane | First axis (arc radius direction) | Second axis (arc tangent direction) | Longitudinal axis (drilling/compensation axis) |
|--------|------|---------------------|---------------------|----------------------|
| G17 | XY | axis.0 (X) | axis.1 (Y) | axis.2 (Z) |
| G18 | ZX | axis.2 (Z) | axis.0 (X) | axis.1 (Y) |
| G19 | YZ | axis.1 (Y) | axis.2 (Z) | axis.0 (X) |

Plane selection is stored in the axis group's runtime state as part of the G-code modal state (see `gcode-compiler-design.md` §modal resolution `ModalState.plane`). When generating G2/G3 arc interpolation instructions, the motion planner reads the current axis group's `active_plane` to determine the arc parameter mapping.

### 2.3 Relationship between plane selection and axis groups

By default, G17/G18/G19 selection applies to `group.0` (the primary linear axis group). In multi-axis-group scenarios (Phase 2+):

- each axis group can independently maintain its own plane state
- G17/G18/G19 apply to the "currently active axis group" (by default `group.0`)
- the rotary axis group `group.1` is unaffected by plane selection (rotary axes have no concept of an arc plane)

---

## 3. Coordinate Systems

### 3.1 Coordinate system hierarchy

The OpenDIADS coordinate system follows the three-layer model of the RS274/NGC standard:

```
Machine Coordinate System (G53)
  │  Physical origin: the machine zero position of each axis after homing
  │  Cannot be modified; determined by the homing sequence
  │
  ├── G92 offset (global temporary offset)
  │     position = machine coordinate + G92 offset
  │
  ├── Work Coordinate System
  │   ├── G54    (work coordinate system 1)
  │   ├── G55    (work coordinate system 2)
  │   ├── G56    (work coordinate system 3)
  │   ├── G57    (work coordinate system 4)
  │   ├── G58    (work coordinate system 5)
  │   ├── G59    (work coordinate system 6)
  │   ├── G59.1  (work coordinate system 7)
  │   ├── G59.2  (work coordinate system 8)
  │   └── G59.3  (work coordinate system 9)
  │   │
  │   Each G54-G59.3 stores (offset_x, offset_y, offset_z) relative to the machine coordinate system
  │   │
  │   └── G43 tool length compensation (H offset)
  │       actual position = G5x coordinate - G43 tool length offset (along the Z axis)
  │       Normally affects only the Z axis, but can extend to any longitudinal axis (G17→Z, G18→Y, G19→X)
```

### 3.2 Coordinate offset data structure

```yaml
# Coordinate offsets in the axis group runtime state
coordinate_systems:
  g92_offset:      [0.0, 0.0, 0.0]  # (x, y, z) global temporary offset
  active_work:     G54              # current work coordinate system number
  work_offsets:
    G54:           [100.0,  50.0, -200.0]  # work coordinate system 1 offset
    G55:           [  0.0,   0.0,    0.0]  # work coordinate system 2 offset (default zero)
    # ... G56–G59.3 likewise

  tool_offset:
    active:                H01    # current tool length compensation number
    length:                -50.0  # tool length value of H01 (mm)
```

### 3.3 Coordinate computation flow

Every RT cycle, the motion planner computes the actual target position:

```
1. Read the G-code target position  (target_machine: specified via G53, or based on the current work coordinate system)
2. If not G53:
     target_machine = target_work + work_offsets[active_work]
3. Apply the G92 offset:
     target_machine = target_machine + g92_offset   (ponytail: Phase 2 G92)
4. Apply tool length compensation (G43):
     target_machine[longitudinal_axis] -= tool_offset.length
5. Output target_machine as the motion planner's target position
```

**ponytail**: Phase 1 supports only G53 (machine coordinate system) and G54 (single work coordinate system), with the G54 offset defaulting to zero. G55–G59.3 work coordinate systems, the G92 offset, and G43 tool length compensation are deferred to Phase 2. The typical Phase 1 usage scenario: after homing, machine directly under G54 (zero offset), which is equivalent to direct drive in the G53 machine coordinate system.

**Coordinate transform direction**: the G5x and G43 offsets are completed in the motion planner; this is a transform of the execution layer — the G-code compiler only parses G53/G54/G43 and marks the coordinate system mode, while the actual coordinate computation is performed by the motion planner in every RT cycle. This ensures that coordinate offset changes (such as G10) take effect at the next cycle boundary (Config Barrier D17).

### 3.4 Association between coordinate systems and axis groups

Each axis group independently maintains its own coordinate system state. In multi-axis-group scenarios:

- `group.0` (linear axis group) applies to G53/G54-G59.3 and G43 length compensation
- `group.1` (rotary axis group) does not participate in work coordinate offsets (the zero position of a rotary axis is determined independently by homing)

---

## 4. Homing Sequence

### 4.1 Overview

Homing is a necessary step to establish the machine coordinate system. The position of a physical limit switch (or encoder index pulse) is the only absolute reference point of the machine. After homing, the axis position is set to a known machine zero position (or the offset position specified by HOME_OFFSET), and all subsequent motion is based on this reference.

OpenDIADS homing uses a **Signal-driven state machine** — it introduces no new RPC or communication primitive and is implemented entirely through existing Signal reads/writes.

### 4.2 Homing state machine

The homing process is divided into four stages:

```
                  ┌──────────────────────────────────────────┐
                  │            HOMING STATE MACHINE           │
                  │                                          │
  IDLE ──[$H]──► │  SEEK  ──►  LATCH  ──►  BACKOFF  ──►  DONE │
                  │                                          │
                  │  any stage fail ──► FAULT                │
                  │                                          │
                  └──────────────────────────────────────────┘
```

#### Stage details

| Stage | Action | Signal read | Signal write |
|------|------|-----------|-----------|
| **SEEK** | Move toward the limit switch at `home_search_vel` | `axis.N.limit_pos` / `axis.N.limit_neg` | `axis.N.pos_cmd` (increment), `axis.N.vel_cmd` |
| **LATCH** | Stop after the limit triggers, then slowly move away from the limit in reverse at `home_latch_vel` | `axis.N.limit_pos` / `axis.N.limit_neg` (falling edge) | `axis.N.pos_cmd` (decrement), `axis.N.vel_cmd` |
| **BACKOFF** | Continue moving `home_backoff_dist` after leaving the limit | `axis.N.pos_fb` | `axis.N.pos_cmd` |
| **DONE** | After backlash compensation, set the current position to `home_offset` | — | `axis.N.homed` = true, `axis.N.pos_fb` = home_offset |

#### State transition conditions

```
SEEK:
  → LATCH:    limit_pos or limit_neg signal rising-edge detection (limit triggered)
  → FAULT:    motion timeout (travel > home_max_dist and the limit still not hit)

LATCH:
  → BACKOFF:  limit_pos/limit_neg falling-edge detection (left the limit)
  → FAULT:    motion timeout (travel > home_latch_max_dist and the limit not yet left)

BACKOFF:
  → DONE:     travel distance >= home_backoff_dist
  → FAULT:    motion timeout

FAULT:
  → IDLE:     RPC homing.reset() or the Supervisor reset signal
```

### 4.3 Limit switch Signal mapping

Limit switch signals are produced by the I/O mapping layer (`io-mapping-design.md`), and the motion planner reads them through subscriptions:

| Signal | Pin type | Direction (relative to the planner) | Description | Source |
|--------|:---:|:---:|------|------|
| `axis.0.limit_pos` | Bool | Read | X axis positive limit triggered | IoImageTable discrete input `x_limit_pos` |
| `axis.0.limit_neg` | Bool | Read | X axis negative limit triggered | IoImageTable discrete input `x_limit_neg` |
| `axis.1.limit_pos` | Bool | Read | Y axis positive limit triggered | IoImageTable discrete input `y_limit_pos` |
| `axis.1.limit_neg` | Bool | Read | Y axis negative limit triggered | IoImageTable discrete input `y_limit_neg` |
| `axis.2.limit_pos` | Bool | Read | Z axis positive limit triggered | IoImageTable discrete input `z_limit_pos` |
| `axis.2.limit_neg` | Bool | Read | Z axis negative limit triggered | IoImageTable discrete input `z_limit_neg` |

**ponytail**: In Phase 1 each axis uses independent `limit_pos`/`limit_neg` signals (no shared limit `HOME_IS_SHARED`). Encoder index pulse (`HOME_USE_INDEX`) and probe-assisted homing are deferred to Phase 2.

### 4.4 Homing velocity profile

Each homing stage has independent velocity parameters:

```
             velocity ↑
                  │
  home_search_vel │██████████████████
                  │                  ╲
                  │                   ╲
  home_latch_vel  │                    ████████████████
                  │                                    ╲
  0               │                                     ██──
                  └─────────────────────────────────────────► displacement
                   ←── SEEK ──→← LATCH →← BACKOFF →
```

| Parameter | Description | Typical value | Unit |
|------|------|--------|------|
| `home_search_vel` | Fast homing search velocity | 500.0 | mm/min |
| `home_latch_vel` | Slow velocity away from the limit (improves repeatability) | 50.0 | mm/min |
| `home_backoff_dist` | Backlash compensation travel distance after leaving the limit | 5.0 | mm |
| `home_offset` | Coordinate value set after homing completes | 0.0 | mm |
| `home_max_dist` | Maximum travel for the limit search (exceeding it → FAULT) | 500.0 | mm |
| `home_latch_max_dist` | Maximum travel away from the limit | 20.0 | mm |
| `home_direction` | Search direction: `positive` or `negative` | `negative` | — |

### 4.5 Multi-axis homing sequence

When an axis group contains multiple axes, homing can be executed in configured order:

- **Sequential homing** (default): `axis.0`→`axis.1`→`axis.2`, each axis independently completing the four stages before the next begins. The Z axis is usually homed last (to avoid tool collision).
- **Parallel homing**: multiple axes home simultaneously (Phase 2, requires independent limit switches). LinuxCNC's `HOME_SEQUENCE` parameter maps to OpenDIADS's `homing.parallel` flag.

---

## 5. Soft Limits

### 5.1 Concept

Soft limits are a position range enforced at the motion planner layer, preventing an axis from moving beyond the physical limit after homing completes. Unlike hard limits (physical switches), soft limits are software logic and can be adjusted dynamically during machining (such as shrinking the safe zone after workpiece fixturing).

### 5.2 Soft limit parameters

Per-axis independent soft limit range:

| Parameter | Description | Unit |
|------|------|------|
| `axis.N.soft_limit_min` | Minimum allowed position (negative direction) | mm (linear axis) or deg (rotary axis) |
| `axis.N.soft_limit_max` | Maximum allowed position (positive direction) | mm (linear axis) or deg (rotary axis) |
| `axis.N.soft_limit_enable` | Soft limit enable (default true, auto-enabled after homing) | Bool |

### 5.3 Violation detection

Soft limits are enforced at the motion planner layer, at the following point in time:

```
RT cycle:
1. The motion planner computes next_target_pos (the target position including backlash compensation)
2. Detect: if next_target_pos < soft_limit_min → violation
         if next_target_pos > soft_limit_max → violation
3. If violated:
     • set axis.N.soft_limit_violated = true
     • set axis.N.pos_cmd = axis.N.pos_fb (hold the current position)
     • set axis.N.vel_cmd = 0.0 (stop immediately)
     • generate alarm: axis.N.fault = true → group.N.alarm_state = ALARM
4. If not violated:
     • write axis.N.pos_cmd and axis.N.vel_cmd as usual
```

**Key design**: soft limit detection happens **before** the position update, ensuring that a violating axis never moves even one step. This is consistent with LinuxCNC's soft limit behavior — intercepting before the trajectory planner output.

### 5.4 Dependency between soft limits and homing

Soft limits take effect only after the axis has completed homing (`axis.N.homed == true`). Before homing, the axis position reference frame has not been established, so soft limits are disabled. GRBL adopts the same strategy (`$20`–`$22` soft limit parameters are ineffective before `$H` homing).

---

## 6. Backlash Compensation

### 6.1 Concept

Backlash is the lost motion produced by a mechanical transmission system (lead screw-nut, gearbox) when the direction changes. When an axis changes from positive to negative motion, the table only begins to move in reverse after the motor has turned through a certain angle.

### 6.2 Compensation parameters

Per-axis independent backlash parameters:

| Parameter | Description | Typical value | Unit |
|------|------|--------|------|
| `axis.N.backlash_distance` | Backlash compensation amount | 0.05 | mm |
| `axis.N.backlash_enable` | Compensation enable | true | Bool |

### 6.3 Direction reversal detection

The motion planner maintains the previous target direction in every RT cycle:

```
Previous cycle: axis.N.last_cmd_direction = sign(pos_cmd - prev_pos_cmd)

Current cycle: desired_direction = sign(next_target - current_pos_fb)

if desired_direction != last_cmd_direction && last_cmd_direction != 0:
    → direction reversal! activate backlash compensation
```

### 6.4 Compensation formula

On direction reversal, an extra compensation displacement is applied within a single compensation cycle:

```
if (last_direction > 0 && desired_direction < 0):  // positive→negative
    compensated_target = target + backlash_distance  // travel an extra segment in the positive direction

if (last_direction < 0 && desired_direction > 0):  // negative→positive
    compensated_target = target - backlash_distance  // travel an extra segment in the negative direction
```

Compensation is completed within a **single RT cycle** — the backlash distance is added to the target position as an extra displacement. The next cycle resumes normal motion (compensation is not re-applied until the next direction reversal).

```
Example: axis.0.backlash_distance = 0.05mm

  cycle n:    last_direction = +1, target = 20.00 → pos_cmd = 20.00
  cycle n+1:  direction = -1 (reversal!) → target = 19.95
              compensated = 19.95 + 0.05 = 20.00 → pos_cmd = 20.00  (compensation displacement)
  cycle n+2:  direction = -1 (same direction) → target = 19.90 → pos_cmd = 19.90  (normal)
```

**ponytail**: Phase 1 uses single-cycle one-shot compensation — assuming the backlash distance is smaller than the single-cycle displacement. When backlash > 1mm on large machines, multi-cycle amortization may be required, deferred to Phase 2.

### 6.5 Interaction between backlash and homing

During homing, the BACKOFF stage itself already compensates for backlash (see §4.2) — the `home_backoff_dist` movement after leaving the limit eliminates the lost motion introduced by the homing operation. Therefore, after homing completes, `axis.N.last_cmd_direction` is reset to zero, ensuring that the first motion after homing correctly triggers backlash compensation.

---

## 7. Axis Enable and State

### 7.1 Axis state Signals

Each axis exposes the following state Signals (written by the motion planner or the I/O mapping layer):

| Signal | Pin type | Writer | Description |
|--------|:---:|--------|------|
| `axis.N.enable` | Bool | Motion planner / G-code (M17) | Axis enable (servo power on) |
| `axis.N.homed` | Bool | Motion planner (on homing completion) | Axis homing completed flag |
| `axis.N.limit_pos` | Bool | I/O mapping layer (IoDriver) | Positive hard limit triggered |
| `axis.N.limit_neg` | Bool | I/O mapping layer (IoDriver) | Negative hard limit triggered |
| `axis.N.soft_limit_violated` | Bool | Motion planner | Soft limit violation (latched, cleared by Reset) |
| `axis.N.fault` | Bool | Motion planner / I/O mapping layer | Axis fault summary signal (OR of all fault sources) |
| `axis.N.pos_fb` | F64 | Servo driver | Encoder feedback position (mm) |
| `axis.N.vel_fb` | F64 | Servo driver | Encoder feedback velocity (mm/s) |

### 7.2 Axis group alarm state machine

The axis group aggregates the state of all member axes and produces axis-group-level alarm signals:

```
Axis group alarm state machine:

                    ┌──────────────────────────────────┐
                    │                                  │
                    ▼                                  │
  NORMAL ──► WARNING ──► ALARM ──► ESTOP              │
    ▲          │           │         │                  │
    │          │           │         │                  │
    └──────────┴───────────┴─────────┘                  │
             reset_alarm() or Supervisor RPC            │
```

| State | Trigger condition | System behavior |
|------|---------|---------|
| NORMAL | all axes `enable && homed && !fault` | normal G-code execution |
| WARNING | any axis `!homed` but `enable` | can move (manual mode before homing), max velocity limited |
| ALARM | any axis `fault` or `soft_limit_violated` | all axes `vel_cmd = 0`, motion stops, waiting for reset |
| ESTOP | external emergency stop signal `system.estop` | immediately cut all axis enable, independent of group state |

Alarm state aggregation logic:

```
group.N.alarm_state = ALARM   if any axis.N.fault
group.N.alarm_state = WARNING if any !axis.N.homed && no fault
group.N.alarm_state = NORMAL  otherwise
group.N.alarm_state = ESTOP   if system.estop (overrides all)
```

### 7.3 Fault source aggregation

`axis.N.fault` is the fault summary Signal, OR-aggregated from the following sources:

| Fault source | Signal | Source layer |
|--------|------|--------|
| Hard limit triggered | `axis.N.limit_pos \|\| axis.N.limit_neg` (runtime) | I/O mapping |
| Soft limit violation | `axis.N.soft_limit_violated` | Motion planner |
| Homing failure | homing state machine timeout | Motion planner |
| Servo alarm | `axis.N.servo_alarm` | I/O mapping (servo driver status input) |
| Following error exceeded | `\|pos_cmd - pos_fb\| > follow_error_max` | Motion planner |

---

## 8. Signal Naming Table

### 8.1 Complete axis control Signal table

The following lists all Signals involved in the axis group system. Naming follows the `component.interface.name` format agreed in D10, continuing the `axis.N.*` paradigm of `gcode-compiler-design.md`.

#### Motion commands (motion planner → servo driver)

| Signal | Type | Direction | Description |
|--------|:---:|:---:|------|
| `axis.0.pos_cmd` | F64 | Write | X axis target position (mm) |
| `axis.0.vel_cmd` | F64 | Write | X axis target velocity (mm/s) |
| `axis.0.enable` | Bool | Write | X axis enable |
| `axis.1.pos_cmd` | F64 | Write | Y axis target position (mm) |
| `axis.1.vel_cmd` | F64 | Write | Y axis target velocity (mm/s) |
| `axis.1.enable` | Bool | Write | Y axis enable |
| `axis.2.pos_cmd` | F64 | Write | Z axis target position (mm) |
| `axis.2.vel_cmd` | F64 | Write | Z axis target velocity (mm/s) |
| `axis.2.enable` | Bool | Write | Z axis enable |

#### Feedback signals (servo driver → motion planner)

| Signal | Type | Direction | Description |
|--------|:---:|:---:|------|
| `axis.0.pos_fb` | F64 | Read | X axis encoder feedback position (mm) |
| `axis.0.vel_fb` | F64 | Read | X axis encoder feedback velocity (mm/s) |
| `axis.0.servo_alarm` | Bool | Read | X axis servo driver alarm |
| `axis.1.pos_fb` | F64 | Read | Y axis encoder feedback position (mm) |
| `axis.1.vel_fb` | F64 | Read | Y axis encoder feedback velocity (mm/s) |
| `axis.1.servo_alarm` | Bool | Read | Y axis servo driver alarm |
| `axis.2.pos_fb` | F64 | Read | Z axis encoder feedback position (mm) |
| `axis.2.vel_fb` | F64 | Read | Z axis encoder feedback velocity (mm/s) |
| `axis.2.servo_alarm` | Bool | Read | Z axis servo driver alarm |

#### Limits and state (I/O mapping / motion planner)

| Signal | Type | Writer | Description |
|--------|:---:|--------|------|
| `axis.0.limit_pos` | Bool | IoDriver | X axis positive hard limit |
| `axis.0.limit_neg` | Bool | IoDriver | X axis negative hard limit |
| `axis.0.homed` | Bool | MotionPlanner | X axis homing completed |
| `axis.0.soft_limit_violated` | Bool | MotionPlanner | X axis soft limit violation |
| `axis.0.fault` | Bool | MotionPlanner | X axis fault summary |
| `axis.1.limit_pos` | Bool | IoDriver | Y axis positive hard limit |
| `axis.1.limit_neg` | Bool | IoDriver | Y axis negative hard limit |
| `axis.1.homed` | Bool | MotionPlanner | Y axis homing completed |
| `axis.1.soft_limit_violated` | Bool | MotionPlanner | Y axis soft limit violation |
| `axis.1.fault` | Bool | MotionPlanner | Y axis fault summary |
| `axis.2.limit_pos` | Bool | IoDriver | Z axis positive hard limit |
| `axis.2.limit_neg` | Bool | IoDriver | Z axis negative hard limit |
| `axis.2.homed` | Bool | MotionPlanner | Z axis homing completed |
| `axis.2.soft_limit_violated` | Bool | MotionPlanner | Z axis soft limit violation |
| `axis.2.fault` | Bool | MotionPlanner | Z axis fault summary |

#### Axis group state (motion planner → Supervisor / Studio)

| Signal | Type | Direction | Description |
|--------|:---:|:---:|------|
| `group.0.active_axes` | U32 | Write | Currently active axis bitmask (bit 0=X, bit 1=Y, bit 2=Z) |
| `group.0.active_plane` | U32 | Write | Current plane selection (0=G17 XY, 1=G18 ZX, 2=G19 YZ) |
| `group.0.active_work` | S32 | Write | Current work coordinate system number (54=G54, 55=G55, …) |
| `group.0.alarm_state` | U32 | Write | Alarm state code (0=Normal, 1=Warning, 2=Alarm, 3=EStop) |
| `group.0.homing_active` | Bool | Write | Any axis currently homing |
| `group.0.all_homed` | Bool | Write | All axes homing completed |
| `group.1.active_axes` | U32 | Write | Rotary axis group active axis bitmask |

#### System-level signals

| Signal | Type | Writer | Description |
|--------|:---:|--------|------|
| `system.estop` | Bool | IoDriver | Emergency stop button triggered (hardwired, highest priority) |
| `system.estop_ack` | Bool | Supervisor | Emergency stop acknowledge/reset |

### 8.2 Signal naming convention summary

| Rule | Example |
|------|------|
| Axis index starts from 0 | `axis.0` = X, `axis.1` = Y, `axis.2` = Z |
| Commands use the `_cmd` suffix | `pos_cmd`, `vel_cmd` |
| Feedback uses the `_fb` suffix | `pos_fb`, `vel_fb` |
| Boolean state uses the verb base form or an adjective | `enable`, `homed`, `fault` |
| Limits use `limit_{pos,neg}` | `limit_pos`, `limit_neg` |
| Axis groups use the `group.N.*` prefix | `group.0.alarm_state` |

---

## 9. HAL Protocol Integration

### 9.1 Signal communication modes

The axis group system communicates using only the **Signal** primitive — single-writer multi-reader, latest-value overwrite semantics:

- **Motion commands** (pos_cmd, vel_cmd, enable): written by the motion planner, read by the servo driver component
- **Feedback** (pos_fb, vel_fb, servo_alarm): written by the servo driver component, read by the motion planner
- **Limits** (limit_pos, limit_neg): written by IoDriver, read by the motion planner
- **State** (homed, fault, soft_limit_violated): written by the motion planner, read by Supervisor/Studio
- **Axis group state** (alarm_state, homing_active): written by the motion planner, read by Supervisor/Studio

RPC is not used for axis command synchronization — RPC's blocking semantics are incompatible with the RT thread. StreamChannel is not used — the axis state has only one latest value per cycle.

### 9.2 Timing within an RT cycle

The Signal read/write order of the axis group system within an RT cycle:

```
┌──────────────── RT Cycle ────────────────────┐
│                                               │
│  1. [Config Barrier] apply_pending_config()   │  ← axis group parameter changes take effect here
│                                               │
│  2. read_barrier()                            │
│                                               │
│  3. MotionPlanner.read():                     │
│     • read axis.N.pos_fb, vel_fb              │
│     • read axis.N.limit_pos, limit_neg        │
│     • read axis.N.servo_alarm                 │
│     • read system.estop                       │
│                                               │
│  4. MotionPlanner.update():                   │
│     • homing state machine evaluation (SEEK→LATCH→BACKOFF→DONE) │
│     • motion planning (next target position)  │
│     • backlash compensation                   │
│     • soft limit detection                    │
│     • state aggregation (homed, fault, alarm_state) │
│                                               │
│  5. MotionPlanner.write():                    │
│     • write axis.N.pos_cmd, vel_cmd           │
│     • write axis.N.enable                     │
│     • write axis.N.homed, fault               │
│     • write group.N.alarm_state               │
│                                               │
│  6. write_barrier()                           │
│                                               │
│  7. sleep_until(next_period)                  │
│                                               │
└───────────────────────────────────────────────┘
```

### 9.3 Config Barrier D17 and axis parameters

All axis group parameters are submitted to the `pending_config` queue via RPC and applied in batches at RT cycle boundaries (the `apply_pending_config()` stage):

| Parameter category | Example parameters | RPC method | Effective time |
|---------|---------|---------|---------|
| Homing parameters | home_search_vel, home_latch_vel, home_offset | `configureComponent("motion-planner", {axis.0.home_search_vel: 300.0})` | next RT cycle boundary |
| Soft limits | soft_limit_min, soft_limit_max, soft_limit_enable | `configureComponent("motion-planner", {axis.0.soft_limit_max: 200.0})` | next RT cycle boundary |
| Backlash | backlash_distance, backlash_enable | `configureComponent("motion-planner", {axis.0.backlash_distance: 0.05})` | next RT cycle boundary |
| Coordinate offsets | work_offsets.G54 | `configureComponent("motion-planner", {group.0.work_offsets.G54.z: -30.0})` | next RT cycle boundary |

**LockLevel constraints**:

| LockLevel | Allowed parameter changes |
|-----------|-------------|
| None / Load / Config | all parameters may be freely changed |
| Params | limited to soft_limit_min/max, home_offset, work_offsets (safety parameters) |
| Run | reject all parameter change RPCs (returns `LockLevelError`) |

At the `Run` level, even if the Supervisor issues a parameter change RPC, HalCore rejects it directly without enqueueing. This complements D17's Config Barrier — the Barrier guarantees mid-cycle safety, while LockLevel intercepts before the Barrier.

### 9.4 Safety of axis enable

The `axis.N.enable` signal has the highest priority — when `enable = false`, the servo driver should enter a free-wheeling state or a braking state. The motion planner automatically clears `enable` in the following situations:

- `system.estop = true`: emergency stop, all axes `enable = false`
- `group.N.alarm_state = ALARM`: alarm state, all axes in the group `enable = false`
- `axis.N.fault = true`: single-axis fault, that axis `enable = false` (other axes in the same group may remain enabled)

**ponytail**: Whether to auto re-enable after `enable = false` is decided by the Supervisor (manual via Studio or an automatic recovery policy). Phase 1 does not implement automatic recovery.

---

## 10. Limitations and Roadmap

### 10.1 Phase 1 scope

| Feature | Status | Description |
|------|:---:|------|
| Axis group definition (YAML → FlatBuffers) | ✅ | single axis group group.0, 3 axes (X/Y/Z) |
| Motion command Signals | ✅ | pos_cmd, vel_cmd, enable |
| Feedback Signals | ✅ | pos_fb, vel_fb |
| Homing sequence (SEEK→LATCH→BACKOFF→DONE) | ✅ | sequential homing, independent limits, no encoder index pulse |
| Soft limits | ✅ | per-axis min/max, auto-enabled after homing |
| Backlash compensation | ✅ | single-cycle one-shot compensation |
| Axis enable and fault | ✅ | fault aggregation, alarm state machine |
| Coordinate systems | ⚠️ limited | only G53 + G54 (zero offset). No G55-G59.3, no G92, no G43 |
| Multi-axis groups | ❌ | only group.0 |
| Rotary axes | ❌ | axis.3/4/5 indices reserved, Phase 2 |
| Plane selection | ⚠️ parsed | G17/G18/G19 are parsed by the G-code compiler, but the motion planner uses only G17 |
| Kinematic transforms | ❌ | trivial kinematics only |
| Encoder index pulse homing | ❌ | Phase 2 |
| Parallel homing | ❌ | Phase 2 |
| Following error detection | ❌ | Phase 2 |

### 10.2 Phase 2 roadmap

| Feature | Dependency |
|------|------|
| G55–G59.3 work coordinate systems | coordinate offset storage + G10 implementation |
| G43 tool length compensation | coordinate offsets + tool table |
| G92 global temporary offset | G-code compiler extension |
| G18/G19 plane arc interpolation | motion planner plane binding |
| Rotary axes (axis.3–axis.5) | axis group config extension + angular servo commands |
| Encoder index pulse assisted homing | `HOME_USE_INDEX` parameter + I/O mapping |
| Multi-axis parallel homing | `homing.parallel` parameter |
| Following error detection (`follow_error_max`) | `pos_cmd - pos_fb` comparison logic |
| G10 coordinate system data setting | coordinate offset RPC write |
| Axis group active switching | multi-axis-group state management |

### 10.3 Phase 3 roadmap

| Feature | Description |
|------|------|
| Kinematic transforms (Kinematics) | CoreXY, H-Bot, Delta, SCARA, 5-axis (trunnion/head-head) |
| `kinematics` field extension | `trivial` → `corexy` / `delta` / `scara`, etc. |
| Forward/inverse kinematic solving | Cartesian ↔ actuator space transform added to the motion planner pipeline |
| Rotary tool center point (RTCP) | 5-axis coordinated tool following |
| Multi-axis-group coordination | linear axis group + rotary axis group coordinated motion |
| G68/G69 coordinate system rotation | work coordinate system rotational transform |

### 10.4 Design decision records

| ID | Decision |
|----|------|
| AG1 | **An axis group is a motion planner layer concept**, not a HAL primitive — HAL sees only independent axis.N.* Signals |
| AG2 | **Signal-driven state machines** (homing/alarm/enable), no new RPC introduced for in-cycle operations |
| AG3 | **All axis parameter changes follow the D17 Config Barrier** — RPC submission, batch application at cycle boundaries |
| AG4 | **LockLevel Run rejects parameter changes** — axis group parameters cannot be modified during RT operation |
| AG5 | **Soft limits are enforced at the motion planner layer**, before the position update — on violation the current position is held unchanged |
| AG6 | **Backlash compensation is single-cycle one-shot compensation** (Phase 1), multi-cycle amortization deferred to Phase 2 |
| AG7 | **After homing DONE `last_cmd_direction` is reset to zero**, ensuring the first motion correctly triggers backlash compensation |
| AG8 | **`axis.N.fault` is a multi-fault OR aggregation** (limits + soft limits + homing timeout + servo alarm + following error) |
| AG9 | **The axis group alarm state machine has 4 states**: NORMAL → WARNING → ALARM → ESTOP (ESTOP has the highest priority) |
| AG10 | **Coordinate system transforms are performed in the motion planner**, not at the compiler layer — coordinate offset changes take effect through the Config Barrier |
| AG11 | **Phase 1 supports only G17 (XY)**, G18/G19 are parsed but not used by the motion planner |
| AG12 | **Phase 1 does not implement kinematic transforms** — `kinematics: trivial` is the only supported mode |

---

## Reference Documents

- `docs/modules/hal/hal-protocol-design.md` — HAL three communication primitives (Signal/StreamChannel/RPC), naming conventions
- `docs/modules/hal/config-barrier-design.md` — D17 Config Barrier and LockLevel design
- `docs/modules/hal/io-mapping-design.md` — I/O mapping layer, the Signal source of the limit switches
- `docs/modules/hal/error-model-design.md` — D46 error model, fault classification and escalation
- `docs/modules/cnc/gcode-compiler-design.md` — G-code compiler design, Signal naming paradigm
- `docs/reference/linuxcnc.md` — LinuxCNC HAL pins, `HOME_SEQUENCE`, homing parameter model
- `docs/reference/grbl.md` — GRBL limit system, soft limits, homing state machine, 9-state system state machine
- `docs/architecture.md` — OpenDIADS system architecture, RT thread scheduling, LinuxCNC HAL adaptation