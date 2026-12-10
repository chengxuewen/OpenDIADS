//! The P1-1 acceptance: the Rust `.hex` codec must agree with the C89 assembler on the
//! real golden corpus, byte for byte, in both directions.
//!
//! This is an integration test, not a unit test, because its evidence is the checked-in
//! corpus in the RTE submodule. If the corpus is absent the test SKIPS (prints and returns)
//! rather than failing: the submodule is a separate repo and a bare checkout may lack it.
//!
//! Sabotage that reddens this: change one byte in a `.hex` file, or change one constant in
//! the codec. Either way a round trip stops matching.

use std::path::{Path, PathBuf};

use opendiads_bytecode::{decode_hex, encode_hex, fnv1a32, parse_image};

fn golden_dir() -> PathBuf {
    // CARGO_MANIFEST_DIR is crates/opendiads-bytecode; the corpus lives in the submodule.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../3rdparty/OpenDIADS-RTE/tests/golden")
}

const CASES: [&str; 4] = [
    "g001_if_while",
    "g002_signal_io",
    "g003_multi_pass",
    "gneg_checksum",
];

#[test]
fn codec_round_trips_every_golden_byte_exactly() {
    let dir = golden_dir();
    if !dir.exists() {
        eprintln!("SKIP: golden corpus absent at {}", dir.display());
        return;
    }
    let mut checked = 0usize;
    for case in CASES {
        let path = dir.join(format!("{case}.hex"));
        if !path.exists() {
            eprintln!("SKIP {case}: no .hex");
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read golden");
        let bytes = decode_hex(&text).unwrap_or_else(|e| panic!("{case}: {}", e));

        // 1. decode -> encode must reproduce the file's byte sequence exactly, including
        //    the undocumented trailing space (encode emits it, decode ignores it).
        let reencoded = encode_hex(&bytes);
        let again = decode_hex(&reencoded).expect("re-decode");
        assert_eq!(bytes, again, "{case}: round trip changed the bytes");

        // 2. the re-encoded TEXT must match the file's bytes token-for-token: same hex
        //    pairs in the same order. Comparing text directly would be too strict (line
        //    wrapping is presentation), so compare the token streams.
        let toks_in: Vec<&str> = text.split_whitespace().collect();
        let toks_out: Vec<&str> = reencoded.split_whitespace().collect();
        assert_eq!(toks_in, toks_out, "{case}: token stream differs");

        checked += 1;
    }
    assert!(checked > 0, "no golden .hex files were actually checked");
    eprintln!("checked {checked} golden images");
}

#[test]
fn header_checksum_recomputes_over_the_code_segment() {
    let dir = golden_dir();
    if !dir.exists() {
        eprintln!("SKIP: golden corpus absent");
        return;
    }
    // Every valid case must have a header checksum that matches its own code segment.
    // gneg_checksum is the deliberate exception: its header carries g001's sum over a
    // mutated segment, so the recompute MUST disagree. That is the negative control.
    for case in ["g001_if_while", "g002_signal_io", "g003_multi_pass"] {
        let path = dir.join(format!("{case}.hex"));
        if !path.exists() {
            continue;
        }
        let img = parse_image(&std::fs::read_to_string(&path).expect("read"))
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        assert_eq!(fnv1a32(&img.code), img.code_sum, "{case}: checksum must agree");
    }

    let neg = dir.join("gneg_checksum.hex");
    if neg.exists() {
        let img = parse_image(&std::fs::read_to_string(&neg).expect("read")).expect("gneg parses");
        assert_ne!(
            fnv1a32(&img.code),
            img.code_sum,
            "gneg_checksum must NOT match: it is the rule-6 negative control"
        );
    }
}

#[test]
fn every_instruction_is_four_bytes_and_known_opcode() {
    let dir = golden_dir();
    if !dir.exists() {
        eprintln!("SKIP: golden corpus absent");
        return;
    }
    use opendiads_bytecode::ODI_BC_OPCODES;
    let known: Vec<u8> = ODI_BC_OPCODES.iter().map(|(op, _)| *op).collect();

    for case in ["g001_if_while", "g002_signal_io", "g003_multi_pass"] {
        let path = dir.join(format!("{case}.hex"));
        if !path.exists() {
            continue;
        }
        let img = parse_image(&std::fs::read_to_string(&path).expect("read")).expect("parse");
        assert_eq!(img.code.len() % 4, 0, "{case}: code_len must be a multiple of 4");
        for (i, ins) in img.code.chunks(4).enumerate() {
            assert!(
                known.contains(&ins[0]),
                "{case}: instruction {i} opcode {:#04x} is not in the v1 table",
                ins[0]
            );
        }
    }
}