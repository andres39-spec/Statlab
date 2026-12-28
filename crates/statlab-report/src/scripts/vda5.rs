//! Stat › Quality Tools › Gage study › VDA 5 study (P8f). The builder writes Show-code Python that
//! works the uncertainty budget out as the Rust engine does (statlab-engine's `vda5.rs`): each
//! component's standard uncertainty, the reference readings' repeatability and bias, the largest
//! of the overlapping resolution and repeatability components, u_MS and u_MP as root sums of
//! squares, U = k·u, Q = 2U/TOL and the conformance zone. Also the engine's input, and the reader
//! that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::variable_name;
use super::{Built, PythonScript, finite, json_text, values_of};

/// The most components a budget takes, as the engine's `MOST_COMPONENTS`.
pub const MOST_COMPONENTS: usize = 50;
/// The most readings of the reference, as the engine's `MOST_READINGS`.
pub const MOST_READINGS: usize = 100_000;

/// One component of the budget.
#[derive(Clone, Debug, PartialEq)]
pub struct Vda5Component {
    pub name: String,
    /// "ms" or "mp".
    pub stage: String,
    /// "standard", "expanded", "rectangular", "resolution" or "repeatability".
    pub kind: String,
    pub value: f64,
    pub k: Option<f64>,
}

/// The settings as the builder takes them; the limits of Q and the resolution as fractions.
#[derive(Clone, Debug, PartialEq)]
pub struct Vda5Settings {
    pub components: Vec<Vda5Component>,
    pub readings: Option<usize>,
    pub reference: Option<f64>,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub tolerance: Option<f64>,
    pub k: f64,
    pub q_ms_limit: f64,
    pub q_mp_limit: f64,
    pub resolution_limit: f64,
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), number)
}

const CODE: &str = r#"
def root_sum_squares(us):
    """√(Σ u²), each u scaled by the largest so that neither squares nor sums overflow."""
    top = max(us, default=0.0)
    if top == 0:
        return 0.0
    return top * math.sqrt(math.fsum((u / top) ** 2 for u in us))


if lsl is not None and usl is not None:
    if not lsl < usl:
        raise ValueError("The lower specification limit must be below the upper one.")
    tolerance = usl - lsl
if not (tolerance is not None and tolerance > 0):
    raise ValueError("Give both specification limits or the tolerance's width.")

# Each component's standard uncertainty from how it was found.
rows = []
for c in components:
    value, kind = c["value"], c["kind"]
    factor = None
    if kind in ("standard", "repeatability"):
        u = value
    elif kind == "expanded":
        factor = c["k"] if c["k"] is not None else 2.0
        u = value / factor
    elif kind == "rectangular":
        u = value / math.sqrt(3)   # half the width of limits, nothing preferred inside them
    else:
        u = value / math.sqrt(12)  # a resolution
    rows.append({"name": c["name"], "stage": c["stage"], "kind": kind, "value": value, "k": factor, "u": u})

study = None
if readings is not None:
    xs = [x for x in readings if x is not None]
    if reference is None:
        raise ValueError("Give the reference standard's value for its readings.")
    if len(xs) < 2:
        raise ValueError("The reference needs at least two readings, each a number.")
    # The mean and standard deviation from the departures from the first reading, so values far
    # from 0 keep the digits that differ.
    departures = [x - xs[0] for x in xs]
    shift = math.fsum(departures) / len(xs)
    mean = xs[0] + shift
    s = math.sqrt(math.fsum((d - shift) ** 2 for d in departures) / (len(xs) - 1))
    bias = shift + (xs[0] - reference)
    rows.append({"name": {"source": "repeatability"}, "stage": "ms", "kind": "repeatability", "value": s, "k": None, "u": s})
    rows.append({"name": {"source": "bias"}, "stage": "ms", "kind": "rectangular", "value": abs(bias), "k": None,
                 "u": abs(bias) / math.sqrt(3)})
    study = {"n": len(xs), "mean": mean, "sd": s, "reference": reference, "bias": bias}
