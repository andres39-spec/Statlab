//! Correspondence analysis (P11): a table of counts, or several variables' categories, as points on
//! a map.
//!
//! - Simple: the table's standardized residuals sᵢⱼ = (pᵢⱼ − rᵢcⱼ)/√(rᵢcⱼ), p the cells' shares of
//!   the total and r and c the rows' and columns' masses, have Σs² = χ²/n, the total inertia. The
//!   eigenvalues of SSᵀ or SᵀS, whichever is smaller, are the axes' inertias λ, by Jacobi's
//!   rotations in double-double, each residual worked as (n·Nᵢⱼ − RᵢCⱼ)/(n√(RᵢCⱼ)), whose top is
//!   exact for counts below 2⁵³.
//! - Multiple: the same analysis of the indicator matrix of Q variables with J categories, a row for
//!   each row of data. The categories' cross products need only Burt's table, so its size does not
//!   grow with the rows: (n·bⱼₖ − nⱼnₖ)/(nQ√(nⱼnₖ)). The total inertia is J/Q − 1.
//! - A point's standard coordinates are the singular vector over √mass and its principal ones √λ
//!   times those; its contribution to an axis is the squared singular vector, its squared
//!   correlation with one its principal coordinate squared over its squared chi-square distance from
//!   the center, and its quality the sum of those over the axes kept.
//! - A supplementary point is placed by the other side's standard coordinates, averaged by its
//!   profile, and moves nothing.
//! - Each axis is turned so that the row (the category, for several variables) that makes most of it
//!   lies on its positive side. Axes with the same inertia have no direction of their own, and none
//!   are given.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::incomplete::gamma_inc;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::principal_components::{MOST_ROWS, TIE_SHARE, binary_exponent, jacobi, must_turn};

/// The most rows and columns of a table, and the most categories of all the variables together.
pub const MOST_CATEGORIES: usize = 100;
/// The most variables of a multiple correspondence analysis.
pub const MOST_VARIABLES: usize = 50;
/// A total inertia, or a squared distance from the center, up to this is only rounding.
const NOTHING: f64 = 1e-28;
/// A count this small beside the largest is refused, since the masses would keep no digits.
const APART: f64 = 1e-15;
/// An axis's share of the largest inertia below which it is none.
const ZERO: f64 = 1e-24;

