# OpenDIADS Interpolation Engine Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-19
> Dependent decisions: D10 (communication protocol Signal/StreamChannel/RPC), D55 (G-code→HAL IR compilation strategy)
> Design goal: define the chord segmentation algorithm for G2/G3 arc interpolation and helical interpolation, integrated with the G-code compiler pipeline
> Reference projects: GRBL (arc subdivision + chord tolerance), LinuxCNC (canonical arc representation), Klipper (itersolve sampling)

---

## Design Principles

1. **Interpolation is completed at the compiler layer**: the G-code compiler decomposes G2/G3 arcs into a series of G1 line segments, each producing a Store instruction in the HalProgram. The Runtime does not perceive any difference between arcs and lines.
2. **Chord tolerance controls precision**: the arc is divided into equal-angle chord segments. The maximum deviation between the chord segment and the arc does not exceed the configurable `chord_tolerance` parameter.
3. **Plane awareness**: G17 (XY), G18 (ZX), G19 (YZ) the three planes correctly map arc parameters to the corresponding axis pairs.
4. **Phase 1 supports only full circle definitions**: I/J/K incremental mode (G90.1 default) and R radius mode. Center absolute mode (G90.2) deferred to Phase 2.
5. **Helical interpolation is natively supported**: G2/G3 + synchronized Z-axis increment produces helical motion (commonly used for thread milling).

---

## 1. Overview

### 1.1 Position of interpolation in the compilation pipeline

```
G-code source
    │
    ▼
┌──────────────────────┐
│  Tokenizer & Parser  │  → GCodeCommand (I, J, K, R parameters)
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│  G-code Compiler     │
│                      │
│  emit_motion()       │
│    ├─ G0: rapid      │
│    ├─ G1: linear     │
│    └─ G2/G3: arc     │  ← interpolation engine (this section)
│         │             │
│         ▼             │
│    emit_arc()         │
│      ├─ center calc   │
│      ├─ chord split   │
│      └─ emit_g1() × N │  → HalProgram
└──────────────────────┘
       │
       ▼
  HalProgram (IR instruction stream)
       │
       ▼
  HAL VM / Runtime Engine
```

### 1.2 Reference architectures

| Feature | GRBL | LinuxCNC | Klipper | OpenDIADS |
|------|------|------|------|------|
| Interpolation locus | Compiler (arc→lines) | Interpreter (arc→canon) | Host (trapq) | Compiler (arc→store) |
| Surface expression | chord | canonical arc (canon PREP) | step sampling (itersolve) | chord |
| Precision control | fixed angular step | deviation + length | time+distance sampling | chord_tolerance |
| Helical interpolation | supported | supported | supported | supported |
| Arc parameter format | I/J/K incremental | I/J/K + R | I/J/K | I/J/K + R |

**Rationale for choice**: compiler-layer interpolation (GRBL mode) is the simplest — the Runtime does not need to understand canonical arcs, and all instructions are unified into G1 line segments. chord_tolerance controls precision, while the Runtime carries no extra computation burden.

### 1.3 Design constraints

| Constraint | Description |
|------|------|
| **No new VM opcode** | Arc interpolation needs no new Opcode. Output uses existing LoadImm/Store instructions |
| **Plane switching** | G17/G18/G19 only affect the axis-pair mapping of center coordinates, not the segmentation algorithm |
| **Arc direction** | G2 = clockwise (CW), G3 = counter-clockwise (CCW). Mathematically: G3 is the standard positive-angle increasing direction |
| **Full circle handling** | When start = end, the center defined by I/J produces a 360° full circle |
| **R format ambiguity** | Positive R means arc ≤ 180°, negative R means arc > 180° (RS274 standard) |
| **Chord tolerance default** | 5μm (0.005mm), typical industrial CNC precision |

---

## 2. Center Calculation

### 2.1 I/J/K incremental mode (G90.1 default)

The center is offset from the start point by the I/J distance (incremental mode), independent of the tool's current position:

```
Given: start point P_start = (state.current_x, state.current_y)
      I = cmd.i   (X direction offset)
      J = cmd.j   (Y direction offset)

Center: C = (P_start.x + I, P_start.y + J)
```

G90/G91 (absolute/incremental coordinate mode) only affect the endpoint calculation, not the center offset I/J/K — I/J/K are **always incremental** (relative to the start point).

### 2.2 R radius mode

When I/J are not provided (or I == 0 && J == 0), the R radius is used to compute the center:

