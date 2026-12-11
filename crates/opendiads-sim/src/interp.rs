//! A pure-Rust reference interpreter over the bytecode contract (D56).
//!
//! This exists to be the SECOND implementation. The C89 core in `OpenDIADS-RTE` and this
//! interpreter read the same contract independently; if they ever disagree on the same
//! image, one of them has a defect and the divergence names which step.
//!
//! Deliberately unlike the C89 core in every respect that does not change semantics:
//!
//! - it allocates freely (the C core may not, D55's subset),
//! - it uses `Vec`/`Result`/iterators rather than fixed buffers and status codes,
//! - the dispatch is a `match` on decoded instructions, not a byte-switch.
//!
//! Those differences are the point: an implementation written as a transliteration of the
//! other would reproduce its bugs and prove nothing.
//!
//! ## What it must agree on
//!
//! Contract semantics only: the seven opcodes, the load rules, the pass boundary (D32), the
//! arithmetic rules (D26), and the zero flag. It does NOT reproduce D36's breakpoints or
//! D35's ring -- those are host-side concerns the C core exposes, and a reference
//! interpreter that copied them would be copying implementation, not contract.

use opendiads_bytecode::{
    ODI_BC_ARI_ADD, ODI_BC_ARI_DIV, ODI_BC_ARI_MUL, ODI_BC_ARI_SUB, ODI_BC_INSN_LEN,
    ODI_BC_OP_ARI, ODI_BC_OP_CMP, ODI_BC_OP_HALT, ODI_BC_OP_JMP, ODI_BC_OP_JZ, ODI_BC_OP_LOAD,
    ODI_BC_OP_SIG, ODI_BC_REG_COUNT,
};

/// Why an image was refused at load (contract §6's six rules, plus the header guards).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// Rule 1: `code_len` zero or not a multiple of 4.
    Len(u32),
    /// Rule 2: a register operand is 16 or more.
    Reg(u8),
    /// Rule 3: a SIG direction is not 0/1, or an index is past the array.
    Sig { dir: u8, index: u8 },
    /// Rule 4: a jump target is outside the code.
    Target(u16),
    /// Rule 5: an unknown opcode.
    Opcode(u8),
    /// Rule 6: the checksum does not match.
    Sum { declared: u32, computed: u32 },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Len(n) => write!(f, "rule 1: code_len {n} is not a non-zero multiple of 4"),
            LoadError::Reg(r) => write!(f, "rule 2: register operand {r} is not below 16"),
            LoadError::Sig { dir, index } => {
                write!(f, "rule 3: SIG dir {dir} / index {index} is invalid")
            }
            LoadError::Target(t) => write!(f, "rule 4: jump target {t} is outside the code"),
            LoadError::Opcode(op) => write!(f, "rule 5: opcode {op:#04x} is not in the v1 table"),
            LoadError::Sum { declared, computed } => write!(
                f,
                "rule 6: checksum {declared:#010x} does not match the computed {computed:#010x}"
            ),
        }
    }
}

impl std::error::Error for LoadError {}

/// A runtime fault (contract §6's 0xA1-0xA4 zone).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Division by zero (D26).
    DivZero,
    /// An opcode that passed the loader but is not executable. Should be unreachable.
    Unknown(u8),
    /// The step budget ran out before a halt. The C core calls this the watchdog.
    Watchdog,
}

/// A loaded program, decoded once into instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Insn {
    op: u8,
    a: u8,
    b: u8,
    c: u8,
}

/// The reference interpreter.
#[derive(Debug, Clone)]
pub struct Interp {
    code: Vec<Insn>,
    regs: [i32; ODI_BC_REG_COUNT],
    flags_zero: bool,
    pc: u16,
    halted: bool,
    err: Option<Fault>,
    signals: Vec<i32>,
}

