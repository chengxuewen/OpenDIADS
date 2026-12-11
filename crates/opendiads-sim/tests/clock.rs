//! The virtual clock's behaviour (D69).
//!
//! These tests live in `tests/` rather than beside the type because the guarantees here are
//! what the simulator relies on, not the type's private arithmetic.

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

#[test]
fn a_zero_step_clock_never_moves() {
    // Legal, and useful for a run that wants no time to pass at all.
    let mut c = Clock::new(0);
    for _ in 0..10 {
        c.advance();
    }
    assert_eq!(c.now_us(), 0);
}
