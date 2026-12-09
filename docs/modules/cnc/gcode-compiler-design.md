# OpenDIADS G-code Compiler Design

> Generated: 2026-07-19
> Dependent decisions: D10 (communication primitives Signal/StreamChannel/RPC), D12 (14-type system), D19 (FlatBuffers), D22 (compiler strategy), D55 (G-code→HAL IR compilation strategy)
> Design goal: compile ISO 6983 / RS274 / DIN 66025 G-code into HAL IR (HalProgram) so that the OpenDIADS Runtime natively supports CNC motion control
> Reference projects: GRBL (two-pass parsing + modal groups), LinuxCNC (RS274NGC interpreter + HAL Signal)

---

## Overview

### Position of G-code in OpenDIADS

The OpenDIADS Runtime is a scan-cycle engine that sequentially executes the HalProgram instruction stream and reads/writes Signals in every cycle. This differs fundamentally from traditional CNC controllers (such as GRBL's interrupt-driven stepper ISR or LinuxCNC's RT thread):

| Feature | Traditional CNC controller | OpenDIADS Runtime |
|------|:---:|:---:|
| Execution model | interrupt-driven step pulses | periodic scan (default 10ms) |
| Time precision | μs level (timer ISR) | ms level (cycle boundary) |
| Motion continuity | guaranteed by hardware (step pulse train) | guaranteed by software (per-cycle incremental approach) |
| Real-time nature | hard real-time (SCHED_FIFO) | soft real-time (periodic execution) |

**Core design decision**: motion instructions span hundreds of scan cycles, and the G-code compiler decomposes each motion instruction into an IR instruction sequence that advances cycle by cycle, rather than leaving motion planning to the VM runtime. G0 completes within a single cycle (directly writing the target position), while G1 generates an IR instruction stream with a stepping loop.

### G-code is OpenDIADS's 6th source language

The OpenDIADS compiler pipeline uniformly compiles multiple source languages to HalProgram:

```
ST source file  ──→  ST Compiler  ──┐
IL source file  ──→  IL Compiler  ──┤
LD source file  ──→  LD Compiler  ──┤
FBD source file ──→  FBD Compiler ──┼──→ HalProgram ──→ HAL VM ──→ Signal Transport
SFC source file ──→  SFC Compiler ──┤
G-code source   ──→  G-code Compiler┘
```

All compilers output the same `HalProgram` structure — the VM and Runtime are unaware of the source language. The G-code compiler is an independent crate (`openDIADS-gcode-compiler`) that takes G-code text as input and outputs `HalProgram`. Zero existing module changes.

---

## G-code Standard Coverage

### RS274/NGC standard subset

OpenDIADS Phase 1 covers the core subset of RS274/NGC (NIST RS274NGC), referencing GRBL v1.1's command coverage. It selects the minimum feature set that is the intersection across G-code dialects, ensuring cross-dialect compatibility.

### Modal Groups

| Group | G-code | Function | Phase 1 |
|----|--------|------|:---:|
| 1 (motion mode) | G0 | Rapid positioning (Rapid) | ✅ |
| 1 | G1 | Linear Interpolation | ✅ |
| 1 | G2 | Clockwise arc (CW Arc) | 🟡 parse-only |
| 1 | G3 | Counter-clockwise arc (CCW Arc) | 🟡 parse-only |
| 1 | G80 | Cancel canned cycle | ❌ |
| 2 (plane selection) | G17 | XY plane | ✅ |
| 2 | G18 | XZ plane | ✅ |
| 2 | G19 | YZ plane | ✅ |
| 3 (distance mode) | G90 | Absolute coordinates | ✅ |
| 3 | G91 | Incremental coordinates | ✅ |
| 6 (units) | G20 | Inches | ✅ |
| 6 | G21 | Millimeters | ✅ |
| — | M3 | Start spindle clockwise | ✅ |
| — | M4 | Start spindle counter-clockwise | ❌ Phase 2 |
| — | M5 | Stop spindle | ✅ |
| — | M30 | Program end | ✅ |

### Coordinate Words

| Letter | Meaning | Type | Phase 1 |
|------|------|:---:|:---:|
| X | X axis coordinate | F64 | ✅ |
| Y | Y axis coordinate | F64 | ✅ |
| Z | Z axis coordinate | F64 | ✅ |
| I | Arc center X offset | F64 | 🟡 parse-only |
| J | Arc center Y offset | F64 | 🟡 parse-only |
| K | Arc center Z offset | F64 | 🟡 parse-only |
| R | Arc radius | F64 | 🟡 parse-only |

### Auxiliary Words

| Letter | Meaning | Type | Phase 1 |
|------|------|:---:|:---:|
| F | Feed rate (mm/min or inch/min) | F64 | ✅ |
| S | Spindle speed (RPM) | F64 | ✅ |
| T | Tool number | U32 | ❌ |
| P | Dwell time (ms) or subroutine number | F64 / U32 | ❌ |
| N | Line number | U32 | ✅ (ignored, for comments only) |

