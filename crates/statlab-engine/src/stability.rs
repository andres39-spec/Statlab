//! Stat › Reliability/Survival › Stability study (P11): the shelf life of a product whose response
//! drifts with time, from batches measured over time, as the ICH guideline Q1E (Evaluation of
//! Stability Data, 2003) and Chow, Statistical Design and Analysis of Stability Studies (Chapman and
//! Hall/CRC, 2007) work it: the longest time over which a confidence bound of the line stays within
//! the specification.
//!
//! - Fixed batches: whether the batches may share a slope, and then an intercept, by the F tests
//!   against the error of the model in which each has its own line, each at the level α (0.25 by
//!   default, since pooling lines that differ gives too long a life); the first test significant
//!   stops the pooling. The bound is that of the mean, ŷ − t·s·√h, or of the percentile that leaves
//!   a given percent of the units inside, ŷ − t′·s·√h with t′ the noncentral t's quantile, exactly;
//!   the study's shelf life is the shortest batch's.
//! - Random batches: a sample of all the batches to come, y = β₀ + β₁x + bᵢ + dᵢx + ε, by restricted
//!   maximum likelihood; the components for the slopes, and then for the batches, are left out when
//!   their likelihood-ratio tests, each half a chi-square's chance since a variance cannot go below 0,
//!   are not significant at α. The bound is that of the percentile of the units of every batch,
//!   its variance's degrees of freedom by Satterthwaite's method; without components it is the
//!   fixed study's of one line.
//! - Two limits split the error between them unless the response is known to only fall or only rise.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::Dd;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::t_quantile;
use statlab_core::stability::{Batch, Crossing, Line, Lines, Random, Standing, factor, first_crossing, lines, mean_crossing, random};

use crate::EngineError;

/// The most rows and batches.
pub const MOST_ROWS: usize = 100_000;
pub const MOST_BATCHES: usize = 100;
/// The points of the bound's curve.
const POINTS: usize = 41;
/// How much of 1 must be left of a row's 1 − h for its residual to be standardized.
const LEVERAGE_ONE: f64 = 1e-10;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StabilityInput {
    pub response: Vec<Option<f64>>,
    pub time: Vec<Option<f64>>,
    /// Each row's batch, by its place among the names; none without batches.
    #[serde(default)]
    pub batch: Option<Vec<Option<usize>>>,
    #[serde(default)]
    pub names: Vec<String>,
    /// The batches as a random sample.
    #[serde(default)]
    pub random: bool,
    #[serde(default)]
    pub lower: Option<f64>,
    #[serde(default)]
    pub upper: Option<f64>,
    /// "either", "falls" or "rises": which way the response is known to go, with two limits.
    pub change: String,
    /// The percent of the units to keep inside; none for the mean.
    #[serde(default)]
    pub percent: Option<f64>,
    /// In percent.
    pub level: f64,
    pub alpha: f64,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}

/// A limit to test: its value in the units worked in, and which side it is on.
#[derive(Clone, Copy)]
struct Limit {
    value: f64,
    upper: bool,
}

/// The rows by batch, in units of powers of two.
struct Study {
    batches: Vec<Batch>,
    names: Vec<String>,
    /// Each row kept: its place in the worksheet from 1, its batch and its place there.
    rows: Vec<(usize, usize, usize)>,
    limits: Vec<Limit>,
    /// Powers of two that give the values their own units back.
    y: i32,
    x: i32,
    /// The chance of a miss on each side, and the percentile's normal score.
    miss: f64,
    score: f64,
}

fn power(largest: f64) -> i32 {
    if largest > 0.0 { largest.log2().ceil().clamp(-1070.0, 1023.0) as i32 } else { 0 }
}

