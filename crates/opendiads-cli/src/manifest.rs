//! `project.yaml` parsing and the five validation rules (D31 + `docs/contracts/project-yaml-v1.md`).
//!
//! The parser is hand-written for one reason: the schema is five fields in a fixed shape,
//! and a YAML dependency would be a much larger surface than the problem. The subset
//! accepted here is block-style mappings, scalar values, and comments -- which is exactly
//! what §5 of the page shows and nothing else. A file using anchors, flow style, or
//! multi-document syntax is rejected with "unsupported YAML construct" rather than
//! half-parsed.

use std::collections::BTreeMap;
use std::path::Path;

/// A parsed manifest, already validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The IEC identifier.
    pub name: String,
    /// The semver triple, as written.
    pub version: String,
    /// The toolchain requirement, as written.
    pub opendiads_version: String,
    /// The one runtime id.
    pub runtime: String,
    /// The four path keys.
    pub paths: Paths,
}

/// The four directories every manifest declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// `.st` programs.
    pub src: String,
    /// Files pulled in by the `includes` hook.
    pub include: String,
    /// Build output.
    pub build: String,
    /// Test fixtures.
    pub tests: String,
}

/// A validation failure, carrying the field it concerns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    /// Where in the file (1-based line), when known.
    pub line: Option<usize>,
    /// What is wrong, phrased so the fix is visible.
    pub message: String,
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(l) => write!(f, "project.yaml:{l}: {}", self.message),
            None => write!(f, "project.yaml: {}", self.message),
        }
    }
}

impl std::error::Error for ManifestError {}

fn bad(line: Option<usize>, message: impl Into<String>) -> ManifestError {
    ManifestError {
        line,
        message: message.into(),
    }
}

/// The one runtime id v1 has (D31: "exactly one"; the page names it).
pub const RUNTIME_V1: &str = "opendiads-vm";

/// The four required path keys.
pub const PATH_KEYS: [&str; 4] = ["src", "include", "build", "tests"];

/// A flattened view of the YAML: `a.b` -> value, plus the line each came from.
struct Flat {
    values: BTreeMap<String, (String, usize)>,
}

impl Flat {
    fn get(&self, key: &str) -> Option<&(String, usize)> {
        self.values.get(key)
    }
}

/// Parses the block-style subset: `key: value` and one level of `parent:` nesting.
fn flatten(text: &str) -> Result<Flat, ManifestError> {
    let mut values = BTreeMap::new();
    let mut parent: Option<String> = None;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        // Strip comments, but only when the `#` starts a word: `#` inside a value is data.
        let mut line = raw;
        if let Some(pos) = line.find(" #") {
            line = &line[..pos];
        }
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if line.contains('\t') {
            return Err(bad(
                Some(line_no),
                "tabs are not allowed in project.yaml; use spaces",
            ));
        }
        let body = line.trim();

        // Unsupported constructs are named rather than half-parsed.
        for bad_start in ["- ", "?", "|", ">"] {
            if body.starts_with(bad_start) {
                return Err(bad(
                    Some(line_no),
                    format!(
                        "unsupported YAML construct '{bad_start}': v1 accepts block mappings only"
                    ),
                ));
            }
        }

        let Some(colon) = body.find(':') else {
            return Err(bad(
                Some(line_no),
                format!("expected 'key: value', found {body:?}"),
            ));
        };
        let key = body[..colon].trim().to_string();
        let rest = body[colon + 1..].trim();

        // Flow-style collections are not the accepted subset. They can appear on the VALUE
        // side (`src: {a: b}`), where the line-start check above never sees them, so the
        // value side is checked here.
        if rest.starts_with('{') || rest.starts_with('[') {
            return Err(bad(
                Some(line_no),
                "unsupported YAML construct: flow style; v1 accepts block mappings only",
            ));
        }
        // Anchors and aliases are data references, which a five-field manifest never needs.
        if rest.starts_with('&') || rest.starts_with('*') {
            return Err(bad(
                Some(line_no),
                "unsupported YAML construct: anchors/aliases; v1 accepts plain scalars only",
            ));
        }

        if indent == 0 {
            if rest.is_empty() {
                parent = Some(key);
                continue;
            }
            parent = None;
            values.insert(key, (unquote(rest), line_no));
        } else {
            let Some(p) = &parent else {
                return Err(bad(
                    Some(line_no),
                    format!("'{key}' is indented but no parent key precedes it"),
                ));
            };
            values.insert(format!("{p}.{key}"), (unquote(rest), line_no));
        }
    }
    Ok(Flat { values })
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        return t[1..t.len() - 1].to_string();
    }
    t.to_string()
}