impl Interp {
    /// Loads an image (header + code segment), applying contract §6's rules.
    ///
    /// `signal_count` is the host's declaration (D33): the image carries no signal table,
    /// so the array size is a parameter, exactly as on the C side.
    pub fn load(image: &[u8], signal_count: usize) -> Result<Self, LoadError> {
        // Header: magic, version, reserved, then the segment.
        if image.len() < 12 {
            return Err(LoadError::Len(image.len() as u32));
        }
        if image[0] != 0x4f || image[1] != 0x44 {
            return Err(LoadError::Opcode(image[0]));
        }
        // D57: consult the crate's declaration, not a literal. A second hard-coded 1 would
        // drift the moment the declaration is extended.
        if !opendiads_bytecode::SUPPORTED_IMAGE_VERSIONS.contains(&image[2]) {
            return Err(LoadError::Opcode(image[2]));
        }
        let code_len = u32::from_le_bytes([image[4], image[5], image[6], image[7]]);
        if code_len == 0 || code_len % ODI_BC_INSN_LEN as u32 != 0 {
            return Err(LoadError::Len(code_len));
        }
        let sum = u32::from_le_bytes([image[8], image[9], image[10], image[11]]);
        let seg = &image[12..];
        if seg.len() != code_len as usize {
            return Err(LoadError::Len(seg.len() as u32));
        }
        let computed = opendiads_bytecode::fnv1a32(seg);
        if computed != sum {
            return Err(LoadError::Sum { declared: sum, computed });
        }

        // Decode and validate every instruction (rules 2-5).
        let mut code = Vec::with_capacity(code_len as usize / ODI_BC_INSN_LEN);
        let count = code_len as usize / ODI_BC_INSN_LEN;
        for i in 0..count {
            let w = &seg[i * 4..i * 4 + 4];
            let ins = Insn { op: w[0], a: w[1], b: w[2], c: w[3] };
            match ins.op {
                ODI_BC_OP_LOAD | ODI_BC_OP_CMP => {
                    if ins.a >= ODI_BC_REG_COUNT as u8 {
                        return Err(LoadError::Reg(ins.a));
                    }
                }
                ODI_BC_OP_SIG => {
                    if ins.a > 1 {
                        return Err(LoadError::Sig { dir: ins.a, index: ins.b });
                    }
                    if ins.b as usize >= signal_count {
                        return Err(LoadError::Sig { dir: ins.a, index: ins.b });
                    }
                    if ins.c >= ODI_BC_REG_COUNT as u8 {
                        return Err(LoadError::Reg(ins.c));
                    }
                }
                ODI_BC_OP_ARI => {
                    if ins.a >= ODI_BC_REG_COUNT as u8 || ins.b >= ODI_BC_REG_COUNT as u8 {
                        return Err(LoadError::Reg(ins.a.max(ins.b)));
                    }
                    if ins.c > ODI_BC_ARI_DIV {
                        return Err(LoadError::Opcode(ins.op));
                    }
                }
                ODI_BC_OP_JMP | ODI_BC_OP_JZ => {
                    let target = u16::from_le_bytes([ins.a, ins.b]);
                    if target as usize >= count {
                        return Err(LoadError::Target(target));
                    }
                }
                ODI_BC_OP_HALT => {}
                other => return Err(LoadError::Opcode(other)),
            }
            code.push(ins);
        }

        Ok(Self {
            code,
            regs: [0; ODI_BC_REG_COUNT],
            flags_zero: false,
            pc: 0,
            halted: false,
            err: None,
            signals: vec![0; signal_count],
        })
    }

    /// Loads from `.hex` text, the path every golden takes.
    pub fn from_hex(text: &str, signal_count: usize) -> Result<Self, LoadError> {
        let bytes = opendiads_bytecode::decode_hex(text).map_err(|_| LoadError::Len(0))?;
        Self::load(&bytes, signal_count)
    }

