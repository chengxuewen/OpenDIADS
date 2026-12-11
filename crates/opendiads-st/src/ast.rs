//! The v1 ST abstract syntax tree.
//!
//! Deliberately shallow: the subset has three statement kinds and three expression layers,
//! so the AST is small and each node carries a source position for diagnostics.

/// A binary arithmetic operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
}

/// An equality comparison operator (v1 has no ordering).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    /// `=`
    Eq,
    /// `<>`
    Ne,
}

/// The left-hand side of an assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Designator {
    /// A named variable.
    Var(String),
    /// A signal slot, `S[index]`.
    Signal(i64),
}

/// An expression node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// An integer literal.
    Int(i64),
    /// A designator used as a value.
    Ref(Designator),
    /// A binary operation.
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// An equality comparison.
    Cmp(CmpOp, Box<Expr>, Box<Expr>),
}

/// A statement node. It carries NO source position: the lexer and the diagnostics do
/// (`Diagnostic { line, col }`), but the AST does not. An LSP would need spans here, and
/// that is the missing piece hover/goto depend on -- recorded in the backlog as the P2-3
/// trigger, not silently assumed away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `target := expr;`
    Assign {
        /// What is written.
        target: Designator,
        /// What is written into it.
        value: Expr,
    },
    /// `if cond then body [else body] end_if;`
    If {
        /// The condition.
        cond: Expr,
        /// Taken when the condition holds.
        then_body: Vec<Stmt>,
        /// Taken otherwise, empty when no `else` was written.
        else_body: Vec<Stmt>,
    },
    /// `while cond do body end_while;`
    While {
        /// The loop condition.
        cond: Expr,
        /// The loop body.
        body: Vec<Stmt>,
    },
    /// A bare `;` -- legal, emits nothing.
    Empty,
}

/// A parsed program: the top-level statement list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The statements in source order.
    pub statements: Vec<Stmt>,
}