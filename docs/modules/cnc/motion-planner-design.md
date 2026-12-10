# OpenDIADS Motion Planner (Motion Planner) Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-19
> Dependent decisions: D10 (communication protocol Signal/StreamChannel/RPC), D13 (hybrid thread scheduling), D17 (Config Barrier + LockLevel), D55 (G-code→HAL IR compilation strategy)
> Design goal: decompose the G1 target position into per-cycle position increments, and complete velocity-controlled motion from start to end within hundreds of scan cycles
> Reference projects: LinuxCNC (4-layer model UI→Task→Motion→HAL), GRBL (trapezoidal velocity profile + look-ahead planning), Klipper (look-ahead queue + trapq + itersolve)

---

## 1. Overview

### 1.1 Position of the motion planner in OpenDIADS

The OpenDIADS Runtime is a scan-cycle engine, with a default cycle of 10ms. The G-code compiler compiles motion instructions (G0/G1) into the IR instruction stream in HalProgram; the motion planner's responsibility is to compute the per-cycle target position increment during the **execution phase** of these instructions (rather than the compilation phase).

**Core function**: receive the motion blocks (motion block) produced by G-code compilation, compute a trapezoidal velocity profile for each motion block, and output position command Signals cycle by cycle within hundreds of RT cycles.

```
┌─────────────────────────────────────────────────────────────────┐
│                    OpenDIADS CNC data flow                       │
│                                                                 │
│  G-code text → G-code Compiler → HalProgram (IR)                │
│                                       │                         │
│                                       ▼                         │
│  HalProgram → HAL VM → motion block Signal                      │
│                                       │                         │
│                                       ▼                         │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │            Motion Planner (this design)                 │   │
│  │                                                         │   │
│  │  ┌──────────────┐  ┌───────────────┐  ┌─────────────┐  │   │
│  │  │ Look-ahead    │  │ Trajectory    │  │ Axis Output  │  │   │
│  │  │ Ring Buffer   │→ │ Generator     │→ │ Signals      │  │   │
│  │  │ (G64 blending)│  │ (trapezoid/S-curve) │ (F64 pos/vel)│  │   │
│  │  └──────────────┘  └───────────────┘  └──────┬──────┘  │   │
│  └───────────────────────────────────────────────┼────────┘   │
│                                                   │             │
│                                                   ▼             │
│  motion.axis.{n}.pos(F64) → PID Controller → StepGen Output     │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 1.2 Reference architecture: the Motion layer within the LinuxCNC 4-layer model

LinuxCNC divides the CNC system into four layers; the motion planner sits in the **Motion controller (EMCMOT)**:

| Layer | Name | Real-time | Mapping in OpenDIADS |
|----|------|:---:|------|
| UI layer | GUI (Axis, Gmoccapy, QtVCP) | non-real-time | Studio IDE |
| Task layer | EMCTASK — G-code parsing and task coordination | non-real-time | G-code Compiler |
| **Motion layer** | **EMCMOT — trajectory planning, look-ahead, PID** | **RT thread (SCHED_FIFO)** | **Motion Planner (this document)** |
| HAL layer | Pins + Signals + Functions | RT + user space | HAL Signal System |

The EMCMOT of LinuxCNC is the computational core of the entire system, bearing three major duties: trajectory planning (trapezoidal generator), look-ahead, and PID closed-loop. OpenDIADS splits these three into independent modules — the Motion Planner is responsible only for trajectory planning and look-ahead, while PID acts as an independent Component communicating with the Planner via Signal.

### 1.3 Design constraints and assumptions

| Constraint | Description |
|------|------|
| **Cycle time** | default 10ms, configurable to 1ms (servo thread). The motion planner relies entirely on cycle time to compute position increments |
| **Scan cycle model** | each cycle the Planner executes during the `update()` phase of the RT thread (see thread-scheduling-design.md §3.2) |
| **Phase 1 strategy** | IR-based per-cycle stepping: `step = feedrate × cycle_time`, cycle-boundary output |
| **Phase 2 upgrade** | Runtime co-processor mode: the motion planner is independent of the scan cycle and outputs positions at a higher frequency (e.g., 1ms) |
| **Config Barrier** | all motion parameters (acceleration, max velocity, look-ahead depth) applied at RT cycle boundaries (D17) |

### 1.4 Phase 1 implementation strategy: HalProgram generator mode

In Phase 1 the motion planner does not exist as an independent Runtime Component, but is provided to various compilers as a **HalProgram generator crate** (`openDIADS-cnc-motion`).

**Data flow**: G-code/ST/FBD Compiler → openDIADS-cnc-motion::generate_trapezoidal_program() → HalProgram (IR instructions + Signal bindings) → HAL VM → axis.N.pos Signal

**Rationale for choice**:

- The Phase 1 compiler has already achieved 6 source languages via HalProgram generator mode. The motion planner follows this mode, with zero architectural change
- The trapezoidal profile is executed via VM register arithmetic (Mul/Add/Sub/Cmp/JumpIf); the Engine does not need to perceive motion semantics
- The independent crate decouples motion logic from compiler languages. The ST/FBD compiler (for IEC 61131-3 motion function blocks such as MC_MoveAbsolute) can directly reuse `generate_trapezoidal_program()`
- When upgrading to Phase 2, a new Runtime Component can directly replace the crate's HalProgram generator — the interface is unchanged, only the implementation layer switches

**Known limitations** (deliberately accepted in Phase 1):

- No look-ahead: each G1 segment independently computes its trapezoidal profile, with inter-segment velocity accelerating from 0 to 0
- No path blending: G61/G64 do not take effect, and motion stops completely at corners
- dt defaults to 10ms (overridable via TrapezoidalProfile.dt)
- The trapezoidal profile logic is still interpreted and executed by the VM, not native Rust. Precision is insufficient for high-speed CNC (>1000mm/s)
---

## 2. Trapezoidal Velocity Profile

### 2.1 Profile definition

The trapezoidal velocity profile is the standard motion curve of industrial CNC, decomposing the distance `S` of a motion segment into three stages:

```
            velocity
              │
   nominal_v ─┤        +──────────────+
              │        /                \
              │       /                  \
              │      /                    \
