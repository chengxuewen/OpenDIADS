//! The `sim.yaml` reader (D65, D66).
//!
//! `sim.yaml` selects the plant models and fixes the virtual clock's step. It is its own file
//! because `project.yaml` describes the program and this describes the environment the program
//! is tested against (D66). The format is the same block-style subset `project.yaml` accepts:
//! `key: value`, one level of nesting, no lists, no flow style.
//!
//! Every error names the file as `sim.yaml` and the line it came from.

use std::collections::BTreeMap;
use std::path::Path;

use opendiads_sim::{Delay, OnOff, Plant, Tank};

/// The default pass period, in microseconds, when the file names none.
pub const DEFAULT_PASS_PERIOD_US: u32 = 1_000;

/// What a run simulates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimConf {
    /// How much one pass advances the virtual clock, microseconds.
    pub pass_period_us: u32,
    /// The plant, or none for a run with no plant.
    pub plant: Option<PlantConf>,
}

/// One built-in model and its parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantConf {
    /// A tank: inflow valve, outflow valve, level, and how far the level moves per pass.
    Tank {
        /// Signal that opens the inflow valve.
        fill: usize,
        /// Signal that opens the outflow valve.
        drain: usize,
        /// Signal the level is written to.
        level: usize,
        /// How much the level moves per pass.
        level_per_pass: i32,
    },
    /// A transport delay: input signal, output signal, and how many passes it holds.
    Delay {
        input: usize,
        output: usize,
        passes: usize,
    },
    /// A two-state device: command signal, state signal, switch-on and switch-off levels.
    OnOff {
        command: usize,
        state: usize,
        on_above: i32,
        off_below: i32,
    },
}

impl PlantConf {
    /// Builds the model this configuration describes.
    pub fn build(&self) -> Box<dyn Plant> {
        match self {
            PlantConf::Tank {
                fill,
                drain,
                level,
                level_per_pass,
            } => Box::new(Tank::new(*fill, *drain, *level, *level_per_pass)),
            PlantConf::Delay {
                input,
                output,
                passes,
            } => Box::new(Delay::new(*input, *output, *passes)),
            PlantConf::OnOff {
                command,
                state,
                on_above,
                off_below,
            } => Box::new(OnOff::new(*command, *state, *on_above, *off_below)),
        }
    }
}

/// Why `sim.yaml` was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimConfError {
    /// 1-based line, when known.
    pub line: Option<usize>,
    /// What is wrong, phrased so the fix is visible.
    pub message: String,
}

impl std::fmt::Display for SimConfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(l) => write!(f, "sim.yaml:{l}: {}", self.message),
            None => write!(f, "sim.yaml: {}", self.message),
        }
    }
}

impl std::error::Error for SimConfError {}

fn bad(line: Option<usize>, message: impl Into<String>) -> SimConfError {
    SimConfError {
        line,
        message: message.into(),
    }
}

/// A flattened view: `plant.fill` -> (value, line).
type Flat = BTreeMap<String, (String, usize)>;

