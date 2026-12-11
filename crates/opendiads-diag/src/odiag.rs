//! The `.odiag` format: the ring dump as data, not text (D50 layer 1).
//!
//! D50 rules that our own format is the source of truth: the D35 ring dump is what the
//! analysis face reads natively, with zero conversion. The text form already exists for
//! humans; this module is the machine form, and it has three jobs the text cannot do:
//!
//! - **round-trip fidelity**: a dump can be re-read into the same records, so an analysis
//!   session can be saved and resumed;
//! - **forward compatibility**: a record kind this build does not know survives a read and
//!   a write, so a newer core's dumps are not silently truncated;
//! - **streaming**: the format is length-prefixed per record, so a converter can walk a
//!   large dump without holding it in memory (D50's chunked lazy reads).
//!
//! ## Layout
//!
//! ```text
//! header:  magic "ODG1" (4) | record_count (u32 LE) | reserved (u32, zero)
//! record:  seq (u32 LE) | kind (u8) | _pad (u8) | _pad (u16) | a (u32) | b (u32)
//! ```
//!
//! A record is 16 bytes with the payload, matching the C struct's shape so a dump is
//! essentially a memcpy of the ring -- that is the point of owning the format.
//!
//! Little-endian throughout, matching the bytecode image's convention (contract §2).

use crate::{Kind, Record};

/// The file magic: "ODG1" -- OpenDiaGs, version 1.
pub const MAGIC: [u8; 4] = *b"ODG1";

/// Header size in bytes.
pub const HEADER_LEN: usize = 12;

/// One record's size in bytes.
pub const RECORD_LEN: usize = 16;

/// A dump that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DumpError {
    /// The file is shorter than a header.
    TooShort { got: usize },
    /// The magic is wrong: this is not a `.odiag` file, or it is a different version.
    BadMagic { got: [u8; 4] },
    /// The reserved word is not zero.
    ReservedNonZero { got: u32 },
    /// The declared count does not match the bytes present.
    CountMismatch { declared: u32, actual: usize },
}

impl std::fmt::Display for DumpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DumpError::TooShort { got } => {
                write!(f, "the dump is {got} bytes, too short for a {HEADER_LEN}-byte header")
            }
            DumpError::BadMagic { got } => write!(
                f,
                "magic {:02x?} is not \"ODG1\"; this is not a v1 .odiag dump",
                got
            ),
            DumpError::ReservedNonZero { got } => write!(f, "reserved word is {got:#010x}, must be 0"),
            DumpError::CountMismatch { declared, actual } => write!(
                f,
                "header declares {declared} records but {actual} are present"
            ),
        }
    }
}

impl std::error::Error for DumpError {}

fn kind_byte(k: &Kind) -> u8 {
    match k {
        Kind::PassBegin => 0x01,
        Kind::PassEnd => 0x02,
        Kind::Fault => 0x03,
        // An unknown kind round-trips as its own byte, which is what forward compatibility
        // means in practice: we never invent a value for it.
        Kind::Unknown(b) => *b,
    }
}

fn kind_from_byte(b: u8) -> Kind {
    match b {
        0x01 => Kind::PassBegin,
        0x02 => Kind::PassEnd,
        0x03 => Kind::Fault,
        other => Kind::Unknown(other),
    }
}

/// Serialises records into a complete `.odiag` dump.
pub fn write(records: &[Record]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + records.len() * RECORD_LEN);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&(records.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for r in records {
        out.extend_from_slice(&r.seq.to_le_bytes());
        out.push(kind_byte(&r.kind));
        out.push(0);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&r.a.to_le_bytes());
        out.extend_from_slice(&r.b.to_le_bytes());
    }
    out
}

/// Parses a complete `.odiag` dump.
pub fn read(bytes: &[u8]) -> Result<Vec<Record>, DumpError> {
    if bytes.len() < HEADER_LEN {
        return Err(DumpError::TooShort { got: bytes.len() });
    }
    let magic = [bytes[0], bytes[1], bytes[2], bytes[3]];
    if magic != MAGIC {
        return Err(DumpError::BadMagic { got: magic });
    }
    let declared = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let reserved = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    if reserved != 0 {
        return Err(DumpError::ReservedNonZero { got: reserved });
    }
    let body = &bytes[HEADER_LEN..];
    let actual = body.len() / RECORD_LEN;
    if body.len() % RECORD_LEN != 0 || actual != declared as usize {
        return Err(DumpError::CountMismatch { declared, actual });
    }

    let mut out = Vec::with_capacity(actual);
    for chunk in body.chunks_exact(RECORD_LEN) {
        out.push(Record {
            seq: u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]),
            kind: kind_from_byte(chunk[4]),
            a: u32::from_le_bytes([chunk[8], chunk[9], chunk[10], chunk[11]]),
            b: u32::from_le_bytes([chunk[12], chunk[13], chunk[14], chunk[15]]),
        });
    }
    Ok(out)
}

/// Walks a dump one record at a time without materialising the whole body.
///
/// D50 asks for chunked lazy reads because a long run produces a large dump; this iterator
/// is the shape a converter uses so memory stays bounded regardless of file size.
pub struct Records<'a> {
    body: &'a [u8],
    pos: usize,
    declared: usize,
}

impl<'a> Records<'a> {
    /// Opens a dump for streaming. The header is validated once, up front.
    pub fn open(bytes: &'a [u8]) -> Result<Self, DumpError> {
        if bytes.len() < HEADER_LEN {
            return Err(DumpError::TooShort { got: bytes.len() });
        }
        let magic = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if magic != MAGIC {
            return Err(DumpError::BadMagic { got: magic });
        }
        let declared = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        let reserved = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        if reserved != 0 {
            return Err(DumpError::ReservedNonZero { got: reserved });
        }
        let body = &bytes[HEADER_LEN..];
        if body.len() % RECORD_LEN != 0 || body.len() / RECORD_LEN != declared {
            return Err(DumpError::CountMismatch {
                declared: declared as u32,
                actual: body.len() / RECORD_LEN,
            });
        }
        Ok(Self { body, pos: 0, declared })
    }

    /// The record count the header declared.
    pub fn len(&self) -> usize {
        self.declared
    }

    /// Whether the dump holds no records.
    pub fn is_empty(&self) -> bool {
        self.declared == 0
    }
}

impl Iterator for Records<'_> {
    type Item = Record;

    fn next(&mut self) -> Option<Record> {
        if self.pos + RECORD_LEN > self.body.len() {
            return None;
        }
        let c = &self.body[self.pos..self.pos + RECORD_LEN];
        self.pos += RECORD_LEN;
        Some(Record {
            seq: u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
            kind: kind_from_byte(c[4]),
            a: u32::from_le_bytes([c[8], c[9], c[10], c[11]]),
            b: u32::from_le_bytes([c[12], c[13], c[14], c[15]]),
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.body.len() - self.pos) / RECORD_LEN;
        (left, Some(left))
    }
}