impl Study {
    fn new(input: &StabilityInput) -> Result<Study, EngineError> {
        if !(input.level >= 50.0 && input.level < 100.0) {
            return Err(err("The confidence level must be at least 50% and below 100%."));
        }
        if !(0.0..=1.0).contains(&input.alpha) {
            return Err(err("The level for pooling the batches must be from 0 to 1."));
        }
        if input.percent.is_some_and(|p| !(p > 50.0 && p < 100.0)) {
            return Err(err("The percent to keep within the limits must be above 50 and below 100."));
        }
        if input.random && input.percent.is_none() {
            return Err(err("Random batches need the percent of the units to keep within the limits, such as 95."));
        }
        let given = |limit: Option<f64>| limit.is_none_or(f64::is_finite);
        if !given(input.lower) || !given(input.upper) || (input.lower.is_none() && input.upper.is_none()) {
            return Err(err("Give a lower specification limit, an upper one or both."));
        }
        if let (Some(low), Some(high)) = (input.lower, input.upper)
            && low >= high
        {
            return Err(err("The lower limit must be below the upper limit."));
        }
        let n = input.response.len();
        if input.time.len() != n || input.batch.as_ref().is_some_and(|b| b.len() != n) {
            return Err(err("The columns must have the same number of rows."));
        }
        if n > MOST_ROWS {
            return Err(err("A stability study takes at most 100,000 rows."));
        }
        let names = if input.batch.is_some() { input.names.clone() } else { vec![String::new()] };
        let mut batches = vec![Batch::default(); names.len()];
        let mut rows = Vec::new();
        for i in 0..n {
            let (Some(y), Some(x)) = (input.response[i], input.time[i]) else { continue };
            let Some(k) = input.batch.as_ref().map_or(Some(0), |batch| batch[i]) else { continue };
            if !y.is_finite() || !x.is_finite() {
                return Err(err("The values must be numbers a double can hold."));
            }
            if x < 0.0 {
                return Err(err(format!("In row {}, the time must be 0 or more.", i + 1)));
            }
            let batch: &mut Batch = batches.get_mut(k).ok_or_else(|| err("A row names a batch that is not in the list."))?;
            rows.push((i + 1, k, batch.x.len()));
            batch.x.push(x);
            batch.y.push(y);
        }
        // Batches with no complete row are left out.
        let mut place = vec![0; batches.len()];
        let mut kept = 0;
        for (k, batch) in batches.iter().enumerate() {
            place[k] = kept;
            kept += usize::from(!batch.x.is_empty());
        }
        rows.iter_mut().for_each(|row| row.1 = place[row.1]);
        let names: Vec<String> = names.into_iter().zip(&batches).filter(|(_, b)| !b.x.is_empty()).map(|(name, _)| name).collect();
        batches.retain(|batch| !batch.x.is_empty());
        if batches.len() > MOST_BATCHES {
            return Err(err("A stability study takes at most 100 batches."));
        }
        for (name, batch) in names.iter().zip(&batches) {
            if batch.x.iter().all(|x| *x == batch.x[0]) {
                return Err(if input.batch.is_some() {
                    err(format!("Batch {} needs values at two different times at least.", name))
                } else {
                    err("The study needs values at two different times at least.")
                });
            }
        }
        let used = if input.random { 2 } else { 2 * batches.len() };
        if batches.is_empty() || rows.len() <= used {
            return Err(err("There are too few values to tell the lines from the scatter: measure the batches at more times."));
        }
        if input.random && batches.len() < 3 {
            return Err(err("Random batches need three batches at least: take these as fixed."));
        }
        let most = |v: &dyn Fn(&Batch) -> f64| batches.iter().map(v).fold(0.0_f64, f64::max);
        let largest = |v: &[f64]| v.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        let limit = |v: Option<f64>| v.map_or(0.0, f64::abs);
        let y = power(most(&|b| largest(&b.y)).max(limit(input.lower)).max(limit(input.upper)));
        let x = power(most(&|b| largest(&b.x)));
        for batch in &mut batches {
            batch.x.iter_mut().for_each(|v| *v = ldexp(*v, -x));
            batch.y.iter_mut().for_each(|v| *v = ldexp(*v, -y));
        }
        let both = input.lower.is_some() && input.upper.is_some();
        let change = match input.change.as_str() {
            way @ ("either" | "falls" | "rises") => way,
            _ => return Err(err("The response changes either way, only falls or only rises.")),
        };
        let miss = (100.0 - input.level) / 100.0;
        let mut limits = Vec::new();
        if let Some(low) = input.lower.filter(|_| !both || change != "rises") {
            limits.push(Limit { value: ldexp(low, -y), upper: false });
        }
        if let Some(high) = input.upper.filter(|_| !both || change != "falls") {
            limits.push(Limit { value: ldexp(high, -y), upper: true });
        }
        let score = input.percent.map_or(0.0, |p| -statlab_core::pymath::normal_inv_cdf((100.0 - p) / 100.0));
        let miss = miss / limits.len() as f64;
        Ok(Study { batches, names, rows, limits, y, x, miss, score })
    }

