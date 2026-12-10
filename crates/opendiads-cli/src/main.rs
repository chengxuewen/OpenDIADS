//! The toolchain front door: `build` and `run` over a `project.yaml` (D54 P1-7).
//!
//! The exit predicate in the roadmap is `opendiads build` then `opendiads run`, so this
//! binary is what makes P1 demonstrable. `deploy` is deliberately absent: it is P1-8b's
//! human-in-the-loop leg, and pretending a deploy verb works would be the one thing the
//! gate cannot check.

use opendiads_cli::manifest;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
usage: opendiads <verb> [options]

verbs:
  build --project <file>    compile every .st under paths.src into paths.build/<name>.hex
  run   --project <file>    run the built image for one pass and print the signal array

exit codes: 0 ok, 1 build/run error, 2 usage error, 3 manifest invalid";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(verb) = args.first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };

    let project_path = match flag_value(&args[1..], "--project") {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("opendiads {verb}: --project <file> is required");
            return ExitCode::from(2);
        }
    };

    let manifest = match manifest::load(&project_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(3);
        }
    };

    let root = project_path.parent().unwrap_or(Path::new("."));
    match verb.as_str() {
        "build" => build(&manifest, root),
        "run" => run(&manifest, root),
        other => {
            eprintln!("opendiads: unknown verb '{other}'\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == flag {
            return it.next().map(String::as_str);
        }
    }
    None
}

/// Compiles every `.st` file under `paths.src` into one image in `paths.build`.
///
/// One image per FILE, not per project: v1 has a single program entry, and pretending to
/// link several units would be inventing a linker. A directory with two `.st` files is
/// therefore an error that names both.
fn build(m: &manifest::Project, root: &Path) -> ExitCode {
    let src_dir = root.join(&m.paths.src);
    let out_dir = root.join(&m.paths.build);

    let Ok(entries) = std::fs::read_dir(&src_dir) else {
        eprintln!("opendiads build: no source directory at {}", src_dir.display());
        return ExitCode::from(1);
    };

    let mut sources: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "st"))
        .collect();
    sources.sort();

    match sources.len() {
        0 => {
            eprintln!("opendiads build: no .st files under {}", src_dir.display());
            return ExitCode::from(1);
        }
        1 => {}
        n => {
            eprintln!(
                "opendiads build: {n} .st files found under {}; v1 compiles exactly one program per project",
                src_dir.display()
            );
            return ExitCode::from(1);
        }
    }

    let source = &sources[0];
    let text = match std::fs::read_to_string(source) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("opendiads build: cannot read {}: {e}", source.display());
            return ExitCode::from(1);
        }
    };

    let program = match opendiads_st::parse_source(&text) {
        Ok(p) => p,
        Err(diags) => {
            eprintln!("opendiads build: {} source is invalid:", source.display());
            for d in diags {
                eprintln!("  {d}");
            }
            return ExitCode::from(1);
        }
    };

    let image = match opendiads_st::lower_image(&program) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("opendiads build: lowering failed: {e}");
            return ExitCode::from(1);
        }
    };

    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("opendiads build: cannot create {}: {e}", out_dir.display());
        return ExitCode::from(1);
    }
    let out = out_dir.join(format!("{}.hex", m.name));
    let hex = opendiads_bytecode::encode_hex(&image);
    if let Err(e) = std::fs::write(&out, hex) {
        eprintln!("opendiads build: cannot write {}: {e}", out.display());
        return ExitCode::from(1);
    }

    println!("built {} -> {}", source.display(), out.display());
    ExitCode::SUCCESS
}

/// Loads the built image into the VM and runs one pass, printing the signal array.
fn run(m: &manifest::Project, root: &Path) -> ExitCode {
    let hex_path = root.join(&m.paths.build).join(format!("{}.hex", m.name));
    let text = match std::fs::read_to_string(&hex_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("opendiads run: cannot read {}: {e}", hex_path.display());
            eprintln!("                (run `opendiads build` first)");
            return ExitCode::from(1);
        }
    };

    // The signal count is host-passed (D33) and the manifest does not carry it (a manifest
    // describes sources, not deployment). One slot is what the g001 example uses; a real
    // binding arrives with platform.yaml (D41).
    const SIGNAL_COUNT: usize = 8;
    let mut vm = match opendiads_rte::Vm::from_hex(&text, SIGNAL_COUNT) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("opendiads run: the image does not load: {e}");
            return ExitCode::from(1);
        }
    };

    if let Err(e) = vm.run(100_000) {
        eprintln!("opendiads run: the pass faulted: {e}");
        return ExitCode::from(1);
    }

    let signals: Vec<String> = (0..SIGNAL_COUNT).map(|i| vm.signal(i).to_string()).collect();
    println!("signals: [{}]", signals.join(", "));
    ExitCode::SUCCESS
}