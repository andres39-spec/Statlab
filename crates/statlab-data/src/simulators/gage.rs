//! The gauge: pins of about 25.000 mm (25 ± 0.060 on the drawing), an instrument with a bias, a
//! slope, a resolution and a repeatability, and operators with habits of their own. A reading is
//!
//! ```text
//! y = x + b + λ·(x − 25) + o(j) + σ·f(j)·z,   rounded to the instrument's step
//! ```
//!
//! for a pin of true size x read by operator j, who reads o(j) high and scatters f(j) times the
//! instrument's own σ. When the pins come round in the same order every time, the operator remembers:
//! each later reading is pulled 60% of the way to the first one, which makes the gauge look steadier
//! than it is. z belongs to the pin, the operator and the trial, whatever else was measured, so a
//! larger study repeats a smaller one's readings.

use serde::{Deserialize, Serialize};

use super::{Draws, deviation, mean, to_parts};
use crate::gage_worksheet::{RunOrder, gage_runs};
use crate::worksheet::{Column, ColumnType, Value};

pub const NOMINAL: f64 = 25.0;
pub const LOWER: f64 = 24.94;
pub const UPPER: f64 = 25.06;
pub const MOST_PARTS: usize = 20;
pub const MOST_OPERATORS: usize = 5;
pub const MOST_TRIALS: usize = 5;
/// The pins' names carry no order; the operators are people, in both languages.
pub const OPERATORS: [&str; MOST_OPERATORS] = ["Ana", "Bruno", "Carla", "Diego", "Elena"];
/// The master pins of the other study, and how often each is read.
pub const MASTERS: [f64; 5] = [24.94, 24.97, 25.0, 25.03, 25.06];
pub const MASTER_READINGS: usize = 10;
/// How far a remembered reading is pulled toward the first one.
pub const MEMORY: f64 = 0.6;

const STREAM: u32 = 0x4741_4745;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Instrument {
    Good,
    Average,
    Poor,
    /// One of the three, which the seed chooses.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Study {
    /// Every operator reads every pin several times.
    Crossed,
    /// The first operator reads five master pins ten times each.
    Masters,
}

/// How one operator reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habit {
    pub offset: f64,
    /// What the instrument's scatter is multiplied by in this operator's hands.
    pub scatter: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub seed: u32,
    pub instrument: Instrument,
    pub study: Study,
    pub parts: usize,
    pub operators: usize,
    pub trials: usize,
    /// Whether the pins are handed over in random order.
    pub shuffled: bool,
}

impl Plan {
    pub fn is_ok(&self) -> bool {
        self.seed > 0
            && (2..=MOST_PARTS).contains(&self.parts)
            && (1..=MOST_OPERATORS).contains(&self.operators)
            && (2..=MOST_TRIALS).contains(&self.trials)
    }
}

/// What the learner cannot see.
#[derive(Clone, Debug, PartialEq)]
pub struct Gauge {
    /// Which of the three it is.
    pub instrument: Instrument,
    /// How many steps to the millimeter it shows: 1000 for 0.001 mm.
    pub steps: f64,
    pub bias: f64,
    pub slope: f64,
    pub sigma: f64,
    pub habits: Vec<Habit>,
    /// The pins' true sizes.
    pub sizes: Vec<f64>,
    luck: Vec<f64>,
    master_luck: Vec<f64>,
}

/// One reading: its trial, operator and part from 0, and what the gauge showed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub trial: usize,
    pub operator: usize,
    pub part: usize,
    pub value: f64,
}

impl Gauge {
    pub fn new(seed: u32, instrument: Instrument) -> Gauge {
        let mut draws = Draws::new(seed, STREAM);
        let picked = [Instrument::Good, Instrument::Average, Instrument::Poor][draws.whole(0, 2)];
        let instrument = if instrument == Instrument::Unknown { picked } else { instrument };
        // A poor gauge is either worn (it scatters, and shows only every fifth step) or used by people
        // who each hold it their own way.
        let worn = draws.between(0.0, 1.0) < 0.5;
        let share = draws.between(0.0, 1.0);
        let within = |low: f64, high: f64| low + share * (high - low);
        let (steps, sigma, habit) = match (instrument, worn) {
            (Instrument::Good, _) => (1000.0, within(0.0010, 0.0014), 0.0004),
            (Instrument::Average, _) => (1000.0, within(0.0024, 0.0030), 0.0018),
            (_, true) => (200.0, within(0.0065, 0.0080), 0.0020),
            (_, false) => (1000.0, within(0.0026, 0.0034), 0.0080),
        };
        let bias = draws.sign() * draws.between(0.001, 0.006);
        let slope = draws.sign() * draws.between(0.0, 0.08);
        let habits = (0..MOST_OPERATORS).map(|_| Habit { offset: habit * draws.normal(), scatter: draws.between(0.8, 1.3) }).collect();
        // The true sizes, known to a tenth of a micrometer.
        let sizes = (0..MOST_PARTS).map(|_| to_parts(NOMINAL + 0.018 * draws.normal(), 10_000.0)).collect();
        let luck = (0..MOST_TRIALS * MOST_OPERATORS * MOST_PARTS).map(|_| draws.normal()).collect();
        let master_luck = (0..MASTERS.len() * MASTER_READINGS).map(|_| draws.normal()).collect();
        Gauge { instrument, steps, bias, slope, sigma, habits, sizes, luck, master_luck }
    }

