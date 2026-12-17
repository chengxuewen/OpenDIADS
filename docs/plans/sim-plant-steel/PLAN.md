# Plant Simulation and the Steel Target Implementation Plan

> Plan status (2026-12-17 sync): Track A landed; Track B landed as a **manual Renode run only**
> (not a gate/CI leg). D233's steel/Renode cross-target gate scripts/corpus/CI job remain owed
> (absent today; see D233). Ruling sync D227-D252: D232 requires the product simulator and
> steel target to drive the same C89 core through a safe wrapper (Rust `Interp` becomes a
> test-only oracle; refactor/differential tests owed); D233 makes the steel/Renode cross-target
> path a first-class `check.sh` leg with a required provisioned CI/release job; D251 sequences
> this work with the dependency DAG/walking skeleton (plan exists; Batch 0: E0-2/E0-3/E0-6 + Batch 1 E0-10/E0-7/P1-3 landed, later slices not authorized);
> D229/D230/D235/D237/D247 add contract-first traceability, strict gates and verification
> evidence. No code/script changed in this sync.

> **For agentic workers:** REQUIRED SUB-SKILL: Use parallel-subagent-delivery (recommended, for multi-task dispatch) or executing-plans (inline) to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the simulator a world to control (plant models driven between passes on a virtual clock) and prove the same image runs on a Cortex-M3, by compiling the C89 core for ARM and running it under Renode.

**Architecture:** Two tracks that share one image. Track A adds a between-pass hook, three built-in plant models, a virtual clock and a `sim.yaml` reader to `opendiads-sim` and `opendiads-cli`; the C89 core is not touched. Track B first wires the existing Linux shim into execution (its three functions have no caller today), then adds a bare-metal shim and start-up file under `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/`, an ARM build, a Renode script and a cross-target gate leg that compares the signal array produced on ARM against the one produced on x86.

**Tech Stack:** Rust (edition 2024, MSRV 1.85, no new external crates), C89 (ARM GCC from the Ubuntu archive), CMake 3.16+, Renode (the `.deb` package), bash gate legs.

**Spec:** The rulings D64-D69 in `.agents/memorys/decisions.md`. This plan implements:
- D64 (plant on the host, between passes, signal-array only) -- Track A
- D65 (models are code, the choice is configuration, three built-ins first) -- Track A
- D66 (`sim.yaml` is its own file; `project.yaml` keeps five fields) -- Track A
- D67 (bare-metal shim = three core functions plus minimal start-up, nothing more) -- Track B
- D68 (cross tools from a provisioning script; tools never enter git) -- Track B
- D69 (simulation time is virtual, a fixed step per pass, never the host clock) -- Track A

## Global Constraints

- The C89 core (`src/vm.c`, `src/sched.c`, `src/hal.c`, `src/ring.c`, `include/*.h`) is NOT modified by any task in this plan. A task that appears to need a core change is a STOP: report it, do not make it.
- The reference interpreter (`crates/opendiads-sim/src/interp.rs`) is changed in exactly one way: Task 3 adds `begin_pass` and makes `run_passes` call it (D71). Its reading of the contract -- opcodes, load rules, arithmetic, the pass-boundary resets -- is not modified.
- No new external crate. The workspace has zero external dependencies and this plan keeps that (`[workspace.dependencies]` in the root `Cargo.toml` stays empty).
- All artifacts are English (C1). Chat may be Chinese.
- Every gate leg added here is observed RED once by a named sabotage before it is trusted (C0). The sabotage is written in the task.
- Never run a workspace-wide `cargo fmt`. Format only touched files: `rustfmt --edition 2024 <file>`.
- Run cargo through the project toolchain: `bash scripts/toolchain.sh` resolves it; on this box pixi is at `~/.pixi/bin/pixi` and is not on PATH. Use `bash -c`, never `bash -lc`.
- Sub-repo work (Track B) is committed in `3rdparty/OpenDIADS-RTE`, then the main repo bumps the gitlink in a separate `chore(deps): bump OpenDIADS-RTE <old>..<new>` commit.
- Commit messages: `type(scope): doing`, imperative, subject and body lines at most 72 characters, body as short bullets.
- Neither the ARM compiler nor Renode is ever committed (D68). Only the provisioning script is.

## Review Focus

These are conditions the rulings imply but a task's own happy-path test would not exercise. Each has its test in the task named.

1. A `sim.yaml` that names a model which does not exist must be rejected with the model's name in the message, not ignored or defaulted -- Task 4.
2. A `sim.yaml` whose plant writes a signal index past the signal count must be rejected before the first pass, not panic mid-run -- Task 4.
3. A program that is still running when the pass budget is exhausted must end with a distinct "budget exhausted" outcome, not be reported as a normal stop -- Task 6.
4. A pass that faults must stop the run and report the fault; the plant must not run once more on the outputs of a faulted pass -- Task 6.
5. A `sim.yaml` that is empty or holds no `plant` key must behave exactly as if the file were absent -- Task 5.
6. On ARM, an image whose checksum is wrong must be rejected with the same rule-6 code as on x86 -- Task 12.

---

## Track A -- the plant

Four tasks, in order. Each leaves the workspace compiling and the gate green.

### Task 1: The virtual clock

**Files:**
- Create: `crates/opendiads-sim/src/clock.rs`
- Modify: `crates/opendiads-sim/src/lib.rs`
- Test: `crates/opendiads-sim/tests/clock.rs`

**Interfaces:**
- Consumes: nothing.
- Produces: `pub struct Clock` with `Clock::new(step_us: u32) -> Clock`, `Clock::now_us(&self) -> u32`, `Clock::advance(&mut self)`, `Clock::step_us(&self) -> u32`.

- [ ] **Step 1: Write the failing test**

```rust
use opendiads_sim::Clock;

#[test]
fn a_clock_starts_at_zero_and_advances_by_its_step() {
    let mut c = Clock::new(1_000);
    assert_eq!(c.now_us(), 0);
    c.advance();
    assert_eq!(c.now_us(), 1_000);
    c.advance();
    assert_eq!(c.now_us(), 2_000);
    assert_eq!(c.step_us(), 1_000);
}

#[test]
fn a_clock_wraps_like_the_core_tick_it_feeds() {
    // D27: the core compares time by wrap-safe difference, so the clock must wrap at u32.
    let mut c = Clock::new(0xFFFF_FFF0);
    c.advance();
    c.advance();
    assert_eq!(c.now_us().wrapping_sub(0xFFFF_FFF0), 0xFFFF_FFF0);
}

#[test]
fn two_clocks_with_the_same_step_never_disagree() {
    let mut a = Clock::new(7);
    let mut b = Clock::new(7);
    for _ in 0..1_000 {
        a.advance();
        b.advance();
    }
    assert_eq!(a.now_us(), b.now_us());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test clock'`