### Unsupported Features (Phase 1)

| Feature | G-code | Deferred stage |
|------|--------|:---:|
| Cutter radius compensation | G40/G41/G42 | Phase 3 |
| Tool length compensation | G43/G49 | Phase 3 |
| Canned cycles | G81-G89 | Phase 3 |
| Coordinate system selection | G54-G59 | Phase 3 |
| Subroutine calls | M98/M99 | Phase 3 |
| Macros/expressions | — | Phase 4 |
| A/B/C rotary axes | — | Phase 3 |
| Feed mode switching | G93/G94 | Phase 2 |
| Probing | G38.2-G38.3 | Phase 3 |

---

## Compiler Architecture

```
   G-code Text (String)
          │
          ▼
┌─────────────────────────────────────────┐
│  G-code Compiler (openDIADS-gcode-compiler) │
│                                         │
│  ┌─ Lexer (token.rs) ─────────────────┐ │
│  │  Token enum: G(u32), M(u32),       │ │
│  │  X(f64), Y(f64), Z(f64),          │ │
│  │  I(f64), J(f64), K(f64),          │ │
│  │  R(f64), F(f64), S(f64),          │ │
│  │  T(u32), P(f64), N(u32),          │ │
│  │  Star(optional line number), Percent(program delimiter),│ │
│  │  Comment(String),                  │ │
│  │  EOL, EOF                         │ │
│  └────────────────────────────────────┘ │
│                │                         │
│                ▼                         │
│  ┌─ Parser (parser.rs) ───────────────┐ │
│  │  Two-pass modal parser:            │ │
│  │    Pass 1: Tokenize → GCodeLine    │ │
│  │    Pass 2: modal state merge       │ │
│  │  Modal grouping (per RS274):       │ │
│  │    Group 1: G0, G1, G2, G3        │ │
│  │    Group 2: G17, G18, G19         │ │
│  │    Group 3: G90, G91               │ │
│  │    Group 6: G20, G21               │ │
│  │  Output: Vec<GCodeCommand>         │ │
│  └────────────────────────────────────┘ │
│                │                         │
│                ▼                         │
│  ┌─ IR Generator (compiler.rs) ───────┐ │
│  │  GCodeCommand → HalProgram         │ │
│  │  ModalState maintenance:           │ │
│  │    motion_mode: G0/G1/G2/G3       │ │
│  │    coord_mode: G90/G91            │ │
│  │    unit_mode: G20/G21             │ │
│  │    plane: XY/XZ/YZ (G17/G18/G19)  │ │
│  │    feedrate: F64 (mm/min)         │ │
│  │    spindle_rpm: F64               │ │
│  │    current_pos: (x, y, z)         │ │
│  └────────────────────────────────────┘ │
└─────────────────────────────────────────┘
          │
          ▼
    HalProgram { name, signals, instructions }
          │
          ▼
    HAL VM / Executor (existing) → Signal Transport
```

### Three-stage pipeline

1. **Lexer** — converts the G-code text stream into a Token sequence. G-code syntax is extremely simple (letter + numeric value, no nested structure), so a hand-written lexer needs no external dependencies.
2. **Parser (two-pass)** — the first pass tokenizes line by line, recognizing G/M-code and updating modal state; the second pass merges coordinate words with the current modal state to produce a semantically complete `GCodeCommand`.
3. **IR Generator** — compiles the `GCodeCommand` sequence into `HalProgram`. It generates optimal IR using compile-time-determinable modal state, with zero modal overhead at runtime.

---

## Lexical Analysis

### Token type definitions

```rust
pub enum Token {
    // G-code commands
    G(u32),          // G0, G1, G2, G3, G17-G19, G20, G21, G90, G91, G80
    M(u32),          // M3, M5, M30

    // Coordinate words
    X(f64),          // X axis coordinate value
    Y(f64),          // Y axis coordinate value
    Z(f64),          // Z axis coordinate value

    // Arc parameters
    I(f64),          // arc center X-direction offset (incremental)
    J(f64),          // arc center Y-direction offset (incremental)
    K(f64),          // arc center Z-direction offset (incremental)
    R(f64),          // arc radius

    // Auxiliary words
    F(f64),          // feed rate
    S(f64),          // spindle speed
    T(u32),          // tool number
    P(f64),          // dwell time / subroutine number

    // Structural markers
    N(u32),          // line number (ignored in Phase 1, no sequence verification)
    Star,             // * — optional line number delimiter
    Percent,          // % — program start/end delimiter

    // Comments and whitespace
    Comment(String),  // (comment) or ;comment
    EOL,              // end of line
    EOF,              // end of file
}
```

### Lexical rules

