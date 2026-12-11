//! The bytecode contract's Rust face (T-2 layer 1, D54 P1-1).
//!
//! This crate reads the CONTRACT (`docs/contracts/opendiads-bc.md`), not the header. The
//! header is the C-facing authority transcribed in P0-1; `opendiads-rte-sys` binds it by
//! generation. A second generated copy here would be the double-write T-1 forbids, so this
//! layer holds the contract-level constants plus the `.hex` image codec every other crate
//! needs to load a golden.
//!
//! Direction (D54): contract -> these constants; header -> bindgen -> rte-sys. The P1-1
//! gate leg asserts the three agree (header count 7, contract rows 7, crate >= 7), so a
//! drift on either side reddens instead of silently diverging.

/// A loaded image: the 12-byte header's decoded fields plus the code segment.
///
/// The code segment is what `odi_vm_load` ultimately consumes; the header fields are kept
/// because the loader validates them and a caller may want to report a rejected image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Image version byte (contract 3). Only `ODI_BC_VERSION` is valid today.
    pub version: u8,
    /// Byte length of the code segment, from the header.
    pub code_len: u32,
    /// FNV-1a 32 checksum of the code segment, from the header.
    pub code_sum: u32,
    /// The code segment proper, `code_len` bytes of fixed-width instructions.
    pub code: Vec<u8>,
    /// The whole image, header included: `odi_vm_load` takes the IMAGE, not the segment.
    pub image: Vec<u8>,
}

/// Everything that can go wrong decoding a `.hex` image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// A line held something that is not a two-digit hexadecimal byte.
    BadByte { line: usize, text: String },
    /// The file ended before the 12 header bytes were complete.
    HeaderTooShort { got: usize },
    /// The magic was not "OD".
    BadMagic { got: [u8; 2] },
    /// The version byte is not one this crate implements.
    BadVersion { got: u8 },
    /// The reserved byte was non-zero (contract 3: the loader rejects it).
    ReservedNonZero { got: u8 },
    /// `code_len` was zero or not a multiple of 4 (contract 3, rule 1).
    BadCodeLen { got: u32 },
    /// The bytes after the header did not match `code_len`.
    CodeLenMismatch { declared: u32, actual: usize },
}

impl std::fmt::Display for HexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HexError::BadByte { line, text } => {
                write!(f, "line {line}: not a two-digit hex byte: {text:?}")
            }
            HexError::HeaderTooShort { got } => {
                write!(f, "image is {got} bytes, needs at least 12 for the header")
            }
            HexError::BadMagic { got } => {
                write!(f, "magic {:02x} {:02x} is not 4f 44 (\"OD\")", got[0], got[1])
            }
            HexError::BadVersion { got } => write!(f, "version {got:#04x} is not implemented"),
            HexError::ReservedNonZero { got } => write!(f, "reserved byte is {got:#04x}, must be 0"),
            HexError::BadCodeLen { got } => {
                write!(f, "code_len {got} is not a non-zero multiple of 4")
            }
            HexError::CodeLenMismatch { declared, actual } => write!(
                f,
                "header declares code_len {declared} but {actual} code bytes follow"
            ),
        }
    }
}

impl std::error::Error for HexError {}

// --- Image layout (contract 3) ------------------------------------------------

/// The image magic high byte, "O".
pub const ODI_BC_MAGIC0: u8 = 0x4F;
/// The image magic low byte, "D".
pub const ODI_BC_MAGIC1: u8 = 0x44;
/// The only image version this contract defines.
pub const ODI_BC_VERSION: u8 = 0x01;

/// The image versions this build can READ (D57's version discipline).
///
/// This is the declaration that makes "version alignment" checkable instead of a promise in
/// a document: crate semver, contract version and image magic each move for their own
/// reason, so their RELATIONSHIP is stated here as data, and every loader consults it.
///
/// Adding a version means extending this slice; it does NOT mean a major crate bump. The
/// contract may reach v3 (D20's IL carrier) while this crate stays on 0.x.
pub const SUPPORTED_IMAGE_VERSIONS: &[u8] = &[ODI_BC_VERSION];
/// Header byte count before the code segment.
pub const ODI_BC_HDR_LEN: usize = 12;
/// Every instruction is exactly four bytes.
pub const ODI_BC_INSN_LEN: usize = 4;

