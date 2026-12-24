//! The Monte Carlo simulation behind the workspace's monte-carlo tool: a transfer function, the
//! output's formula in StatLab's formula language over named inputs, each drawn from its own
//! distribution, run many times from a seed. Nothing here is typed by the person: the tool's
//! computed fields and its drawing read [`simulated`].
//!
//! Each input draws from its own generator, whose 32-bit seed is the next value of a master
//! generator started from the tool's seed (`statlab_core::random::create_random`), so a seed gives
//! the same draws every time, and an input's draws do not change when another input is added
//! after it or the runs are evaluated in blocks. The normal, uniform and lognormal draws are
//! `statlab_core`'s samplers (Calc › Random data's); the triangular is drawn by inverting its
//! distribution function.
//!
//! The formula is evaluated by `formula::calculate` with each input a column variable, in blocks of
//! [`BLOCK`] runs so a million runs need little memory. Functions that work row by row (SQRT, EXP,
//! IF…) work run by run; column functions (MEAN, STDEV…) would summarize one block of runs, so a
//! transfer function should not use them. A run whose formula gives no number (SQRT of a negative,
//! 1/0) is counted as missing and left out of the results.
//!
//! The results: the output's mean and standard deviation (n − 1), its 0.135th, 2.5th, 50th, 97.5th
//! and 99.865th percentiles (linear interpolation between order statistics at rank p·(n − 1), the
//! usual default of NumPy and spreadsheets), the share beyond each specification limit (a value on
//! a limit is inside), PPM, Pp and Ppk from the mean and standard deviation, and each input's
//! contribution to the output's variance, its squared correlation with the output over the sum of
//! all inputs' squared correlations, in percent. That share is exact for a sum of independent
//! inputs and a guide otherwise, since a correlation measures only the straight-line part.

use std::cell::RefCell;
use std::rc::Rc;

use statlab_core::distribution_catalog::{DistributionId, Sampler};
use statlab_core::random::{MAX_SEED, Random, SeededRandom, create_random, is_seed};

use super::{num, rows, txt};
use crate::formula::{FormulaErrorCode, FormulaValue, calculate, code_points, is_reserved_name};
use crate::json::Js;
use crate::worksheet::{ColumnType, Value, Worksheet};

/// The runs when none are given.
pub const DEFAULT_RUNS: f64 = 10_000.0;
/// The fewest and the most runs.
pub const MIN_RUNS: f64 = 10.0;
pub const MAX_RUNS: f64 = 1_000_000.0;
/// The seed when none is given.
pub const DEFAULT_SEED: f64 = 1.0;
/// The most inputs.
pub const MAX_INPUTS: usize = 100;
/// The runs evaluated at once.
pub const BLOCK: usize = 10_000;
/// The percentiles reported, in percent: the natural tolerance's ends (±3σ for a normal), the
/// middle 95% and the median.
pub const PERCENTS: [f64; 5] = [0.135, 2.5, 50.0, 97.5, 99.865];

/// The distributions an input may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distribution {
    /// Mean and standard deviation.
    Normal,
    /// Lower and upper value.
    Uniform,
    /// Lower, most likely and upper value.
    Triangular,
    /// Location and scale of the natural logarithm, and a threshold (0 when blank).
    Lognormal,
}

impl Distribution {
    pub fn parse(id: &str) -> Option<Distribution> {
        match id {
            "normal" => Some(Distribution::Normal),
            "uniform" => Some(Distribution::Uniform),
            "triangular" => Some(Distribution::Triangular),
            "lognormal" => Some(Distribution::Lognormal),
            _ => None,
        }
    }
}

/// An input of the transfer function.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub distribution: Distribution,
    pub params: [f64; 3],
}

/// One input's share of the output's variance.
#[derive(Clone, Debug, PartialEq)]
pub struct Contribution {
    pub name: String,
    /// Its correlation with the output, or `None` when the output does not vary.
    pub correlation: Option<f64>,
    /// Its squared correlation over the sum of all inputs', in percent.
    pub percent: Option<f64>,
}

/// What the output's values say against its limits.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub n: usize,
    pub mean: f64,
    /// The standard deviation (n − 1), `None` for fewer than two values.
    pub sd: Option<f64>,
    /// The percentiles of [`PERCENTS`], in order.
    pub percentiles: [f64; 5],
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    /// The share below the lower limit and above the upper one (0 to 1), when given.
    pub below: Option<f64>,
    pub above: Option<f64>,
    /// (USL − LSL) / 6s, with both limits and some spread.
    pub pp: Option<f64>,
    /// The smaller of (USL − mean) / 3s and (mean − LSL) / 3s, from the limits given.
    pub ppk: Option<f64>,
}

impl Summary {
    pub fn ppm_below(&self) -> Option<f64> {
        self.below.map(|share| share * 1e6)
    }
    pub fn ppm_above(&self) -> Option<f64> {
        self.above.map(|share| share * 1e6)
    }
    /// Parts per million beyond either limit, when at least one is given.
    pub fn ppm_total(&self) -> Option<f64> {
        match (self.below, self.above) {
            (None, None) => None,
            (below, above) => Some((below.unwrap_or(0.0) + above.unwrap_or(0.0)) * 1e6),
        }
    }
}

