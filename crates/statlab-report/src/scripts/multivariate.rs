//! Stat › Control Charts › Multivariate charts: Hotelling's T², the generalized variance and the
//! MEWMA chart (P8c). The Show-code Python that computes each step for step as the Rust engine does
//! (statlab-engine's `multivariate.rs`), the same data for the engine, and the reader that turns the
//! engine's output into a "test" result: a summary, a table of the points and the chart.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct MultivariateSettings {
    /// "t-squared", "generalized-variance" or "mewma".
    pub chart: String,
    pub columns: Vec<usize>,
    /// The subgroup size (1 for individual observations).
    pub size: usize,
    pub baseline: Option<usize>,
    pub mean: Option<Vec<f64>>,
    pub covariance: Option<Vec<f64>>,
    pub estimated_from: Option<usize>,
    pub determinant: Option<f64>,
    pub alpha: f64,
    pub k: f64,
    pub lambda: f64,
    pub h: Option<f64>,
    pub arl: f64,
}

const COMMON: &str = r#"
p = len(variables)
rows = len(variables[0])
if rows % size:
    raise ValueError("The rows do not split into whole subgroups of that size.")
points = rows // size
# Each column is taken from its first value, so values far from 0 keep the digits in which they
# differ: every chart depends only on the departures from the mean.
origin = [next((float(x) for x in v if x is not None), 0.0) for v in variables]
data = [None if any(v[r] is None for v in variables) else [float(v[r]) - origin[j] for j, v in enumerate(variables)]
        for r in range(rows)]
if size > 1 and any(row is None for row in data):
    raise ValueError("Each subgroup needs every variable in every row.")
groups = [None if any(data[r] is None for r in range(g * size, (g + 1) * size)) else data[g * size:(g + 1) * size]
          for g in range(points)]
m = baseline if baseline is not None else points
base = [g for g in groups[:m] if g is not None]


def mean_of(rows):
    """Each column's mean, corrected by the mean of the departures from it."""
    out = []
    for j in range(p):
        first = math.fsum(r[j] for r in rows) / len(rows)
        out.append(first + math.fsum(r[j] - first for r in rows) / len(rows))
    return out


def cov_of(rows):
    mu = mean_of(rows)
    s = np.zeros((p, p))
    for a in range(p):
        for b in range(a + 1):
            s[a, b] = s[b, a] = math.fsum((r[a] - mu[a]) * (r[b] - mu[b]) for r in rows) / (len(rows) - 1)
    return s


def centre_of(g):
    return list(g[0]) if size == 1 else mean_of(g)


def estimate():
    """The baseline's mean vector and covariance: of the observations, or the grand mean and the
    average of the subgroups' covariance matrices."""
    if size == 1:
        rows_ = [g[0] for g in base]
        return mean_of(rows_), cov_of(rows_)
    means = [mean_of(g) for g in base]
    covs = [cov_of(g) for g in base]
    s = np.array([[math.fsum(c[a, b] for c in covs) / len(covs) for b in range(p)] for a in range(p)])
    return mean_of(means), s


class Factor:
    """S = D½ R D½, R = L Lᵀ the correlations' Cholesky factor, so any scale keeps its digits."""

    def __init__(self, s):
        self.sd = np.sqrt(np.diag(s))
        if not np.all(self.sd > 0):
            raise ValueError("A variable does not vary, so the covariance has no inverse.")
        r = s / np.outer(self.sd, self.sd)
        self.l = np.zeros((p, p))
        for a in range(p):
            for b in range(a + 1):
                total = r[a, b] - sum(self.l[a, c] * self.l[b, c] for c in range(b))
                if a == b:
                    if not total > 1e-12:
                        raise ValueError("The variables are tied together, so the covariance has no inverse.")
                    self.l[a, a] = math.sqrt(total)
                else:
                    self.l[a, b] = total / self.l[b, b]

    def quad(self, d):
        y = []
        for a in range(p):
            y.append((d[a] / self.sd[a] - sum(self.l[a, c] * y[c] for c in range(a))) / self.l[a, a])
        return math.fsum(v * v for v in y)

    def ln_det(self):
        return math.fsum(2 * math.log(self.sd[j]) + 2 * math.log(self.l[j, j]) for j in range(p))


def given_matrix():
    if mean_given is None:
        return None
    return [m - o for m, o in zip(mean_given, origin)], np.array(covariance_given, dtype=float).reshape(p, p)


