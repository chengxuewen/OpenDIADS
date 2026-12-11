//! The plant -- the controlled object the PLC drives (D64, D65).
//!
//! A plant is host code that runs between two passes. It reads and writes the signal array
//! and nothing else: it never touches registers, the program counter or code bytes. It is
//! therefore blind to HOW the program produced an output, which is exactly how real hardware
//! behaves (D64 item 2).
//!
//! The models are code; which ones a run uses and with what parameters is configuration
//! (D65). Three are built in here, chosen from what the present runtime can express:
//!
//! - [`Tank`]: a level that rises with inflow and falls with outflow.
//! - [`Delay`]: an output that appears N passes after its input.
//! - [`OnOff`]: a two-state device with a switch-on and a switch-off threshold.
//!
//! Signal values are `i32` because that is what the runtime carries. The tank reports its
//! level scaled by 1000, so `100_000` means 100.000 -- the alternative would be a float the
//! v1 signal type cannot hold.

/// Full scale of a [`Tank`] level, in the scaled units it writes.
pub const TANK_FULL: i32 = 10_000;

/// One pass of a simulated world.
pub trait Plant {
    /// Updates the signals in place for one pass.
    fn step(&mut self, signals: &mut [i32]);
}

/// A tank with an inflow signal, an outflow signal and a level signal.
///
/// Both flow signals are booleans: non-zero means the valve is open. The level is clamped to
/// `0..=TANK_FULL`, because a tank that reports less than empty or more than full is a model
/// error, not a measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tank {
    /// Signal that opens the inflow valve.
    pub fill_signal: usize,
    /// Signal that opens the outflow valve.
    pub drain_signal: usize,
    /// Signal the level is written to.
    pub level_signal: usize,
    /// How much the level moves per pass, in the scaled units of the level signal.
    pub level_per_pass: i32,
    /// The level carried between passes.
    level: i32,
}

impl Tank {
    /// Creates a tank, empty, at the given signal positions.
    pub fn new(
        fill_signal: usize,
        drain_signal: usize,
        level_signal: usize,
        level_per_pass: i32,
    ) -> Self {
        Self {
            fill_signal,
            drain_signal,
            level_signal,
            level_per_pass,
            level: 0,
        }
    }

    /// The level carried between passes, in the scaled units of the level signal.
    pub fn level(&self) -> i32 {
        self.level
    }
}

impl Plant for Tank {
    fn step(&mut self, signals: &mut [i32]) {
        let filling = signals[self.fill_signal] != 0;
        let draining = signals[self.drain_signal] != 0;

        // Both valves open, or both closed: the level holds. One open: it moves.
        let delta = match (filling, draining) {
            (true, false) => self.level_per_pass,
            (false, true) => -self.level_per_pass,
            _ => 0,
        };
        self.level = (self.level + delta).clamp(0, TANK_FULL);
        signals[self.level_signal] = self.level;
    }
}

/// A pure transport delay: whatever the input signal holds appears on the output `passes`
/// passes later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delay {
    /// Signal read each pass.
    pub input_signal: usize,
    /// Signal written each pass.
    pub output_signal: usize,
    /// How many passes the value is held before it reaches the output.
    pub passes: usize,
    /// The values still waiting, oldest first.
    queue: std::collections::VecDeque<i32>,
}

impl Delay {
    /// Creates a delay of `passes` passes. A delay of zero passes the value straight through.
    pub fn new(input_signal: usize, output_signal: usize, passes: usize) -> Self {
        Self {
            input_signal,
            output_signal,
            passes,
            queue: std::collections::VecDeque::from(vec![0; passes]),
        }
    }
}

impl Plant for Delay {
    fn step(&mut self, signals: &mut [i32]) {
        if self.passes == 0 {
            signals[self.output_signal] = signals[self.input_signal];
            return;
        }
        let incoming = signals[self.input_signal];
        self.queue.push_back(incoming);
        // The queue starts exactly `passes` long, so the popped value is the one that arrived
        // `passes` passes ago.
        let outgoing = self.queue.pop_front().unwrap_or(incoming);
        signals[self.output_signal] = outgoing;
    }
}

/// A two-state device with hysteresis: it switches on above `on_above`, off below
/// `off_below`, and holds its state in between.
///
/// A command signal drives it (non-zero means "run"). The state signal reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnOff {
    /// Signal that commands the device.
    pub command_signal: usize,
    /// Signal the device state is written to (0 or 1).
    pub state_signal: usize,
    /// The command level at or above which the device switches on.
    pub on_above: i32,
    /// The command level at or below which the device switches off.
    pub off_below: i32,
    /// The state carried between passes.
    on: bool,
}

impl OnOff {
    /// Creates an on/off device, initially off.
    pub fn new(command_signal: usize, state_signal: usize, on_above: i32, off_below: i32) -> Self {
        Self {
            command_signal,
            state_signal,
            on_above,
            off_below,
            on: false,
        }
    }

    /// Whether the device is on.
    pub fn is_on(&self) -> bool {
        self.on
    }
}

impl Plant for OnOff {
    fn step(&mut self, signals: &mut [i32]) {
        let command = signals[self.command_signal];
        // Hysteresis: two thresholds, so a value between them does not make the device
        // chatter. Above the higher one it is on; below the lower one it is off.
        if command >= self.on_above {
            self.on = true;
        } else if command <= self.off_below {
            self.on = false;
        }
        signals[self.state_signal] = i32::from(self.on);
    }
}
