//! The session: the loop the interpreter does not own (D64, D69).
//!
//! A pass, then the plant, then the next pass. The interpreter offers the boundary and the
//! step; the session is the host that drives them, which is why the plant can run in between
//! without the C89 core or the bytecode knowing anything about it.
//!
//! Time is virtual: the clock advances one fixed step per pass that finished cleanly (D69).
//! A pass that faults or runs out of its step budget does not call the plant and does not
//! advance the clock -- there is no new output for the plant to react to.

use crate::{Clock, Fault, Interp, LoadError, Plant};

/// Why a session stopped.
///
/// There is no "halted" outcome (D72): a halt ends one pass, and the next pass starts through
/// the boundary. Only the three conditions below end a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// The pass budget was reached.
    PassesDone,
    /// A pass used its whole step budget without finishing (the core calls this the watchdog).
    BudgetExhausted,
    /// A pass faulted. The text is the fault.
    Fault(String),
}

/// A program, a signal array, an optional plant and a virtual clock.
pub struct Session {
    interp: Interp,
    plant: Option<Box<dyn Plant>>,
    clock: Clock,
    /// A scratch copy of the signals handed to the plant each pass.
    signals: Vec<i32>,
}

impl Session {
    /// Loads an image against `signal_count` slots.
    pub fn new(
        image: &[u8],
        signal_count: usize,
        plant: Option<Box<dyn Plant>>,
        clock: Clock,
    ) -> Result<Self, LoadError> {
        let interp = Interp::load(image, signal_count)?;
        Ok(Self {
            interp,
            plant,
            clock,
            signals: vec![0; signal_count],
        })
    }

    /// Runs up to `max_passes` passes through the session loop.
    pub fn run(&mut self, max_passes: usize, step_cap: usize) -> Stop {
        for _ in 0..max_passes {
            self.interp.begin_pass();
            match self.interp.run(step_cap) {
                Ok(()) => {}
                Err(Fault::Watchdog) => return Stop::BudgetExhausted,
                Err(e) => return Stop::Fault(format!("{e:?}")),
            }

            // Only a pass that finished cleanly produces output for the plant to react to.
            if let Some(plant) = self.plant.as_mut() {
                for (i, slot) in self.signals.iter_mut().enumerate() {
                    *slot = self.interp.signal(i);
                }
                plant.step(&mut self.signals);
                for (i, value) in self.signals.iter().enumerate() {
                    self.interp.set_signal(i, *value);
                }
            }
            self.clock.advance();
        }
        Stop::PassesDone
    }

    /// The virtual time, in microseconds.
    pub fn now_us(&self) -> u32 {
        self.clock.now_us()
    }

    /// One signal slot.
    pub fn signal(&self, i: usize) -> i32 {
        self.interp.signal(i)
    }
}
