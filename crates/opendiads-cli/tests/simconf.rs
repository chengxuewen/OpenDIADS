//! The `sim.yaml` reader (D65, D66).
//!
//! Two groups: a valid file of each model, and the refusals. The refusals matter more, because
//! a configuration error that is silently ignored produces a run that looks right and is not.

use opendiads_cli::simconf::{PlantConf, load_sim_conf, parse_sim_conf};

#[test]
fn a_tank_file_parses_into_its_fields() {
    let text = "pass_period_us: 1000\nplant:\n  model: tank\n  fill: 0\n  drain: 1\n  level: 2\n  \
                level_per_pass: 1500\n";
    let c = parse_sim_conf(text, 3).unwrap();
    assert_eq!(c.pass_period_us, 1_000);
    assert_eq!(
        c.plant,
        Some(PlantConf::Tank {
            fill: 0,
            drain: 1,
            level: 2,
            level_per_pass: 1_500
        })
    );
}

#[test]
fn a_delay_file_parses_into_its_fields() {
    let text = "plant:\n  model: delay\n  input: 0\n  output: 1\n  passes: 2\n";
    let c = parse_sim_conf(text, 8).unwrap();
    assert_eq!(
        c.plant,
        Some(PlantConf::Delay {
            input: 0,
            output: 1,
            passes: 2
        })
    );
    assert_eq!(
        c.pass_period_us, 1_000,
        "the default period when none is named"
    );
}

#[test]
fn an_onoff_file_parses_into_its_fields() {
    let text =
        "plant:\n  model: onoff\n  command: 0\n  state: 1\n  on_above: 80\n  off_below: 20\n";
    let c = parse_sim_conf(text, 8).unwrap();
    assert_eq!(
        c.plant,
        Some(PlantConf::OnOff {
            command: 0,
            state: 1,
            on_above: 80,
            off_below: 20
        })
    );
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
    let e = parse_sim_conf("plant:\n  model: centrifuge\n", 8).unwrap_err();
    assert_eq!(e.line, Some(2));
    assert!(e.message.contains("centrifuge"), "{}", e.message);
    assert!(e.to_string().starts_with("sim.yaml:2:"), "{}", e);
}

#[test]
fn a_signal_index_past_the_signal_count_is_rejected_before_any_pass() {
    let e = parse_sim_conf(
        "plant:\n  model: delay\n  input: 0\n  output: 9\n  passes: 1\n",
        8,
    )
    .unwrap_err();
    assert_eq!(e.line, Some(4));
    assert!(e.message.contains("output"), "{}", e.message);
    assert!(e.message.contains("9"), "{}", e.message);
}

#[test]
fn a_missing_required_key_is_named() {
    let e = parse_sim_conf("plant:\n  model: tank\n  fill: 0\n", 8).unwrap_err();
    assert!(e.message.contains("drain"), "{}", e.message);
}

#[test]
fn an_unknown_key_is_rejected_rather_than_ignored() {
    let e = parse_sim_conf("pass_period_us: 1000\nspeed: fast\n", 8).unwrap_err();
    assert!(e.message.contains("speed"), "{}", e.message);
}

#[test]
fn a_field_from_another_model_is_rejected() {
    // 'passes' belongs to delay, not tank: reading it silently would hide the typo.
    let text = "plant:\n  model: tank\n  fill: 0\n  drain: 1\n  level: 2\n  level_per_pass: 10\n  \
                passes: 3\n";
    let e = parse_sim_conf(text, 8).unwrap_err();
    assert!(e.message.contains("passes"), "{}", e.message);
}

#[test]
fn a_zero_period_is_rejected() {
    let e = parse_sim_conf("pass_period_us: 0\n", 8).unwrap_err();
    assert!(e.message.contains("pass_period_us"), "{}", e.message);
}

#[test]
fn a_non_numeric_value_names_its_key_and_line() {
    let e = parse_sim_conf("pass_period_us: fast\n", 8).unwrap_err();
    assert_eq!(e.line, Some(1));
    assert!(e.message.contains("pass_period_us"), "{}", e.message);
}

#[test]
fn tabs_are_rejected() {
    let e = parse_sim_conf("plant:\n\tmodel: tank\n", 8).unwrap_err();
    assert!(e.message.contains("tab"), "{}", e.message);
}

#[test]
fn a_plant_section_without_a_model_is_rejected() {
    let e = parse_sim_conf("plant:\n  fill: 0\n", 8).unwrap_err();
    assert!(e.message.contains("model"), "{}", e.message);
}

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
    assert_eq!(
        load_sim_conf(&p, 8).unwrap().map(|c| c.pass_period_us),
        Some(250)
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_built_model_is_the_one_configured() {
    // A tank that fills from signal 0 into signal 2, so one pass with the valve open moves it.
    use opendiads_sim::Plant;
    let c = parse_sim_conf(
        "plant:\n  model: tank\n  fill: 0\n  drain: 1\n  level: 2\n  level_per_pass: 500\n",
        3,
    )
    .unwrap();
    let mut plant = c.plant.expect("a plant").build();
    let mut s = [0i32; 3];
    s[0] = 1;
    plant.step(&mut s);
    assert_eq!(s[2], 500);
}
