//! Stat › Quality Tools › Gage Study › Attribute gage study (analytic method): the Show-code Python
//! that computes it step for step as the Rust engine does (statlab-engine's `attribute_gage.rs`),
//! the same data for the engine, and the reader that turns the engine's output into a "test"
//! result: tables, readings, the parts' normal scores against their reference values with the
//! fitted line, and the gauge performance curve.

use serde_json::{Value, json};
use statlab_core::pymath::normal_inv_cdf;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_texts, values_of};

/// The settings of an attribute gage study as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeGageSettings {
    pub part: usize,
    pub reference: usize,
    /// The acceptances of each part (summarized data) or each check's answer (raw data).
    pub column: usize,
    /// "summarized" or "raw".
    pub data: String,
    /// How many times each part was checked, for summarized data.
    pub trials: Option<f64>,
    /// The answer that means accepted, for raw data.
    pub accept: String,
    /// "lower" or "upper".
    pub side: String,
    pub limit: f64,
    /// "aiag" or "regression".
    pub method: String,
}

/// The most parts a study takes.
pub const MOST_PARTS: usize = 10_000;

const CODE: &str = r#"

def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly: what rounding m leaves of the mean."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def centred(data):
    """The mean (rounded, then corrected once), what rounding left of it, and the sum of squares."""
    rough = math.fsum(data) / len(data)
    mean = rough + remainder(data, rough)
    d = [v - mean for v in data]
    s = math.fsum(d)
    return mean, remainder(data, mean), max(math.fsum(e * e for e in d) - s * s / len(data), 0.0)


def unit_shift(values):
    """Values past 2^128 or below 2^-128 are worked in units of a power of two (exact)."""
    largest = max((abs(v) for v in values), default=0.0)
    return 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))


def adjusted(a, m):
    """Pa': the proportion a/m moved half a count toward 0.5."""
    if 2 * a < m:
        return (a + 0.5) / m
    if 2 * a > m:
        return (a - 0.5) / m
    return 0.5


normal = NormalDist()
k = len(references)
shift = unit_shift(references + [limit])
x = [math.ldexp(v, shift) for v in references]
inner = [j for j in range(k) if 0 < accepted[j] < trials[j]]
if len(inner) < 2:
    raise ValueError("An attribute gage study needs at least 2 parts that were accepted some of the time but not every time.")

# The parts on the line: those accepted some of the time, with the part never accepted and the
# part always accepted nearest them (further ones are left out).
middle = centred([x[j] for j in inner])[0]


def nearest(rule):
    best = None
    for j in range(k):
        if rule(j) and (best is None or abs(x[j] - middle) < abs(x[best] - middle)):
            best = j
    return best


never = nearest(lambda j: accepted[j] == 0)
always = nearest(lambda j: accepted[j] == trials[j])
used = sorted(inner + [j for j in (never, always) if j is not None])
xs = [x[j] for j in used]
zs = [normal.inv_cdf(adjusted(accepted[j], trials[j])) for j in used]
n = len(xs)

# The line z = a + b*x by least squares, about the means.
xbar, xc, sxx = centred(xs)
zbar, zc, szz = centred(zs)
if n < 3 or sxx <= 0:
    raise ValueError("An attribute gage study needs at least 3 parts with different reference values on its line.")
dx = [v - xbar for v in xs]
dz = [v - zbar for v in zs]
b = (math.fsum(p * q for p, q in zip(dx, dz)) - math.fsum(dx) * math.fsum(dz) / n) / sxx
if b == 0 or not math.isfinite(b):
    raise ValueError("The acceptances do not change with the reference value, so no curve can be fitted.")
e = [q - b * p for p, q in zip(dx, dz)]
total = math.fsum(e)
sse = max(math.fsum(v * v for v in e) - total * total / n, 0.0)
if sse <= (8 * sys.float_info.epsilon) ** 2 * szz:
    sse = 0.0  # points on a line, to the doubles' rounding
df = n - 2
s = math.sqrt(sse / df)

z_mean = zbar + zc  # the means exactly: x-bar = xbar + xc


def from_mean(at):
    return (at - xbar) - xc


def line(at):
    return z_mean + b * from_mean(at)


L = math.ldexp(limit, shift)
switch = xbar + (xc - z_mean / b)  # accepted half the time
bias = from_mean(L) + z_mean / b  # the limit less the switch point
z995, z005 = normal.inv_cdf(0.995), normal.inv_cdf(0.005)
preadjusted = (z995 - z005) / abs(b)
repeatability = preadjusted / 1.08  # the manual's adjustment factor
ready = n == 8 and len(inner) == 6 and never is not None and always is not None and all(trials[j] == 20 for j in used)
test = None
if method == "aiag":
    if ready and repeatability > 0:
        t = 31.3 * abs(bias) / repeatability
        test = {"method": "aiag", "t": t, "df": 19, "p": min(2 * stats.t.sf(abs(t), 19), 1.0)}
