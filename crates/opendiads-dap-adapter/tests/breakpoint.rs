//! The P1-9a acceptance: a DAP breakpoint is set, hit, and the state is readable.
//!
//! D36's acceptance command is specific — "load a golden with a breakpoint set on pc N: the
//! VM MUST stop with pc=N and the pause bit set". This drives that through the DAP surface
//! instead of the raw ctx, which is the protocol layer's whole contribution.
//!
//! Sabotage that reddens this: make `setBreakpoints` ignore the line table, or make
//! `continue` clear the breakpoint table before stepping.

use std::path::{Path, PathBuf};

use opendiads_dap_adapter::{json, Adapter};

fn fixture_image() -> Option<PathBuf> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden/g001_if_while.hex");
    p.exists().then_some(p)
}

fn req(seq: i64, command: &str, args: &str) -> String {
    format!(r#"{{"seq":{seq},"type":"request","command":"{command}","arguments":{args}}}"#)
}

#[test]
fn a_breakpoint_is_set_hit_and_the_pause_is_visible() {
    let Some(image) = fixture_image() else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let mut a = Adapter::new();

    // initialize
    let r = json::parse(&a.handle(&req(1, "initialize", "{}"))).expect("initialize parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(true)));

    // launch the golden
    let launch = format!(r#"{{"program":"{}"}}"#, image.display());
    let r = json::parse(&a.handle(&req(2, "launch", &launch))).expect("launch parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(true)), "launch failed: {r:?}");

    // The caller supplies the line table: v1 has no debug-info sidecar, and the adapter
    // says so rather than inventing a mapping. Line 2 is g001's loop test -> pc 2.
    a.set_line_table(&[(2, 2)]);

    // setBreakpoints on line 2
    let r = json::parse(&a.handle(&req(3, "setBreakpoints", r#"{"breakpoints":[{"line":2}]}"#)))
        .expect("setBreakpoints parses");
    let bps = r.get("body").and_then(|b| b.arr_field("breakpoints")).expect("breakpoints array");
    assert_eq!(bps.len(), 1);
    assert_eq!(
        bps[0].get("verified"),
        Some(&json::Json::Bool(true)),
        "the breakpoint must be verified: {:?}",
        bps[0]
    );

    // continue: it stops at the breakpoint rather than running to halt
    let r = json::parse(&a.handle(&req(4, "continue", "{}"))).expect("continue parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(true)));

    // stackTrace shows pc 2 (the breakpoint's pc)
    let r = json::parse(&a.handle(&req(5, "stackTrace", "{}"))).expect("stackTrace parses");
    let frames = r.get("body").and_then(|b| b.arr_field("stackFrames")).expect("frames");
    assert_eq!(frames.len(), 1, "v1 has one frame: there is no call stack");
    assert_eq!(frames[0].int_field("line"), Some(2), "paused AT the breakpoint pc");

    // variables expose registers and signals
    let r = json::parse(&a.handle(&req(6, "variables", r#"{"variablesReference":1}"#)))
        .expect("variables parses");
    let vars = r.get("body").and_then(|b| b.arr_field("variables")).expect("vars");
    assert_eq!(vars.len(), 24, "16 registers plus 8 signals");
    assert_eq!(vars[0].str_field("name"), Some("r0"));
    assert_eq!(vars[16].str_field("name"), Some("S[0]"));
    // The plan's acceptance maps the loop counter to r0: it holds 5 after the first LOAD.
    assert_eq!(vars[0].str_field("value"), Some("5"), "r0 is the counter at the breakpoint");
}

#[test]
fn a_line_without_a_pc_is_reported_unverified_not_silently_missed() {
    let mut a = Adapter::new();
    let _ = a.handle(&req(1, "initialize", "{}"));
    // No launch: the adapter must say so rather than panic.
    let r = json::parse(&a.handle(&req(2, "setBreakpoints", r#"{"breakpoints":[{"line":9}]}"#)))
        .expect("parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(false)));
}

#[test]
fn a_line_outside_the_table_is_unverified_with_a_reason() {
    let Some(image) = fixture_image() else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let mut a = Adapter::new();
    let _ = a.handle(&req(1, "initialize", "{}"));
    let launch = format!(r#"{{"program":"{}"}}"#, image.display());
    let _ = a.handle(&req(2, "launch", &launch));
    a.set_line_table(&[(2, 2)]);

    let r = json::parse(&a.handle(&req(3, "setBreakpoints", r#"{"breakpoints":[{"line":7}]}"#)))
        .expect("parses");
    let bps = r.get("body").and_then(|b| b.arr_field("breakpoints")).expect("bps");
    assert_eq!(bps[0].get("verified"), Some(&json::Json::Bool(false)));
    let msg = bps[0].str_field("message").expect("a message explains why");
    assert!(msg.contains("no pc"), "names the missing mapping: {msg}");
}

#[test]
fn next_advances_one_instruction() {
    let Some(image) = fixture_image() else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let mut a = Adapter::new();
    let _ = a.handle(&req(1, "initialize", "{}"));
    let launch = format!(r#"{{"program":"{}"}}"#, image.display());
    let _ = a.handle(&req(2, "launch", &launch));

    let r = json::parse(&a.handle(&req(3, "next", "{}"))).expect("next parses");
    let pc = r.get("body").and_then(|b| b.int_field("pc")).expect("pc reported");
    assert_eq!(pc, 1, "one step from entry lands on pc 1");

    let r = json::parse(&a.handle(&req(4, "next", "{}"))).expect("next parses");
    assert_eq!(r.get("body").and_then(|b| b.int_field("pc")), Some(2));
}

#[test]
fn an_unknown_command_is_a_refusal_not_a_crash() {
    let mut a = Adapter::new();
    let r = json::parse(&a.handle(&req(1, "threads", "{}"))).expect("parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(false)));
    let msg = r.str_field("message").expect("message");
    assert!(msg.contains("unsupported"), "{msg}");
}

#[test]
fn a_malformed_request_gets_a_structured_error() {
    let mut a = Adapter::new();
    let r = json::parse(&a.handle("{not json")).expect("the error response is itself valid JSON");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(false)));
}

#[test]
fn disconnect_clears_the_program() {
    let Some(image) = fixture_image() else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let mut a = Adapter::new();
    let _ = a.handle(&req(1, "initialize", "{}"));
    let launch = format!(r#"{{"program":"{}"}}"#, image.display());
    let _ = a.handle(&req(2, "launch", &launch));
    let r = json::parse(&a.handle(&req(3, "disconnect", "{}"))).expect("parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(true)));

    // After a disconnect, a step reports "no program" rather than operating on stale state.
    let r = json::parse(&a.handle(&req(4, "next", "{}"))).expect("parses");
    assert_eq!(r.get("success"), Some(&json::Json::Bool(false)));
}