```
Given: start point P_start, end point P_end, radius R
      mid = (P_start + P_end) / 2
      chord_vec = P_end - P_start
      half_chord = |chord_vec| / 2

Verify: if |R| < half_chord → return error (arc does not exist)

Center offset distance: h = sqrt(R² - half_chord²)

Center offset direction (perpendicular to chord):
  perpendicular = normalize((-chord_vec.y, chord_vec.x))
  
  if R > 0 (arc ≤ 180°): C = mid + h * perpendicular
  if R < 0 (arc > 180°): C = mid - h * perpendicular
```

**R format ambiguity handling**: the RS274 standard specifies that positive R means arc ≤ 180°, and negative R means arc > 180°. When `|R| == half_chord`, the arc is exactly a half circle (180°); the center then lies at the midpoint, with no ambiguity.

### 2.3 Zero radius detection

```
if |R| < epsilon (or I² + J² < epsilon, on active plane):
    return Error: "arc with zero radius"
```

A zero-radius arc has no legal center; the compiler reports an error directly.

### 2.4 G17/G18/G19 plane axis-pair mapping

| G-code | Plane | First axis (arc radius direction) | Second axis (arc tangent direction) | I offset | J offset | Vertical axis |
|--------|------|-------------------|-------------------|--------|--------|--------|
| G17 | XY | X | Y | I (X offset) | J (Y offset) | Z |
| G18 | ZX | Z | X | K (Z offset) | I (X offset) | Y |
| G19 | YZ | Y | Z | J (Y offset) | K (Z offset) | X |

---

## 3. Chord Segmentation Algorithm

### 3.1 Algorithm flow

```
emit_arc(state, cmd, plane):
  1. Compute center C
  2. Compute start angle θ_start = atan2(P_start.y - C.y, P_start.x - C.x)
  3. Compute end angle θ_end   = atan2(P_end.y - C.y, P_end.x - C.x)
  4. Compute arc radius R = |P_start - C|
  5. Adjust angle range:
       if G2 (CW):
           while θ_end > θ_start: θ_end -= 2π
           sweep = θ_start - θ_end
       if G3 (CCW):
           while θ_end < θ_start: θ_end += 2π
           sweep = θ_end - θ_start
  6. Compute angular step:
       max_angle = 2 * acos(1 - chord_tolerance / R)  // max allowed angular step
       max_angle = min(max_angle, PI / 6)              // cap 30°
       n_segments = max(ceil(sweep / max_angle), 1)
       ang_step = sweep / n_segments
  7. Generate positions segment by segment:
       for i in 1..=n_segments:
           θ_i = θ_start + i * ang_step (G3) or θ_start - i * ang_step (G2)
           P_i = (C.x + R * cos(θ_i), C.y + R * sin(θ_i))
           emit axis.N.pos Store instruction (per participating axis)
           emit axis.N.enable Store instruction
```

### 3.2 Chord tolerance derivation

The maximum radial deviation δ between the chord segment and the arc as a function of radius R and angular step Δθ:

```
δ = R * (1 - cos(Δθ / 2))
```

Given a target tolerance δ_target, the maximum allowed angular step:

```
Δθ_max = 2 * acos(1 - δ_target / R)
```

**Examples**:
| Radius R | Tolerance δ = 0.005mm | Δθ_max | Full circle segments |
|--------|:---:|:---:|:---:|
| 1mm | 5μm | 5.7° | 63 |
| 10mm | 5μm | 1.8° | 200 |
| 100mm | 5μm | 0.57° | 633 |
| 1000mm | 5μm | 0.18° | 2000 |

**Upper bound protection**: Δθ_max is capped at 30° (π/6) to prevent very small radius arcs from producing too few segments and degrading precision. Large radius arcs automatically produce finer segmentation.

### 3.3 Full circle handling

When the start point equals the end point (|P_start - P_end| < epsilon):

```
if G2 (CW):  sweep = -2π (or 360° clockwise)
if G3 (CCW): sweep = +2π (or 360° counter-clockwise)
```

Generate the complete 360° chord segment sequence. The center is determined by I/J/K (R mode does not support full circles; the RS274 standard requires the I/J format for full circles).

### 3.4 Arc direction diagram

```
          G2 (CW, clockwise)              G3 (CCW, counter-clockwise)
    
        Y ↑                            Y ↑
          |  end                          |  start
          | ╱                            | ╲
          |╱                              |  ╲
    ──────+──────→ X              ──────+──────→ X
         ╱|center                          ╲  |center
        ╱ |                                ╲|
      start                                  end
```

---

## 4. Helical Interpolation