/// A simulation's results.
#[derive(Clone, Debug, PartialEq)]
pub struct Simulation {
    pub output: String,
    pub inputs: Vec<Input>,
    pub runs: usize,
    pub seed: u32,
    /// Runs whose formula gave no number.
    pub missing: usize,
    /// The output's values with a number, in run order.
    pub values: Vec<f64>,
    pub summary: Summary,
    /// Each input's contribution, in the inputs' order.
    pub contributions: Vec<Contribution>,
}

/// What stops a simulation, in words for the person.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    NoInputs,
    TooManyInputs,
    Unnamed(usize),
    BadName(String),
    Twice(String),
    NoDistribution(String),
    BadParameters(String, Distribution),
    Runs,
    Seed,
    Limits,
    NoFormula,
    UnknownName(String),
    Formula(usize),
    Text,
    NoNumbers,
}

impl Problem {
    pub fn message(&self, lang: &str) -> String {
        let es = lang == "es";
        let pick = |en: String, sp: String| if es { sp } else { en };
        match self {
            Problem::NoInputs => pick(
                "Add at least one input, with its name, its distribution and its parameters.".into(),
                "Agregue al menos una entrada, con su nombre, su distribución y sus parámetros.".into(),
            ),
            Problem::TooManyInputs => pick(
                format!("A simulation takes at most {MAX_INPUTS} inputs."),
                format!("Una simulación admite a lo más {MAX_INPUTS} entradas."),
            ),
            Problem::Unnamed(row) => pick(
                format!("Input row {row} has parameters but no name."),
                format!("La fila de entrada {row} tiene parámetros, pero no nombre."),
            ),
            Problem::BadName(name) => pick(
                format!(
                    "“{name}” cannot name an input: use letters, digits and _, starting with a letter, and not the name of a function, C1, C2 or ans."
                ),
                format!(
                    "«{name}» no sirve como nombre de entrada: use letras, dígitos y _, empezando con una letra, y no el nombre de una función, C1, C2 ni ans."
                ),
            ),
            Problem::Twice(name) => pick(format!("Two inputs are named “{name}”."), format!("Dos entradas se llaman «{name}».")),
            Problem::NoDistribution(name) => {
                pick(format!("Choose a distribution for “{name}”."), format!("Elija una distribución para «{name}»."))
            }
            Problem::BadParameters(name, distribution) => match distribution {
                Distribution::Normal => pick(
                    format!("“{name}” needs a mean and a standard deviation above 0."),
                    format!("«{name}» necesita una media y una desviación estándar mayor que 0."),
                ),
                Distribution::Uniform => pick(
                    format!("“{name}” needs a lower value below its upper value."),
                    format!("«{name}» necesita un valor inferior menor que su valor superior."),
                ),
                Distribution::Triangular => pick(
                    format!(
                        "“{name}” needs a lower value, a most likely value and an upper value in that order, the lower below the upper."
                    ),
                    format!(
                        "«{name}» necesita un valor inferior, uno más probable y uno superior en ese orden, el inferior menor que el superior."
                    ),
                ),
                Distribution::Lognormal => pick(
                    format!("“{name}” needs a location and a scale above 0; the threshold may be left blank."),
                    format!("«{name}» necesita una ubicación y una escala mayor que 0; el umbral puede quedar en blanco."),
                ),
            },
            Problem::Runs => pick(
                "The runs must be a whole number from 10 to 1,000,000.".into(),
                "Las corridas deben ser un número entero de 10 a 1 000 000.".into(),
            ),
            Problem::Seed => pick(
                "The seed must be a whole number from 1 to 4,294,967,295.".into(),
                "La semilla debe ser un número entero de 1 a 4 294 967 295.".into(),
            ),
            Problem::Limits => pick(
                "The lower specification limit must be below the upper one.".into(),
                "El límite inferior de especificación debe ser menor que el superior.".into(),
            ),
            Problem::NoFormula => pick(
                "Write the output's formula, such as Gap = Housing - Shaft.".into(),
                "Escriba la fórmula de la salida, como Holgura = Alojamiento - Eje.".into(),
            ),
            Problem::UnknownName(name) => pick(
                format!("The formula names “{name}”, which is not one of the inputs."),
                format!("La fórmula nombra «{name}», que no es una de las entradas."),
            ),
            Problem::Formula(at) => pick(
                format!("The formula cannot be read near character {at}."),
                format!("La fórmula no se puede leer cerca del carácter {at}."),
            ),
            Problem::Text => pick("The formula gives text, not numbers.".into(), "La fórmula da texto, no números.".into()),
            Problem::NoNumbers => pick(
                "The formula gives no number for any run: check it for a square root of a negative or a division by 0.".into(),
                "La fórmula no da número en ninguna corrida: revise si saca raíz de un negativo o divide entre 0.".into(),
            ),
        }
    }
}

/// Whether a name can be a formula variable: a letter or _ first, then letters, digits and _, and
/// not a function, a keyword, `ans` or a column label.
fn is_variable_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else { return false };
    (first.is_alphabetic() || first == '_') && chars.all(|c| c.is_alphanumeric() || c == '_') && !is_reserved_name(name)
}

fn is_blank(row: &Js) -> bool {
    txt(row, "name").trim().is_empty() && ["p1", "p2", "p3"].iter().all(|key| num(row, key).is_none())
}