    /// The bound's distance from the line at a time in units of the line's standard error.
    fn reach(&self, bound: &Bound, x: f64) -> f64 {
        let (_, se, all, df) = bound.at(x);
        if se == 0.0 { 0.0 } else { factor(df, self.score * all / se, self.miss) * se }
    }

    fn crossing(&self, bound: &Bound, limit: Limit) -> Crossing {
        if let Bound::Line { line, spread, df } = bound
            && (self.score == 0.0 || spread.to_f64() == 0.0)
        {
            return mean_crossing(line, *spread, -t_quantile(self.miss, *df), limit.value, limit.upper);
        }
        let largest = self.batches.iter().flat_map(|b| &b.x).fold(0.0_f64, |m, x| m.max(*x));
        let standing = |x: f64| {
            let (mean, se, all, df) = bound.at(x);
            let gap = if limit.upper { limit.value - mean } else { mean - limit.value };
            Standing { gap: gap / se, df, shift: self.score * all / se }
        };
        first_crossing(standing, self.miss, largest / 20.0)
    }

    /// The first limit a bound meets, and the time in the data's units.
    fn shelf(&self, bound: &Bound) -> Shelf {
        let mut out = Shelf { state: "never", life: None, limit: None };
        for limit in &self.limits {
            let side = if limit.upper { "upper" } else { "lower" };
            match self.crossing(bound, *limit) {
                Crossing::Outside => return Shelf { state: "outside", life: None, limit: Some(side) },
                Crossing::At(x) if out.life.is_none_or(|life| x < life) => out = Shelf { state: "found", life: Some(x), limit: Some(side) },
                _ => {}
            }
        }
        out
    }

    /// Where a line itself meets a limit after time 0.
    fn line_meets(&self, line: &Line) -> Option<f64> {
        self.limits
            .iter()
            .filter_map(|limit| match mean_crossing(line, Dd::ZERO, 0.0, limit.value, limit.upper) {
                Crossing::At(x) => Some(x),
                _ => None,
            })
            .reduce(f64::min)
    }

    fn time(&self, x: Option<f64>) -> Value {
        x.map_or(Value::Null, |x| finite(ldexp(x, self.x)))
    }

    fn value(&self, y: f64) -> Value {
        finite(ldexp(y, self.y))
    }
}

/// When a bound first meets a limit.
#[derive(Clone, Copy)]
struct Shelf {
    state: &'static str,
    life: Option<f64>,
    limit: Option<&'static str>,
}

/// What a bound is made from.
enum Bound<'a> {
    /// A line with the variance s² and its degrees of freedom.
    Line { line: &'a Line, spread: Dd, df: f64 },
    /// The mean line of random batches.
    Random(&'a Random),
}

impl Bound<'_> {
    /// The mean at a time, its standard error, the standard deviation of a single value there, and
    /// that one's degrees of freedom.
    fn at(&self, x: f64) -> (f64, f64, f64, f64) {
        match self {
            Bound::Line { line, spread, df } => {
                (line.at(x).to_f64(), (*spread * line.variance(x)).sqrt().to_f64(), spread.sqrt().to_f64(), *df)
            }
            Bound::Random(fit) => {
                let (mean, variance, all, df) = fit.at(x);
                (mean, variance.sqrt(), all.sqrt(), df)
            }
        }
    }
}

/// An F test of the sum of squares a model gains over a simpler one.
fn test(term: &str, gained: Dd, df: usize, error: &Lines) -> Value {
    let (ss, df1, df2) = (gained.to_f64().max(0.0), df as f64, error.df as f64);
    let ms = error.error / Dd::new(df2);
    let f = if ms.to_f64() > 0.0 {
        (gained / Dd::new(df1) / ms).to_f64().max(0.0)
    } else if ss > 0.0 {
        f64::INFINITY
    } else {
        f64::NAN
    };
    let p = if f.is_nan() {
        1.0
    } else if f.is_infinite() {
        0.0
    } else {
        statlab_core::incomplete::beta_inc(df2 / 2.0, df1 / 2.0, df2 / (df2 + df1 * f), df1 * f / (df2 + df1 * f), false)
    };
    json!({ "term": term, "df": df, "ss": ss, "ms": ss / df1, "f": finite(f), "p": p })
}

