//! The recursive-descent parser for the v1 ST subset.
//!
//! Grammar and diagnostics are normative in `docs/contracts/st-subset-v1.md` §1 and §5.

use crate::ast::{BinOp, CmpOp, Designator, Expr, Program, Stmt};
use crate::lexer::{LexError, Lexer, Token, TokenKind};

/// One diagnostic: `line:column` plus a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// 1-based line.
    pub line: usize,
    /// 1-based column.
    pub col: usize,
    /// Human-readable reason.
    pub message: String,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.col, self.message)
    }
}

impl From<LexError> for Diagnostic {
    fn from(e: LexError) -> Self {
        Diagnostic { line: e.line, col: e.col, message: e.message }
    }
}

fn diag(t: &Token, message: impl Into<String>) -> Diagnostic {
    Diagnostic { line: t.line, col: t.col, message: message.into() }
}

/// Parses `source` into a [`Program`], or returns the diagnostics found.
///
/// The parser is single-error-tolerant: it reports the first problem and stops, because
/// continuing past a broken statement tends to produce one diagnostic per following token,
/// which reads as noise rather than information. A well-formed file yields an empty
/// diagnostic list, which is the property P1-4's acceptance asserts.
pub fn parse(source: &str) -> Result<Program, Vec<Diagnostic>> {
    let mut p = Parser::new(source);
    match p.parse_program() {
        Ok(prog) => Ok(prog),
        Err(d) => Err(vec![d]),
    }
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    look: Token,
    // A small lookahead of one token is exactly what this grammar needs.
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        let mut lexer = Lexer::new(source);
        let look = match lexer.next_token() {
            Ok(t) => t,
            Err(e) => Token { kind: TokenKind::Eof, line: e.line, col: e.col },
        };
        Self { lexer, look }
    }

    fn advance(&mut self) -> Result<Token, Diagnostic> {
        let next = self.lexer.next_token()?;
        let prev = std::mem::replace(&mut self.look, next);
        Ok(prev)
    }

    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let mut statements = Vec::new();
        while self.look.kind != TokenKind::Eof {
            statements.push(self.parse_statement()?);
        }
        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Stmt, Diagnostic> {
        match &self.look.kind {
            TokenKind::If => self.parse_if(),
            TokenKind::While => self.parse_while(),
            TokenKind::Semi => {
                self.advance()?;
                Ok(Stmt::Empty)
            }
            TokenKind::Ident(_) | TokenKind::SignalArray => self.parse_assignment(),
            other => Err(diag(
                &self.look,
                format!("expected a statement, found '{other}'"),
            )),
        }
    }

    fn parse_assignment(&mut self) -> Result<Stmt, Diagnostic> {
        let target = self.parse_designator_for_write()?;
        match self.look.kind {
            TokenKind::Assign => {
                self.advance()?;
            }
            _ => {
                return Err(diag(&self.look, "expected ':=' after the assignment target"));
            }
        }
        let value = self.parse_expr()?;
        match self.look.kind {
            TokenKind::Semi => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected ';' after statement")),
        }
        Ok(Stmt::Assign { target, value })
    }

    fn parse_designator_for_write(&mut self) -> Result<Designator, Diagnostic> {
        match self.look.kind.clone() {
            TokenKind::SignalArray => {
                self.advance()?;
                self.parse_signal_index()
            }
            TokenKind::Ident(name) => {
                self.advance()?;
                // `x := ...` is a variable write. A following `[` would mean `x[...]`,
                // which is not a v1 construct (only `S[i]` is indexable).
                if self.look.kind == TokenKind::LBracket {
                    return Err(diag(&self.look, "only S[i] may be indexed in v1"));
                }
                Ok(Designator::Var(name))
            }
            other => Err(diag(&self.look, format!("cannot assign to '{other}'"))),
        }
    }

    fn parse_signal_index(&mut self) -> Result<Designator, Diagnostic> {
        match self.look.kind {
            TokenKind::LBracket => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected '[' after 'S'")),
        }
        let idx_tok = self.advance()?;
        let index = match idx_tok.kind {
            TokenKind::Int(v) => v,
            _ => return Err(diag(&idx_tok, "expected an integer signal index")),
        };
        if !(0..=255).contains(&index) {
            return Err(Diagnostic {
                line: idx_tok.line,
                col: idx_tok.col,
                message: format!("signal index {index} is outside 0..255"),
            });
        }
        match self.look.kind {
            TokenKind::RBracket => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected ']' after the signal index")),
        }
        Ok(Designator::Signal(index))
    }

    fn parse_if(&mut self) -> Result<Stmt, Diagnostic> {
        self.advance()?; // 'if'
        let cond = self.parse_expr()?;
        match self.look.kind {
            TokenKind::Then => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected 'then'")),
        }
        let then_body = self.parse_block_until(&[TokenKind::Else, TokenKind::EndIf])?;
        let else_body = if self.look.kind == TokenKind::Else {
            self.advance()?;
            self.parse_block_until(&[TokenKind::EndIf])?
        } else {
            Vec::new()
        };
        match self.look.kind {
            TokenKind::EndIf => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "'end_if' without a matching 'if'")),
        }
        match self.look.kind {
            TokenKind::Semi => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected ';' after 'end_if'")),
        }
        Ok(Stmt::If { cond, then_body, else_body })
    }

    fn parse_while(&mut self) -> Result<Stmt, Diagnostic> {
        self.advance()?; // 'while'
        let cond = self.parse_expr()?;
        match self.look.kind {
            TokenKind::Do => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected 'do'")),
        }
        let body = self.parse_block_until(&[TokenKind::EndWhile])?;
        match self.look.kind {
            TokenKind::EndWhile => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "'end_while' without a matching 'while'")),
        }
        match self.look.kind {
            TokenKind::Semi => {
                self.advance()?;
            }
            _ => return Err(diag(&self.look, "expected ';' after 'end_while'")),
        }
        Ok(Stmt::While { cond, body })
    }

    fn parse_block_until(&mut self, terminators: &[TokenKind]) -> Result<Vec<Stmt>, Diagnostic> {
        let mut out = Vec::new();
        loop {
            if terminators.contains(&self.look.kind) {
                return Ok(out);
            }
            if self.look.kind == TokenKind::Eof {
                return Err(diag(&self.look, "unexpected end of input; a block was not closed"));
            }
            out.push(self.parse_statement()?);
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        // rel_expr = arith_expr [ (= | <>) arith_expr ]
        let left = self.parse_arith()?;
        let op = match self.look.kind {
            TokenKind::Eq => Some(CmpOp::Eq),
            TokenKind::Ne => Some(CmpOp::Ne),
            _ => None,
        };
        let Some(cmp) = op else { return Ok(left) };
        self.advance()?;
        let right = self.parse_arith()?;
        Ok(Expr::Cmp(cmp, Box::new(left), Box::new(right)))
    }

    fn parse_arith(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.look.kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => return Ok(left),
            };
            self.advance()?;
            let right = self.parse_term()?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
    }

    fn parse_term(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.look.kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => return Ok(left),
            };
            self.advance()?;
            let right = self.parse_factor()?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
    }

    fn parse_factor(&mut self) -> Result<Expr, Diagnostic> {
        match self.look.kind.clone() {
            TokenKind::Int(v) => {
                self.advance()?;
                Ok(Expr::Int(v))
            }
            TokenKind::Minus => {
                // A negative literal: the lexer does not fold the sign because `a - b`
                // would then be ambiguous, so it is handled here.
                let minus = self.advance()?;
                match self.look.kind {
                    TokenKind::Int(v) => {
                        self.advance()?;
                        Ok(Expr::Int(-v))
                    }
                    _ => Err(Diagnostic {
                        line: minus.line,
                        col: minus.col,
                        message: "expected an integer after '-'".to_string(),
                    }),
                }
            }
            TokenKind::LParen => {
                self.advance()?;
                let inner = self.parse_expr()?;
                match self.look.kind {
                    TokenKind::RParen => {
                        self.advance()?;
                        Ok(inner)
                    }
                    _ => Err(diag(&self.look, "expected ')'")),
                }
            }
            TokenKind::Ident(name) => {
                self.advance()?;
                Ok(Expr::Ref(Designator::Var(name)))
            }
            TokenKind::SignalArray => {
                self.advance()?;
                let d = self.parse_signal_index()?;
                Ok(Expr::Ref(d))
            }
            other => Err(diag(&self.look, format!("expected an expression, found '{other}'"))),
        }
    }
}