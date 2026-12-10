//! The bytecode contract's Rust face (T-2 layer 1, D54 P1-1).
//!
//! This crate reads the CONTRACT, not the header: the header is the C-facing authority
//! transcribed in P0-1, and `opendiads-rte-sys` binds it by generation. Holding a second
//! generated copy here is the double-write T-1 forbids, so this layer carries the
//! contract-level constants plus the `.hex` image codec the other crates need.
//!
//! Scaffold batch: the workspace wiring only. Constants and the codec land in P1-1 proper.

/// The image magic high byte, "O".
pub const ODI_BC_MAGIC0: u8 = 0x4F;
/// The image magic low byte, "D".
pub const ODI_BC_MAGIC1: u8 = 0x44;
/// The only image version this contract defines.
pub const ODI_BC_VERSION: u8 = 0x01;
/// Header byte count before the code segment.
pub const ODI_BC_HDR_LEN: usize = 12;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_constants_match_the_contract() {
        // Contract 3: magic "OD", version 0x01, 12-byte header.
        assert_eq!(ODI_BC_MAGIC0, 0x4F);
        assert_eq!(ODI_BC_MAGIC1, 0x44);
        assert_eq!(ODI_BC_VERSION, 0x01);
        assert_eq!(ODI_BC_HDR_LEN, 12);
    }
}
