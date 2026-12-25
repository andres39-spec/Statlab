//! The catapult: a small bench catapult throws a ball across the floor, and the distance follows from
//! mechanics rather than from an equation made up for the lesson, so its bends and its settings that
//! work together are real ones.
//!
//! The arm turns about a pivot 10 cm above the floor. A rubber band runs from a hook on a post 10 cm in
//! front of the pivot, at the hook height, to a point 12 cm along the arm, so its length at arm angle θ
//! is
//!
//! ```text
//! L(θ) = √((0.12·cos θ − 0.10)² + (0.12·sin θ − h)²)
//! ```
//!
//! and it pulls with T + k(L − 0.15) newtons. From the pull angle to the stop angle it gives the arm
//! E = T(Lp − Ls) + k((Lp − 0.15)² − (Ls − 0.15)²)/2, of which a share η reaches the arm and the ball:
//! ω = √(2ηE/(J + m·r²)), with r the cup's place on the arm. At the stop the ball leaves with speed
//! r·ω, at the stop angle less 90° above the floor, and flies under gravity and the air's drag, c·v² per
//! kilogram (fourth-order Runge-Kutta in steps of 2 ms, until it lands).
//!
//! Each shot scatters: its speed by 0.8%, its launch angle by 0.4° and the tape by 1 cm (standard
//! deviations). And the band tires: every shot takes a little speed from the next ones, up to the
//! hundredth. k, η and how fast the band tires come from the seed, within a few percent.

use serde::{Deserialize, Serialize};

use super::Draws;
use crate::js;
use crate::worksheet::{CellValue, Column, ColumnType, Value, Worksheet, row_count};

/// The most shots of one session.
pub const MOST_SHOTS: usize = 200;
/// How near the target counts as a hit, in centimeters.
pub const HIT: f64 = 10.0;

const STREAM: u32 = 0x4341_5441;
const PIVOT: f64 = 0.10;
const POST: f64 = 0.10;
const ATTACHED: f64 = 0.12;
const RESTING: f64 = 0.15;
const ARM_INERTIA: f64 = 0.002;
const GRAVITY: f64 = 9.81;
const STEP: f64 = 0.002;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ball {
    Foam,
    Rubber,
}

impl Ball {
    /// Its mass in kilograms and its drag per kilogram.
    fn body(self) -> (f64, f64) {
        match self {
            Ball::Foam => (0.005, 0.07),
            Ball::Rubber => (0.012, 0.03),
        }
    }
}

/// The six settings, in the units their names give: degrees, degrees, centimeters, newtons and
/// centimeters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub pull: f64,
    pub stop: f64,
    pub hook: f64,
    pub tension: f64,
    pub cup: f64,
    pub ball: Ball,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Factor {
    Pull,
    Stop,
    Hook,
    Tension,
    Cup,
    Ball,
}

pub const FACTORS: [Factor; 6] = [Factor::Pull, Factor::Stop, Factor::Hook, Factor::Tension, Factor::Cup, Factor::Ball];

impl Factor {
    /// The lowest and highest setting; none for the ball.
    pub fn range(self) -> Option<(f64, f64)> {
        match self {
            Factor::Pull => Some((150.0, 180.0)),
            Factor::Stop => Some((100.0, 140.0)),
            Factor::Hook => Some((10.0, 20.0)),
            Factor::Tension => Some((4.0, 12.0)),
            Factor::Cup => Some((20.0, 30.0)),
            Factor::Ball => None,
        }
    }
}

/// Settings in the middle of every range, with the rubber ball.
pub const MIDDLE: Settings = Settings { pull: 165.0, stop: 120.0, hook: 15.0, tension: 8.0, cup: 25.0, ball: Ball::Rubber };

impl Settings {
    /// A numeric setting's value; the ball as 0 (foam) or 1 (rubber).
    pub fn get(&self, factor: Factor) -> f64 {
        match factor {
            Factor::Pull => self.pull,
            Factor::Stop => self.stop,
            Factor::Hook => self.hook,
            Factor::Tension => self.tension,
            Factor::Cup => self.cup,
            Factor::Ball => f64::from(u8::from(self.ball == Ball::Rubber)),
        }
    }

    pub fn with(mut self, factor: Factor, value: f64) -> Settings {
        match factor {
            Factor::Pull => self.pull = value,
            Factor::Stop => self.stop = value,
            Factor::Hook => self.hook = value,
            Factor::Tension => self.tension = value,
            Factor::Cup => self.cup = value,
            Factor::Ball => self.ball = if value > 0.5 { Ball::Rubber } else { Ball::Foam },
        }
        self
    }

    /// The first setting outside its range, if any.
    pub fn problem(&self) -> Option<Factor> {
        FACTORS.into_iter().find(|&factor| factor.range().is_some_and(|(low, high)| !(low..=high).contains(&self.get(factor))))
    }
}

/// The flight's points, in meters from the pivot's foot.
pub type Path = Vec<[f64; 2]>;