/// The inputs of the tool's data, checked.
pub fn read_inputs(data: &Js) -> Result<Vec<Input>, Problem> {
    let mut inputs: Vec<Input> = Vec::new();
    for (i, row) in rows(data, "inputs").iter().enumerate() {
        if is_blank(row) {
            continue;
        }
        let name = txt(row, "name").trim().to_owned();
        if name.is_empty() {
            return Err(Problem::Unnamed(i + 1));
        }
        if !is_variable_name(&name) {
            return Err(Problem::BadName(name));
        }
        if inputs.iter().any(|input| input.name.to_lowercase() == name.to_lowercase()) {
            return Err(Problem::Twice(name));
        }
        let Some(distribution) = Distribution::parse(txt(row, "distribution")) else { return Err(Problem::NoDistribution(name)) };
        let (p1, p2, p3) = (num(row, "p1"), num(row, "p2"), num(row, "p3"));
        let params = match (distribution, p1, p2, p3) {
            (Distribution::Normal, Some(mean), Some(sd), _) if sd > 0.0 => [mean, sd, 0.0],
            (Distribution::Uniform, Some(lower), Some(upper), _) if lower < upper && (upper - lower).is_finite() => [lower, upper, 0.0],
            (Distribution::Triangular, Some(lower), Some(mode), Some(upper))
                if lower <= mode && mode <= upper && lower < upper && (upper - lower).is_finite() =>
            {
                [lower, mode, upper]
            }
            (Distribution::Lognormal, Some(location), Some(scale), threshold) if scale > 0.0 => [location, scale, threshold.unwrap_or(0.0)],
            _ => return Err(Problem::BadParameters(name, distribution)),
        };
        inputs.push(Input { name, distribution, params });
        if inputs.len() > MAX_INPUTS {
            return Err(Problem::TooManyInputs);
        }
    }
    if inputs.is_empty() {
        return Err(Problem::NoInputs);
    }
    Ok(inputs)
}

/// The triangular distribution's value at the probability u, by inverting its distribution
/// function: a + √(u(b − a)(c − a)) up to the mode c, b − √((1 − u)(b − a)(b − c)) after it.
pub fn triangular_quantile(u: f64, lower: f64, mode: f64, upper: f64) -> f64 {
    let width = upper - lower;
    if u * width < mode - lower { lower + (u * width * (mode - lower)).sqrt() } else { upper - ((1.0 - u) * width * (upper - mode)).sqrt() }
}

/// An input's generator and sampler, which keep their state from block to block.
struct Stream {
    random: SeededRandom,
    draw: Sampler,
}

fn stream(input: &Input, seed: u32) -> Stream {
    let [a, b, c] = input.params;
    let draw: Sampler = match input.distribution {
        Distribution::Normal => DistributionId::Normal.spec().sampler(&[a, b]).expect("two parameters"),
        Distribution::Uniform => DistributionId::Uniform.spec().sampler(&[a, b]).expect("two parameters"),
        Distribution::Lognormal => DistributionId::Lognormal.spec().sampler(&[a, b, c]).expect("three parameters"),
        Distribution::Triangular => Box::new(move |random: &mut dyn Random| triangular_quantile(random.next(), a, b, c)),
    };
    Stream { random: create_random(seed), draw }
}

/// Co-moments of an input and the output, merged block by block (Chan, Golub and LeVeque's
/// pairwise update), so a million runs keep their digits.
#[derive(Clone, Copy, Default)]
struct Moments {
    n: f64,
    mean_x: f64,
    mean_y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
}

impl Moments {
    fn of(xs: &[f64], ys: &[f64]) -> Moments {
        let n = xs.len() as f64;
        if xs.is_empty() {
            return Moments::default();
        }
        let mean_x = xs.iter().sum::<f64>() / n;
        let mean_y = ys.iter().sum::<f64>() / n;
        let mut m = Moments { n, mean_x, mean_y, ..Moments::default() };
        for (x, y) in xs.iter().zip(ys) {
            let (dx, dy) = (x - mean_x, y - mean_y);
            m.xx += dx * dx;
            m.yy += dy * dy;
            m.xy += dx * dy;
        }
        m
    }

    fn merge(self, other: Moments) -> Moments {
        if self.n == 0.0 {
            return other;
        }
        if other.n == 0.0 {
            return self;
        }
        let n = self.n + other.n;
        let (dx, dy) = (other.mean_x - self.mean_x, other.mean_y - self.mean_y);
        let w = self.n * other.n / n;
        Moments {
            n,
            mean_x: self.mean_x + dx * other.n / n,
            mean_y: self.mean_y + dy * other.n / n,
            xx: self.xx + other.xx + dx * dx * w,
            yy: self.yy + other.yy + dy * dy * w,
            xy: self.xy + other.xy + dx * dy * w,
        }
    }

    fn correlation(&self) -> Option<f64> {
        let r = self.xy / (self.xx.sqrt() * self.yy.sqrt());
        (self.xx > 0.0 && self.yy > 0.0 && r.is_finite()).then_some(r.clamp(-1.0, 1.0))
    }
}

/// The percentile p (in percent) of sorted values, by linear interpolation at rank p·(n − 1)/100.
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    let Some(last) = sorted.len().checked_sub(1) else { return f64::NAN };
    let h = p / 100.0 * last as f64;
    let lo = (h.floor() as usize).min(last);
    let hi = (lo + 1).min(last);
    sorted[lo] + (h - lo as f64) * (sorted[hi] - sorted[lo])
}

