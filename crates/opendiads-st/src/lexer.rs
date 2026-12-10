//! Tokens for the v1 ST subset.

/// A token's kind. Keywords and operators carry no payload; identifiers and integers do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// `if`
    If,
    /// `then`
    Then,
    /// `else`
    Else,
    /// `end_if`
    EndIf,
    /// `while`
    While,
    /// `do`
    Do,
    /// `end_while`
    EndWhile,
    /// An identifier, e.g. `i` or `counter`.
    Ident(String),
    /// A decimal integer literal, already negated when written with a leading `-`.
    Int(i64),
    /// `S` -- the signal array name. Separate from `Ident` so a variable named `S` cannot
    /// shadow the signal array by accident; `S[..]` is the only legal use.
    SignalArray,
    /// `:=`
    Assign,
    /// `=`
    Eq,
    /// `<>`
    Ne,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `;`
    Semi,
    /// End of input.
    Eof,
}

/// A token with its source position, 1-based line and column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// What it is.
    pub kind: TokenKind,
    /// 1-based line.
    pub line: usize,
    /// 1-based column, counted in characters.
    pub col: usize,
}

impl Token {
    /// A short human name for diagnostics.
    pub fn describe(&self) -> String {
        match &self.kind {
            TokenKind::Ident(s) => format!("identifier '{s}'"),
            TokenKind::Int(v) => format!("integer {v}"),
            TokenKind::SignalArray => "'S'".to_string(),
            TokenKind::Eof => "end of input".to_string(),
            other => format!("'{other}'"),
        }
    }
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            TokenKind::If => "if",
            TokenKind::Then => "then",
            TokenKind::Else => "else",
            TokenKind::EndIf => "end_if",
            TokenKind::While => "while",
            TokenKind::Do => "do",
            TokenKind::EndWhile => "end_while",
            TokenKind::Assign => ":=",
            TokenKind::Eq => "=",
            TokenKind::Ne => "<>",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBracket => "[",
            TokenKind::RBracket => "]",
            TokenKind::Semi => ";",
            TokenKind::Ident(name) => return write!(f, "{name}"),
            TokenKind::Int(v) => return write!(f, "{v}"),
            TokenKind::SignalArray => "S",
            TokenKind::Eof => "<eof>",
        };
        f.write_str(s)
    }
}
/// A lexical error: position plus a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    /// 1-based line.
    pub line: usize,
    /// 1-based column.
    pub col: usize,
    /// What went wrong.
    pub message: String,
}

/// The lexer: pulls tokens from a `&str`, one at a time.
pub struct Lexer<'a> {
    src: &'a str,
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    /// Creates a lexer over `src`.
    pub fn new(src: &'a str) -> Self {
        Self { src, chars: src.chars().collect(), pos: 0, line: 1, col: 1 }
    }

    /// The source this lexer reads (useful for diagnostics that quote a line).
    pub fn source(&self) -> &'a str {
        self.src
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn skip_trivia(&mut self) -> Result<(), LexError> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                }
                Some('(') if self.peek_at(1) == Some('*') => {
                    let (l, c) = (self.line, self.col);
                    self.bump();
                    self.bump();
                    loop {
                        match self.peek() {
                            None => {
                                return Err(LexError {
                                    line: l,
                                    col: c,
                                    message: "unterminated comment".to_string(),
                                });
                            }
                            Some('*') if self.peek_at(1) == Some(')') => {
                                self.bump();
                                self.bump();
                                break;
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                Some('/') if self.peek_at(1) == Some('/') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    /// Reads the next token, or a lexical error.
    pub fn next_token(&mut self) -> Result<Token, LexError> {
        self.skip_trivia()?;
        let (line, col) = (self.line, self.col);

        let Some(c) = self.peek() else {
            return Ok(Token { kind: TokenKind::Eof, line, col });
        };

        // Identifiers and keywords share a first character class.
        if c.is_ascii_alphabetic() || c == '_' {
            let mut s = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_alphanumeric() || c == '_' {
                    s.push(c);
                    self.bump();
                } else {
                    break;
                }
            }
            let kind = match s.as_str() {
                "if" => TokenKind::If,
                "then" => TokenKind::Then,
                "else" => TokenKind::Else,
                "end_if" => TokenKind::EndIf,
                "while" => TokenKind::While,
                "do" => TokenKind::Do,
                "end_while" => TokenKind::EndWhile,
                // `S` alone is the signal array; `S` followed by more name chars is a
                // plain identifier, which the parser rejects at a signal position.
                "S" => TokenKind::SignalArray,
                _ => TokenKind::Ident(s),
            };
            return Ok(Token { kind, line, col });
        }

        if c.is_ascii_digit() {
            let mut v: i64 = 0;
            let mut overflow = false;
            while let Some(d) = self.peek() {
                if let Some(n) = d.to_digit(10) {
                    match v.checked_mul(10).and_then(|x| x.checked_add(i64::from(n))) {
                        Some(nv) => v = nv,
                        None => overflow = true,
                    }
                    self.bump();
                } else {
                    break;
                }
            }
            if overflow {
                return Err(LexError {
                    line,
                    col,
                    message: "integer literal is too large for i64".to_string(),
                });
            }
            return Ok(Token { kind: TokenKind::Int(v), line, col });
        }

        // Two-character operators come before single-character ones.
        let two = |a: Option<char>, b: Option<char>| (a, b);
        let kind = match two(self.peek(), self.peek_at(1)) {
            (Some(':'), Some('=')) => {
                self.bump();
                self.bump();
                TokenKind::Assign
            }
            (Some('<'), Some('>')) => {
                self.bump();
                self.bump();
                TokenKind::Ne
            }
            (Some('<'), _) | (Some('>'), _) => {
                return Err(LexError {
                    line,
                    col,
                    message: "v1 compares only for equality; '>' and '<' need v2".to_string(),
                });
            }
            (Some(ch), _) => {
                self.bump();
                match ch {
                    '=' => TokenKind::Eq,
                    '+' => TokenKind::Plus,
                    '-' => TokenKind::Minus,
                    '*' => TokenKind::Star,
                    '/' => TokenKind::Slash,
                    '(' => TokenKind::LParen,
                    ')' => TokenKind::RParen,
                    '[' => TokenKind::LBracket,
                    ']' => TokenKind::RBracket,
                    ';' => TokenKind::Semi,
                    other => {
                        return Err(LexError {
                            line,
                            col,
                            message: format!("unexpected character '{other}'"),
                        });
                    }
                }
            }
            (None, _) => unreachable!("EOF handled above"),
        };
        Ok(Token { kind, line, col })
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token, LexError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.next_token() {
            Ok(t) if t.kind == TokenKind::Eof => None,
            other => Some(other),
        }
    }
}