// --- Opcode table (contract 5, D30 family segments) ---------------------------

/// `r[dest] <- sign_extend(imm:i16)`.
pub const ODI_BC_OP_LOAD: u8 = 0x10;
/// `dir=0` read `r <- S[sig]`; `dir=1` write `S[sig] <- r`.
pub const ODI_BC_OP_SIG: u8 = 0x11;
/// `r[ra] <- r[ra] <sub> r[rb]`, the sub-selector carrying ADD/SUB/MUL/DIV.
pub const ODI_BC_OP_ARI: u8 = 0x30;
/// `Z <- (r[ra] == imm)`, imm sign-extended like `LOAD`.
pub const ODI_BC_OP_CMP: u8 = 0x31;
/// `pc <- target`.
pub const ODI_BC_OP_JMP: u8 = 0x50;
/// if `Z` then `pc <- target`.
pub const ODI_BC_OP_JZ: u8 = 0x51;
/// Stop the program, mark `halted`.
pub const ODI_BC_OP_HALT: u8 = 0x70;

/// The register file size (contract 4: r0..r15, each i32).
pub const ODI_BC_REG_COUNT: usize = 16;

/// `ARI` sub-selector: add.
pub const ODI_BC_ARI_ADD: u8 = 0;
/// `ARI` sub-selector: subtract.
pub const ODI_BC_ARI_SUB: u8 = 1;
/// `ARI` sub-selector: multiply.
pub const ODI_BC_ARI_MUL: u8 = 2;
/// `ARI` sub-selector: divide (zero divisor is the 0xA1 fault, D26).
pub const ODI_BC_ARI_DIV: u8 = 3;

/// The seven opcode constants as a table, for the gate leg and for dispatch.
pub const ODI_BC_OPCODES: [(u8, &str); 7] = [
    (ODI_BC_OP_LOAD, "ODI_BC_OP_LOAD"),
    (ODI_BC_OP_SIG, "ODI_BC_OP_SIG"),
    (ODI_BC_OP_ARI, "ODI_BC_OP_ARI"),
    (ODI_BC_OP_CMP, "ODI_BC_OP_CMP"),
    (ODI_BC_OP_JMP, "ODI_BC_OP_JMP"),
    (ODI_BC_OP_JZ, "ODI_BC_OP_JZ"),
    (ODI_BC_OP_HALT, "ODI_BC_OP_HALT"),
];

// --- FNV-1a (contract 3, D33 rule 6) ------------------------------------------

/// FNV-1a 32-bit offset basis.
pub const ODI_BC_FNV_BASIS: u32 = 2_166_136_261;
/// FNV-1a 32-bit prime.
pub const ODI_BC_FNV_PRIME: u32 = 16_777_619;

/// Recomputes the contract's checksum over a code segment.
pub fn fnv1a32(bytes: &[u8]) -> u32 {
    let mut h = ODI_BC_FNV_BASIS;
    for &b in bytes {
        h = (h ^ u32::from(b)).wrapping_mul(ODI_BC_FNV_PRIME);
    }
    h
}

// --- The `.hex` codec ---------------------------------------------------------

/// Decodes the ASCII-hex image format (contract 7) into bytes.
///
/// The format is one instruction per line, four hex byte pairs separated by spaces. The
/// producing side (`asm.c`) prints a trailing space on every line, so the parser accepts
/// arbitrary spaces and ignores blank lines: " byte, byte, ... " on each line. The
/// documented shape does not mention the trailing space, which is exactly why this
/// parser is whitespace-tolerant rather than column-pinned.
pub fn decode_hex(text: &str) -> Result<Vec<u8>, HexError> {
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        for tok in line.split_whitespace() {
            if tok.len() != 2 {
                return Err(HexError::BadByte { line: line_no, text: tok.to_string() });
            }
            let byte = u8::from_str_radix(tok, 16)
                .map_err(|_| HexError::BadByte { line: line_no, text: tok.to_string() })?;
            out.push(byte);
        }
    }
    Ok(out)
}