if not any(row["stage"] == "ms" for row in rows):
    raise ValueError("Give at least one component of the measurement system, or readings of a reference standard.")


# Resolution and repeatability show the same scatter: of those, only the largest counts.
def overlaps(row):
    return row["kind"] in ("resolution", "repeatability")


def largest(stages):
    best = None
    for i, row in enumerate(rows):
        if row["stage"] in stages and overlaps(row) and (best is None or row["u"] > rows[best]["u"]):
            best = i
    return best


top_ms, top_mp = largest(["ms"]), largest(["ms", "mp"])
used_ms = [row["stage"] == "ms" and (not overlaps(row) or i == top_ms) for i, row in enumerate(rows)]
used_mp = [not overlaps(row) or i == top_mp for i, row in enumerate(rows)]
u_ms = root_sum_squares([row["u"] for row, used in zip(rows, used_ms) if used])
u_mp = root_sum_squares([row["u"] for row, used in zip(rows, used_mp) if used])
big_ms, big_mp = k * u_ms, k * u_mp
q_ms, q_mp = 2 * big_ms / tolerance, 2 * big_mp / tolerance


def share(u, of):
    return (u / of) ** 2 if of > 0 else 0.0


for i, row in enumerate(rows):
    row.update({"usedMs": used_ms[i], "usedMp": used_mp[i],
                "shareMs": share(row["u"], u_ms) if used_ms[i] else None,
                "shareMp": share(row["u"], u_mp) if used_mp[i] else None})
res = [row["value"] for row in rows if row["kind"] == "resolution"]
resolution = max(res) if res else None
conformance = None
if lsl is not None or usl is not None:
    conformance = {"lower": lsl + big_mp if lsl is not None else None, "upper": usl - big_mp if usl is not None else None}

result = {
    "components": rows, "reference": study, "tolerance": tolerance, "lsl": lsl, "usl": usl, "k": k,
    "uMs": u_ms, "bigUMs": big_ms, "qMs": q_ms, "uMp": u_mp, "bigUMp": big_mp, "qMp": q_mp,
    "hasMp": any(row["stage"] == "mp" for row in rows),
    "qMsLimit": q_ms_limit, "qMpLimit": q_mp_limit, "resolutionLimit": resolution_limit,
    "resolution": resolution, "resolutionShare": resolution / tolerance if resolution is not None else None,
    "msCapable": q_ms <= q_ms_limit, "mpCapable": q_mp <= q_mp_limit,
    "resolutionOk": resolution / tolerance <= resolution_limit if resolution is not None else None,
    "conformance": conformance, "conformanceShare": (tolerance - (2 if lsl is not None and usl is not None else 1) * big_mp) / tolerance,
}
print(f"u_MS = {u_ms:.6g}, U_MS = {big_ms:.6g}, Q_MS = {100 * q_ms:.4g}%")
print(f"u_MP = {u_mp:.6g}, U_MP = {big_mp:.6g}, Q_MP = {100 * q_mp:.4g}%")
"#;

