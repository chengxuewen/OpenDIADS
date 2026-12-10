//! The P2 exit acceptance (D56): the C89 core and the pure-Rust interpreter agree.
//!
//! Both implementations read the same contract independently. This test loads every golden
//! into both, drives them in lockstep, and compares the observable state after each step:
//! pc, the 16 registers, the zero flag, the halt flag, and every signal slot.
//!
//! A disagreement names the FIRST differing field and the step index, so the report says
//! which implementation is wrong about which instruction -- not merely "outputs differ".
//!
//! Sabotage that reddens this, and each was tried: change the interpreter's DIV rounding,
//! its CMP polarity, or its sign extension.

use std::path::{Path, PathBuf};

use opendiads_rte::Vm;
use opendiads_sim::Interp;

/// One comparable snapshot of both machines.
#[derive(Debug, PartialEq, Eq)]
struct State {
    pc: u16,
    regs: [i32; 16],
    zero: bool,
    halted: bool,
    signals: Vec<i32>,
}

fn snap_c(vm: &Vm, n: usize) -> State {
    let mut regs = [0i32; 16];
    for (i, r) in regs.iter_mut().enumerate() {
        *r = vm.reg(i);
    }
    State {
        pc: vm.pc(),
        regs,
        zero: vm.zero(),
        halted: vm.halted(),
        signals: (0..n).map(|i| vm.signal(i)).collect(),
    }
}

fn snap_rust(it: &Interp, n: usize) -> State {
    let mut regs = [0i32; 16];
    for (i, r) in regs.iter_mut().enumerate() {
        *r = it.reg(i);
    }
    State {
        pc: it.pc(),
        regs,
        zero: it.zero(),
        halted: it.halted(),
        signals: (0..n).map(|i| it.signal(i)).collect(),
    }
}

fn golden(name: &str) -> Option<PathBuf> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden")
        .join(format!("{name}.hex"));
    p.exists().then_some(p)
}

/// Drives both machines one instruction at a time and compares after every step.
fn drive_in_lockstep(name: &str, signal_count: usize, max_steps: usize) -> Result<(), String> {
    let Some(path) = golden(name) else {
        return Err(format!("SKIP {name}: golden absent"));
    };
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;

    let mut c = Vm::from_hex(&text, signal_count).map_err(|e| format!("C load: {e}"))?;
    let mut rs = Interp::from_hex(&text, signal_count).map_err(|e| format!("Rust load: {e}"))?;

    // Seed both signal arrays identically from the `.in` file, which is the host load step
    // (D28). Both are seeded the same way, so a difference later is a semantic difference.
    let in_path = path.with_extension("in");
    if in_path.exists() {
        let inputs: Vec<i32> = std::fs::read_to_string(&in_path)
            .map_err(|e| e.to_string())?
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().parse::<i32>().map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?;
        for (i, v) in inputs.iter().enumerate() {
            if i < signal_count {
                c.set_signal(i, *v);
                rs.set_signal(i, *v);
            }
        }
    }

    for step in 0..max_steps {
        let sc = snap_c(&c, signal_count);
        let sr = snap_rust(&rs, signal_count);
        if sc != sr {
            // Name the field that differs, which is what makes the report actionable.
            if sc.pc != sr.pc {
                return Err(format!("{name} step {step}: pc differs (C {}, Rust {})", sc.pc, sr.pc));
            }
            if sc.regs != sr.regs {
                let i = (0..16).find(|i| sc.regs[*i] != sr.regs[*i]).expect("differs");
                return Err(format!(
                    "{name} step {step}: r{i} differs (C {}, Rust {})",
                    sc.regs[i], sr.regs[i]
                ));
            }
            if sc.zero != sr.zero {
                return Err(format!("{name} step {step}: zero flag differs (C {}, Rust {})", sc.zero, sr.zero));
            }
            if sc.halted != sr.halted {
                return Err(format!("{name} step {step}: halted differs (C {}, Rust {})", sc.halted, sr.halted));
            }
            let i = (0..signal_count)
                .find(|i| sc.signals[*i] != sr.signals[*i])
                .expect("differs");
            return Err(format!(
                "{name} step {step}: S[{i}] differs (C {}, Rust {})",
                sc.signals[i], sr.signals[i]
            ));
        }
        if sc.halted {
            return Ok(());
        }
        // Step both. A fault on either side is a divergence worth reporting.
        let ce = c.step();
        let re = rs.step();
        match (&ce, &re) {
            (Ok(()), Ok(())) => {}
            (Err(a), Err(b)) => {
                // Both faulting is agreement only if the fault KIND matches at the same pc.
                return Err(format!("{name} step {step}: both faulted ({a} / {b:?}); see the fault test"));
            }
            (Err(a), Ok(())) => return Err(format!("{name} step {step}: C faulted ({a}), Rust did not")),
            (Ok(()), Err(b)) => return Err(format!("{name} step {step}: Rust faulted ({b:?}), C did not")),
        }
    }
    Ok(())
}