entry_v ──────┤─────+                      +────── exit_v
              │
              │← accel →←── cruise ──→← decel →
              │         plateau              │
              └────────────────────────────────────→ time
```

Distance computation for the three stages:

- **Acceleration stage distance**: <code>D<sub>accel</sub> = (v<sub>nominal</sub><sup>2</sup> − v<sub>entry</sub><sup>2</sup>) / (2 × a)</code>
- **Deceleration stage distance**: <code>D<sub>decel</sub> = (v<sub>nominal</sub><sup>2</sup> − v<sub>exit</sub><sup>2</sup>) / (2 × a)</code>
- **Cruise stage distance**: <code>D<sub>cruise</sub> = S − D<sub>accel</sub> − D<sub>decel</sub></code>

**Triangular profile** (segment too short to reach nominal velocity): when <code>D<sub>accel</sub> + D<sub>decel</sub> > S</code>, the profile degenerates to pure acceleration → immediate deceleration. GRBL uses `intersection_distance()` to compute the intersection velocity `v_intersection`:

<code>v<sub>intersection</sub> = sqrt((2 × a × S + v<sub>entry</sub><sup>2</sup> + v<sub>exit</sub><sup>2</sup>) / 2)</code>

### 2.2 Per-cycle position decomposition

The motion planner executes the following computation in each RT cycle `update()`:

```
Given: motion block = {entry_v, nominal_v, exit_v, accel, total_distance}
      cycle_time = 10ms (configurable)

Each cycle:
  1. Compute current desired velocity v_target(t):
     - acceleration stage: v(t) = v_entry + a × t
     - cruise stage: v(t) = v_nominal
     - deceleration stage: v(t) = v_nominal − a × (t − t_decel_start)
  2. Position increment: Δpos = v_target(t) × cycle_time
  3. Accumulate position: pos = pos + Δpos
  4. Publish Signal: motion.axis.{n}.pos = pos
