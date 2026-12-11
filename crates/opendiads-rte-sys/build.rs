//! Build script for `opendiads-rte-sys` (T-2 layer 2, D54 P1-2).
//!
//! Two jobs, and the second is the one the first draft of the P1 table forgot: bindings
//! alone do NOT link. bindgen emits `extern "C"` declarations; something must compile the
//! C89 sources and put the static library on the link line, or every call is an undefined
//! symbol at link time instead of a red gate.
//!
//! Bindgen is pinned to >= 0.73 because 0.69 emits `extern "C" {}` and this workspace is
//! edition 2024, which rejects that with `extern blocks must be unsafe`.

use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));

    // D58: the C89 sources are VENDORED into this crate (`c89/`), not reached for in the
    // submodule. A published tarball contains only this crate's files, so a build script
    // that walked up into `3rdparty/` produced a package that could not build once
    // published -- measured with `cargo publish --dry-run`.
    let c89 = manifest.join("c89");
    let include = c89.join("include");

    if !c89.join("src/vm.c").exists() {
        panic!(
            "the vendored C89 core is missing at {}; run scripts/batch/vendor-c89.sh",
            c89.display()
        );
    }

    println!("cargo:rerun-if-changed={}", include.join("opendiads_bc.h").display());
    println!("cargo:rerun-if-changed={}", include.join("opendiads_ring.h").display());
    for src in ["vm.c", "sched.c", "hal.c", "ring.c"] {
        println!("cargo:rerun-if-changed={}", c89.join("src").join(src).display());
    }

    // 1. compile the vendored C89 core into a static library this crate links.
    let mut cc = cc::Build::new();
    cc.include(&include)
        .files([
            c89.join("src/vm.c"),
            c89.join("src/sched.c"),
            c89.join("src/hal.c"),
            c89.join("src/ring.c"),
        ])
        .flag_if_supported("-std=c89")
        .flag_if_supported("-pedantic")
        .warnings(true);
    cc.compile("opendiads_rte");

    // 2. The bindings are COMMITTED (`src/bindings.rs`, D59). bindgen is a development
    //    tool run by `scripts/batch/gen-bindings.sh`, never a build dependency, because a
    //    published crate must build on a machine with no LLVM toolchain.
}