Expected: FAIL with `unresolved import opendiads_sim::Clock`

- [ ] **Step 3: Add `pub mod clock;` and `pub use clock::Clock;` to `lib.rs`, then implement `Clock` in `clock.rs`**

`now_us` is `wrapping_add` of the step onto a `u32` held in the struct. There is no call to `std::time` anywhere in the file (D69).

- [ ] **Step 4: Run test to verify it passes**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test clock'`
Expected: PASS, 3 tests

- [ ] **Step 5: Commit**

```bash
git add crates/opendiads-sim/src/clock.rs crates/opendiads-sim/src/lib.rs crates/opendiads-sim/tests/clock.rs
git commit -m "feat(sim): add the virtual clock, a fixed step per pass"
```

### Task 2: The plant trait and the three built-in models

**Files:**
- Create: `crates/opendiads-sim/src/plant.rs`
- Modify: `crates/opendiads-sim/src/lib.rs`
- Test: `crates/opendiads-sim/tests/plant.rs`

**Interfaces:**
- Consumes: nothing.
- Produces:
  - `pub trait Plant { fn step(&mut self, signals: &mut [i32]); }`
  - `pub struct Tank { .. }` with `Tank::new(fill_signal: usize, drain_signal: usize, level_signal: usize, level_per_pass: i32)`
  - `pub struct Delay { .. }` with `Delay::new(input_signal: usize, output_signal: usize, passes: usize)`
  - `pub struct OnOff { .. }` with `OnOff::new(command_signal: usize, state_signal: usize, on_above: i32, off_below: i32)`

All three indices are `usize`; the bounds check is the reader's job (Task 4), so `step` may index directly.

- [ ] **Step 1: Write the failing test**

```rust
use opendiads_sim::{Delay, OnOff, Plant, Tank};

#[test]
fn a_tank_rises_while_filling_and_falls_while_draining() {
    // level_per_pass is scaled by 1000 so the integer signal can carry a fraction.
    let mut t = Tank::new(0, 1, 2, 1_500);
    let mut s = [0i32; 3];
    s[0] = 1; // fill on
    t.step(&mut s);
    t.step(&mut s);
    assert_eq!(s[2], 3_000);
    s[0] = 0; s[1] = 1; // drain instead
    t.step(&mut s);
    assert_eq!(s[2], 1_500);
}

#[test]
fn a_tank_never_leaves_zero_to_full() {
    let mut t = Tank::new(0, 1, 2, 5_000);
    let mut s = [0i32; 3];
    s[0] = 1;
    for _ in 0..10 { t.step(&mut s); }
    assert_eq!(s[2], 10_000, "the level stops at full");
    s[0] = 0; s[1] = 1;
    for _ in 0..10 { t.step(&mut s); }
    assert_eq!(s[2], 0, "the level stops at empty");
}

#[test]
fn a_delay_reproduces_its_input_n_passes_later() {
    let mut d = Delay::new(0, 1, 3);
    let mut s = [0i32; 2];
    s[0] = 42;
    d.step(&mut s); assert_eq!(s[1], 0);
    d.step(&mut s); assert_eq!(s[1], 0);
    d.step(&mut s); assert_eq!(s[1], 0);
    d.step(&mut s); assert_eq!(s[1], 42);
}

#[test]
fn an_onoff_device_latches_between_its_two_thresholds() {
    let mut d = OnOff::new(0, 1, 80, 20);
    let mut s = [0i32; 2];
    s[0] = 50;
    d.step(&mut s);
    assert_eq!(s[1], 0, "50 is below the switch-on threshold");
    s[0] = 85; d.step(&mut s);
    assert_eq!(s[1], 1);
    s[0] = 50; d.step(&mut s);
    assert_eq!(s[1], 1, "50 is between the thresholds, so it stays on");
    s[0] = 10; d.step(&mut s);
    assert_eq!(s[1], 0);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test plant'`
Expected: FAIL with `unresolved import opendiads_sim::Plant`

- [ ] **Step 3: Add `pub mod plant;` and `pub use plant::{Delay, OnOff, Plant, Tank};` to `lib.rs`, then implement the trait and the three models in `plant.rs`**

`Tank` holds the level as `i32` in its own field and writes it to `level_signal` each step; it clamps to `0..=10_000`. `Delay` holds a `VecDeque<i32>` of length `passes`, initialized to zero. `OnOff` holds a `bool` state.

- [ ] **Step 4: Run test to verify it passes**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test plant'`
Expected: PASS, 4 tests

- [ ] **Step 5: Commit**

```bash
git add crates/opendiads-sim/src/plant.rs crates/opendiads-sim/src/lib.rs crates/opendiads-sim/tests/plant.rs
git commit -m "feat(sim): add the plant trait and three built-in models"
```

### Task 3: The signal array with an optional plant between passes

**Files:**
- Create: `crates/opendiads-sim/src/session.rs`
- Modify: `crates/opendiads-sim/src/interp.rs` (`run_passes`, lines 282-290: factor the resets into `begin_pass`)
- Modify: `crates/opendiads-sim/src/lib.rs`
- Test: `crates/opendiads-sim/tests/session.rs`

**Interfaces:**
- Consumes: `Interp` (existing) plus its new `begin_pass` (this task, D71), `Plant` (Task 2), `Clock` (Task 1).
- Produces:
  - `pub enum Stop { Halted, PassesDone, BudgetExhausted, Fault(String) }`
  - `pub struct Session`
  - `Session::new(image: &[u8], signal_count: usize, plant: Option<Box<dyn Plant>>, clock: Clock) -> Result<Session, LoadError>`
  - `Session::run(&mut self, max_passes: usize, step_cap: usize) -> Stop`
  - `Session::now_us(&self) -> u32`, `Session::signal(&self, i: usize) -> i32`, `Session::signals(&self) -> &[i32]`

- [ ] **Step 1: Write the failing test**

The image is the one the repo already compiles: the source `x := 0; while x <> 5 do x := x + 1; end_while; S[0] := x;` through `opendiads_st::lower_image`, decoded with `opendiads_bytecode::parse_image(&encode_hex(..))` and its `.image` field.

```rust
use opendiads_sim::{Delay, Session, Stop};

fn image() -> Vec<u8> {
    let src = "x := 0; while x <> 5 do x := x + 1; end_while; S[0] := x;";
    let p = opendiads_st::parse_source(src).unwrap();
    opendiads_st::lower_image(&p).unwrap()
}

#[test]
fn a_session_without_a_plant_runs_the_image_and_stops_at_the_pass_budget() {
    let mut s = Session::new(&image(), 2, None, Clock::new(1_000)).unwrap();
    let stop = s.run(3, 10_000);
    assert_eq!(stop, Stop::PassesDone);
    assert_eq!(s.signal(0), 5);
    // 3_000 proves three passes ran: without begin_pass the 2nd and 3rd are silent no-ops (D71).
    assert_eq!(s.now_us(), 3_000);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test session'`