```

**Key assumption**: in Phase 1, the cycle time (`cycle_time`) is fixed and deterministic. The step generator (StepGen Component) reads `motion.axis.{n}.pos` and re-decomposes it according to its own step pulse resolution (microsteps/mm).

### 2.3 Motion block parameter table

| Parameter | Type | Source | Description |
|------|------|------|------|
| entry_velocity | F64 | Look-ahead (previous block's `exit_velocity`) | mm/s |
| `nominal_velocity` | F64 | G-code F parameter (limited to axis max velocity) | mm/s |
| `exit_velocity` | F64 | Look-ahead (next block's `entry_velocity`) | mm/s |
| `acceleration` | F64 | axis configuration (minimum of all participating axes) | mm/s² |
| `total_distance` | F64 | G-code compiler computation (start→end Euclidean distance) | mm |
| `start_position` | F64[6] | current axis position (previous block endpoint) | mm |
| `target_position` | F64[6] | G-code target coordinate | mm |

**Multi-axis composite acceleration**: when a motion segment involves N axes, the composite acceleration `a_synthetic = min(axis[0].accel, axis[1].accel, …, axis[N-1].accel)`. The projection ratio of each axis along the composite path is determined by the start→end vector.

### 2.4 Trapezoidal profile vs. GRBL

GRBL's `calculate_trapezoid_for_block()` computes trapezoidal parameters in the step space (step count):

| Parameter | GRBL (step space) | OpenDIADS (distance space) |
|------|:---:|:---:|
| Acceleration stage length | `accelerate_steps` | `D_accel` (mm) |
| Cruise stage length | `plateau_steps` | `D_cruise` (mm) |
| Deceleration stage length | `decelerate_steps` | `D_decel` (mm) |
| Total segment length | `step_event_count` | `total_distance` (mm) |
| Rate conversion | steps/min → steps/s | mm/min → mm/s |

OpenDIADS's advantage in distance-space computation: avoids re-baking profile parameters when the step pulse resolution (microsteps/mm) changes. The StepGen Component performs the mm → step pulse conversion itself after obtaining the `motion.axis.{n}.pos` Signal.

---

## 3. S-Curve Velocity Profile

### 3.1 Limitations of the trapezoidal profile

The trapezoidal profile has an **acceleration discontinuity** (jerk = da/dt → ∞) at the start/end of acceleration and deceleration, causing mechanical shock and vibration. High-end industrial CNC uses S-curves to keep jerk finite.

```
            velocity                          jerk
              │                                │
              │       ┌──────────┐             │  +j_max ─┐
              │      /            \            │          │
              │     /              \           │          │         ┌───────
              │    /                \          │          └─────────┘
              │   /                  \         │
              └──┘                    └─────── │─────────────────────→ time
                ↑← 7-phase profile →↑         │          ┌─────────┐
                                               │          │
                                               │  ────────┘         └───────
                                               │  -j_max            ┌───────
