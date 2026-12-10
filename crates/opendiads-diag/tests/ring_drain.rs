//! The P1-6 acceptance: a pass runs and the D35 ring drains to text.
//!
//! Two halves of the batch in one test set: the ring lives in the C89 core (single writer,
//! fixed records) and `opendiads-diag` turns a snapshot into lines. Neither half can pass
//! alone, which is why they are one batch (D54).
//!
//! Sabotage that reddens this: drop `ring.c` from the build script (undefined symbol), or
//! make the traced pass skip its PASS_BEGIN write.

use opendiads_diag::{drain, to_text, Kind};
use opendiads_rte_sys as ffi;

const CAP: u32 = 8;

#[test]
fn a_traced_pass_writes_and_the_ring_drains_to_text() {
    // Storage the host owns: no heap on the RT path, caller-provided (D35).
    let mut storage = vec![
        ffi::odi_ring_record { seq: 0, kind: 0, pad0: 0, pad1: 0, a: 0, b: 0 };
        CAP as usize
    ];
    let mut ring: ffi::odi_ring = unsafe { std::mem::zeroed() };
    unsafe { ffi::odi_ring_init(&mut ring, storage.as_mut_ptr(), CAP) };

    // A real program: g001's code segment, loaded and run one pass with tracing.
    let prog = opendiads_st::parse_source("i := 5; while i <> 0 do i := i - 1; end_while; S[0] := i;")
        .expect("parses");
    let image = opendiads_st::lower_image(&prog).expect("lowers");

    let mut sig = [0 as ffi::odi_signal; 1];
    let mut reg = [0i32; 16];
    let mut ctx: ffi::odi_vm_ctx = unsafe { std::mem::zeroed() };
    ctx.reg = reg.as_mut_ptr();
    let rc = unsafe {
        ffi::odi_vm_load(&mut ctx, image.as_ptr(), image.len() as u32, sig.as_mut_ptr(), 1)
    };
    assert_eq!(rc, 0, "the compiled image loads");

    // A real injected clock: the shim's µs counter (D27). Budget 0 disables the watchdog
    // here because the comparison is `>=` and would trip immediately.
    let mut now: u32 = 1_000;
    let rc = unsafe { ffi::odi_sched_run_pass_traced(&mut ctx, &mut now, 100_000, &mut ring, 1) };
    assert_eq!(rc, 0, "the pass completes");

    // The ring recorded begin and end.
    let written = unsafe { ffi::odi_ring_written(&ring) };
    assert_eq!(written, 2, "one PASS_BEGIN and one PASS_END");

    let mut snap = vec![
        ffi::odi_ring_record { seq: 0, kind: 0, pad0: 0, pad1: 0, a: 0, b: 0 };
        CAP as usize
    ];
    let n = unsafe { ffi::odi_ring_snapshot(&ring, snap.as_mut_ptr(), CAP) };
    assert_eq!(n, 2, "two records survive the snapshot");

    let records = drain(&snap[..n as usize]);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].kind, Kind::PassBegin, "the pass opens the trace");
    assert_eq!(records[1].kind, Kind::PassEnd, "and closes it");
    assert_eq!(records[0].seq, 1);
    assert_eq!(records[1].seq, 2);

    let text = to_text(&records);
    // PASS_END carries the exit pc in `b`: the program is 8 instructions, so pc reads 8
    // after the HALT (the step advanced past it). That is the documented payload.
    assert_eq!(text, "1 pass-begin 1 0\n2 pass-end 1 8\n");
}

#[test]
fn a_faulting_pass_records_the_fault_between_the_boundaries() {
    let mut storage = vec![
        ffi::odi_ring_record { seq: 0, kind: 0, pad0: 0, pad1: 0, a: 0, b: 0 };
        CAP as usize
    ];
    let mut ring: ffi::odi_ring = unsafe { std::mem::zeroed() };
    unsafe { ffi::odi_ring_init(&mut ring, storage.as_mut_ptr(), CAP) };

    // A DIV by zero: contract 6's runtime fault 0xA1.
    let prog = opendiads_st::parse_source("x := 1 / 0;").expect("parses");
    let image = opendiads_st::lower_image(&prog).expect("lowers");
    let mut sig = [0 as ffi::odi_signal; 1];
    let mut reg = [0i32; 16];
    let mut ctx: ffi::odi_vm_ctx = unsafe { std::mem::zeroed() };
    ctx.reg = reg.as_mut_ptr();
    unsafe { ffi::odi_vm_load(&mut ctx, image.as_ptr(), image.len() as u32, sig.as_mut_ptr(), 1) };

    let mut now: u32 = 1_000;
    let rc = unsafe { ffi::odi_sched_run_pass_traced(&mut ctx, &mut now, 100_000, &mut ring, 1) };
    assert_ne!(rc, 0, "the pass faults");

    let mut snap = vec![
        ffi::odi_ring_record { seq: 0, kind: 0, pad0: 0, pad1: 0, a: 0, b: 0 };
        CAP as usize
    ];
    let n = unsafe { ffi::odi_ring_snapshot(&ring, snap.as_mut_ptr(), CAP) };
    let records = drain(&snap[..n as usize]);
    let fault = records.iter().find(|r| r.kind == Kind::Fault);
    let Some(f) = fault else { panic!("a faulting pass must record a FAULT: {records:?}") };
    assert_eq!(f.b, 0xA1, "the payload carries the D47 division-by-zero code");
}

#[test]
fn a_ring_of_zero_capacity_is_safe() {
    // A host that wants no tracing can pass a zero-capacity ring rather than NULL.
    let mut ring: ffi::odi_ring = unsafe { std::mem::zeroed() };
    unsafe { ffi::odi_ring_init(&mut ring, std::ptr::null_mut(), 0) };
    unsafe { ffi::odi_ring_write(&mut ring, ffi::ODI_RING_PASS_BEGIN as u8, 0, 0) };
    assert_eq!(unsafe { ffi::odi_ring_written(&ring) }, 0, "a zero-capacity ring stores nothing");
    let mut snap = [ffi::odi_ring_record { seq: 0, kind: 0, pad0: 0, pad1: 0, a: 0, b: 0 }; 1];
    assert_eq!(unsafe { ffi::odi_ring_snapshot(&ring, snap.as_mut_ptr(), 1) }, 0);
}

#[test]
fn the_drain_discards_a_torn_record() {
    // A record with seq 0 is what a reader sees from an unwritten slot; the drain must not
    // surface it as a record. This duplicates the C-side rule on purpose (a host may hand
    // in a buffer from anywhere).
    let raw = [
        ffi::odi_ring_record { seq: 0, kind: ffi::ODI_RING_FAULT as u8, pad0: 0, pad1: 0, a: 9, b: 9 },
        ffi::odi_ring_record {
            seq: 3, kind: ffi::ODI_RING_PASS_BEGIN as u8, pad0: 0, pad1: 0, a: 1, b: 0,
        },
    ];
    let recs = drain(&raw);
    assert_eq!(recs.len(), 1, "the zero-sequence record is dropped");
    assert_eq!(recs[0].seq, 3);
}

#[test]
fn an_unknown_kind_is_preserved_not_dropped() {
    // Forward compatibility: a newer core may write a kind this build does not know, and a
    // drain must still show it rather than silently losing the record.
    let raw = [ffi::odi_ring_record {
        seq: 1, kind: 0x7E, pad0: 0, pad1: 0, a: 5, b: 6,
    }];
    let recs = drain(&raw);
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].kind, Kind::Unknown(0x7E));
    assert_eq!(to_text(&recs), "1 unknown 5 6\n");
}