Expected: FAIL with `unresolved import opendiads_sim::Session`

- [ ] **Step 3: Add `pub mod session;` and `pub use session::{Session, Stop};` to `lib.rs`, then implement `Session` in `session.rs`**

First factor the pass boundary. `pub fn begin_pass(&mut self)` on `Interp` does exactly what `run_passes` does today at the top of each pass -- return at once when `self.err` is `Some` (the D32 latch), else set `pc = 0`, `flags_zero = false`, `halted = false` -- and `run_passes` becomes `for _ in 0..passes { self.begin_pass(); self.run(step_cap)?; }`. This is required because `Interp` has no other way to start a second pass: after a halt a plain `run` returns `Ok` without executing anything (measured: `result=() halted=true signal0=5`).

`Session::run` loops `max_passes` times. Each iteration: call `interp.begin_pass()`; then one pass with `Interp::run(step_cap)`; on `Err(Fault::Watchdog)` return `Stop::BudgetExhausted`; on any other fault return `Stop::Fault`; then, only if the pass succeeded, call `plant.step(signals)` and `clock.advance()`. A pass that ends because the step budget ran out does not call the plant and does not advance the clock. The session reads and writes the signals through `Interp::signal` and `set_signal`, copying into a scratch `Vec` once per pass.

- [ ] **Step 3b: Add one direct test of `begin_pass` on `Interp`, in `crates/opendiads-sim/tests/session.rs`**

```rust
#[test]
fn begin_pass_starts_a_second_pass_and_the_signals_survive() {
    let raw = image();
    let img = opendiads_bytecode::parse_image(&opendiads_bytecode::encode_hex(&raw)).unwrap();
    let mut it = opendiads_sim::Interp::load(&img.image, 2).unwrap();
    it.run(10_000).unwrap();
    assert!(it.halted(), "the first pass halts");
    it.set_signal(1, 77);
    it.begin_pass();
    assert!(!it.halted(), "begin_pass clears the halt flag");
    it.run(10_000).unwrap();
    assert!(it.halted(), "the second pass ran and halted again");
    assert_eq!(it.signal(1), 77, "the signal array survives the boundary (D32)");
}
```

Observe it red once (C0): comment out the `it.begin_pass();` line and run the test -- it must FAIL at `!it.halted()`, because the second `run` is a silent no-op. Restore the line and see it pass.

- [ ] **Step 4: Run test to verify it passes**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test session'`
Expected: PASS, 2 tests

- [ ] **Step 5: Add the three tests that pin the Review Focus items 3, 4 and the plant timing**

```rust
#[test]
fn an_exhausted_pass_budget_is_a_distinct_outcome() {
    // step_cap 1 cannot finish a program that needs more than one instruction.
    let mut s = Session::new(&image(), 2, None, Clock::new(1_000)).unwrap();
    assert_eq!(s.run(3, 1), Stop::BudgetExhausted);
    assert_eq!(s.now_us(), 0, "a pass that did not finish does not advance time");
}

#[test]
fn a_division_by_zero_stops_the_run_and_the_plant_does_not_run_on_it() {
    let src = "S[0] := 1 / 0;";
    let p = opendiads_st::parse_source(src).unwrap();
    let img = opendiads_st::lower_image(&p).unwrap();
    let mut s = Session::new(&img, 2, Some(Box::new(Delay::new(1, 1, 1))), Clock::new(1_000)).unwrap();
    assert!(matches!(s.run(5, 10_000), Stop::Fault(_)));
    assert_eq!(s.now_us(), 0);
}

#[test]
fn the_plant_runs_after_each_pass_and_sees_that_pass_output() {
    // A delay of one pass copies S[0] to S[1]; S[0] becomes 5 on the first pass.
    let mut s = Session::new(&image(), 2, Some(Box::new(Delay::new(0, 1, 1))), Clock::new(1_000)).unwrap();
    s.run(2, 10_000);
    assert_eq!(s.signal(1), 5);
}
```

- [ ] **Step 6: Run all session tests**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-sim --test session'`
Expected: PASS, 4 tests

- [ ] **Step 7: Commit**

```bash
git add crates/opendiads-sim/src/session.rs crates/opendiads-sim/src/lib.rs crates/opendiads-sim/src/interp.rs crates/opendiads-sim/tests/session.rs
git commit -m "feat(sim): run passes with a plant between them on a virtual clock"
```

> **Correction to Task 3, Step 1:** the `use` line must be
> `use opendiads_sim::{Clock, Delay, Session, Stop};` -- the test body uses `Clock::new`.

### Task 4: The `sim.yaml` reader

**Files:**
- Create: `crates/opendiads-cli/src/simconf.rs`
- Modify: `crates/opendiads-cli/src/lib.rs`
- Test: `crates/opendiads-cli/tests/simconf.rs`

**Interfaces:**
- Consumes: nothing from the CLI. It depends on `opendiads-sim` for the model types.
- Produces:
  - `pub struct SimConf { pub pass_period_us: u32, pub plant: Option<PlantConf> }`
  - `pub enum PlantConf { Tank { fill: usize, drain: usize, level: usize, level_per_pass: i32 }, Delay { input: usize, output: usize, passes: usize }, OnOff { command: usize, state: usize, on_above: i32, off_below: i32 } }`
  - `pub struct SimConfError { pub line: Option<usize>, pub message: String }` with `Display` writing `sim.yaml:{line}: {message}`
  - `pub fn load_sim_conf(path: &Path, signal_count: usize) -> Result<Option<SimConf>, SimConfError>` -- `Ok(None)` when the file does not exist
  - `pub fn parse_sim_conf(text: &str, signal_count: usize) -> Result<SimConf, SimConfError>`

`crates/opendiads-cli/Cargo.toml` gains `opendiads-sim = { version = "0.1.0", path = "../opendiads-sim" }` under `[dependencies]`.

The file format is the same block-style subset `project.yaml` accepts: `key: value`, one level of nesting, no lists, no flow style. `manifest::flatten` is private and hard-codes the `project.yaml` file name in its errors, so this module carries its own small reader of the same shape rather than widening the manifest module.

The accepted keys:

```yaml
pass_period_us: 1000
plant:
  model: tank
  fill: 0
  drain: 1
  level: 2
  level_per_pass: 1500
```