/// The five rules, in the order the page lists them.
fn validate(flat: &Flat) -> Result<Project, ManifestError> {
    // Rule 1: presence.
    for key in ["name", "version", "opendiads_version", "target.runtime"] {
        if flat.get(key).is_none() {
            return Err(bad(None, format!("missing field '{key}'")));
        }
    }
    for key in PATH_KEYS {
        if flat.get(&format!("paths.{key}")).is_none() {
            return Err(bad(None, format!("missing field 'paths.{key}'")));
        }
    }

    let (name, _) = flat.get("name").expect("checked");
    // Rule 2: IEC identifier.
    if !is_iec_ident(name) {
        return Err(bad(None, format!("name {name:?} is not an IEC identifier")));
    }

    let (version, vline) = flat.get("version").expect("checked");
    // Rule 3: semver triple.
    if !is_semver_triple(version) {
        return Err(bad(
            Some(*vline),
            format!("version {version:?} is not MAJOR.MINOR.PATCH"),
        ));
    }

    let (runtime, rline) = flat.get("target.runtime").expect("checked");
    // Rule 4: the one runtime id.
    if runtime != RUNTIME_V1 {
        return Err(bad(
            Some(*rline),
            format!("target.runtime is {runtime:?} but v1 has exactly one: {RUNTIME_V1}"),
        ));
    }

    // Rule 5: path keys are relative.
    let mut paths = BTreeMap::new();
    for key in PATH_KEYS {
        let full = format!("paths.{key}");
        let (val, line) = flat.get(&full).expect("checked");
        if Path::new(val).is_absolute() {
            return Err(bad(
                Some(*line),
                format!("{full} is absolute; v1 requires a relative path"),
            ));
        }
        if val.split('/').any(|seg| seg == "..") {
            return Err(bad(
                Some(*line),
                format!("{full} escapes the project with '..'"),
            ));
        }
        if val.is_empty() {
            return Err(bad(Some(*line), format!("{full} is empty")));
        }
        paths.insert(key, val.clone());
    }

    let (req, _) = flat.get("opendiads_version").expect("checked");
    if !is_semver_req(req) {
        return Err(bad(
            None,
            format!("opendiads_version {req:?} is not a version requirement"),
        ));
    }

    // Any other key under `target` is a value error: D31 ruled no platform field exists.
    for key in flat.values.keys() {
        if let Some(rest) = key.strip_prefix("target.")
            && rest != "runtime"
        {
            return Err(bad(
                None,
                format!("target.{rest} is not a v1 field; v1 has no platform dimension (D31)"),
            ));
        }
    }

    Ok(Project {
        name: name.clone(),
        version: version.clone(),
        opendiads_version: req.clone(),
        runtime: runtime.clone(),
        paths: Paths {
            src: paths["src"].clone(),
            include: paths["include"].clone(),
            build: paths["build"].clone(),
            tests: paths["tests"].clone(),
        },
    })
}

fn is_iec_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_semver_triple(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn is_semver_req(s: &str) -> bool {
    let core = s.strip_prefix(">=").unwrap_or(s);
    is_semver_triple(core)
}

/// Reads and validates `path`, returning the manifest or the first error.
pub fn load(path: &Path) -> Result<Project, ManifestError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| bad(None, format!("cannot read {}: {e}", path.display())))?;
    parse(&text)
}

/// Validates `text` as a manifest.
pub fn parse(text: &str) -> Result<Project, ManifestError> {
    let flat = flatten(text)?;
    validate(&flat)
}