result = {"chart": chart, "points": points, "variables": p, "size": size,
          "missing": sum(1 for g in groups if g is None), "given": False, "baselineCount": len(base),
          "lower": 0.0, "alpha": None, "phase1": None, "phase2": None, "b1": None, "b2": None, "sigma": None,
          "k": None, "lambda": None, "h": None, "hGiven": None, "arl": None}
values, parts = [], []
"#;

const T_SQUARED: &str = r#"
# Hotelling's T²: each point's distance from the mean vector, weighed by the covariance.
f_up = lambda q, d1, d2: float(stats.f.isf(q, d1, d2))
given = given_matrix()
if given is not None:
    mu, s = given
    result["given"] = True
    if estimated_from is not None:
        mm = estimated_from
        if size == 1:
            c = p * (mm + 1) * (mm - 1) / (mm * (mm - p))
            ph1, ph2, center = None, c * f_up(alpha, p, mm - p), c * f_up(0.5, p, mm - p)
        else:
            d2 = mm * size - mm - p + 1
            c = p * (mm + 1) * (size - 1) / d2
            ph1, ph2, center = None, c * f_up(alpha, p, d2), c * f_up(0.5, p, d2)
        result["baselineCount"] = mm
    else:
        ph1, ph2, center = None, float(stats.chi2.isf(alpha, p)), float(stats.chi2.isf(0.5, p))
        result["baselineCount"] = 0
else:
    mu, s = estimate()
    mb = len(base)
    if size == 1:
        c1, c2 = (mb - 1) ** 2 / mb, p * (mb + 1) * (mb - 1) / (mb * (mb - p))
        half = (mb - p - 1) / 2
        ph1 = c1 * float(stats.beta.isf(alpha, p / 2, half))
        ph2 = c2 * f_up(alpha, p, mb - p)
        center = c1 * float(stats.beta.isf(0.5, p / 2, half))
    else:
        d2 = mb * size - mb - p + 1
        c1, c2 = p * (mb - 1) * (size - 1) / d2, p * (mb + 1) * (size - 1) / d2
        ph1, ph2, center = c1 * f_up(alpha, p, d2), c2 * f_up(alpha, p, d2), c1 * f_up(0.5, p, d2)
fac = Factor(s)
limits = [ph1 if (g < m and ph1 is not None) else ph2 for g in range(points)]
for g in groups:
    if g is None:
        values.append(None)
        parts.append(None)
        continue
    x = centre_of(g)
    d = [x[j] - mu[j] for j in range(p)]
    values.append(size * fac.quad(d))
    parts.append([d[j] / (fac.sd[j] / math.sqrt(size)) for j in range(p)])
result.update(alpha=alpha, phase1=ph1, phase2=ph2, center=center, mean=[m + o for m, o in zip(mu, origin)], covariance=s.ravel().tolist())
"#;

const GENERALIZED_VARIANCE: &str = r#"
# The generalized variance |S| of each subgroup, against b₁|Σ| ± K√b₂|Σ|.
prod_a = prod_b = 1.0
for i in range(1, p + 1):
    prod_a *= size - i
    prod_b *= size - i + 2
lead = (size - 1.0) ** p
b1 = prod_a / lead
b2 = prod_a * (prod_b - prod_a) / (lead * lead)
dets = []
for g in groups:
    s = cov_of(g)
    try:
        dets.append(math.exp(Factor(s).ln_det()))
    except ValueError:
        dets.append(0.0)
    parts.append(np.sqrt(np.diag(s)).tolist())
given = given_matrix()
if determinant is not None:
    sigma, result["given"] = determinant, True
elif given is not None:
    sigma, result["given"] = math.exp(Factor(given[1]).ln_det()), True
else:
    sigma = math.fsum(dets[:m]) / m / b1
upper = sigma * (b1 + k * math.sqrt(b2))
lower = max(sigma * (b1 - k * math.sqrt(b2)), 0.0)
values = dets
limits = [upper] * points
result.update(b1=b1, b2=b2, sigma=sigma, k=k, center=b1 * sigma, lower=lower, mean=[], covariance=[])
"#;