elif s > 0:
    d = from_mean(L)
    t = line(L) / (s * math.sqrt(1 / n + d * d / sxx))
    test = {"method": "regression", "t": t, "df": df, "p": min(2 * stats.t.sf(abs(t), df), 1.0)}

# The gauge performance curve.
lo, hi = min(x[0], L), max(x[-1], L)
pad = (hi - lo) / 10
curve = []
for i in range(61):
    at = (lo - pad) + (hi - lo + 2 * pad) * i / 60
    curve.append({"reference": math.ldexp(at, -shift), "probability": float(special.ndtr(line(at)))})

back = lambda v: math.ldexp(v, -shift)
result = {
    "parts": [
        {
            "reference": back(x[j]), "accepted": accepted[j], "trials": trials[j], "proportion": accepted[j] / trials[j],
            "adjusted": adjusted(accepted[j], trials[j]) if j in used else None,
            "z": normal.inv_cdf(adjusted(accepted[j], trials[j])) if j in used else None,
            "used": j in used,
        }
        for j in range(k)
    ],
    "points": n, "inner": len(inner),
    "intercept": z_mean - b * (xbar + xc), "slope": math.ldexp(b, shift),
    "rSquared": 1 - sse / szz if szz > 0 else None, "s": s, "df": df,
    "switchPoint": back(switch), "bias": back(bias),
    "preadjusted": back(preadjusted), "repeatability": back(repeatability),
    "at005": back(xbar + (xc + (z005 - z_mean) / b)), "at995": back(xbar + (xc + (z995 - z_mean) / b)),
    "atLimit": float(special.ndtr(line(L))),
    "rising": b > 0, "aiagReady": ready, "test": test, "curve": curve,
}

print(f"Fitted line: z = {result['intercept']:.6g} + {result['slope']:.6g} * reference")
print(f"Bias = {result['bias']:.6g}, repeatability = {result['repeatability']:.6g}")
if test is not None:
    print(f"Test of bias = 0 ({test['method']}): t = {test['t']:.4g}, p = {test['p']:.4g}")
"#;

/// The study's parts: each one's name, reference value, acceptances and trials, smallest reference
/// first (ties in the worksheet's order), and the reference cells for the decimals.
pub struct AttributeData {
    pub names: Vec<String>,
    pub references: Vec<f64>,
    pub accepted: Vec<f64>,
    pub trials: Vec<f64>,
    pub cells: Vec<CellValue>,
}