| Rule | Example | Description |
|------|------|------|
| Letter + number | `G0`, `X10.5`, `M30` | single-letter command + optional numeric value; the letter is immediately followed by a digit or decimal point |
| Sign | `X-5.0`, `G91 X-10` | negative values are prefixed with `-` |
| Decimal | `F500.0`, `X0.001` | floating-point supports decimal point and scientific notation |
| Whitespace | `G0 X10 Y20` | space / Tab separates Tokens |
| Comment `()` | `(drill hole)` | parenthesized comment, supports multiple lines |
| Comment `;` | `; this is a comment` | semicolon-to-end-of-line comment |
| `%` | `%` ... `%` | program delimiter, traditionally marking the start and end of the file |
| `*` | `N10 G0 X10*` | optional end-of-line character |
| Line number `N` | `N10 G0 X10` | line number for readability only, the lexer does not verify order |

### Fault-tolerance strategy

- unknown letters (such as `Q`, `H`, `D`) → tokenized but marked Unsupported, reported at the parser stage as `GCodeError::UnsupportedCommand`
- line number `N` is not checked for continuity in Phase 1 — GRBL also does not require consecutive line numbers
- empty lines (comment/whitespace only) → skipped
- a missing `%` is not an error — not all G-code dialects use the `%` delimiter

---

## Modal Resolution

### Two-pass Parser

Referencing GRBL's `gcode.c` architecture, the OpenDIADS G-code parser adopts a two-pass design:

**First pass: per-line lexical analysis** — converts one line of G-code text into a token stream, recognizes G/M-code, and updates modal state. Each line is tokenized independently, with no dependency between lines.

**Second pass: modal merge** — merges the parsed coordinate words (X/Y/Z/I/J/K) with the current modal state to produce a semantically complete `GCodeCommand`:

```
Line text: "G1 X30.0 Y40.0 F500"
        │
Pass 1: Tokenize → tokens: [G(1), X(30.0), Y(40.0), F(500.0)]
        Update modal: motion_mode=G1, feedrate=500.0
        │
Pass 2: Resolve modal:
        G0/1/2/3 from Group 1 → current motion mode (inherited from modal or overridden in-line)
        X/Y/Z coordinates → current_pos computes target position per G90/G91
        F → feed rate (inherited from modal or overridden in-line)
        S → spindle speed (inherited from modal or overridden in-line)
        │
Output:  GCodeCommand { motion: G1Linear, target: (30.0, 40.0, z_keep),
          feedrate: 500.0, spindle_rpm: current_spindle_rpm, ... }
```

### ModalState struct

```rust
/// G-code modal state — represents all G-code parameters inherited across lines.
/// Immutable mode: each `advance()` returns a new ModalState copy.
#[derive(Debug, Clone)]
pub struct ModalState {
    /// motion mode — Group 1 (default G0)
    pub motion_mode: MotionMode,
    /// coordinate mode — Group 3 (default G90 absolute coordinates)
    pub coord_mode: CoordMode,
    /// unit mode — Group 6 (default G21 millimeters)
    pub unit_mode: UnitMode,
    /// plane selection — Group 2 (default G17 XY plane)
    pub plane: Plane,
    /// feed rate — mm/min or inch/min (default 0, unset)
    pub feedrate: f64,
    /// spindle speed — RPM (default 0, spindle stopped)
    pub spindle_rpm: f64,
    /// current absolute position — (x, y, z) accumulator
    pub current_pos: (f64, f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MotionMode {
    Rapid,        // G0
    Linear,       // G1
    ArcCW,        // G2
    ArcCCW,       // G3
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CoordMode {
    Absolute,     // G90
    Incremental,  // G91
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitMode {
    Inch,         // G20
    Millimeter,   // G21
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Plane {
    XY,  // G17
    XZ,  // G18
    YZ,  // G19
}
```

### Immutable state transition

Each time a line of G-code is processed:

```
fn process_line(state: &ModalState, line: &GCodeLine) -> (ModalState, GCodeCommand) {
    // 1. clone the base from the current state
    // 2. in-line commands override the corresponding modal fields
    // 3. resolve coordinates and parameters using the merged modal
    // 4. generate GCodeCommand
    // 5. return the new ModalState (do not modify the old state)
}
```

**Modal inheritance example**:

```
G90 G21           ; modal: coord=Absolute, unit=mm
G0 X10 Y20        ; coord=Absolute → target (10, 20)
G1 X30 F500       ; motion=G1 (in-line override), feedrate=500, coord=Absolute → target (30, 20)
X50               ; X coordinate word only, the rest inherited from modal → G1 X50 Y20 F500
M30               ; program end
```

### Compile-time modal resolution vs. runtime modal query

**Key decision**: modal state (G90/G91, G20/G21) is fully resolved at compile time into absolute coordinate values and feed amounts. The runtime is unaware of G-code semantics — the HalProgram contains only concrete coordinate values and stepping amounts.

