//! Survival without a family: Kaplan and Meier's estimate with Greenwood's standard error and its
//! mean, the life table of grouped times, Turnbull's estimate for arbitrary censoring, plotting
//! positions, and the log-rank and Wilcoxon tests that several samples share one survival curve.

use super::family::{Data, Observation};
use crate::double_double::Dd;

/// One step of Kaplan and Meier's estimate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub time: f64,
    /// Units on test just before.
    pub at_risk: f64,
    pub failed: f64,
    pub survival: f64,
    /// Greenwood's: S·√Σ d/(n(n − d)); 0 once every unit has failed.
    pub se: f64,
}

/// Units at one time: failed and removed (still running).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tied {
    time: f64,
    failed: f64,
    removed: f64,
}

/// The distinct times with their failures and removals; None when a record is neither exact nor
/// right-censored.
fn tied(data: &Data) -> Option<Vec<Tied>> {
    let mut all: Vec<(f64, bool, f64)> = Vec::with_capacity(data.observations.len());
    for (o, w) in data.iter().filter(|(_, w)| *w > 0.0) {
        match o {
            Observation::Exact(t) => all.push((t, true, w)),
            Observation::Right(t) => all.push((t, false, w)),
            _ => return None,
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Tied> = Vec::new();
    for (time, failed, w) in all {
        if out.last().is_none_or(|t| t.time != time) {
            out.push(Tied { time, failed: 0.0, removed: 0.0 });
        }
        let last = out.last_mut().expect("just pushed");
        if failed {
            last.failed += w;
        } else {
            last.removed += w;
        }
    }
    Some(out)
}

/// Kaplan and Meier's estimate, one step for each distinct failure time; a unit removed at a
/// failure time was still at risk then. None unless every record is exact or right-censored.
pub fn kaplan_meier(data: &Data) -> Option<Vec<Step>> {
    let tied = tied(data)?;
    let mut at_risk: f64 = tied.iter().map(|t| t.failed + t.removed).sum();
    let mut survival = Dd::ONE;
    let mut sum = 0.0;
    let mut out = Vec::new();
    for t in tied {
        if t.failed > 0.0 {
            let left = at_risk - t.failed;
            survival = survival * Dd::new(left) / Dd::new(at_risk);
            sum += t.failed / (at_risk * left);
            let s = survival.to_f64();
            out.push(Step { time: t.time, at_risk, failed: t.failed, survival: s, se: if left > 0.0 { s * sum.sqrt() } else { 0.0 } });
        }
        at_risk -= t.failed + t.removed;
    }
    Some(out)
}

/// The mean of Kaplan and Meier's estimate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mean {
    pub mean: f64,
    pub se: f64,
    /// The last failure, where the area stops, when units outlasted it: the true mean is larger.
    pub limited: Option<f64>,
}

/// The area under the estimate from 0 to the last failure (so the plain mean when every unit
/// failed), with the variance r/(r − 1)·Σ A²d/(n(n − d)), A the area past each failure time and r
/// the failures (Kaplan and Meier, 1958; Lee, Statistical Methods for Survival Data Analysis).
pub fn mean(data: &Data, steps: &[Step]) -> Option<Mean> {
    let last = steps.last()?;
    let r: f64 = steps.iter().map(|s| s.failed).sum();
    let limited = data.iter().any(|(o, w)| w > 0.0 && matches!(o, Observation::Right(t) if t > last.time)) || last.survival > 0.0;
    let mut areas = vec![Dd::ZERO; steps.len()];
    let mut past = Dd::ZERO;
    for i in (0..steps.len()).rev() {
        areas[i] = past;
        let (from, height) = if i == 0 { (0.0, 1.0) } else { (steps[i - 1].time, steps[i - 1].survival) };
        past = past + (Dd::new(steps[i].time) - Dd::new(from)).mul_f64(height);
    }
    let sum: f64 = steps
        .iter()
        .zip(&areas)
        .map(|(s, a)| {
            let left = s.at_risk - s.failed;
            if left > 0.0 { a.to_f64() * (s.failed / (s.at_risk * left)).sqrt() } else { 0.0 }
        })
        .map(|v| v * v)
        .sum();
    let se = if r > 1.0 { (r / (r - 1.0) * sum).sqrt() } else { f64::NAN };
    Some(Mean { mean: past.to_f64(), se, limited: limited.then_some(last.time) })
}

/// The first time survival falls to 1 − p or below; None when it never does. A step within
/// rounding of 1 − p counts.
pub fn percentile(steps: &[Step], p: f64) -> Option<f64> {
    steps.iter().find(|s| s.survival <= 1.0 - p + 1e-12).map(|s| s.time)
}

/// One row of a life table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LifeTableRow {
    pub start: f64,
    /// Infinite for the last.
    pub end: f64,
    pub entered: f64,
    pub failed: f64,
    pub removed: f64,
    /// Units at risk on average: entered − removed/2.
    pub exposed: f64,
    /// The chance of failing in the interval for a unit that enters it, and its standard error.
    pub chance: f64,
    pub chance_se: f64,
    /// Survival past the interval's end, with Greenwood's standard error.
    pub survival: f64,
    pub survival_se: f64,
    /// The hazard at the middle, 2q/(b(2 − q)), and its standard error (Gehan's); NaN for the last
    /// interval, which has no end.
    pub hazard: f64,
    pub hazard_se: f64,
    /// The density at the middle, S·q/b, and its standard error.
    pub density: f64,
    pub density_se: f64,
}

