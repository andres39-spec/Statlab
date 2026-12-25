//! The machining line: a lathe turns shafts of 20.000 mm, one a minute, for two shifts of eight
//! hours. Every shaft is the target plus the offset the learner has dialed in, plus what the special
//! causes of this run add, plus the lathe's own scatter:
//!
//! ```text
//! x(i) = 20 + offset + Σ causes(i) + σ · spread(i) · z(i),   rounded to 0.001 mm
//! ```
//!
//! z(i) is the i-th standard normal value of the seed, whatever the learner does, so a run can be
//! compared part by part with the same run left alone. The causes and their sizes come from the seed
//! and the level: a setup error from the first part, wear that grows in proportion to the parts
//! turned since it began, a chipped insert, the second shift's own setting from part 481, and a lot of
//! harder steel that multiplies the scatter.

use serde::{Deserialize, Serialize};

use super::{Draws, deviation, mean, to_parts};
use crate::worksheet::{Column, ColumnType, Value};

pub const TARGET: f64 = 20.0;
pub const LOWER: f64 = 19.975;
pub const UPPER: f64 = 20.025;
/// The parts of the whole run, one a minute, and the first part of the second shift.
pub const PARTS: usize = 960;
pub const SECOND_SHIFT: usize = 481;
/// How many minutes the line stands while someone looks for a cause.
pub const STOP_MINUTES: usize = 15;
/// The sizes and spacings of the samples a learner may choose.
pub const MOST_SAMPLED: usize = 10;
pub const EVERY: [usize; 5] = [10, 15, 20, 30, 60];

const STREAM: u32 = 0x4c49_4e45;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// One cause, two and a half to three and a half standard deviations large.
    Easy,
    /// One or two causes, one and a half to two and a half large.
    Medium,
    /// Up to three causes, 0.8 to 1.5 large, or none at all.
    Hard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CauseKind {
    Setup,
    Wear,
    Chip,
    Shift,
    Lot,
}

/// Something that happens to the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cause {
    pub kind: CauseKind,
    /// The first part it touches.
    pub start: usize,
    /// Millimeters added to every part (setup, chip, second shift), millimeters added by every
    /// 100 parts (wear), or what the scatter is multiplied by (the lot).
    pub size: f64,
}

/// What the learner cannot see: the scatter, the causes and every part's luck.
#[derive(Clone, Debug)]
pub struct Process {
    pub sigma: f64,
    pub causes: Vec<Cause>,
    luck: Vec<f64>,
}

impl Process {
    pub fn new(seed: u32, level: Level) -> Process {
        let mut draws = Draws::new(seed, STREAM);
        let sigma = draws.between(0.0055, 0.0070);
        let (low, high, wear, spread, fewest, most) = match level {
            Level::Easy => (2.5, 3.5, (1.0, 1.3), (2.2, 2.6), 1, 1),
            Level::Medium => (1.5, 2.5, (0.5, 0.8), (1.7, 2.0), 1, 2),
            Level::Hard => (0.8, 1.5, (0.25, 0.4), (1.4, 1.6), 0, 3),
        };
        // Every cause is drawn whether or not it is used, so the parts' luck starts at the same draw.
        let mut kinds: Vec<(f64, Cause)> = [CauseKind::Setup, CauseKind::Wear, CauseKind::Chip, CauseKind::Shift, CauseKind::Lot]
            .into_iter()
            .map(|kind| {
                let rank = draws.between(0.0, 1.0);
                let start = draws.between(0.0, 1.0);
                let sign = draws.sign();
                let step = draws.between(low, high) * sigma;
                let share = (step / sigma - low) / (high - low);
                let place = |first: f64, last: f64| (first + start * (last - first)) as usize;
                let cause = match kind {
                    CauseKind::Setup => Cause { kind, start: 1, size: sign * step },
                    CauseKind::Wear => Cause { kind, start: place(120.0, 400.0), size: (wear.0 + share * (wear.1 - wear.0)) * sigma },
                    // A chipped edge cuts less, so the shafts come out larger.
                    CauseKind::Chip => Cause { kind, start: place(240.0, 800.0), size: step },
                    CauseKind::Shift => Cause { kind, start: SECOND_SHIFT, size: sign * step },
                    CauseKind::Lot => Cause { kind, start: place(240.0, 800.0), size: spread.0 + share * (spread.1 - spread.0) },
                };
                (rank, cause)
            })
            .collect();
        let count = draws.whole(fewest, most);
        kinds.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut causes: Vec<Cause> = kinds.into_iter().take(count).map(|(_, cause)| cause).collect();
        causes.sort_by_key(|cause| cause.start);
        let luck = (0..PARTS).map(|_| draws.normal()).collect();
        Process { sigma, causes, luck }
    }