| Modal | Resolution time | Representation in IR |
|------|:---:|------|
| G90 / G91 | compile time | target position already converted to absolute coordinates |
| G20 / G21 | compile time | all values already converted to millimeters (internal unified unit) |
| F (feed rate) | compile time | already converted to mm/cycle stepping amount |
| G17 / G18 / G19 | compile time | motion axis selection already determined (does not affect Phase 1 three-axis motion) |

**Advantage**: zero G-code semantic overhead at runtime; the VM only executes Load/Store/Add/Sub/Jump instructions.
**Cost**: the runtime cannot query "whether it is currently in G90 or G91" — for monitoring panels, the necessary information can be exposed through an additional Signal (`motion.state`).

---

## IR Instruction Mapping

### Opcode usage conventions

The G-code compiler uses only a subset of the existing HAL IR opcodes and adds no new opcodes:

| Opcode | G-code use |
|--------|------------|
| `Load` | load constants (target coordinates, stepping amounts, cycle counts) into registers |
| `Store` | write Signals (axis position, velocity, enable, spindle state) |
| `Add` | accumulate axis position increment cycle by cycle |
| `Sub` | decrement cycle counter, negative stepping |
| `Mul` | G20→G21 unit conversion (inch * 25.4 → mm) |
| `Div` | feed rate / cycle frequency = per-cycle stepping amount |
| `Eq` | cycle counter == 0 detection |
| `JumpIf` | motion loop jump |
| `Jump` | unconditional jump (skip unnecessary axis writes) |
| `Halt` | program end (M30) or scan cycle end |

### G0 rapid positioning

G0 completes within a single scan cycle — directly writing the target position to the Signals:

```
Input:   G0 X10.0 Y20.0 Z5.0
Modal:   G90 (absolute coordinates), G21 (millimeters)

Pseudo IR:
    Load    r0,  10.0          ; X target position
    Store   "axis.0.pos", r0   ; write the X axis position Signal
    Load    r1,  20.0          ; Y target position
    Store   "axis.1.pos", r1
    Load    r2,  5.0           ; Z target position
    Store   "axis.2.pos", r2
    Halt                        ; cycle end
```

**Design note**: G0 semantics are "move to the target position at maximum velocity". In Phase 1 without a motion planner, this is simplified to directly writing the target position. In motion simulation scenarios, it is reasonable behavior for the axis position to jump to the target value within a single cycle — a subsequent motion module (the Phase 2 motion planner) can act as a Signal consumer after the VM to perform actual trajectory generation.

### G1 linear interpolation

G1 generates a per-cycle stepping loop that accumulates a stepping amount on the X/Y/Z axes each cycle:

```
Input:   G1 X30.0 Y40.0 F500
Modal:   G90 (absolute coordinates), current_pos: (10.0, 20.0, 0.0), cycle = 10ms

Compile-time computation:
    dx = 30.0 - 10.0 = 20.0 mm
    dy = 40.0 - 20.0 = 20.0 mm
    dist = sqrt(20.0² + 20.0²) = 28.284 mm
    time = 28.284 / 500.0 * 60 = 3.394s
    cycles = 3.394 / 0.010 = 339 cycles (rounded)
    step_x = 20.0 / 339.0 = 0.0589 mm/cycle
    step_y = 20.0 / 339.0 = 0.0589 mm/cycle

Pseudo IR:
    ; ── initialization ──
    Load    r5,  30.0          ; r5 = target X
    Load    r6,  40.0          ; r6 = target Y
    Load    r7,  0.0589        ; r7 = step_x (mm/cycle)
    Load    r8,  0.0589        ; r8 = step_y (mm/cycle)
    Load    r9,  339.0         ; r9 = remaining cycle count (F64)
    Load    r15, 1.0           ; r15 = constant 1.0

    ; ── motion loop ──
loop_start:                     ; address: instruction_index
    Load    r0,  "axis.0.pos"  ; r0 = current X (read Signal)
    Add     r0,  r7,  r0       ; r0 += step_x
    Store   "axis.0.pos",  r0  ; write the new X position
    Load    r1,  "axis.1.pos"  ; r1 = current Y
    Add     r1,  r8,  r1       ; r1 += step_y
    Store   "axis.1.pos",  r1  ; write the new Y position
    Sub     r9,  r15, r9       ; r9 -= 1.0
    Eq      r9,  0.0           ; r9 == 0?
    JumpIf  loop_start          ; if r9 > 0, jump back to the loop
    Halt                         ; cycle end / motion complete
```

**ponytail**: Phase 1 uses per-cycle incremental approach to the target position. With a 10ms cycle and 500mm/min, for example, a 30mm move takes about 340 cycles (3.4 seconds). Without a motion planner, acceleration is implicitly controlled by the Runtime's cycle_ms interval — all cycles have the same stepping amount (constant-velocity motion). When Phase 2 replaces this with a precise trapezoidal velocity profile driven by the motion planner, only the IR generation logic in the compiler needs to be replaced; the VM and Signal interfaces remain unchanged.

**Incremental mode (G91) example**:

