//! Stat › Multivariate › Principal components (P9). The builder writes Show-code Python that works
//! out the principal components as the Rust engine does (statlab-engine's
//! `principal_components.rs`): the covariance matrix in exact fractions, the correlation matrix from
//! it with one square root each, NumPy's symmetric eigensolver, and the engine's rules for zero and
//! tied eigenvalues and for each eigenvector's sign; also the engine's input, and the reader that
//! turns the engine's output into a "test" result with the scree, score and loading plots.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, p, table};
use super::descriptive::{python_values, variable_name};
use super::{Built, PythonScript, json_text, json_texts, py_bool, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct PrincipalComponentsSettings {
    pub columns: Vec<usize>,
    /// "correlation" or "covariance".
    pub matrix: String,
    /// How many components to give eigenvectors for; all when none.
    pub components: Option<usize>,
    /// Whether to list every component's scores.
    pub scores: bool,
}

const HEADER: &str = r#"# Principal components, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math
from fractions import Fraction
from operator import mul

import numpy as np

nan = float("nan")
"#;

const CODE: &str = r#"
ZERO_SHARE, TIE_SHARE = 1e-12, 1e-9
p = len(columns)
if not 2 <= p <= 50:
    raise ValueError("Principal components take 2 to 50 columns.")
if matrix not in ("correlation", "covariance"):
    raise ValueError("The matrix is the correlation or the covariance matrix.")
covariance = matrix == "covariance"
k = p if components is None else components
if not 1 <= k <= p:
    raise ValueError("The number of components is from 1 to the number of columns.")
length = max(len(c) for c in columns)


def cell(column, i):
    return column[i] if i < len(column) and math.isfinite(column[i]) else None


# Rows with a missing value in any column are left out.
rows = [i for i in range(length) if all(cell(c, i) is not None for c in columns)]
n = len(rows)
if n < 2:
    raise ValueError("Principal components need at least two rows with a value in every column.")


def whole(values):
    """The values as whole numbers over one power of two (every double is one): (numbers, exponent)."""
    fractions = [Fraction(x) for x in values]
    e = max(f.denominator.bit_length() - 1 for f in fractions)
    return [f.numerator << (e - f.denominator.bit_length() + 1) for f in fractions], e


def root(q):
    """The square root of a fraction q > 0 as a double, at any size."""
    half = (q.numerator.bit_length() - q.denominator.bit_length()) // 2
    return math.ldexp(math.sqrt(q / Fraction(4) ** half), half)


# Each column's departures from its mean, exact: n·x − Σx, over n·2^e.
data = [whole([c[i] for i in rows]) for c in columns]
departures = []
for values, e in data:
    total = sum(values)
    departures.append(([n * x - total for x in values], e))
means = [float(Fraction(sum(values), n << e)) for values, e in data]
# The covariance matrix in exact fractions, Σ(x − x̄)(y − ȳ)/(n − 1).
cov = [[Fraction(sum(map(mul, departures[a][0], departures[b][0])), (n * n * (n - 1)) << (departures[a][1] + departures[b][1]))
        for b in range(p)] for a in range(p)]
sds = []
for j in range(p):
    largest = max(abs(c) for c in (columns[j][i] for i in rows))
    sd = root(cov[j][j]) if cov[j][j] > 0 else 0.0
    # A spread within a few units in the last place of the values is rounding, none at all.
    if not sd > 4 * 2.0 ** -52 * largest:
        raise ValueError(f"Every column needs some spread: column {j + 1} has the same value in every row used.")
    sds.append(sd)
if covariance and any(not 2.0 ** -1022 <= cov[j][j] < 2 ** 1024 for j in range(p)):
    raise ValueError("The values are too large or too small for their variances to be worked out: record them in "
                     "other units, or use the correlation matrix.")


def correlation(a, b):
    """cov(a, b)/√(var a · var b), from the exact ratio of the squares: one rounding."""
    if a == b:
        return 1.0
    if cov[a][b] == 0:
        return 0.0
    return math.copysign(root(cov[a][b] ** 2 / (cov[a][a] * cov[b][b])), cov[a][b])


if covariance:
    shown_matrix = [[float(cov[a][b]) for b in range(p)] for a in range(p)]
    # Scaled by a power of four, so the solver works near 1 whatever the units.
    shift = (max(cov[j][j].numerator.bit_length() - cov[j][j].denominator.bit_length() for j in range(p))) // 2
    work = [[float(cov[a][b] / Fraction(4) ** shift) for b in range(p)] for a in range(p)]
else:
    shown_matrix = [[correlation(a, b) for b in range(p)] for a in range(p)]
    shift, work = 0, shown_matrix

values, vectors = np.linalg.eigh(np.array(work))
order = list(range(p))[::-1]  # largest first
top = values[order[0]]
eigen = [0.0 if values[c] <= ZERO_SHARE * top else float(values[c]) for c in order]
# Eigenvalues within 1e-9 of the largest of each other are tied (runs of neighbours, zeros
# included): their eigenvectors are not unique, so neither they nor their scores are given.
tied, ties, c = [False] * p, [], 0
while c < p:
    m = c
    while m + 1 < p and eigen[m] - eigen[m + 1] <= TIE_SHARE * top:
        m += 1
    if m > c:
        ties.append([c, m])
        for t in range(c, m + 1):
            tied[t] = True
    c = m + 1


def turned(v):
    """The eigenvector with its largest coefficient positive (the first within 1e-9 of the largest)."""
    big = max(abs(x) for x in v)
    first = next(j for j, x in enumerate(v) if abs(x) >= big * (1 - TIE_SHARE))
    return [-x for x in v] if v[first] < 0 else list(v)


unit = [turned([float(x) for x in vectors[:, c]]) for c in order]
total = math.fsum(eigen)
proportion = [x / total for x in eigen]
cumulative = [math.fsum(eigen[: c + 1]) / total for c in range(p)]
average = total / p

# Each row's scores: its standardized values (correlation) or departures from the means
# (covariance) times the eigenvector.
shown = k if all_scores else min(k, 2)
standard = []
for j in range(p):
    d, e = departures[j]
    exact = [Fraction(x, n << e) for x in d]
    standard.append([float(x) / sds[j] if not covariance else float(x) for x in exact])
scores = []
for i in range(n):
    scores.append([None if tied[c] else 0.0 if eigen[c] == 0 else math.fsum(unit[c][j] * standard[j][i] for j in range(p))
                   for c in range(shown)])

result = {
    "n": n, "leftOut": length - n, "rows": rows, "means": means, "sds": sds, "matrix": shown_matrix,
    "eigenvalues": [math.ldexp(x, 2 * shift) for x in eigen], "proportion": proportion, "cumulative": cumulative,
    "vectors": [None if tied[c] else unit[c] for c in range(k)], "ties": ties, "zeros": sum(x == 0 for x in eigen),
    "above": sum(x > average * (1 + TIE_SHARE) for x in eigen), "scores": scores, "covariance": covariance,
    "components": k,
}
print("Eigenvalue  Proportion  Cumulative")
for c in range(p):
    print(f"{result['eigenvalues'][c]:10.4g}  {proportion[c]:10.3f}  {cumulative[c]:10.3f}")
for c in range(k):
    if result["vectors"][c] is None:
        print(f"PC{c + 1}: tied with another component, its eigenvector is not unique")
    else:
        print(f"PC{c + 1}: " + ", ".join(f"{name} {x:.3f}" for name, x in zip(names, result["vectors"][c])))
"#;

/// The run of principal components: its Python, its meta and the engine's input.
pub fn principal_components_script(worksheet: &Worksheet, settings: &PrincipalComponentsSettings) -> Result<Built, String> {
    let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let mut code = HEADER.to_owned();
    code.push_str(&format!(
        "\n# The matrix (\"correlation\" or \"covariance\"), how many components to give eigenvectors for (None\n# for all) and whether to list every component's scores (else the first two's, for the plot).\nmatrix = {}\ncomponents = {}\nall_scores = {}\n",
        json_text(&settings.matrix),
        settings.components.map_or_else(|| "None".to_owned(), |k| k.to_string()),
        py_bool(settings.scores),
    ));
    let lists: Vec<String> =
        settings.columns.iter().map(|&column| format!("    [\n{}\n    ],", python_values(values_of(worksheet, column)))).collect();
    code.push_str(&format!(
        "\n# Each column's values (nan marks a missing value).\nnames = {}\ncolumns = [\n{}\n]\n",
        json_texts(&names),
        lists.join("\n")
    ));
    code.push_str(CODE);
    let input = json!({
        "columns": settings.columns.iter().map(|&column| json!(engine_values(values_of(worksheet, column)))).collect::<Vec<_>>(),
        "matrix": settings.matrix,
        "components": settings.components,
        "scores": settings.scores,
    });
    let meta = json!({ "names": names, "scores": settings.scores });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A component's name, PC1 and on.
pub fn component(c: usize) -> Value {
    m("pcaComponentName", &[("k", crate::views::plain::num("count", (c + 1) as f64))])
}

/// Principal components' result, from the engine's output and the builder's meta.
pub fn read_principal_components(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let eigenvalues = value["eigenvalues"].as_array()?;
    let vectors = value["vectors"].as_array()?;
    let width = eigenvalues.len();
    let names: Vec<Value> = (0..width).map(|j| meta["names"].get(j).cloned().unwrap_or_else(|| json!(format!("C{}", j + 1)))).collect();
    if width < 2 || value["means"].as_array()?.len() != width {
        return None;
    }
    let covariance = value["covariance"] == json!(true);

    // The eigenanalysis.
    let rows: Vec<Vec<Value>> = (0..width)
        .map(|c| vec![component(c), eigenvalues[c].clone(), value["proportion"][c].clone(), value["cumulative"][c].clone()])
        .collect();
    let mut tables = vec![table(
        p(if covariance { "pcaEigenCovariance" } else { "pcaEigenCorrelation" }),
        &[(p("pcaComponent"), "text"), (p("pcaEigenvalue"), "sig6"), (p("pcaProportion"), "fixed3"), (p("pcaCumulative"), "fixed3")],
        rows,
    )];

    // The eigenvectors, a column for each component given.
    let k = vectors.len();
    let mut heads = vec![(p("pcaVariable"), "text")];
    let titles: Vec<Value> = (0..k).map(component).collect();
    for title in &titles {
        heads.push((title.clone(), "fixed3"));
    }
    let vector_rows: Vec<Vec<Value>> = (0..width)
        .map(|j| {
            let mut row = vec![names[j].clone()];
            row.extend((0..k).map(|c| vectors[c].get(j).cloned().unwrap_or(Value::Null)));
            row
        })
        .collect();
    tables.push(table(p("pcaVectors"), &heads, vector_rows));

    // The columns' means and standard deviations, and the matrix.
    let summary: Vec<Vec<Value>> = (0..width).map(|j| vec![names[j].clone(), value["means"][j].clone(), value["sds"][j].clone()]).collect();
    tables.push(table(p("pcaColumns"), &[(p("pcaVariable"), "text"), (p("pcaMean"), "sig6"), (p("pcaSd"), "sig6")], summary));
    let mut matrix_heads = vec![(p("pcaVariable"), "text")];
    for name in &names {
        matrix_heads.push((m("testText", &[("text", name.clone())]), if covariance { "sig6" } else { "fixed3" }));
    }
    let matrix_rows: Vec<Vec<Value>> = (0..width)
        .map(|a| {
            let mut row = vec![names[a].clone()];
            row.extend((0..width).map(|b| value["matrix"][a][b].clone()));
            row
        })
        .collect();
    tables.push(table(p(if covariance { "pcaCovarianceMatrix" } else { "pcaCorrelationMatrix" }), &matrix_heads, matrix_rows));

    // The scores, when every one was asked for.
    let scores = value["scores"].as_array().cloned().unwrap_or_default();
    let shown = scores.first().and_then(Value::as_array).map_or(0, Vec::len);
    if meta["scores"] == json!(true) && shown > 0 {
        let used = value["rows"].as_array().cloned().unwrap_or_default();
        let mut heads = vec![(p("pcaRow"), "count")];
        for title in titles.iter().take(shown) {
            heads.push((title.clone(), "sig6"));
        }
        let score_rows: Vec<Vec<Value>> = scores
            .iter()
            .zip(&used)
            .map(|(row, at)| {
                let mut out = vec![json!(at.as_f64().unwrap_or(0.0) + 1.0)];
                out.extend(row.as_array().cloned().unwrap_or_default());
                out
            })
            .collect();
        tables.push(table(p("pcaScores"), &heads, score_rows));
    }

    // The scree plot, and the score and loading plots of the first two components.
    let xs: Vec<f64> = (1..=width).map(|c| c as f64).collect();
    let average = eigenvalues.iter().filter_map(Value::as_f64).sum::<f64>() / width as f64;
    let mut curves = vec![json!({
        "title": p("pcaScreeTitle"),
        "xTitle": p("pcaComponentNumber"),
        "yTitle": p("pcaEigenvalue"),
        "series": [{ "name": p("pcaEigenvalue"), "xs": xs, "ys": eigenvalues }],
        "marks": xs.iter().zip(eigenvalues).map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
        "fitY": true,
        "reference": average,
        "referenceName": p(if covariance { "pcaAverageEigenvalue" } else { "pcaKaiserLine" }),
        "key": p("pcaScreeKey"),
    })];
    let two = vectors.len() >= 2 && vectors[0].is_array() && vectors[1].is_array();
    if two {
        let marks: Vec<Value> = scores
            .iter()
            .filter_map(|row| match (row[0].as_f64(), row[1].as_f64()) {
                (Some(a), Some(b)) => Some(json!([a, b])),
                _ => None,
            })
            .collect();
        if !marks.is_empty() {
            curves.push(json!({
                "title": p("pcaScoreTitle"),
                "xTitle": m("pcaScoreAxis", &[("k", crate::views::plain::num("count", 1.0))]),
                "yTitle": m("pcaScoreAxis", &[("k", crate::views::plain::num("count", 2.0))]),
                "series": [],
                "marks": marks,
                "fitY": true,
                "reference": 0.0,
                "key": p("pcaScoreKey"),
            }));
        }
        let series: Vec<Value> = (0..width)
            .map(|j| {
                json!({
                    "name": names[j],
                    "xs": [0.0, vectors[0][j].as_f64().unwrap_or(0.0)],
                    "ys": [0.0, vectors[1][j].as_f64().unwrap_or(0.0)],
                })
            })
            .collect();
        curves.push(json!({
            "title": p("pcaLoadingTitle"),
            "xTitle": m("pcaLoadingAxis", &[("k", crate::views::plain::num("count", 1.0))]),
            "yTitle": m("pcaLoadingAxis", &[("k", crate::views::plain::num("count", 2.0))]),
            "series": series,
            "marks": (0..width).map(|j| json!([vectors[0][j], vectors[1][j]])).collect::<Vec<_>>(),
            "fitY": true,
            "reference": 0.0,
            "key": p("pcaLoadingKey"),
        }));
    }

    let readings = crate::views::plain::principal_components::pca_readings(&meta, &value);
    let (plain, details) = crate::views::plain::principal_components::pca_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.multivariate.principal-components",
        "plain": plain,
        "details": details,
        "decimals": 3,
        "tables": tables,
        "curves": curves,
        "readings": readings,
        "glossary": glossary(&[
            ("pcaComponent", "glossaryPcaComponent"),
            ("pcaEigenvalue", "glossaryPcaEigenvalue"),
            ("pcaVectors", "glossaryPcaVectors"),
            ("pcaScoresWord", "glossaryPcaScores"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