/// The life table (actuarial estimate): intervals [cut, next cut), the last without an end, with
/// removed units counted as half exposed in the interval they leave. An exact time or a removal
/// falls in the interval that starts at or before it; a unit that failed between two inspections in
/// the interval that holds its middle, so cuts at the inspections keep each where it was found.
pub fn life_table(data: &Data, cuts: &[f64]) -> Vec<LifeTableRow> {
    let mut cuts: Vec<f64> = cuts.iter().copied().filter(|c| c.is_finite()).collect();
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let place = |t: f64| cuts.partition_point(|c| *c <= t).max(1) - 1;
    let mut failed = vec![0.0; cuts.len()];
    let mut removed = vec![0.0; cuts.len()];
    if cuts.is_empty() {
        return Vec::new();
    }
    for (o, w) in data.iter() {
        match o {
            Observation::Exact(t) => failed[place(t)] += w,
            Observation::Right(t) => removed[place(t)] += w,
            Observation::Left(t) => failed[place(cuts[0] / 2.0 + t / 2.0)] += w,
            Observation::Interval(a, b) => failed[place(a / 2.0 + b / 2.0)] += w,
        }
    }
    let mut entered: f64 = failed.iter().chain(&removed).sum();
    let (mut survival, mut sum) = (1.0, 0.0);
    let mut out = Vec::new();
    for (i, start) in cuts.iter().copied().enumerate() {
        let end = cuts.get(i + 1).copied().unwrap_or(f64::INFINITY);
        let exposed = entered - removed[i] / 2.0;
        let q = if exposed > 0.0 { failed[i] / exposed } else { f64::NAN };
        let p = 1.0 - q;
        let before = survival;
        let before_sum: f64 = sum;
        if q.is_finite() {
            survival *= p;
            if p > 0.0 {
                sum += q / (exposed * p);
            }
        }
        let width = end - start;
        let (mut hazard, mut hazard_se, mut density, mut density_se) = (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        if width.is_finite() && q.is_finite() {
            hazard = 2.0 * q / (width * (1.0 + p));
            density = before * q / width;
            if q > 0.0 {
                let half = hazard * width / 2.0;
                hazard_se = hazard * ((1.0 - half * half).max(0.0) / (exposed * q)).sqrt();
                density_se = density * (before_sum + p / (exposed * q)).sqrt();
            } else {
                (hazard_se, density_se) = (0.0, 0.0);
            }
        }
        out.push(LifeTableRow {
            start,
            end,
            entered,
            failed: failed[i],
            removed: removed[i],
            exposed,
            chance: q,
            chance_se: if q.is_finite() { (q * p / exposed).max(0.0).sqrt() } else { f64::NAN },
            survival,
            survival_se: if survival > 0.0 { survival * sum.sqrt() } else { 0.0 },
            hazard,
            hazard_se,
            density,
            density_se,
        });
        entered -= failed[i] + removed[i];
    }
    out
}

/// One of the intervals Turnbull's estimate gives a chance to: the unit fails after `start` and up
/// to `end` (at `end` when both are the same; `start` −∞ or `end` ∞ where a record leaves it open).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mass {
    pub start: f64,
    pub end: f64,
    pub chance: f64,
    /// √(p(1 − p)/n), as if every unit's interval were known.
    pub se: f64,
}