```
Input:   G91 G1 X20.0 Y20.0 F500
Modal:   current_pos: (10.0, 20.0, 0.0)
        → target position = (10.0+20.0, 20.0+20.0, 0.0) = (30.0, 40.0, 0.0)
        → IR identical to G90 mode
```

**Single-axis move optimization**: when only one axis's target position changes, the Load/Store instructions for unused axes are omitted, reducing the instruction count:

```
Input:   G1 X50.0 F500
Modal:   current_pos: (30.0, 40.0, 0.0)
        → only the X axis moves, Y/Z remain unchanged

Pseudo IR (optimized version):
    Load    r5,  50.0          ; target X
    Load    r7,  0.0589        ; step_x
    Load    r9,  339.0         ; cycle count
    Load    r15, 1.0
loop_start:
    Load    r0,  "axis.0.pos"
    Add     r0,  r7,  r0
    Store   "axis.0.pos",  r0
    Sub     r9,  r15, r9
    Eq      r9,  0.0
    JumpIf  loop_start
    Halt
```

**Z axis single-axis move**: when only the Z axis changes (such as a drilling operation), a stepping loop containing only the Z axis is generated.

### G2 / G3 arc interpolation

```
Input:   G2 X50.0 Y50.0 I10.0 J0.0 F400
Modal:   plane=XY (G17), coord_mode=G90

Compile-time behavior (Phase 1):
    • successfully parse all parameters (X, Y, I, J, F) into GCodeCommand
    • validate parameter completeness (whether the arc center offsets and endpoint coordinates are all present)
    • generate no motion IR — output None or mark skipped
    • tests verify parsing correctness

Phase 2+:
    • angular step per cycle (Bresenham arc algorithm or midpoint circle algorithm)
    • arc parameters stored into r12 (I), r13 (J) registers
    • Call @arc_interp subroutine
```

**ponytail**: In Phase 1, G2/G3 perform parameter parsing only and generate no IR. The actual interpolation algorithm is deferred to Phase 3, implemented together with the motion planner. Phase 1 arc instruction tests need only verify parsing correctness (including modal inheritance and parameter validation).

### Plane selection and setting commands

Setting commands (G17-G21, G90-G91) produce no IR instructions — they only modify the compiler's modal state, affecting the IR generation of subsequent motion instructions:

```
Input:   G20            ; set inch units
        G0 X1.0        ; 1.0 inch → converted to 25.4 mm at compile time → IR: Load r0, 25.4

Input:   G91            ; set incremental coordinates
        G1 X10.0 F500  ; target = current_pos + 10.0 mm
```

### M3 / M5 spindle control

Spindle control completes within a single cycle — directly writing the Signals:

```
Input:   M3 S1000

Pseudo IR:
    Load    r4,  1000.0       ; spindle RPM
    Store   "spindle.rpm", r4 ; write the RPM Signal
    Load    r5,  1.0          ; TRUE
    Store   "spindle.cw", r5  ; write spindle clockwise enable
    Halt                       ; cycle end
```

```
Input:   M5

Pseudo IR:
    Load    r5,  0.0          ; FALSE
    Store   "spindle.cw", r5  ; stop spindle
    Store   "spindle.rpm", r5 ; RPM = 0
    Halt                       ; cycle end
```

### M30 program end

M30 is mapped to the `Halt` instruction. After the program executes all instructions, the VM stops naturally. If "program complete" needs to be notified externally, the `program.complete` Signal can be written:

```
Input:   M30

Pseudo IR:
    Load    r15,  1.0            ; TRUE
    Store   "program.complete", r15  ; notify the Supervisor that the program is complete
    Halt                          ; stop execution
```

### Complete program compilation example

```
G-code input:
    G90 G21                ; absolute coordinates, millimeters
    G0 X0 Y0 Z10           ; rapid move to the start position
    M3 S1000               ; spindle 1000 RPM clockwise
    G1 Z-2.0 F200          ; plunge 2mm
    G1 X50.0 Y50.0 F500    ; linear milling
    G0 Z10.0               ; retract
    M5                     ; stop spindle
    M30                    ; program end

Compiled output HalProgram:
    name: "unnamed"
    signals: [
        { name: "axis.0.pos", direction: Write, type: F64 },
        { name: "axis.1.pos", direction: Write, type: F64 },
        { name: "axis.2.pos", direction: Write, type: F64 },
        { name: "spindle.rpm", direction: Write, type: F64 },
        { name: "spindle.cw",  direction: Write, type: Bool },
        { name: "program.complete", direction: Write, type: Bool },
    ]
    instructions: [
        ; G0 X0 Y0 Z10
        Load r0, 0.0  →  Store axis.0.pos, r0
        Load r1, 0.0  →  Store axis.1.pos, r1
        Load r2, 10.0 →  Store axis.2.pos, r2
        Halt
        ; M3 S1000
        Load r4, 1000.0 → Store spindle.rpm, r4
        Load r5, 1.0    → Store spindle.cw, r5
        Halt
        ; G1 Z-2.0 F200 — stepping loop
        ... (Z axis stepping loop, 12mm travel, 200mm/min, about 360 cycles)
        ; G1 X50.0 Y50.0 F500 — stepping loop
        ... (XY axis stepping loop, 70.7mm travel, 500mm/min, about 848 cycles)
        ; G0 Z10.0
        Load r2, 10.0 → Store axis.2.pos, r2
        Halt
        ; M5
        Load r5, 0.0 → Store spindle.cw, r5 → Store spindle.rpm, r5
        Halt
        ; M30
        Load r15, 1.0 → Store program.complete, r15
        Halt
    ]
```

