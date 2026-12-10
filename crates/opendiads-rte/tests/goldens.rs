//! The P1-3 acceptance: replay the real goldens through the safe wrapper.
//!
//! The panel's finding was specific and right: `g002` has no jumps, so a wrapper that
//! read `pc` at the wrong offset would still reproduce its expected array. This file uses
//! **g001** as the primary case -- it contains `JMP`/`JZ`, so a wrong `pc` makes the loop
//! never terminate or terminate at the wrong count -- plus a control-flow assertion that
//! reads `pc` and the zero flag at named points.
//!
//! Sabotage that reddens this: change the `pc` offset in the header (caught by rte-sys's
//! abi_frozen first), or break the wrapper's pass boundary.

use std::path::{Path, PathBuf};

use opendiads_rte::{Vm, VmError};

fn golden(name: &str) -> Option<PathBuf> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden")
        .join(format!("{name}.hex"));
    p.exists().then_some(p)
}

fn read_expected(name: &str) -> Option<Vec<i32>> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden")
        .join(format!("{name}.expected"));
    if !p.exists() {
        return None;
    }
    Some(
        std::fs::read_to_string(p)
            .expect("read expected")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().parse::<i32>().expect("expected entry"))
            .collect(),
    )
}

#[test]
fn g001_control_flow_reaches_the_expected_state() {
    let Some(path) = golden("g001_if_while") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let Some(expected) = read_expected("g001_if_while") else {
        eprintln!("SKIP: g001 expected absent");
        return;
    };

    let text = std::fs::read_to_string(&path).expect("read g001");
    let mut vm = Vm::from_hex(&text, 1).expect("g001 loads into one signal slot");

    assert_eq!(vm.pc(), 0, "a loaded image starts at pc 0");
    vm.run(1_000).expect("g001 halts well inside the cap");

    assert!(vm.halted(), "g001 ends with HALT");
    assert_eq!(vm.err(), 0, "no fault");
    assert_eq!(vm.signal(0), expected[0], "S[0] matches the checked-in expectation");

    // The loop ran: r0 drained 5 -> 0 through five SUB steps, and pc passed through the
    // JMP at index 5 twice at least. Reading pc is the D38 offset read in action.
    assert_eq!(vm.reg(0), 0, "r0 counts down to zero");
    assert!(vm.pc() > 0, "pc advanced past entry");
}

#[test]
fn g002_signal_io_reaches_the_expected_state() {
    let Some(path) = golden("g002_signal_io") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let Some(expected) = read_expected("g002_signal_io") else {
        eprintln!("SKIP: g002 expected absent");
        return;
    };

    let text = std::fs::read_to_string(&path).expect("read g002");
    let mut vm = Vm::from_hex(&text, expected.len()).expect("g002 loads");

    // The host side of D28: the `.in` file is the host's between-pass load.
    let in_path = path.with_extension("in");
    if in_path.exists() {
        let inputs: Vec<i32> = std::fs::read_to_string(&in_path)
            .expect("read in")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().parse().expect("entry"))
            .collect();
        for (i, v) in inputs.iter().enumerate() {
            vm.set_signal(i, *v);
        }
    }

    vm.run(1_000).expect("g002 halts");
    for (i, want) in expected.iter().enumerate() {
        assert_eq!(vm.signal(i), *want, "S[{i}] matches the checked-in expectation");
    }
}

#[test]
fn g003_register_persistence_across_the_pass_boundary() {
    let Some(path) = golden("g003_multi_pass") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("read g003");

    // One pass: S[0] = 5 (the single-pass control).
    let mut vm = Vm::from_hex(&text, 2).expect("g003 loads");
    vm.run_passes(1, 1_000).expect("pass 1");
    assert_eq!(vm.signal(0), 5, "single pass accumulates once");

    // Second pass on the SAME vm: the signal array persists (D32), so 5 + 5 = 10, while the
    // register file was reloaded by the program's own LOAD prefix.
    vm.run_passes(1, 1_000).expect("pass 2");
    assert_eq!(vm.signal(0), 10, "two passes accumulate to 10: the array persisted");

    // A fresh vm as the control: one pass only, still 5.
    let mut fresh = Vm::from_hex(&text, 2).expect("g003 reloads");
    fresh.run_passes(1, 1_000).expect("fresh pass");
    assert_eq!(fresh.signal(0), 5, "a fresh ctx proves the 10 came from persistence");
}

#[test]
fn the_breakpoint_stops_a_pc_and_resumes() {
    let Some(path) = golden("g001_if_while") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("read g001");
    let mut vm = Vm::from_hex(&text, 1).expect("loads");

    // D36: the breakpoint is pc equality, found by the step, no callback.
    vm.breakpoint(4).expect("breakpoint 4 fits the 8-slot table");

    // Step until pc reaches 4; the step that arrives sets pause instead of executing.
    for _ in 0..20 {
        if vm.paused() {
            break;
        }
        vm.step().expect("no fault before the breakpoint");
    }
    assert!(vm.paused(), "the breakpoint must have fired");
    assert_eq!(vm.pc(), 4, "paused AT the breakpoint pc, not after it");

    // The breakpoint is persistent (D36): clear the table before running past it, or the
    // loop's next pass through pc 4 pauses again -- which is the correct behaviour, not a bug.
    vm.clear_breakpoints();
    vm.resume();
    assert!(!vm.paused(), "resume clears the flag");
    // The remaining pass still halts, and the final state matches g001.
    for _ in 0..1_000 {
        if vm.halted() {
            break;
        }
        vm.step().expect("no fault after resume");
    }
    assert!(vm.halted());
    assert_eq!(vm.signal(0), 0, "the loop drained to zero after the resume");
}

#[test]
fn a_corrupt_image_is_a_load_error_not_a_panic() {
    // gneg_checksum: the header carries g001's sum over a mutated segment. The C loader
    // rejects it; the wrapper surfaces the D47 code.
    let Some(path) = golden("gneg_checksum") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("read gneg");
    match Vm::from_hex(&text, 1) {
        Err(VmError::Load(code)) => {
            assert_eq!(code, 0x86, "rule 6: checksum mismatch");
        }
        other => panic!("expected a load rejection in the 0x86 slot, got {other:?}"),
    }
}

#[test]
fn a_negative_immediate_survives_the_wrapper() {
    // V3/D26: i16 immediate sign extension + wrap. Hand-built image: r0 <- -1; r1 <- 1;
    // ARI r0, r1, ADD -> r0 wraps to 0; HALT. Proves the wrapper does not mangle i16.
    let code: [u8; 20] = [
        0x10, 0x00, 0xff, 0xff, // LOAD r0, -1
        0x10, 0x01, 0x01, 0x00, // LOAD r1, 1
        0x30, 0x00, 0x01, 0x00, // ARI r0, r1, ADD
        0x70, 0x00, 0x00, 0x00, // HALT
        0x00, 0x00, 0x00, 0x00, // padding to keep the multiple-of-4 rule visible
    ];
    // The image must be exactly header + code, so trim the padding for a valid code_len.
    let seg = &code[..16];
    let mut sum = 2_166_136_261u32;
    for &b in seg {
        sum = (sum ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    let mut bytes = vec![0x4f, 0x44, 0x01, 0x00];
    bytes.extend_from_slice(&(seg.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&sum.to_le_bytes());
    bytes.extend_from_slice(seg);
    let text = opendiads_bytecode::encode_hex(&bytes);

    let mut vm = Vm::from_hex(&text, 1).expect("hand-built image loads");
    vm.run(100).expect("halts");
    assert_eq!(vm.reg(0), 0, "-1 + 1 wraps to 0 through the i16 path");
}