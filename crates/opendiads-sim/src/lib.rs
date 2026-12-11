//! The simulator persona (D24) and the reference interpreter for the cross-check (D56).
//!
//! Two things live here and they are not the same thing:
//!
//! - The **reference interpreter** ([`interp`]) is a second, independent reading of the
//!   bytecode contract. It exists so a divergence with the C89 core names a real defect.
//! - The **simulator** is the host that will eventually drive the C89 core with a virtual
//!   clock and I/O. That is P1-exit work and lives in the CLI today.
//!
//! Keeping both words in one crate is honest about the destination while the reference
//! interpreter is the part that exists now.

pub mod clock;
pub mod interp;
pub mod plant;
pub mod session;

pub use clock::Clock;
pub use interp::{Fault, Interp, LoadError};
pub use plant::{Delay, OnOff, Plant, TANK_FULL, Tank};
pub use session::{Session, Stop};