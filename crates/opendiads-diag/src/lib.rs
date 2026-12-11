//! Diagnostics face (D50: our own format is the truth, MCAP is an export interchange).
//!
//! This crate owns the D35 ring drain: it takes a snapshot of the C-side ring and turns the
//! records into text. It does not own the ring itself -- the C89 core does (single writer,
//! D35) -- so a drain can never perturb the scan loop.
//!
//! The text shape is deliberately simple and stable: one record per line, fields separated
//! by spaces, so it is grep-able and diff-able before any structured format exists.

pub mod csv;
pub mod odiag;

use opendiads_rte_sys as ffi;

/// One drained record, decoded from its C shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Monotonic sequence number, starting at 1.
    pub seq: u32,
    /// The kind (see [`Kind`]).
    pub kind: Kind,
    /// Payload a.
    pub a: u32,
    /// Payload b.
    pub b: u32,
}

/// A decoded record kind. An unknown byte from a future core is preserved, not dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A pass began.
    PassBegin,
    /// A pass ended.
    PassEnd,
    /// A fault occurred; `a` is the pc, `b` the D47 code.
    Fault,
    /// A kind this build does not know.
    Unknown(u8),
}

impl Kind {
    fn from_byte(b: u8) -> Self {
        match b {
            x if x == ffi::ODI_RING_PASS_BEGIN as u8 => Kind::PassBegin,
            x if x == ffi::ODI_RING_PASS_END as u8 => Kind::PassEnd,
            x if x == ffi::ODI_RING_FAULT as u8 => Kind::Fault,
            other => Kind::Unknown(other),
        }
    }

    /// The stable text name.
    pub fn as_str(&self) -> &'static str {
        match self {
            Kind::PassBegin => "pass-begin",
            Kind::PassEnd => "pass-end",
            Kind::Fault => "fault",
            Kind::Unknown(_) => "unknown",
        }
    }
}

/// Converts a raw C record, returning `None` for a torn/unwritten slot (seq 0).
pub fn decode(raw: &ffi::odi_ring_record) -> Option<Record> {
    if raw.seq == 0 {
        return None;
    }
    Some(Record {
        seq: raw.seq,
        kind: Kind::from_byte(raw.kind),
        a: raw.a,
        b: raw.b,
    })
}

/// Drains a snapshot buffer into records, discarding tears and enforcing the sequence rule.
///
/// The C side already discards non-increasing sequences in `odi_ring_snapshot`; this repeats
/// the check because a host may hand us a buffer from anywhere, and a duplicated guard is
/// cheaper than a silent out-of-order drain.
pub fn drain(raw: &[ffi::odi_ring_record]) -> Vec<Record> {
    let mut out = Vec::new();
    let mut prev = 0u32;
    for r in raw {
        let Some(rec) = decode(r) else { continue };
        if prev != 0 && rec.seq <= prev {
            continue;
        }
        prev = rec.seq;
        out.push(rec);
    }
    out
}

/// Renders records as the stable text form: `seq kind a b` per line.
pub fn to_text(records: &[Record]) -> String {
    let mut s = String::new();
    for r in records {
        s.push_str(&format!("{} {} {} {}\n", r.seq, r.kind.as_str(), r.a, r.b));
    }
    s
}