    /// One instruction (contract §4: never recursive -- this is a loop body, called in turn).
    pub fn step(&mut self) -> Result<(), Fault> {
        if let Some(e) = self.err {
            return Err(e);
        }
        if self.halted {
            return Ok(());
        }
        let Some(ins) = self.code.get(self.pc as usize).copied() else {
            // pc left the code: the safety halt (contract §4).
            self.halted = true;
            return Ok(());
        };
        self.pc = self.pc.wrapping_add(1);

        match ins.op {
            ODI_BC_OP_LOAD => {
                // Sign-extended i16 immediate.
                let imm = i16::from_le_bytes([ins.b, ins.c]);
                self.regs[ins.a as usize] = i32::from(imm);
            }
            ODI_BC_OP_SIG => {
                if ins.a == 0 {
                    self.regs[ins.c as usize] = self.signals[ins.b as usize];
                } else {
                    self.signals[ins.b as usize] = self.regs[ins.c as usize];
                }
            }
            ODI_BC_OP_ARI => {
                let ra = ins.a as usize;
                let rb = ins.b as usize;
                // D26: wrap in two's complement, DIV truncates toward zero.
                self.regs[ra] = match ins.c {
                    ODI_BC_ARI_ADD => self.regs[ra].wrapping_add(self.regs[rb]),
                    ODI_BC_ARI_SUB => self.regs[ra].wrapping_sub(self.regs[rb]),
                    ODI_BC_ARI_MUL => self.regs[ra].wrapping_mul(self.regs[rb]),
                    ODI_BC_ARI_DIV => {
                        let d = self.regs[rb];
                        if d == 0 {
                            self.err = Some(Fault::DivZero);
                            self.halted = true;
                            return Err(Fault::DivZero);
                        }
                        // Rust's `/` already truncates toward zero and wraps on
                        // MIN/-1 (panics in debug) -- use the explicit wrapping form.
                        self.regs[ra].wrapping_div(d)
                    }
                    _ => {
                        self.err = Some(Fault::Unknown(ins.op));
                        self.halted = true;
                        return Err(Fault::Unknown(ins.op));
                    }
                };
            }
            ODI_BC_OP_CMP => {
                let imm = i16::from_le_bytes([ins.b, ins.c]);
                // CMP writes ONLY the zero flag (contract §5).
                self.flags_zero = self.regs[ins.a as usize] == i32::from(imm);
            }
            ODI_BC_OP_JMP => {
                self.pc = u16::from_le_bytes([ins.a, ins.b]);
            }
            ODI_BC_OP_JZ => {
                if self.flags_zero {
                    self.pc = u16::from_le_bytes([ins.a, ins.b]);
                }
            }
            ODI_BC_OP_HALT => {
                self.halted = true;
            }
            other => {
                self.err = Some(Fault::Unknown(other));
                self.halted = true;
                return Err(Fault::Unknown(other));
            }
        }
        Ok(())
    }

    /// Runs to halt, fault, or the step cap.
    pub fn run(&mut self, step_cap: usize) -> Result<(), Fault> {
        for _ in 0..step_cap {
            if self.halted {
                return Ok(());
            }
            self.step()?;
        }
        self.err = Some(Fault::Watchdog);
        Err(Fault::Watchdog)
    }

    /// Clears the armed fault and returns it, if any.
    ///
    /// A fault is a latch (D32): a faulted interpreter runs no further pass. A host that
    /// recovers must re-load the image, which is the cold-restart lifecycle action.
    fn take_latched_fault(&self) -> Option<Fault> {
        self.err
    }

    /// Starts a pass: the D32 boundary, and nothing else.
    ///
    /// Resets `pc`, the zero flag and the halt flag. Registers and the signal array persist
    /// across passes, and a latched fault blocks the boundary entirely. A host that drives
    /// passes itself (to act between them) must call this before each pass; a second [`run`]
    /// without it does nothing, because the halt flag is still set.
    ///
    /// [`run`]: Interp::run
    pub fn begin_pass(&mut self) {
        if self.take_latched_fault().is_some() {
            return;
        }
        self.pc = 0;
        self.flags_zero = false;
        self.halted = false;
    }

    /// Runs `passes` passes through the D32 boundary.
    pub fn run_passes(&mut self, passes: usize, step_cap: usize) -> Result<(), Fault> {
        for _ in 0..passes {
            if let Some(e) = self.take_latched_fault() {
                return Err(e);
            }
            self.begin_pass();
            self.run(step_cap)?;
        }
        Ok(())
    }

    /// The program counter.
    pub fn pc(&self) -> u16 {
        self.pc
    }
    /// Whether the program has halted.
    pub fn halted(&self) -> bool {
        self.halted
    }
    /// The zero flag.
    pub fn zero(&self) -> bool {
        self.flags_zero
    }
    /// The latched fault, if any.
    pub fn err(&self) -> Option<Fault> {
        self.err
    }
    /// A register value.
    pub fn reg(&self, i: usize) -> i32 {
        self.regs[i]
    }
    /// A signal value.
    pub fn signal(&self, i: usize) -> i32 {
        self.signals[i]
    }
    /// Writes a signal (the host's between-pass load, D28).
    pub fn set_signal(&mut self, i: usize, v: i32) {
        self.signals[i] = v;
    }
}