//! A make-believe computer working through one job after another. Its lamps blink the way a real
//! one's did: each register changes as fast as the work it is doing, and the eye sees a lamp that
//! changes too fast to follow as part lit.

use crate::panel::Lamps;

/// How long the technician holds a spring loaded switch down, in seconds.
const PRESS: f32 = 0.3;
/// Which of those switches stops the computer, and which starts it.
const STOP_KEY: usize = 0;
const START_KEY: usize = 3;
/// How long a neon lamp takes to show a change, in seconds. Nearly at once.
const LAMP_LAG: f32 = 0.012;
const WORD: u32 = (1 << 30) - 1;
const HALF: u32 = (1 << 15) - 1;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }

    fn below(&mut self, limit: u32) -> u32 {
        self.next() % limit.max(1)
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.next() % 10_000) as f32 / 10_000.0
    }

    fn chance(&mut self, odds: f32) -> bool {
        self.between(0.0, 1.0) < odds
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// Between jobs: hardly anything moves.
    Quiet,
    /// Ordinary work: everything changing at random.
    Compute,
    /// Long multiplication and division: bits marching across A and Q.
    Arithmetic,
    /// Working through memory in order, so the address lamps count.
    Sweep,
    /// Waiting on tapes and other equipment: words arriving in memory one by one.
    Transfer,
}

pub struct Machine {
    random: Random,
    pub job: Job,
    /// Seconds left of this job.
    left: f32,
    /// Seconds between the computer's steps, and until the next one.
    every: f32,
    until: f32,
    step: u32,
    long: [u32; 7],
    /// The four rows above the knobs.
    upper: [u32; 4],
    short: [u32; 3],
    channels: [u16; 9],
    control: u32,
    /// The disconnect, jump and stop switches, as the technician has left them.
    pub switches: u16,
    /// Seconds each spring loaded switch has still to be held down.
    keys: [f32; 4],
    /// Where each of the two selector knobs points, from 0 to 3.
    pub knobs: [u8; 2],
    levels: Vec<f32>,
    /// How long each lamp was on during the frame being worked out.
    on: Vec<f32>,
}

impl Machine {
    pub fn new(seed: u64, lamps: &Lamps) -> Self {
        let mut machine = Self {
            random: Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
            job: Job::Quiet,
            left: 0.0,
            every: 0.1,
            until: 0.0,
            step: 0,
            long: [0; 7],
            upper: [0; 4],
            short: [0; 3],
            channels: [0; 9],
            control: 0,
            switches: 0,
            knobs: [0, 1],
            keys: [0.0; 4],
            levels: vec![0.0; lamps.count],
            on: vec![0.0; lamps.count],
        };
        for i in 0..7 {
            machine.long[i] = machine.random.next() & WORD;
        }
        machine.start(Job::Compute);
        machine
    }

    fn start(&mut self, job: Job) {
        let (low, high) = match job {
            Job::Quiet => (0.6, 3.0),
            Job::Compute => (5.0, 18.0),
            Job::Arithmetic => (3.0, 9.0),
            Job::Sweep => (3.0, 8.0),
            Job::Transfer => (4.0, 10.0),
        };
        self.job = job;
        self.left = self.random.between(low, high);
        self.pace();
        if job == Job::Quiet {
            // The job ends with its answer left standing, and the rest cleared away.
            let keep = self.random.below(7) as usize;
            self.upper = [0; 4];
            for (i, word) in self.long.iter_mut().enumerate() {
                if i != keep && i != 2 {
                    *word = 0;
                }
            }
            self.channels = [0; 9];
            self.control = 0;
        }
        // Some jobs are stopped and started by hand, the rest run on by themselves.
        let key = if job == Job::Quiet {
            STOP_KEY
        } else {
            START_KEY
        };
        if self.random.chance(0.6) {
            self.keys[key] = PRESS;
        }
        // Now and then the technician reaches over while the machine is changing jobs.
        if job != Job::Quiet && self.random.chance(0.25) {
            self.switches ^= 1 << self.random.below(9);
            if self.switches.count_ones() > 3 {
                self.switches = 0;
            }
        }
        if job != Job::Quiet && self.random.chance(0.2) {
            let knob = self.random.below(2) as usize;
            self.knobs[knob] = self.random.below(4) as u8;
        }
    }

    /// Picks how fast to step: some stretches slow enough to follow, most too fast.
    fn pace(&mut self) {
        let rate = match self.job {
            Job::Quiet => 1.5,
            Job::Transfer => self.random.between(3.0, 14.0),
            _ if self.random.chance(0.25) => self.random.between(3.0, 9.0),
            _ => self.random.between(18.0, 90.0),
        };
        self.every = 1.0 / rate;
    }

