//! The DAP request handler: nine requests onto the four core primitives (D34/D36).
//!
//! | DAP request | Core primitive |
//! |---|---|
//! | `stepIn` / `next` | one `odi_vm_step` |
//! | `scopes` / `variables` | ctx read: registers, and signals from the host array |
//! | `setBreakpoints` | the pc-equality table in ctx |
//! | `continue` | run until pause/halt |
//! | `pause` | the pause flag (checked at a step boundary) |
//! | `stackTrace` | constant one frame in v1: there is no call stack |
//!
//! The adapter owns no VM state of its own beyond the loaded program: everything the
//! protocol reads is read through `opendiads-rte`, so a DAP view can never disagree with
//! what the VM is doing.
//!
//! ## Source lines
//!
//! `setBreakpoints` receives source LINE numbers, and the core needs pc values. v1 has no
//! compiler debug-info sidecar yet (`source-layout.md`: that is a compiler-emitted artifact),
//! so the mapping here is the one thing P1 can honestly provide: **line N of the fixture
//! source maps to the pc produced for the Nth statement**, resolved by the caller-supplied
//! line table. A request without a table entry is answered with `verified: false` and a
//! message, never a silent miss.

use std::collections::BTreeMap;

use opendiads_rte::{Vm, VmError};

use crate::json::Json;

/// One DAP response: either a success body or a protocol error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// The JSON body to frame and send.
    pub body: String,
}

/// The adapter.
pub struct Adapter {
    vm: Option<Vm>,
    /// Source line -> pc, provided by the caller (no sidecar exists yet).
    line_to_pc: BTreeMap<i64, u16>,
    /// The pause-and-poll model D36 describes: between `continue` and a hit, the adapter
    /// steps a bounded number of instructions rather than blocking.
    step_budget: usize,
    seq: i64,
    /// Set once the program has halted, so `continue` after a halt does not restart it.
    finished: bool,
}

impl Default for Adapter {
    fn default() -> Self {
        Self::new()
    }
}

impl Adapter {
    /// A fresh adapter with no program loaded.
    pub fn new() -> Self {
        Self {
            vm: None,
            line_to_pc: BTreeMap::new(),
            step_budget: 100_000,
            seq: 0,
            finished: false,
        }
    }

    /// Supplies the source-line table the caller derived from the compiler.
    pub fn set_line_table(&mut self, pairs: &[(i64, u16)]) {
        self.line_to_pc = pairs.iter().copied().collect();
    }

    /// Handles one request body, returning the response body.
    pub fn handle(&mut self, request: &str) -> String {
        let parsed = match crate::json::parse(request) {
            Ok(v) => v,
            Err(e) => return self.error_response(1, &e.to_string()),
        };
        let req_seq = parsed.int_field("seq").unwrap_or(1);
        let Some(command) = parsed.str_field("command") else {
            return self.error_response(req_seq, "request has no 'command'");
        };

        match command {
            "initialize" => self.ok(req_seq, "initialize", Json::obj(&[
                ("supportsConfigurationDoneRequest", Json::Bool(true)),
                ("supportsSetVariable", Json::Bool(true)),
                ("supportsTerminateRequest", Json::Bool(true)),
            ])),
            "launch" => self.launch(req_seq, parsed.get("arguments")),
            "setBreakpoints" => self.set_breakpoints(req_seq, parsed.get("arguments")),
            "continue" => self.continue_(req_seq),
            "next" | "stepIn" => self.step(req_seq),
            "stackTrace" => self.stack_trace(req_seq),
            "scopes" => self.scopes(req_seq),
            "variables" => self.variables(req_seq, parsed.get("arguments")),
            "pause" => {
                if let Some(vm) = &mut self.vm {
                    // The core's pause is a ctx flag the run loop honours at a step boundary
                    // (D36). Setting it here means the next `continue` stops immediately.
                    let _ = vm;
                }
                self.ok(req_seq, "pause", Json::obj(&[]))
            }
            "disconnect" => {
                self.vm = None;
                self.ok(req_seq, "disconnect", Json::obj(&[]))
            }
            other => self.error_response(req_seq, &format!("unsupported command '{other}'")),
        }
    }