---

## Signal Naming Conventions

The G-code compiler automatically generates the following Signal bindings. Naming follows the `component.interface.name` format agreed in D10:

### Axis control Signals

| Signal name | Pin type | Direction | Description | Example value |
|-------------|:---:|:---:|------|--------|
| `axis.0.pos` | F64 | Write | X axis current position (mm) | 10.5 |
| `axis.0.vel` | F64 | Write | X axis current velocity (mm/s) | 8.33 |
| `axis.0.enable` | Bool | Write | X axis enable | true |
| `axis.1.pos` | F64 | Write | Y axis current position (mm) | 20.0 |
| `axis.1.vel` | F64 | Write | Y axis current velocity (mm/s) | 8.33 |
| `axis.1.enable` | Bool | Write | Y axis enable | true |
| `axis.2.pos` | F64 | Write | Z axis current position (mm) | -2.0 |
| `axis.2.vel` | F64 | Write | Z axis current velocity (mm/s) | 3.33 |
| `axis.2.enable` | Bool | Write | Z axis enable | true |

**Index convention**: `axis.0` → X, `axis.1` → Y, `axis.2` → Z. Phase 2+ extends the A/B/C rotary axes as `axis.3`/`axis.4`/`axis.5`.

**velocity Signal**: In Phase 1, the velocity value is set to F64::MAX for G0 (indicating maximum velocity), and to the guaranteed feed rate for G1. It is consumed by the downstream motion planner (Phase 2+).

### Spindle control Signals

| Signal name | Pin type | Direction | Description | Example value |
|-------------|:---:|:---:|------|--------|
| `spindle.cw` | Bool | Write | Spindle clockwise rotation enable | true |
| `spindle.ccw` | Bool | Write | Spindle counter-clockwise rotation enable | false |
| `spindle.rpm` | F64 | Write | Spindle target speed (RPM) | 1000.0 |

### Program state Signals

| Signal name | Pin type | Direction | Description | Example value |
|-------------|:---:|:---:|------|--------|
| `motion.state` | String | Write | current motion state description | "rapid", "linear", "idle" |
| `program.complete` | Bool | Write | program execution complete (triggered by M30) | true |

**Note**: `motion.state` uses a String type Signal (Pin type is String), which the Supervisor and HMI panels can read in pull mode. In Phase 1 this Signal is optional; later versions generate it mandatorily.

### Signal binding lifecycle

The Signal bindings generated by the compiler are part of the HalProgram and are registered with the Signal registry by the Controller during the `deploy_program` IPC call. After the program finishes executing, the Signals retain their final values (latest-value semantics), so a subsequent program can read the output of the previous program.

---

## Register Allocation

The G-code compiler uses r0-r15, 16 registers in total. The allocation layout tries to stay consistent with other compilers (ST/IL) (r14=CR, r15=TRUE following the IL calling convention).

| Register | Mnemonic | Purpose | Read/write frequency |
|:---:|------|------|:---:|
| r0 | `R_AXIS_X` | X axis current position / target position | high (read/write every motion cycle) |
| r1 | `R_AXIS_Y` | Y axis current position / target position | high |
| r2 | `R_AXIS_Z` | Z axis current position / target position | high |
| r3 | `R_FEEDRATE` | current feed rate (mm/min) | low (written when set on a G1 line) |
| r4 | `R_SPINDLE_RPM` | spindle speed (RPM) | low (written on M3/M5) |
| r5 | `R_TMP0` | temporary register — target X | medium (written during motion block initialization) |
| r6 | `R_TMP1` | temporary register — target Y | medium |
| r7 | `R_TMP2` | temporary register — stepping amount X (mm/cycle) | medium |
| r8 | `R_TMP3` | temporary register — stepping amount Y (mm/cycle) | medium |
| r9 | `R_STEP_X` | G1 stepping counter (remaining cycle count) | high (decremented by 1 every cycle) |
| r10 | `R_STEP_Y` | temporary — stepping amount Z (mm/cycle) | medium |
| r11 | `R_STEP_Z` | temporary — G20 conversion factor 25.4 | low |
| r12 | `R_ARC_I` | arc center X offset (I) | low (G2/G3 Phase 2+) |
| r13 | `R_ARC_J` | arc center Y offset (J) | low (G2/G3 Phase 2+) |
| r14 | `R_CR` | accumulator (Current Result, following the IL convention) | medium |
| r15 | `R_TRUE` | constant 1.0 (following the IL convention) | high (loop counter decrement) |

