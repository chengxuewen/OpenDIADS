//! The session: passes with a plant between them, on a virtual clock (D64, D69).
//!
//! The session owns the loop the interpreter deliberately does not own. Each iteration starts
//! a pass, runs it, and only when it finished cleanly updates the plant and advances the clock.

use opendiads_sim::{Clock, Delay, Session, Stop};

fn image() -> Vec<u8> {
    let src = "x := 0; while x <> 5 do x := x + 1; end_while; S[0] := x;";
    let p = opendiads_st::parse_source(src).unwrap();
    opendiads_st::lower_image(&p).unwrap()
}

#[test]
fn a_session_runs_every_pass_it_is_given_even_though_each_one_halts() {
    // Every lowered image ends in HALT (lower.rs). D72: that ends the PASS, not the run, so a
    // budget of three runs three passes and the clock takes three steps. Without the boundary
    // at the top of each pass, passes 2 and 3 would be silent no-ops.
    let mut s = Session::new(&image(), 2, None, Clock::new(1_000)).unwrap();
    let stop = s.run(3, 10_000);
    assert_eq!(stop, Stop::PassesDone);
    assert_eq!(s.signal(0), 5);
    assert_eq!(s.now_us(), 3_000, "three passes, three steps");
}

/// The repo's own multi-pass golden: it adds 5 to `S[0]` per pass, so the signal itself proves
/// how many passes ran. g001 (the image above) writes a constant, so it cannot distinguish a
/// pass that re-ran from a pass that continued -- this one can.
fn accumulating_image() -> Vec<u8> {
    let hex = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../3rdparty/OpenDIADS-RTE/tests/golden/g003_multi_pass.hex"
    ))
    .expect("the g003 golden is present");
    opendiads_bytecode::parse_image(&hex)
        .expect("g003 parses")
        .image
}

#[test]
fn every_pass_accumulates_so_a_missing_boundary_is_visible() {
    // With the boundary at the top of each pass, three passes add 15. If `begin_pass` were
    // dropped, passes 2 and 3 would be silent no-ops and the total would stay at 5.
    let mut s = Session::new(&accumulating_image(), 2, None, Clock::new(1_000)).unwrap();
    assert_eq!(s.run(3, 10_000), Stop::PassesDone);
    assert_eq!(s.signal(0), 15, "three passes accumulated: 5 + 5 + 5");
    assert_eq!(s.now_us(), 3_000);
}

#[test]
fn a_plant_sees_a_second_and_third_pass() {
    // The trace of a real simulation: the plant runs once per pass, so a delay of one pass
    // carries the first pass's output into the second. A session that stopped at the first
    // halt would leave S[1] at zero forever.
    let mut s = Session::new(
        &image(),
        2,
        Some(Box::new(Delay::new(0, 1, 1))),
        Clock::new(1_000),
    )
    .unwrap();
    s.run(3, 10_000);
    assert_eq!(s.signal(0), 5, "the program ran");
    assert_eq!(
        s.signal(1),
        5,
        "the plant ran on a later pass and carried the output over"
    );
    assert_eq!(s.now_us(), 3_000);
}

#[test]
fn an_exhausted_pass_budget_is_a_distinct_outcome() {
    // step_cap 1 cannot finish a program that needs more than one instruction.
    let mut s = Session::new(&image(), 2, None, Clock::new(1_000)).unwrap();
    assert_eq!(s.run(3, 1), Stop::BudgetExhausted);
    assert_eq!(
        s.now_us(),
        0,
        "a pass that did not finish does not advance time"
    );
    // And the run stops there: a budget-exhausted pass is not followed by a plant step either.
}

#[test]
fn a_division_by_zero_stops_the_run_and_the_plant_does_not_run_on_it() {
    let src = "S[0] := 1 / 0;";
    let p = opendiads_st::parse_source(src).unwrap();
    let img = opendiads_st::lower_image(&p).unwrap();
    let mut s = Session::new(
        &img,
        2,
        Some(Box::new(Delay::new(1, 1, 1))),
        Clock::new(1_000),
    )
    .unwrap();
    assert!(matches!(s.run(5, 10_000), Stop::Fault(_)));
    assert_eq!(s.now_us(), 0);
    assert_eq!(s.signal(1), 0, "the plant did not run on a faulted pass");
}

#[test]
fn the_plant_runs_after_each_pass_and_sees_that_pass_output() {
    // A zero-pass delay passes the value straight through, so S[1] receives whatever S[0] held
    // at the end of the pass the plant just observed -- the same pass, not a later one.
    let mut s = Session::new(
        &image(),
        2,
        Some(Box::new(Delay::new(0, 1, 0))),
        Clock::new(1_000),
    )
    .unwrap();
    s.run(2, 10_000);
    assert_eq!(s.signal(0), 5, "the program wrote S[0] during the pass");
    assert_eq!(s.signal(1), 5, "the plant saw that output in the same pass");
}

#[test]
fn begin_pass_refuses_to_restart_a_faulted_interpreter() {
    // D32: a fault is a latch. begin_pass must not clear it, because that would let a faulted
    // program keep running -- the restart is a re-load, not a reset. What proves the refusal is
    // that pc and the halt flag are untouched; a `run` after this returns Ok without stepping,
    // which is the interpreter's existing behaviour for any halted program.
    let img =
        opendiads_st::lower_image(&opendiads_st::parse_source("S[0] := 1 / 0;").unwrap()).unwrap();
    let parsed = opendiads_bytecode::parse_image(&opendiads_bytecode::encode_hex(&img)).unwrap();
    let mut it = opendiads_sim::Interp::load(&parsed.image, 2).unwrap();
    assert!(it.run(10_000).is_err());
    let pc_after_fault = it.pc();
    assert!(it.halted());
    it.begin_pass();
    assert_eq!(
        it.pc(),
        pc_after_fault,
        "the boundary did not reset a faulted interpreter"
    );
    assert!(it.halted(), "the halt flag survives");
    assert!(it.err().is_some(), "the fault survives begin_pass");
}

#[test]
fn a_second_pass_runs_only_because_the_store_is_repeated() {
    // v1 cannot add to a signal in place, so the trace is built on a register: each pass blocks
    // on S[0] until the plant, not the program, moves it. Here the plant is absent, so the
    // program blocks on the first pass; what this pins is that the SECOND pass starts from
    // pc = 0 again and re-executes, which a missing begin_pass would not do.
    let img =
        opendiads_st::lower_image(&opendiads_st::parse_source("S[0] := 5;").unwrap()).unwrap();
    let parsed = opendiads_bytecode::parse_image(&opendiads_bytecode::encode_hex(&img)).unwrap();
    let mut it = opendiads_sim::Interp::load(&parsed.image, 2).unwrap();
    for expected in 1..=3 {
        it.begin_pass();
        assert_eq!(it.pc(), 0, "pass {expected} starts from the entry point");
        it.run(10_000).unwrap();
        assert_eq!(it.signal(0), 5, "pass {expected} ran");
        assert!(it.halted(), "pass {expected} reached its halt");
    }
}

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
    assert_eq!(
        it.signal(1),
        77,
        "the signal array survives the boundary (D32)"
    );
}
