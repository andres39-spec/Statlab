//! The augmented Dickey-Fuller test (P11, Stat › Time Series): whether a series has a unit root, its
//! shocks never fading, so that it wanders and should be differenced before an ARMA model.
//!
//! - The regression (Dickey and Fuller, Journal of the American Statistical Association 74, 1979;
//!   Said and Dickey, Biometrika 71, 1984) is
//!
//!   ```text
//!   Δyₜ = [α + δt + ζt²] + γyₜ₋₁ + β₁Δyₜ₋₁ + … + βₖΔyₜ₋ₖ + eₜ,   τ = γ̂/SE(γ̂),
//!   ```
//!
//!   with no constant, a constant (the default), a trend or a quadratic trend, t counted from the
//!   series' first value. It is worked by `statlab-core`'s double-double least squares on every row
//!   that has its k lagged changes, n − 1 − k of them.
//! - The number of lagged changes k: given; or the least AIC (the default) or BIC over 0 to K, every
//!   k compared on the n − 1 − K rows that K allows, AIC = m ln(RSS/m) + m(1 + ln 2π) + 2(c + 1) for
//!   c coefficients, BIC with (c + 1) ln m; or Ng and Perron's (JASA 90, 1995) rule, from K down to
//!   the first k whose last lagged change is significant at 5% (Student's t), each k on its own rows,
//!   as common quality software does it. K is at most min(⌊12(n/100)^¼⌋, ⌊n/2⌋ − 3), Schwert's (1989)
//!   rule and what the rows allow.
//! - Critical values at 1, 5 and 10% by MacKinnon's response surfaces for the number of rows used
//!   ("Critical Values for Cointegration Tests", Queen's Economics Department Working Paper 1227,
//!   2010, table 2, one variable), and the approximate p-value by his asymptotic ones ("Approximate
//!   Asymptotic Distribution Functions for Unit-Root and Cointegration Tests", Journal of Business &
//!   Economic Statistics 12, 1994, tables 3 and 4). Both sets of coefficients are the published ones,
//!   as statsmodels carries them. Outside the range the surfaces were fitted on, the p-value is only
//!   known to lie below, or above, the one at its end.
//! - The verdict takes the critical value where the level has one and the p-value elsewhere.
//! - Beside the test: each k's τ on all the rows it allows, so a reader sees whether the answer hangs
//!   on k, from one table of cross products in double-double arithmetic; and the correlograms of the
//!   series and of its differences.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::{ndtr, t_upper_tail};

use crate::EngineError;
use crate::correlogram::{CorrelogramInput, autocorrelation, default_lags, partial_autocorrelation};