/// The curves of a bound: the line and its bounds at evenly spaced times.
fn curve(study: &Study, bound: &Bound, last: f64) -> Value {
    let xs: Vec<f64> = (0..POINTS).map(|k| last * k as f64 / (POINTS - 1) as f64).collect();
    let mut lower = Vec::new();
    let mut upper = Vec::new();
    for &x in &xs {
        let (mean, reach) = (bound.at(x).0, study.reach(bound, x));
        lower.push(study.value(mean - reach));
        upper.push(study.value(mean + reach));
    }
    let has = |up: bool| study.limits.iter().any(|limit| limit.upper == up);
    json!({
        "xs": xs.iter().map(|x| study.time(Some(*x))).collect::<Vec<_>>(),
        "fit": xs.iter().map(|x| study.value(bound.at(*x).0)).collect::<Vec<_>>(),
        "lower": if has(false) { json!(lower) } else { Value::Null },
        "upper": if has(true) { json!(upper) } else { Value::Null },
    })
}

/// How far to draw: past the last time measured, and the shelf life if it is not too far.
fn last_time(study: &Study, life: Option<f64>) -> f64 {
    let largest = study.batches.iter().flat_map(|b| &b.x).fold(0.0_f64, |m, x| m.max(*x));
    life.map_or(largest, |life| largest.max((1.1 * life).min(3.0 * largest)))
}

/// The whole study's shelf life: the shortest of its lines'.
fn whole(shelves: &[Shelf]) -> (usize, Shelf) {
    let outside = shelves.iter().position(|s| s.state == "outside");
    let shortest = || {
        (0..shelves.len()).filter(|&i| shelves[i].life.is_some()).min_by(|&a, &b| shelves[a].life.partial_cmp(&shelves[b].life).unwrap())
    };
    let place = outside.or_else(shortest).unwrap_or(0);
    (place, shelves[place])
}

/// The stability study.
pub fn stability(input: &StabilityInput) -> Result<Value, EngineError> {
    let study = Study::new(input)?;
    if input.random { random_batches(input, &study) } else { fixed_batches(input, &study) }
}

fn fixed_batches(input: &StabilityInput, study: &Study) -> Result<Value, EngineError> {
    let k = study.batches.len();
    let all = lines(&study.batches);
    let mut tests = vec![test("time", all.total - all.pooled.error, 1, &all.separate)];
    let mut model = "single";
    if k > 1 {
        tests.push(test("batch", all.pooled.error - all.parallel.error, k - 1, &all.separate));
        tests.push(test("interaction", all.parallel.error - all.separate.error, k - 1, &all.separate));
        let p = |i: usize| tests[i]["p"].as_f64().unwrap_or(1.0);
        model = if p(2) < input.alpha {
            "separate"
        } else if p(1) < input.alpha {
            "parallel"
        } else {
            "pooled"
        };
    }
    let fit = match model {
        "separate" => &all.separate,
        "parallel" => &all.parallel,
        _ => &all.pooled,
    };
    Ok(report(study, fit, &all, model, tests))
}