```

### 3.2 7-phase profile

The S-curve extends the trapezoidal profile's 3 phases into 7 phases, with constant jerk (+j_max, 0, or −j_max) in each phase:

| Phase | Name | jerk | Acceleration change | Description |
|------|------|:---:|------|------|
| 1 | Jerk-up | +j_max | 0 → +a_max | acceleration grows linearly from 0 to a_max |
| 2 | Constant accel | 0 | +a_max (constant) | continues accelerating at max acceleration |
| 3 | Jerk-down | −j_max | +a_max → 0 | acceleration decreases to 0, velocity reaches nominal_v |
| 4 | Constant velocity | 0 | 0 | constant-speed cruise |
| 5 | Jerk-down | −j_max | 0 → −a_max | deceleration begins |
| 6 | Constant decel | 0 | −a_max (constant) | continues decelerating at max deceleration |
| 7 | Jerk-up | +j_max | −a_max → 0 | deceleration returns to 0, velocity reaches exit_v |

**Triangular S-curve**: when the segment is too short to reach a_max, phase 2 and/or phase 6 disappear, and the profile degenerates to 5 phases or 3 phases.

### 3.3 Phase 1 strategy: linear segment approximation

S-curve computation involves cubic polynomials (jerk integration). In the Phase 1 IR per-cycle stepping model the **real-time computational complexity is acceptable** — each cycle only needs to compute `v(t) = ∫a(t)dt`. But to avoid over-engineering Phase 1:

| Phase | Profile model | Implementation |
|:---:|------|------|
| **Phase 1** | **Trapezoidal profile** | per-cycle linear interpolation: `v(t) = v_prev + a × cycle_time` |
| **Phase 2** | **S-curve (7 phases)** | Runtime co-processor independent computation (not bound by scan cycle) |
| **Phase 3** | **Adaptive jerk** | dynamically compute j_max based on axis stiffness and load mass (requires frequency response test) |

**Phase 1 trade-off rationale**: the trapezoidal profile covers over 90% of industrial scenarios (GRBL, Klipper, Marlin all default to the trapezoidal profile). The S-curve's mechanical-shock difference at a 10ms scan cycle is imperceptible — step pulses reaching the physical axis have already been smoothed naturally by the step driver + micro-stepping + motor inductance filtering. The S-curve's value becomes greater when introduced at the Runtime co-processor (1ms or higher frequency) stage.

---

## 4. Look-ahead Planning

### 4.1 Problem: consequences of no look-ahead

A motion planner without look-ahead decelerates to 0 when facing the following G-code sequence:

```gcode
G1 X10 Y0 F6000   ; long straight path, expected to run at 6000 mm/min
G1 X10 Y10 F6000  ; 90° corner — must decelerate to pass
G1 X20 Y10 F6000  ; another straight path
```

No look-ahead: each segment is planned independently → `exit_v = 0` at segment boundaries → each segment goes through full accel→cruise→decel. Total motion time is roughly **3-5 times** the look-ahead version.

### 4.2 Core of look-ahead planning

**Common mode of GRBL / Klipper**: two-pass traversal to optimize the connection velocity between motion blocks:

```
┌────────────────────────────────────────────┐
│         Look-ahead Ring Buffer (N blocks)   │
│                                            │
│  [Block 0] ← [Block 1] ← ... ← [Block N]  │
│     │            │                │        │
│     └────────────┴────────────────┘        │
│              Reverse Pass                  │
│    (backward traversal from the last block, computing max entry velocity) │
│                                            │
│     ┌────────────┬────────────────┐        │
│     │            │                │        │
│     └────────────┴────────────────┘        │
│              Forward Pass                  │
│    (forward traversal from the first block, correcting acceleration feasibility) │
└────────────────────────────────────────────┘
```

#### Reverse Pass (backward traversal)

Traverse from the last block back to the first; constraint: each block's `entry_v` must satisfy that the distance to decelerate from `entry_v` to the next block's `entry_v` does not exceed the current block's total distance:

<code>entry_v<sub>max</sub>[i] = min( nominal_v[i], sqrt(exit_v[i+1]<sup>2</sup> + 2 × a × S[i]) )</code>

#### Forward Pass (forward traversal)

Traverse from the first block to the last; constraint: each block's `exit_v` must satisfy that the distance to accelerate from `entry_v` to `exit_v` does not exceed the current block's total distance:

<code>exit_v<sub>max</sub>[i] = min( entry_v[i+1], sqrt(entry_v[i]<sup>2</sup> + 2 × a × S[i]) )</code>

**Final per-block velocity**: `entry_v[i] = min(reverse_pass_entry[i], forward_pass_entry[i])`

### 4.3 Corner Velocity

The core value of look-ahead planning lies in computing the **corner velocity** between consecutive motion segments — i.e., the previous segment's `exit_v` = the next segment's `entry_v` = `v_corner`.

#### Corner velocity based on turn radius

For the G64 continuous path mode, the corner velocity is determined by the **centripetal acceleration constraint**:

<code>v<sub>corner</sub> = sqrt(a<sub>max</sub> × r<sub>turn</sub>)</code>

where `r_turn` is the turn radius, computed from the **path angle θ** between adjacent segments and the **allowed max path deviation δ** (corner tolerance):

<code>r<sub>turn</sub> = δ × (1 − cos(θ)) / sin(θ)</code>

The path angle θ is computed from the dot product of the two segments' direction vectors:

<code>cos(θ) = (v<sub>1</sub> · v<sub>2</sub>) / (|v<sub>1</sub>| × |v<sub>2</sub>|)</code>

#### Klipper square_corner_velocity model

Klipper uses a more simplified model, directly specifying the upper limit of corner velocity:

```yaml
square_corner_velocity: 5.0  # mm/s — max pass-through velocity at 90° corner
```

Corner velocity <code>v<sub>corner</sub>(θ) = min( nominal_v × sin(θ/2), square_corner_velocity × f(θ) )</code>

OpenDIADS Phase 1 adopts this simplified model; Phase 2 introduces the full turn radius computation.

### 4.4 Ring Buffer design

Look-ahead planning uses a ring buffer to store motion blocks, avoiding triggering a full two-pass traversal on every G-code line:

| Parameter | Phase 1 default | Description |
|------|:---:|------|
| Buffer count (N) | 16 | borrowed from GRBL. 16 blocks is enough to cover the vast majority of complex G-code paths |
| Recompute trigger | new block enqueued | only needs to run reverse pass on the new block and its predecessor |
| Look-ahead time window | N × (S/v_nominal) | typically about 100-500ms look-ahead |
| Memory usage | 16 × about 128 bytes = 2KB | motion block struct is compact (F64 × 6 coordinates + F64 × 4 velocities + flags) |

**Interaction between ring buffer and Config Barrier**: the look-ahead buffer sits inside the Motion Planner Component; modifying look-ahead parameters (buffer size, square_corner_velocity) takes effect at the next cycle boundary via RPC → Config Barrier.

### 4.5 Comparison with Klipper Look-ahead

| Feature | Klipper | OpenDIADS Phase 1 |
|------|------|------|
| Look-ahead position | host (Python/C helpers) | Runtime RT thread |
| Data queue | trapq (C, linked list) | Ring Buffer (fixed array) |
| Step timing solver | itersolve (Secant Method) | none (Phase 1 uses constant-step) |
| Min look-ahead distance | 0.5-1.0s move time (configurable) | 16 blocks |
| junction computation | `calc_junction(prev_move)` | `accel_from_turn_radius(θ, δ)` |

---

## 5. Path Blending

### 5.1 Exact stop vs. continuous path

| Mode | G-code | Behavior |
|------|--------|------|
| **Exact Stop** | G61 | completely stop at the end of each motion segment (`exit_v = 0`), ensuring accurate arrival at the target point |
| **Exact Path** | G61.1 | path with no deviation, segments are continuous but velocity may drop to 0 |
| **Continuous Path** | **G64** | allow path deviation δ, no deceleration between segments (or decelerate to corner velocity), maximizing throughput |

G64 is the most commonly used mode in actual production (LinuxCNC default mode), and is also the default path mode of OpenDIADS look-ahead planning.

### 5.2 G64 path blending parameters

```yaml
G64 P{Q}:
  P: path deviation tolerance (corner tolerance), unit
     default: P0.0 (no deviation tolerance → degrades to G61)
  Q: look-ahead distance, uses default look-ahead depth when unspecified

