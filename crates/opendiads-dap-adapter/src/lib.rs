//! A minimal DAP control plane over the VM (D34/D36, D54 P1-9a).
//!
//! Scope is the request set in `docs/modules/runtime/source-layout.md` §"DAP request":
//! `initialize`, `launch`, `setBreakpoints`, `continue`, `next`, `stackTrace`, `scopes`,
//! `variables`, `disconnect`. Each maps onto one core primitive, which is the whole reason
//! D34 chose DAP: the protocol already matches the four primitives.
//!
//! ## No serde
//!
//! DAP speaks JSON, and this crate speaks enough JSON to carry the nine requests. A full
//! serde dependency would drag a whole tree into a workspace whose six crates currently
//! have zero runtime dependencies, to parse messages with three or four fields each. The
//! codec here is deliberately small and strict: objects and arrays to one level of nesting,
//! strings, integers, booleans, null. Anything else is a protocol error the caller sees.
//!
//! ## Framing
//!
//! DAP frames are `Content-Length: N\r\n\r\n<N bytes of JSON>`. The framer reads exactly
//! that, so a partial read is a hard error rather than a truncated parse.

pub mod json;
pub mod server;

pub use json::{Json, JsonError};
pub use server::{Adapter, Response};

// The JSON codec is re-exported so an integration test can inspect responses without
// owning a second parser.
pub use json as json_codec;