fn report(study: &Study, fit: &Lines, all: &statlab_core::stability::AllLines, model: &str, tests: Vec<Value>) -> Value {
    let n = study.rows.len();
    let df = fit.df as f64;
    let spread = fit.error / Dd::new(df);
    let s = spread.sqrt();
    let square = |v: Dd| finite(ldexp(ldexp(v.to_f64(), study.y), study.y));
    let bounds: Vec<Bound> = fit.lines.iter().map(|line| Bound::Line { line, spread, df }).collect();
    let shelves: Vec<Shelf> = bounds.iter().map(|bound| study.shelf(bound)).collect();
    let (place, shelf) = whole(&shelves);
    let slope_unit = |v: f64| finite(ldexp(v, study.y - study.x));
    let single = fit.lines.len() == 1;
    let rows: Vec<Value> = fit
        .lines
        .iter()
        .zip(&shelves)
        .enumerate()
        .map(|(i, (line, shelf))| {
            json!({
                "batch": if single { Value::Null } else { json!(study.names[i]) },
                "intercept": study.value(line.at(0.0).to_f64()),
                "interceptSe": study.value((spread * line.variance(0.0)).sqrt().to_f64()),
                "slope": slope_unit(line.slope.to_f64()),
                "slopeSe": slope_unit((spread / line.spread).sqrt().to_f64()),
                "meets": study.time(study.line_meets(line)),
                "life": study.time(shelf.life),
                "state": shelf.state,
                "limit": shelf.limit,
            })
        })
        .collect();

    // Each value's fit and residual, in the worksheet's order, and the unusual ones.
    let used = n - fit.df;
    let high = (3.0 * used as f64 / n as f64).min(0.99);
    let (mut fits, mut residuals, mut unusual) = (Vec::new(), Vec::new(), Vec::new());
    let mut press = Dd::ZERO;
    let mut alone = false;
    for &(row, b, i) in &study.rows {
        let (line, x, y) = (fit.line(b), study.batches[b].x[i], study.batches[b].y[i]);
        let at = line.at(x);
        let e = if fit.error.to_f64() == 0.0 { Dd::ZERO } else { Dd::new(y) - at };
        let h = line.variance(x);
        let left = Dd::ONE - h;
        let standardized = (left.to_f64() > LEVERAGE_ONE && s.to_f64() > 0.0).then(|| (e / (s * left.sqrt())).to_f64());
        if left.to_f64() > LEVERAGE_ONE {
            press = press + (e / left).square()
        } else {
            alone = true
        }
        fits.push(study.value(at.to_f64()));
        residuals.push(study.value(e.to_f64()));
        let large = standardized.is_some_and(|r| r.abs() > 2.0);
        if large || h.to_f64() > high {
            unusual.push(json!({
                "row": row, "batch": study.names[b], "time": study.time(Some(x)), "y": study.value(y), "fit": study.value(at.to_f64()),
                "residual": study.value(e.to_f64()), "standardized": standardized, "large": large, "far": h.to_f64() > high,
            }));
        }
    }
    let share = |left: Dd, scale: f64| {
        if all.total.to_f64() > 0.0 { json!((Dd::ONE - left / all.total * Dd::new(scale)).to_f64()) } else { Value::Null }
    };
    let last = last_time(study, shelf.life);
    json!({
        "n": n,
        "batches": study.names.iter().zip(&study.batches).map(|(name, b)| json!({ "name": name, "n": b.x.len() })).collect::<Vec<_>>(),
        "lastTime": study.time(Some(study.batches.iter().flat_map(|b| &b.x).fold(0.0_f64, |m, x| m.max(*x)))),
        "model": model,
        "tests": tests.iter().map(|t| {
            let mut t = t.clone();
            for key in ["ss", "ms"] {
                t[key] = square(Dd::new(t[key].as_f64().unwrap_or(f64::NAN)));
            }
            t
        }).collect::<Vec<_>>(),
        "error": { "df": all.separate.df, "ss": square(all.separate.error), "ms": square(all.separate.error / Dd::new(all.separate.df as f64)) },
        "total": { "df": n - 1, "ss": square(all.total) },
        "s": study.value(s.to_f64()),
        "df": fit.df,
        "rSquared": share(fit.error, 1.0),
        "rSquaredAdj": share(fit.error, (n - 1) as f64 / df),
        "rSquaredPred": if alone { Value::Null } else { share(press, 1.0) },
        "lines": rows,
        "shortest": place,
        "life": study.time(shelf.life),
        "state": shelf.state,
        "limit": shelf.limit,
        "fits": fits,
        "residuals": residuals,
        "unusual": unusual,
        "curve": curve(study, &bounds[place], last),
        "reach": study.time(Some(last)),
    })
}

/// A likelihood-ratio test of a variance, half a chi-square of 1 degree of freedom's chance.
fn ratio_test(term: &str, less: f64, more: f64, units: f64) -> Value {
    let gained = (less - more).max(0.0);
    // Differences of rounding are none.
    let gained = if gained < 1e-12 * less.abs().max(1.0) { 0.0 } else { gained };
    let p = if gained == 0.0 { 1.0 } else { statlab_core::life::Base::Normal.ln_sf(gained.sqrt()).value.exp() };
    json!({ "term": term, "ratio": gained, "p": p, "minusTwoLogL": finite(more + units) })
}

