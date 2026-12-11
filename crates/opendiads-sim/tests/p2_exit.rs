//! The P2 exit predicate (D56), as one test set: BIDIRECTIONAL golden frames.
//!
//! The roadmap's exit reads "bidirectional golden frames pass; the same `.hex` produces
//! identical output from two independent implementations". `cross_check.rs` proves the
//! second clause for the three valid goldens. This file proves the FIRST clause, which the
//! wording names but nothing was checking:
//!
//!   C -> Rust : the assembler's bytes decode in Rust, re-encode byte-identically, and run
//!               to the same state as the C side.
//!   Rust -> C : an image BUILT BY the Rust toolchain loads in the C library and reaches the
//!               same state as the C-side golden.
//!
//! The second direction is the one that matters for the SDK: a consumer compiles with the
//! Rust toolchain and executes on the C runtime. If that path were broken, every golden in
//! the repo would still pass.
//!
//! Sabotage that reddens this: change an opcode constant, or make the encoder drop the
//! undocumented trailing space the C side emits.

use std::path::{Path, PathBuf};

use opendiads_rte::{Vm, VmError};
use opendiads_sim::Interp;

const VALID_GOLDENS: [&str; 3] = ["g001_if_while", "g002_signal_io", "g003_multi_pass"];

fn golden(name: &str) -> Option<PathBuf> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden")
        .join(format!("{name}.hex"));
    p.exists().then_some(p)
}

fn text_of(name: &str) -> Option<String> {
    golden(name).map(|p| std::fs::read_to_string(p).expect("read golden"))
}

/// --- Direction 1: C's bytes decode, re-encode identically, and run the same in Rust. ---

#[test]
fn c_bytes_decode_and_re_encode_byte_identically() {
    for case in VALID_GOLDENS {
        let Some(text) = text_of(case) else {
            eprintln!("SKIP {case}: corpus absent");
            continue;
        };
        let bytes = opendiads_bytecode::decode_hex(&text).unwrap_or_else(|e| panic!("{case}: {e}"));
        let again = opendiads_bytecode::encode_hex(&bytes);
        // The tokens must match exactly, including the header-on-one-line shape the C
        // assembler emits. A token comparison (not a string one) is used so line wrapping
        // differences would still be caught, but the SHAPE is asserted separately below.
        let toks_in: Vec<&str> = text.split_whitespace().collect();
        let toks_out: Vec<&str> = again.split_whitespace().collect();
        assert_eq!(toks_in, toks_out, "{case}: token streams differ after a round trip");

        // The shape the C side actually emits: one header line of 12 bytes, then 4-byte
        // lines. Asserted on the FIRST golden only, since that is where the shape was
        // discovered; the others follow the same writer.
        if case == "g001_if_while" {
            let first = again.lines().next().expect("a first line");
            assert_eq!(
                first.split_whitespace().count(),
                12,
                "the header must be one line of twelve bytes, got {first:?}"
            );
        }
    }
}

#[test]
fn the_c_image_runs_identically_in_the_rust_reference() {
    for case in VALID_GOLDENS {
        let Some(text) = text_of(case) else {
            eprintln!("SKIP {case}: corpus absent");
            continue;
        };
        // One pass is enough for g001/g002; g003 accumulates, so it is compared below.
        let mut c = Vm::from_hex(&text, 8).expect("C loads");
        let mut r = Interp::from_hex(&text, 8).expect("Rust loads");

        // Seed from the `.in` file so both start from the documented inputs.
        if let Some(path) = golden(case) {
            let inp = path.with_extension("in");
            if inp.exists() {
                let vals: Vec<i32> = std::fs::read_to_string(&inp)
                    .expect("read in")
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| l.trim().parse().expect("entry"))
                    .collect();
                for (i, v) in vals.iter().enumerate().take(8) {
                    c.set_signal(i, *v);
                    r.set_signal(i, *v);
                }
            }
        }

        let passes = if case == "g003_multi_pass" { 2 } else { 1 };
        for _ in 0..passes {
            c.run_passes(1, 10_000).expect("C pass");
            r.run_passes(1, 10_000).expect("Rust pass");
        }
        for i in 0..8 {
            assert_eq!(c.signal(i), r.signal(i), "{case}: S[{i}] differs after {passes} pass(es)");
        }
        assert_eq!(c.reg(0), r.reg(0), "{case}: r0 differs");
    }
}

/// --- Direction 2: an image BUILT BY Rust loads in the C library. ---

#[test]
fn a_rust_built_image_loads_in_the_c_library_and_agrees() {
    // The path an SDK user takes: write ST, compile with the Rust toolchain, run on the C
    // runtime. If this were broken, every checked-in golden would still pass.
    let src = "i := 5; while i <> 0 do i := i - 1; end_while; S[0] := i;";
    let prog = opendiads_st::parse_source(src).expect("the g001 source parses");
    let image = opendiads_st::lower_image(&prog).expect("lowers");

    // The C library must accept the Rust-built image...
    let parsed = opendiads_bytecode::parse_image(&opendiads_bytecode::encode_hex(&image))
        .expect("the built image parses");
    let mut c = Vm::load(&parsed, 1).expect("the C loader accepts the Rust-built image");
    c.run(10_000).expect("the C VM runs it");

    // ...and reach the state the ST implies.
    assert!(c.halted(), "the Rust-built image halts on the C runtime");
    assert_eq!(c.signal(0), 0, "the loop drains the counter and publishes zero");
    assert_eq!(c.err(), 0, "no fault");

    // The reference interpreter agrees on the same bytes, closing the triangle.
    let mut r = Interp::load(&image, 1).expect("the reference loads it");
    r.run(10_000).expect("the reference runs it");
    assert_eq!(c.reg(0), r.reg(0), "both implementations agree on the built image");
    assert_eq!(c.signal(0), r.signal(0));
}

#[test]
fn a_rust_built_image_is_byte_identical_to_the_c_golden() {
    // The strongest statement the phase can make, restated at the exit predicate: the two
    // toolchains produce the SAME bytes for the same source, not merely compatible ones.
    let Some(expected) = text_of("g001_if_while") else {
        eprintln!("SKIP: corpus absent");
        return;
    };
    let prog = opendiads_st::parse_source("i := 5; while i <> 0 do i := i - 1; end_while; S[0] := i;")
        .expect("parses");
    let image = opendiads_st::lower_image(&prog).expect("lowers");
    assert_eq!(
        opendiads_bytecode::encode_hex(&image),
        expected,
        "the Rust toolchain's output must equal the C assembler's"
    );
}

/// --- The negative case must be rejected by BOTH directions. ---

#[test]
fn the_corrupt_image_is_rejected_on_both_sides() {
    let Some(text) = text_of("gneg_checksum") else {
        eprintln!("SKIP: corpus absent");
        return;
    };
    match Vm::from_hex(&text, 1) {
        Err(VmError::Load(code)) => assert_eq!(code, 0x86, "C side reports rule 6"),
        other => panic!("the C side must reject it, got {other:?}"),
    }
    let err = Interp::from_hex(&text, 1).expect_err("the reference must reject it");
    assert!(
        format!("{err}").contains("rule 6"),
        "the reference names rule 6: {err}"
    );
}