`model` is one of `tank`, `delay`, `onoff`. Each model requires exactly its own keys: `tank` needs `fill`, `drain`, `level`, `level_per_pass`; `delay` needs `input`, `output`, `passes`; `onoff` needs `command`, `state`, `on_above`, `off_below`.

- [ ] **Step 1: Write the failing tests**

```rust
use opendiads_cli::simconf::{parse_sim_conf, PlantConf};

#[test]
fn a_tank_file_parses_into_its_fields() {
    let text = "pass_period_us: 1000\nplant:\n  model: tank\n  fill: 0\n  drain: 1\n  level: 2\n  level_per_pass: 1500\n";
    let c = parse_sim_conf(text, 3).unwrap();
    assert_eq!(c.pass_period_us, 1_000);
    assert!(matches!(c.plant, Some(PlantConf::Tank { fill: 0, drain: 1, level: 2, level_per_pass: 1500 })));
}

#[test]
fn a_file_with_no_plant_section_is_valid() {
    let c = parse_sim_conf("pass_period_us: 500\n", 8).unwrap();
    assert_eq!(c.pass_period_us, 500);
    assert!(c.plant.is_none());
}

#[test]
fn an_empty_file_takes_the_default_period() {
    let c = parse_sim_conf("# nothing but a comment\n", 8).unwrap();
    assert_eq!(c.pass_period_us, 1_000);
    assert!(c.plant.is_none());
}

#[test]
fn an_unknown_model_is_named_in_the_error() {
    let text = "plant:\n  model: centrifuge\n";
    let e = parse_sim_conf(text, 8).unwrap_err();
    assert_eq!(e.line, Some(2));
    assert!(e.message.contains("centrifuge"), "{}", e.message);
}

#[test]
fn a_signal_index_past_the_signal_count_is_rejected_before_any_pass() {
    let text = "plant:\n  model: delay\n  input: 0\n  output: 9\n  passes: 1\n";
    let e = parse_sim_conf(text, 8).unwrap_err();
    assert_eq!(e.line, Some(4));
    assert!(e.message.contains("output"), "{}", e.message);
}

#[test]
fn a_missing_required_key_is_named() {
    let text = "plant:\n  model: tank\n  fill: 0\n";
    let e = parse_sim_conf(text, 8).unwrap_err();
    assert!(e.message.contains("drain"), "{}", e.message);
}

#[test]
fn an_unknown_key_is_rejected_rather_than_ignored() {
    let e = parse_sim_conf("pass_period_us: 1000\nspeed: fast\n", 8).unwrap_err();
    assert!(e.message.contains("speed"), "{}", e.message);
}

#[test]
fn a_zero_period_is_rejected() {
    let e = parse_sim_conf("pass_period_us: 0\n", 8).unwrap_err();
    assert!(e.message.contains("pass_period_us"), "{}", e.message);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-cli --test simconf'`
Expected: FAIL with `unresolved import opendiads_cli::simconf`

- [ ] **Step 3: Add `opendiads-sim` to the CLI's `[dependencies]`, add `pub mod simconf;` to the CLI's `lib.rs`, and implement `simconf.rs`**

The line parser follows `manifest::flatten` (strip ` #` comments, reject tabs, `key: value`, one nesting level) but every error says `sim.yaml`. Reading an integer is a helper returning `Result<i64, SimConfError>`; negative values are allowed only for `level_per_pass`, `on_above` and `off_below`.

- [ ] **Step 4: Run test to verify it passes**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-cli --test simconf'`
Expected: PASS, 8 tests

- [ ] **Step 5: Add `load_sim_conf` and its two tests**

```rust
#[test]
fn a_missing_file_is_none_not_an_error() {
    let p = std::env::temp_dir().join("simconf-absent-test/sim.yaml");
    assert_eq!(load_sim_conf(&p, 8).unwrap(), None);
}

#[test]
fn a_present_file_is_read_and_parsed() {
    let dir = std::env::temp_dir().join("simconf-present-test");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("sim.yaml");
    std::fs::write(&p, "pass_period_us: 250\n").unwrap();
    assert_eq!(load_sim_conf(&p, 8).unwrap().map(|c| c.pass_period_us), Some(250));
    std::fs::remove_dir_all(&dir).unwrap();
}
```

`SimConf` and `PlantConf` derive `Debug, Clone, PartialEq, Eq` so `assert_eq!` on `Option<SimConf>` compiles. `load_sim_conf` returns `Ok(None)` only for `ErrorKind::NotFound`; any other read error is a `SimConfError` with `line: None`.

- [ ] **Step 6: Run the whole simconf test file**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-cli --test simconf'`
Expected: PASS, 10 tests

- [ ] **Step 7: Commit**

```bash
git add crates/opendiads-cli/Cargo.toml crates/opendiads-cli/src/lib.rs crates/opendiads-cli/src/simconf.rs crates/opendiads-cli/tests/simconf.rs Cargo.lock
git commit -m "feat(cli): read the plant configuration from sim.yaml"
```

### Task 5: `opendiads run` drives a session

**Files:**
- Modify: `crates/opendiads-cli/src/main.rs` (`fn run`, currently one pass)
- Test: `crates/opendiads-cli/tests/run_sim.rs`

**Interfaces:**
- Consumes: `simconf::{load_sim_conf, PlantConf, SimConf}` (Task 4); `opendiads_sim::{Clock, Delay, OnOff, Plant, Session, Stop, Tank}` (Tasks 1-3).
- Produces: no new public item. The binary's `run` verb gains one optional flag, `--passes <n>` (default 1), and its output gains one line.

Behaviour: `opendiads run --project <file>` looks for `sim.yaml` beside `project.yaml`. With no `sim.yaml`, it runs one pass and prints `signals: [..]` exactly as today. With a `sim.yaml`, it runs `--passes` passes with the configured plant and clock, then prints `signals: [..]` and `virtual time: <n> us`.

- [ ] **Step 1: Write the failing integration test**

The test builds a temporary project directory from `examples/g001` (copy `project.yaml` and `src/`), runs `opendiads build`, then `opendiads run` with and without a `sim.yaml`. The binary path is `env!("CARGO_BIN_EXE_opendiads")`.