fn random_batches(input: &StabilityInput, study: &Study) -> Result<Value, EngineError> {
    let all = lines(&study.batches);
    let failed = || err("The variances of the batches could not be estimated from these values: take the batches as fixed.");
    if all.separate.error.to_f64() == 0.0 {
        return Err(err("Every value lies exactly on its batch's line, so there is no scatter to estimate."));
    }
    let slopes = random(&study.batches, true).ok_or_else(failed)?;
    let shifts = random(&study.batches, false).ok_or_else(failed)?;
    // What −2 ln L gains from the powers of two worked in.
    let units = ((study.rows.len() as f64 - 2.0) * f64::from(study.y) + f64::from(study.x)) * 2.0 * std::f64::consts::LN_2;
    let tests = vec![
        ratio_test("interaction", shifts.minus_two_log_l, slopes.minus_two_log_l, units),
        ratio_test("batch", pooled_likelihood(&all, study), shifts.minus_two_log_l, units),
    ];
    let p = |i: usize| tests[i]["p"].as_f64().unwrap_or(1.0);
    let (model, fit) = if p(0) < input.alpha {
        ("separate", &slopes)
    } else if p(1) < input.alpha {
        ("parallel", &shifts)
    } else {
        // No batch differs from another: one line, with an exact bound.
        let mut out = report(study, &all.pooled, &all, "pooled", vec![]);
        out["tests"] = json!(tests);
        out["error"] = Value::Null;
        out["total"] = Value::Null;
        out["components"] = Value::Null;
        return Ok(out);
    };
    let bound = Bound::Random(fit);
    let shelf = study.shelf(&bound);
    let last = last_time(study, shelf.life);
    let errors = fit.errors();
    let slope_unit = |v: f64| finite(ldexp(v, study.y - study.x));
    let twice = |v: f64, by: i32| finite(ldexp(ldexp(v, by), by));
    let mean = Line { mean: Dd::new(fit.beta[0]), center: Dd::ZERO, slope: Dd::new(fit.beta[1]), units: 1.0, spread: Dd::ONE };
    let (mut fits, mut residuals) = (Vec::new(), Vec::new());
    for &(_, b, i) in &study.rows {
        let (x, y) = (study.batches[b].x[i], study.batches[b].y[i]);
        let [shift, tilt] = fit.effects[b];
        let at = Dd::new(fit.beta[0]) + Dd::new(shift) + (Dd::new(fit.beta[1]) + Dd::new(tilt)) * Dd::new(x);
        fits.push(study.value(at.to_f64()));
        residuals.push(study.value((Dd::new(y) - at).to_f64()));
    }
    Ok(json!({
        "n": study.rows.len(),
        "batches": study.names.iter().zip(&study.batches).map(|(name, b)| json!({ "name": name, "n": b.x.len() })).collect::<Vec<_>>(),
        "lastTime": study.time(Some(study.batches.iter().flat_map(|b| &b.x).fold(0.0_f64, |m, x| m.max(*x)))),
        "model": model,
        "tests": tests,
        "components": {
            "batch": twice(fit.components[1], study.y), "batchSe": twice(errors[3], study.y),
            "interaction": if model == "separate" { twice(fit.components[2], study.y - study.x) } else { Value::Null },
            "interactionSe": if model == "separate" { twice(errors[4], study.y - study.x) } else { Value::Null },
            "error": twice(fit.components[0], study.y), "errorSe": twice(errors[2], study.y),
        },
        "minusTwoLogL": finite(fit.minus_two_log_l + units),
        "mean": {
            "intercept": study.value(fit.beta[0]), "interceptSe": study.value(errors[0]),
            "slope": slope_unit(fit.beta[1]), "slopeSe": slope_unit(errors[1]),
            "meets": study.time(study.line_meets(&mean)),
        },
        "lines": study.names.iter().zip(&fit.effects).map(|(name, [shift, tilt])| json!({
            "batch": name, "intercept": study.value(fit.beta[0] + shift), "slope": slope_unit(fit.beta[1] + tilt),
        })).collect::<Vec<_>>(),
        "life": study.time(shelf.life),
        "state": shelf.state,
        "limit": shelf.limit,
        "df": finite(fit.at(shelf.life.unwrap_or(last)).3),
        "fits": fits,
        "residuals": residuals,
        "curve": curve(study, &bound, last),
        "reach": study.time(Some(last)),
    }))
}

/// −2 ln L, restricted, of one line for every batch.
fn pooled_likelihood(all: &statlab_core::stability::AllLines, study: &Study) -> f64 {
    let n = study.rows.len() as f64;
    let line = &all.pooled.lines[0];
    let nu = n - 2.0;
    nu * (all.pooled.error.to_f64() / nu).ln() + nu * (1.0 + (2.0 * std::f64::consts::PI).ln()) + n.ln() + line.spread.to_f64().ln()
}
