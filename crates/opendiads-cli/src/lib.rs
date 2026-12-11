//! The toolchain front door's library half: the manifest schema lives here so the binary
//! and the integration tests share one implementation (and so a test can exercise a rule
//! without spawning a process).

pub mod manifest;
pub mod simconf;
