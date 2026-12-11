//! Raw FFI over `opendiads_bc.h` (T-2 layer 2, D54 P1-2).
//!
//! The bindings in this file come from `build.rs` via bindgen; nothing here is
//! hand-written (T-1). The C89 core is compiled and linked by the same build script, so a
//! call to [`odi_vm_load`] resolves at link time or the build is red -- the gap a
//! bindings-only crate would hide.
//!
//! The safe face lives in `opendiads-rte` (layer 3). This crate is the raw one: pointers,
//! C-style error codes, and the frozen layout.
//!
//! ## ABI proofs
//!
//! D38 requires `ctx->pc` to be readable as an offset read and the layout to be frozen.
//! bindgen emits `bindgen_test_layout_odi_vm_ctx`, which asserts the size, alignment and
//! every field offset at test time. Those tests run below, so a reorder in the header
//! reddens instead of silently shifting an offset.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code)]

// D59: the binding is COMMITTED, not generated during the build. bindgen stays a
// development-time tool, so a consumer needs no libclang.
include!("bindings.rs");
