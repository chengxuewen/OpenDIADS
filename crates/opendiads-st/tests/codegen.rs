//! The P1-5 acceptance: the ST front end plus lowering reproduce g001's checked-in bytes.
//!
//! `docs/contracts/st-subset-v1.md` §4 scopes the byte match to g001 alone: it is the
//! contract's own worked example, so matching it implements the contract. g002/g003 are
//! scored on behaviour, in `opendiads-rte`'s tests.
//!
//! Sabotage that reddens this: rename a variable in the source, change a constant, or alter
//! the hoist timing in `lower.rs`.

use std::path::{Path, PathBuf};

use opendiads_bytecode::{decode_hex, encode_hex};
use opendiads_st::{lower_image, parse_source};

fn golden_path(name: &str) -> Option<PathBuf> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden")
        .join(name);
    p.exists().then_some(p)
}

const G001_ST: &str = "i := 5; while i <> 0 do i := i - 1; end_while; S[0] := i;";

#[test]
fn g001_source_compiles_to_the_checked_in_bytes() {
    let Some(path) = golden_path("g001_if_while.hex") else {
        eprintln!("SKIP: golden corpus absent");
        return;
    };
    let expected_text = std::fs::read_to_string(&path).expect("read g001");
    let expected = decode_hex(&expected_text).expect("g001 decodes");

    let prog = parse_source(G001_ST).expect("g001 source parses");
    let image = lower_image(&prog).expect("g001 lowers");

    if image != expected {
        // Print the first divergence, which is what a human needs to fix a rule.
        for (i, (got, want)) in image.iter().zip(expected.iter()).enumerate() {
            if got != want {
                panic!(
                    "first difference at byte {i}: got {got:#04x}, want {want:#04x}\n\
                     got:  {}\nwant: {}",
                    encode_hex(&image[..image.len().min(48)]),
                    encode_hex(&expected[..expected.len().min(48)])
                );
            }
        }
        panic!("length differs: got {}, want {}", image.len(), expected.len());
    }
    assert_eq!(image.len(), 44, "8 instructions + 12-byte header");
}

#[test]
fn the_lowered_image_loads_and_reaches_the_expected_signal() {
    // The byte match proves the shape; this proves the shape still MEANS the same thing.
    // A compiler that emitted identical bytes would pass either way, but this test catches
    // a future rule change that produces a valid-but-wrong image.
    let prog = parse_source(G001_ST).expect("parses");
    let image = lower_image(&prog).expect("lowers");
    let text = encode_hex(&image);

    let mut vm = opendiads_rte::Vm::from_hex(&text, 1).expect("compiled image loads");
    vm.run(1_000).expect("halts");
    assert_eq!(vm.signal(0), 0, "the loop drains i to 0 and writes it");
}

#[test]
fn an_if_without_else_lowers_to_the_documented_shape() {
    // `if x <> 0 then S[0] := x; end_if;` -> CMP, JZ, SIG, HALT (4 instructions).
    let prog = parse_source("if x <> 0 then S[0] := x; end_if;").expect("parses");
    let image = lower_image(&prog).expect("lowers");
    let code = &image[12..];
    assert_eq!(code.len(), 16, "4 instructions");
    assert_eq!(code[0], opendiads_bytecode::ODI_BC_OP_CMP, "the test comes first");
    assert_eq!(code[4], opendiads_bytecode::ODI_BC_OP_JZ, "then the skip");
    assert_eq!(code[8], opendiads_bytecode::ODI_BC_OP_SIG, "then the body");
    assert_eq!(code[12], opendiads_bytecode::ODI_BC_OP_HALT);
    // JZ target is the HALT's index (3), little-endian.
    assert_eq!((code[5], code[6]), (3, 0), "JZ targets the halt");
}

#[test]
fn if_else_puts_a_jmp_between_the_branches() {
    let prog = parse_source("if x = 0 then y := 1; else y := 2; end_if;").expect("parses");
    let image = lower_image(&prog).expect("lowers");
    let code = &image[12..];
    // CMP / JZ / LOAD(y) / JMP / LOAD(y) / HALT = 6 instructions
    assert_eq!(code.len(), 24);
    assert_eq!(code[4], opendiads_bytecode::ODI_BC_OP_JZ);
    assert_eq!(code[12], opendiads_bytecode::ODI_BC_OP_JMP);
}

#[test]
fn ordering_comparison_never_reaches_the_lowerer() {
    // The lexer rejects `>` before the parser, which is the front end's job. This test
    // states that the lowerer is never handed one.
    assert!(parse_source("while i > 0 do i := i - 1; end_while;").is_err());
}

#[test]
fn register_to_register_arithmetic_is_rejected_rather_than_invented() {
    // v1's canonical shape fixes a literal right operand. `a := b + c` has no defined
    // lowering, so it must error rather than pick one arbitrarily.
    let prog = parse_source("a := b + c;").expect("parses: it is legal ST");
    let e = lower_image(&prog).expect_err("lowering must refuse");
    assert!(e.message.contains("literal right operand"), "got: {e}");
}

#[test]
fn too_many_variables_is_an_error_not_a_panic() {
    let mut src = String::new();
    for i in 0..17 {
        src.push_str(&format!("v{i} := {i}; "));
    }
    // The declaration itself is legal; the register file is what runs out.
    let prog = parse_source(&src).expect("parses");
    let e = lower_image(&prog).expect_err("17 variables cannot fit 16 registers");
    assert!(e.message.contains("16 registers"), "got: {e}");
}