/// Decodes a `.hex` file and validates the header (contract 3 + rule 1).
///
/// This is the full-image entry point: it returns an [`Image`] whose `code` slice is what
/// `odi_vm_load` consumes. Validation that needs the *signal count* or the opcode stream
/// belongs to the loader (P1-2/P1-3), not here: this crate cannot know either.
pub fn parse_image(text: &str) -> Result<Image, HexError> {
    let bytes = decode_hex(text)?;
    if bytes.len() < ODI_BC_HDR_LEN {
        return Err(HexError::HeaderTooShort { got: bytes.len() });
    }
    let magic = [bytes[0], bytes[1]];
    if magic != [ODI_BC_MAGIC0, ODI_BC_MAGIC1] {
        return Err(HexError::BadMagic { got: magic });
    }
    if !SUPPORTED_IMAGE_VERSIONS.contains(&bytes[2]) {
        return Err(HexError::BadVersion { got: bytes[2] });
    }
    if bytes[3] != 0 {
        return Err(HexError::ReservedNonZero { got: bytes[3] });
    }
    let code_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if code_len == 0 || code_len % ODI_BC_INSN_LEN as u32 != 0 {
        return Err(HexError::BadCodeLen { got: code_len });
    }
    let code_sum = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    let code = bytes[ODI_BC_HDR_LEN..].to_vec();
    if code.len() != code_len as usize {
        return Err(HexError::CodeLenMismatch { declared: code_len, actual: code.len() });
    }
    Ok(Image { version: bytes[2], code_len, code_sum, code, image: bytes })
}