/// This seed's catapult.
#[derive(Clone, Debug)]
pub struct Catapult {
    /// The band's stiffness in newtons per meter, and the share of its energy that reaches the arm and the ball.
    pub stiffness: f64,
    pub efficiency: f64,
    /// The share of its speed each shot takes from the next.
    pub tiring: f64,
    /// Where the interface asks the learner to land the ball, in centimeters.
    pub target: f64,
    luck: Vec<[f64; 3]>,
}

fn radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}

impl Catapult {
    pub fn new(seed: u32) -> Catapult {
        let mut draws = Draws::new(seed, STREAM);
        let stiffness = draws.between(38.0, 46.0);
        let efficiency = draws.between(0.56, 0.62);
        let tiring = draws.between(0.0003, 0.0008);
        let target = 10.0 * draws.whole(19, 27) as f64;
        let luck = (0..MOST_SHOTS).map(|_| [draws.normal(), draws.normal(), draws.normal()]).collect();
        Catapult { stiffness, efficiency, tiring, target, luck }
    }

    fn band(hook: f64, angle: f64) -> f64 {
        let (x, y) = (ATTACHED * libm::cos(radians(angle)) - POST, ATTACHED * libm::sin(radians(angle)) - hook / 100.0);
        libm::sqrt(x * x + y * y)
    }

    /// The ball's speed as it leaves the cup, with a fresh band.
    fn speed(&self, s: &Settings) -> f64 {
        let (from, to) = (Self::band(s.hook, s.pull) - RESTING, Self::band(s.hook, s.stop) - RESTING);
        let energy = s.tension * (from - to) + 0.5 * self.stiffness * (from * from - to * to);
        let r = s.cup / 100.0;
        r * libm::sqrt(2.0 * self.efficiency * energy.max(0.0) / (ARM_INERTIA + s.ball.body().0 * r * r))
    }

    /// A ball's flight from the cup at the stop, at this speed and launch angle.
    fn fly(s: &Settings, speed: f64, launch: f64) -> Path {
        let (r, stop) = (s.cup / 100.0, radians(s.stop));
        let drag = s.ball.body().1;
        let mut at =
            [r * libm::cos(stop), PIVOT + r * libm::sin(stop), speed * libm::cos(radians(launch)), speed * libm::sin(radians(launch))];
        let slope = |p: &[f64; 4]| {
            let v = libm::sqrt(p[2] * p[2] + p[3] * p[3]);
            [p[2], p[3], -drag * v * p[2], -GRAVITY - drag * v * p[3]]
        };
        let ahead = |p: &[f64; 4], k: &[f64; 4], h: f64| [p[0] + h * k[0], p[1] + h * k[1], p[2] + h * k[2], p[3] + h * k[3]];
        let mut path = vec![[at[0], at[1]]];
        // No setting keeps a ball in the air for three seconds.
        for _ in 0..1500 {
            let a = slope(&at);
            let b = slope(&ahead(&at, &a, STEP / 2.0));
            let c = slope(&ahead(&at, &b, STEP / 2.0));
            let d = slope(&ahead(&at, &c, STEP));
            let k = [0, 1, 2, 3].map(|i| (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]) / 6.0);
            let next = ahead(&at, &k, STEP);
            if next[1] <= 0.0 {
                let share = at[1] / (at[1] - next[1]);
                path.push([at[0] + share * (next[0] - at[0]), 0.0]);
                break;
            }
            path.push([next[0], next[1]]);
            at = next;
        }
        path
    }

    /// What is left of the band's speed for shot `shot`, from 0.
    fn freshness(&self, shot: usize) -> f64 {
        1.0 - self.tiring * shot.min(100) as f64
    }

    /// The distance these settings give in the long run at a shot of the session (0 for a fresh band), in
    /// centimeters, without the shots' scatter.
    pub fn expected(&self, s: &Settings, shot: usize) -> f64 {
        landing(&Self::fly(s, self.speed(s) * self.freshness(shot), s.stop - 90.0))
    }

    /// Shot number `shot` (from 0): its flight and the distance the tape reads, in whole centimeters.
    pub fn shoot(&self, s: &Settings, shot: usize) -> (Path, f64) {
        let [speed, angle, tape] = self.luck[shot.min(MOST_SHOTS - 1)];
        let path = Self::fly(s, self.speed(s) * self.freshness(shot) * (1.0 + 0.008 * speed), s.stop - 90.0 + 0.4 * angle);
        let distance = (landing(&path) + tape).round();
        (path, distance)
    }

    /// How much farther the ball lands from each setting's low end to its high end, the others as in `at`.
    pub fn effects(&self, at: &Settings) -> [f64; 6] {
        FACTORS.map(|factor| {
            let (low, high) = factor.range().unwrap_or((0.0, 1.0));
            self.expected(&at.with(factor, high), 0) - self.expected(&at.with(factor, low), 0)
        })
    }
}

fn landing(path: &Path) -> f64 {
    100.0 * path.last().map_or(0.0, |point| point[0])
}

