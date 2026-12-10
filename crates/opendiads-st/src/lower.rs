//! ST -> bytecode lowering (D54 P1-5).
//!
//! The rules are normative in `docs/contracts/st-subset-v1.md` §3. This module implements
//! them; where code and page disagree, the page wins.
//!
//! One emission detail looks odd and is deliberate: constants hoist **after the first
//! statement**, not before it, because g001 puts `LOAD r0, 5` ahead of `LOAD r1, 1`. §3.5
//! states that as a rule, and this file follows it.

use opendiads_bytecode as bc;

use crate::ast::{BinOp, CmpOp, Designator, Expr, Program, Stmt};

/// A lowering failure: a construct the seven v1 opcodes cannot express.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerError {
    /// What could not be lowered, in words a user can act on.
    pub message: String,
}

impl std::fmt::Display for LowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LowerError {}

fn err<T>(message: impl Into<String>) -> Result<T, LowerError> {
    Err(LowerError { message: message.into() })
}

fn imm16(v: i64) -> Result<i16, LowerError> {
    i16::try_from(v).map_err(|_| LowerError { message: format!("literal {v} does not fit i16") })
}

/// A pre-encoding instruction. Jumps carry a label id, resolved once the layout is final.
#[derive(Debug, Clone, Copy)]
enum PIns {
    Load(u8, i16),
    Sig(u8, u8, u8),
    Ari(u8, u8, u8),
    Cmp(u8, i16),
    Jmp(usize),
    Jz(usize),
    Halt,
}

/// Holds the instruction stream and the label table.
struct Emitter {
    ins: Vec<PIns>,
    labels: Vec<Option<usize>>,
}

impl Emitter {
    fn new() -> Self {
        Self { ins: Vec::new(), labels: Vec::new() }
    }

    fn label(&mut self) -> usize {
        self.labels.push(None);
        self.labels.len() - 1
    }

    fn mark(&mut self, l: usize) {
        self.labels[l] = Some(self.ins.len());
    }

    fn push(&mut self, i: PIns) {
        self.ins.push(i);
    }

    /// Encodes to bytes, resolving labels to instruction indices.
    fn finish(self) -> Result<Vec<u8>, LowerError> {
        let mut out = Vec::with_capacity(self.ins.len() * bc::ODI_BC_INSN_LEN);
        for i in &self.ins {
            let mut w = [0u8; 4];
            match *i {
                PIns::Load(dst, imm) => {
                    w[0] = bc::ODI_BC_OP_LOAD;
                    w[1] = dst;
                    let b = (imm as u16).to_le_bytes();
                    w[2] = b[0];
                    w[3] = b[1];
                }
                PIns::Sig(dir, idx, reg) => {
                    w[0] = bc::ODI_BC_OP_SIG;
                    w[1] = dir;
                    w[2] = idx;
                    w[3] = reg;
                }
                PIns::Ari(ra, rb, sub) => {
                    w[0] = bc::ODI_BC_OP_ARI;
                    w[1] = ra;
                    w[2] = rb;
                    w[3] = sub;
                }
                PIns::Cmp(reg, imm) => {
                    w[0] = bc::ODI_BC_OP_CMP;
                    w[1] = reg;
                    let b = (imm as u16).to_le_bytes();
                    w[2] = b[0];
                    w[3] = b[1];
                }
                PIns::Jmp(l) | PIns::Jz(l) => {
                    let Some(target) = self.labels[l] else {
                        return err("internal: jump to an unmarked label");
                    };
                    if target > u16::MAX as usize {
                        return err("program too large: a jump target exceeds u16");
                    }
                    w[0] = if matches!(*i, PIns::Jmp(_)) {
                        bc::ODI_BC_OP_JMP
                    } else {
                        bc::ODI_BC_OP_JZ
                    };
                    w[1] = (target & 0xFF) as u8;
                    w[2] = ((target >> 8) & 0xFF) as u8;
                }
                PIns::Halt => {
                    w[0] = bc::ODI_BC_OP_HALT;
                }
            }
            out.extend_from_slice(&w);
        }
        Ok(out)
    }
}