/// Encodes bytes back into the exact shape `asm.c` produces.
///
/// The shape is NOT uniform: the 12-byte header occupies one line, and the code segment is
/// one instruction per line. `asm.c` prints the header with a single newline after all
/// twelve bytes and then four bytes per line, each followed by a trailing space. Re-emitting
/// the header as three 4-byte lines would compare unequal against every checked-in golden,
/// which is how this was found.
pub fn encode_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 3 + 8);
    let (header, code) = if bytes.len() >= ODI_BC_HDR_LEN {
        (&bytes[..ODI_BC_HDR_LEN], &bytes[ODI_BC_HDR_LEN..])
    } else {
        (bytes, &[][..])
    };
    for b in header {
        s.push_str(&format!("{b:02x} "));
    }
    s.push('\n');
    for chunk in code.chunks(ODI_BC_INSN_LEN) {
        for b in chunk {
            s.push_str(&format!("{b:02x} "));
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_declaration_is_coherent() {
        // D57: the declaration must be non-empty, must contain the contract's version, and
        // must be sorted+unique so a duplicate cannot hide a gap. A loader that reads a
        // version the declaration omits is a bug the compiler cannot catch, so this pins it.
        assert!(!SUPPORTED_IMAGE_VERSIONS.is_empty(), "a build that reads nothing is not a build");
        assert!(
            SUPPORTED_IMAGE_VERSIONS.contains(&ODI_BC_VERSION),
            "the contract's own version must be readable by the crate that implements it"
        );
        let mut seen = SUPPORTED_IMAGE_VERSIONS.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), SUPPORTED_IMAGE_VERSIONS.len(), "no duplicate versions");
        assert_eq!(
            seen.as_slice(),
            SUPPORTED_IMAGE_VERSIONS,
            "the declaration must be in ascending order"
        );
    }

    #[test]
    fn an_unlisted_version_is_refused_by_the_parser() {
        // The declaration is not decorative: a version outside it must fail.
        let mut bytes = vec![0x4f, 0x44, 0x02, 0x00]; // version 2
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&fnv1a32(&[0x70, 0x00, 0x00, 0x00]).to_le_bytes());
        bytes.extend_from_slice(&[0x70, 0x00, 0x00, 0x00]);
        let text = encode_hex(&bytes);
        match parse_image(&text) {
            Err(HexError::BadVersion { got }) => assert_eq!(got, 2),
            other => panic!("version 2 must be refused while unlisted, got {other:?}"),
        }
    }

    #[test]
    fn opcode_values_match_the_contract_table() {
        // Contract 5. A change here without a contract change is exactly the drift the
        // P1-1 gate leg exists to catch.
        assert_eq!(ODI_BC_OP_LOAD, 0x10);
        assert_eq!(ODI_BC_OP_SIG, 0x11);
        assert_eq!(ODI_BC_OP_ARI, 0x30);
        assert_eq!(ODI_BC_OP_CMP, 0x31);
        assert_eq!(ODI_BC_OP_JMP, 0x50);
        assert_eq!(ODI_BC_OP_JZ, 0x51);
        assert_eq!(ODI_BC_OP_HALT, 0x70);
        assert_eq!(ODI_BC_OPCODES.len(), 7);
    }

    #[test]
    fn fnv1a_matches_the_contract_worked_example() {
        // Contract 8: g001's code segment sums to 0xe9f24dde (independently verified).
        let code = [
            0x10, 0x00, 0x05, 0x00, 0x10, 0x01, 0x01, 0x00, 0x31, 0x00, 0x00, 0x00, 0x51, 0x06,
            0x00, 0x00, 0x30, 0x00, 0x01, 0x01, 0x50, 0x02, 0x00, 0x00, 0x11, 0x01, 0x00, 0x00,
            0x70, 0x00, 0x00, 0x00,
        ];
        assert_eq!(fnv1a32(&code), 0xe9f2_4dde);
    }

    #[test]
    fn decode_tolerates_the_undocumented_trailing_space() {
        // The real g001 image: 12 header bytes + 32 code bytes, every line ending in a
        // space that the contract's section 7 example does not show.
        let text = "\
4f 44 01 00 20 00 00 00 de 4d f2 e9
10 00 05 00
10 01 01 00
31 00 00 00
51 06 00 00
30 00 01 01
50 02 00 00
11 01 00 00
70 00 00 00
";
        let img = parse_image(text).expect("g001 must parse");
        assert_eq!(img.version, ODI_BC_VERSION);
        assert_eq!(img.code_len, 32);
        assert_eq!(img.code_sum, 0xe9f2_4dde);
        assert_eq!(img.code.len(), 32);
        assert_eq!(img.code[..4], [0x10, 0x00, 0x05, 0x00]);
        // And the checksum recomputes over exactly that segment.
        assert_eq!(fnv1a32(&img.code), img.code_sum);
    }

    #[test]
    fn round_trip_preserves_the_shape() {
        let bytes = [0x4f, 0x44, 0x01, 0x00, 0x20, 0x00, 0x00, 0x00,
                     0xde, 0x4d, 0xf2, 0xe9, 0x10, 0x00, 0x05, 0x00];
        let text = encode_hex(&bytes);
        // The header is ONE line of twelve bytes; the code is one instruction per line.
        assert_eq!(
            text,
            "4f 44 01 00 20 00 00 00 de 4d f2 e9 \n10 00 05 00 \n"
        );
        assert_eq!(decode_hex(&text).unwrap(), bytes.to_vec());
    }

    #[test]
    fn rejects_a_malformed_byte_with_its_line() {
        let err = decode_hex("4f 44 01 00\nzz\n").unwrap_err();
        assert_eq!(err, HexError::BadByte { line: 2, text: "zz".into() });
        assert!(err.to_string().contains("line 2"));
    }

    #[test]
    fn rejects_each_header_fault() {
        let base = "4f 44 01 00 20 00 00 00 de 4d f2 e9 \n";
        assert!(matches!(parse_image(&base.replace("4f 44", "4f 45")),
                         Err(HexError::BadMagic { .. })));
        assert!(matches!(parse_image(&base.replace("01 00", "02 00")),
                         Err(HexError::BadVersion { .. })));
        assert!(matches!(parse_image(&base.replace("01 00 20", "01 01 20")),
                         Err(HexError::ReservedNonZero { .. })));
        assert!(matches!(parse_image(&base.replace("20 00 00 00", "22 00 00 00")),
                         Err(HexError::BadCodeLen { .. })));
        assert!(matches!(parse_image("4f 44"), Err(HexError::HeaderTooShort { .. })));
    }
}