/// The most and the fewest values a series may hold, after differences.
pub const MOST_VALUES: usize = 10_000;
pub const FEWEST: usize = 10;
/// The most differences taken first.
pub const MOST_DIFFERENCES: usize = 2;

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn five() -> f64 {
    0.05
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DickeyFullerInput {
    pub values: Vec<Option<f64>>,
    /// "none", "constant" (the default), "trend" or "quadratic".
    #[serde(default)]
    pub terms: Option<String>,
    /// How the number of lagged changes is chosen: "aic" (the default), "bic", "t" or "given".
    #[serde(default)]
    pub choice: Option<String>,
    /// The number given, or the most to try (the default's own rule if none).
    #[serde(default)]
    pub lags: Option<usize>,
    /// Test the series after this many differences.
    #[serde(default)]
    pub difference: usize,
    #[serde(default = "five")]
    pub alpha: f64,
}

/// One set of deterministic terms: MacKinnon's surfaces for it.
struct Surface {
    key: &'static str,
    /// The number of terms.
    count: usize,
    /// 2010: β∞, β₁, β₂ and β₃ at 1, 5 and 10%.
    critical: [[f64; 4]; 3],
    /// 1994: the statistics at which the p-value's surfaces meet and end.
    star: f64,
    least: f64,
    most: f64,
    small: [f64; 3],
    large: [f64; 4],
}

const SURFACES: [Surface; 4] = [
    Surface {
        key: "none",
        count: 0,
        critical: [[-2.56574, -2.2358, -3.627, 0.0], [-1.94100, -0.2686, -3.365, 31.223], [-1.61682, 0.2656, -2.714, 25.364]],
        star: -1.04,
        least: -19.04,
        most: f64::INFINITY,
        small: [0.6344, 1.2378, 3.2496e-2],
        large: [0.4797, 9.3557e-1, -0.6999e-1, 3.3066e-2],
    },
    Surface {
        key: "constant",
        count: 1,
        critical: [[-3.43035, -6.5393, -16.786, -79.433], [-2.86154, -2.8903, -4.234, -40.040], [-2.56677, -1.5384, -2.809, 0.0]],
        star: -1.61,
        least: -18.83,
        most: 2.74,
        small: [2.1659, 1.4412, 3.8269e-2],
        large: [1.7339, 9.3202e-1, -1.2745e-1, -1.0368e-2],
    },
    Surface {
        key: "trend",
        count: 2,
        critical: [[-3.95877, -9.0531, -28.428, -134.155], [-3.41049, -4.3904, -9.036, -45.374], [-3.12705, -2.5856, -3.925, -22.380]],
        star: -2.89,
        least: -16.18,
        most: 0.7,
        small: [3.2512, 1.6047, 4.9588e-2],
        large: [2.5261, 6.1654e-1, -3.7956e-1, -6.0285e-2],
    },
    Surface {
        key: "quadratic",
        count: 3,
        critical: [[-4.37113, -11.5882, -35.819, -334.047], [-3.83239, -5.9057, -12.490, -118.284], [-3.55326, -3.6596, -5.293, -63.559]],
        star: -3.21,
        least: -17.17,
        most: 0.54,
        small: [4.0003, 1.658, 4.8288e-2],
        large: [3.0778, 4.9529e-1, -4.1477e-1, -5.9359e-2],
    },
];

fn polynomial(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

impl Surface {
    /// The approximate p-value, and whether the statistic lies past the end of the surface: the
    /// p-value is then below ("less") or above ("more") the one given.
    fn p(&self, tau: f64) -> (f64, Option<&'static str>) {
        let (at, bound) = if tau < self.least {
            (self.least, Some("less"))
        } else if tau > self.most {
            (self.most, Some("more"))
        } else {
            (tau, None)
        };
        let score = if at <= self.star { polynomial(&self.small, at) } else { polynomial(&self.large, at) };
        // With no terms the surface has no upper end, and its cubic goes on rising.
        (ndtr(score), bound)
    }
}

/// The columns of the regression with k lagged changes over rows t = from..n (counted from 0): the
/// terms, the level before and the changes before.
struct Design {
    y: Vec<Dd>,
    change: Vec<Dd>,
    count: usize,
    /// Taken off the level where there is a constant to hold it.
    shift: Dd,
}

impl Design {
    fn row(&self, t: usize, k: usize) -> Vec<Dd> {
        let time = Dd::new((t + 1) as f64);
        let mut row = Vec::with_capacity(self.count + 1 + k);
        for power in 0..self.count {
            row.push(time.powi(power as u32));
        }
        row.push(self.y[t - 1] - self.shift);
        row.extend((1..=k).map(|j| self.change[t - 1 - j]));
        row
    }
}

/// What one regression gives: RSS, γ̂'s τ and the last lagged change's t.
struct Trial {
    rss: f64,
    df: usize,
    tau: f64,
    last: Option<f64>,
}

/// The regression from its cross products (the response last), by Cholesky's method in
/// double-double arithmetic; None when a column is a combination of the others, or the fit is exact.
fn from_products(s: &[Vec<Dd>], columns: &[usize], rows: usize, level: usize) -> Option<Trial> {
    let p = columns.len();
    let at: Vec<usize> = columns.iter().copied().chain([s.len() - 1]).collect();
    let mut l = vec![vec![Dd::ZERO; p + 1]; p + 1];
    for i in 0..=p {
        for j in 0..=i {
            let own = s[at[i].max(at[j])][at[i].min(at[j])];
            let left = own - sum((0..j).map(|k| l[i][k] * l[j][k]));
            if i == j {
                if left.to_f64() <= 1e-22 * own.to_f64() {
                    return None;
                }
                l[i][i] = left.sqrt();
            } else {
                l[i][j] = left / l[j][j];
            }
        }
    }
    let rss = l[p][p].square().to_f64();
    let df = rows.checked_sub(p).filter(|df| *df > 0)?;
    let s2 = rss / df as f64;
    // γ̂ = Σ (L⁻¹)ᵢ,level·zᵢ with z the last row of L, and its variance Σ (L⁻¹)²ᵢ,level·s².
    let mut inverse = vec![Dd::ZERO; p];
    inverse[level] = Dd::ONE / l[level][level];
    for i in level + 1..p {
        inverse[i] = -sum((level..i).map(|k| l[i][k] * inverse[k])) / l[i][i];
    }
    let gamma = sum((level..p).map(|i| inverse[i] * l[p][i]));
    let own = sum((level..p).map(|i| inverse[i].square())).sqrt();
    let last = (p > level + 1).then(|| l[p][p - 1].to_f64() / s2.sqrt());
    Some(Trial { rss, df, tau: (gamma / own).to_f64() / s2.sqrt(), last })
}

fn exponent(most: f64) -> i32 {
    if most > 0.0 && most.is_finite() { most.log2().floor() as i32 } else { 0 }
}

/// The most lagged changes tried by default for a series of n values.
pub fn default_most(n: usize) -> usize {
    let schwert = (12.0 * (n as f64 / 100.0).powf(0.25)).floor() as usize;
    schwert.min((n / 2).saturating_sub(3))
}

pub fn dickey_fuller(input: &DickeyFullerInput) -> Result<Value, EngineError> {
    let Some(surface) = SURFACES.iter().find(|s| s.key == input.terms.as_deref().unwrap_or("constant")) else {
        return Err(err("The regression has no constant, a constant, a trend or a quadratic trend."));
    };
    let choice = input.choice.as_deref().unwrap_or("aic");
    if !["aic", "bic", "t", "given"].contains(&choice) {
        return Err(err("The number of lagged changes is chosen by AIC, by BIC, by the last one's t test, or given."));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(err("The significance level must lie between 0 and 1."));
    }
    if input.difference > MOST_DIFFERENCES {
        return Err(err(format!("Take at most {MOST_DIFFERENCES} differences before this test.")));
    }
    let first = input.values.iter().position(Option::is_some);
    let last = input.values.iter().rposition(Option::is_some);
    let (Some(first), Some(last)) = (first, last) else { return Err(err("The series has no values.")) };
    let mut raw = Vec::with_capacity(last + 1 - first);
    for (i, v) in input.values[first..=last].iter().enumerate() {
        match v {
            Some(v) if v.is_finite() => raw.push(*v),
            _ => {
                return Err(err(format!(
                    "The Dickey-Fuller test needs a value in every row between the first and the last; row {} is empty. Fill the gap or shorten the series.",
                    first + i + 1
                )));
            }
        }
    }
    if raw.len() > MOST_VALUES {
        return Err(err(format!("The Dickey-Fuller test takes at most {MOST_VALUES} values.")));
    }
    if raw.len() < FEWEST + input.difference {
        return Err(err(format!("The Dickey-Fuller test needs at least {FEWEST} values, after any differences.")));
    }
    // The largest value near 1, exactly, and the differences without rounding.
    let unit = exponent(raw.iter().fold(0.0f64, |a, v| a.max(v.abs())));
    let mut y: Vec<Dd> = raw.iter().map(|v| Dd::new(ldexp(*v, -unit))).collect();
    let difference = |y: &[Dd]| -> Vec<Dd> { y.windows(2).map(|w| w[1] - w[0]).collect() };
    for _ in 0..input.difference {
        y = difference(&y);
    }
    let n = y.len();
    let change = difference(&y);
    let size = y.iter().fold(0.0f64, |a, v| a.max(v.to_f64().abs()));
    let least = change.iter().fold(f64::INFINITY, |a, v| a.min(v.to_f64()));
    let most = change.iter().fold(f64::NEG_INFINITY, |a, v| a.max(v.to_f64()));
    // Changes that differ by no more than the values' own rounding are all the same.
    if most - least <= 8.0 * f64::EPSILON * size {
        return Err(err("Every change from one value to the next is the same, so there is no wandering to test."));
    }
    let design = Design { shift: if surface.count > 0 { y[0] } else { Dd::ZERO }, y, change, count: surface.count };
    let level = surface.count;

    // How many lagged changes: at least 2 degrees of freedom must be left.
    let room = |k: usize| n >= 1 + k + level + 1 + k + 2;
    let top = match (choice, input.lags) {
        (_, Some(lags)) => {
            if !room(lags) {
                let mut fits = 0;
                while room(fits + 1) {
                    fits += 1;
                }
                return Err(err(format!("A series of {n} values has room for at most {fits} lagged changes in this regression.")));
            }
            lags
        }
        ("given", None) => return Err(err("Give the number of lagged changes.")),
        (_, None) => {
            let mut most = default_most(n);
            while most > 0 && !room(most) {
                most -= 1;
            }
            most
        }
    };

    // Every k's regression from one table of cross products: first the rows every k has, then each
    // k's own.
    let wide = level + 1 + top;
    let response = |t: usize| design.change[t - 1];
    let mut products = vec![vec![Dd::ZERO; wide + 1]; wide + 1];
    let add = |products: &mut Vec<Vec<Dd>>, t: usize, k: usize| {
        let mut row = design.row(t, k);
        row.resize(wide, Dd::ZERO);
        row.push(response(t));
        for i in (0..=wide).filter(|i| *i < level + 1 + k || *i == wide) {
            for j in (0..=i).filter(|j| *j < level + 1 + k || *j == wide) {
                products[i][j] = products[i][j] + row[i] * row[j];
            }
        }
    };
    for t in top + 1..n {
        add(&mut products, t, top);
    }
    let columns = |k: usize| (0..level + 1 + k).collect::<Vec<_>>();
    let common = n - 1 - top;
    let together: Vec<Option<Trial>> = (0..=top).map(|k| from_products(&products, &columns(k), common, level)).collect();
    let mut trials: Vec<Option<Trial>> = Vec::new();
    // k's own rows are the common ones and those from k + 1 to K.
    for k in (0..=top).rev() {
        if k < top {
            add(&mut products, k + 1, k);
        }
        trials.push(from_products(&products, &columns(k), n - 1 - k, level));
    }
    trials.reverse();
    let exact = || {
        err(
            "The regression fits the changes exactly, so the test has no scatter to work with; check the data or ask for fewer lagged changes.",
        )
    };
    let weigh = |k: usize| -> Option<(f64, f64)> {
        let trial = together[k].as_ref()?;
        let m = common as f64;
        let numbers = (level + 1 + k + 1) as f64;
        // RSS in the column's units.
        let base =
            m * ((trial.rss / m).ln() + 2.0 * f64::from(unit) * std::f64::consts::LN_2) + m * (1.0 + (2.0 * std::f64::consts::PI).ln());
        Some((base + 2.0 * numbers, base + numbers * m.ln()))
    };
    let last_p = |k: usize| -> Option<(f64, f64)> {
        let trial = trials[k].as_ref()?;
        let t = trial.last?;
        Some((t, (2.0 * t_upper_tail(t.abs(), trial.df as f64)).min(1.0)))
    };
    let k = match choice {
        "given" => top,
        "t" => (1..=top).rev().find(|k| last_p(*k).is_some_and(|(_, p)| p < 0.05)).unwrap_or(0),
        _ => {
            let mut best: Option<(f64, usize)> = None;
            for k in 0..=top {
                let Some((aic, bic)) = weigh(k) else { continue };
                let value = if choice == "aic" { aic } else { bic };
                if best.is_none_or(|(least, _)| value < least - 1e-9) {
                    best = Some((value, k));
                }
            }
            best.ok_or_else(exact)?.1
        }
    };
    let table: Vec<Value> = if choice == "given" {
        Vec::new()
    } else {
        (0..=top)
            .map(|k| {
                let (weighed, last) = (weigh(k), last_p(k));
                json!({
                    "lags": k, "aic": weighed.map(|w| w.0), "bic": weighed.map(|w| w.1),
                    "tau": trials[k].as_ref().map(|t| t.tau), "used": n - 1 - k, "t": last.map(|l| l.0), "p": last.map(|l| l.1),
                })
            })
            .collect()
    };

    // The regression itself.
    let rows: Vec<Vec<Dd>> = (k + 1..n).map(|t| design.row(t, k)).collect();
    let data: Vec<Vec<Dd>> = (0..level + 1 + k).map(|j| rows.iter().map(|r| r[j]).collect()).collect();
    let target: Vec<f64> = (k + 1..n).map(|t| response(t).to_f64()).collect();
    let fit = least_squares(&data, &target, None);
    let used = target.len();
    let df = used - (level + 1 + k);
    let total = target.iter().map(|v| v * v).sum::<f64>();
    if fit.aliased.contains(&true) || fit.sse <= 1e-28 * total {
        return Err(exact());
    }
    let s2 = fit.sse / df as f64;
    let inverse = fit.inverse();
    let t_of = |j: usize| fit.coefficients[j] / (s2 * inverse[j][j]).sqrt();
    let tau = t_of(level);
    // The constant about 0 rather than the first value: the fit where the level is 0.
    let mut origin = vec![Dd::ZERO; level + 1 + k];
    if level > 0 {
        origin[0] = Dd::ONE;
        origin[level] = -design.shift;
    }
    let real = |x: f64| x.is_finite().then_some(x);
    let mut estimates = Vec::new();
    for (j, row) in inverse.iter().enumerate().take(level + 1 + k) {
        let (kind, lag) = match j {
            0 if level > 0 => ("constant", 0),
            1 if level > 1 => ("trend", 0),
            2 if level > 2 => ("square", 0),
            _ if j == level => ("level", 1),
            _ => ("change", j - level),
        };
        let (value, var) = if kind == "constant" { fit.predict(&origin) } else { (fit.coefficients[j], row[j]) };
        let se = (s2 * var).sqrt();
        let t = value / se;
        // The terms are in the column's units; the others are ratios.
        let units = |x: f64| if j < level { ldexp(x, unit) } else { x };
        let p = (kind == "change").then(|| (2.0 * t_upper_tail(t.abs(), df as f64)).min(1.0));
        estimates.push(json!({ "kind": kind, "lag": lag, "estimate": real(units(value)), "se": real(units(se)), "t": t, "p": p }));
    }
    let (p, bound) = surface.p(tau);
    let m = used as f64;
    let critical: Vec<Value> = [0.01, 0.05, 0.1]
        .iter()
        .zip(&surface.critical)
        .map(|(alpha, b)| json!({ "alpha": alpha, "value": polynomial(b, 1.0 / m) }))
        .collect();
    // At a level with a critical value of its own, that value decides. At any other, the approximate
    // p-value does, held between its neighbours', since it is worked out for long series: τ past the
    // next stricter level's value rejects, and τ short of the next looser one's does not.
    let passes = |c: &Value| c["value"].as_f64().is_some_and(|c| tau <= c);
    let level_of = |c: &Value| c["alpha"].as_f64().unwrap_or(f64::NAN);
    let stricter = critical.iter().rev().find(|c| level_of(c) <= input.alpha);
    let looser = critical.iter().find(|c| level_of(c) >= input.alpha);
    let rejected = stricter.is_some_and(passes) || p < input.alpha && looser.is_none_or(passes);
    let rejected = if stricter.map(level_of) == Some(input.alpha) { stricter.is_some_and(passes) } else { rejected };

    // The series tested and its differences, each with its correlograms.
    let show = |y: &[Dd]| -> Vec<Option<f64>> { y.iter().map(|v| real(ldexp(v.to_f64(), unit))).collect() };
    let looks = |y: &[Dd]| -> Value {
        let bare: Vec<Option<f64>> = y.iter().map(|v| Some(v.to_f64())).collect();
        let look = CorrelogramInput { lags: Some(default_lags(y.len()) as f64), values: bare, difference: 0.0 };
        let acf = autocorrelation(&look).map_or(Value::Null, |v| v["rows"].clone());
        let pacf = partial_autocorrelation(&look).map_or(Value::Null, |v| json!({ "limit": v["limit"], "rows": v["rows"] }));
        json!({ "values": show(y), "acf": acf, "pacf": pacf })
    };
    Ok(json!({
        "n": n, "first": first, "difference": input.difference, "terms": surface.key, "choice": choice, "most": top, "common": common,
        "lags": k, "used": used, "df": df, "sigma": real(ldexp(s2.sqrt(), unit)),
        "tau": tau, "p": p, "bound": bound, "critical": critical, "alpha": input.alpha, "rejected": rejected,
        "estimates": estimates, "table": table,
        "series": looks(&design.y), "changes": looks(&design.change),
    }))
}
