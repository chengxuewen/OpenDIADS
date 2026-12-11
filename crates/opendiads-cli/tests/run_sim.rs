//! `opendiads run` with and without a `sim.yaml` (D66, D69).
//!
//! These drive the real binary: the point is that a project without the file behaves exactly as
//! before, and a project with it runs a session and reports virtual time.

use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_opendiads"))
}

fn project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("run-sim-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/g001");
    for f in ["project.yaml", "src/g001.st"] {
        let to = dir.join(f);
        std::fs::create_dir_all(to.parent().expect("parent")).expect("mkdir");
        std::fs::copy(src.join(f), &to).expect("copy");
    }
    dir
}

/// A project whose program accumulates 5 into S[0] every pass, so the signal itself shows how
/// many passes ran (the g003 shape). g001 writes a constant zero, which cannot show that a plant
/// ran or that a second pass happened.
fn accumulating_project(name: &str) -> PathBuf {
    let dir = project(name);
    std::fs::write(
        dir.join("src/g001.st"),
        "x := S[0]; x := x + 5; S[0] := x;\n",
    )
    .expect("write the program");
    dir
}

fn build(dir: &Path) {
    let out = bin()
        .current_dir(dir)
        .args(["build", "--project", "project.yaml"])
        .output()
        .expect("build runs");
    assert!(
        out.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn run_in(dir: &Path, extra: &[&str]) -> (bool, String, String) {
    let out = bin()
        .current_dir(dir)
        .args(["run", "--project", "project.yaml"])
        .args(extra)
        .output()
        .expect("run runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn without_sim_yaml_run_behaves_as_before() {
    let d = project("plain");
    build(&d);
    let (ok, out, _) = run_in(&d, &[]);
    assert!(ok);
    assert!(out.starts_with("signals: ["), "{out}");
    assert!(!out.contains("virtual time"), "{out}");
}

#[test]
fn with_sim_yaml_run_reports_virtual_time() {
    let d = project("timed");
    build(&d);
    std::fs::write(d.join("sim.yaml"), "pass_period_us: 250\n").expect("write");
    let (ok, out, err) = run_in(&d, &["--passes", "4"]);
    assert!(ok, "{err}");
    assert!(out.contains("virtual time: 1000 us"), "{out}");
}

#[test]
fn an_empty_sim_yaml_behaves_as_if_absent() {
    let d = project("empty");
    build(&d);
    std::fs::write(d.join("sim.yaml"), "").expect("write");
    let (ok, out, _) = run_in(&d, &[]);
    assert!(ok);
    assert!(!out.contains("virtual time"), "{out}");
}

#[test]
fn an_invalid_sim_yaml_exits_with_the_manifest_code() {
    let d = project("bad");
    build(&d);
    std::fs::write(d.join("sim.yaml"), "plant:\n  model: centrifuge\n").expect("write");
    let out = bin()
        .current_dir(&d)
        .args(["run", "--project", "project.yaml"])
        .output()
        .expect("run runs");
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("centrifuge"));
}

#[test]
fn a_configured_plant_runs_between_passes() {
    // The program adds 5 to S[0] per pass (so two passes give 10), and a one-pass delay copies
    // S[0] into S[1] one pass later. After two passes S[1] must be 5: proof the plant ran, and
    // that it ran BETWEEN passes rather than once at the end.
    let d = accumulating_project("planted");
    build(&d);
    std::fs::write(
        d.join("sim.yaml"),
        "pass_period_us: 1000\nplant:\n  model: delay\n  input: 0\n  output: 1\n  passes: 1\n",
    )
    .expect("write sim.yaml");
    let (ok, out, err) = run_in(&d, &["--passes", "2"]);
    assert!(ok, "{err}");
    assert!(out.contains("virtual time: 2000 us"), "{out}");
    // signals: [10, 5, 0, ...] -- S[0] accumulated, S[1] carries the previous pass's S[0].
    let line = out.lines().next().expect("a signals line");
    assert!(line.starts_with("signals: [10, 5,"), "{line}");
}

#[test]
fn passes_zero_is_a_usage_error() {
    let d = project("zeropasses");
    build(&d);
    let out = bin()
        .current_dir(&d)
        .args(["run", "--project", "project.yaml", "--passes", "0"])
        .output()
        .expect("run runs");
    assert_eq!(out.status.code(), Some(2));
}
