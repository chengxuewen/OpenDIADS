//! Safe Rust wrapper over the C89 core (T-2 layer 3, D54 P1-3).
//!
//! This is the layer application code touches: no raw pointers, no unsafe blocks in the
//! caller, and a `Vm` that owns the register file so the D23 pointer-not-inline rule is
//! enforced by construction rather than remembered.
//!
//! The two ABI hazards the panel flagged are handled here explicitly:
//!
//! 1. **The register file must outlive the ctx** (D23). `Vm` owns a boxed 16-entry array
//!    and hands the ctx a pointer into it; the ctx never owns memory, so a `Vm` that moves
//!    keeps the pointer valid because the array lives on the heap.
//! 2. **`ctx->pc` is an offset read** (D38). [`Vm::pc`] reads the field through the struct,
//!    which is only correct if the layout is frozen -- that is asserted in
//!    `opendiads-rte-sys`'s `abi_frozen` test, so this layer trusts it and says so.

use opendiads_bytecode::{HexError, Image};
use opendiads_rte_sys as ffi;

/// D47's success code.
pub const OK: u8 = ffi::ODI_BC_OK as u8;

/// Errors a [`Vm`] can report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    /// The image failed to decode or failed a load rule; the u8 is the D47 code.
    Load(u8),
    /// A pass faulted at run time; the u8 is the D47 code.
    Fault(u8),
    /// The caller's signal array was too small for an index the image uses.
    SignalOutOfRange { index: u8, count: usize },
}

impl std::fmt::Display for VmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VmError::Load(code) => write!(f, "load rejected with D47 code {code:#04x}"),
            VmError::Fault(code) => write!(f, "pass faulted with D47 code {code:#04x}"),
            VmError::SignalOutOfRange { index, count } => {
                write!(f, "signal index {index} is outside the {count}-slot array")
            }
        }
    }
}

impl std::error::Error for VmError {}

impl From<HexError> for VmError {
    fn from(e: HexError) -> Self {
        // A decode failure is a load failure: the image never reached the loader. The
        // detailed reason is printed so a broken golden is obvious; the D47 code is what
        // the API carries, because there is no per-decode-code zone in the contract.
        eprintln!("image decode failed: {e}");
        VmError::Load(ffi::ODI_BC_ERR_LOAD_LEN as u8)
    }
}

/// A loaded VM: owns the register file and the signal array it was loaded against.
///
/// The signal array is owned here for the tests' convenience; a real host may prefer to
/// hand in a borrowed slice (D24 personas differ). Keeping ownership in this first version
/// makes the pointer lifetime trivially sound, which is the property that matters now.
pub struct Vm {
    ctx: ffi::odi_vm_ctx,
    regs: Box<[i32; ffi::ODI_BC_REG_COUNT as usize]>,
    signals: Box<[ffi::odi_signal]>,
    /// The image bytes the ctx points into. `odi_vm_load` stores a pointer to the CODE
    /// SEGMENT inside this buffer, so dropping it would leave `ctx.code` dangling -- the
    /// reason this field exists at all. Measured: without it, the first `step` on any
    /// image faults with `ODI_BC_ERR_OP_UNKNOWN` because it reads freed memory.
    ///
    /// It is never read after construction: its ONLY job is ownership. The underscore
    /// keeps clippy from calling it dead while the doc keeps the reason visible.
    _image: Box<[u8]>,
}

impl std::fmt::Debug for Vm {
    // Pointers are noise in a debug line; the observable state is what a failure needs.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vm")
            .field("pc", &self.ctx.pc)
            .field("halted", &self.ctx.halted)
            .field("err", &self.ctx.err)
            .field("flags", &self.ctx.flags)
            .field("paused", &self.ctx.pause)
            .field("signals", &self.signals)
            .finish()
    }
}

// SAFETY: the ctx holds raw pointers into `regs` and `signals`, both owned by this struct
// and never moved after construction (Box contents are stable). No aliasing is exposed
// across threads by the safe API; callers would need `&mut self` to step.
unsafe impl Send for Vm {}