/// Turnbull's estimate: the chances of the innermost intervals that maximize the likelihood of any
/// mix of records, with ln L.
#[derive(Clone, Debug, PartialEq)]
pub struct Turnbull {
    pub masses: Vec<Mass>,
    pub log_likelihood: f64,
}

/// Turnbull's (1976) nonparametric maximum likelihood estimate. The likelihood
/// Σ w ln Σⱼ aᵢⱼpⱼ is concave in the chances p of the innermost intervals, so its maximum is found
/// by his self-consistent steps to begin with and Newton's method on the intervals left with a
/// chance, until every slope is right: Σ w aᵢⱼ/(Σ aᵢpᵢ) = n where pⱼ > 0 and at most n where
/// pⱼ = 0. None when the search does not settle (never seen) or there are no records.
pub fn turnbull(data: &Data) -> Option<Turnbull> {
    // Ends in order, with (a, b] open at a and closed at b, and an exact time just [t, t].
    #[derive(Clone, Copy, PartialEq, PartialOrd)]
    struct End(f64, u8);
    let records: Vec<(End, End, f64)> = data
        .iter()
        .filter(|(_, w)| *w > 0.0)
        .map(|(o, w)| match o {
            Observation::Exact(t) => (End(t, 0), End(t, 1), w),
            Observation::Right(t) => (End(t, 2), End(f64::INFINITY, 1), w),
            Observation::Left(t) => (End(f64::NEG_INFINITY, 0), End(t, 1), w),
            Observation::Interval(a, b) => (End(a, 2), End(b, 1), w),
        })
        .collect();
    let n: f64 = records.iter().map(|r| r.2).sum();
    if records.is_empty() || !(n.is_finite() && n > 0.0) {
        return None;
    }
    let order = |a: &End, b: &End| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
    let mut ends: Vec<(End, bool)> = records.iter().flat_map(|r| [(r.0, true), (r.1, false)]).collect();
    // A start before an end at the same place never happens (starts are 0 or 2, ends 1).
    ends.sort_by(|a, b| order(&a.0, &b.0));
    let mut inner: Vec<(End, End)> = Vec::new();
    for pair in ends.windows(2) {
        if pair[0].1 && !pair[1].1 {
            inner.push((pair[0].0, pair[1].0));
        }
    }
    // The innermost intervals inside each record are a run of them.
    let mut rows: Vec<(usize, usize, f64)> = records
        .iter()
        .map(|(a, b, w)| {
            let from = inner.partition_point(|m| order(&m.0, a).is_lt());
            let to = inner.partition_point(|m| order(&m.1, b).is_le());
            (from, to, *w)
        })
        .collect();
    rows.sort_by_key(|r| (r.0, r.1));
    rows.dedup_by(|next, kept| {
        let same = (next.0, next.1) == (kept.0, kept.1);
        if same {
            kept.2 += next.2;
        }
        same
    });
    let m = inner.len();
    let mut p = vec![1.0 / m as f64; m];
    // P of each record's run and the slopes D_j = Σ w a_ij / P_i.
    let slopes = |p: &[f64]| -> (f64, Vec<f64>, Vec<f64>) {
        let mut cumulative = vec![0.0; m + 1];
        for j in 0..m {
            cumulative[j + 1] = cumulative[j] + p[j];
        }
        let runs: Vec<f64> =
            rows.iter().map(|r| if r.1 - r.0 < 64 { p[r.0..r.1].iter().sum() } else { cumulative[r.1] - cumulative[r.0] }).collect();
        let mut step = vec![0.0; m + 1];
        let mut value = 0.0;
        for (r, v) in rows.iter().zip(&runs) {
            value += r.2 * v.ln();
            step[r.0] += r.2 / v;
            step[r.1] -= r.2 / v;
        }
        let mut d = vec![0.0; m];
        let mut sum = 0.0;
        for j in 0..m {
            sum += step[j];
            d[j] = sum;
        }
        (value, runs, d)
    };
    // Each record's own slopes, without the running sum's rounding, for the last check.
    let settled =
        |p: &[f64], d: &[f64]| p.iter().zip(d).all(|(p, d)| if *p > 0.0 { (d / n - 1.0).abs() < 1e-9 } else { *d <= n * (1.0 + 1e-9) });
    let (mut value, _, mut d) = slopes(&p);
    for round in 0..200 {
        if settled(&p, &d) {
            break;
        }
        if round == 199 {
            return None;
        }
        // Turnbull's steps on every interval, each followed by one of Groeneboom and Wellner's
        // (1992) toward the diagonal Newton point that keeps the chances from falling below 0,
        // the hybrid of Wellner and Zhan (1997); neither lowers the likelihood.
        (_, _, d) = slopes(&p);
        for _ in 0..if round == 0 { 60 } else { 20 } {
            for (p, d) in p.iter_mut().zip(&d) {
                *p *= d / n;
            }
            let (now, _, _) = slopes(&p);
            let toward = minorant(&rows, &p);
            let mut t = 1.0f64;
            for _ in 0..20 {
                let mut next: Vec<f64> = p.iter().zip(&toward).map(|(p, q)| p + t * (q - p)).collect();
                let total: f64 = next.iter().sum();
                next.iter_mut().for_each(|p| *p /= total);
                let (v, _, _) = slopes(&next);
                if v > now {
                    p = next;
                    break;
                }
                t *= 0.5;
            }
            (_, _, d) = slopes(&p);
            if settled(&p, &d) {
                break;
            }
        }
        // Newton's method on the intervals that keep a chance (those near 0 with a slope below n
        // left out, and those at 0 whose slope is above n let back in).
        for j in 0..m {
            if p[j] < 1e-3 / m as f64 && d[j] < n * (1.0 - 1e-6) {
                p[j] = 0.0;
            } else if p[j] == 0.0 && d[j] > n * (1.0 + 1e-9) {
                p[j] = 1e-3 / m as f64;
            }
        }
        let total: f64 = p.iter().sum();
        p.iter_mut().for_each(|p| *p /= total);
        (value, _, d) = slopes(&p);
        let free: Vec<usize> = (0..m).filter(|j| p[*j] > 0.0).collect();
        if free.len() > 600 {
            continue;
        }
        for _ in 0..30 {
            let (_, runs, _) = slopes(&p);
            let Some(step) = newton_step(&rows, &runs, &free, &p, &d, n) else { break };
            let mut t = 1.0f64;
            for (k, j) in free.iter().enumerate() {
                if step[k] < 0.0 {
                    t = t.min(-p[*j] / step[k]);
                }
            }
            let hit = t < 1.0;
            let mut moved = false;
            for _ in 0..40 {
                let mut next = p.clone();
                for (k, j) in free.iter().enumerate() {
                    next[*j] = (p[*j] + t * step[k]).max(0.0);
                }
                let total: f64 = next.iter().sum();
                next.iter_mut().for_each(|p| *p /= total);
                let (v, _, nd) = slopes(&next);
                if v >= value - 1e-13 * value.abs() {
                    moved = v > value;
                    (p, value, d) = (next, v, nd);
                    break;
                }
                t *= 0.5;
            }
            if hit || !moved {
                break;
            }
        }
    }
    let masses = inner
        .iter()
        .zip(&p)
        .filter(|(_, p)| **p > 0.0)
        .map(|((a, b), p)| Mass { start: a.0, end: b.0, chance: *p, se: (p * (1.0 - p) / n).sqrt() })
        .collect();
    Some(Turnbull { masses, log_likelihood: value })
}

