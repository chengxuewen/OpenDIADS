//! CSV export (D50 layer 2: interchange formats are an EXIT, never the runtime form).
//!
//! CSV exists because every tool in the world reads it, including a spreadsheet. The column
//! set is the record's own fields, plus a derived `t_kind` so a reader can filter without
//! knowing our enum values.
//!
//! Quoting follows RFC 4180: a field containing a comma, a quote, or a newline is enclosed in
//! quotes with internal quotes doubled. No field here can contain those today (kinds are
//! fixed names, payloads are integers), but the writer is correct anyway so a future field
//! cannot introduce a broken file.

use crate::{Kind, Record};

/// The header row. Kept stable so a spreadsheet template does not break.
pub const HEADER: &str = "seq,t_kind,a,b";

/// Writes records as RFC 4180 CSV, header row first.
pub fn write(records: &[Record]) -> String {
    let mut s = String::with_capacity(HEADER.len() + records.len() * 24);
    s.push_str(HEADER);
    s.push('\n');
    for r in records {
        s.push_str(&r.seq.to_string());
        s.push(',');
        s.push_str(&quote(r.kind.as_str()));
        s.push(',');
        s.push_str(&r.a.to_string());
        s.push(',');
        s.push_str(&r.b.to_string());
        s.push('\n');
    }
    s
}

/// Quotes a field when RFC 4180 requires it.
fn quote(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        let mut out = String::with_capacity(field.len() + 2);
        out.push('"');
        for c in field.chars() {
            if c == '"' {
                out.push('"');
            }
            out.push(c);
        }
        out.push('"');
        out
    } else {
        field.to_string()
    }
}

/// A CSV row parsed back: the kind name resolved, the payloads as integers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvRecord {
    /// Sequence number.
    pub seq: u32,
    /// The kind, resolved from its name; an unknown NAME is a parse error because a name is
    /// all the file carries (unlike the binary form, which carries the raw byte).
    pub kind: Kind,
    /// Payload a.
    pub a: u32,
    /// Payload b.
    pub b: u32,
}

/// Why a CSV row could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvError {
    /// 1-based line, with the header as line 1.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "csv line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for CsvError {}

/// Reads a CSV produced by [`write`] (header required, order-checked).
pub fn read(text: &str) -> Result<Vec<CsvRecord>, CsvError> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    let Some(header) = lines.next() else {
        return Err(CsvError { line: 1, message: "the file is empty".into() });
    };
    if header.trim() != HEADER {
        return Err(CsvError {
            line: 1,
            message: format!("header is {header:?}, expected {HEADER:?}"),
        });
    }
    for (i, line) in lines.enumerate() {
        let n = i + 2;
        if line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 4 {
            return Err(CsvError { line: n, message: format!("expected 4 fields, got {}", f.len()) });
        }
        let seq = f[0].trim().parse::<u32>().map_err(|_| CsvError {
            line: n,
            message: format!("seq {:?} is not an integer", f[0]),
        })?;
        let kind = match f[1].trim() {
            "pass-begin" => Kind::PassBegin,
            "pass-end" => Kind::PassEnd,
            "fault" => Kind::Fault,
            other => {
                return Err(CsvError { line: n, message: format!("unknown kind {other:?}") });
            }
        };
        let a = f[2].trim().parse::<u32>().map_err(|_| CsvError {
            line: n,
            message: format!("a {:?} is not an integer", f[2]),
        })?;
        let b = f[3].trim().parse::<u32>().map_err(|_| CsvError {
            line: n,
            message: format!("b {:?} is not an integer", f[3]),
        })?;
        out.push(CsvRecord { seq, kind, a, b });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_needing_quotes_is_quoted_and_doubled() {
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote("has,comma"), "\"has,comma\"");
        assert_eq!(quote("has\"quote"), "\"has\"\"quote\"");
    }
}