    /// Where the line runs at a part and how far its parts scatter, with the causes in `cleared` gone
    /// from the part after the one given.
    fn state(&self, part: usize, cleared: &[Option<usize>]) -> (f64, f64) {
        let (mut center, mut spread) = (TARGET, self.sigma);
        for (cause, cleared) in self.causes.iter().zip(cleared) {
            if part < cause.start || cleared.is_some_and(|last| part > last) {
                continue;
            }
            match cause.kind {
                CauseKind::Wear => center += cause.size * (part + 1 - cause.start) as f64 / 100.0,
                CauseKind::Lot => spread *= cause.size,
                _ => center += cause.size,
            }
        }
        (center, spread)
    }

    /// A part turned with this offset, as the micrometer shows it.
    fn turn(&self, part: usize, offset: f64, cleared: &[Option<usize>]) -> f64 {
        let (center, spread) = self.state(part, cleared);
        to_parts(center + offset + spread * self.luck[part - 1], 1000.0)
    }
}

/// Whether a shaft is outside the drawing's limits.
pub fn is_bad(size: f64) -> bool {
    !(LOWER..=UPPER).contains(&size)
}

/// What the learner chose before the first part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub seed: u32,
    pub level: Level,
    /// How many parts each sample measures, and how many parts are turned from one sample to the next.
    pub size: usize,
    pub every: usize,
}

impl Plan {
    pub fn is_ok(&self) -> bool {
        self.seed > 0 && (1..=MOST_SAMPLED).contains(&self.size) && EVERY.contains(&self.every) && self.size <= self.every
    }
}

/// What the learner does, in order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    /// Turn the next parts and measure the last of them.
    Sample,
    /// Move the lathe's offset by this many millimeters.
    Adjust(f64),
    /// Stop and look for a cause.
    Stop,
    /// Start or stop correcting the offset after every sample by all of the sample's distance from
    /// the target.
    Correct(bool),
}

/// The parts measured together.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub parts: Vec<usize>,
    pub sizes: Vec<f64>,
}

impl Sample {
    pub fn mean(&self) -> f64 {
        mean(&self.sizes)
    }
}

/// A stop: after which part, the causes it found (their places in `Process::causes`) and the offset
/// it took out.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub after: usize,
    pub found: Vec<usize>,
    pub offset: f64,
}

/// A run in progress.
#[derive(Clone, Debug)]
pub struct Run {
    pub plan: Plan,
    pub process: Process,
    pub acts: Vec<Act>,
    /// The minute the line has reached; part numbers are minutes.
    pub now: usize,
    pub offset: f64,
    pub correcting: bool,
    /// Each minute's part: none while the line stood.
    pub parts: Vec<Option<f64>>,
    pub samples: Vec<Sample>,
    pub stops: Vec<Stop>,
    /// Each move of the offset: after which part, and by how much.
    pub moves: Vec<(usize, f64)>,
    cleared: Vec<Option<usize>>,
}

impl Run {
    pub fn new(plan: Plan) -> Run {
        let process = Process::new(plan.seed, plan.level);
        let cleared = vec![None; process.causes.len()];
        Run {
            plan,
            process,
            acts: Vec::new(),
            now: 0,
            offset: 0.0,
            correcting: false,
            parts: Vec::new(),
            samples: Vec::new(),
            stops: Vec::new(),
            moves: Vec::new(),
            cleared,
        }
    }

    /// The run these acts make, from the start.
    pub fn replay(plan: Plan, acts: &[Act]) -> Run {
        let mut run = Run::new(plan);
        for act in acts {
            run.act(*act);
        }
        run
    }

    /// Whether the second shift is over, or too close to its end for another sample.
    pub fn is_over(&self) -> bool {
        self.now + self.plan.every > PARTS
    }