```rust
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> Command { Command::new(env!("CARGO_BIN_EXE_opendiads")) }

fn project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("run-sim-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/g001");
    for f in ["project.yaml", "src/g001.st"] {
        let to = dir.join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(src.join(f), &to).unwrap();
    }
    dir
}

fn run_in(dir: &Path, extra: &[&str]) -> (bool, String) {
    let out = bin().current_dir(dir)
        .args(["run", "--project", "project.yaml"]).args(extra).output().unwrap();
    (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned());
}

#[test]
fn without_sim_yaml_run_behaves_as_before() {
    let d = project("plain");
    assert!(bin().current_dir(&d).args(["build", "--project", "project.yaml"]).status().unwrap().success());
    let (ok, out) = run_in(&d, &[]);
    assert!(ok);
    assert!(out.starts_with("signals: ["), "{out}");
    assert!(!out.contains("virtual time"), "{out}");
}

#[test]
fn with_sim_yaml_run_reports_virtual_time() {
    let d = project("timed");
    assert!(bin().current_dir(&d).args(["build", "--project", "project.yaml"]).status().unwrap().success());
    std::fs::write(d.join("sim.yaml"), "pass_period_us: 250\n").unwrap();
    let (ok, out) = run_in(&d, &["--passes", "4"]);
    assert!(ok);
    assert!(out.contains("virtual time: 1000 us"), "{out}");
}

#[test]
fn an_empty_sim_yaml_behaves_as_if_absent() {
    let d = project("empty");
    assert!(bin().current_dir(&d).args(["build", "--project", "project.yaml"]).status().unwrap().success());
    std::fs::write(d.join("sim.yaml"), "").unwrap();
    let (ok, out) = run_in(&d, &[]);
    assert!(ok);
    assert!(!out.contains("virtual time"), "{out}");
}

#[test]
fn an_invalid_sim_yaml_exits_with_the_manifest_code() {
    let d = project("bad");
    assert!(bin().current_dir(&d).args(["build", "--project", "project.yaml"]).status().unwrap().success());
    std::fs::write(d.join("sim.yaml"), "plant:\n  model: centrifuge\n").unwrap();
    let out = bin().current_dir(&d).args(["run", "--project", "project.yaml"]).output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("centrifuge"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-cli --test run_sim'`
Expected: FAIL -- `with_sim_yaml_run_reports_virtual_time` and `an_invalid_sim_yaml_exits_with_the_manifest_code` fail; the other two may already pass

- [ ] **Step 3: Modify `fn run` and the argument parsing in `main.rs`**

Parse `--passes` with the existing `flag_value`; a value below 1 or non-numeric is a usage error (exit 2). Call `simconf::load_sim_conf(&root.join("sim.yaml"), SIGNAL_COUNT)`. `Err` prints the error and returns exit 3. `Ok(None)` keeps today's single pass and today's output. `Ok(Some(conf))` where `conf.plant.is_none()` AND `conf.pass_period_us` equals the default `1_000` is treated as "no configuration" (an empty or comment-only file behaves as if absent, D66 item 3): today's single pass and today's output. Any other `Ok(Some(conf))` builds the plant from `PlantConf` in a `match` with all three arms (no wildcard; `None` builds no plant), runs a `Session`, and prints the stop reason. Update the `USAGE` text to mention `--passes` and `sim.yaml`.

- [ ] **Step 4: Run test to verify it passes**

Run: `bash -c 'source scripts/toolchain.sh && $(opd_cargo_prefix) cargo test -p opendiads-cli --test run_sim'`
Expected: PASS, 4 tests

- [ ] **Step 5: Run the full gate and confirm the plant leg is the only change**

Run: `bash scripts/check.sh 2>&1 | tail -1`
Expected: `check.sh: ok=35 skip=1 fail=0` (the census is `ok=34 skip=1` before this track; the `plant` leg added at the end of Track A makes it 35)

- [ ] **Step 6: Commit**

```bash
git add crates/opendiads-cli/src/main.rs crates/opendiads-cli/tests/run_sim.rs
git commit -m "feat(cli): run a plant session from sim.yaml on a virtual clock"
```

### Track A gate leg

One leg covers both directions of the plant: `scripts/gate-plant.sh`, registered in `scripts/check.sh` as `plant` after `p2-exit`.

- [ ] The leg runs `cargo test -p opendiads-sim` and `cargo test -p opendiads-cli --test simconf --test run_sim`, and prints `ok   plant: N tests passed` or `FAIL plant` with the failing lines.
- [ ] **Observed red (C0)**: in `crates/opendiads-sim/src/session.rs`, swap the order so the plant runs before the pass instead of after. The leg must go red on `the_plant_runs_after_each_pass_and_sees_that_pass_output`. Restore the order.
- [ ] Register the leg by adding `plant` to the list in `scripts/check.sh` and one `case` line following the `p2-exit` line's shape.
- [ ] Commit: `git commit -m "feat(gate): add the plant leg, observed red on a reordered plant step"`

---

## Track B -- the steel target
> **Path note (D75).** The bare-metal port is `ports/arm-cm/none/gnu/`, not `ports/bare-metal/`.
> The depth follows one rule: a port is as deep as the number of things nothing else decides
> for it, so a bare-metal port names architecture, kernel and compiler while an OS-backed port
> names only the OS. Tasks below use the new path.


Six tasks. The order follows D67 item 4: the shim is wired into execution on Linux first, then written a second time for the microcontroller.

> **Fact found while writing this plan.** The Linux shim has FOUR functions, not three:
> `plat_init`, `plat_now_us`, `plat_signal_array`, `plat_signal_count`
> (`3rdparty/OpenDIADS-RTE/ports/linux/plat.c`). D67 says "three". Its intent -- only what the
> core needs -- is unchanged; the count is corrected when Track B lands.

### Task 6: The provisioning script

**Files:**
- Create: `scripts/provision-cross.sh`
- Modify: `bootstrap.sh` (one hint line in the verification hints stage)

**Interfaces:**
- Consumes: nothing.
- Produces: a script that, run as the user, installs `gcc-arm-none-eabi` from the Ubuntu archive and the Renode `.deb` from the official release page. It is idempotent: a second run reports each tool as already present.

- [ ] **Step 1: Write the script**

It checks for `arm-none-eabi-gcc` and for Renode before doing anything, and exits 0 without `sudo` when both are present. Each install is one `sudo apt-get install -y` line. Renode's package URL and version are two variables at the top of the file. The Renode section begins with a comment that the package's dependencies were not verified when the plan was written.

- [ ] **Step 2: Verify the ARM section against the archive, without installing**

Run: `apt-get install --simulate -y gcc-arm-none-eabi | grep -c '^Inst '`
Expected: `5` (five packages, all from `Ubuntu:20.04/focal`)

- [ ] **Step 3: The user runs the script (the agent has no administrator password)**

Run: `bash scripts/provision-cross.sh`
Expected: ends with `cross tools ready: arm-none-eabi-gcc <version>, renode <version>`

- [ ] **Step 4: Verify both tools answer**

Run: `arm-none-eabi-gcc --version | head -1 && renode --version 2>&1 | head -1`
Expected: a version line from each

- [ ] **Step 5: Confirm nothing large entered the repository**

Run: `git status --short | wc -l`
Expected: only `scripts/provision-cross.sh` and `bootstrap.sh`