### Register pressure analysis

G1 linear interpolation is the most register-intensive scenario: each cycle needs 9 registers (r0-r2 read axis positions + r7-r8 read stepping amounts + r9 counter + r14 intermediate value + r15 constant). The remaining registers (r3-r6, r10-r13) are free for multi-axis extension and computation scratch.

**Single-axis move minimum register usage**: 4 (r0 axis position + r7 stepping amount + r9 counter + r15 constant). Phase 1 multi-axis G1 does not exceed the 16-register limit.

---

## Error Handling

Following the D46 five-layer error model, the G-code compiler defines the following error types:

### GCodeError enum

```rust
pub enum GCodeError {
    /// syntax error — lexical or syntactic parsing failure
    ParseError {
        line: u32,
        msg: String,
    },
    /// unsupported G-code command
    UnsupportedCommand {
        line: u32,
        code: String,
    },
    /// command is missing a required parameter
    MissingParameter {
        line: u32,
        param: String,  // such as "X", "F", "I"
    },
    /// register allocation overflow
    RegisterOverflow {
        required: u8,   // number of registers needed
    },
}
```

### Error classification (corresponding to the D46 five-layer model)

| Error layer | Corresponding error | Example |
|--------|---------|------|
| **Type error** | ParseError | `Xabc` (non-numeric), `G` without a numeric value, numeric value out of F64 range |
| **Transport error** | N/A | the compiler does not involve network I/O |
| **Resource error** | RegisterOverflow | more than 16 registers after complex macro expansion |
| **Discovery error** | N/A | the compiler does not involve component discovery |
| **Scheduling error** | N/A | the compiler is batch conversion, with no scheduling semantics |

### Error example scenarios

| Input | Error type | Error message |
|------|---------|---------|
| `G999` | UnsupportedCommand { line: 1, code: "G999" } | unimplemented G-code command |
| `G2 X50` | MissingParameter { line: 1, param: "I or J or R" } | arc is missing the center or radius parameter |
| `X10.5` (no motion mode) | ParseError { line: 1, msg: "no motion mode" } | a coordinate word appears before the first G0/G1 |
| `G1 F` (F value missing) | MissingParameter { line: 1, param: "F" } | G1 requires a feed rate |
| empty file | Ok(empty HalProgram) | empty input → empty program (not an error) |

### Error recovery strategy

Phase 1 adopts a **fail-fast** strategy: return `Err(GCodeError)` immediately upon the first error. It does not attempt error recovery or skip the error line to continue compiling — this is consistent with the behavior of the ST/IL compilers. Later stages may consider a GRBL-like "Check Mode" — detecting all errors without executing motion and reporting them in aggregate.

---

## Limitations and Roadmap

### Phase 1 limitations

| Limitation | Impact | Mitigation |
|------|------|---------|
| no motion planner | G0 jumps instantaneously, G1 moves at constant velocity, no acceleration control | suitable for simulation/verification, not for real machining |
| 10ms cycle precision | high-speed CNC (1000mm/s) precision ~10mm/cycle | Phase 2 dedicated RT thread (< 1ms) |
| G2/G3 parse-only | arcs generate no motion IR | Phase 2 implements Bresenham arc interpolation |
| three-axis limitation (X/Y/Z) | A/B/C rotary axes unsupported | Phase 3 extends to multiple axes |
| no cutter compensation | not usable for actual machining | Phase 3 introduces G40/G41/G42 |
| no subroutines/macros | complex machining strategies require external expansion | Phase 3-4 introduces M98/M99 and a macro system |
| G-code dialect differences | RS274/GRBL/Klipper/Mach3 each have extensions | Phase 1 selects the intersection subset |
| modal state memory not queryable at runtime | the runtime cannot obtain states such as "currently G90/G91" | expose limited information through the `motion.state` Signal |

### Phase 2 roadmap

- **Motion planner**: trapezoidal velocity profile (trapezoidal profile), S-curve jerk control, look-ahead path buffering
- **G2/G3 arc interpolation**: Bresenham arc algorithm or midpoint circle algorithm, supporting I/J/K center offset and R radius modes
- **Dedicated RT thread**: separate motion execution from the scan-cycle engine into a dedicated RT thread, reducing the cycle to < 1ms
- **G93/G94 feed modes**: inverse time feed (inverse time) support
- **velocity Signal write**: real-time velocity generated by the motion planner is written to `axis.N.vel`

### Phase 3 roadmap