Examples:
  G64 P0.05     # allow up to 0.05mm path deviation from the programmed path
  G64 P0.1 Q100 # allow 0.1mm deviation, look ahead at least 100mm
```

**G64 + corner velocity coordination**:

- **Large corner (θ ≈ 90°)**: δ limits the corner velocity → significant deceleration at segment boundaries
- **Small corner (θ ≈ 5°)**: δ allows high corner velocity → almost no deceleration, smooth path transition
- **Straight line (θ = 0°)**: zero corner → `v_corner = v_nominal`, seamless transition

### 5.3 Path deviation constraint

When G64 specifies a `P` value, the upper limit of corner velocity must satisfy:

<code>v<sub>corner</sub> ≤ sqrt( a<sub>max</sub> × δ × (1 − cos(θ)) / sin(θ) )</code>

**Physical meaning**: the faster the corner velocity, the more the tool/spindle cannot accurately follow the programmed path due to inertia, and the larger the resulting path deviation `δ_actual`. The constraint ensures `δ_actual ≤ δ`.

### 5.4 Phase 1 path blending strategy

| Mode | Support | Behavior |
|------|:---:|------|
| G61 (Exact Stop) | ✅ | each block `exit_v = 0`, no look-ahead optimization |
| G64 (Continuous Path) | ✅ | default mode enabled by look-ahead planning |
| G64 P{Q} | ✅ | supports corner tolerance prefix |
| G64 dynamic blending | 🟡 Phase 2 | adaptively adjust δ according to path curvature |

Path blending introduces no new communication protocol — the look-ahead results are written to the motion block's `entry_velocity` / `exit_velocity`, passed through the existing Signal interface.

---

## 6. Multi-axis Synchronization

### 6.1 Axis coordination model

The core challenge of CNC motion planning is multi-axis **synchronization** — all participating axes must reach their respective target positions at the same instant. OpenDIADS adopts the **master time axis** model:

```
All participating axes share the same trapezoidal profile.
Composite distance S_synthetic = sqrt(Σ(delta_i²))
Composite velocity v_synthetic(t) = trapezoid_profile(t, S_synthetic, ...)
Per-axis position: pos_i(t) = start_i + (delta_i / S_synthetic) × ∫v_synthetic(t)dt
```

### 6.2 3-axis + rotary axis coordination

OpenDIADS Phase 1 supports standard 3-axis Cartesian motion + 1 rotary axis (A/B/C):

| Axis | Type | Coordinate unit | Velocity unit |
|----|------|------|------|
| X, Y, Z | linear | mm | mm/s |
| A, B, C | rotary | degree (°) | °/s |

**Separate computation of rotary axes**: the acceleration dimension of rotary axes differs from linear axes (mm/s² vs °/s²); when participating in composite computation they use **time synchronization** rather than distance synchronization:

- Linear axes compose a parallelogram profile (taking the worst-case axis acceleration)
- Rotary axes independently compute their own trapezoidal profiles with the same time parameters
- All axes complete at the same `t_start`, `t_accel_end`, `t_decel_start`, `t_end` time nodes

### 6.3 6-axis coordination (Phase 2+)

6-axis synchronization (3 linear + 3 rotary) is used for 5-axis CNC machining and industrial robot kinematics:

```
Linear axis group: X, Y, Z
Rotary axis group: A (around X), B (around Y), C (around Z)
or Stewart platform parallel kinematics
```

| Phase | Axes | Kinematics | Description |
|:---:|:---:|------|------|
| Phase 1 | 3 + 1 | Cartesian + independent rotary | standard 3-axis milling machine + rotary table |
| Phase 2 | 6 | forward/inverse kinematics | 5-axis machining + SCARA/Delta robot |
| Phase 3 | 6+ | custom kinematics modules | parallel mechanism (Stewart) + redundant axes |

### 6.4 Multi-axis Signal layout

Each axis exposes its state via an independent Signal group:

```yaml
motion.axis.x.pos:       F64  # X axis current position (mm)
motion.axis.x.velocity:  F64  # X axis current velocity (mm/s)
motion.axis.x.target:    F64  # X axis current segment target position (mm)
motion.axis.x.enable:    Bool # X axis enabled
motion.axis.y.pos:       F64  # Y axis ...
# ... and so on
motion.planner.active:   Bool # whether the Planner is executing motion
motion.planner.line:     U32 # currently executing line number (G-code line number)
```

---

## 7. Runtime Integration

### 7.1 Motion block Signal interface

The Motion Planner communicates with other Runtime components through the HAL Signal interface. Motion blocks enter the Planner through the following Signal groups:

```yaml
# published once per motion segment (G-code compiler → Motion Planner)
motion.block_ready:          U8    # new block ready flag (non-zero = ready)
motion.block.entry_velocity: F64   # entry velocity (mm/s)
motion.block.nominal_velocity: F64  # nominal velocity (mm/s)  
motion.block.exit_velocity:  F64   # exit velocity (mm/s)
motion.block.acceleration:   F64   # segment acceleration (mm/s²)
motion.block.start_x:        F64   # X start (mm)
motion.block.start_y:        F64   # Y start (mm)
motion.block.target_x:       F64   # X target (mm)
motion.block.target_y:       F64   # Y target (mm)
# ... start_z / target_z / start_a / target_a and other extended axes

