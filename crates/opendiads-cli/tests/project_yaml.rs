//! The P1-7 acceptance: the five manifest rules, plus the build/run verbs end to end.
//!
//! The rules are normative in `docs/contracts/project-yaml-v1.md` §6. Each test names the
//! rule it exercises so a failure points at the page.
//!
//! Sabotage that reddens this: relax the runtime check, drop the absolute-path check, or
//! let a second `target.*` key through.

use std::path::{Path, PathBuf};

use opendiads_cli::manifest;

fn valid() -> String {
    "\
name: g001_if_while
version: 0.1.0
opendiads_version: \">=0.1.0\"
target:
  runtime: opendiads-vm
paths:
  src: src
  include: include
  build: build
  tests: tests
"
        .to_string()
}

#[test]
fn a_complete_manifest_parses() {
    let m = manifest::parse(&valid()).expect("the documented example must parse");
    assert_eq!(m.name, "g001_if_while");
    assert_eq!(m.version, "0.1.0");
    assert_eq!(m.runtime, "opendiads-vm");
    assert_eq!(m.paths.src, "src");
    assert_eq!(m.paths.build, "build");
}

#[test]
fn rule_1_missing_field_names_the_field() {
    let text = valid().replace("  runtime: opendiads-vm\n", "");
    let e = manifest::parse(&text).expect_err("missing runtime rejects");
    assert!(e.message.contains("target.runtime"), "names the field: {e}");
    assert!(e.message.contains("missing"), "says missing: {e}");
}

#[test]
fn rule_1_missing_path_key_names_the_key() {
    let text = valid().replace("  tests: tests\n", "");
    let e = manifest::parse(&text).expect_err("missing paths.tests rejects");
    assert!(e.message.contains("paths.tests"), "{e}");
}

#[test]
fn rule_2_bad_identifier_is_rejected() {
    for bad in ["1abc", "my-name", "has.dot", ""] {
        let text = valid().replace("name: g001_if_while", &format!("name: \"{bad}\""));
        let e = manifest::parse(&text).expect_err(&format!("name {bad:?} must reject"));
        assert!(e.message.contains("IEC identifier"), "for {bad:?}: {e}");
    }
}

#[test]
fn rule_3_semver_triple_is_enforced() {
    for bad in ["1.0", "1.0.0.0", "v1.0.0", "1.a.0"] {
        let text = valid().replace("version: 0.1.0", &format!("version: \"{bad}\""));
        let e = manifest::parse(&text).expect_err(&format!("version {bad:?} must reject"));
        assert!(e.message.contains("MAJOR.MINOR.PATCH"), "for {bad:?}: {e}");
    }
}

#[test]
fn rule_4_the_one_runtime_id_is_enforced() {
    let text = valid().replace("runtime: opendiads-vm", "runtime: linux-arm");
    let e = manifest::parse(&text).expect_err("a second runtime id must reject");
    assert!(e.message.contains("opendiads-vm"), "names the valid id: {e}");
    assert!(e.message.contains("linux-arm"), "quotes the offending value: {e}");
    assert!(e.message.contains("exactly one"), "{e}");
}

#[test]
fn rule_5_absolute_and_escaping_paths_are_rejected() {
    let abs = valid().replace("  build: build", "  build: /tmp/out");
    let e = manifest::parse(&abs).expect_err("absolute path rejects");
    assert!(e.message.contains("absolute"), "{e}");

    let esc = valid().replace("  src: src", "  src: ../elsewhere");
    let e = manifest::parse(&esc).expect_err("escaping path rejects");
    assert!(e.message.contains(".."), "{e}");
}

#[test]
fn a_platform_field_is_rejected_rather_than_ignored() {
    // D31 closed the platform question; a validator that silently accepted this would
    // reopen it by accident.
    let text = valid().replace(
        "  runtime: opendiads-vm",
        "  runtime: opendiads-vm\n  platform: linux-arm",
    );
    let e = manifest::parse(&text).expect_err("target.platform must reject");
    assert!(e.message.contains("no platform dimension"), "{e}");
}

#[test]
fn unsupported_yaml_constructs_are_named_not_half_parsed() {
    // Each case REPLACES a real line: appending to a valid file would be shadowed by the
    // later duplicate key, which would test nothing.
    let cases = [
        (valid().replace("  src: src\n", "  - src\n"), "unsupported YAML construct"),
        (valid().replace("  src: src\n", "  src: {name: s}\n"), "unsupported YAML construct"),
        (valid().replace("name: g001_if_while", "name: &anchor x"), "unsupported YAML construct"),
    ];
    for (text, needle) in cases {
        let e = manifest::parse(&text).expect_err("must reject");
        assert!(e.message.contains(needle), "expected {needle:?}, got {e}");
    }
}

#[test]
fn comments_and_quotes_are_handled() {
    let text = format!("# a leading comment\n{}", valid().replace(
        "opendiads_version: \">=0.1.0\"",
        "opendiads_version: \">=0.1.0\"  # the toolchain floor",
    ));
    let m = manifest::parse(&text).expect("comments must not break parsing");
    assert_eq!(m.opendiads_version, ">=0.1.0");
}

// --- end to end: the fixture project builds the exact golden bytes -------------------

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_fixture_project_builds_the_checked_in_golden() {
    // P1's exit predicate starts with `opendiads build`. This test asserts the artifact it
    // produces is the SAME BYTES as the C-side golden, which is the strongest statement
    // available: the Rust toolchain and the hand-written assembler agree.
    let root = repo_root();
    let project = root.join("examples/g001/project.yaml");
    if !project.exists() {
        eprintln!("SKIP: the g001 fixture project is absent");
        return;
    }
    let m = manifest::load(&project).expect("the fixture manifest is valid");
    assert_eq!(m.name, "g001_if_while");
    assert_eq!(m.runtime, manifest::RUNTIME_V1);

    let golden = root.join("3rdparty/OpenDIADS-RTE/tests/golden/g001_if_while.hex");
    if !golden.exists() {
        eprintln!("SKIP: golden corpus absent");
        return;
    }
    let expected = std::fs::read_to_string(&golden).expect("read golden");

    // Compile through the same path the binary uses.
    // paths are relative to the PROJECT file, per the page section 4.
    let project_dir = project.parent().expect("project dir");
    let src = std::fs::read_to_string(project_dir.join(&m.paths.src).join("g001.st"))
        .expect("read st");
    let prog = opendiads_st::parse_source(&src).expect("the fixture source parses");
    let image = opendiads_st::lower_image(&prog).expect("lowers");
    let got = opendiads_bytecode::encode_hex(&image);

    assert_eq!(got, expected, "the toolchain's .hex must match the golden exactly");
}