### 4.1 Concept

Helical interpolation is the combination of a G2/G3 arc plus synchronized vertical axis motion. A typical application is thread milling:

```gcode
G17 G2 X10 Y0 Z-5 I5 J0 F200  ; XY plane CW arc + Z axis synchronized descent 5mm
```

### 4.2 Implementation

Helical interpolation synchronously interpolates the vertical axis during segmentation:

```
Given: start Z_start = state.current_z, end Z_end = cmd.z
      arc segment count n_segments (determined by chord segmentation)

Per-segment vertical increment: Δz = (Z_end - Z_start) / n_segments

for i in 1..=n_segments:
    P_i = arc_position(θ_i)          // XY plane position
    Z_i = Z_start + i * Δz           // synchronized Z position
    emit axis.{0,1}.pos Store instruction (X, Y)
    emit axis.2.pos Store instruction (Z, interpolated)
    emit axis.{0,1,2}.enable Store instruction
```

**Key characteristics**:
- The Z axis is fully synchronized with the arc segments — each chord segment is equivalent to a 3D line segment (X,Y,Z)
- No new VM instructions — the Store sequence emitted is exactly the same as for a G1 3D line
- The vertical axis is determined by the vertical axis mapping table in `gcode-compiler-design.md` §2.3

### 4.3 Multi-turn helix

When the helix contains multiple turns (e.g., deep-hole thread milling), the G-code form is:

```gcode
G91                          ; incremental mode
G2 X0 Y0 Z-2 I5 J0 L10       ; 10-turn helix, 2mm descent per turn
```

Here the `L` (loop count) parameter represents the number of arc repetitions. The compiler:
1. Computes the single-turn arc segment → n_segments_per_loop
2. Computes the per-turn Z increment → Δz_per_loop
3. Repeats L times, accumulating the Z offset

**Phase 1 limitation**: the L parameter is deferred to Phase 2. Phase 1 requires manual expansion into multiple G-code lines.

---

## 5. Instruction Emission

### 5.1 Arc segment → Store instruction mapping

Arc segments do not produce a trapezoidal velocity profile — the arc is already a smooth path, and no acceleration/deceleration is needed between segments. Each segment directly emits position Store instructions:

```rust
// Each arc segment i produces:
instructions.push(Instruction::load_imm(REG_POS_X, HalValue::F64(x_i)));
instructions.push(Instruction::new(Opcode::Store, vec![
    Operand::SignalName("axis.0.pos".into()),
    Operand::Register(REG_POS_X),
]));
instructions.push(Instruction::load_imm(REG_STEP, HalValue::Bool(true)));
instructions.push(Instruction::new(Opcode::Store, vec![
    Operand::SignalName("axis.0.enable".into()),
    Operand::Register(REG_STEP),
]));
// Same for Y and Z axes…
```

**Simplification rationale** (ponytail): arc segment angular step ≤ 30°, and direction change between adjacent segments is small. GRBL experience proves that chord segments with direct Store need no trapezoidal profile to maintain smooth motion.

### 5.2 Arc segment count upper bound protection

Prevents malicious or erroneous over-long arcs (e.g., R=100000mm large arcs) from producing too many segments:

```
if n_segments > 5000:
    return Error: "arc segment count exceeds limit (5000)"
```

At 5μm tolerance, only arcs with R=25m reach 5000 segments. In actual CNC machining, arc radius rarely exceeds 1m.

### 5.3 Feedrate handling

The F parameter of G2/G3 specifies the feedrate along the arc path (same as G1). Chord segments produce no trapezoidal profile — it is assumed the arc motion is already smooth enough that the tangent direction changes slowly between adjacent segments:

```
v_tangential = F / 60.0  // mm/s (same as G1)
Δpos_per_segment = chord length / segment count
time budget per segment = Δpos / v_tangential
```

In the Phase 1 per-cycle stepping model, the Runtime executes a limited number of instructions per cycle. When chord segments are dense, the Runtime naturally distributes the arc motion across multiple scan cycles. Motion smoothness is guaranteed by the small angular change of chord segments.

### 5.4 Modal state update

The arc endpoint updates `current_x/y/z` in ModalState:

```
modal_state.current_x = end_x (arc endpoint X)
modal_state.current_y = end_y (arc endpoint Y)
modal_state.current_z = end_z (helix endpoint Z or the original Z value)
```

Subsequent G-code lines continue motion from the arc endpoint — consistent with G1 behavior.

---

## 6. Arc Parameter Validation

### 6.1 Required parameter checks