/// The summary of values against the limits.
pub fn summarize(values: &[f64], lsl: Option<f64>, usl: Option<f64>) -> Summary {
    let n = values.len();
    let count = n as f64;
    // The mean in two passes: the second adds the mean of the departures from the first.
    let first = values.iter().sum::<f64>() / count;
    let mean = first + values.iter().map(|x| x - first).sum::<f64>() / count;
    let sd = (n >= 2).then(|| (values.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (count - 1.0)).sqrt());
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let percentiles = PERCENTS.map(|p| percentile(&sorted, p));
    let below = lsl.map(|limit| values.iter().filter(|x| **x < limit).count() as f64 / count);
    let above = usl.map(|limit| values.iter().filter(|x| **x > limit).count() as f64 / count);
    let spread = sd.filter(|s| *s > 0.0);
    let pp = match (lsl, usl, spread) {
        (Some(lo), Some(hi), Some(s)) => Some((hi - lo) / (6.0 * s)),
        _ => None,
    };
    let ppk = spread.and_then(|s| {
        let sides = [lsl.map(|lo| (mean - lo) / (3.0 * s)), usl.map(|hi| (hi - mean) / (3.0 * s))];
        sides.into_iter().flatten().reduce(f64::min)
    });
    Summary { n, mean, sd, percentiles, lsl, usl, below, above, pp, ppk }
}

fn whole_in(value: Option<f64>, default: f64, lo: f64, hi: f64) -> Option<f64> {
    let value = value.unwrap_or(default);
    (value.fract() == 0.0 && (lo..=hi).contains(&value)).then_some(value)
}

/// The runs, seed and limits of the tool's data, checked.
fn settings(data: &Js) -> Result<(usize, u32, Option<f64>, Option<f64>), Problem> {
    let runs = whole_in(num(data, "runs"), DEFAULT_RUNS, MIN_RUNS, MAX_RUNS).ok_or(Problem::Runs)?;
    let seed = num(data, "seed").unwrap_or(DEFAULT_SEED);
    if !is_seed(seed) {
        return Err(Problem::Seed);
    }
    let (lsl, usl) = (num(data, "lsl"), num(data, "usl"));
    if let (Some(lo), Some(hi)) = (lsl, usl)
        && lo >= hi
    {
        return Err(Problem::Limits);
    }
    Ok((runs as usize, seed as u32, lsl, usl))
}

fn formula_problem(code: FormulaErrorCode, position: usize, detail: Option<String>) -> Problem {
    match (code, detail) {
        (FormulaErrorCode::Empty, _) => Problem::NoFormula,
        (FormulaErrorCode::UnknownColumn | FormulaErrorCode::UnknownName, Some(name)) => Problem::UnknownName(name),
        _ => Problem::Formula(position + 1),
    }
}

/// A formula as people type it from a drawing or a word processor: the minus sign − (U+2212) read
/// as -, the multiplication sign × as * and the division sign ÷ as /. Each is one character for
/// one, so a position the formula language reports still points at the same character.
pub fn typed_signs(formula: &str) -> String {
    formula
        .chars()
        .map(|c| match c {
            '\u{2212}' => '-',
            '\u{00d7}' => '*',
            '\u{00f7}' => '/',
            other => other,
        })
        .collect()
}

/// The output's name: the formula's `name =`, or the tool's output field.
fn output_name(data: &Js, assigned: Option<String>) -> String {
    let named = txt(data, "output").trim();
    if named.is_empty() { assigned.unwrap_or_default() } else { named.to_owned() }
}

/// Run the simulation of a monte-carlo tool's data.
pub fn run(data: &Js) -> Result<Simulation, Problem> {
    let inputs = read_inputs(data)?;
    let (runs, seed, lsl, usl) = settings(data)?;
    let formula = &typed_signs(txt(data, "formula"));
    if formula.trim().is_empty() {
        return Err(Problem::NoFormula);
    }
    let mut master = create_random(seed);
    // Each input's own seed: a whole number from 1 to 2³² − 1 off the master generator.
    let mut streams: Vec<Stream> = inputs
        .iter()
        .map(|input| {
            let own = (master.next() * MAX_SEED).floor() as u32;
            stream(input, own.max(1))
        })
        .collect();
    let worksheet = Worksheet::default();
    let mut values = Vec::with_capacity(runs);
    let mut moments = vec![Moments::default(); inputs.len()];
    let mut missing = 0;
    let mut assigned = None;
    let mut done = 0;
    while done < runs {
        let size = BLOCK.min(runs - done);
        let draws: Vec<Vec<f64>> = streams
            .iter_mut()
            .map(|stream| {
                let Stream { random, draw } = stream;
                (0..size).map(|_| draw(random)).collect()
            })
            .collect();
        let variables: Vec<(String, FormulaValue)> = inputs
            .iter()
            .zip(&draws)
            .map(|(input, column)| {
                let values = column.iter().map(|x| Some(Value::Number(*x))).collect();
                (input.name.clone(), FormulaValue { kind: ColumnType::Numeric, values, scalar: false })
            })
            .collect();
        let result = calculate(formula, &worksheet, &variables, &code_points)
            .map_err(|error| formula_problem(error.code, error.position, error.detail))?;
        if result.value.kind == ColumnType::Text {
            return Err(Problem::Text);
        }
        assigned = result.name;
        let out: Vec<Option<f64>> = (0..size)
            .map(|i| {
                let cell = if result.value.scalar { result.value.values.first() } else { result.value.values.get(i) };
                match cell {
                    Some(Some(Value::Number(x))) if x.is_finite() => Some(*x),
                    _ => None,
                }
            })
            .collect();
        let kept: Vec<usize> = (0..size).filter(|i| out[*i].is_some()).collect();
        let ys: Vec<f64> = kept.iter().map(|i| out[*i].unwrap_or_default()).collect();
        for (m, column) in moments.iter_mut().zip(&draws) {
            let xs: Vec<f64> = kept.iter().map(|i| column[*i]).collect();
            *m = m.merge(Moments::of(&xs, &ys));
        }
        missing += size - kept.len();
        values.extend(ys);
        done += size;
    }
    if values.is_empty() {
        return Err(Problem::NoNumbers);
    }
    let summary = summarize(&values, lsl, usl);
    let correlations: Vec<Option<f64>> = moments.iter().map(Moments::correlation).collect();
    let total: f64 = correlations.iter().flatten().map(|r| r * r).sum();
    let contributions = inputs
        .iter()
        .zip(&correlations)
        .map(|(input, r)| Contribution {
            name: input.name.clone(),
            correlation: *r,
            percent: (total > 0.0).then(|| 100.0 * r.map_or(0.0, |r| r * r) / total),
        })
        .collect();
    Ok(Simulation { output: output_name(data, assigned), inputs, runs, seed, missing, values, summary, contributions })
}