/// The program-wide register assignment.
struct Regs {
    /// Variable name -> register, first appearance order from `r0` upward.
    vars: Vec<(String, u8)>,
    /// Constant value -> register, above the variables, first-use order.
    consts: Vec<(i16, u8)>,
}

impl Regs {
    fn var(&self, name: &str) -> Option<u8> {
        self.vars.iter().find(|(n, _)| n == name).map(|(_, r)| *r)
    }

    fn konst(&self, v: i16) -> Option<u8> {
        self.consts.iter().find(|(c, _)| *c == v).map(|(_, r)| *r)
    }

    /// The first register free of both variables and constants.
    fn scratch(&self) -> Result<u8, LowerError> {
        let n = self.vars.len() + self.consts.len();
        if n >= bc::ODI_BC_REG_COUNT {
            return err("too many variables and constants: 16 registers");
        }
        Ok(n as u8)
    }
}

fn walk_expr(vars: &mut Vec<String>, consts: &mut Vec<i16>, e: &Expr) {
    match e {
        Expr::Int(_) => {}
        Expr::Ref(Designator::Var(n)) => {
            if !vars.iter().any(|x| x == n) {
                vars.push(n.clone());
            }
        }
        Expr::Ref(Designator::Signal(_)) => {}
        Expr::Bin(_, l, r) => {
            walk_expr(vars, consts, l);
            walk_expr(vars, consts, r);
            // A constant matters only on the RIGHT of a binary op: that is where ARI needs
            // a register operand (LOAD and CMP take immediates).
            if let Expr::Int(v) = **r {
                if let Ok(v16) = i16::try_from(v) {
                    if !consts.contains(&v16) {
                        consts.push(v16);
                    }
                }
            }
        }
        Expr::Cmp(_, l, r) => {
            walk_expr(vars, consts, l);
            walk_expr(vars, consts, r);
        }
    }
}

fn walk_stmts(vars: &mut Vec<String>, consts: &mut Vec<i16>, stmts: &[Stmt]) {
    for s in stmts {
        match s {
            Stmt::Assign { target, value } => {
                if let Designator::Var(n) = target {
                    if !vars.iter().any(|x| x == n) {
                        vars.push(n.clone());
                    }
                }
                walk_expr(vars, consts, value);
            }
            Stmt::If { cond, then_body, else_body } => {
                walk_expr(vars, consts, cond);
                walk_stmts(vars, consts, then_body);
                walk_stmts(vars, consts, else_body);
            }
            Stmt::While { cond, body } => {
                walk_expr(vars, consts, cond);
                walk_stmts(vars, consts, body);
            }
            Stmt::Empty => {}
        }
    }
}

/// Walks the program once to fix the register assignment, refusing what cannot fit.
///
/// The check has to happen here, not in the emitter: a register index is a u8 in the
/// encoding, so `LOAD r16` would silently encode as a different instruction rather than
/// fail. 16 registers are the whole file (contract 4).
fn collect(program: &Program) -> Result<Regs, LowerError> {
    let mut vars: Vec<String> = Vec::new();
    let mut consts: Vec<i16> = Vec::new();
    walk_stmts(&mut vars, &mut consts, &program.statements);

    if vars.len() + consts.len() > bc::ODI_BC_REG_COUNT {
        return err(format!(
            "too many variables and constants: {} needed, 16 registers",
            vars.len() + consts.len()
        ));
    }

    let base = vars.len() as u8;
    Ok(Regs {
        vars: vars.into_iter().enumerate().map(|(i, n)| (n, i as u8)).collect(),
        consts: consts.into_iter().enumerate().map(|(i, v)| (v, base + i as u8)).collect(),
    })
}

/// Lowering context: the register table plus the emitter being filled.
struct L<'a> {
    r: &'a Regs,
    em: Emitter,
}

