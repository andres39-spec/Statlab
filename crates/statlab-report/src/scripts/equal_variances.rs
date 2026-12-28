//! Stat › ANOVA › Test for equal variances: the Show-code Python that computes it with NumPy and
//! SciPy, step for step as the Rust engine does (statlab-engine's `equal_variances.rs`), the same
//! data for the engine, and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::anova::{AnovaSettings, levels_of};
use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::{Built, Natural, PythonScript, json_texts, py_bool};

/// The most levels the test takes: every pair of them is compared.
pub const MOST_LEVELS: usize = 30;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct EqualVariancesSettings {
    /// The response, when `factor` gives the levels; else one column per level.
    pub columns: Vec<usize>,
    pub factor: Option<usize>,
    pub level: f64,
    /// Bartlett's test (or the F test) for normal data, rather than the multiple comparisons test.
    pub normal: bool,
}

const CODE: &str = r#"

alpha = 1 - level
root2 = math.sqrt(2)


def z_upper(gamma):
    """The z with P(Z > z) = gamma."""
    return -NormalDist().inv_cdf(gamma)


def solve(f, a, b):
    """A root of f between a and b, to the last bit."""
    return optimize.brentq(f, a, b, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=500)


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly (the values and n copies of -m in one fsum): what
    rounding m leaves of the mean, with no noise from values that cancel."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def centred(data):
    """N, the mean (rounded, then corrected by what that rounding leaves) and the sum of
    squares about the exact mean, which keeps its digits for values far from 0."""
    n = len(data)
    rough = math.fsum(data) / n
    mean = rough + remainder(data, rough)
    deviations = [v - mean for v in data]
    total = math.fsum(deviations)
    return n, mean + remainder(data, mean), max(math.fsum(d * d for d in deviations) - total * total / n, 0.0)


def variance(data):
    n, _, ss = centred(data)
    return ss / (n - 1)


def trimmed_mean(data):
    """The mean trimmed of g = n/(2 sqrt(n - 4)) values at each end, with the fraction of the last
    one; the plain mean for 5 values or fewer."""
    n, xs = len(data), sorted(data)
    if n <= 5:
        return math.fsum(xs) / n
    g = n / (2 * math.sqrt(n - 4))
    k = math.floor(g)
    fraction = g - k
    last = n - k - 1
    ends = [(1 - fraction) * xs[k], (1 - fraction) * xs[last]]
    return math.fsum(xs[k + 1:last] + ends) / (n - 2 * g)


def fourth_moment(data):
    """The sum of (v - m)**4 about the trimmed mean m, its rounding corrected once."""
    rough = trimmed_mean(data)
    deviations = [v - rough for v in data]
    correction = trimmed_mean(deviations)
    return math.fsum((d - correction) ** 4 for d in deviations)