/// The run of a VDA 5 study: its Python, its meta and the engine's input.
pub fn vda5_script(worksheet: &Worksheet, settings: &Vda5Settings) -> Result<Built, String> {
    if settings.components.len() > MOST_COMPONENTS {
        return Err(format!("A budget takes at most {MOST_COMPONENTS} components."));
    }
    let (name, readings) = match settings.readings {
        Some(index) => {
            let values: Vec<Option<f64>> = values_of(worksheet, index).iter().map(finite).collect();
            if values.len() > MOST_READINGS {
                return Err(format!("The readings of the reference take at most {MOST_READINGS} values."));
            }
            (Some(variable_name(worksheet, index)), Some(values))
        }
        None => (None, None),
    };
    let component_lines: Vec<String> = settings
        .components
        .iter()
        .map(|c| {
            format!(
                "    {{\"name\": {}, \"stage\": {}, \"kind\": {}, \"value\": {}, \"k\": {}}},",
                json_text(&c.name),
                json_text(&c.stage),
                json_text(&c.kind),
                number(c.value),
                number_or_none(c.k)
            )
        })
        .collect();
    let mut code = "# VDA 5 study, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3.\nimport math\n\n".to_owned();
    code.push_str(&format!(
        "# The uncertainty budget: each component's stage (ms or mp), how it was found and its value.\ncomponents = [\n{}\n]\n",
        component_lines.join("\n")
    ));
    match &readings {
        Some(values) => code.push_str(&format!(
            "# {}: readings of the reference standard, None where one is missing.\nreadings = [{}]\nreference = {}\n",
            name.clone().unwrap_or_default().replace('\n', " "),
            values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "),
            number_or_none(settings.reference)
        )),
        None => code.push_str("readings, reference = None, None\n"),
    }
    code.push_str(&format!(
        "lsl, usl, tolerance = {}, {}, {}\nk = {}  # the coverage factor\nq_ms_limit, q_mp_limit, resolution_limit = {}, {}, {}\n",
        number_or_none(settings.lsl),
        number_or_none(settings.usl),
        number_or_none(settings.tolerance),
        number(settings.k),
        number(settings.q_ms_limit),
        number(settings.q_mp_limit),
        number(settings.resolution_limit)
    ));
    code.push_str(CODE);
    let components: Vec<Value> = settings
        .components
        .iter()
        .map(|c| json!({ "name": c.name, "stage": c.stage, "kind": c.kind, "value": c.value, "k": c.k }))
        .collect();
    let mut input = json!({
        "components": components,
        "lsl": settings.lsl,
        "usl": settings.usl,
        "tolerance": settings.tolerance,
        "k": settings.k,
        "qMsLimit": settings.q_ms_limit,
        "qMpLimit": settings.q_mp_limit,
        "resolutionLimit": settings.resolution_limit,
    });
    if let Some(values) = &readings {
        input["readings"] = json!(values);
        input["reference"] = json!(settings.reference);
    }
    let meta = json!({ "name": name });
    Ok(Built { script: PythonScript { code, packages: Vec::new() }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A component's name: its own, or the reference readings' repeatability or bias.
fn component_name(name: &Value) -> Value {
    match name["source"].as_str() {
        Some("repeatability") => p("vdFromReadingsRepeatability"),
        Some("bias") => p("vdFromReadingsBias"),
        _ => json!(name.as_str().unwrap_or("")),
    }
}

/// A share as a percentage, 2 decimals.
fn pct(value: &Value) -> Value {
    value.as_f64().map_or(Value::Null, |v| json!(v * 100.0))
}

/// A VDA 5 study's result, from the engine's output and the builder's meta.
pub fn read_vda5(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let components = value["components"].as_array()?;
    value["qMs"].as_f64()?;
    let has_mp = value["hasMp"] == json!(true);

    // The budget.
    let rows: Vec<Vec<Value>> = components
        .iter()
        .map(|c| {
            let counted = match (c["usedMs"] == json!(true), c["usedMp"] == json!(true)) {
                (true, true) => "vdCountedBoth",
                (true, false) => "vdCountedMs",
                (false, true) => "vdCountedMp",
                _ => "vdCountedNeither",
            };
            vec![
                component_name(&c["name"]),
                p(if c["stage"] == "mp" { "vdStageMp" } else { "vdStageMs" }),
                p(match c["kind"].as_str() {
                    Some("expanded") => "vdKindExpanded",
                    Some("rectangular") => "vdKindRectangular",
                    Some("resolution") => "vdKindResolution",
                    Some("repeatability") => "vdKindRepeatability",
                    _ => "vdKindStandard",
                }),
                c["value"].clone(),
                c["k"].clone(),
                c["u"].clone(),
                p(counted),
                pct(&c["shareMs"]),
                pct(&c["shareMp"]),
            ]
        })
        .collect();
    let mut tables = vec![table(
        p("vdBudget"),
        &[
            (p("vdComponent"), "text"),
            (p("vdStage"), "text"),
            (p("vdKind"), "text"),
            (p("vdValue"), "sig6"),
            (p("vdFactor"), "number"),
            (p("vdU"), "sig6"),
            (p("vdCounted"), "text"),
            (p("vdShareMs"), "fixed2"),
            (p("vdShareMp"), "fixed2"),
        ],
        rows,
    )];

    // The capability ratios.
    let verdict = |ok: bool| p(if ok { "vdPass" } else { "vdFail" });
    let mut capability = vec![vec![
        p("vdStageMs"),
        value["uMs"].clone(),
        value["bigUMs"].clone(),
        pct(&value["qMs"]),
        pct(&value["qMsLimit"]),
        verdict(value["msCapable"] == json!(true)),
    ]];
    if has_mp {
        capability.push(vec![
            p("vdStageMp"),
            value["uMp"].clone(),
            value["bigUMp"].clone(),
            pct(&value["qMp"]),
            pct(&value["qMpLimit"]),
            verdict(value["mpCapable"] == json!(true)),
        ]);
    }
    tables.push(table(
        p("vdCapability"),
        &[
            (p("vdStage"), "text"),
            (p("vdU"), "sig6"),
            (p("vdBigU"), "sig6"),
            (p("vdQ"), "fixed2"),
            (p("vdQLimit"), "fixed2"),
            (p("vdVerdict"), "text"),
        ],
        capability,
    ));

    // The specification, the resolution and the conformance zone.
    let mut spec = vec![vec![p("vdTolerance"), value["tolerance"].clone()]];
    for (key, field) in [("vdLsl", "lsl"), ("vdUsl", "usl")] {
        if value[field].is_number() {
            spec.push(vec![p(key), value[field].clone()]);
        }
    }
    spec.push(vec![p("vdCoverage"), value["k"].clone()]);
    for (key, field) in [("vdZoneLower", "lower"), ("vdZoneUpper", "upper")] {
        if value["conformance"][field].is_number() {
            spec.push(vec![p(key), value["conformance"][field].clone()]);
        }
    }
    tables.push(table(p("vdSpec"), &[(p("vdItem"), "text"), (p("vdAmount"), "sig6")], spec));
    if value["resolution"].is_number() {
        tables.push(table(
            p("vdResolutionCaption"),
            &[
                (p("vdResolution"), "sig6"),
                (p("vdResolutionShare"), "fixed2"),
                (p("vdResolutionLimit"), "fixed2"),
                (p("vdVerdict"), "text"),
            ],
            vec![vec![
                value["resolution"].clone(),
                pct(&value["resolutionShare"]),
                pct(&value["resolutionLimit"]),
                verdict(value["resolutionOk"] == json!(true)),
            ]],
        ));
    }
    if value["reference"].is_object() {
        let r = &value["reference"];
        tables.push(table(
            m("vdReadingsCaption", &[("name", meta["name"].clone())]),
            &[(p("vdN"), "count"), (p("vdMean"), "sig6"), (p("vdSd"), "sig6"), (p("vdReference"), "sig6"), (p("vdBias"), "sig6")],
            vec![vec![r["n"].clone(), r["mean"].clone(), r["sd"].clone(), r["reference"].clone(), r["bias"].clone()]],
        ));
    }

    let readings = crate::views::plain::vda5_acceptance::vda5_readings(&value);
    let (plain, details) = crate::views::plain::vda5_acceptance::vda5_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.quality.gage.vda-5",
        "plain": plain,
        "details": details,
        "decimals": 4,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[("vdU", "glossaryVdU"), ("vdBigU", "glossaryVdBigU"), ("vdQ", "glossaryVdQ"), ("vdZone", "glossaryVdZone")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
