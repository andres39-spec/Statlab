//! Graph › Advanced plots › Wafer plot (P10): measurements, or pass and fail, at their places on a
//! wafer, with the numbers that go with the map.
//!
//! - Sites at (x, y) mm from the wafer's centre; the diameter given, or the smallest standard one
//!   that holds every site. Sites within the edge exclusion are shown but kept out of the numbers.
//! - One map a wafer, or one for them all; a site's value is the mean of its readings, or the
//!   share of its dies that pass.
//! - Values: the mean, s and the non-uniformity by the range, (max − min)/(2·|mean|), and by σ,
//!   s/|mean| (none when the values change sign, since then the mean says nothing about their
//!   size); the rings, of equal width; and the pattern by least squares, v = b₀ + b₁(x/R) + b₂(y/R)
//!   + b₃(r/R)²: the plane's side-to-side tilt, 2√(b₁² + b₂²) from edge to edge, and the
//!   centre-to-edge change b₃, each by the F test of what the fit loses without it. Fitted
//!   together, neither inflates the other's error. The centre-to-edge change needs sites at
//!   different distances: (r/R)² must span at least a tenth.
//! - Pass and fail: the yield, whole, by ring and by quadrant, and the lowest ring and quadrant
//!   against the rest by Fisher's exact test, its p-value times the number compared (Bonferroni),
//!   since the lowest was picked by looking.
//! - The smooth shading: Shepard's inverse-distance mean of the sites (surface_grid.rs), in mm.
//!
//! Held to scripts/references/waferPlot.py (exact fractions and mpmath).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::{LeastSquares, least_squares};

use crate::EngineError;
use crate::anova::{centred, f_sf};
use crate::basic_tests::fisher;
use crate::means_tests::Alternative;
use crate::parts::in_square_range;
use crate::surface_grid::{inverse_distance, mean};