/// Parses the block-style subset into `key` / `parent.child` pairs.
fn flatten(text: &str) -> Result<Flat, SimConfError> {
    let mut values = Flat::new();
    let mut parent: Option<String> = None;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let mut line = raw;
        if let Some(pos) = line.find(" #") {
            line = &line[..pos];
        }
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if line.contains('\t') {
            return Err(bad(
                Some(line_no),
                "tabs are not allowed in sim.yaml; use spaces",
            ));
        }
        let indent = line.len() - line.trim_start().len();
        let body = line.trim();

        for bad_start in ["- ", "?", "|", ">"] {
            if body.starts_with(bad_start) {
                return Err(bad(
                    Some(line_no),
                    format!(
                        "unsupported YAML construct '{bad_start}': sim.yaml accepts block mappings only"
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

        if rest.starts_with('{') || rest.starts_with('[') {
            return Err(bad(
                Some(line_no),
                "unsupported YAML construct: flow style; sim.yaml accepts block mappings only",
            ));
        }
        if rest.starts_with('&') || rest.starts_with('*') {
            return Err(bad(
                Some(line_no),
                "unsupported YAML construct: anchors/aliases; sim.yaml accepts plain scalars only",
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
    Ok(values)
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

/// Reads an integer value, naming the key and line when it is not one.
fn get_i64(flat: &Flat, key: &str) -> Result<Option<i64>, SimConfError> {
    let Some((raw, line)) = flat.get(key) else {
        return Ok(None);
    };
    raw.parse::<i64>().map(Some).map_err(|_| {
        bad(
            Some(*line),
            format!("'{key}' must be a whole number, found {raw:?}"),
        )
    })
}

/// Reads an integer value that must not be negative.
fn get_usize(flat: &Flat, key: &str, signal_count: usize) -> Result<Option<usize>, SimConfError> {
    let Some(v) = get_i64(flat, key)? else {
        return Ok(None);
    };
    let (_, line) = flat.get(key).expect("present");
    if v < 0 {
        return Err(bad(
            Some(*line),
            format!("'{key}' must not be negative, found {v}"),
        ));
    }
    Ok(Some(v as usize))
}

/// Reads a signal index, rejecting one past the array the host declared.
fn get_signal(flat: &Flat, key: &str, signal_count: usize) -> Result<Option<usize>, SimConfError> {
    let Some(idx) = get_usize(flat, key, signal_count)? else {
        return Ok(None);
    };
    if idx >= signal_count {
        let (_, line) = flat.get(key).expect("present");
        return Err(bad(
            Some(*line),
            format!("'{key}' is signal {idx}, but this run declares {signal_count} signals"),
        ));
    }
    Ok(Some(idx))
}

fn require<T>(v: Option<T>, key: &str) -> Result<T, SimConfError> {
    v.ok_or_else(|| bad(None, format!("missing required key '{key}'")))
}

/// Parses `sim.yaml` text against a declared signal count.
pub fn parse_sim_conf(text: &str, signal_count: usize) -> Result<SimConf, SimConfError> {
    let flat = flatten(text)?;

    for key in flat.keys() {
        let root = key.split('.').next().unwrap_or(key);
        if root != "pass_period_us" && root != "plant" {
            let (_, line) = flat.get(key).expect("present");
            return Err(bad(Some(*line), format!("unknown key '{key}'")));
        }
    }

    let pass_period_us = match get_i64(&flat, "pass_period_us")? {
        None => DEFAULT_PASS_PERIOD_US,
        Some(0) => {
            let (_, line) = flat.get("pass_period_us").expect("present");
            return Err(bad(
                Some(*line),
                "'pass_period_us' must be greater than zero",
            ));
        }
        Some(v) if v < 0 => {
            let (_, line) = flat.get("pass_period_us").expect("present");
            return Err(bad(
                Some(*line),
                format!("'pass_period_us' must not be negative, found {v}"),
            ));
        }
        Some(v) => v as u32,
    };

    let Some((model, model_line)) = flat.get("plant.model") else {
        if flat.keys().any(|k| k.starts_with("plant.")) {
            return Err(bad(None, "a 'plant' section needs a 'model' key"));
        }
        return Ok(SimConf {
            pass_period_us,
            plant: None,
        });
    };
    let model_line = *model_line;

    let plant = match model.as_str() {
        "tank" => PlantConf::Tank {
            fill: require(get_signal(&flat, "plant.fill", signal_count)?, "plant.fill")?,
            drain: require(
                get_signal(&flat, "plant.drain", signal_count)?,
                "plant.drain",
            )?,
            level: require(
                get_signal(&flat, "plant.level", signal_count)?,
                "plant.level",
            )?,
            level_per_pass: require(
                get_i64(&flat, "plant.level_per_pass")?,
                "plant.level_per_pass",
            )? as i32,
        },
        "delay" => PlantConf::Delay {
            input: require(
                get_signal(&flat, "plant.input", signal_count)?,
                "plant.input",
            )?,
            output: require(
                get_signal(&flat, "plant.output", signal_count)?,
                "plant.output",
            )?,
            passes: require(
                get_usize(&flat, "plant.passes", signal_count)?,
                "plant.passes",
            )?,
        },
        "onoff" => PlantConf::OnOff {
            command: require(
                get_signal(&flat, "plant.command", signal_count)?,
                "plant.command",
            )?,
            state: require(
                get_signal(&flat, "plant.state", signal_count)?,
                "plant.state",
            )?,
            on_above: require(get_i64(&flat, "plant.on_above")?, "plant.on_above")? as i32,
            off_below: require(get_i64(&flat, "plant.off_below")?, "plant.off_below")? as i32,
        },
        other => {
            return Err(bad(
                Some(model_line),
                format!("unknown model '{other}'; the built-in models are tank, delay and onoff"),
            ));
        }
    };

    // Each model accepts its own keys only, so a typo in one model's field is not silently read
    // as another's.
    let allowed: &[&str] = match model.as_str() {
        "tank" => &[
            "plant.fill",
            "plant.drain",
            "plant.level",
            "plant.level_per_pass",
        ],
        "delay" => &["plant.input", "plant.output", "plant.passes"],
        _ => &[
            "plant.command",
            "plant.state",
            "plant.on_above",
            "plant.off_below",
        ],
    };
    for key in flat.keys() {
        if key.starts_with("plant.") && key != "plant.model" && !allowed.contains(&key.as_str()) {
            let (_, line) = flat.get(key).expect("present");
            return Err(bad(
                Some(*line),
                format!("model '{model}' does not take '{key}'"),
            ));
        }
    }

    Ok(SimConf {
        pass_period_us,
        plant: Some(plant),
    })
}

/// Reads `sim.yaml` beside a project. `Ok(None)` when the file is absent.
pub fn load_sim_conf(path: &Path, signal_count: usize) -> Result<Option<SimConf>, SimConfError> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_sim_conf(&text, signal_count).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(bad(None, format!("cannot read the file: {e}"))),
    }
}
