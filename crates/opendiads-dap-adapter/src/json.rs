//! A small JSON reader/writer, sized to DAP rather than to the JSON standard.
//!
//! Supported: objects, arrays, strings (with `\"`, `\\`, `\/`, `\n`, `\t`, `\r`, `\b`,
//! `\f`, `\uXXXX`), integers, `true`, `false`, `null`. Rejected with a position: floats,
//! deep nesting beyond [`MAX_DEPTH`], trailing garbage.
//!
//! Floats are rejected on purpose. Every number DAP sends us in this subset is an integer
//! (line numbers, ids, pcs, signal values); accepting floats would mean choosing a
//! representation for values the adapter never needs, and C's `odi_i32` is the VM's only
//! numeric type.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The maximum nesting depth the reader accepts.
pub const MAX_DEPTH: usize = 32;

/// A JSON value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    /// `null`
    Null,
    /// `true` / `false`
    Bool(bool),
    /// An integer. Floats are rejected.
    Int(i64),
    /// A string.
    Str(String),
    /// An array.
    Arr(Vec<Json>),
    /// An object. `BTreeMap` keeps the output deterministic, which makes tests stable.
    Obj(BTreeMap<String, Json>),
}

impl Json {
    /// Reads a string field, if this is an object that has it.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m.get(key),
            _ => None,
        }
    }

    /// Reads a string field.
    pub fn str_field(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Reads an integer field.
    pub fn int_field(&self, key: &str) -> Option<i64> {
        match self.get(key)? {
            Json::Int(v) => Some(*v),
            _ => None,
        }
    }

    /// Reads an array field.
    pub fn arr_field(&self, key: &str) -> Option<&[Json]> {
        match self.get(key)? {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }

    /// A compact object builder, since every DAP response is one.
    pub fn obj(pairs: &[(&str, Json)]) -> Json {
        let mut m = BTreeMap::new();
        for (k, v) in pairs {
            m.insert((*k).to_string(), v.clone());
        }
        Json::Obj(m)
    }
}

/// A parse error with its byte offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    /// Byte offset into the input.
    pub at: usize,
    /// What went wrong.
    pub message: String,
}

impl std::fmt::Display for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "json at byte {}: {}", self.at, self.message)
    }
}

impl std::error::Error for JsonError {}

/// Parses one JSON value and rejects trailing content.
pub fn parse(text: &str) -> Result<Json, JsonError> {
    let mut p = P { b: text.as_bytes(), i: 0 };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i != p.b.len() {
        return Err(p.err("trailing content after the value"));
    }
    Ok(v)
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

impl P<'_> {
    fn err(&self, m: impl Into<String>) -> JsonError {
        JsonError { at: self.i, message: m.into() }
    }

    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, JsonError> {
        if depth > MAX_DEPTH {
            return Err(self.err(format!("nesting deeper than {MAX_DEPTH}")));
        }
        let Some(&c) = self.b.get(self.i) else {
            return Err(self.err("unexpected end of input"));
        };
        match c {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => self.lit("true", Json::Bool(true)),
            b'f' => self.lit("false", Json::Bool(false)),
            b'n' => self.lit("null", Json::Null),
            b'-' | b'0'..=b'9' => self.int(),
            other => Err(self.err(format!("unexpected character '{}'", other as char))),
        }
    }

    fn lit(&mut self, word: &str, v: Json) -> Result<Json, JsonError> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(v)
        } else {
            Err(self.err(format!("expected {word}")))
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.i += 1; // '{'
        let mut m = BTreeMap::new();
        self.ws();
        if self.b.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Ok(Json::Obj(m));
        }
        loop {
            self.ws();
            let k = self.string()?;
            self.ws();
            if self.b.get(self.i) != Some(&b':') {
                return Err(self.err("expected ':' after an object key"));
            }
            self.i += 1;
            self.ws();
            let v = self.value(depth + 1)?;
            m.insert(k, v);
            self.ws();
            match self.b.get(self.i) {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Obj(m));
                }
                _ => return Err(self.err("expected ',' or '}' in an object")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.i += 1; // '['
        let mut a = Vec::new();
        self.ws();
        if self.b.get(self.i) == Some(&b']') {
            self.i += 1;
            return Ok(Json::Arr(a));
        }
        loop {
            self.ws();
            a.push(self.value(depth + 1)?);
            self.ws();
            match self.b.get(self.i) {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::Arr(a));
                }
                _ => return Err(self.err("expected ',' or ']' in an array")),
            }
        }
    }

    fn string(&mut self) -> Result<String, JsonError> {
        if self.b.get(self.i) != Some(&b'"') {
            return Err(self.err("expected a string"));
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let Some(&c) = self.b.get(self.i) else {
                return Err(self.err("unterminated string"));
            };
            self.i += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(&e) = self.b.get(self.i) else {
                        return Err(self.err("unterminated escape"));
                    };
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let hex = self.hex4()?;
                            let ch = char::from_u32(hex)
                                .ok_or_else(|| self.err("invalid \\u escape"))?;
                            out.push(ch);
                        }
                        other => {
                            return Err(self.err(format!("bad escape '\\{}'", other as char)));
                        }
                    }
                }
                other if other < 0x20 => {
                    return Err(self.err("control character in a string"));
                }
                _ => {
                    // The input came from a &str, so multi-byte UTF-8 is already valid:
                    // pushing a single byte as a char would corrupt it. Re-slice instead.
                    self.i -= 1;
                    let start = self.i;
                    let s = std::str::from_utf8(&self.b[start..])
                        .map_err(|_| self.err("invalid UTF-8 in a string"))?;
                    let ch = s.chars().next().ok_or_else(|| self.err("empty string content"))?;
                    self.i += ch.len_utf8();
                    out.push(ch);
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let end = self.i + 4;
        if end > self.b.len() {
            return Err(self.err("short \\u escape"));
        }
        let s = std::str::from_utf8(&self.b[self.i..end])
            .map_err(|_| self.err("bad \\u escape"))?;
        let v = u32::from_str_radix(s, 16).map_err(|_| self.err("bad \\u escape"))?;
        self.i = end;
        Ok(v)
    }

    fn int(&mut self) -> Result<Json, JsonError> {
        let start = self.i;
        if self.b[self.i] == b'-' {
            self.i += 1;
        }
        let digits_start = self.i;
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        if self.i == digits_start {
            return Err(self.err("expected digits"));
        }
        // A '.' or 'e' means a float, which this codec refuses by design.
        if matches!(self.b.get(self.i), Some(b'.') | Some(b'e') | Some(b'E')) {
            return Err(self.err("floats are not accepted; DAP values here are integers"));
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).expect("ascii digits");
        let v: i64 = s.parse().map_err(|_| self.err("integer out of range"))?;
        Ok(Json::Int(v))
    }
}