/// The usual wafer diameters, mm.
pub const DIAMETERS: [f64; 5] = [100.0, 125.0, 150.0, 200.0, 300.0];
pub const MOST_WAFERS: usize = 25;
pub const MOST_RINGS: usize = 10;
/// The most sites on one map, and on all of them.
pub const MOST_SITES: usize = 5000;
pub const MOST_SITES_ALL: usize = 30_000;
/// The shading's nodes a side: on one map, and on each of several.
pub const MESH: usize = 41;
pub const MESH_MANY: usize = 25;
/// A site this close to a border, as a share of a ring's width or of the radius, is on it.
const NEAR: f64 = 1e-9;
/// The least that (r/R)² must span over the sites for the centre-to-edge change to be fitted.
const LEAST_REACH: f64 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaferLayout {
    Each,
    Stack,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WaferInput {
    pub x: Vec<Option<f64>>,
    pub y: Vec<Option<f64>>,
    /// The measurements, or each die's code by its place among the codes: one of the two.
    pub values: Option<Vec<Option<f64>>>,
    pub codes: Option<Vec<Option<usize>>>,
    /// Whether each code passes.
    pub passes: Vec<bool>,
    pub wafers: Option<Vec<Option<usize>>>,
    pub wafer_count: usize,
    pub layout: WaferLayout,
    pub diameter: Option<f64>,
    /// The edge exclusion, mm.
    pub exclusion: f64,
    pub rings: usize,
    pub smooth: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Site {
    pub x: f64,
    pub y: f64,
    /// The readings, or dies, there.
    #[serde(rename = "N")]
    pub n: usize,
    pub excluded: bool,
    /// The mean of the readings, or the percentage that pass.
    pub value: f64,
    pub passes: Option<usize>,
    /// The code, when every die there has the same one.
    pub code: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ring {
    #[serde(rename = "N")]
    pub n: usize,
    pub mean: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tilt {
    /// b₁ and b₂: the change from the centre to the edge along x and along y.
    pub x: f64,
    pub y: f64,
    /// The change from edge to edge along the steepest direction.
    pub size: f64,
    /// Toward which side it rises, in degrees counterclockwise from +x.
    pub direction: f64,
    #[serde(rename = "F")]
    pub f: f64,
    pub p: f64,
    #[serde(rename = "DF")]
    pub df: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bowl {
    /// b₃: the edge less the centre.
    pub size: f64,
    #[serde(rename = "F")]
    pub f: f64,
    pub p: f64,
    #[serde(rename = "DF")]
    pub df: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValueSummary {
    pub mean: f64,
    pub sd: f64,
    pub min: f64,
    pub max: f64,
    /// The non-uniformity by the range and by σ, in percent.
    pub by_range: Option<f64>,
    pub by_sigma: Option<f64>,
    pub rings: Vec<Ring>,
    pub tilt: Option<Tilt>,
    pub bowl: Option<Bowl>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Yield {
    #[serde(rename = "N")]
    pub n: usize,
    pub passes: usize,
    #[serde(rename = "yield")]
    pub share: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YieldSummary {
    #[serde(rename = "N")]
    pub n: usize,
    pub passes: usize,
    #[serde(rename = "yield")]
    pub share: f64,
    /// The dies of each code.
    pub codes: Vec<usize>,
    pub rings: Vec<Yield>,
    pub lowest_ring: Option<usize>,
    pub ring_p: Option<f64>,
    /// Upper right, upper left, lower left and lower right.
    pub quadrants: Vec<Yield>,
    pub lowest_quadrant: Option<usize>,
    pub quadrant_p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WaferMap {
    /// The wafer, by its place among their names; none for a single map.
    pub wafer: Option<usize>,
    /// The sites the numbers use, and those the edge exclusion leaves out.
    #[serde(rename = "N")]
    pub n: usize,
    pub excluded: usize,
    pub sites: Vec<Site>,
    pub values: Option<ValueSummary>,
    pub yields: Option<YieldSummary>,
    /// The shading's nodes from the bottom row up, none off the wafer.
    pub shading: Option<Vec<Vec<Option<f64>>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WaferOutput {
    pub rows: usize,
    pub missing: usize,
    pub diameter: f64,
    /// How far from the centre the farthest site lies.
    pub farthest: f64,
    /// The smallest and the largest site over every map.
    pub low: f64,
    pub high: f64,
    pub maps: Vec<WaferMap>,
}

/// A site the numbers use, with its ring.
struct Used {
    x: f64,
    y: f64,
    value: f64,
    ring: usize,
    codes: Vec<usize>,
}

/// The quadrant of a place, a site on an axis in the one that follows it counterclockwise; none
/// for the centre.
fn quadrant(x: f64, y: f64) -> Option<usize> {
    if x > 0.0 && y >= 0.0 {
        Some(0)
    } else if x <= 0.0 && y > 0.0 {
        Some(1)
    } else if x < 0.0 && y <= 0.0 {
        Some(2)
    } else if x >= 0.0 && y < 0.0 {
        Some(3)
    } else {
        None
    }
}

/// The F test of what a fit loses without some terms: F (none for a fit that leaves no error, or
/// no degrees of freedom to judge it by) and its p-value.
fn loss_test(fit: &LeastSquares, own: &[usize], df: usize) -> (f64, f64) {
    if df == 0 {
        return (f64::NAN, f64::NAN);
    }
    let loss = fit.adjusted_ss(own);
    if fit.sse <= 1e-26 * fit.sst {
        return (f64::NAN, 0.0);
    }
    let f = (loss / own.len() as f64) / (fit.sse / df as f64);
    (f, f_sf(f, own.len() as f64, df as f64))
}

/// The tilt and the centre-to-edge change by least squares.
fn pattern(used: &[Used], radius: f64) -> (Option<Tilt>, Option<Bowl>) {
    let values: Vec<f64> = used.iter().map(|u| u.value).collect();
    if values.iter().all(|v| *v == values[0]) {
        return (None, None);
    }
    let r = Dd::new(radius);
    let along = |at: fn(&Used) -> f64| -> Vec<Dd> { used.iter().map(|u| Dd::new(at(u)) / r).collect() };
    let (x, y) = (along(|u| u.x), along(|u| u.y));
    let mut out: Vec<Dd> = x.iter().zip(&y).map(|(x, y)| x.square() + y.square()).collect();
    // Sites all at about one distance from the centre say nothing about how it differs from the
    // edge: the column becomes a second constant, which the fit leaves out.
    let ends = out.iter().fold((f64::INFINITY, 0.0f64), |ends, v| (ends.0.min(v.hi), ends.1.max(v.hi)));
    if ends.1 - ends.0 < LEAST_REACH {
        out = vec![Dd::ONE; used.len()];
    }
    let fit = least_squares(&[vec![Dd::ONE; used.len()], x, y, out], &values, None);
    let df = used.len() - fit.rank;
    let tilt = (!fit.aliased[1] && !fit.aliased[2]).then(|| {
        let (bx, by) = (fit.coefficients[1], fit.coefficients[2]);
        let (f, p) = loss_test(&fit, &[1, 2], df);
        Tilt { x: bx, y: by, size: 2.0 * bx.hypot(by), direction: by.atan2(bx).to_degrees(), f, p, df }
    });
    let bowl = (!fit.aliased[3]).then(|| {
        let (f, p) = loss_test(&fit, &[3], df);
        Bowl { size: fit.coefficients[3], f, p, df }
    });
    (tilt, bowl)
}

fn value_summary(used: &[Used], radius: f64, rings: usize) -> ValueSummary {
    let values: Vec<f64> = used.iter().map(|u| u.value).collect();
    let centre = centred(&values);
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sd = if centre.n > 1 { (centre.ss / (centre.n - 1) as f64).sqrt() } else { f64::NAN };
    let one_sign = low > 0.0 || high < 0.0;
    let size = centre.mean.abs();
    let profile = (0..rings)
        .map(|k| {
            let own: Vec<f64> = used.iter().filter(|u| u.ring == k).map(|u| u.value).collect();
            Ring {
                n: own.len(),
                mean: (!own.is_empty()).then(|| mean(&own)),
                min: own.iter().copied().reduce(f64::min),
                max: own.iter().copied().reduce(f64::max),
            }
        })
        .collect();
    let (tilt, bowl) = pattern(used, radius);
    ValueSummary {
        mean: centre.mean,
        sd,
        min: low,
        max: high,
        by_range: one_sign.then(|| 100.0 * ((high - low) / (2.0 * size))),
        by_sigma: (one_sign && centre.n > 1).then(|| 100.0 * (sd / size)),
        rings: profile,
        tilt,
        bowl,
    }
}

/// The yield of each part, and the lowest one against the rest.
fn yields_by(dies: &[(Option<usize>, bool)], count: usize) -> (Vec<Yield>, Option<usize>, Option<f64>) {
    let mut table = vec![(0usize, 0usize); count];
    for (part, pass) in dies {
        if let Some(part) = part {
            table[*part].0 += 1;
            table[*part].1 += usize::from(*pass);
        }
    }
    let held: Vec<usize> = (0..count).filter(|&k| table[k].0 > 0).collect();
    let (mut lowest, mut p) = (None, None);
    if held.len() > 1 {
        // The lowest passes/n, compared in whole numbers, the first where several tie.
        let least = held.iter().copied().reduce(|a, b| if table[b].1 * table[a].0 < table[a].1 * table[b].0 { b } else { a });
        if let Some(k) = least {
            let (n, passes) = table[k];
            let (rest_n, rest) = table.iter().enumerate().filter(|(j, _)| *j != k).fold((0, 0), |sum, (_, t)| (sum.0 + t.0, sum.1 + t.1));
            let one = fisher(passes as f64, n as f64, rest as f64, rest_n as f64, Alternative::NotEqual);
            p = Some((held.len() as f64 * one).min(1.0));
            lowest = Some(k);
        }
    }
    let table = table.into_iter().map(|(n, passes)| Yield { n, passes, share: percent(passes, n) }).collect();
    (table, lowest, p)
}

fn percent(passes: usize, n: usize) -> Option<f64> {
    (n > 0).then(|| 100.0 * passes as f64 / n as f64)
}

fn yield_summary(used: &[Used], passes: &[bool], rings: usize) -> YieldSummary {
    let dies = |part: &dyn Fn(&Used) -> Option<usize>| -> Vec<(Option<usize>, bool)> {
        used.iter().flat_map(|u| u.codes.iter().map(|&c| (part(u), passes[c])).collect::<Vec<_>>()).collect()
    };
    let by_ring = dies(&|u| Some(u.ring));
    let good = by_ring.iter().filter(|(_, pass)| *pass).count();
    let mut codes = vec![0; passes.len()];
    for code in used.iter().flat_map(|u| &u.codes) {
        codes[*code] += 1;
    }
    let (ring_table, lowest_ring, ring_p) = yields_by(&by_ring, rings);
    let (quadrants, lowest_quadrant, quadrant_p) = yields_by(&dies(&|u| quadrant(u.x, u.y)), 4);
    YieldSummary {
        n: by_ring.len(),
        passes: good,
        share: percent(good, by_ring.len()).unwrap_or(f64::NAN),
        codes,
        rings: ring_table,
        lowest_ring,
        ring_p,
        quadrants,
        lowest_quadrant,
        quadrant_p,
    }
}

fn shade(used: &[Used], radius: f64, mesh: usize) -> Vec<Vec<Option<f64>>> {
    let values: Vec<f64> = used.iter().map(|u| u.value).collect();
    let centre = mean(&values);
    let departures: Vec<f64> = values.iter().map(|v| v - centre).collect();
    let node = |k: usize| ((2 * k) as f64 / (mesh - 1) as f64 - 1.0) * radius;
    (0..mesh)
        .map(|b| {
            (0..mesh)
                .map(|a| {
                    let (x, y) = (node(a), node(b));
                    // On the wafer, by whole numbers: (2a − (m − 1))² + (2b − (m − 1))² ≤ (m − 1)².
                    let half = mesh as i64 - 1;
                    let (da, db) = (2 * a as i64 - half, 2 * b as i64 - half);
                    (da * da + db * db <= half * half).then(|| {
                        let d2: Vec<f64> = used.iter().map(|u| (u.x - x) * (u.x - x) + (u.y - y) * (u.y - y)).collect();
                        inverse_distance(&d2, &values, centre, &departures)
                    })
                })
                .collect()
        })
        .collect()
}

pub fn wafer_plot(input: &WaferInput) -> Result<WaferOutput, EngineError> {
    if input.values.is_some() == input.codes.is_some() {
        return Err(EngineError::new("Give a column of values or a column of codes."));
    }
    if !(1..=MOST_RINGS).contains(&input.rings) {
        return Err(EngineError::new(format!("Give from 1 to {MOST_RINGS} rings.")));
    }
    let length = input.x.len().max(input.y.len());
    let cell = |column: &[Option<f64>], i: usize| column.get(i).copied().flatten().filter(|v| v.is_finite()).map(|v| v + 0.0);
    let whole = |column: &[Option<usize>], i: usize| column.get(i).copied().flatten();
    // Each row's place, its value or code, and its wafer.
    let (mut rows, mut missing): (Vec<(f64, f64, f64, usize, usize)>, usize) = (Vec::new(), 0);
    let length = length.max(input.values.as_ref().map_or(0, Vec::len)).max(input.codes.as_ref().map_or(0, Vec::len));
    for i in 0..length {
        let (x, y) = (cell(&input.x, i), cell(&input.y, i));
        let value = match (&input.values, &input.codes) {
            (Some(values), _) => cell(values, i).map(|v| (v, 0)),
            (_, Some(codes)) => whole(codes, i).filter(|c| *c < input.passes.len()).map(|c| (0.0, c)),
            _ => None,
        };
        let wafer = input.wafers.as_ref().map_or(Some(0), |w| whole(w, i).filter(|w| *w < input.wafer_count));
        match (x, y, value, wafer) {
            (Some(x), Some(y), Some((v, c)), Some(w)) => rows.push((x, y, v, c, w)),
            _ if x.is_none() && y.is_none() && value.is_none() && (wafer.is_none() || input.wafers.is_none()) => {}
            _ => missing += 1,
        }
    }
    if rows.len() < 3 {
        return Err(EngineError::new("Give at least 3 rows with a position and a value."));
    }
    let farthest = rows.iter().map(|r| r.0.hypot(r.1)).fold(0.0, f64::max);
    let holds = |diameter: f64| 2.0 * farthest <= diameter * (1.0 + NEAR);
    let diameter = match input.diameter {
        Some(d) if !(d > 0.0 && d <= 1e6) => return Err(EngineError::new("The diameter must be a number above 0, in mm.")),
        Some(d) if !holds(d) => {
            return Err(EngineError::new(
                "A site lies outside the wafer: give a larger diameter, with positions in mm from the wafer's centre.",
            ));
        }
        Some(d) => d,
        None => DIAMETERS.into_iter().find(|&d| holds(d)).ok_or_else(|| {
            EngineError::new(
                "A site lies past the edge of a 300 mm wafer: give the diameter, with positions in mm from the wafer's centre.",
            )
        })?,
    };
    let radius = diameter / 2.0;
    if !(input.exclusion >= 0.0 && input.exclusion < radius) {
        return Err(EngineError::new("The edge exclusion must be from 0 to less than the wafer's radius."));
    }
    let keep = radius - input.exclusion + radius * NEAR;
    let each = input.layout == WaferLayout::Each && input.wafers.is_some();
    let present: Vec<usize> = {
        let mut seen: Vec<usize> = rows.iter().map(|r| r.4).collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    };
    if each && present.len() > MOST_WAFERS {
        return Err(EngineError::new(format!("Draw at most {MOST_WAFERS} wafers one by one, or stack them on one map.")));
    }
    if let Some(values) = &input.values {
        in_square_range(values.iter().flatten())?;
    }

    let mesh = if each && input.wafer_count > 1 { MESH_MANY } else { MESH };
    let mut maps = Vec::new();
    let mut all_sites = 0;
    for wafer in if each { present.iter().map(|&w| Some(w)).collect() } else { vec![None] } {
        let mut places: HashMap<(u64, u64), usize> = HashMap::new();
        let mut found: Vec<(f64, f64, Vec<f64>, Vec<usize>)> = Vec::new();
        for (x, y, v, c, _) in rows.iter().filter(|r| wafer.is_none_or(|w| r.4 == w)) {
            let at = *places.entry((x.to_bits(), y.to_bits())).or_insert_with(|| {
                found.push((*x, *y, Vec::new(), Vec::new()));
                found.len() - 1
            });
            found[at].2.push(*v);
            found[at].3.push(*c);
        }
        all_sites += found.len();
        if found.len() > MOST_SITES || all_sites > MOST_SITES_ALL {
            return Err(EngineError::new(format!(
                "Too many different sites to draw: at most {MOST_SITES} on a wafer and {MOST_SITES_ALL} on all of them."
            )));
        }
        let (mut sites, mut used) = (Vec::with_capacity(found.len()), Vec::new());
        for (x, y, readings, codes) in found {
            let r = x.hypot(y);
            let excluded = r > keep;
            let n = readings.len();
            let site = if input.values.is_some() {
                Site { x, y, n, excluded, value: mean(&readings), passes: None, code: None }
            } else {
                let good = codes.iter().filter(|c| input.passes[**c]).count();
                let code = codes.iter().all(|c| *c == codes[0]).then_some(codes[0]);
                Site { x, y, n, excluded, value: 100.0 * good as f64 / n as f64, passes: Some(good), code }
            };
            if !excluded {
                let place = r / radius * input.rings as f64;
                let nearest = place.round();
                let ring = if (place - nearest).abs() <= NEAR { nearest } else { place.floor() } as usize;
                used.push(Used { x, y, value: site.value, ring: ring.min(input.rings - 1), codes });
            }
            sites.push(site);
        }
        if used.is_empty() {
            return Err(EngineError::new("The edge exclusion leaves no site on a wafer."));
        }
        let by_value = input.values.is_some();
        maps.push(WaferMap {
            wafer,
            n: used.len(),
            excluded: sites.len() - used.len(),
            values: by_value.then(|| value_summary(&used, radius, input.rings)),
            yields: (!by_value).then(|| yield_summary(&used, &input.passes, input.rings)),
            shading: input.smooth.then(|| shade(&used, radius, mesh)),
            sites,
        });
    }
    let shown = || maps.iter().flat_map(|m| &m.sites).filter(|s| !s.excluded).map(|s| s.value);
    let (low, high) = (shown().fold(f64::INFINITY, f64::min), shown().fold(f64::NEG_INFINITY, f64::max));
    Ok(WaferOutput { rows: rows.len(), missing, diameter, farthest, low, high, maps })
}