    fn next_job(&mut self) {
        let job = if self.job == Job::Quiet {
            match self.random.below(10) {
                0..=4 => Job::Compute,
                5 | 6 => Job::Arithmetic,
                7 => Job::Sweep,
                _ => Job::Transfer,
            }
        } else {
            Job::Quiet
        };
        self.start(job);
    }

    /// Whether each spring loaded switch is being held down.
    pub fn pressed(&self) -> [bool; 4] {
        self.keys.map(|left| left > 0.0)
    }

    /// One step of the computer.
    fn tick(&mut self) {
        self.step = self.step.wrapping_add(1);
        let r = &mut self.random;
        // Long rows: K, then six that pass words to and from memory. Short ones: S, R, P.
        match self.job {
            // Nothing moves: what was last there stays there.
            Job::Quiet => return,
            // Words fetched and stored all over.
            Job::Compute => {
                for _ in 0..1 + r.below(3) {
                    let to = 1 + r.below(6) as usize;
                    self.long[to] = if r.chance(0.7) {
                        r.next() & WORD
                    } else {
                        self.long[1 + r.below(6) as usize]
                    };
                }
                self.upper[r.below(4) as usize] = r.next() & WORD;
                if r.chance(0.5) {
                    self.long[0] = r.next() & r.next() & WORD;
                }
                // The program counter runs on, and jumps back to go round a loop again.
                self.short[2] = if r.chance(0.07) {
                    (self.short[2] & !0x3f) | r.below(8)
                } else {
                    (self.short[2] + 1) & HALF
                };
                self.short[0] = r.next() & HALF;
                self.short[1] = self.short[1].wrapping_sub(1) & HALF;
                if r.chance(0.03) {
                    self.short[2] = r.next() & HALF;
                }
            }
            // Long sums: the registers shift while memory is hardly touched.
            Job::Arithmetic => {
                let carry = self.upper[1] >> 29;
                self.upper[1] = ((self.upper[1] << 1) | (self.upper[0] >> 29)) & WORD;
                self.upper[0] = ((self.upper[0] << 1) | carry) & WORD;
                if r.chance(0.35) {
                    self.upper[1] = self.upper[1].wrapping_add(self.long[1]) & WORD;
                }
                if self.step.is_multiple_of(30) {
                    self.upper[0] = r.next() & WORD;
                    self.long[1 + r.below(6) as usize] = r.next() & WORD;
                    self.short[2] = (self.short[2] + 1) & HALF;
                }
                self.short[1] = 30 - self.step % 30;
            }
            // Memory read in order, one row after another.
            Job::Sweep => {
                self.long[1 + self.step as usize % 6] = r.next() & WORD;
                self.upper[2] = self.step & WORD;
                self.short[0] = (self.short[0] + 1) & HALF;
                self.short[1] = self.short[1].wrapping_sub(1) & HALF;
                self.short[2] = 0o1200 + self.step % 3;
            }
            // A block arriving: each word pushes the others along.
            Job::Transfer => {
                if r.chance(0.5) {
                    self.long[1..].rotate_right(1);
                    self.long[1] = r.next() & WORD;
                    self.upper[3] = self.long[1];
                }
                self.short[0] = 0o100 + (self.step / 2 % 16);
                self.short[2] = 0o540 + self.step % 2;
            }
        }
        self.exchange();
    }

    /// The input and output channels after a step: requests come and are answered.
    fn exchange(&mut self) {
        if self.job == Job::Quiet {
            return;
        }
        let busy = if self.job == Job::Transfer { 5 } else { 1 };
        for row in &mut self.channels {
            *row &= self.random.next() as u16 | self.random.next() as u16;
            if self.random.below(10) < busy {
                *row |= 1 << self.random.below(16);
            }
        }
        self.control &= self.random.next() & self.random.next();
        if self.random.chance(0.1) {
            self.control |= 1 << self.random.below(31);
        }
    }