const MEWMA: &str = r#"
# The MEWMA: Zᵢ = λ(xᵢ − μ) + (1 − λ)Zᵢ₋₁ and T²ᵢ = Zᵢ′Σ_Zᵢ⁻¹Zᵢ with the exact covariance
# Σ_Zᵢ = λ/(2 − λ)·[1 − (1 − λ)²ⁱ]·Σ/n.
def arl_of(h):
    """The in-control average run length from Z₀ = 0 (Runger and Prabhu, 1996): Nyström's method on
    ARL(u) = 1 + ∫₀ᴴ g(v | u) ARL(v) dv in v = w², g from ‖Z‖²/λ² ~ χ²ₚ(((1 − λ)/λ)²u)."""
    xs, ws = np.polynomial.legendre.leggauss(48)
    top = math.sqrt(h * lam / (2 - lam))
    w = top * (xs + 1) / 2
    wt = top / 2 * ws
    c = ((1 - lam) / lam) ** 2
    def kern(v, u):
        x = v / lam ** 2
        dens = stats.chi2.pdf(x, p) if u == 0 else stats.ncx2.pdf(x, p, c * u)
        return dens / lam ** 2
    a = np.eye(48) - np.array([[wt[b] * 2 * w[b] * kern(w[b] ** 2, w[r] ** 2) for b in range(48)] for r in range(48)])
    arl = np.linalg.solve(a, np.ones(48))
    return 1 + math.fsum(wt[b] * 2 * w[b] * kern(w[b] ** 2, 0.0) * arl[b] for b in range(48))


given = given_matrix()
if given is not None:
    mu, s = given
    result["given"], result["baselineCount"] = True, 0
else:
    mu, s = estimate()
fac = Factor(s)
if h_given is not None:
    h, result["hGiven"] = h_given, True
else:
    goal = math.log(arl_target)
    score = lambda h: math.log(arl_of(h)) - goal
    lo, hi = 0.5, 1.0
    while score(hi) < 0:
        lo, hi = hi, hi * 2
    while score(lo) > 0:  # a short run length needs a limit below 0.5
        hi, lo = lo, lo / 2
    h = optimize.brentq(score, lo, hi, xtol=1e-14, rtol=1e-15, maxiter=200)
    result["hGiven"], result["arl"] = False, arl_target
z = [0.0] * p
count = 0
for g in groups:
    if g is None:
        values.append(None)
        parts.append(None)
        continue
    x = centre_of(g)
    count += 1
    z = [lam * (x[j] - mu[j]) + (1 - lam) * z[j] for j in range(p)]
    decay = 1.0 if lam == 1 else -math.expm1(2 * count * math.log1p(-lam))
    factor = lam / (2 - lam) * decay / size
    values.append(fac.quad(z) / factor)
    parts.append([z[j] / (fac.sd[j] * math.sqrt(factor)) for j in range(p)])
limits = [h] * points
result.update({"lambda": lam, "h": h, "center": float(stats.chi2.isf(0.5, p)), "mean": [m + o for m, o in zip(mu, origin)], "covariance": s.ravel().tolist()})
"#;

const END: &str = r#"
result.update(limits=limits, values=values, parts=[None if q is None else [float(v) for v in q] for q in parts],
              signals=[i for i, v in enumerate(values) if v is not None and (v > limits[i] or v < result["lower"])])