# feedback (Motion Planner → Runtime)
motion.block.ack:            U8    # block accepted (echo block_ready)
motion.block.complete:       U8    # block execution complete (1 = done)
motion.cycle.progress:       F64   # current block completion progress (0.0~1.0)
```

**Handshake protocol**:

```
1. G-code compiler: write {entry_v, nominal_v, exit_v, accel, start_*, target_*}
2. G-code compiler: set motion.block_ready = 1
3. Motion Planner: read block_ready → copy parameters to internal ring buffer → set block.ack = block_ready
4. G-code compiler: upon seeing ack == 1 → prepare next block
5. Motion Planner: upon completion set motion.block.complete = 1
```

### 7.2 Config Barrier integration (D17)

All motion planner configuration parameters are batch-applied at cycle boundaries via the Config Barrier, ensuring **never mid-cycle injection**:

```yaml
# motion planner configurable parameters (RPC → Config Barrier → effective at cycle boundary)
motion.config.max_velocity:        F64   # global max velocity (mm/s)
motion.config.default_acceleration: F64  # default acceleration (mm/s²)
motion.config.corner_tolerance:    F64   # G64 path deviation tolerance (mm)
motion.config.square_corner_velocity: F64 # simplified corner velocity (mm/s)
motion.config.lookahead_blocks:    U32   # look-ahead buffer block count (1-64)
```

**LockLevel constraints**:

| LockLevel | Config change | Behavior |
|-----------|:---:|------|
| Config | ✅ allowed | parameters take effect at the next cycle boundary |
| `Setup` | ✅ allowed | same as Config |
| `Run` | ❌ forbidden | RPC directly returns `ERR_LOCKED` |
| `Emergency` | ❌ forbidden | only emergency stop RPC allowed |

### 7.3 RT thread integration

The Motion Planner registers to the RT thread as a HalComponent (see thread-scheduling-design.md §3.2):

```yaml
# threads.yaml
threads:
  - name: motion-thread
    period_us: 1000          # 1ms (high-speed servo thread)
    priority: 55             # SCHED_FIFO 55
    cpu_affinity: [2]
    functions:
      - component: motion-planner
        phase: update          # execute only in the update phase
      - component: pid-loop-x
        phase: update
        after: ["motion-planner.update"]   # PID reads the position Signal output by the Planner
      - component: pid-loop-y
        phase: update
        after: ["motion-planner.update"]
      - component: pid-loop-z
        phase: update
        after: ["motion-planner.update"]
