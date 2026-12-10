//! ABI proofs for `odi_vm_ctx` (D38 / D23), independent of bindgen's own asserts.
//!
//! bindgen emits a compile-time layout assert, but it is generated FROM the same header
//! run, so the two sides move together: adding a field shifts both `size_of::<odi_vm_ctx>()`
//! and the asserted constant, and the build stays green. Measured: appending a `u32` to the
//! header and rebuilding produced no error. That makes bindgen's assert a self-consistency
//! check, not an ABI drift check.
//!
//! What D38 actually promises is a FROZEN layout: `ctx->pc` reads at a fixed offset because
//! the FFI touches it directly, and the register file is a pointer so `sizeof` excludes the
//! 16 i32 registers (D23). Those are facts about the C struct that must be stated here, in
//! numbers, so a header edit that moves a field reddens against a fixed expectation instead
//! of against a freshly generated copy of itself.

use std::mem::{align_of, offset_of, size_of};

use opendiads_rte_sys::{odi_signal, odi_vm_ctx, ODI_BC_REG_COUNT};

/// D38: the frozen ABI size. Changing this number is a minted decision plus a version bump.
/// It excludes the register file, which is a caller-provided pointer (D23).
const FROZEN_CTX_SIZE: usize = 56;

#[test]
fn ctx_size_is_the_frozen_abi() {
    assert_eq!(
        size_of::<odi_vm_ctx>(),
        FROZEN_CTX_SIZE,
        "odi_vm_ctx changed size: D38 freezes the layout, additions go at the tail with a bump"
    );
    assert_eq!(align_of::<odi_vm_ctx>(), 8, "alignment changed");
}

#[test]
fn ctx_field_offsets_are_the_frozen_abi() {
    // These are the offsets a DAP adapter or a bindgen consumer reads directly (D38).
    assert_eq!(offset_of!(odi_vm_ctx, reg), 0, "reg must be first");
    assert_eq!(offset_of!(odi_vm_ctx, pc), 8, "pc offset is the FFI's direct read");
    assert_eq!(offset_of!(odi_vm_ctx, flags), 10);
    assert_eq!(offset_of!(odi_vm_ctx, err), 11);
    assert_eq!(offset_of!(odi_vm_ctx, halted), 12);
    assert_eq!(offset_of!(odi_vm_ctx, bp), 14, "the 8-slot breakpoint table");
    assert_eq!(offset_of!(odi_vm_ctx, bp_count), 30);
    assert_eq!(offset_of!(odi_vm_ctx, pause), 31);
    assert_eq!(offset_of!(odi_vm_ctx, signal), 32);
    assert_eq!(offset_of!(odi_vm_ctx, code), 40);
    assert_eq!(offset_of!(odi_vm_ctx, code_len), 48);
}

#[test]
fn register_file_is_a_pointer_not_inline() {
    // D23: the register file is caller-provided, so the ctx holds a pointer and its size
    // does NOT include 16 * i32 = 64 bytes. If someone inlines it, the ctx jumps to ~120.
    // Compare the MEASURED size against the measured register block: a ctx that inlines
    // the registers would have to be at least as large as the block itself. Both sides are
    // runtime reads, so clippy cannot call this a constant assertion.
    let ctx = size_of::<odi_vm_ctx>();
    let regs = size_of::<[odi_signal; ODI_BC_REG_COUNT as usize]>();
    assert!(
        ctx < regs + 40,
        "ctx {ctx} vs register block {regs}: an inline register file would push the ctx past this"
    );
    assert_eq!(ODI_BC_REG_COUNT, 16u32, "r0..r15 per contract 4");
}

#[test]
fn the_link_actually_resolved_the_c_library() {
    // P1-2's other half: bindings alone do not link. This calls into the C core, so a
    // missing static library is an undefined symbol at link time rather than a green test.
    use std::ffi::c_void;
    use opendiads_rte_sys::odi_vm_load;

    let mut sig = [0 as odi_signal; 4];
    let mut reg = [0i32; 16];
    let mut ctx: odi_vm_ctx = unsafe { std::mem::zeroed() };
    ctx.reg = reg.as_mut_ptr();

    // A null code pointer is the D47 0x80 host-misuse path: it proves the call reached C.
    let rc = unsafe {
        odi_vm_load(
            &mut ctx as *mut odi_vm_ctx,
            std::ptr::null(),
            0,
            sig.as_mut_ptr(),
            sig.len() as u32,
        )
    };
    assert_eq!(rc, 0x80, "ODI_BC_ERR_LOAD_ARG from the C loader");
    let _ = &mut ctx as *mut odi_vm_ctx as *mut c_void;
}