    /// Do one thing; false when it cannot be done (the run is over, or the offset is not a number a
    /// lathe takes).
    pub fn act(&mut self, act: Act) -> bool {
        match act {
            _ if self.is_over() => return false,
            Act::Sample => {
                for _ in 0..self.plan.every {
                    self.now += 1;
                    self.parts.push(Some(self.process.turn(self.now, self.offset, &self.cleared)));
                }
                let parts: Vec<usize> = (self.now + 1 - self.plan.size..=self.now).collect();
                let sizes = parts.iter().filter_map(|&part| self.parts[part - 1]).collect();
                let sample = Sample { parts, sizes };
                let off = sample.mean() - TARGET;
                self.samples.push(sample);
                if self.correcting {
                    self.shift(-off);
                }
            }
            Act::Adjust(by) => {
                if !by.is_finite() || by.abs() > 1.0 || to_parts(by, 1000.0) == 0.0 {
                    return false;
                }
                self.shift(by);
            }
            Act::Stop => {
                let after = self.now;
                let found: Vec<usize> = (0..self.process.causes.len())
                    .filter(|&i| self.cleared[i].is_none() && self.process.causes[i].start <= after.max(1))
                    .collect();
                for &i in &found {
                    self.cleared[i] = Some(after);
                }
                self.stops.push(Stop { after, found, offset: self.offset });
                self.offset = 0.0;
                for _ in 0..STOP_MINUTES.min(PARTS - self.now) {
                    self.now += 1;
                    self.parts.push(None);
                }
            }
            Act::Correct(on) => self.correcting = on,
        }
        self.acts.push(act);
        true
    }

    fn shift(&mut self, by: f64) {
        let by = to_parts(by, 1000.0);
        if by != 0.0 {
            self.offset = to_parts(self.offset + by, 1000.0);
            self.moves.push((self.now, by));
        }
    }

    /// The columns the samples make: the sample's number, the part's and its diameter.
    pub fn columns(&self, names: [&str; 3]) -> Vec<Column> {
        let rows = || {
            self.samples.iter().enumerate().flat_map(|(i, sample)| sample.parts.iter().zip(&sample.sizes).map(move |(p, x)| (i, *p, *x)))
        };
        let column = |name: &str, value: &dyn Fn((usize, usize, f64)) -> f64| Column {
            name: name.to_owned(),
            kind: ColumnType::Numeric,
            values: rows().map(|row| Some(Value::Number(value(row)))).collect(),
        };
        vec![column(names[0], &|row| (row.0 + 1) as f64), column(names[1], &|row| row.1 as f64), column(names[2], &|row| row.2)]
    }

    /// Where the line really runs at a part, with the learner's stops, less the offset dialed in.
    pub fn center(&self, part: usize) -> f64 {
        self.process.state(part, &self.cleared).0
    }

    /// The truth so far.
    pub fn debrief(&self) -> Debrief {
        let made: Vec<f64> = self.parts.iter().flatten().copied().collect();
        let nothing_cleared = vec![None; self.process.causes.len()];
        let alone: Vec<f64> = (1..=self.now)
            .filter(|&part| self.parts[part - 1].is_some())
            .map(|part| self.process.turn(part, 0.0, &nothing_cleared))
            .collect();
        let bad = |sizes: &[f64]| sizes.iter().filter(|&&x| is_bad(x)).count();
        let causes = self
            .process
            .causes
            .iter()
            .zip(&self.cleared)
            .map(|(&cause, &cleared)| {
                let last = cleared.unwrap_or(self.now);
                let while_there = || (cause.start..=last).filter_map(|part| self.parts.get(part - 1).copied().flatten());
                Caught {
                    cause,
                    begun: cause.start <= self.now,
                    found: cleared,
                    parts: while_there().count(),
                    bad: while_there().filter(|&x| is_bad(x)).count(),
                }
            })
            .collect();
        Debrief {
            made: made.len(),
            bad: bad(&made),
            bad_alone: bad(&alone),
            spread: if made.len() > 1 { deviation(&made) } else { 0.0 },
            spread_alone: if alone.len() > 1 { deviation(&alone) } else { 0.0 },
            causes,
            false_stops: self.stops.iter().filter(|stop| stop.found.is_empty() && stop.offset == 0.0).count(),
            moves: self.moves.len(),
        }
    }
}

/// A cause and how it was caught.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caught {
    pub cause: Cause,
    /// Whether the run got as far as its first part.
    pub begun: bool,
    /// The last part before the stop that found it.
    pub found: Option<usize>,
    /// The parts turned while it was there, and how many of them were bad.
    pub parts: usize,
    pub bad: usize,
}

/// What really happened, against the same parts with nobody touching the line.
#[derive(Clone, Debug, PartialEq)]
pub struct Debrief {
    pub made: usize,
    pub bad: usize,
    pub bad_alone: usize,
    /// The standard deviation of every part turned, and of the same parts with the line left alone.
    pub spread: f64,
    pub spread_alone: f64,
    pub causes: Vec<Caught>,
    /// Stops that found neither a cause nor an offset to take out.
    pub false_stops: usize,
    pub moves: usize,
}