#[test]
fn g001_agrees_step_for_step() {
    match drive_in_lockstep("g001_if_while", 1, 1000) {
        Ok(()) => {}
        Err(e) if e.starts_with("SKIP") => eprintln!("{e}"),
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn g002_agrees_step_for_step() {
    match drive_in_lockstep("g002_signal_io", 6, 1000) {
        Ok(()) => {}
        Err(e) if e.starts_with("SKIP") => eprintln!("{e}"),
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn g003_agrees_over_two_passes() {
    let Some(path) = golden("g003_multi_pass") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("read");
    let mut c = Vm::from_hex(&text, 2).expect("C load");
    let mut rs = Interp::from_hex(&text, 2).expect("Rust load");

    for pass in 0..2 {
        c.run_passes(1, 1000).expect("C pass");
        rs.run_passes(1, 1000).expect("Rust pass");
        assert_eq!(
            (0..2).map(|i| c.signal(i)).collect::<Vec<_>>(),
            (0..2).map(|i| rs.signal(i)).collect::<Vec<_>>(),
            "pass {pass}: signal arrays disagree"
        );
    }
    // The D32 persistence property must show up identically on both sides.
    assert_eq!(c.signal(0), rs.signal(0), "the accumulated value agrees");
    assert_eq!(c.signal(0), 10, "two passes accumulate to 10 on both");
}

#[test]
fn both_reject_the_corrupt_image() {
    // gneg_checksum: both implementations must refuse it, for the same rule.
    let Some(path) = golden("gneg_checksum") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("read");

    let c = Vm::from_hex(&text, 1);
    let r = Interp::from_hex(&text, 1);
    assert!(c.is_err(), "the C side must reject the flipped byte");
    assert!(r.is_err(), "the reference must reject it too");
    // The C side reports the D47 code; the reference reports its own typed error. Both
    // must land on the checksum rule, which is the semantic agreement that matters.
    let crate_msg = format!("{}", r.expect_err("rejected"));
    assert!(crate_msg.contains("rule 6"), "the reference names rule 6: {crate_msg}");
}

#[test]
fn both_agree_on_a_division_by_zero_fault() {
    // A hand-built image: LOAD r0,1 ; LOAD r1,0 ; ARI r0,r1,DIV ; HALT
    let seg: [u8; 16] = [
        0x10, 0x00, 0x01, 0x00, 0x10, 0x01, 0x00, 0x00, 0x30, 0x00, 0x01, 0x03, 0x70, 0x00, 0x00, 0x00,
    ];
    let mut image = vec![0x4f, 0x44, 0x01, 0x00];
    image.extend_from_slice(&(seg.len() as u32).to_le_bytes());
    image.extend_from_slice(&opendiads_bytecode::fnv1a32(&seg).to_le_bytes());
    image.extend_from_slice(&seg);

    let mut c = Vm::load(&opendiads_bytecode::parse_image(&opendiads_bytecode::encode_hex(&image)).expect("parses"), 1).expect("C load");
    let mut rs = Interp::load(&image, 1).expect("Rust load");

    let ce = c.run(100);
    let re = rs.run(100);
    assert!(ce.is_err(), "the C side must fault on DIV by zero: {ce:?}");
    assert_eq!(re, Err(opendiads_sim::Fault::DivZero), "the reference faults the same way");
}

#[test]
fn the_reference_alone_runs_the_goldens() {
    // The reference is not only a comparator: it must be a working interpreter, or the
    // comparison is between one implementation and a stub.
    let Some(path) = golden("g001_if_while") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("read");
    let mut it = Interp::from_hex(&text, 1).expect("loads");
    it.run(1000).expect("runs");
    assert!(it.halted());
    assert_eq!(it.signal(0), 0, "the loop drains the counter to zero");
    assert_eq!(it.reg(0), 0);
}
#[test]
fn both_agree_on_negative_immediates_and_division_rounding() {
    // The goldens cover neither negative immediates nor negative division, which is why
    // the first sabotage run missed two of three semantic changes. This image covers both:
    //
    //   LOAD r0, -7        ; sign ext: 0xFFF9 must read as -7, not 249
    //   LOAD r1, 2
    //   ARI  r0, r1, DIV   ; -7 / 2 truncates toward ZERO (-3), not toward -inf (-4)
    //   SIG  1, 0, r0      ; publish it
    //   HALT
    let seg: Vec<u8> = vec![
        0x10, 0x00, 0xf9, 0xff,
        0x10, 0x01, 0x02, 0x00,
        0x30, 0x00, 0x01, 0x03,
        0x11, 0x01, 0x00, 0x00,
        0x70, 0x00, 0x00, 0x00,
    ];
    let mut image = vec![0x4f, 0x44, 0x01, 0x00];
    image.extend_from_slice(&(seg.len() as u32).to_le_bytes());
    image.extend_from_slice(&opendiads_bytecode::fnv1a32(&seg).to_le_bytes());
    image.extend_from_slice(&seg);

    let parsed = opendiads_bytecode::parse_image(&opendiads_bytecode::encode_hex(&image))
        .expect("the built image parses");
    let mut c = Vm::load(&parsed, 1).expect("C load");
    let mut rs = Interp::load(&image, 1).expect("Rust load");

    let mut steps = 0;
    loop {
        assert_eq!(c.pc(), rs.pc(), "pc diverges at step {steps}");
        assert_eq!(
            (0..16).map(|i| c.reg(i)).collect::<Vec<_>>(),
            (0..16).map(|i| rs.reg(i)).collect::<Vec<_>>(),
            "registers diverge at step {steps}"
        );
        assert_eq!(c.zero(), rs.zero(), "zero flag diverges at step {steps}");
        assert_eq!(c.signal(0), rs.signal(0), "signal diverges at step {steps}");
        if c.halted() && rs.halted() {
            break;
        }
        c.step().expect("C step");
        rs.step().expect("Rust step");
        steps += 1;
        assert!(steps < 100, "did not halt");
    }

    // The specific semantics both must agree on.
    assert_eq!(c.reg(0), -3, "C: -7 / 2 truncates toward zero");
    assert_eq!(rs.reg(0), -3, "Rust: the same");
    assert_eq!(c.signal(0), -3, "and the published signal agrees");
}