/// Newton's step for the chances of the `free` intervals with their sum held at 1, the Hessian
/// raised a little where records leave a direction flat.
#[allow(clippy::needless_range_loop)]
fn newton_step(rows: &[(usize, usize, f64)], runs: &[f64], free: &[usize], p: &[f64], d: &[f64], n: f64) -> Option<Vec<f64>> {
    let k = free.len();
    let mut place = vec![usize::MAX; p.len()];
    for (i, j) in free.iter().enumerate() {
        place[*j] = i;
    }
    let mut h = vec![vec![0.0; k]; k];
    for (r, v) in rows.iter().zip(runs) {
        let members: Vec<usize> = (r.0..r.1).map(|j| place[j]).filter(|i| *i != usize::MAX).collect();
        let weight = r.2 / (v * v);
        for (a, i) in members.iter().enumerate() {
            for j in &members[a..] {
                h[*i][*j] += weight;
            }
        }
    }
    let largest = (0..k).map(|i| h[i][i]).fold(0.0, f64::max);
    for i in 0..k {
        h[i][i] += 1e-12 * largest;
        for j in 0..i {
            h[i][j] = h[j][i];
        }
    }
    // Cholesky, then two solves: H x = D and H y = 1.
    for i in 0..k {
        for j in 0..=i {
            let mut s = h[i][j];
            for m in 0..j {
                s -= h[i][m] * h[j][m];
            }
            if i == j {
                if s.is_nan() || s <= 0.0 {
                    return None;
                }
                h[i][i] = s.sqrt();
            } else {
                h[i][j] = s / h[j][j];
            }
        }
    }
    let solve = |b: Vec<f64>| {
        let mut x = b;
        for i in 0..k {
            for j in 0..i {
                x[i] -= h[i][j] * x[j];
            }
            x[i] /= h[i][i];
        }
        for i in (0..k).rev() {
            for j in i + 1..k {
                x[i] -= h[j][i] * x[j];
            }
            x[i] /= h[i][i];
        }
        x
    };
    let x = solve(free.iter().map(|j| d[*j] - n).collect());
    let y = solve(vec![1.0; k]);
    let shift = x.iter().sum::<f64>() / y.iter().sum::<f64>();
    Some(x.iter().zip(&y).map(|(x, y)| x - shift * y).collect())
}