impl L<'_> {
    fn var(&self, name: &str) -> Result<u8, LowerError> {
        self.r.var(name).ok_or_else(|| LowerError { message: format!("unknown variable '{name}'") })
    }

    /// Lowers `e` into `dst`, the destination's own register.
    fn into(&mut self, dst: u8, e: &Expr) -> Result<(), LowerError> {
        match e {
            Expr::Int(v) => {
                let i = imm16(*v)?;
                self.em.push(PIns::Load(dst, i));
                Ok(())
            }
            Expr::Ref(Designator::Var(n)) => {
                let sr = self.var(n)?;
                if sr != dst {
                    // No MOV in v1: a move is LOAD dst,0 then ARI dst,sr,ADD.
                    self.em.push(PIns::Load(dst, 0));
                    self.em.push(PIns::Ari(dst, sr, bc::ODI_BC_ARI_ADD));
                }
                Ok(())
            }
            Expr::Ref(Designator::Signal(i)) => {
                self.em.push(PIns::Sig(0, (*i) as u8, dst));
                Ok(())
            }
            Expr::Bin(op, left, right) => self.bin_into(dst, *op, left, right),
            Expr::Cmp(..) => err("a comparison is a condition, not a value in v1"),
        }
    }

    /// `dst <- dst <op> right`, where `right` must be a hoisted literal.
    fn bin_into(&mut self, dst: u8, op: BinOp, left: &Expr, right: &Expr) -> Result<(), LowerError> {
        match left {
            Expr::Ref(Designator::Var(n)) => {
                let lr = self.var(n)?;
                if lr != dst {
                    self.em.push(PIns::Load(dst, 0));
                    self.em.push(PIns::Ari(dst, lr, bc::ODI_BC_ARI_ADD));
                }
            }
            Expr::Int(v) => {
                let i = imm16(*v)?;
                self.em.push(PIns::Load(dst, i));
            }
            other => return err(format!("v1 cannot lower this left operand: {other:?}")),
        }

        let Expr::Int(rv) = right else {
            return err("v1 lowers only a literal right operand (no register-to-register ARI)");
        };
        let rv16 = imm16(*rv)?;
        let Some(rk) = self.r.konst(rv16) else {
            return err(format!("constant {rv16} was not hoisted"));
        };
        let sub = match op {
            BinOp::Add => bc::ODI_BC_ARI_ADD,
            BinOp::Sub => bc::ODI_BC_ARI_SUB,
            BinOp::Mul => bc::ODI_BC_ARI_MUL,
            BinOp::Div => bc::ODI_BC_ARI_DIV,
        };
        self.em.push(PIns::Ari(dst, rk, sub));
        Ok(())
    }

    /// Emits `CMP` for a condition; returns whether Z is set when the condition HOLDS.
    fn cmp_cond(&mut self, c: &Expr) -> Result<bool, LowerError> {
        let Expr::Cmp(op, l, r) = c else {
            return err("v1 conditions must be an equality comparison (x = k or x <> k)");
        };
        let Expr::Ref(Designator::Var(n)) = l.as_ref() else {
            return err("v1 compares only a variable against a literal");
        };
        let lr = self.var(n)?;
        let Expr::Int(rv) = r.as_ref() else {
            return err("v1 compares only against a literal");
        };
        let i = imm16(*rv)?;
        self.em.push(PIns::Cmp(lr, i));
        Ok(*op == CmpOp::Eq)
    }

    fn stmt(&mut self, s: &Stmt) -> Result<(), LowerError> {
        match s {
            Stmt::Empty => Ok(()),
            Stmt::Assign { target, value } => self.assign(target, value),
            Stmt::If { cond, then_body, else_body } => self.if_stmt(cond, then_body, else_body),
            Stmt::While { cond, body } => self.while_loop(cond, body),
        }
    }

    fn assign(&mut self, target: &Designator, value: &Expr) -> Result<(), LowerError> {
        match target {
            Designator::Var(n) => {
                let dst = self.var(n)?;
                self.into(dst, value)
            }
            Designator::Signal(idx) => {
                if let Expr::Ref(Designator::Var(n)) = value {
                    let sr = self.var(n)?;
                    self.em.push(PIns::Sig(1, (*idx) as u8, sr));
                    return Ok(());
                }
                let dst = self.r.scratch()?;
                self.into(dst, value)?;
                self.em.push(PIns::Sig(1, (*idx) as u8, dst));
                Ok(())
            }
        }
    }

    fn if_stmt(&mut self, cond: &Expr, then_body: &[Stmt], else_body: &[Stmt]) -> Result<(), LowerError> {
        let z_holds = self.cmp_cond(cond)?;
        let l_after = self.em.label();

        if else_body.is_empty() {
            if z_holds {
                // `if x = k then A`: A runs when Z is SET, and JZ leaves when Z is set, so
                // the body needs JZ to jump INTO it and a JMP to leave. §3.4's extra jump.
                let l_body = self.em.label();
                self.em.push(PIns::Jz(l_body));
                self.em.push(PIns::Jmp(l_after));
                self.em.mark(l_body);
                for st in then_body {
                    self.stmt(st)?;
                }
                self.em.mark(l_after);
            } else {
                // `if x <> k then A`: JZ skips the body when the condition is false.
                self.em.push(PIns::Jz(l_after));
                for st in then_body {
                    self.stmt(st)?;
                }
                self.em.mark(l_after);
            }
        } else {
            let l_else = self.em.label();
            self.em.push(PIns::Jz(l_else));
            for st in then_body {
                self.stmt(st)?;
            }
            self.em.push(PIns::Jmp(l_after));
            self.em.mark(l_else);
            for st in else_body {
                self.stmt(st)?;
            }
            self.em.mark(l_after);
        }
        Ok(())
    }

    fn while_loop(&mut self, cond: &Expr, body: &[Stmt]) -> Result<(), LowerError> {
        // The CMP must BE the loop head, so the label is marked before emitting it: the
        // back jump lands on the comparison, not just after it.
        let l_test = self.em.label();
        let l_after = self.em.label();
        self.em.mark(l_test);
        let z_holds = self.cmp_cond(cond)?;
        if z_holds {
            return err("`while x = k` has no v1 shape: it needs JNZ and v1 has only JZ");
        }
        self.em.push(PIns::Jz(l_after));
        for st in body {
            self.stmt(st)?;
        }
        self.em.push(PIns::Jmp(l_test));
        self.em.mark(l_after);
        Ok(())
    }
}