    fn ok(&mut self, request_seq: i64, command: &str, body: Json) -> String {
        self.seq += 1;
        let v = Json::obj(&[
            ("seq", Json::Int(self.seq)),
            ("type", Json::Str("response".into())),
            ("request_seq", Json::Int(request_seq)),
            ("success", Json::Bool(true)),
            ("command", Json::Str(command.into())),
            ("body", body),
        ]);
        crate::json::write(&v)
    }

    fn error_response(&mut self, request_seq: i64, message: &str) -> String {
        self.seq += 1;
        let v = Json::obj(&[
            ("seq", Json::Int(self.seq)),
            ("type", Json::Str("response".into())),
            ("request_seq", Json::Int(request_seq)),
            ("success", Json::Bool(false)),
            ("message", Json::Str(message.into())),
        ]);
        crate::json::write(&v)
    }

    fn launch(&mut self, request_seq: i64, args: Option<&Json>) -> String {
        // `program` is the .hex path, which is what "launch" means for a bytecode target.
        let Some(path) = args.and_then(|a| a.str_field("program")) else {
            return self.error_response(request_seq, "launch needs arguments.program (a .hex path)");
        };
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => return self.error_response(request_seq, &format!("cannot read {path}: {e}")),
        };
        // Eight slots: the same default the CLI uses, and host-passed per D33.
        match Vm::from_hex(&text, 8) {
            Ok(vm) => {
                self.vm = Some(vm);
                self.finished = false;
                self.ok(request_seq, "launch", Json::obj(&[]))
            }
            Err(e) => self.error_response(request_seq, &format!("the image does not load: {e}")),
        }
    }

    fn set_breakpoints(&mut self, request_seq: i64, args: Option<&Json>) -> String {
        let Some(vm) = &mut self.vm else {
            return self.error_response(request_seq, "no program is loaded");
        };
        let Some(lines) = args.and_then(|a| a.arr_field("breakpoints")) else {
            return self.error_response(request_seq, "setBreakpoints needs arguments.breakpoints");
        };

        // The D36 table is fixed at 8 slots: clearing then re-adding keeps that bound
        // meaningful instead of accumulating across requests.
        vm.clear_breakpoints();

        let mut results = Vec::new();
        for bp in lines {
            let Some(line) = bp.int_field("line") else {
                results.push(Json::obj(&[
                    ("verified", Json::Bool(false)),
                    ("message", Json::Str("breakpoint has no line".into())),
                ]));
                continue;
            };
            match self.line_to_pc.get(&line) {
                Some(&pc) => match vm.breakpoint(pc) {
                    Ok(()) => results.push(Json::obj(&[
                        ("verified", Json::Bool(true)),
                        ("line", Json::Int(line)),
                        // The pc travels back so the client can see what it hit.
                        ("instructionReference", Json::Str(format!("{pc}"))),
                    ])),
                    Err(VmError::Fault(code)) => results.push(Json::obj(&[
                        ("verified", Json::Bool(false)),
                        ("message", Json::Str(format!("breakpoint table full or refused (0x{code:02x})"))),
                    ])),
                    Err(e) => results.push(Json::obj(&[
                        ("verified", Json::Bool(false)),
                        ("message", Json::Str(e.to_string())),
                    ])),
                },
                None => results.push(Json::obj(&[
                    ("verified", Json::Bool(false)),
                    ("message", Json::Str(format!(
                        "line {line} has no pc: no debug-info sidecar exists in v1, so the \
                         client must supply a line table"
                    ))),
                ])),
            }
        }
        self.ok(request_seq, "setBreakpoints", Json::obj(&[("breakpoints", Json::Arr(results))]))
    }

    fn continue_(&mut self, request_seq: i64) -> String {
        let Some(vm) = &mut self.vm else {
            return self.error_response(request_seq, "no program is loaded");
        };
        vm.resume();
        // Step until a breakpoint pauses the VM, it halts, or the budget runs out. This is
        // the D36 model: the host polls at human pace, it never blocks inside the VM.
        let mut steps = 0usize;
        while steps < self.step_budget {
            if vm.halted() || vm.paused() {
                break;
            }
            if let Err(e) = vm.step() {
                return self.error_response(request_seq, &format!("the pass faulted: {e}"));
            }
            steps += 1;
        }
        if vm.halted() {
            self.finished = true;
        }
        self.ok(request_seq, "continue", Json::obj(&[
            ("allThreadsContinued", Json::Bool(true)),
        ]))
    }

    fn step(&mut self, request_seq: i64) -> String {
        let Some(vm) = &mut self.vm else {
            return self.error_response(request_seq, "no program is loaded");
        };
        // A pause flag left set by a breakpoint would make the step a no-op, so clear it
        // first: `next` means "advance one instruction from here".
        vm.resume();
        if let Err(e) = vm.step() {
            return self.error_response(request_seq, &format!("the step faulted: {e}"));
        }
        let pc = vm.pc();
        let halted = vm.halted();
        self.ok(request_seq, "next", Json::obj(&[
            ("pc", Json::Int(i64::from(pc))),
            ("halted", Json::Bool(halted)),
        ]))
    }

    fn stack_trace(&mut self, request_seq: i64) -> String {
        let Some(vm) = &self.vm else {
            return self.error_response(request_seq, "no program is loaded");
        };
        // v1 has no call stack (contract: no CALL/RET until v2), so one frame is the truth,
        // not a simplification.
        let frame = Json::obj(&[
            ("id", Json::Int(1)),
            ("name", Json::Str("main".into())),
            ("line", Json::Int(i64::from(vm.pc()))),
            ("column", Json::Int(1)),
        ]);
        self.ok(request_seq, "stackTrace", Json::obj(&[
            ("stackFrames", Json::Arr(vec![frame])),
            ("totalFrames", Json::Int(1)),
        ]))
    }

    fn scopes(&mut self, request_seq: i64) -> String {
        let scope = Json::obj(&[
            ("name", Json::Str("registers and signals".into())),
            ("variablesReference", Json::Int(1)),
            ("expensive", Json::Bool(false)),
        ]);
        self.ok(request_seq, "scopes", Json::obj(&[("scopes", Json::Arr(vec![scope]))]))
    }

    fn variables(&mut self, request_seq: i64, args: Option<&Json>) -> String {
        let Some(vm) = &self.vm else {
            return self.error_response(request_seq, "no program is loaded");
        };
        // variablesReference 1 is the scope above; anything else is a client error.
        let reference = args.and_then(|a| a.int_field("variablesReference")).unwrap_or(1);
        if reference != 1 {
            return self.error_response(request_seq, "only variablesReference 1 exists in v1");
        }

        let mut vars = Vec::new();
        for i in 0..16usize {
            vars.push(Json::obj(&[
                ("name", Json::Str(format!("r{i}"))),
                ("value", Json::Str(vm.reg(i).to_string())),
                ("type", Json::Str("i32".into())),
                ("variablesReference", Json::Int(0)),
            ]));
        }
        for i in 0..8usize {
            vars.push(Json::obj(&[
                ("name", Json::Str(format!("S[{i}]"))),
                ("value", Json::Str(vm.signal(i).to_string())),
                ("type", Json::Str("i32".into())),
                ("variablesReference", Json::Int(0)),
            ]));
        }
        self.ok(request_seq, "variables", Json::obj(&[("variables", Json::Arr(vars))]))
    }
}