/// A test that several samples share one survival curve.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    /// The weighted sum over failure times of each sample's failures less those expected.
    pub excess: Vec<f64>,
    /// Failures observed and expected (unweighted) for each sample.
    pub observed: Vec<f64>,
    pub expected: Vec<f64>,
    pub chi_square: f64,
    /// The samples less 1, less any that leave no information.
    pub df: usize,
}

/// The log-rank test (Mantel and Haenszel's weights of 1; Savage's scores), or Wilcoxon's
/// (Gehan's and Breslow's, each failure time weighted by the units then at risk), of samples with
/// exact and right-censored times. None unless every record is one of those and two samples have
/// units.
pub fn compare(samples: &[&Data], by_risk: bool) -> Option<Comparison> {
    let g = samples.len();
    let tables: Vec<Vec<Tied>> = samples.iter().map(|d| tied(d)).collect::<Option<_>>()?;
    let mut times: Vec<f64> = tables.iter().flatten().filter(|t| t.failed > 0.0).map(|t| t.time).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    if times.is_empty() || tables.iter().filter(|t| !t.is_empty()).count() < 2 {
        return None;
    }
    let total: f64 = tables.iter().flatten().map(|t| t.failed + t.removed).sum();
    let mut at_risk: Vec<f64> = tables.iter().map(|t| t.iter().map(|t| t.failed + t.removed).sum()).collect();
    let mut next = vec![0usize; g];
    let mut excess = vec![Dd::ZERO; g];
    let mut expected = vec![Dd::ZERO; g];
    let mut observed = vec![0.0; g];
    let mut v = vec![vec![Dd::ZERO; g]; g];
    for time in times {
        let mut failed = vec![0.0; g];
        for i in 0..g {
            while let Some(t) = tables[i].get(next[i]).filter(|t| t.time < time) {
                at_risk[i] -= t.failed + t.removed;
                next[i] += 1;
            }
            if let Some(t) = tables[i].get(next[i]).filter(|t| t.time == time) {
                failed[i] = t.failed;
            }
        }
        let (n, d): (f64, f64) = (at_risk.iter().sum(), failed.iter().sum());
        // Units rather than n itself, so the weights stay near 1.
        let w = if by_risk { n / total } else { 1.0 };
        for i in 0..g {
            let e = Dd::product(at_risk[i], d) / Dd::new(n);
            observed[i] += failed[i];
            expected[i] = expected[i] + e;
            excess[i] = excess[i] + (Dd::new(failed[i]) - e).mul_f64(w);
            if n > 1.0 {
                let scale = Dd::new(w * w) * Dd::new(d) * Dd::new(n - d) / Dd::new(n - 1.0);
                for j in 0..g {
                    let share = if i == j { Dd::new(n - at_risk[i]) } else { Dd::new(-at_risk[j]) };
                    v[i][j] = v[i][j] + scale * Dd::new(at_risk[i]) / Dd::new(n) * share / Dd::new(n);
                }
            }
        }
    }
    let excess: Vec<f64> = excess.into_iter().map(Dd::to_f64).collect();
    // A generalized inverse: Gauss and Jordan's elimination in Dd, leaving out what has no pivot.
    let mut a: Vec<Vec<Dd>> = v.iter().zip(&excess).map(|(row, e)| row.iter().copied().chain([Dd::new(*e)]).collect()).collect();
    let size: Vec<f64> = (0..g).map(|i| v[i][i].to_f64()).collect();
    let mut left: Vec<usize> = (0..g).collect();
    let mut pivots = Vec::new();
    while let Some(at) = left
        .iter()
        .copied()
        .filter(|i| size[*i] > 0.0 && a[*i][*i].to_f64() > 1e-12 * size[*i])
        .max_by(|i, j| (a[*i][*i].to_f64() / size[*i]).total_cmp(&(a[*j][*j].to_f64() / size[*j])))
    {
        left.retain(|i| *i != at);
        pivots.push(at);
        let pivot = a[at][at];
        for x in a[at].iter_mut() {
            *x = *x / pivot;
        }
        let row = a[at].clone();
        for (i, other) in a.iter_mut().enumerate() {
            if i != at {
                let factor = other[at];
                for (x, y) in other.iter_mut().zip(&row) {
                    *x = *x - factor * *y;
                }
            }
        }
    }
    let chi_square = crate::double_double::sum(pivots.iter().map(|i| a[*i][g].mul_f64(excess[*i]))).to_f64().max(0.0);
    let by_units = if by_risk { total } else { 1.0 };
    Some(Comparison {
        excess: excess.iter().map(|e| e * by_units).collect(),
        observed,
        expected: expected.into_iter().map(Dd::to_f64).collect(),
        chi_square,
        df: pivots.len(),
    })
}

