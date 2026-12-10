//! The v1 Structured Text front end (D54 P1-4).
//!
//! Scope and grammar are normative in `docs/contracts/st-subset-v1.md`. This crate does one
//! job: source text in, AST or diagnostics out. It performs no lowering -- that is P1-5 --
//! so a front-end bug and a codegen bug can never be the same bug.
//!
//! The subset is deliberately small (assignment, four arithmetic operators, equality
//! comparison, `if`, `while`), because those are the only constructs the seven v1 opcodes
//! can express. Anything else is a diagnostic that names the reason, not a parse error that
//! says "unexpected token".

pub mod ast;
pub mod lexer;
pub mod lower;
pub mod parser;

pub use ast::{BinOp, CmpOp, Designator, Expr, Program, Stmt};
pub use lexer::{Lexer, Token, TokenKind};
pub use lower::{lower, lower_image, LowerError};
pub use parser::{parse, Diagnostic};

/// Parses `source`, returning the program or every diagnostic found.
///
/// Diagnostics are collected rather than thrown at the first error, so a caller can show a
/// whole file's problems at once (the IDE face will want that). The parser stops structural
/// recovery at the point where continuing would produce noise, which is why a malformed
/// file typically reports one or two entries, not one per token.
pub fn parse_source(source: &str) -> Result<Program, Vec<Diagnostic>> {
    parse(source)
}