```

**Execution order**: Motion Planner `update()` → PID loop `update()` → StepGen `write()`. The Planner's `update()` executes after `read_barrier()` and before `write_barrier()`, sharing the same cycle with other Update-phase Components.

### 7.4 Relationship with the scan-cycle engine

In the Phase 1 IR stepping model, the G-code compiler has already expanded motion instructions into IR instructions such as `STEP_X / STEP_Y / SET_POS`. The Motion Planner takes effect in the following scenarios:

1. **Pure G1 path**: if the G-code compiler chooses the "deferred planning" mode (passing motion block parameters to the Motion Planner via Signal instead of compiling to IR stepping loops), the Planner takes over per-cycle computation
2. **G64 path blending**: complex paths needing look-ahead optimization are handled by the Planner rather than the compiler
3. **Runtime dynamic override**: the user adjusts feedrate in real time via the Feed Override knob, and the Planner responds within the cycle

**Boundary between compile-time and run-time planning**:

| Scenario | Planning location | Reason |
|------|:---:|------|
| Simple straight line (G1 without G64) | G-code Compiler (compile-time) | trapezoidal profile parameters fully known |
| Continuous path (G64) | Motion Planner (run-time) | needs multi-segment look-ahead, corner velocity computation |
| Rapid positioning (G0) | G-code Compiler (compile-time) | directly writes the target position, no planning needed |
| Feed Override | Motion Planner (run-time) | responds to ratio changes within the cycle |

---

## 8. Real-time Analysis

### 8.1 Cycle time budget

The Motion Planner executes in the `update()` phase of the RT thread and must complete within the allocated time budget:

| Operation | Typical cost (1ms cycle) | Typical cost (10ms cycle) | Note |
|------|:---:|:---:|------|
| Read motion block signal | < 0.1μs | < 0.1μs | Signal read is a shared-memory pointer dereference |
| Ring buffer enqueue (1 block) | ~0.5μs | ~0.5μs | fixed-size array write |
| Reverse Pass (16 blocks) | ~3μs | ~3μs | two-pass floating-point multiply + sqrt |
| Forward Pass (16 blocks) | ~3μs | ~3μs | same as above |
| Trapezoidal profile update (1 block) | ~1μs | ~1μs | add/sub + multiply |
| Axis position Signal publish (6 axes) | ~0.3μs | ~0.3μs | shared-memory write |
| **Motion Planner total** | **~8μs** | **~8μs** | |
| RT thread total budget (incl. PID+StepGen) | **~200μs** | **~2ms** | 20% of the 1ms cycle, 20% of the 10ms cycle |

**Conclusion**: in the 1ms RT thread, the Motion Planner occupies only about 4% of the time budget, leaving ample margin.

### 8.2 SCHED_FIFO priority planning

| Thread | Cycle | Priority | CPU | Description |
|------|:---:|:---:|:---:|------|
| safety-thread | 5ms | 60 (highest) | CPU 4 | safety monitor has highest priority |
| motion-thread | 1ms | 55 | CPU 2 | Motion Planner + PID + StepGen |
| servo-thread | 1ms | 50 | CPU 3 | other servo components (encoder readback, etc.) |
| plc-scan-thread | 10ms | 45 | CPU 0-1 | PLC logic scan |

### 8.3 Look-ahead depth vs. memory trade-off

| Look-ahead blocks (N) | Look-ahead window (typical) | Memory | Planning quality | Applicable scenario |
|:---:|------|:---:|:---:|------|
| 8 | ~50-250ms | 1KB | fair | simple contour (rectangle, circle) |
| 16 | ~100-500ms | 2KB | good | standard CNC machining (default) |
| 32 | ~200ms-1s | 4KB | excellent | complex 3D surface finishing |
| 64 | ~400ms-2s | 8KB | best | high-speed machining + dense curvature change |

**Memory constraint**: Phase 1 defaults to 16 blocks (2KB), which fits within the pre-allocated RT thread memory. N=64 on RAM-constrained embedded MCUs may require dynamic allocation, listed for Phase 2 evaluation.

### 8.4 Overrun protection

When the Motion Planner's computation time exceeds the cycle budget:

1. **Skip late cycles** — catch up to the current time (consistent with thread-scheduling-design.md §3.4)
2. **ALARM Signal** — `motion.planner.overrun` set to `Bool(true)`
3. **Degradation strategy** — the Planner automatically switches to G61 Exact Stop mode (disabling look-ahead), reducing computational load
4. **Recovery condition** — after 10 consecutive cycles without overrun, automatically restore G64

---

## 9. Limitations and Roadmap

### 9.1 Phase 1 scope

| Limitation | Description | Mitigation |
|------|------|------|
| **Trapezoidal profile only** | no S-curve jerk control | microstep smoothing of the step driver + natural motor inductance filtering |
| **10ms position update** | scan cycle frequency cap | independent 1ms motion-thread provides higher frequency output |
| **Look-ahead 16 blocks** | no adaptive depth | G64 Q parameter lets the user manually increase |
| **Cartesian only** | no parallel kinematics | 3+1 axes covers 80%+ of industrial scenarios |
| **No feed-per-revolution** | spindle synchronization missing | Phase 2 adds spindle encoder readback |
| **Single-thread planning** | Planner is not multi-threaded | computational load is small enough (8μs/cycle), no parallelism needed |
| **No dynamic acceleration** | acceleration fixed to axis configuration | Phase 2 adds load adaptation |

### 9.2 Roadmap

```
Phase 1 (current)              Phase 2                     Phase 3
═══════════════               ═══════════════               ═══════════════