/// How the points of a probability plot are placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Positions {
    /// (i − 0.3)/(n + 0.4), with Johnson's adjusted ranks i when units were removed (the default).
    MedianRank,
    /// i/(n + 1), and Herd and Johnson's product when units were removed.
    HerdJohnson,
    /// (i − ½)/n: the middle of each step of Kaplan and Meier's estimate.
    ModifiedKaplanMeier,
    /// Each step's own end, the last pulled a tenth of the way back when it is 1.
    KaplanMeier,
}

/// A point of a probability plot: the time, the chance of failing by it, 1 less that, and the
/// failures it stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plotted {
    pub time: f64,
    pub p: f64,
    pub q: f64,
    pub weight: f64,
}

/// The plotting positions of exact and right-censored times, failures before removals at the same
/// time, one point for each failed unit (tied failures at the positions their order gives them).
/// Frequencies must be whole. None when a record is of another kind; `turnbull_points` takes those.
pub fn positions(data: &Data, method: Positions) -> Option<Vec<Plotted>> {
    let tied = tied(data)?;
    let n: f64 = tied.iter().map(|t| t.failed + t.removed).sum();
    let mut out: Vec<Plotted> = Vec::new();
    let mut before = 0.0;
    // Johnson's rank, or the survival of a product estimate.
    let (mut rank, mut survival) = (0.0f64, 1.0f64);
    for t in &tied {
        let mut done = 0.0;
        while done < t.failed {
            // The unit's place i from 1 and the units still on test with it.
            let i = before + done + 1.0;
            let left = n - i + 1.0;
            let last = survival;
            let p = match method {
                Positions::MedianRank => {
                    rank = (left * rank + n + 1.0) / (left + 1.0);
                    (rank - 0.3) / (n + 0.4)
                }
                Positions::HerdJohnson => {
                    survival *= left / (left + 1.0);
                    1.0 - survival
                }
                Positions::ModifiedKaplanMeier => {
                    survival *= (left - 1.0) / left;
                    1.0 - 0.5 * (last + survival)
                }
                Positions::KaplanMeier => {
                    survival *= (left - 1.0) / left;
                    if survival <= 0.0 { 1.0 - 0.1 * last } else { 1.0 - survival }
                }
            };
            let q = match method {
                Positions::MedianRank => (n + 0.7 - rank) / (n + 0.4),
                Positions::HerdJohnson => survival,
                Positions::ModifiedKaplanMeier => 0.5 * (last + survival),
                Positions::KaplanMeier => {
                    if survival <= 0.0 {
                        0.1 * last
                    } else {
                        survival
                    }
                }
            };
            out.push(Plotted { time: t.time, p, q, weight: 1.0 });
            done += 1.0;
        }
        before += t.failed + t.removed;
    }
    Some(out)
}