- **Multi-axis support**: A/B/C rotary axes (`axis.3`–`axis.5`), multi-axis coordinated interpolation
- **Kinematic models**: Cartesian / CoreXY / Delta / SCARA forward and inverse kinematics
- **Cutter compensation**: cutter radius compensation (G40/G41/G42), tool length compensation (G43/G49)
- **Canned cycles**: G81-G89 drilling cycles
- **Coordinate systems**: G54-G59 multi-coordinate-system support
- **Subroutines**: M98/M99 subroutine calls and nesting

### Phase 4 roadmap

- **Macro system**: G-code variables and expressions, similar to Klipper macros or Fanuc Macro B
- **Studio integration**: G-code editor (CodeMirror 6 + syntax highlighting + real-time compilation feedback), G-code path preview panel
- **Advanced motion planning**: path blending (path blending), jerk-limited control, curvature-adaptive feed

---

## Reference Value for OpenDIADS

### Architecture validation

The G-code compiler design directly validates the core assumptions of the OpenDIADS architecture:

1. **HAL IR as a universal compiler target**: the existing 30+ opcodes cover G-code motion semantics without needing new ones. The Load/Store/Add/Sub/Jump/Eq/Halt combination is sufficient to express the per-cycle incremental motion model — validating the design goal of D22 that "the compiler front end can be independently replaced".

2. **Signal as a device abstraction**: axis position, velocity, enable, and spindle state are all expressed through existing Signal primitives (one of the three D10 primitives), with no need to introduce new communication mechanisms. This validates that Signal's "single-writer multi-reader latest-value" semantics naturally fit motion control scenarios.

3. **CNC suitability of the scan-cycle engine**: when motion spans hundreds of cycles, only a small number of IR instructions (3-8) are executed per cycle. At a 10ms cycle the instruction execution time is < 1μs, and the motion computation overhead is negligible — the bottleneck is cycle precision rather than computing power.

4. **Compile-time optimization vs. runtime overhead**: G90/G91/G20/G21 are fully resolved at compile time into absolute values and millimeter units, with zero modal semantic overhead at runtime. This validates the effectiveness of the Config Barrier pattern (D17), which separates "configuration" from "execution", within the compiler pipeline.

### Competitor benchmarking

| Feature | GRBL | LinuxCNC | OpenDIADS G-code |
|------|------|----------|:---:|
| G-code parsing architecture | two-pass parsing (gcode.c) | RS274NGC interpreter | two-pass parsing + modal merge |
| Output format | motion block → planner buffer | NML messages | HalProgram (unified IR) |
| Motion execution | interrupt-driven stepper ISR | RT thread + HAL signals | scan-cycle VM + Signal |
| Compile-time resolution | partial (G90/G91 resolved at runtime) | runtime resolution | **fully compile-time resolution** |
| Language independence | C only | C + HAL components | 6 source languages → same IR |
| Motion planner | trapezoidal velocity profile + look-ahead | trapezoidal + S-curve | Phase 2 planning |
| Multi-axis support | 3 axes | 9 axes | 3 axes (Phase 1) → 6+ axes (Phase 3) |

### Design decision summary

| Decision | ID | Content | Basis |
|------|:---:|------|------|
| G-code→HAL IR compilation | D55 | compile G-code as the 6th source language into HalProgram | D22 (multi-front-end single-back-end compiler strategy) |
| Compile-time modal resolution | — | G90/G91/G20/G21/F resolved at compile time into absolute values and mm/cycle | GRBL validates the feasibility of two-pass parsing; reduces runtime overhead |
| G1 stepping loop | — | per-cycle incremental accumulation, constant-velocity motion | the scan-cycle engine cannot guarantee microsecond-level timing |
| G0 direct write | — | single-cycle write of the target position | rapid positioning needs no real trajectory in simulation |
| G2/G3 deferred | — | Phase 1 parse-only | arc interpolation requires the motion planner (Phase 2) |
| hand-written lexer/parser | — | zero external parsing library dependencies | G-code syntax is extremely simple (< 20 token types) |
| zero new VM opcodes | — | reuse the existing 30+ opcodes | Load/Store/Add/Sub/Jump/Eq/Halt is sufficient |

---

## Reference Documents

- `docs/reference/grbl.md` — GRBL G-code parser architecture, two-pass parsing, modal group definitions
- `docs/reference/linuxcnc.md` — LinuxCNC RS274NGC interpreter, HAL signal architecture
- `docs/reference/klipper.md` — G-code macro system reference
- `docs/modules/hal/hal-protocol-design.md` — Signal naming convention `motion.axis.N.pos`
- `docs/modules/compiler/hal-ir-design.md` — HAL IR format, HalProgram structure
- `crates/openDIADS-hal-ir/src/instruction.rs` — complete opcode definitions (30+ opcodes)
- `crates/openDIADS-hal-ir/src/program.rs` — HalProgram + SignalBinding structure
- reference-design plan path (`.sisyphus/plans/add-gcode-compiler/proposal.md`, not in this repo) — this change proposal
- reference-design plan path (`.sisyphus/plans/add-gcode-compiler/design.md`, not in this repo) — detailed design document