impl Vm {
    /// Loads a decoded image against a signal array of `signal_count` slots, all zero.
    ///
    /// `signal_count` is host-passed (D33): the image carries no signal table, so the host
    /// declares the size. This wrapper allocates that many slots and keeps them.
    pub fn load(image: &Image, signal_count: usize) -> Result<Self, VmError> {
        let mut regs = Box::new([0i32; ffi::ODI_BC_REG_COUNT as usize]);
        let mut signals = vec![0 as ffi::odi_signal; signal_count].into_boxed_slice();

        // SAFETY: zeroed ctx is a valid starting point; the loader arms every field it owns.
        let mut ctx: ffi::odi_vm_ctx = unsafe { std::mem::zeroed() };
        ctx.reg = regs.as_mut_ptr();

        // Own the bytes BEFORE loading: the loader keeps a pointer into this buffer.
        let image_bytes: Box<[u8]> = image.image.clone().into_boxed_slice();
        let rc = unsafe {
            ffi::odi_vm_load(
                &mut ctx,
                image_bytes.as_ptr(),
                image_bytes.len() as u32,
                signals.as_mut_ptr(),
                signal_count as u32,
            )
        };
        if rc != OK {
            return Err(VmError::Load(rc));
        }
        Ok(Self { ctx, regs, signals, _image: image_bytes })
    }

    /// Loads straight from `.hex` text, the path every golden test takes.
    pub fn from_hex(text: &str, signal_count: usize) -> Result<Self, VmError> {
        let image = opendiads_bytecode::parse_image(text)?;
        Self::load(&image, signal_count)
    }

    /// Executes one instruction. Returns the fault code if the pass faults.
    pub fn step(&mut self) -> Result<(), VmError> {
        let rc = unsafe { ffi::odi_vm_step(&mut self.ctx) };
        if rc != OK {
            return Err(VmError::Fault(rc));
        }
        Ok(())
    }

    /// Runs to halt or fault, with a step cap so a buggy image cannot hang the test.
    pub fn run(&mut self, step_cap: usize) -> Result<(), VmError> {
        for _ in 0..step_cap {
            if self.halted() {
                return Ok(());
            }
            self.step()?;
        }
        Err(VmError::Fault(ffi::ODI_BC_ERR_WATCHDOG as u8))
    }

    /// Runs exactly `passes` passes through the D32 boundary (pc/Z/halted reset each time).
    pub fn run_passes(&mut self, passes: usize, step_cap: usize) -> Result<(), VmError> {
        for _ in 0..passes {
            unsafe { ffi::odi_sched_pass_begin(&mut self.ctx) };
            self.run(step_cap)?;
        }
        Ok(())
    }

    /// The program counter, read through the frozen layout (D38's offset read).
    pub fn pc(&self) -> u16 {
        self.ctx.pc
    }

    /// Whether the program has halted.
    pub fn halted(&self) -> bool {
        self.ctx.halted != 0
    }

    /// The latched error code, if any.
    pub fn err(&self) -> u8 {
        self.ctx.err
    }

    /// Whether the zero flag is set (written by `CMP` only).
    pub fn zero(&self) -> bool {
        self.ctx.flags & (ffi::ODI_BC_FLAG_Z as u8) != 0
    }

    /// Reads a register. The file is caller-owned (D23) and this reads the owned copy.
    pub fn reg(&self, index: usize) -> i32 {
        self.regs[index]
    }

    /// Reads a signal slot.
    pub fn signal(&self, index: usize) -> i32 {
        self.signals[index]
    }

    /// Writes a signal slot -- the host's between-pass load step (D28).
    pub fn set_signal(&mut self, index: usize, value: i32) {
        self.signals[index] = value;
    }

    /// Adds a breakpoint (D36). A full table returns the explicit BP_FULL code.
    pub fn breakpoint(&mut self, pc: u16) -> Result<(), VmError> {
        let rc = unsafe { ffi::odi_vm_breakpoint_add(&mut self.ctx, pc) };
        if rc != OK {
            return Err(VmError::Fault(rc));
        }
        Ok(())
    }

    /// The pause flag the host polls at human pace (D36).
    pub fn paused(&self) -> bool {
        self.ctx.pause != 0
    }

    /// Clears the pause flag so a subsequent pass resumes.
    ///
    /// Note: the breakpoint table is NOT cleared. A breakpoint is a persistent pc-equality
    /// stop (D36), so resuming into the same pc pauses again -- call [`Vm::clear_breakpoints`]
    /// first if the test wants to run past it.
    pub fn resume(&mut self) {
        self.ctx.pause = 0;
    }

    /// Empties the breakpoint table through the ctx (D36: the host owns the table).
    pub fn clear_breakpoints(&mut self) {
        self.ctx.bp_count = 0;
        for slot in self.ctx.bp.iter_mut() {
            *slot = 0;
        }
    }
}