| Scenario | Required parameters | Error condition |
|------|---------|---------|
| Full circle (`start == end`) | I, J (or I, K or J, K) | I² + J² < epsilon → zero radius error |
| Arc (`start != end`) + I/J | I, J (define center) | I² + J² < epsilon → zero radius error |
| Arc (`start != end`) + R | R (defines radius) | \|R\| < half_chord → arc impossible error |
| Helical arc | I, J (or R) + Z (vertical travel) | same center check above + Z parameter |

### 6.2 Endpoint consistency check

```
Distance from start to center: d_start = |P_start - C|
Distance from end to center:   d_end   = |P_end - C|

if |d_start - d_end| / d_start > 0.001:  // 0.1% tolerance
    continue execution, but take average radius R_effective = (d_start + d_end) / 2
    use R_effective for chord segmentation
```

Lenient handling: small floating-point round-off errors in G-code should not block compilation. Take the average of the start and end radii as the effective radius.

### 6.3 R mode half-circle detection

```
if |R| - half_chord < epsilon:
    // arc is exactly a half circle (180°)
    center lies at chord midpoint
    sweep = π (180°)
```

---

## 7. Integration with the G-code Compiler

### 7.1 emit_motion() modification

Currently `emit_motion()` emits Nop for G2/G3:

```rust
match cmd.g_code.unwrap_or(state.motion_mode) {
    0 => emit_g0(&next, instructions),
    1 => emit_g1(&prev, &next, instructions),
    2 | 3 => {
        // ponytail: G2/G3 Phase 1 parse-only — emit Nop + comment
        instructions.push(Instruction::nop());
    }
    _ => { /* error */ }
}
```

Replaced with:

```rust
    2 | 3 => {
        let is_cw = cmd.g_code == Some(2);
        emit_arc(&prev, &next, cmd, is_cw, instructions)?;
    }
```

### 7.2 emit_arc() function signature

```rust
/// Emit chord-based circular interpolation for G2/G3.
///
/// # Arguments
/// * `prev` — modal state before this arc
/// * `next` — modal state after applying this arc command
/// * `cmd`  — parsed G-code command (contains I/J/K/R)
/// * `is_cw` — true for G2 (clockwise), false for G3 (counter-clockwise)
/// * `instructions` — output buffer for VM instructions
fn emit_arc(
    prev: &ModalState,
    next: &ModalState,
    cmd: &GCodeCommand,
    is_cw: bool,
    instructions: &mut Vec<Instruction>,
) -> Result<(), GCodeError>
```

### 7.3 Compiler constants

```rust
/// Chord tolerance for arc subdivision (mm).
/// 5μm — industry-standard precision for CNC milling.
const CHORD_TOLERANCE_MM: f64 = 0.005;

/// Maximum angular step per chord segment (radians).
/// 30° cap prevents degenerate short-chord behavior on tiny arcs.
const MAX_ANGLE_PER_SEGMENT: f64 = std::f64::consts::PI / 6.0;

/// Maximum arc segments to emit. Safety limit.
const MAX_ARC_SEGMENTS: u32 = 5000;

/// Radius equality tolerance (mm).
const RADIUS_EPSILON: f64 = 1e-9;

/// Endpoint consistency tolerance (ratio).
const ENDPOINT_CONSISTENCY_TOLERANCE: f64 = 0.001;
```

---

## 8. Test Strategy

### 8.1 Unit tests

| Test | Input | Expected |
|------|------|------|
| G2 full circle (I/J) | `G2 X0 Y0 I5 J0` | produce Store instructions, covering 360° |
| G3 90° arc (I/J) | `G3 X0 Y10 I10 J0` | produce Store instructions, sweeping 90° |
| G2 helix | `G2 X10 Y0 I5 J0 Z-5` | produce Store instructions including the Z axis |
| G2 R format | `G2 X5 Y5 R5` | produce Store instructions |
| G18 plane arc | `G18 G2 X5 Z0 I2 K0` | ZX plane arc, Y unchanged |
| Zero radius error | `G2 X10 Y0 I0 J0` | return GCodeError |
| R < half chord | `G2 X20 Y0 R5` (start 0,0) | return error (arc does not exist) |
| Full circle R format | `G2 X0 Y0 R5` (start 0,0) | return error (full circle must use I/J) |
| G2 quadrant test | G2 from (10,0) to (0,10), I=-10 | CW arc, endpoint (0,10) |
| G3 quadrant test | G3 from (0,10) to (10,0), J=-10 | CCW arc, endpoint (10,0) |

