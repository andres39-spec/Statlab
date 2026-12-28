//! How well predictions fit what happened, in the measures every predictive command reports.

use crate::sum::fsum;

/// Predictions of numbers against the numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberFit {
    /// 1 − Σ(y − ŷ)²/Σ(y − ȳ)², with ȳ the mean of the numbers judged; NaN when they are all the same.
    pub r2: f64,
    pub rmse: f64,
    pub mae: f64,
    pub sse: f64,
    pub sst: f64,
}

pub fn numbers(y: &[f64], fit: &[f64]) -> NumberFit {
    let n = y.len() as f64;
    let mean = fsum(y.iter().map(|v| v / n));
    let off = fsum(y.iter().map(|v| v - mean)) / n;
    let sse = fsum(y.iter().zip(fit).map(|(a, b)| (a - b) * (a - b)));
    let sst = fsum(y.iter().map(|v| (v - mean - off) * (v - mean - off)));
    let mae = fsum(y.iter().zip(fit).map(|(a, b)| (a - b).abs())) / n;
    NumberFit { r2: if sst > 0.0 { 1.0 - sse / sst } else { f64::NAN }, rmse: (sse / n).sqrt(), mae, sse, sst }
}

/// The counts of each true class (rows) predicted as each class (columns), row after row.
pub fn confusion(y: &[u32], predicted: &[u32], classes: usize) -> Vec<u32> {
    let mut table = vec![0; classes * classes];
    for (&a, &b) in y.iter().zip(predicted) {
        table[a as usize * classes + b as usize] += 1;
    }
    table
}

/// The mean of −ln of the chance each row's own class was given, a chance below 1/(2n) counting as
/// 1/(2n), n the rows judged: one row given no chance at all would otherwise make it infinite.
pub fn log_loss(chance_of_own: &[f64]) -> f64 {
    let n = chance_of_own.len() as f64;
    let least = 0.5 / n;
    fsum(chance_of_own.iter().map(|p| -p.max(least).ln())) / n
}

/// The receiver operating characteristic of a score for an event, and the area under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Roc {
    /// (threshold, share of non-events at or above it, share of events at or above it), from the
    /// highest score down; the first point is (∞, 0, 0).
    pub points: Vec<(f64, f64, f64)>,
    /// The chance that an event scores higher than a non-event, a tie counting ½.
    pub area: f64,
}

/// `None` unless there are both events and non-events.
pub fn roc(event: &[bool], score: &[f64]) -> Option<Roc> {
    let events = event.iter().filter(|e| **e).count() as u64;
    let others = event.len() as u64 - events;
    if events == 0 || others == 0 {
        return None;
    }
    let mut order: Vec<usize> = (0..event.len()).collect();
    order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
    let mut points = vec![(f64::INFINITY, 0.0, 0.0)];
    let (mut tp, mut fp, mut twice) = (0u64, 0u64, 0u64);
    let mut i = 0;
    while i < order.len() {
        let s = score[order[i]];
        let (mut hits, mut misses) = (0, 0);
        while i < order.len() && score[order[i]] == s {
            if event[order[i]] {
                hits += 1;
            } else {
                misses += 1;
            }
            i += 1;
        }
        twice += misses * (2 * tp + hits);
        tp += hits;
        fp += misses;
        points.push((s, fp as f64 / others as f64, tp as f64 / events as f64));
    }
    Some(Roc { points, area: twice as f64 / 2.0 / (events as f64 * others as f64) })
}