Trapezoidal profile           S-curve (7 phases)           adaptive jerk
per-cycle IR stepping         Runtime co-processor         FPGA accelerator
Ring Buffer (16)              adaptive look-ahead depth    unlimited look-ahead
G64 simplified corner velocity full turn radius computation real-time curvature analysis
3 + 1 axes                    6-axis full coordination     parallel kinematics
single-segment trapezoid      inter-segment overlap accel  optimal time trajectory
```

#### Phase 2: Runtime Co-processor

Phase 2 upgrades the Motion Planner from the RT thread's `update()` function to an independent co-processor process:

- **Independent frequency**: not bound by the scan cycle, runs independently at 1ms (or higher) frequency
- **Direct HAL access**: directly read/write Signals via shared memory, bypassing the cycle barrier
- **Look-ahead enhancement**: adaptive look-ahead depth (dynamically adjusted according to path curvature)
- **S-curve**: 7-phase jerk-limited profile, eliminating acceleration discontinuity
- **Helical interpolation (G2/G3)**: arc→helical motion supported at the Planner layer (Phase 1 is handled by the G-code compiler)

#### Phase 3: Advanced Kinematics

- **Parallel robot kinematics**: Stewart platform, Delta robot
- **Optimal time trajectory**: compute the time-optimal trajectory under acceleration and jerk constraints
- **FPGA acceleration**: offload trajectory generation to an FPGA hardware accelerator (e.g., Mesa card)
- **Real-time curvature analysis**: continuous look-ahead + dynamic G64 deviation tolerance

### 9.3 Differences vs. reference systems

| Feature | LinuxCNC | GRBL | Klipper | OpenDIADS Phase 1 |
|------|------|------|------|------|
| Profile type | trapezoid | trapezoid | trapezoid | trapezoid |
| Look-ahead algorithm | T_P (task plane) | Reverse+Forward Pass | Look-ahead Queue | Reverse+Forward Pass |
| Execution model | RT thread C function | interrupt ISR | host Python + MCU C | RT thread Rust Component |
| Planning space | distance space | step space (steps) | distance space + time space | distance space |
| Path blending | G61/G64 (P) | Junction deviation | square_corner_velocity | G64 P + square_corner_velocity |
| Max axes | 9 axes | 3 axes (6 axes grblHAL) | depends on kinematics | 3 + 1 (Phase 1) → 6 (Phase 2) |
| Parameter change | halcmd at run-time | EEPROM re-read (compile-time) | printer.cfg reload | RPC → Config Barrier |
| Language | C | C | Python + C | Rust |

---

## 10. Design Decision Records

| Decision | Rationale |
|------|------|
| **Phase 1 uses trapezoidal profile** | covers 90%+ of industrial scenarios. GRBL/Klipper/Marlin default to trapezoid. At 10ms cycles the S-curve shock difference is imperceptible |
| **Look-ahead uses Reverse+Forward Pass** | the two-pass traversal algorithm validated by GRBL is mature, simple to implement, and deterministically auditable |
| **Distance-space planning** | avoids re-baking profile parameters when the step pulse resolution changes. The step generator independently completes the mm→step conversion |
| **Signal interface rather than memory sharing** | consistent with the HAL protocol design (D10); the Motion Planner communicates with other Components via standard Signal |
| **Config Barrier protects all parameters** | required by D17. Parameters must not change within an RT cycle, preventing mid-cycle injection |
| **motion-thread independent of the scan cycle** | motion control requires higher frequency (1ms vs 10ms). Borrowed from the independent RT thread mode of ROS2 control (D13) |
| **Corner velocity uses square_corner_velocity simplification** | the practical model validated by Klipper. Phase 2 upgrades to full turn radius computation |
| **No 4th communication protocol introduced** | the existing Signal/StreamChannel/RPC three protocols orthogonally cover each other (D10). Motion block parameters are passed via Signal |
| **6-axis coordination deferred to Phase 2** | Phase 1 focuses on validating the correctness of the trapezoidal profile + look-ahead within the OpenDIADS architecture. Multi-axis kinematics add orthogonal complexity |
| **Phase 1 HalProgram generator mode** | consistent with the existing 6 compiler architectures. Trapezoidal profile parameters are precomputed as IR instructions, zero architectural change. Independent crate for ST/FBD compiler reuse (added 2026-07-19) |