- [ ] **Step 6: Commit**

```bash
git add scripts/provision-cross.sh bootstrap.sh
git commit -m "build: add the cross-tool provisioning script"
```

### Task 7: A header for the shim contract, and the Linux shim wired into execution

This task is in the sub-repo `3rdparty/OpenDIADS-RTE`.

**Files:**
- Create: `3rdparty/OpenDIADS-RTE/include/opendiads_plat.h`
- Create: `3rdparty/OpenDIADS-RTE/ports/linux/host.c`
- Create: `3rdparty/OpenDIADS-RTE/ports/linux/host_main.c`
- Modify: `3rdparty/OpenDIADS-RTE/ports/linux/plat.c` (include the new header; no behaviour change)
- Modify: `3rdparty/OpenDIADS-RTE/check.sh` (one new check)
- Modify: `3rdparty/OpenDIADS-RTE/ports/linux/test_plat.c` (drop its local prototypes; include the header)

**Interfaces:**
- Consumes: the core's `odi_vm_load`, `odi_sched_run_pass`, `odi_hal_signal_init`.
- Produces:
  - `include/opendiads_plat.h` declares exactly four functions: `int plat_init(void);`, `odi_u32 plat_now_us(void);`, `odi_signal *plat_signal_array(void);`, `odi_u32 plat_signal_count(void);` inside the same `extern "C"` guard shape `opendiads_bc.h` uses.
  - `int host_run_image(const odi_u8 *image, odi_u32 image_len, odi_u32 passes);` returning the core's status code.
- `host.c` holds `host_run_image` and links against whichever shim the build selects. `host_main.c` reads a `.hex` file, decodes it, calls `host_run_image` once per `--passes` argument (default 1), prints the signal array as `signals: [..]`, and exits 0 on `ODI_BC_OK`, 1 otherwise.

The core is not modified. `host.c` is the piece that was missing: today nothing links a shim to the core.

- [ ] **Step 1: Write the header and the failing check**

Add to `check.sh`, after leg 5b, a check that compiles `src/vm.c src/sched.c src/hal.c ports/linux/plat.c ports/linux/host.c ports/linux/host_main.c` with `-std=c89 -pedantic -Wall -Wextra -Werror` into `build/host`, then runs it on `tests/golden/g001_if_while.hex` and compares its output with `tests/golden/g001_if_while.expected`. The comparison is on the `signals:` line only.

- [ ] **Step 2: Run the check to verify it fails**

Run: `cd 3rdparty/OpenDIADS-RTE && bash check.sh 2>&1 | tail -4`
Expected: a red line for the new host check, because `host.c` does not exist yet

- [ ] **Step 3: Implement `host.c` and `host_main.c`**

`host_run_image` calls `plat_init`, `odi_hal_signal_init(plat_signal_array(), plat_signal_count(), 0)`, `odi_vm_load`, then `odi_sched_run_pass(&ctx, NULL, 0u)` `passes` times. The `.hex` decoding in `host_main.c` is the same two-hex-digits-per-byte scan the Rust `decode_hex` performs; a byte that is not hex makes the program exit 1.

- [ ] **Step 4: Run the check to verify it passes**

Run: `cd 3rdparty/OpenDIADS-RTE && bash check.sh 2>&1 | tail -2`
Expected: `check.sh: ok=12 fail=0` plus the one skip that is already there (the baseline measured before this task is `ok=11 fail=0`, with leg 4 skipped because this machine has no C++ compiler)

- [ ] **Step 5: Commit in the sub-repo, then bump the gitlink in the main repo**

The two commits are made back to back and belong to one task; Tasks 8, 9 and 10 end the same way (C2, user-adjudicated A). If a session stops between them, nothing is broken and no gate lies: the main-repo legs read the sub-repo's files directly, so they check the newer code, and only the recorded commit id is behind. To recover, confirm `git -C 3rdparty/OpenDIADS-RTE status --short` is empty, then make the main-repo commit below. No gate reports this state, so check `git -C 3rdparty/OpenDIADS-RTE log --oneline -1` against the recorded id when resuming.

```bash
cd 3rdparty/OpenDIADS-RTE
git add include/opendiads_plat.h ports/linux/host.c ports/linux/host_main.c ports/linux/plat.c ports/linux/test_plat.c check.sh
git commit -m "feat(ports): state the shim contract in a header and wire the linux shim into a host"
cd ../..
git add 3rdparty/OpenDIADS-RTE
git commit -m "chore(deps): bump OpenDIADS-RTE <old>..<new>"
```

### Task 8: The bare-metal shim and start-up file

This task is in the sub-repo.