/// Writes a value compactly. The output is deterministic (objects are sorted).
pub fn write(v: &Json) -> String {
    let mut s = String::new();
    w(v, &mut s);
    s
}

fn w(v: &Json, s: &mut String) {
    match v {
        Json::Null => s.push_str("null"),
        Json::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
        Json::Int(i) => {
            let _ = write!(s, "{i}");
        }
        Json::Str(t) => {
            s.push('"');
            for ch in t.chars() {
                match ch {
                    '"' => s.push_str("\\\""),
                    '\\' => s.push_str("\\\\"),
                    '\n' => s.push_str("\\n"),
                    '\r' => s.push_str("\\r"),
                    '\t' => s.push_str("\\t"),
                    c if (c as u32) < 0x20 => {
                        let _ = write!(s, "\\u{:04x}", c as u32);
                    }
                    c => s.push(c),
                }
            }
            s.push('"');
        }
        Json::Arr(a) => {
            s.push('[');
            for (i, e) in a.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                w(e, s);
            }
            s.push(']');
        }
        Json::Obj(m) => {
            s.push('{');
            for (i, (k, e)) in m.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                w(&Json::Str(k.clone()), s);
                s.push(':');
                w(e, s);
            }
            s.push('}');
        }
    }
}

/// Frames `body` as a DAP message.
pub fn frame(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
}

/// Reads one framed message from `raw`, returning the body and how many bytes it consumed.
pub fn unframe(raw: &str) -> Result<(String, usize), JsonError> {
    let Some(hdr_end) = raw.find("\r\n\r\n") else {
        return Err(JsonError { at: 0, message: "no header terminator".into() });
    };
    let header = &raw[..hdr_end];
    let mut len: Option<usize> = None;
    for line in header.split("\r\n") {
        if let Some(rest) = line.strip_prefix("Content-Length:") {
            len = rest.trim().parse().ok();
        }
    }
    let Some(n) = len else {
        return Err(JsonError { at: 0, message: "no Content-Length header".into() });
    };
    let body_start = hdr_end + 4;
    let body_end = body_start + n;
    if raw.len() < body_end {
        return Err(JsonError {
            at: raw.len(),
            message: format!("framed body is {n} bytes but only {} are available", raw.len() - body_start),
        });
    }
    Ok((raw[body_start..body_end].to_string(), body_end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_a_dap_message() {
        let text = r#"{"seq":1,"type":"request","command":"initialize","arguments":{"clientID":"theia","linesStartAt1":true}}"#;
        let v = parse(text).expect("parses");
        assert_eq!(v.str_field("command"), Some("initialize"));
        assert_eq!(v.int_field("seq"), Some(1));
        let args = v.get("arguments").expect("arguments");
        assert_eq!(args.str_field("clientID"), Some("theia"));
        // The writer sorts object keys, so a round trip is semantically identical but not
        // byte-identical to an input that was written in another order. Determinism is the
        // property that matters: two writes of the same value agree.
        let once = write(&v);
        assert_eq!(write(&parse(&once).expect("re-parses")), once);
    }

    #[test]
    fn rejects_floats_with_a_clear_reason() {
        let e = parse("1.5").expect_err("floats are not accepted");
        assert!(e.message.contains("floats"), "{e}");
    }

    #[test]
    fn rejects_deep_nesting() {
        let deep = "[".repeat(MAX_DEPTH + 2);
        let e = parse(&deep).expect_err("too deep");
        assert!(e.message.contains("nesting"), "{e}");
    }

    #[test]
    fn rejects_trailing_garbage() {
        assert!(parse("{} x").is_err());
    }

    #[test]
    fn escapes_survive_a_round_trip() {
        let v = Json::obj(&[("s", Json::Str("a\"b\\c\nd".into()))]);
        let out = write(&v);
        assert_eq!(parse(&out).expect("re-parses"), v);
    }

    #[test]
    fn frames_and_unframes() {
        let body = r#"{"type":"event"}"#;
        let f = frame(body);
        let (got, used) = unframe(&f).expect("unframe");
        assert_eq!(got, body);
        assert_eq!(used, f.len());
    }

    #[test]
    fn a_truncated_frame_is_an_error_not_a_partial_parse() {
        let f = frame(r#"{"a":1}"#);
        let cut = &f[..f.len() - 2];
        let e = unframe(cut).expect_err("truncated frame");
        assert!(e.message.contains("only"), "{e}");
    }
}