/// A variable of a multiple correspondence analysis.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    pub name: String,
    pub levels: Vec<String>,
    /// Each row's category, by its place in `levels`; none where missing.
    pub codes: Vec<Option<usize>>,
    /// Whether it is supplementary: placed on the map, but not used to draw it.
    #[serde(default)]
    pub extra: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CorrespondenceInput {
    /// "simple" (a table) or "multiple" (several variables).
    pub analysis: String,
    #[serde(default)]
    pub row_names: Vec<String>,
    #[serde(default)]
    pub column_names: Vec<String>,
    /// A table as typed, null for a blank cell (taken as 0).
    #[serde(default)]
    pub counts: Option<Vec<Vec<Option<f64>>>>,
    /// Or the rows of data that make it: each one's row and column of the table.
    #[serde(default)]
    pub row_codes: Option<Vec<Option<usize>>>,
    #[serde(default)]
    pub column_codes: Option<Vec<Option<usize>>>,
    /// How many times each row of data counts; once each without them.
    #[serde(default)]
    pub frequencies: Option<Vec<Option<f64>>>,
    /// The supplementary rows and columns of a table, by their places.
    #[serde(default)]
    pub extra_rows: Vec<usize>,
    #[serde(default)]
    pub extra_columns: Vec<usize>,
    #[serde(default)]
    pub variables: Vec<Variable>,
    /// How many axes to give.
    pub components: usize,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn no_counts(name: &str) -> EngineError {
    err(format!("{name} has no counts in the categories analyzed, so it has no profile: leave it out."))
}

/// The axes with some inertia, the largest first, and each one's unit vector on the side whose
/// cross products were decomposed.
fn axes_of(gram: &[Vec<Dd>]) -> (Vec<Dd>, Vec<Vec<Dd>>) {
    let (values, vectors) = jacobi(gram);
    let mut order: Vec<usize> = (0..gram.len()).collect();
    order.sort_by(|&a, &b| values[b].to_f64().total_cmp(&values[a].to_f64()));
    let largest = values[order[0]].to_f64();
    order.retain(|&k| values[k].to_f64() > ZERO * largest);
    (order.iter().map(|&k| values[k]).collect(), order.iter().map(|&k| vectors.iter().map(|row| row[k]).collect()).collect())
}

/// What the points of a map share: the axes' inertias, which of them stand alone, how many are
/// kept, and the scale the counts were worked in.
struct Map {
    inertias: Vec<Dd>,
    tied: Vec<bool>,
    kept: usize,
    total: Dd,
    shift: i32,
}

impl Map {
    fn new(inertias: Vec<Dd>, total: Dd, components: usize, shift: i32) -> Map {
        let largest = inertias[0].to_f64();
        let tied = (0..inertias.len())
            .map(|k| (0..inertias.len()).any(|j| j != k && (inertias[j] - inertias[k]).to_f64().abs() <= TIE_SHARE * largest))
            .collect();
        let kept = components.min(inertias.len());
        Map { inertias, tied, kept, total, shift }
    }

    /// A point: its count, its mass, its squared distance from the center and its standard
    /// coordinates on the axes; a supplementary one has no share in the axes.
    fn point(&self, at: usize, count: Dd, mass: Dd, distance: Dd, standard: &[Dd], active: bool) -> Value {
        let known = distance.to_f64() > NOTHING;
        let on = |f: &dyn Fn(usize) -> Dd| -> Vec<Option<f64>> { (0..self.kept).map(|k| (!self.tied[k]).then(|| f(k).to_f64())).collect() };
        let square = |k: usize| self.inertias[k] * standard[k].square() / distance;
        let placed = !self.tied[..self.kept].contains(&true);
        let mut out = json!({
            "at": at,
            "count": ldexp(count.to_f64(), -self.shift),
            "mass": mass.to_f64(),
            "distance": if known { distance.to_f64() } else { 0.0 },
            "coordinates": on(&|k| self.inertias[k].sqrt() * standard[k]),
            "standard": on(&|k| standard[k]),
            "correlations": if known { on(&square) } else { vec![None; self.kept] },
            "quality": (known && placed).then(|| sum((0..self.kept).map(square)).to_f64()),
        });
        if active {
            out["inertia"] = json!((mass * distance / self.total).to_f64());
            out["contributions"] = json!(on(&|k| mass * standard[k].square()));
        }
        out
    }

    fn axes(&self, variables: Option<usize>) -> Value {
        let mut adjusted = vec![None; self.inertias.len()];
        let mut whole = Dd::ONE;
        if let Some(q) = variables {
            let q = Dd::new(q as f64);
            let stretch = q / (q - Dd::ONE);
            for (inertia, adjusted) in self.inertias.iter().zip(&mut adjusted) {
                let gap = *inertia - Dd::ONE / q;
                if (gap * q).to_f64() > TIE_SHARE {
                    *adjusted = Some((stretch * gap).square());
                }
            }
            // Greenacre's total: the average inertia off the diagonal of Burt's table.
            whole = stretch * (sum(self.inertias.iter().map(|v| v.square())) - self.total / q);
        }
        let axis = |k: usize| {
            let mut out = json!({
                "inertia": self.inertias[k].to_f64(),
                "share": (self.inertias[k] / self.total).to_f64(),
                "tied": self.tied[k],
            });
            if variables.is_some() {
                out["adjusted"] = json!(adjusted[k].map(Dd::to_f64));
                out["adjustedShare"] = json!(adjusted[k].map(|v| (v / whole).to_f64()));
            }
            out
        };
        (0..self.inertias.len()).map(axis).collect()
    }
}

pub fn correspondence(input: &CorrespondenceInput) -> Result<Value, EngineError> {
    if !(1..=MOST_CATEGORIES).contains(&input.components) {
        return Err(err(format!("Ask for 1 to {MOST_CATEGORIES} axes.")));
    }
    let weights = input.frequencies.iter().flatten().chain(input.counts.iter().flatten().flatten()).flatten();
    if weights.clone().any(|v| !v.is_finite()) {
        return Err(err("A count is too large."));
    }
    if weights.clone().any(|v| *v < 0.0) {
        return Err(err("A count cannot be below 0."));
    }
    let largest = weights.clone().fold(0.0f64, |m, v| m.max(*v));
    if weights.clone().any(|v| *v > 0.0 && *v < APART * largest) {
        return Err(err("The counts are too far apart in size: beside the largest, the smallest are nothing."));
    }
    // Counts are worked in units of a power of two near the largest, exactly.
    let shift = -binary_exponent(largest);
    match input.analysis.as_str() {
        "simple" => simple(input, shift),
        "multiple" => multiple(input, shift),
        other => Err(err(format!("Unknown analysis: {other}."))),
    }
}

/// The table's counts, from the cells as typed or the rows of data, with how many rows were left
/// out and how many cells were blank.
fn tabled(input: &CorrespondenceInput, shift: i32) -> Result<(Vec<Vec<Dd>>, usize, usize), EngineError> {
    let (rows, columns) = (input.row_names.len(), input.column_names.len());
    if let Some(counts) = &input.counts {
        if counts.len() != rows || counts.iter().any(|row| row.len() != columns) {
            return Err(err("The table must have a cell for every row and column."));
        }
        let blanks = counts.iter().flatten().filter(|v| v.is_none()).count();
        let table = counts.iter().map(|row| row.iter().map(|v| Dd::new(ldexp(v.unwrap_or(0.0), shift))).collect()).collect();
        return Ok((table, 0, blanks));
    }
    let (Some(across), Some(down)) = (&input.row_codes, &input.column_codes) else {
        return Err(err("Give the table's cells, or the rows of data that make it."));
    };
    if across.len() != down.len() || input.frequencies.as_ref().is_some_and(|f| f.len() != across.len()) {
        return Err(err("Every column must have as many rows."));
    }
    if across.len() > MOST_ROWS * 10 {
        return Err(err(format!("Correspondence analysis takes at most {} rows of data.", MOST_ROWS * 10)));
    }
    if across.iter().flatten().any(|&i| i >= rows) || down.iter().flatten().any(|&j| j >= columns) {
        return Err(err("Unknown category."));
    }
    let mut table = vec![vec![Dd::ZERO; columns]; rows];
    let mut left_out = 0;
    for (i, (row, column)) in across.iter().zip(down).enumerate() {
        let weight = input.frequencies.as_ref().map_or(Some(1.0), |f| f[i]);
        match (row, column, weight) {
            (Some(row), Some(column), Some(weight)) => table[*row][*column] = table[*row][*column] + Dd::new(ldexp(weight, shift)),
            _ => left_out += 1,
        }
    }
    Ok((table, left_out, 0))
}

fn simple(input: &CorrespondenceInput, shift: i32) -> Result<Value, EngineError> {
    if input.row_names.len() > MOST_CATEGORIES || input.column_names.len() > MOST_CATEGORIES {
        return Err(err(format!("Correspondence analysis takes at most {MOST_CATEGORIES} rows and {MOST_CATEGORIES} columns.")));
    }
    let (table, left_out, blanks) = tabled(input, shift)?;
    let (height, width) = (input.row_names.len(), input.column_names.len());
    // A category with no count anywhere is not there.
    let across = |i: usize, columns: &[usize]| sum(columns.iter().map(|&j| table[i][j]));
    let down = |j: usize, rows: &[usize]| sum(rows.iter().map(|&i| table[i][j]));
    let some = |v: Dd| v.to_f64() > 0.0;
    let (every_row, every_column): (Vec<usize>, Vec<usize>) = ((0..height).collect(), (0..width).collect());
    let here: Vec<usize> = every_row.iter().copied().filter(|&i| some(across(i, &every_column))).collect();
    let there: Vec<usize> = every_column.iter().copied().filter(|&j| some(down(j, &every_row))).collect();
    let split = |all: &[usize], extra: &[usize]| -> (Vec<usize>, Vec<usize>) { all.iter().partition(|at| !extra.contains(at)) };
    let (rows, extra_rows) = split(&here, &input.extra_rows);
    let (columns, extra_columns) = split(&there, &input.extra_columns);
    if rows.len() < 2 || columns.len() < 2 {
        return Err(err("Correspondence analysis needs at least two rows and two columns with counts, besides the supplementary ones."));
    }
    if let Some(&i) = here.iter().find(|&&i| !some(across(i, &columns))) {
        return Err(no_counts(&input.row_names[i]));
    }
    if let Some(&j) = there.iter().find(|&&j| !some(down(j, &rows))) {
        return Err(no_counts(&input.column_names[j]));
    }
    let row_totals: Vec<Dd> = rows.iter().map(|&i| across(i, &columns)).collect();
    let column_totals: Vec<Dd> = columns.iter().map(|&j| down(j, &rows)).collect();
    let n = sum(row_totals.iter().copied());
    let (r, c): (Vec<Dd>, Vec<Dd>) = (row_totals.iter().map(|v| *v / n).collect(), column_totals.iter().map(|v| *v / n).collect());
    let s: Vec<Vec<Dd>> = rows
        .iter()
        .zip(&row_totals)
        .map(|(&i, own)| {
            let cell = |(&j, total): (&usize, &Dd)| (n * table[i][j] - *own * *total) / (n * (*own * *total).sqrt());
            columns.iter().zip(&column_totals).map(cell).collect()
        })
        .collect();
    let total = sum(s.iter().flatten().map(|v| v.square()));
    if total.to_f64() <= NOTHING {
        return Err(err("Every row has the same profile: the rows and columns are independent in this table, so there is nothing to map."));
    }

    // The axes from the smaller side, and the other side's vectors through the residuals.
    let by_rows = rows.len() <= columns.len();
    let turned: Vec<Vec<Dd>> = (0..columns.len()).map(|j| s.iter().map(|row| row[j]).collect()).collect();
    let (small, large) = if by_rows { (&s, &turned) } else { (&turned, &s) };
    let gram: Vec<Vec<Dd>> = small.iter().map(|a| small.iter().map(|b| sum(a.iter().zip(b).map(|(x, y)| *x * *y))).collect()).collect();
    let (inertias, near) = axes_of(&gram);
    let far: Vec<Vec<Dd>> = near
        .iter()
        .zip(&inertias)
        .map(|(vector, inertia)| {
            let root = inertia.sqrt();
            large.iter().map(|line| sum(line.iter().zip(vector).map(|(x, y)| *x * *y)) / root).collect()
        })
        .collect();
    let (mut left, mut right) = if by_rows { (near, far) } else { (far, near) };
    for (u, v) in left.iter_mut().zip(&mut right) {
        if must_turn(&u.iter().map(|x| x.to_f64()).collect::<Vec<_>>()) {
            u.iter_mut().chain(v.iter_mut()).for_each(|x| *x = -*x);
        }
    }
    let map = Map::new(inertias, total, input.components, shift);
    let standard =
        |vectors: &[Vec<Dd>], at: usize, mass: Dd| -> Vec<Dd> { vectors.iter().map(|vector| vector[at] / mass.sqrt()).collect() };
    let row_standard: Vec<Vec<Dd>> = (0..rows.len()).map(|i| standard(&left, i, r[i])).collect();
    let column_standard: Vec<Vec<Dd>> = (0..columns.len()).map(|j| standard(&right, j, c[j])).collect();
    let row_points: Vec<Value> = (0..rows.len())
        .map(|i| map.point(rows[i], row_totals[i], r[i], sum(s[i].iter().map(|v| v.square())) / r[i], &row_standard[i], true))
        .collect();
    let column_points: Vec<Value> = (0..columns.len())
        .map(|j| map.point(columns[j], column_totals[j], c[j], sum(turned[j].iter().map(|v| v.square())) / c[j], &column_standard[j], true))
        .collect();
    // A supplementary line's profile less the average one, through the other side's coordinates.
    let extra = |at: usize, line: Vec<Dd>, masses: &[Dd], others: &[Vec<Dd>]| -> Value {
        let own = sum(line.iter().copied());
        let gaps: Vec<Dd> = line.iter().zip(masses).map(|(v, mass)| (*v - own * *mass) / own).collect();
        let distance = sum(gaps.iter().zip(masses).map(|(gap, mass)| gap.square() / *mass));
        let on: Vec<Dd> = (0..map.inertias.len())
            .map(|k| sum(gaps.iter().zip(others).map(|(gap, other)| *gap * other[k])) / map.inertias[k].sqrt())
            .collect();
        map.point(at, own, own / n, distance, &on, false)
    };
    let extra_row_points: Vec<Value> =
        extra_rows.iter().map(|&i| extra(i, columns.iter().map(|&j| table[i][j]).collect(), &c, &column_standard)).collect();
    let extra_column_points: Vec<Value> =
        extra_columns.iter().map(|&j| extra(j, rows.iter().map(|&i| table[i][j]).collect(), &r, &row_standard)).collect();

    let back = |v: Dd| ldexp(v.to_f64(), -shift);
    let chi = total * n;
    let df = (rows.len() - 1) * (columns.len() - 1);
    let whole = rows.iter().all(|&i| columns.iter().all(|&j| back(table[i][j]).fract() == 0.0));
    // √n in the counts' own units: 2^(−shift) is a square only for an even shift.
    let root = (if shift % 2 == 0 { n } else { n + n }).sqrt();
    let half = if shift % 2 == 0 { -shift / 2 } else { (-shift - 1) / 2 };
    Ok(json!({
        "n": back(n),
        "leftOut": left_out,
        "blanks": blanks,
        "chiSquare": back(chi),
        "df": df,
        "p": whole.then(|| gamma_inc(df as f64 / 2.0, back(chi) / 2.0, true)),
        "inertia": total.to_f64(),
        "axes": map.axes(None),
        "components": map.kept,
        "rows": row_points,
        "columns": column_points,
        "extraRows": extra_row_points,
        "extraColumns": extra_column_points,
        "table": rows.iter().map(|&i| columns.iter().map(|&j| back(table[i][j])).collect()).collect::<Vec<Vec<f64>>>(),
        "expected": row_totals
            .iter()
            .map(|own| column_totals.iter().map(|total| back(*own * *total / n)).collect())
            .collect::<Vec<Vec<f64>>>(),
        "residuals": s.iter().map(|row| row.iter().map(|v| ldexp((*v * root).to_f64(), half)).collect()).collect::<Vec<Vec<f64>>>(),
    }))
}

fn multiple(input: &CorrespondenceInput, shift: i32) -> Result<Value, EngineError> {
    let variables = &input.variables;
    let active: Vec<usize> = (0..variables.len()).filter(|&at| !variables[at].extra).collect();
    if active.len() < 2 {
        return Err(err("Multiple correspondence analysis needs at least two variables besides the supplementary ones."));
    }
    if variables.len() > MOST_VARIABLES {
        return Err(err(format!("Multiple correspondence analysis takes at most {MOST_VARIABLES} variables.")));
    }
    let rows = variables[0].codes.len();
    if variables.iter().any(|v| v.codes.len() != rows) || input.frequencies.as_ref().is_some_and(|f| f.len() != rows) {
        return Err(err("Every column must have as many rows."));
    }
    if rows > MOST_ROWS {
        return Err(err(format!("Correspondence analysis takes at most {MOST_ROWS} rows of data.")));
    }
    if variables.iter().any(|v| v.codes.iter().flatten().any(|&code| code >= v.levels.len())) {
        return Err(err("Unknown category."));
    }
    let weight = |i: usize| input.frequencies.as_ref().map_or(Some(1.0), |f| f[i].map(|v| ldexp(v, shift)));
    let mut left_out = 0;
    let mut used: Vec<(usize, Dd)> = Vec::new();
    for i in 0..rows {
        match weight(i) {
            Some(own) if active.iter().all(|&at| variables[at].codes[i].is_some()) => {
                if own > 0.0 {
                    used.push((i, Dd::new(own)));
                }
            }
            _ => left_out += 1,
        }
    }
    if used.is_empty() {
        return Err(err("No row has a value in every variable."));
    }
    let n = sum(used.iter().map(|(_, own)| *own));
    // The categories met: each variable's, and where each of its levels is among them all.
    let mut categories: Vec<(usize, usize)> = Vec::new();
    let mut extras: Vec<(usize, usize)> = Vec::new();
    let mut place: Vec<Vec<usize>> = Vec::new();
    for (at, variable) in variables.iter().enumerate() {
        let mut met = vec![false; variable.levels.len()];
        used.iter().filter_map(|(i, _)| variable.codes[*i]).for_each(|code| met[code] = true);
        let list = if variable.extra { &mut extras } else { &mut categories };
        let from = list.len();
        let mut own = vec![usize::MAX; met.len()];
        for (level, _) in met.iter().enumerate().filter(|(_, met)| **met) {
            own[level] = list.len();
            list.push((at, level));
        }
        if !variable.extra && list.len() - from < 2 {
            return Err(err(format!("{} has a single category among the rows used, so it tells nothing: leave it out.", variable.name)));
        }
        place.push(own);
    }
    if categories.len() > MOST_CATEGORIES || extras.len() > MOST_CATEGORIES {
        return Err(err(format!("Multiple correspondence analysis takes at most {MOST_CATEGORIES} categories in all.")));
    }
    // Burt's table, and the supplementary categories against the others.
    let mut burt = vec![vec![Dd::ZERO; categories.len()]; categories.len()];
    let mut beside = vec![vec![Dd::ZERO; categories.len()]; extras.len()];
    for &(i, own) in &used {
        let at = |v: usize| variables[v].codes[i].map(|code| place[v][code]);
        let here: Vec<usize> = active.iter().filter_map(|&v| at(v)).collect();
        for (k, &a) in here.iter().enumerate() {
            for &b in &here[k..] {
                burt[a][b] = burt[a][b] + own;
            }
        }
        for v in (0..variables.len()).filter(|&v| variables[v].extra) {
            if let Some(e) = at(v) {
                here.iter().for_each(|&b| beside[e][b] = beside[e][b] + own);
            }
        }
    }
    let q = Dd::new(active.len() as f64);
    let j = categories.len();
    let counts: Vec<Dd> = (0..j).map(|a| burt[a][a]).collect();
    let gram: Vec<Vec<Dd>> = (0..j)
        .map(|a| {
            (0..j)
                .map(|b| {
                    let both = if a <= b { burt[a][b] } else { burt[b][a] };
                    (n * both - counts[a] * counts[b]) / (n * q * (counts[a] * counts[b]).sqrt())
                })
                .collect()
        })
        .collect();
    let (inertias, mut vectors) = axes_of(&gram);
    for vector in &mut vectors {
        if must_turn(&vector.iter().map(|x| x.to_f64()).collect::<Vec<_>>()) {
            vector.iter_mut().for_each(|x| *x = -*x);
        }
    }
    let total = Dd::new(j as f64) / q - Dd::ONE;
    let map = Map::new(inertias, total, input.components, shift);
    let masses: Vec<Dd> = counts.iter().map(|count| *count / (n * q)).collect();
    let standard: Vec<Vec<Dd>> = (0..j).map(|a| vectors.iter().map(|vector| vector[a] / masses[a].sqrt()).collect()).collect();
    let named = |mut point: Value, at: usize| {
        point["variable"] = json!(at);
        point
    };
    let points: Vec<Value> = categories
        .iter()
        .enumerate()
        .map(|(a, &(at, level))| named(map.point(level, counts[a], masses[a], (n - counts[a]) / counts[a], &standard[a], true), at))
        .collect();
    let extra_points: Vec<Value> = extras
        .iter()
        .zip(&beside)
        .map(|(&(at, level), line)| {
            // Every row's standard coordinate is its categories' average over √λ; the category's
            // standard one its rows' average over √λ again.
            let own = sum(line.iter().copied()) / q;
            let on: Vec<Dd> = (0..map.inertias.len())
                .map(|k| sum(line.iter().zip(&standard).map(|(both, standard)| *both * standard[k])) / (own * q * map.inertias[k]))
                .collect();
            named(map.point(level, own, own / n, (n - own) / own, &on, false), at)
        })
        .collect();
    Ok(json!({
        "n": ldexp(n.to_f64(), -shift),
        "leftOut": left_out,
        "used": used.len(),
        "inertia": total.to_f64(),
        "axes": map.axes(Some(active.len())),
        "components": map.kept,
        "columns": points,
        "extraColumns": extra_points,
    }))
}