print(f"Points: {points}    Signals: {len(result['signals'])}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn list_of(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of a multivariate chart: its Python, its meta and the engine's input.
pub fn multivariate_script(worksheet: &Worksheet, settings: &MultivariateSettings) -> Result<Built, String> {
    let chart = settings.chart.as_str();
    if settings.columns.len() < 2 {
        return Err("Choose at least two variables.".to_owned());
    }
    let names: Vec<String> = settings.columns.iter().map(|&c| variable_name(worksheet, c)).collect();
    let length = settings.columns.iter().map(|&c| values_of(worksheet, c).len()).max().unwrap_or(0);
    let variables: Vec<Vec<Option<f64>>> = settings
        .columns
        .iter()
        .map(|&c| {
            let mut v: Vec<Option<f64>> = values_of(worksheet, c).iter().map(finite).collect();
            v.resize(length, None);
            v
        })
        .collect();
    let title = match chart {
        "t-squared" => "T² chart",
        "generalized-variance" => "Generalized variance chart",
        _ => "MEWMA chart",
    };
    let literal = variables
        .iter()
        .zip(&names)
        .map(|(v, n)| format!("    [{}],  # {}", v.iter().map(|x| number_or_none(*x)).collect::<Vec<_>>().join(", "), n.replace('\n', " ")))
        .collect::<Vec<_>>()
        .join("\n");
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import optimize, stats\n\n# Each variable's column, row by row, None where a value is missing.\nvariables = [\n{literal}\n]\nchart = {}\nsize = {}  # the subgroup size (1 for individual observations)\nbaseline = {}  # how many of the first points estimate the parameters; None for every point\nmean_given = {}  # a given mean vector, or None\ncovariance_given = {}  # a given covariance matrix, row by row, or None\n",
        super::json_text(chart),
        settings.size,
        settings.baseline.map_or_else(|| "None".to_owned(), |b| b.to_string()),
        settings.mean.as_ref().map_or_else(|| "None".to_owned(), |v| list_of(v)),
        settings.covariance.as_ref().map_or_else(|| "None".to_owned(), |v| list_of(v)),
    );
    code.push_str(&match chart {
        "t-squared" => format!(
            "estimated_from = {}  # the observations behind a given mean and covariance, or None\nalpha = {}  # the false-alarm rate\n",
            settings.estimated_from.map_or_else(|| "None".to_owned(), |b| b.to_string()),
            js::number_to_string(settings.alpha)
        ),
        "generalized-variance" => format!(
            "determinant = {}  # a given |Σ|, or None\nk = {}  # the limits' width in standard deviations\n",
            number_or_none(settings.determinant),
            js::number_to_string(settings.k)
        ),
        _ => format!(
            "lam = {}  # the weight λ\nh_given = {}  # the limit h, or None to find it\narl_target = {}  # the in-control average run length h is found for\n",
            js::number_to_string(settings.lambda),
            number_or_none(settings.h),
            js::number_to_string(settings.arl)
        ),
    });
    code.push_str(COMMON);
    code.push_str(match chart {
        "t-squared" => T_SQUARED,
        "generalized-variance" => GENERALIZED_VARIANCE,
        _ => MEWMA,
    });
    code.push_str(END);
    let mut input = json!({ "chart": chart, "variables": variables, "size": settings.size, "baseline": settings.baseline });
    match chart {
        "t-squared" => {
            input["mean"] = json!(settings.mean);
            input["covariance"] = json!(settings.covariance);
            input["estimatedFrom"] = json!(settings.estimated_from);
            input["alpha"] = json!(settings.alpha);
        }
        "generalized-variance" => {
            input["mean"] = json!(settings.mean);
            input["covariance"] = json!(settings.covariance);
            input["determinant"] = json!(settings.determinant);
            input["k"] = json!(settings.k);
        }
        _ => {
            input["mean"] = json!(settings.mean);
            input["covariance"] = json!(settings.covariance);
            input["lambda"] = json!(settings.lambda);
            input["h"] = json!(settings.h);
            input["arl"] = json!(settings.arl);
        }
    }
    let points = length.checked_div(settings.size).unwrap_or(0);
    let rows: Vec<[usize; 2]> = (0..points).map(|g| [g * settings.size + 1, (g + 1) * settings.size]).collect();
    let cells: Vec<_> = settings.columns.iter().flat_map(|&c| values_of(worksheet, c).iter().cloned()).collect();
    let meta = json!({
        "chart": chart,
        "names": names,
        "labels": (1..=points).map(|i| i.to_string()).collect::<Vec<_>>(),
        "rows": rows,
        "size": settings.size,
        "decimals": data_decimals(cells.iter()),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

/// A multivariate chart's result, from the engine's output and the builder's meta.
pub fn read_multivariate(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let chart = meta["chart"].as_str()?;
    let labels: Vec<String> = meta["labels"].as_array()?.iter().map(|label| label.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let names: Vec<String> = meta["names"].as_array()?.iter().map(|n| n.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let count = labels.len();
    let values = value["values"].as_array()?;
    let limits = value["limits"].as_array()?;
    if count == 0 || values.len() != count || limits.len() != count {
        return None;
    }
    let id = format!("stat.control-charts.multivariate.{chart}");
    let joined = json!(names.join(", "));
    let individuals = meta["size"].as_u64() == Some(1);
    let point_word = p(if individuals { "mvObservation" } else { "mvSubgroup" });
    let (stat_word, chart_title) = match chart {
        "t-squared" => ("mvTSquared", "mvTSquaredChart"),
        "generalized-variance" => ("mvDet", "mvGvChart"),
        _ => ("mvMewma", "mvMewmaChart"),
    };

    let mut summary: Vec<Vec<Value>> = Vec::new();
    let mut settings: Vec<Vec<Value>> = vec![
        vec![p("mvVariables"), json!(names.len().to_string())],
        vec![p("mvSize"), json!(js::number_to_string(meta["size"].as_f64()?))],
        vec![p("mvPoints"), json!(js::number_to_string(value["points"].as_f64()?))],
    ];
    match chart {
        "t-squared" => {
            if let Some(ph1) = value["phase1"].as_f64() {
                summary.push(vec![p("mvPhase1"), json!(ph1)]);
            }
            summary.push(vec![p(if value["phase1"].is_number() { "mvPhase2" } else { "mvUcl" }), value["phase2"].clone()]);
            summary.push(vec![p("mvMedian"), value["center"].clone()]);
            settings.push(vec![p("mvAlpha"), json!(js::number_to_string(value["alpha"].as_f64()?))]);
        }
        "generalized-variance" => {
            summary.push(vec![p(if value["given"] == json!(true) { "mvSigmaGiven" } else { "mvSigma" }), value["sigma"].clone()]);
            summary.push(vec![p("mvLcl"), value["lower"].clone()]);
            summary.push(vec![p("mvCenter"), value["center"].clone()]);
            summary.push(vec![p("mvUcl"), limits[0].clone()]);
            settings.push(vec![p("mvB1"), json!(js::number_to_string(value["b1"].as_f64()?))]);
            settings.push(vec![p("mvB2"), json!(js::number_to_string(value["b2"].as_f64()?))]);
            settings.push(vec![p("mvK"), json!(js::number_to_string(value["k"].as_f64()?))]);
        }
        _ => {
            summary.push(vec![p(if value["hGiven"] == json!(true) { "mvHGiven" } else { "mvH" }), value["h"].clone()]);
            summary.push(vec![p("mvMedian"), value["center"].clone()]);
            settings.push(vec![p("mvLambda"), json!(js::number_to_string(value["lambda"].as_f64()?))]);
            if let Some(arl) = value["arl"].as_f64() {
                settings.push(vec![p("mvArl"), json!(js::number_to_string(arl))]);
            }
        }
    }
    if chart != "generalized-variance" {
        settings.push(vec![
            p("mvBaseline"),
            if value["given"] == json!(true) && value["baselineCount"].as_u64() == Some(0) {
                p("mvGivenWord")
            } else {
                json!(js::number_to_string(value["baselineCount"].as_f64()?))
            },
        ]);
    }
    let mut tables = vec![
        table(p("mvSummary"), &[(p("mvItem"), "text"), (p("mvValue"), "stat")], summary),
        table(p("mvSettings"), &[(p("mvItem"), "text"), (p("mvValue"), "text")], settings),
    ];
    // Each variable's mean and standard deviation (T², MEWMA).
    let p_count = names.len();
    if let (Some(mean), Some(cov)) = (value["mean"].as_array(), value["covariance"].as_array())
        && mean.len() == p_count
        && cov.len() == p_count * p_count
    {
        let rows: Vec<Vec<Value>> = (0..p_count)
            .map(|j| vec![json!(names[j]), mean[j].clone(), json!(cov[j * p_count + j].as_f64().unwrap_or(f64::NAN).sqrt())])
            .collect();
        tables.push(table(p("mvVariablesTable"), &[(p("mvVariable"), "text"), (p("mvMean"), "stat"), (p("mvStDev"), "stat")], rows));
    }
    let signals: Vec<usize> = value["signals"].as_array()?.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect();
    let mut columns = vec![(point_word.clone(), "text"), (p(stat_word), "stat"), (p("mvUcl"), "stat"), (p("mvSignal"), "text")];
    let part_word = if chart == "generalized-variance" { "mvSdOf" } else { "mvZOf" };
    for name in &names {
        columns.push((m(part_word, &[("name", json!(name))]), "stat"));
    }
    let rows: Vec<Vec<Value>> = (0..count)
        .map(|i| {
            let mut row =
                vec![json!(labels[i]), values[i].clone(), limits[i].clone(), if signals.contains(&i) { p("mvYes") } else { json!("") }];
            for j in 0..p_count {
                row.push(value["parts"][i][j].clone());
            }
            row
        })
        .collect();
    tables.push(table(p("mvPointsTable"), &columns, rows));
    let charts = vec![json!({
        "title": m(chart_title, &[("names", joined.clone())]),
        "xTitle": point_word,
        "yTitle": p(stat_word),
        "labels": labels,
        "points": values,
        "center": value["center"].as_f64()?,
        "lower": vec![value["lower"].as_f64()?; count],
        "upper": limits,
        "key": p(if chart == "generalized-variance" { "mvKeyGv" } else { "mvKey" }),
        "lines": [p("mvUclLine"), p(if chart == "generalized-variance" { "mvCenterLine" } else { "mvMedianLine" }), p("mvLclLine")],
    })];
    let readings = crate::views::plain::multivariate::readings(&meta, &value);
    let (plain, details) = crate::views::plain::multivariate::multivariate_story(&meta, &value);
    let term = match chart {
        "t-squared" => ("mvTSquared", "glossaryMvTSquared"),
        "generalized-variance" => ("mvDet", "glossaryMvDet"),
        _ => ("mvMewma", "glossaryMvMewma"),
    };
    let result = json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "readings": readings,
        "glossary": glossary(&[term]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
