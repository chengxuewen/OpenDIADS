//! The three built-in plant models (D65).
//!
//! Each test pins one physical behaviour: a tank that fills and empties between bounds, a
//! delay that reproduces its input a fixed number of passes later, and a device that holds its
//! state between two thresholds.

use opendiads_sim::{Delay, OnOff, Plant, TANK_FULL, Tank};

#[test]
fn a_tank_rises_while_filling_and_falls_while_draining() {
    // level_per_pass is scaled by 1000 so the integer signal can carry a fraction.
    let mut t = Tank::new(0, 1, 2, 1_500);
    let mut s = [0i32; 3];
    s[0] = 1; // fill on
    t.step(&mut s);
    t.step(&mut s);
    assert_eq!(s[2], 3_000);
    s[0] = 0;
    s[1] = 1; // drain instead
    t.step(&mut s);
    assert_eq!(s[2], 1_500);
}

#[test]
fn a_tank_never_leaves_zero_to_full() {
    let mut t = Tank::new(0, 1, 2, 5_000);
    let mut s = [0i32; 3];
    s[0] = 1;
    for _ in 0..10 {
        t.step(&mut s);
    }
    assert_eq!(s[2], TANK_FULL, "the level stops at full");
    s[0] = 0;
    s[1] = 1;
    for _ in 0..10 {
        t.step(&mut s);
    }
    assert_eq!(s[2], 0, "the level stops at empty");
}

#[test]
fn a_tank_holds_its_level_when_both_valves_agree() {
    let mut t = Tank::new(0, 1, 2, 1_000);
    let mut s = [0i32; 3];
    // Both closed.
    t.step(&mut s);
    assert_eq!(s[2], 0);
    // Both open: inflow and outflow cancel, so the level holds where it is.
    s[0] = 1;
    s[1] = 1;
    s[2] = 0;
    for _ in 0..3 {
        t.step(&mut s);
    }
    assert_eq!(s[2], 0, "both valves open holds the level");
    assert_eq!(t.level(), 0, "the carried level agrees with the signal");
}

#[test]
fn a_delay_reproduces_its_input_n_passes_later() {
    let mut d = Delay::new(0, 1, 3);
    let mut s = [0i32; 2];
    s[0] = 42;
    d.step(&mut s);
    assert_eq!(s[1], 0);
    d.step(&mut s);
    assert_eq!(s[1], 0);
    d.step(&mut s);
    assert_eq!(s[1], 0);
    d.step(&mut s);
    assert_eq!(s[1], 42);
}

#[test]
fn a_zero_pass_delay_passes_the_value_straight_through() {
    let mut d = Delay::new(0, 1, 0);
    let mut s = [0i32; 2];
    s[0] = 7;
    d.step(&mut s);
    assert_eq!(s[1], 7);
}

#[test]
fn an_onoff_device_latches_between_its_two_thresholds() {
    let mut d = OnOff::new(0, 1, 80, 20);
    let mut s = [0i32; 2];
    s[0] = 50;
    d.step(&mut s);
    assert_eq!(s[1], 0, "50 is below the switch-on threshold");
    s[0] = 85;
    d.step(&mut s);
    assert_eq!(s[1], 1);
    s[0] = 50;
    d.step(&mut s);
    assert_eq!(s[1], 1, "50 is between the thresholds, so it stays on");
    s[0] = 10;
    d.step(&mut s);
    assert_eq!(s[1], 0);
    assert!(!d.is_on());
}