def median(data):
    xs = sorted(data)
    k = len(xs)
    return xs[k // 2] if k % 2 == 1 else (xs[k // 2 - 1] + xs[k // 2]) / 2


def range_tail(w, k):
    """P(R > w) for the range of k standard normal values, its upper tail integrated directly."""
    if w <= 0:
        return 1.0

    def f(z):
        up = special.ndtr(-z)
        if up == 0:
            return 0.0
        r = special.ndtr(-z - w) / up
        spread = 1.0 if r >= 1 else -math.expm1((k - 1) * math.log1p(-r))
        return math.exp(-z * z / 2) / math.sqrt(2 * math.pi) * up ** (k - 1) * spread

    c = -w / 2
    edges = [-math.inf, c - 8, c, c + 8, math.inf]
    return k * math.fsum(integrate.quad(f, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


def range_sf(w, k):
    """P(Q > w) for the range Q of k standard normal values, integrated directly, since SciPy's
    studentized_range.sf, 1 minus its distribution function, loses digits in the far tail."""
    if k == 2:
        return 2 * special.ndtr(-w / root2)
    return range_tail(w, k)


def smallest_root(na, nb, log_ratio, se):
    """The smallest root of Bonett's L(z) = ln(na/nb) + ln((nb - z)/(na - z)) - z*se + ln(va/vb),
    or None when it has none. With na > nb it is solved in u = ln(nb - z), in which L rises, so a
    root a hair below nb is found."""
    if na == nb:
        return log_ratio / se
    if na < nb:
        L = lambda z: math.log(na / nb) + math.log((nb - z) / (na - z)) - z * se + log_ratio
        high = (na + nb - math.sqrt((na - nb) * (na - nb - 4 / se))) / 2
        if L(high) > 0:
            return None
        low = high - 1
        while L(low) <= 0:
            low = high - 2 * (high - low)
        return solve(lambda z: -L(z), low, high)
    gap, shift = na - nb, math.log(na / nb) + log_ratio
    L = lambda u: shift + u - math.log(gap + math.exp(u)) - (nb - math.exp(u)) * se
    low = high = math.log(nb)
    step = 1.0
    if L(low) > 0:
        while L(low) > 0:
            low -= step
            step *= 2
    else:
        while L(high) <= 0:
            if high >= 709:
                return nb - math.exp(high)
            high = min(high + step, 709.0)
            step *= 2
    return nb - math.exp(solve(L, low, high))


def one_way_f(groups):
    """The one-way ANOVA F test of the groups: Levene's, on the absolute deviations from the medians."""
    k = len(groups)
    N, grand, _ = centred([v for g in groups for v in g])
    summaries = [centred(g) for g in groups]
    between = math.fsum(n * (mean - grand) * (mean - grand) for n, mean, _ in summaries)
    within = math.fsum(ss for _, _, ss in summaries)
    df = [k - 1, N - k]
    if within == 0 or df[1] == 0:
        return {"statistic": None, "DF": df, "p": None}
    F = (between / df[0]) / (within / df[1])
    return {"statistic": F, "DF": df, "p": stats.f.sf(F, df[0], df[1])}


data = [[v for v in values if not math.isnan(v)] for values in levels]
if any(math.isinf(v) for values in data for v in values):
    raise ValueError("A value is too large to analyze.")
# Values past 2**128 or below 2**-128 in size are worked in units of 2**-shift, a power of two, so
# that their fourth powers neither overflow nor underflow; scaling by a power of two is exact.
largest = max((abs(v) for values in data for v in values), default=0.0)
shift = -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0
data = [[math.ldexp(v, shift) for v in values] for values in data]
used = [i for i, values in enumerate(data) if values]
k = len(used)
if k < 2:
    raise ValueError("The test for equal variances needs at least two levels with values.")
if any(len(data[i]) < 2 for i in used):
    raise ValueError("Each level needs at least two values, to estimate its spread.")

# Each level's standard deviation, with a Bonferroni interval at 1 - alpha/k: Bonett's, or the
# chi-square one for normal data.
gamma = alpha / (2 * k)
variances = [variance(values) if len(values) >= 2 else nan for values in data]
rows = []
for name, values, s2 in zip(names, data, variances):
    n = len(values)
    row = {"N": n, "StDev": None, "lower": None, "upper": None, "mcLower": None, "mcUpper": None}
    if n > 0:
        row["StDev"] = math.sqrt(s2)
        if normal:
            row["lower"] = math.sqrt((n - 1) * s2 / stats.chi2.ppf(1 - gamma, n - 1))
            row["upper"] = math.sqrt((n - 1) * s2 / stats.chi2.ppf(gamma, n - 1))
        elif n > z_upper(gamma) and s2 > 0:
            z = z_upper(gamma)
            kurtosis = n * fourth_moment(values) / ((n - 1) * s2) ** 2
            se = math.sqrt((kurtosis - (n - 3) / n) / (n - 1))
            c = n / (n - z)
            row["lower"] = math.sqrt(c * s2 * math.exp(-c * z * se))
            row["upper"] = math.sqrt(c * s2 * math.exp(c * z * se))
    rows.append(row)

groups = [data[i] for i in used]
s2 = [variances[i] for i in used]
ns = [float(len(g)) for g in groups]
levene = one_way_f([[abs(v - median(g)) for v in g] for g in groups])
constant = any(v == 0 for v in s2)
mc = bartlett = f_test = None

if normal and not constant and k == 2:
    # The F test of the two variances, two-sided.
    F = s2[0] / s2[1]
    df = [len(groups[0]) - 1, len(groups[1]) - 1]
    f_test = {"statistic": F, "DF": df, "p": min(2 * min(stats.f.cdf(F, *df), stats.f.sf(F, *df)), 1.0)}
elif normal and not constant:
    # Bartlett's test.
    v = [n - 1 for n in ns]
    pooled = math.fsum(vi * si for vi, si in zip(v, s2)) / math.fsum(v)
    correction = 1 + (math.fsum(1 / vi for vi in v) - 1 / math.fsum(v)) / (3 * (k - 1))
    B = math.fsum(vi * math.log(pooled / si) for vi, si in zip(v, s2)) / correction
    bartlett = {"statistic": B, "DF": k - 1, "p": stats.chi2.sf(B, k - 1)}
elif not constant:
    # The multiple comparisons test: Bonett's standard error of each pair's ln(S_i^2/S_j^2) from
    # their pooled kurtosis, the V_i that best fit V_i + V_j to them, and each level's interval.
    q4 = [fourth_moment(g) for g in groups]
    r = [(n - 3) / n for n in ns]

    def pooled_kurtosis(i, j):
        return (ns[i] + ns[j]) * (q4[i] + q4[j]) / ((ns[i] - 1) * s2[i] + (ns[j] - 1) * s2[j]) ** 2

    if k == 2:
        g = pooled_kurtosis(0, 1)
        b = [math.sqrt((g - r[i]) / (ns[i] - 1)) for i in range(2)]
        whole = math.sqrt(b[0] * b[0] + b[1] * b[1])
        V = [b[0] / (b[0] + b[1]) * whole, b[1] / (b[0] + b[1]) * whole]
        z = z_upper(alpha / 2)
    else:
        b = [[0.0] * k for _ in range(k)]
        for i in range(k):
            for j in range(k):
                if i != j:
                    g = pooled_kurtosis(i, j)
                    b[i][j] = math.sqrt((g - r[i]) / (ns[i] - 1) + (g - r[j]) / (ns[j] - 1))
        total = math.fsum(b[j][l] for j in range(k) for l in range(j + 1, k))
        V = [((k - 1) * math.fsum(b[i][j] for j in range(k) if j != i) - total) / ((k - 1) * (k - 2)) for i in range(k)]
        # q, the upper alpha point of the range of k standard normal values, over root 2.
        z = stats.studentized_range.ppf(1 - alpha, k, np.inf) / root2
    for a, i in enumerate(used):
        if ns[a] > z and V[a] > 0:
            centre = math.sqrt(ns[a] / (ns[a] - z) * s2[a])
            rows[i]["mcLower"] = centre * math.exp(-z * V[a] / 2)
            rows[i]["mcUpper"] = centre * math.exp(z * V[a] / 2)

    def tail(root):
        return 0.0 if root is None else range_sf(root * root2, k)

    p = None
    for a in range(k):
        for c in range(a + 1, k):
            se = V[a] + V[c]
            if not (se > 0 and math.isfinite(se)):
                continue
            if ns[a] == ns[c]:
                pair = tail(abs(smallest_root(ns[a], ns[c], math.log(s2[a] / s2[c]), se)))
            else:
                pair = min(tail(smallest_root(ns[a], ns[c], math.log(s2[a] / s2[c]), se)),
                           tail(smallest_root(ns[c], ns[a], math.log(s2[c] / s2[a]), se)))
            p = pair if p is None else min(p, pair)
    mc = {"p": p}

for row in rows:  # back to the data's units
    for key in ("StDev", "lower", "upper", "mcLower", "mcUpper"):
        if row[key] is not None:
            row[key] = math.ldexp(row[key], -shift)
for name, row in zip(names, rows):
    print(f"{name}: N {row['N']}, StDev {row['StDev']}, CI ({row['lower']}, {row['upper']}), MC ({row['mcLower']}, {row['mcUpper']})")
print(f"Multiple comparisons {mc}, Levene {levene}, Bartlett {bartlett}, F {f_test}")
result = {"levels": rows, "mc": mc, "levene": levene, "bartlett": bartlett, "f": f_test}
"#;

/// The run of Test for equal variances: its Python, its meta and the engine's input; an error past
/// `MOST_LEVELS` levels.
pub fn equal_variances_script(
    worksheet: &Worksheet,
    settings: &EqualVariancesSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let anova = AnovaSettings {
        columns: settings.columns.clone(),
        factor: settings.factor,
        equal_variances: true,
        level: settings.level,
        comparisons: Vec::new(),
        control: None,
        alternative: None,
        best: None,
    };
    let (names, levels) = levels_of(worksheet, &anova, regional, natural);
    if levels.len() > MOST_LEVELS {
        return Err(format!("The test for equal variances takes at most {MOST_LEVELS} levels; the factor has {}.", levels.len()));
    }
    let mut code = String::from(
        "# Test for equal variances, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import integrate, optimize, special, stats\n\nnan = float(\"nan\")\n",
    );
    code.push_str(&format!(
        "\n# The confidence level, and whether to use the tests for normal data (Bartlett's, or the F test\n# with two levels) rather than the multiple comparisons test.\nlevel = {}\nnormal = {}\n",
        js::number_to_string(settings.level),
        py_bool(settings.normal),
    ));
    let lines: Vec<String> = levels.iter().map(|values| format!("    [\n{}\n    ],", python_values(values))).collect();
    code.push_str(&format!(
        "\n# Each level's name and values (nan marks a missing value).\nnames = {}\nlevels = [\n{}\n]\n",
        json_texts(&names),
        lines.join("\n")
    ));
    code.push_str(CODE);
    let decimals = data_decimals(levels.iter().flatten());
    let input = json!({
        "levels": levels.iter().map(|values| engine_values(values)).collect::<Vec<_>>(),
        "level": settings.level,
        "normal": settings.normal,
    });
    let meta = json!({
        "names": names,
        "response": settings.columns.first().filter(|_| settings.factor.is_some()).map(|&column| variable_name(worksheet, column)),
        "factor": settings.factor.map(|column| variable_name(worksheet, column)),
        "decimals": decimals,
        "level": settings.level,
        "normal": settings.normal,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The pairs of levels whose multiple comparison intervals do not overlap, as "A – B".
fn apart(names: &[Value], rows: &[Value]) -> Vec<String> {
    let interval = |row: &Value| Some((row["mcLower"].as_f64()?, row["mcUpper"].as_f64()?));
    let mut pairs = Vec::new();
    for i in 0..rows.len() {
        for j in i + 1..rows.len() {
            if let (Some(a), Some(b), Some(first), Some(second)) =
                (interval(&rows[i]), interval(&rows[j]), names[i].as_str(), names[j].as_str())
                && (a.1 < b.0 || b.1 < a.0)
            {
                pairs.push(format!("{first} – {second}"));
            }
        }
    }
    pairs
}

/// A Test for equal variances result, from the engine's output and the builder's meta.
pub fn read_equal_variances(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names = meta["names"].as_array()?;
    let rows = value["levels"].as_array()?;
    if rows.len() != names.len() || names.iter().any(|name| !name.is_string()) {
        return None;
    }
    let level = meta["level"].as_f64()?;
    let normal = meta["normal"].as_bool()?;
    let alpha = json!(js::number(&js::to_precision(1.0 - level, 12)));
    let k = rows.iter().filter(|row| row["N"].as_u64().is_some_and(|n| n > 0)).count();
    let percent = num("percent", &json!(level));
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    readings.push(m("evHypotheses", &[("alpha", num("number", &alpha))]));
    let mut columns = vec![
        (p("anovaLevel"), "text"),
        (p("testN"), "count"),
        (p("testStDev"), "stat"),
        (m("evBonferroniHead", &[("level", percent.clone())]), "interval:stat"),
    ];
    if !normal {
        columns.push((p("evMcHead"), "interval:stat"));
    }
    let body: Vec<Vec<Value>> = names
        .iter()
        .zip(rows)
        .map(|(name, row)| {
            let mut cells = vec![name.clone(), row["N"].clone(), row["StDev"].clone(), json!([row["lower"], row["upper"]])];
            if !normal {
                cells.push(json!([row["mcLower"], row["mcUpper"]]));
            }
            cells
        })
        .collect();
    let caption = match (meta["response"].as_str(), meta["factor"].as_str()) {
        (Some(response), Some(factor)) => {
            m("evIntervalsCaptionBy", &[("response", json!(response)), ("factor", json!(factor)), ("level", percent.clone())])
        }
        _ => m("evIntervalsCaption", &[("level", percent.clone())]),
    };
    tables.push(table(caption, &columns, body));
    // The tests: the multiple comparisons test or the test for normal data, then Levene's.
    let mut tests = Vec::new();
    let mut verdicts: Vec<(Value, Value)> = Vec::new();
    if normal {
        if value["f"].is_object() {
            let f = &value["f"];
            let df = f["DF"].as_array()?;
            tests.push(vec![p("testFTest"), f["statistic"].clone(), df.first()?.clone(), df.get(1)?.clone(), f["p"].clone()]);
            verdicts.push((p("testFTest"), f["p"].clone()));
        } else if value["bartlett"].is_object() {
            let b = &value["bartlett"];
            tests.push(vec![p("evBartlett"), b["statistic"].clone(), b["DF"].clone(), Value::Null, b["p"].clone()]);
            verdicts.push((p("evBartlett"), b["p"].clone()));
        }
    } else if value["mc"].is_object() {
        tests.push(vec![p("evMultipleComparisons"), Value::Null, Value::Null, Value::Null, value["mc"]["p"].clone()]);
        verdicts.push((p("evMultipleComparisons"), value["mc"]["p"].clone()));
    }
    let levene = &value["levene"];
    let ldf = levene["DF"].as_array()?;
    tests.push(vec![p("testLevene"), levene["statistic"].clone(), ldf.first()?.clone(), ldf.get(1)?.clone(), levene["p"].clone()]);
    verdicts.push((p("testLevene"), levene["p"].clone()));
    tables.push(table(
        p("evTestsCaption"),
        &[
            (p("testMethod"), "text"),
            (p("testStatisticHead"), "fixed2"),
            (p("testDf1"), "df"),
            (p("testDf2"), "df"),
            (p("testPValue"), "p"),
        ],
        tests,
    ));
    let individual = js::number(&js::to_precision(1.0 - (1.0 - level) / k as f64, 6));
    readings.push(m(
        "evBonferroniNote",
        &[("individual", num("percent", &json!(individual))), ("k", json!(k.to_string())), ("level", percent)],
    ));
    if normal {
        readings.push(p(if value["f"].is_object() { "testFNote" } else { "evBartlettNote" }));
    } else {
        readings.push(p("evMcNote"));
    }
    readings.push(p("testLeveneNote"));
    if !normal && !value["mc"].is_object() || normal && !value["f"].is_object() && !value["bartlett"].is_object() {
        readings.push(p("evConstant"));
    }
    for (method, pv) in verdicts {
        match pv.as_f64() {
            Some(x) => {
                let values = [
                    ("method", method),
                    ("p", num(&format!("sig{}", crate::views::p_digits(x, 1.0 - level)), &pv)),
                    ("alpha", num("number", &alpha)),
                ];
                readings.push(m(if x < crate::views::plain::alpha_of(level) { "evEvidence" } else { "evNoEvidence" }, &values));
            }
            None => readings.push(m("evNoP", &[("method", method)])),
        }
    }
    let pairs = if normal { Vec::new() } else { apart(names, rows) };
    if !pairs.is_empty() {
        readings.push(m("evApart", &[("pairs", json!(pairs.join("; ")))]));
    }
    let (plain, details) = crate::views::plain::anova::equal_variances_story(&meta, &value, &pairs);
    let terms = [
        ("evBonferroniTerm", "glossaryEvBonferroni"),
        ("evMcTerm", "glossaryEvMc"),
        ("testLevene", "glossaryEvLevene"),
        ("evBartlett", "glossaryEvBartlett"),
        ("testPValue", "glossaryTestP"),
    ];
    let terms: Vec<(&str, &str)> =
        terms.into_iter().filter(|(term, _)| if normal { *term != "evMcTerm" } else { *term != "evBartlett" }).collect();
    let result = json!({
        "kind": "test",
        "command": "stat.anova.equal-variances",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