    /// How far the gauge reads off for a pin of this size in an operator's hands, its scatter aside.
    pub fn error_at(&self, size: f64, operator: usize) -> f64 {
        self.bias + self.slope * (size - NOMINAL) + self.habits[operator].offset
    }

    fn fresh(&self, trial: usize, operator: usize, part: usize) -> f64 {
        let size = self.sizes[part];
        let luck = self.luck[(trial * MOST_OPERATORS + operator) * MOST_PARTS + part];
        size + self.error_at(size, operator) + self.sigma * self.habits[operator].scatter * luck
    }

    /// The study's readings in the order they were taken.
    pub fn crossed(&self, plan: &Plan) -> Vec<Reading> {
        let order = if plan.shuffled { RunOrder::WithinOperators } else { RunOrder::Standard };
        gage_runs(plan.parts, plan.operators, plan.trials, order, plan.seed)
            .into_iter()
            .map(|run| {
                let fresh = self.fresh(run.trial, run.operator, run.part);
                let value = if plan.shuffled { fresh } else { fresh + MEMORY * (self.fresh(0, run.operator, run.part) - fresh) };
                Reading { trial: run.trial, operator: run.operator, part: run.part, value: to_parts(value, self.steps) }
            })
            .collect()
    }

    /// The first operator's readings of the master pins: each master (its place in `MASTERS`) and what the
    /// gauge showed.
    pub fn masters(&self) -> Vec<(usize, f64)> {
        (0..MASTERS.len() * MASTER_READINGS)
            .map(|i| {
                let master = i / MASTER_READINGS;
                let value = MASTERS[master] + self.error_at(MASTERS[master], 0) + self.sigma * self.habits[0].scatter * self.master_luck[i];
                (master, to_parts(value, self.steps))
            })
            .collect()
    }

    /// The truth a study of these pins and people looks for.
    pub fn truth(&self, plan: &Plan) -> Truth {
        let habits = &self.habits[..plan.operators];
        let repeat = mean(&habits.iter().map(|habit| (self.sigma * habit.scatter).powi(2)).collect::<Vec<_>>());
        // Rounding to the instrument's step adds a uniform error a step wide.
        let repeatability = (repeat + (1.0 / self.steps).powi(2) / 12.0).sqrt();
        let reproducibility =
            if plan.operators > 1 { deviation(&habits.iter().map(|habit| habit.offset).collect::<Vec<_>>()) } else { 0.0 };
        let part = deviation(&self.sizes[..plan.parts]) * (1.0 + self.slope);
        let gauge = repeatability.hypot(reproducibility);
        let total = gauge.hypot(part);
        Truth {
            repeatability,
            reproducibility,
            gauge,
            part,
            share: 100.0 * gauge / total,
            tolerance_share: 100.0 * 6.0 * gauge / (UPPER - LOWER),
            categories: ((1.41 * part / gauge).floor() as usize).max(1),
        }
    }
}

/// The standard deviations behind the readings, and what a gage R&R study makes of them: the gauge's
/// share of the study variation and of the tolerance, in percent, and the distinct categories.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Truth {
    pub repeatability: f64,
    pub reproducibility: f64,
    pub gauge: f64,
    pub part: f64,
    pub share: f64,
    pub tolerance_share: f64,
    pub categories: usize,
}

fn numbers(name: &str, values: impl Iterator<Item = f64>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Numeric, values: values.map(|x| Some(Value::Number(x))).collect() }
}

/// A crossed study's columns: the part, the operator, the trial and the reading.
pub fn crossed_columns(readings: &[Reading], names: [&str; 4]) -> Vec<Column> {
    vec![
        numbers(names[0], readings.iter().map(|r| (r.part + 1) as f64)),
        Column {
            name: names[1].to_owned(),
            kind: ColumnType::Text,
            values: readings.iter().map(|r| Some(Value::Text(OPERATORS[r.operator].to_owned()))).collect(),
        },
        numbers(names[2], readings.iter().map(|r| (r.trial + 1) as f64)),
        numbers(names[3], readings.iter().map(|r| r.value)),
    ]
}

/// The master study's columns: each master's size and the reading.
pub fn master_columns(readings: &[(usize, f64)], names: [&str; 2]) -> Vec<Column> {
    vec![numbers(names[0], readings.iter().map(|r| MASTERS[r.0])), numbers(names[1], readings.iter().map(|r| r.1))]
}