/// What a shot was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Free,
    /// Aimed at the target.
    Aimed,
    /// A run of a design, whose distance goes beside its row.
    Design,
}

/// A session: the shots taken and the distances read.
#[derive(Clone, Debug)]
pub struct Session {
    pub seed: u32,
    pub catapult: Catapult,
    pub shots: Vec<(Settings, f64)>,
    pub kinds: Vec<Kind>,
}

impl Session {
    pub fn new(seed: u32) -> Session {
        Session { seed, catapult: Catapult::new(seed), shots: Vec::new(), kinds: Vec::new() }
    }

    pub fn replay(seed: u32, shots: &[(Settings, Kind)]) -> Session {
        let mut session = Session::new(seed);
        for (settings, kind) in shots {
            session.shoot(settings, *kind);
        }
        session
    }

    /// One shot and its distance; none when a setting is out of its range or the session is full.
    pub fn shoot(&mut self, settings: &Settings, kind: Kind) -> Option<f64> {
        if settings.problem().is_some() || self.shots.len() >= MOST_SHOTS {
            return None;
        }
        let distance = self.catapult.shoot(settings, self.shots.len()).1;
        self.shots.push((*settings, distance));
        self.kinds.push(kind);
        Some(distance)
    }

    /// The distances of the shots aimed at the target since the settings last changed.
    pub fn at_target(&self) -> Option<(Settings, Vec<f64>)> {
        let last = self.kinds.iter().rposition(|&kind| kind == Kind::Aimed)?;
        let settings = self.shots[last].0;
        let shots = self.shots[..=last].iter().zip(&self.kinds[..=last]).rev();
        Some((
            settings,
            shots.take_while(|((at, _), kind)| **kind == Kind::Aimed && *at == settings).map(|((_, distance), _)| *distance).collect(),
        ))
    }
}

/// The columns of the shots that are not runs of a design: each shot's number in the session, its
/// settings and its distance.
pub fn shot_columns(session: &Session, names: &[String; 8], balls: [&str; 2]) -> Vec<Column> {
    let shots: Vec<(usize, &(Settings, f64))> =
        session.shots.iter().enumerate().filter(|(i, _)| session.kinds[*i] != Kind::Design).map(|(i, shot)| (i + 1, shot)).collect();
    let number = |name: &str, value: &dyn Fn(usize, &(Settings, f64)) -> f64| Column {
        name: name.to_owned(),
        kind: ColumnType::Numeric,
        values: shots.iter().map(|(i, shot)| Some(Value::Number(value(*i, shot)))).collect(),
    };
    let mut columns = vec![number(&names[0], &|i, _| i as f64)];
    for (factor, name) in FACTORS.into_iter().zip(&names[1..]) {
        columns.push(if factor == Factor::Ball {
            Column {
                name: name.clone(),
                kind: ColumnType::Text,
                values: shots.iter().map(|(_, (s, _))| Some(Value::Text(balls[usize::from(s.ball == Ball::Rubber)].to_owned()))).collect(),
            }
        } else {
            number(name, &|_, shot| shot.0.get(factor))
        });
    }
    columns.push(number(&names[7], &|_, shot| shot.1));
    columns
}

/// Why a design cannot be shot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DesignProblem {
    /// No column was chosen, or none has a value.
    Empty,
    /// A row lacks a setting, holds a word that is not a ball, or a number out of the range.
    Cell { row: usize, factor: Factor },
}

/// The settings of each run of a design in the worksheet: each factor from its column, or as in `held`
/// when it has none, one run a row, empty rows left out. `balls` are the words a ball may be written with,
/// foam and rubber, in any case.
pub fn read_design(
    worksheet: &Worksheet,
    columns: &[Option<usize>; 6],
    held: &Settings,
    balls: [&[&str]; 2],
) -> Result<Vec<(usize, Settings)>, DesignProblem> {
    let cell = |column: usize, row: usize| -> CellValue { worksheet.columns.get(column)?.values.get(row)?.clone() };
    let mut runs = Vec::new();
    for row in 0..row_count(worksheet) {
        if columns.iter().flatten().all(|&column| cell(column, row).is_none()) {
            continue;
        }
        let mut settings = *held;
        for (factor, column) in FACTORS.into_iter().zip(columns) {
            let Some(column) = column else { continue };
            let problem = DesignProblem::Cell { row, factor };
            let value = match (factor, cell(*column, row)) {
                (Factor::Ball, Some(Value::Text(word))) => {
                    let word = js::trim(&word).to_lowercase();
                    balls.iter().position(|names| names.iter().any(|name| name.to_lowercase() == word)).ok_or(problem)? as f64
                }
                (Factor::Ball, _) => return Err(problem),
                (_, Some(Value::Number(value))) => value,
                _ => return Err(problem),
            };
            settings = settings.with(factor, value);
        }
        if let Some(factor) = settings.problem() {
            return Err(DesignProblem::Cell { row, factor });
        }
        runs.push((row, settings));
    }
    if runs.is_empty() { Err(DesignProblem::Empty) } else { Ok(runs) }
}