### 8.2 Integration tests

| Test | Description |
|------|------|
| test_g2_g3_output_motion | replace `test_g2_parse_only` and `test_g3_parse_only`, verify actual Store instructions |
| `test_arc_chord_count` | verify the segment count produced by arcs of different radii matches expectation (R=1mm → ~63 segments, R=100mm → ~633 segments) |
| `test_helical_z_sync` | verify the Z value of helical interpolation is synchronized with the XY arc segments |
| `test_plane_g18_mapping` | verify the G18 arc correctly maps to the Z/X axes |

---

## 9. Limitations and Roadmap

### 9.1 Phase 1 scope

| Feature | Status | Description |
|------|:---:|------|
| G2/G3 chord segmentation | ✅ | chord_tolerance control, max 30°/segment |
| I/J/K center mode | ✅ | incremental offset (relative to start point) |
| R radius mode | ✅ | positive ≤ 180°, negative > 180° |
| Helical interpolation | ✅ | arc + synchronized Z axis |
| G17/G18/G19 | ✅ | plane switching correctly maps axis pairs |
| Full circle (I/J) | ✅ | start=end, I/J define the center |
| Arc parameter validation | ✅ | zero radius, R < half chord detection |
| G2/G3 on the same line | ❌ | Phase 2 (only one G-code per line) |
| G90.2 center absolute mode | ❌ | Phase 2 |
| L repeat parameter | ❌ | Phase 2 (multi-turn helix) |
| Arc→arc tangent transition | ❌ | Phase 2 (continuous path optimization) |
| Endpoint→center consistency tolerance | ⚠️ lenient | 0.1% tolerance, take average radius |

### 9.2 Phase 2 roadmap

| Feature | Dependency |
|------|------|
| G90.2 center absolute mode | coordinate system offset support (center defined relative to machine origin) |
| L multi-turn repeat parameter | compiler loop expansion support |
| Arc→arc tangent transition | look-ahead planning (motion-planner-design.md §4) |
| Adaptive chord tolerance | dynamically adjusted by arc radius (smaller tolerance for small-radius finishing) |
| G5 spline interpolation | requires a separate design document |

### 9.3 Phase 3 roadmap

| Feature | Description |
|------|------|
| NURBS interpolation | spline curve direct interpolation (not discretized into line segments first) |
| Arc fitting | G1 line sequence → arc refitting (CAM post-processor optimization) |
| 5-axis helical interpolation | rotary tool center point (RTCP) + arc interpolation |

---

## 10. Design Decision Records

| ID | Decision | Rationale |
|----|------|------|
| IP1 | **Compiler-layer arc→chord discretization** | GRBL-verified model — Runtime is arc-unaware, all motion unified into G1 Store instructions |
| IP2 | **chord_tolerance = 5μm** | Industry CNC standard precision. Matches LinuxCNC default tolerance |
| IP3 | **Angular step cap 30°** | Prevents very small radius arcs from producing too few segments. Chord-vs-arc deviation at 30° is R×(1-cos(15°)) = 0.034R, i.e. 34μm deviation at R=1mm |
| IP4 | **Arc segments use no trapezoidal profile** | Tangent direction changes little between arc segments; the natural position change of Store instructions is smooth enough. GRBL likewise uses no acceleration control on arc segments |
| IP5 | **Endpoint→center inconsistency → take average radius** | G-code floating-point round-off should not block compilation. 0.1% tolerance is enough to cover the normal precision range |
| IP6 | **Full circle must use I/J** | RS274 standard specifies. In R mode start=end cannot determine the center (infinitely many possible positions) |
| IP7 | **Helical Z interpolation synchronized with arc segments** | Each chord segment is equivalent to a 3D line segment. No extra VM instructions, fully compatible with G1 3D output |
| IP8 | **Max 5000 segments** | Prevents extreme parameters from generating too many IR instructions. At 5μm tolerance only R=25m arcs reach this limit |

---

## Reference Documents

- `docs/modules/cnc/gcode-compiler-design.md` — G-code compiler design, emit_motion() structure
- `docs/modules/cnc/motion-planner-design.md` — trapezoidal velocity profile, look-ahead planning
- `docs/modules/cnc/axis-group-design.md` — axis groups, coordinate systems, soft limits
- `docs/modules/hal/hal-protocol-design.md` — HAL Signal protocol
- `docs/reference/grbl.md` — GRBL arc interpolation implementation reference
- `docs/reference/linuxcnc.md` — LinuxCNC canonical arc representation