    /// Adds `seconds` of each lamp that is now on.
    fn expose(&mut self, lamps: &Lamps, seconds: f32) {
        let on = &mut self.on;
        let mut add = |id: usize, lit: bool| {
            if lit {
                on[id] += seconds;
            }
        };
        let busy = self.job != Job::Quiet;
        for (word, ids) in self.long.iter().zip(&lamps.long) {
            for (i, &id) in ids.iter().enumerate() {
                add(id, word >> (29 - i) & 1 != 0);
            }
        }
        for (word, ids) in self.short.iter().zip(&lamps.short) {
            for (i, &id) in ids.iter().enumerate() {
                add(id, word >> (14 - i) & 1 != 0);
            }
        }
        for ((row, ids), &mark) in self
            .channels
            .iter()
            .zip(&lamps.channels)
            .zip(&lamps.channel_marks)
        {
            for (i, &id) in ids.iter().enumerate() {
                add(id, row >> i & 1 != 0);
            }
            add(mark, *row != 0);
        }
        // The rows above the knobs have gaps: each lamp shows the bit for its own place.
        for ((&word, ids), places) in self.upper.iter().zip(&lamps.timing).zip(&lamps.places) {
            for (&id, &at) in ids.iter().zip(places.iter()) {
                add(id, word >> (29 - at) & 1 != 0);
            }
        }
        for (i, &id) in lamps.control.iter().enumerate() {
            add(id, self.control >> i & 1 != 0);
        }
        // Disconnect, jump and the three stops, lit by their switches.
        let s = self.switches;
        // Disconnect, jump, stops four to seven, and any stop at all.
        let thrown = [
            s & 0b111 != 0,
            s & 0b111_000 != 0,
            false,
            s & 1 << 6 != 0,
            s & 1 << 7 != 0,
            s & 1 << 8 != 0,
            s >> 6 != 0,
        ];
        for (&id, lit) in lamps.marks.iter().zip(thrown) {
            add(id, lit);
        }
        add(lamps.modes[3], true);
        add(lamps.modes[4], busy);

        // The lamp at the end of each register row shows that the row holds something.
        let rows = [self.upper[2], self.upper[3], self.long[0]]
            .into_iter()
            .chain(self.short)
            .chain(self.long[1..].iter().copied());
        for (word, &id) in rows.zip(&lamps.ends) {
            add(id, word != 0);
        }
        // Power and program lamps glow steadily, and more softly than the rest.
        for id in lamps.power {
            on[id] += seconds * 0.5;
        }
    }

    /// Runs on for `seconds`, and gives each lamp's brightness, from 0 to 1.
    pub fn advance(&mut self, lamps: &Lamps, seconds: f32) -> &[f32] {
        self.on.iter_mut().for_each(|on| *on = 0.0);
        let mut todo = seconds;
        while todo > 1e-6 {
            if self.left <= 0.0 {
                self.next_job();
            }
            if self.until <= 0.0 {
                self.tick();
                // A change of speed every so often within a job.
                if self.random.chance(self.every / 3.0) {
                    self.pace();
                }
                self.until = self.every * self.random.between(0.6, 1.4);
            }
            let slice = todo.min(self.until).min(self.left.max(1e-4));
            self.expose(lamps, slice);
            self.until -= slice;
            self.left -= slice;
            todo -= slice;
        }
        // Let go, and the springs put the switches back.
        self.keys
            .iter_mut()
            .for_each(|left| *left = (*left - seconds).max(0.0));
        let follow = 1.0 - (-seconds / LAMP_LAG).exp();
        for (level, &on) in self.levels.iter_mut().zip(&self.on) {
            *level += (on / seconds - *level) * follow;
        }
        &self.levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::Panel;

    #[test]
    fn switches_spring_back() {
        let panel = Panel::new();
        let mut machine = Machine::new(7, &panel.lamps);
        let (mut presses, mut held, mut longest) = (0, 0, 0);
        for _ in 0..60 * 600 {
            machine.advance(&panel.lamps, 1.0 / 60.0);
            if machine.pressed().contains(&true) {
                presses += usize::from(held == 0);
                held += 1;
                longest = longest.max(held);
            } else {
                held = 0;
            }
        }
        assert!(presses > 10, "{presses}");
        assert!(longest < 30, "{longest}");
    }

    #[test]
    fn goes_quiet_between_jobs() {
        let panel = Panel::new();
        let mut machine = Machine::new(7, &panel.lamps);
        let (mut quiet, mut busy, mut changes) = (0, 0, 0);
        let mut before = machine.job;
        for _ in 0..60 * 600 {
            let levels = machine.advance(&panel.lamps, 1.0 / 60.0);
            assert!(levels.iter().all(|&l| (0.0..=1.001).contains(&l)));
            if machine.job == Job::Quiet {
                quiet += 1;
            } else {
                busy += 1;
            }
            changes += usize::from(machine.job != before);
            before = machine.job;
        }
        assert!(changes > 40, "{changes}");
        assert!(quiet > 1000 && busy > quiet * 2, "{quiet} {busy}");
    }
}