/// The chances toward which the iterative convex minorant algorithm steps: with F_j their running
/// sum, each record's P = F_to − F_from, the maximum of the likelihood's second-order expansion with
/// a diagonal Hessian over every F that never falls, by pooling adjacent violators.
fn minorant(rows: &[(usize, usize, f64)], p: &[f64]) -> Vec<f64> {
    let m = p.len();
    let mut cumulative = vec![0.0; m + 1];
    for j in 0..m {
        cumulative[j + 1] = cumulative[j] + p[j];
    }
    let (mut slope, mut weight) = (vec![0.0; m + 1], vec![0.0; m + 1]);
    for r in rows {
        let v: f64 = if r.1 - r.0 < 64 { p[r.0..r.1].iter().sum() } else { cumulative[r.1] - cumulative[r.0] };
        let (a, b) = (r.2 / v, r.2 / v / v);
        slope[r.1] += a;
        slope[r.0] -= a;
        weight[r.1] += b;
        weight[r.0] += b;
    }
    // Pools of (mean, weight, count).
    let mut pools: Vec<(f64, f64, usize)> = Vec::new();
    for j in 1..m {
        let w = weight[j].max(1e-300);
        pools.push((cumulative[j] + slope[j] / w, w, 1));
        while let [.., a, b] = pools[..]
            && a.0 >= b.0
        {
            pools.pop();
            let w = a.1 + b.1;
            *pools.last_mut().expect("two pools") = (a.0 + (b.0 - a.0) * (b.1 / w), w, a.2 + b.2);
        }
    }
    let mut out = Vec::with_capacity(m);
    let mut before = 0.0;
    for (mean, _, count) in pools {
        let at = mean.clamp(0.0, 1.0);
        out.push(at - before);
        out.extend(std::iter::repeat_n(0.0, count - 1));
        before = at;
    }
    out.push(1.0 - before);
    out
}

/// The points of a probability plot from Turnbull's estimate: the chance of having failed by the
/// end of each innermost interval, those without an end or with a chance of 1 left out.
pub fn turnbull_points(estimate: &Turnbull, units: f64) -> Vec<Plotted> {
    let mut sum = 0.0;
    let mut out = Vec::new();
    for m in &estimate.masses {
        sum += m.chance;
        if m.end.is_finite() && sum < 1.0 - 1e-12 {
            out.push(Plotted { time: m.end, p: sum, q: 1.0 - sum, weight: m.chance * units });
        }
    }
    out
}