/// The simulation of a monte-carlo tool's data, or what stops it, in English.
pub fn simulate(data: &Js) -> Result<Simulation, String> {
    simulate_in(data, "en")
}

/// The simulation, or what stops it in the language given ("en" or "es").
pub fn simulate_in(data: &Js, lang: &str) -> Result<Simulation, String> {
    run(data).map_err(|problem| problem.message(lang))
}

type Cached = Result<Rc<Simulation>, Problem>;

thread_local! {
    /// The last simulation and what it was run on, so the tool's computed fields, its table and
    /// its drawing share one run.
    static LAST: RefCell<Option<(String, Cached)>> = const { RefCell::new(None) };
}

/// What a simulation depends on, as a key.
fn key(data: &Js) -> String {
    let field = |name: &str| format!("{:?}", data.get(name));
    ["inputs", "formula", "output", "runs", "seed", "lsl", "usl"].map(field).join("\u{1}")
}

/// The simulation of the tool's data, run once for the same data and kept.
pub fn simulated(data: &Js) -> Result<Rc<Simulation>, Problem> {
    let key = key(data);
    if let Some(found) = LAST.with(|last| last.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, result)| result.clone())) {
        return found;
    }
    let result = run(data).map(Rc::new);
    LAST.with(|last| *last.borrow_mut() = Some((key, result.clone())));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    fn js(text: &str) -> Js {
        json::parse(text).unwrap()
    }

    #[test]
    fn percentiles_interpolate_between_order_statistics() {
        // Sorted 1, 2, 3, 4, 5: rank p·4/100. The median is the 3rd value, 3; the 2.5th percentile
        // is at rank 0.1, 1 + 0.1·(2 − 1) = 1.1; the 97.5th at rank 3.9, 4 + 0.9·1 = 4.9.
        let sorted = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(percentile(&sorted, 50.0), 3.0);
        assert!((percentile(&sorted, 2.5) - 1.1).abs() < 1e-12);
        assert!((percentile(&sorted, 97.5) - 4.9).abs() < 1e-12);
        assert_eq!(percentile(&sorted, 0.0), 1.0);
        assert_eq!(percentile(&sorted, 100.0), 5.0);
        assert_eq!(percentile(&[7.0], 99.865), 7.0);
        assert!(percentile(&[], 50.0).is_nan());
    }

    #[test]
    fn the_summary_is_worked_out_by_hand() {
        // Values 2, 4, 4, 4, 5, 5, 7, 9: mean 40/8 = 5; squared departures 9, 1, 1, 1, 0, 0, 4, 16 = 32,
        // s² = 32/7, s = 2.13809. LSL 3: one value below (2), 1/8 = 0.125, 125,000 PPM; USL 8: one
        // above (9), 0.125. Pp = (8 − 3)/(6·2.13809) = 0.389756; Ppk = min((5 − 3), (8 − 5))/(3·2.13809)
        // = 2/6.41427 = 0.311805.
        let values = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let s = summarize(&values, Some(3.0), Some(8.0));
        let sd = (32.0f64 / 7.0).sqrt();
        assert_eq!(s.n, 8);
        assert_eq!(s.mean, 5.0);
        assert!((s.sd.unwrap() - sd).abs() < 1e-14);
        assert_eq!((s.below, s.above), (Some(0.125), Some(0.125)));
        assert_eq!(s.ppm_total(), Some(250_000.0));
        assert!((s.pp.unwrap() - 5.0 / (6.0 * sd)).abs() < 1e-14);
        assert!((s.pp.unwrap() - 0.389756).abs() < 1e-6);
        assert!((s.ppk.unwrap() - 0.311805).abs() < 1e-6);
        // Rank p·7: the median at 3.5, 4 + 0.5·(5 − 4) = 4.5.
        assert_eq!(s.percentiles[2], 4.5);
        // A value on a limit is inside; one limit gives Ppk alone: (8 − 5)/(3s).
        let s = summarize(&values, None, Some(9.0));
        assert_eq!((s.below, s.above, s.pp), (None, Some(0.0), None));
        assert!((s.ppk.unwrap() - 4.0 / (3.0 * sd)).abs() < 1e-14);
        assert_eq!(summarize(&values, None, None).ppm_total(), None);
        // No spread: no Pp or Ppk.
        let flat = summarize(&[3.0, 3.0, 3.0], Some(1.0), Some(5.0));
        assert_eq!((flat.sd, flat.pp, flat.ppk), (Some(0.0), None, None));
    }

    #[test]
    fn the_triangular_quantile_inverts_its_distribution() {
        // Lower 0, mode 1, upper 4: F(1) = (1 − 0)/(4 − 0) = 0.25, so u = 0.25 gives the mode; u = 0.01
        // gives √(0.01·4·1) = 0.2; u = 0.5 gives 4 − √(0.5·4·3) = 4 − √6 = 1.55051.
        assert!((triangular_quantile(0.25, 0.0, 1.0, 4.0) - 1.0).abs() < 1e-15);
        assert!((triangular_quantile(0.01, 0.0, 1.0, 4.0) - 0.2).abs() < 1e-15);
        assert!((triangular_quantile(0.5, 0.0, 1.0, 4.0) - (4.0 - 6f64.sqrt())).abs() < 1e-15);
        // A mode at an end: the lower end, u = 0.75 gives 4 − √(0.25·4·4) = 2.
        assert!((triangular_quantile(0.75, 0.0, 0.0, 4.0) - 2.0).abs() < 1e-15);
    }

    #[test]
    fn co_moments_merged_by_blocks_give_the_correlation_of_all() {
        // x = 1..6 and y = 2, 1, 4, 3, 6, 5: means 3.5 and 3.5; Σdx² = 17.5, Σdy² = 17.5,
        // Σdxdy = (−2.5)(−1.5) + (−1.5)(−2.5) + (−0.5)(0.5) + (0.5)(−0.5) + (1.5)(2.5) + (2.5)(1.5)
        // = 3.75 + 3.75 − 0.25 − 0.25 + 3.75 + 3.75 = 14.5; r = 14.5/17.5 = 0.828571.
        let xs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let ys = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0];
        let whole = Moments::of(&xs, &ys).correlation().unwrap();
        let merged = Moments::of(&xs[..2], &ys[..2]).merge(Moments::of(&xs[2..], &ys[2..])).correlation().unwrap();
        assert!((whole - 14.5 / 17.5).abs() < 1e-14);
        assert!((merged - whole).abs() < 1e-14);
        assert_eq!(Moments::of(&[1.0, 1.0], &[2.0, 3.0]).correlation(), None);
    }

    fn data(inputs: &str, formula: &str, runs: u32, seed: u32, limits: &str) -> Js {
        js(&format!(
            r#"{{"output":"","formula":{},"runs":{runs},"seed":{seed},{limits}"inputs":[{inputs}]}}"#,
            json::stringify(&Js::String(formula.into()))
        ))
    }

    #[test]
    fn a_sum_of_independent_normals_has_the_sum_of_their_means_and_variances() {
        // X ~ N(10, 1) and Y ~ N(5, 2): X + Y ~ N(15, √5), variance 5. With n = 20,000 runs, the mean's
        // standard error is √(5/20,000) = 0.0158, and the variance's √(2/(n − 1))·5 = 0.0500; each is
        // held within 4 standard errors (0.064 and 0.2), which a fixed seed passes or fails for good.
        // The shares of the variance are 1/5 = 20% and 4/5 = 80%; r² for X has a standard error of
        // about 2r(1 − r²)/√n = 2·0.447·0.8/141 = 0.005, so each share is held within 2 points.
        let data = data(
            r#"{"name":"X","distribution":"normal","p1":10,"p2":1},{"name":"Y","distribution":"normal","p1":5,"p2":2}"#,
            "Z = X + Y",
            20_000,
            12345,
            r#""lsl":null,"usl":null,"#,
        );
        let sim = simulate(&data).unwrap();
        assert_eq!((sim.runs, sim.missing, sim.values.len()), (20_000, 0, 20_000));
        assert_eq!(sim.output, "Z", "named by the formula when the field is blank");
        assert!((sim.summary.mean - 15.0).abs() < 0.064, "{}", sim.summary.mean);
        let variance = sim.summary.sd.unwrap().powi(2);
        assert!((variance - 5.0).abs() < 0.2, "{variance}");
        let shares: Vec<f64> = sim.contributions.iter().map(|c| c.percent.unwrap()).collect();
        assert!((shares[0] - 20.0).abs() < 2.0 && (shares[1] - 80.0).abs() < 2.0, "{shares:?}");
        assert!((shares[0] + shares[1] - 100.0).abs() < 1e-9);
        // The median of a normal is its mean, within about 1.25 standard errors of the mean: 0.1.
        assert!((sim.summary.percentiles[2] - 15.0).abs() < 0.1);
    }

    #[test]
    fn a_product_of_uniforms_matches_its_closed_forms() {
        // U, V ~ U(0, 1) independent, W = UV: E W = 1/4; E W² = (1/3)² = 1/9, so Var W = 1/9 − 1/16 =
        // 7/144 = 0.0486111. P(W ≤ t) = t − t ln t, so P(W < 0.1) = 0.1 + 0.1 ln 10 = 0.330259, and the
        // median solves t − t ln t = 0.5: t = 0.186682. With n = 20,000: the mean's standard error is
        // √(7/144/n) = 0.00156; the variance's √((μ₄ − σ⁴)/n) with μ₄ = E(W − 1/4)⁴ = 1/25 − 1/16 + 1/24
        // − 1/64 + 1/256 = 0.0074479 and σ⁴ = 0.0023630 is 0.000504; the share's √(0.33·0.67/n) =
        // 0.0033; the median's √(0.25/n)/f(m) with density f(m) = −ln m = 1.678 is 0.00211. Each is
        // held within 4 standard errors.
        let data = data(
            r#"{"name":"U","distribution":"uniform","p1":0,"p2":1},{"name":"V","distribution":"uniform","p1":0,"p2":1}"#,
            "U * V",
            20_000,
            7,
            r#""lsl":0.1,"usl":null,"#,
        );
        let sim = simulate(&data).unwrap();
        assert!((sim.summary.mean - 0.25).abs() < 4.0 * 0.00156, "{}", sim.summary.mean);
        assert!((sim.summary.sd.unwrap().powi(2) - 7.0 / 144.0).abs() < 4.0 * 0.000504);
        assert!((sim.summary.below.unwrap() - 0.330259).abs() < 4.0 * 0.0033);
        assert!((sim.summary.percentiles[2] - 0.186682).abs() < 4.0 * 0.00211);
        assert_eq!(sim.summary.above, None);
        assert!(sim.values.iter().all(|w| (0.0..1.0).contains(w)));
        // U and V play the same part: half the variance each, within 2 points.
        assert!((sim.contributions[0].percent.unwrap() - 50.0).abs() < 2.0);
    }

    #[test]
    fn triangular_and_lognormal_inputs_have_their_means() {
        // Triangular (0, 1, 4): mean (0 + 1 + 4)/3 = 5/3, variance (0 + 1 + 16 − 0 − 0 − 4)/18 = 13/18,
        // standard error √(13/18/20,000) = 0.0060. Lognormal (0, 0.5) above a threshold of 2: mean
        // 2 + e^(0.125) = 3.133148, variance (e^0.25 − 1)e^0.25 = 0.365529, standard error 0.0043. Each
        // within 4 standard errors.
        let data = data(
            r#"{"name":"T","distribution":"triangular","p1":0,"p2":1,"p3":4},{"name":"L","distribution":"lognormal","p1":0,"p2":0.5,"p3":2}"#,
            "T",
            20_000,
            99,
            "",
        );
        let sim = simulate(&data).unwrap();
        assert!((sim.summary.mean - 5.0 / 3.0).abs() < 4.0 * 0.0060, "{}", sim.summary.mean);
        assert!(sim.values.iter().all(|x| (0.0..=4.0).contains(x)));
        let data = data_with_formula(&data, "L");
        let sim = simulate(&data).unwrap();
        assert!((sim.summary.mean - (2.0 + 0.125f64.exp())).abs() < 4.0 * 0.0043, "{}", sim.summary.mean);
        assert!(sim.values.iter().all(|x| *x > 2.0));
    }

    #[test]
    fn the_minus_and_times_signs_read_as_the_formula_language_s() {
        let inputs =
            r#"{"name":"Housing","distribution":"normal","p1":10,"p2":0.1},{"name":"Shaft","distribution":"normal","p1":9,"p2":0.1}"#;
        let plain = run(&data(inputs, "Gap = (Housing - Shaft) * 2 / 4", 500, 7, "")).unwrap();
        let typed = run(&data(inputs, "Gap = (Housing \u{2212} Shaft) \u{00d7} 2 \u{00f7} 4", 500, 7, "")).unwrap();
        assert_eq!(plain.values, typed.values);
        assert_eq!(typed_signs("a \u{2212} b"), "a - b");
        // A position past a sign still points at the same character.
        let at = |formula: &str| match run(&data(inputs, formula, 10, 1, "")).unwrap_err() {
            Problem::Formula(at) => at,
            other => panic!("{other:?}"),
        };
        assert_eq!(at("Housing \u{2212} Shaft )"), at("Housing - Shaft )"));
    }

    fn data_with_formula(data: &Js, formula: &str) -> Js {
        let Js::Object(fields) = data else { unreachable!() };
        Js::Object(fields.iter().map(|(k, v)| (k.clone(), if k == "formula" { Js::String(formula.into()) } else { v.clone() })).collect())
    }

    #[test]
    fn the_same_seed_gives_the_same_numbers() {
        let inputs = r#"{"name":"A","distribution":"normal","p1":0,"p2":1},{"name":"B","distribution":"triangular","p1":1,"p2":2,"p3":5}"#;
        let one = simulate(&data(inputs, "A + B", 25_000, 42, "")).unwrap();
        let two = simulate(&data(inputs, "A + B", 25_000, 42, "")).unwrap();
        assert_eq!(one, two);
        let other = simulate(&data(inputs, "A + B", 25_000, 43, "")).unwrap();
        assert_ne!(one.values, other.values);
        // An input's draws do not depend on the inputs after it, nor on the runs (the blocks): A alone
        // in 25,000 runs starts as it did beside B; its first 12,000 runs are the same.
        let alone = simulate(&data(r#"{"name":"A","distribution":"normal","p1":0,"p2":1}"#, "A", 12_000, 42, "")).unwrap();
        let a_beside_b = simulate(&data(inputs, "A", 25_000, 42, "")).unwrap();
        assert_eq!(alone.values[..], a_beside_b.values[..12_000]);
        // The cache gives the same run.
        let cached = simulated(&data(inputs, "A + B", 25_000, 42, "")).unwrap();
        assert_eq!(*cached, one);
        assert!(Rc::ptr_eq(&cached, &simulated(&data(inputs, "A + B", 25_000, 42, "")).unwrap()));
    }

    #[test]
    fn runs_without_a_number_are_missing() {
        // SQRT(X) for X ~ N(0, 1): about half the runs are negative and give no number.
        let sim = simulate(&data(r#"{"name":"X","distribution":"normal","p1":0,"p2":1}"#, "SQRT(X)", 1000, 3, "")).unwrap();
        assert_eq!(sim.missing + sim.values.len(), 1000);
        assert!((400..600).contains(&sim.missing), "{}", sim.missing);
        // A constant formula repeats in every run.
        let sim = simulate(&data(r#"{"name":"X","distribution":"normal","p1":0,"p2":1}"#, "2.5", 10, 3, "")).unwrap();
        assert_eq!(sim.values, vec![2.5; 10]);
        assert_eq!(sim.contributions[0].percent, None);
    }

    #[test]
    fn what_stops_a_simulation_is_said() {
        let normal = r#"{"name":"X","distribution":"normal","p1":0,"p2":1}"#;
        let fail =
            |inputs: &str, formula: &str, runs: u32, seed: u32, limits: &str| run(&data(inputs, formula, runs, seed, limits)).unwrap_err();
        assert_eq!(fail("", "1", 100, 1, ""), Problem::NoInputs);
        assert_eq!(fail(r#"{"name":"","p1":0,"p2":1}"#, "1", 100, 1, ""), Problem::Unnamed(1));
        assert_eq!(fail(r#"{"name":"C1","distribution":"normal","p1":0,"p2":1}"#, "C1", 100, 1, ""), Problem::BadName("C1".into()));
        assert_eq!(fail(r#"{"name":"mean","distribution":"normal","p1":0,"p2":1}"#, "1", 100, 1, ""), Problem::BadName("mean".into()));
        assert_eq!(fail(r#"{"name":"a b","distribution":"normal","p1":0,"p2":1}"#, "1", 100, 1, ""), Problem::BadName("a b".into()));
        assert_eq!(fail(&format!("{normal},{}", normal.replace('X', "x")), "1", 100, 1, ""), Problem::Twice("x".into()));
        assert_eq!(fail(r#"{"name":"X","p1":0,"p2":1}"#, "X", 100, 1, ""), Problem::NoDistribution("X".into()));
        assert_eq!(
            fail(r#"{"name":"X","distribution":"normal","p1":0,"p2":0}"#, "X", 100, 1, ""),
            Problem::BadParameters("X".into(), Distribution::Normal)
        );
        assert_eq!(
            fail(r#"{"name":"X","distribution":"uniform","p1":2,"p2":1}"#, "X", 100, 1, ""),
            Problem::BadParameters("X".into(), Distribution::Uniform)
        );
        assert_eq!(
            fail(r#"{"name":"X","distribution":"triangular","p1":0,"p2":5,"p3":4}"#, "X", 100, 1, ""),
            Problem::BadParameters("X".into(), Distribution::Triangular)
        );
        assert_eq!(
            fail(r#"{"name":"X","distribution":"lognormal","p1":0}"#, "X", 100, 1, ""),
            Problem::BadParameters("X".into(), Distribution::Lognormal)
        );
        assert_eq!(fail(normal, "X", 5, 1, ""), Problem::Runs);
        assert_eq!(fail(normal, "X", 2_000_000, 1, ""), Problem::Runs);
        assert_eq!(fail(normal, "X", 100, 0, ""), Problem::Seed);
        assert_eq!(fail(normal, "X", 100, 1, r#""lsl":5,"usl":5,"#), Problem::Limits);
        assert_eq!(fail(normal, "  ", 100, 1, ""), Problem::NoFormula);
        assert_eq!(fail(normal, "X + Y", 100, 1, ""), Problem::UnknownName("Y".into()));
        // "*" is a missing value, so the 2 after it is the first thing that cannot be read: character 7.
        assert_eq!(fail(normal, "X + * 2", 100, 1, ""), Problem::Formula(7));
        assert_eq!(fail(normal, r#""text""#, 100, 1, ""), Problem::Text);
        assert_eq!(fail(normal, "1/0", 100, 1, ""), Problem::NoNumbers);
        // Defaults: blank runs are 10,000 and a blank seed is 1.
        let sim = simulate(&js(r#"{"formula":"X","inputs":[{"name":"X","distribution":"normal","p1":0,"p2":1}]}"#)).unwrap();
        assert_eq!((sim.runs, sim.seed), (10_000, 1));
        // Every problem has words in both languages.
        for problem in [Problem::NoInputs, Problem::Formula(3), Problem::BadParameters("X".into(), Distribution::Triangular)] {
            assert!(!problem.message("en").is_empty() && problem.message("en") != problem.message("es"));
        }
        assert!(simulate_in(&data(normal, "", 100, 1, ""), "es").unwrap_err().starts_with("Escriba"));
    }
}
