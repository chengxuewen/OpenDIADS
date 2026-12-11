//! The virtual clock (D69).
//!
//! Simulation time never comes from the wall clock of the machine running it. The clock
//! advances one fixed step per pass, so the same program yields the same time on every run
//! and on every target -- which is what the cross-target comparison needs.
//!
//! The value feeds the core's microsecond tick, which is a `u32` and is compared by wrap-safe
//! difference (D27), so this clock wraps the same way.

/// A virtual microsecond clock that advances by a fixed step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    /// Current virtual time, microseconds.
    now_us: u32,
    /// How much one pass advances the clock, microseconds.
    step_us: u32,
}

impl Clock {
    /// Creates a clock at time zero that advances `step_us` per pass.
    pub fn new(step_us: u32) -> Self {
        Self { now_us: 0, step_us }
    }

    /// The current virtual time, in microseconds.
    pub fn now_us(&self) -> u32 {
        self.now_us
    }

    /// How much one pass advances the clock, in microseconds.
    pub fn step_us(&self) -> u32 {
        self.step_us
    }

    /// Advances the clock by one pass.
    ///
    /// Wrapping is deliberate: the core's tick is a `u32` and comparisons there use the
    /// wrap-safe difference, so a wrap here is the same event the core already handles.
    pub fn advance(&mut self) {
        self.now_us = self.now_us.wrapping_add(self.step_us);
    }
}

#[cfg(test)]
mod tests {
    use super::Clock;

    #[test]
    fn a_new_clock_starts_at_zero() {
        let c = Clock::new(1_000);
        assert_eq!(c.now_us(), 0);
        assert_eq!(c.step_us(), 1_000);
    }

    #[test]
    fn advancing_moves_the_clock_by_its_step() {
        let mut c = Clock::new(1_000);
        c.advance();
        assert_eq!(c.now_us(), 1_000);
        c.advance();
        assert_eq!(c.now_us(), 2_000);
    }
}