**Files:**
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/plat.c`
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/start.c`
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/main.c`
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/ld/STM32F103XB.ld` (only if Task 9's linker step needs a script; a compiler flag is preferred)
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/README.md` (replace the placeholder text)

**Interfaces:**
- Consumes: `include/opendiads_plat.h` (Task 7), the core.
- Produces: the four `plat_*` functions for a Cortex-M3 at 72 MHz, and `start.c` providing the vector table, the reset entry, and a `main` that calls `host_run_image` on an image compiled into flash.

- `plat_now_us` reads the SysTick counter. SysTick is a 24-bit register that counts DOWN; a microsecond clock is `(LOAD - VAL) / 72` when SysTick is configured with no reload and the core clock divided by 72. Because the register is 24 bits and the contract's tick is 32, the function keeps a 32-bit accumulation: it reads VAL, and when the previous read was smaller it adds the wrap. This is the one piece of arithmetic in the shim and it carries the unit test in Step 3.
- `start.c` sets the stack top to the end of SRAM, places the vector table at flash address 0 with the reset entry first, and jumps to `main`.
- **Who defines what**: `start.c` defines the reset entry and the vector table ONLY. `main` is defined in a third file, `ports/arm-cm/none/gnu/main.c`, which is the only place that names the generated `image` and `image_len` symbols and calls `host_run_image(image, image_len, PASSES)`. `start.c` declares `int main(void);` and nothing more, so the start-up file never depends on any one test image. It is written in C with one `__attribute__((section(".vectors")))` on the table and no inline assembly except, if the compiler requires it, a single `__asm__("bkpt 0")` to stop at the end.
- `main` runs the image for the number of passes fixed by a `#define`, then writes the final signals to a fixed RAM location and stops. That RAM location is what Renode reads (Task 11).

The image is compiled into the firmware as a `const odi_u8` array. The array is produced from the `.hex` text by a shell step defined in Task 9; `tools/asm.c` is not changed.

- [ ] **Step 1: Write the wrap unit test for the clock accumulation**

`ports/arm-cm/none/gnu/test_clock.c` includes the shim with `PLAT_TEST` defined so the VAL register read is a function the test can set. It asserts: after `LOAD` ticks the accumulation equals `LOAD`, and after one full wrap the accumulation is `LOAD + 72`.

- [ ] **Step 2: Run it to verify it fails**

Run: `cd 3rdparty/OpenDIADS-RTE && gcc -std=c89 -pedantic -Wall -Wextra -Werror -DPLAT_TEST -Iinclude ports/arm-cm/none/gnu/plat.c ports/arm-cm/none/gnu/test_clock.c -o build/test_clock && build/test_clock`
Expected: FAIL (the shim does not exist)

- [ ] **Step 3: Implement `plat.c` so the test passes**

- [ ] **Step 4: Run it to verify it passes**

Run: the command from Step 2
Expected: `pass` for each check and exit 0

- [ ] **Step 5: Write `start.c` and the README, then commit in the sub-repo and bump the gitlink**

```bash
cd 3rdparty/OpenDIADS-RTE
git add ports/arm-cm/none/gnu
git commit -m "feat(ports): add the bare-metal shim and start-up for the stm32f103"
cd ../..
git add 3rdparty/OpenDIADS-RTE
git commit -m "chore(deps): bump OpenDIADS-RTE <old>..<new>"
```

### Task 9: Build the firmware for ARM

This task is in the sub-repo.

**Files:**
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/build.sh`
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/hex2c.sh`
- Create: `3rdparty/OpenDIADS-RTE/tests/steel/` (the cross-target corpus)
- Create: `3rdparty/OpenDIADS-RTE/tests/steel/g003_multi_pass.hex`, `.in`, `.expected`, `_pass1.expected` (copies of the four `tests/golden/g003_multi_pass*` files) and `g003_multi_pass.passes` (containing `2`)

The first corpus member is `g003_multi_pass`, not `g001_if_while`, for one reason: g001 writes `0` to `S[0]` and leaves every other signal at `0`, so an all-zero read cannot tell a correct run from a firmware that never ran. g003 accumulates `5` into `S[0]` on every pass (`S[0] = 5` after one pass, `10` after two), so the read proves both that the firmware ran and how many passes it ran.

**Interfaces:**
- Consumes: the core sources, `ports/arm-cm/none/gnu/plat.c`, `ports/arm-cm/none/gnu/start.c`, a `.hex` file.
- Produces: `build/steel/<name>.elf` and `build/steel/<name>.bin`.

- `hex2c.sh <file.hex>` prints a C file to stdout: `const odi_u8 image[] = { 0x.., ... };` and `const odi_u32 image_len = N;`. It reads only the hex digit pairs, so the header line and comments in a `.hex` file are skipped.
- `build.sh <name>` writes the generated C file into the build tree (never into the source tree), then runs:
  `arm-none-eabi-gcc -std=c89 -pedantic -Wall -Wextra -Werror -mcpu=cortex-m3 -mthumb -Os -ffreestanding -nostdlib -I include -I ports/arm-cm/none/gnu src/vm.c src/sched.c src/hal.c ports/arm-cm/none/gnu/plat.c ports/arm-cm/none/gnu/start.c ports/arm-cm/none/gnu/main.c <generated>.c -T <link script or flags> -o build/steel/<name>.elf`
  then `arm-none-eabi-objcopy -O binary` to the `.bin`.
- The core's `-std=c89 -pedantic -Wall -Wextra -Werror` flags are kept unchanged on ARM. That is the point of the task: the same strictness on the second target.

- [ ] **Step 1: Write `hex2c.sh` and check its output**

Run: `printf '4f 44 01 00\n' | bash ports/arm-cm/none/gnu/hex2c.sh /dev/stdin | grep -c '0x4f, 0x44, 0x01, 0x00'`
Expected: `1`

- [ ] **Step 2: Write `build.sh` and build g003_multi_pass**

Run: `bash ports/arm-cm/none/gnu/build.sh g003_multi_pass`
Expected: `build/steel/g003_multi_pass.elf` exists and the command printed no warning

- [ ] **Step 3: Confirm the firmware is freestanding**

Run: `arm-none-eabi-size build/steel/g003_multi_pass.elf`
Expected: a size table; the number is recorded in the README, not asserted

- [ ] **Step 4: Commit in the sub-repo and bump the gitlink**

```bash
cd 3rdparty/OpenDIADS-RTE
git add ports/arm-cm/none/gnu/build.sh ports/arm-cm/none/gnu/hex2c.sh tests/steel
git commit -m "build(ports): build the firmware for the cortex-m3 target"
cd ../..
git add 3rdparty/OpenDIADS-RTE
git commit -m "chore(deps): bump OpenDIADS-RTE <old>..<new>"
```

### Task 10: Run the firmware under Renode

This task is in the sub-repo.

**Files:**
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/renode/run.resc`
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/renode/steel.robot`
- Create: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/renode/__init__.py` (empty; Renode's test runner needs it to import the suite directory)

**Interfaces:**
- Consumes: `build/steel/<name>.bin` (Task 9).
- Produces: one Renode run per corpus member that loads the binary at flash address 0, runs until the firmware stops, reads the result words from RAM, and compares them with the expected signals.

Renode's own STM32F103 script uses these monitor commands, read from its `scripts/single-node/stm32f103.resc`: `mach create`, `machine LoadPlatformDescription @platforms/cpus/stm32f103.repl`, then `sysbus LoadBinary` or `sysbus LoadELF`. The result words are read with `sysbus ReadWord <address>` (the monitor syntax page documents `ReadByte`; `ReadWord` is to be confirmed on the first run -- see Step 2).

The end-of-run condition: the firmware ends in `bkpt 0` (Task 8), so the script runs for a bounded number of instructions and the test then reads RAM. **The exact monitor command for a bounded run is NOT verified in this plan.** Step 2 confirms it against `basic/control.html` before anything else is written.

- [ ] **Step 1: Confirm the two unverified commands against the Renode documentation**

Open `https://renode.readthedocs.io/en/latest/basic/control.html` and `.../basic/monitor-syntax.html`. Confirm (a) the command that runs the emulation for a bounded time or until a breakpoint, and (b) that `sysbus ReadWord` exists or which command reads a 32-bit word. Write both into a comment at the top of `run.resc`. If either differs from this plan, the plan's Step 3 follows the documentation.

- [ ] **Step 2: Run one firmware by hand**

Run: `renode --disable-gui --console ports/arm-cm/none/gnu/renode/run.resc` with `g003_multi_pass.bin`
Expected: the console shows the signals read from RAM as `10 0 0 0 0 0 0 0`

An all-zero line here is a FAILURE, not a pass: it is what a firmware that never executed also produces.

- [ ] **Step 3: Write `steel.robot` and run it**

Run: `renode-test ports/arm-cm/none/gnu/renode/steel.robot`
Expected: 1 test, 1 pass

- [ ] **Step 4: Commit in the sub-repo and bump the gitlink**

```bash
cd 3rdparty/OpenDIADS-RTE
git add ports/arm-cm/none/gnu/renode
git commit -m "test(ports): run the firmware under renode and read the result from ram"
cd ../..
git add 3rdparty/OpenDIADS-RTE
git commit -m "chore(deps): bump OpenDIADS-RTE <old>..<new>"
```

### Task 11: The cross-target gate leg

This task is in the main repo.

**Files:**
- Create: `scripts/gate-steel.sh`
- Modify: `scripts/check.sh` (register `steel` after `plant`)

**Interfaces:**
- Consumes: `opendiads-sim` (the x86 side), the Renode suite (Task 10).
- Produces: a leg that, for every member of `3rdparty/OpenDIADS-RTE/tests/steel/`, runs the image on x86 through `Interp` for N passes and under Renode for the same N passes, and fails if any signal differs.

- [ ] **Step 1: Write the leg**

When `arm-none-eabi-gcc` or `renode` is absent the leg prints `skip steel (cross tools not provisioned; run scripts/provision-cross.sh)` and exits 0. A visible skip is honest; a silent green is not. The x86 side is `cargo test -p opendiads-sim --test steel_x86`, a test file that runs each corpus `.hex` through `Interp::from_hex` for the pass count written in the corpus's `.passes` file and prints the signals as a line. The leg compares that line with the line Renode printed.

- [ ] **Step 2: Write the x86 side test and run the leg**

Run: `bash scripts/gate-steel.sh`
Expected: `ok   steel g003_multi_pass: 8 signals agree on x86 and arm`

- [ ] **Step 3: Observe the leg red (C0), twice**

Sabotage 1: in `ports/arm-cm/none/gnu/plat.c`, return a constant from `plat_signal_count`. The Renode run must read the wrong number of signals and the leg must go red.
Sabotage 2 (Review Focus 6): corrupt one byte of `tests/steel/g003_multi_pass.hex`. Both targets must reject the image with `ODI_BC_ERR_LOAD_SUM` (0x86), and the leg must go red because the run did not produce signals.
Restore both.

- [ ] **Step 4: Register the leg and run the full gate**

Run: `bash scripts/check.sh 2>&1 | tail -1`
Expected: `check.sh: ok=36 skip=1 fail=0` (the census is `ok=34 skip=1` before this plan; `plant` makes 35, `steel` makes 36. When the cross tools are not installed the steel leg skips visibly and the line reads `ok=35 skip=2`)

- [ ] **Step 5: Commit**

```bash
git add scripts/gate-steel.sh scripts/check.sh crates/opendiads-sim/tests/steel_x86.rs
git commit -m "feat(gate): add the steel leg, observed red on a wrong signal count and a corrupt image"
```

### Task 12: Record the result

**Files:**
- Modify: `.agents/memorys/status.md` (Verification table: two rows, `plant` and `steel`)
- Modify: `docs/plans/product-roadmap/PLAN.md` (the P2 batch list: one paragraph naming this plan and its two outcomes)
- Modify: `3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/README.md` (what runs, the firmware size, how to reproduce)
- Modify: `.agents/memorys/decisions.md` D67 (the count "three" corrected to "four" by an appended correction note; the original text is not edited)

- [ ] **Step 1: Make the four edits**

- [ ] **Step 2: Run the three documentation gates**

Run: `bash scripts/gate-i18n.sh && bash scripts/gate-doc-recon.sh && bash scripts/gate-memory-digest.sh`
Expected: PASS, PASS, ok

- [ ] **Step 3: Commit**

```bash
git add .agents/memorys/status.md docs/plans/product-roadmap/PLAN.md .agents/memorys/decisions.md
git commit -m "docs: record the plant and steel batches as landed"
```

---

## Exit criteria

Both must be true, each shown by a command:

```bash
bash scripts/gate-plant.sh    # ok   plant: N tests passed
bash scripts/gate-steel.sh    # ok   steel <name>: 8 signals agree on x86 and arm
```

## What this plan deliberately does not do

- No serial output, no vendor library, no operating system in the shim (D67).
- No FMI import (D65). It stays an optional path for when floating point exists in the contract.
- No change to `project.yaml` (D66).
- No change to the C89 core or to the frozen header `opendiads_bc.h`. The new header `opendiads_plat.h` declares functions that already exist; it adds nothing the core calls.
- No real-time claim. Renode proves the program's RESULT is the same on both targets; it does not prove how fast the real chip runs it.
- No interface for the simulator: no terminal interface, no graphical interface, no editor
  connection. Interfaces belong to Studio (D48, D50); the missing DAP transport is a
  registered backlog item, not a task here (D70).
- No new crate version is published by this plan. The published `0.1.0` crates stay as they are; the plant feature reaches users with the next version.

## Self-review

- **Spec coverage**: D64 (Task 3), D65 (Tasks 2, 4), D66 (Tasks 4, 5), D67 (Tasks 7, 8), D68 (Task 6), D69 (Tasks 1, 3). Each ruling has a task.
- **Type consistency**: `Plant::step(&mut self, signals: &mut [i32])`, `Session::new(image: &[u8], signal_count: usize, plant: Option<Box<dyn Plant>>, clock: Clock) -> Result<Session, LoadError>`, `Session::run(&mut self, max_passes: usize, step_cap: usize) -> Stop`, `load_sim_conf(path: &Path, signal_count: usize) -> Result<Option<SimConf>, SimConfError>` are used with the same names and types in every task that mentions them.
- **Review Focus**: items 1, 2 (Task 4), 3, 4 (Task 3), 5 (Tasks 4, 5), 6 (Task 11).
- **Two things the plan could not verify, and says so**: the Renode command for a bounded run, and whether the read command is `ReadWord`. Task 10 Step 1 resolves both before any Renode script is written.
- **One correction to a ruling, recorded not hidden**: D67 says the shim has three functions; it has four.
- **Reviewed by a four-lens panel on 2026-12-11, then repaired.** Its one blocking finding was real and is fixed: the pass loop could not be written against the interpreter's public methods, because a second `run` after a halt is a silent no-op (measured). D71 adds `begin_pass`. One panel doubt was disproved by a probe and is not changed: `S[0] := 1 / 0;` compiles and faults at run time, so that test stands. Three repairs came out of the same review: the steel corpus uses `g003_multi_pass` because an all-zero result cannot prove the firmware ran; `main` has its own file so the start-up never depends on one test image; and the recovery from a commit stopped between the two repositories is written at the first place it can happen.