/// The parts from the worksheet: a row a part for summarized counts, or each part's checks gathered
/// for raw answers (its reference value the same on each of its rows).
pub fn attribute_data(
    worksheet: &Worksheet,
    settings: &AttributeGageSettings,
    regional: Regional,
    natural: Natural,
) -> Result<AttributeData, String> {
    let parts = group_index(worksheet, Some(settings.part), regional, natural).ok_or("An attribute gage study needs its part column.")?;
    let references = values_of(worksheet, settings.reference);
    let mut rows: Vec<(String, f64, f64, f64, CellValue)> = Vec::new();
    if settings.data == "raw" {
        let answers =
            group_index(worksheet, Some(settings.column), regional, natural).ok_or("An attribute gage study needs its answers' column.")?;
        if answers.labels.len() > 2 {
            return Err(format!("The answers must take two values, accepted or not; {} has {}.", answers.name, answers.labels.len()));
        }
        let wanted = js::trim(&settings.accept).to_lowercase();
        let Some(accept) = answers.labels.iter().position(|label| js::trim(label).to_lowercase() == wanted) else {
            return Err(format!("No answer in {} reads \"{}\".", answers.name, js::trim(&settings.accept)));
        };
        // Each part's reference value, acceptances and checks, in the parts' order.
        let mut by_part: Vec<Option<(f64, f64, f64, CellValue)>> = vec![None; parts.labels.len()];
        for (row, cell) in references.iter().enumerate() {
            let (Some(Some(i)), Some(Some(answer))) = (parts.of.get(row), answers.of.get(row)) else { continue };
            let Some(reference) = finite(cell) else { continue };
            let entry = by_part[*i].get_or_insert((reference, 0.0, 0.0, cell.clone()));
            if entry.0 != reference {
                return Err(format!("Part {} has more than one reference value.", parts.labels[*i]));
            }
            entry.2 += 1.0;
            if *answer == accept {
                entry.1 += 1.0;
            }
        }
        for (i, entry) in by_part.into_iter().enumerate() {
            if let Some((reference, accepted, trials, cell)) = entry {
                rows.push((parts.labels[i].clone(), reference, accepted, trials, cell));
            }
        }
    } else {
        let trials = settings.trials.ok_or("Summarized counts need the number of trials.")?;
        let counts = values_of(worksheet, settings.column);
        for (row, cell) in references.iter().enumerate() {
            let (Some(Some(i)), Some(reference), Some(count)) = (parts.of.get(row), finite(cell), counts.get(row).and_then(finite)) else {
                continue;
            };
            rows.push((parts.labels[*i].clone(), reference, count, trials, cell.clone()));
        }
    }
    if rows.len() > MOST_PARTS {
        return Err(format!("An attribute gage study takes at most {MOST_PARTS} parts; {} has {}.", parts.name, rows.len()));
    }
    rows.sort_by(|a, b| a.1.total_cmp(&b.1));
    Ok(AttributeData {
        names: rows.iter().map(|row| row.0.clone()).collect(),
        references: rows.iter().map(|row| row.1).collect(),
        accepted: rows.iter().map(|row| row.2).collect(),
        trials: rows.iter().map(|row| row.3).collect(),
        cells: rows.into_iter().map(|row| row.4).collect(),
    })
}

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// Whole counts as Python integers.
fn py_counts(values: &[f64]) -> String {
    let whole = |v: f64| if v.fract() == 0.0 && v.abs() < 1e15 { format!("{}", v as i64) } else { js::number_to_string(v) };
    format!("[{}]", values.iter().map(|v| whole(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of an attribute gage study: its Python, its meta and the engine's input.
pub fn attribute_gage_script(
    worksheet: &Worksheet,
    settings: &AttributeGageSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let data = attribute_data(worksheet, settings, regional, natural)?;
    let mut code = String::from(
        "# Attribute gage study (analytic method), as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\nimport sys\nfrom statistics import NormalDist\n\nfrom scipy import special, stats\n",
    );
    code.push_str(&format!(
        "\n# Each part, smallest reference value first: its name, reference value, acceptances and checks.\nparts = {}\nreferences = {}\naccepted = {}\ntrials = {}\nlimit = {}  # the {} specification limit\nmethod = \"{}\"  # the bias test: \"aiag\" (the manual's) or \"regression\"\n",
        json_texts(&data.names),
        py_list(&data.references),
        py_counts(&data.accepted),
        py_counts(&data.trials),
        js::number_to_string(settings.limit),
        settings.side,
        settings.method,
    ));
    code.push_str(CODE);
    let meta = json!({
        "part": variable_name(worksheet, settings.part),
        "reference": variable_name(worksheet, settings.reference),
        "measurement": variable_name(worksheet, settings.column),
        "names": data.names,
        "data": settings.data,
        "accept": js::trim(&settings.accept),
        "side": settings.side,
        "limit": settings.limit,
        "method": settings.method,
        "decimals": data_decimals(data.cells.iter()),
    });
    let input = json!({
        "references": data.references,
        "accepted": data.accepted,
        "trials": data.trials,
        "limit": settings.limit,
        "side": settings.side,
        "method": settings.method,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// An attribute gage study result, from the engine's output and the builder's meta.
pub fn read_attribute_gage(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::attribute_gage::{ALPHA, LEAST_INNER};
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let parts = value["parts"].as_array()?;
    let curve = value["curve"].as_array()?;
    let names = meta["names"].as_array()?;
    if parts.is_empty() || curve.is_empty() || names.len() != parts.len() {
        return None;
    }
    let limit = meta["limit"].as_f64()?;
    let lower = meta["side"].as_str() != Some("upper");
    let reference_name = json!(meta["reference"].as_str().unwrap_or_default());
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let percent = |v: &Value| v.as_f64().map_or(Value::Null, |x| json!(100.0 * x));
    // The parts.
    let rows: Vec<Vec<Value>> = parts
        .iter()
        .zip(names)
        .map(|(part, name)| {
            vec![
                name.clone(),
                part["reference"].clone(),
                part["accepted"].clone(),
                part["trials"].clone(),
                part["proportion"].clone(),
                part["adjusted"].clone(),
                part["z"].clone(),
            ]
        })
        .collect();
    let mut tables = vec![table(
        p("gageAgPartsCaption"),
        &[
            (m("anomName", &[("name", json!(meta["part"].as_str().unwrap_or_default()))]), "text"),
            (m("anomName", &[("name", reference_name.clone())]), "sig6"),
            (p("gageAgAccepted"), "count"),
            (p("gageAgTrials"), "count"),
            (p("gageAgProportion"), "fixed3"),
            (p("gageAgAdjusted"), "fixed4"),
            (p("gageAgZ"), "fixed3"),
        ],
        rows,
    )];
    tables.push(table(
        p("gageAgFitCaption"),
        &[(p("gageAgIntercept"), "sig6"), (p("gageAgSlope"), "sig6"), (p("gageAgRSq"), "fixed2"), (p("gageAgS"), "sig4")],
        vec![vec![value["intercept"].clone(), value["slope"].clone(), percent(&value["rSquared"]), value["s"].clone()]],
    ));
    tables.push(table(
        p("gageAgBiasCaption"),
        &[
            (p("gageAgBias"), "sig5"),
            (p("gageAgPre"), "sig5"),
            (p("gageAgRepeat"), "sig5"),
            (p("gageAg005"), "sig6"),
            (p("gageAgSwitch"), "sig6"),
            (p("gageAg995"), "sig6"),
            (p("gageAgAtLimit"), "fixed1"),
        ],
        vec![vec![
            value["bias"].clone(),
            value["preadjusted"].clone(),
            value["repeatability"].clone(),
            value["at005"].clone(),
            value["switchPoint"].clone(),
            value["at995"].clone(),
            percent(&value["atLimit"]),
        ]],
    ));
    let test = &value["test"];
    if test.is_object() {
        let method = if test["method"] == "aiag" { p("gageAgAiag") } else { p("gageAgRegression") };
        tables.push(table(
            p("gageAgTestCaption"),
            &[(p("gageAgMethod"), "text"), (p("gageAgT"), "fixed3"), (p("gageAgDf"), "count"), (p("gageAgP"), "p")],
            vec![vec![method, test["t"].clone(), test["df"].clone(), test["p"].clone()]],
        ));
    }
    // The readings.
    let mut readings = Vec::new();
    match test["p"].as_f64() {
        Some(p_value) => readings.push(m(
            if p_value < ALPHA { "gageAgBiasShown" } else { "gageAgBiasNone" },
            &[("bias", num("sig5", &value["bias"])), ("p", num("p", &test["p"]))],
        )),
        None if meta["method"] == "aiag" => readings.push(p("gageAgNotReady")),
        None => readings.push(p("gageAgNoScatter")),
    }
    if value["rising"].as_bool() != Some(lower) {
        readings.push(p(if lower { "gageAgFallingLower" } else { "gageAgRisingUpper" }));
    }
    let inner = value["inner"].as_u64().unwrap_or(0);
    if inner < LEAST_INNER {
        readings.push(m("gageAgFewParts", &[("inner", num("count", &json!(inner)))]));
    }
    // The parts' normal scores against their reference values, with the fitted line (drawn between
    // the reference values the line accepts 0.5% and 99.5% of the time).
    let used: Vec<&Value> = parts.iter().filter(|part| part["used"] == true).collect();
    let marks: Vec<Value> = used.iter().map(|part| json!([part["reference"], part["z"]])).collect();
    let scores = json!({
        "title": m("gageAgScoresTitle", &[("name", measurement.clone())]),
        "xTitle": m("anomName", &[("name", reference_name.clone())]),
        "yTitle": p("gageAgScoresY"),
        "series": [{
            "name": p("gageAgFittedLine"),
            "xs": [value["at005"], value["at995"]],
            "ys": [normal_inv_cdf(0.005), normal_inv_cdf(0.995)],
        }],
        "marks": marks,
        "fitY": true,
        "key": p("gageAgScoresKey"),
    });
    // The gauge performance curve, with each part's share accepted and the limit.
    let along = |key: &str| -> Vec<Value> { curve.iter().map(|point| point[key].clone()).collect() };
    let observed: Vec<Value> = parts.iter().map(|part| json!([part["reference"], part["proportion"]])).collect();
    let performance = json!({
        "title": m("gageAgCurveTitle", &[("name", measurement)]),
        "xTitle": m("anomName", &[("name", reference_name)]),
        "yTitle": p("gageAgCurveY"),
        "series": [
            { "name": p("gageAgCurveFit"), "xs": along("reference"), "ys": along("probability") },
            { "name": p(if lower { "gageAgLowerLimit" } else { "gageAgUpperLimit" }), "xs": [limit, limit], "ys": [0, 1], "dashed": true, "color": 1 },
        ],
        "marks": observed,
        "reference": 0.5,
        "referenceName": p("gageAgHalf"),
        "key": p("gageAgCurveKey"),
    });
    let (plain, details) = crate::views::plain::attribute_gage::story(&meta, &value);
    finish(json!({
        "kind": "test",
        "command": "stat.quality.gage.attribute",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": [performance, scores],
        "readings": readings,
        "glossary": glossary(&[
            ("gageLinBiasTerm", "glossaryGageAgBias"),
            ("gageAgRepeatTerm", "glossaryGageAgRepeat"),
            ("gageAgCurveTerm", "glossaryGageAgCurve"),
        ]),
    }))
}