/// Lowers a whole program to the code segment.
pub fn lower(program: &Program) -> Result<Vec<u8>, LowerError> {
    let regs = collect(program)?;
    let mut l = L { r: &regs, em: Emitter::new() };

    let mut hoisted = false;
    for s in &program.statements {
        l.stmt(s)?;
        // §3.5: constants hoist immediately AFTER the first statement, before any other.
        if !hoisted {
            for (v, r) in &regs.consts {
                l.em.push(PIns::Load(*r, *v));
            }
            hoisted = true;
        }
    }
    if !hoisted {
        for (v, r) in &regs.consts {
            l.em.push(PIns::Load(*r, *v));
        }
    }

    l.em.push(PIns::Halt);
    l.em.finish()
}

/// Lowers a program to the full image (12-byte header + code segment).
///
/// `odi_vm_load` consumes the image, so returning it avoids reassembling a header by hand.
pub fn lower_image(program: &Program) -> Result<Vec<u8>, LowerError> {
    let code = lower(program)?;
    let mut image = Vec::with_capacity(bc::ODI_BC_HDR_LEN + code.len());
    image.push(bc::ODI_BC_MAGIC0);
    image.push(bc::ODI_BC_MAGIC1);
    image.push(bc::ODI_BC_VERSION);
    image.push(0);
    image.extend_from_slice(&(code.len() as u32).to_le_bytes());
    image.extend_from_slice(&bc::fnv1a32(&code).to_le_bytes());
    image.extend_from_slice(&code);
    Ok(image)
}