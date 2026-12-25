//! Graph › Advanced › Correlogram (P10): the Show-code Python, the correlation command's own with
//! Holm's p-values, the critical |r| and the clustered order after it, as the Rust engine works them
//! (statlab-engine's `correlation_map.rs`); the same data for the engine; and the reader that turns
//! its output into a "test" result with its map.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::association::{CORRELATION, HEADER, PARTS};
use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{python_values, variable_name};
use super::{Built, PythonScript, fill, json_texts, values_of};

/// The most columns, as the engine's.
pub const MOST_COLUMNS: usize = 50;
/// The most pairs the table lists, the strongest first.
pub const MOST_LISTED: usize = 45;

#[derive(Clone, Debug, PartialEq)]
pub struct CorrelationMapSettings {
    pub columns: Vec<usize>,
    /// `pearson` or `spearman`.
    pub method: String,
    pub level: f64,
    /// `given` or `cluster`.
    pub order: String,
    /// `triangle` or `square`.
    pub shape: String,
}

const CODE: &str = r#"

def critical_r(n):
    """The |r| whose p-value on n rows is alpha: t / sqrt(t^2 + n - 2)."""
    t = float(stats.t.isf(alpha / 2, n - 2))
    return 1 / math.sqrt(1 + (n - 2) / t / t)


# The level of significance as the level gives it (0.95 gives 0.05).
alpha = float(f"{1 - level:.12f}")
if all(math.isnan(pair["r"]) for pair in pairs):
    raise ValueError("No pair of columns has two rows with different values in both.")
# Holm's step-down p-values: the i-th smallest times the pairs not yet passed, never below the last.
tested = sorted((pair for pair in pairs if not math.isnan(pair["p"])), key=lambda pair: pair["p"])
reached = 0.0
for i, pair in enumerate(tested):
    reached = max(reached, min((len(tested) - i) * pair["p"], 1.0))
    pair["holm"] = reached
    pair["critical"] = critical_r(pair["N"])
for pair in pairs:
    pair.setdefault("holm", nan)
    pair.setdefault("critical", nan)
k = len(columns)
if order == "cluster" and k > 2:
    drawn = leaf_order(k, amalgamate(k, [1.0 if math.isnan(pair["r"]) else 1.0 - pair["r"] for pair in pairs]))
else:
    drawn = list(range(k))
result = {
    "order": drawn, "pairs": pairs, "tested": len(tested), "expected": len(tested) * alpha,
    "significant": sum(pair["p"] < alpha for pair in pairs), "holmSignificant": sum(pair["holm"] < alpha for pair in pairs),
    "fewest": min(pair["N"] for pair in pairs), "most": max(pair["N"] for pair in pairs),
}
print(f"{len(tested)} pairs tested at {alpha:g}: {result['significant']} below it, {result['expected']:.3g} expected by chance alone, "
      f"{result['holmSignificant']} below it by Holm's method")
"#;

/// The correlogram: its Python, its meta and the engine's input.
pub fn correlation_map_script(worksheet: &Worksheet, settings: &CorrelationMapSettings) -> Result<Built, String> {
    if !(2..=MOST_COLUMNS).contains(&settings.columns.len()) {
        return Err(format!("A correlogram takes 2 to {MOST_COLUMNS} columns."));
    }
    let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let values: Vec<_> = settings.columns.iter().map(|&column| values_of(worksheet, column)).collect();
    let mut code = fill(HEADER, &[("title", "Correlogram")]);
    code.push_str(&format!(
        "\n# The columns (nan marks a missing value), the correlation (\"pearson\" or \"spearman\"), the level\n# and the order they are drawn in (\"given\" or \"cluster\").\nnames = {}\ncolumns = [\n{}\n]\nmethod = \"{}\"\nlevel = {}\norder = \"{}\"\n",
        json_texts(&names),
        values.iter().map(|values| format!("    [\n{}\n    ],", python_values(values))).collect::<Vec<_>>().join("\n"),
        settings.method,
        statlab_data::js::number_to_string(settings.level),
        settings.order,
    ));
    code.push_str(PARTS);
    code.push_str(CORRELATION);
    code.push_str("\n\n");
    code.push_str(super::cluster::ordering_code().trim_end());
    code.push('\n');
    code.push_str(CODE);
    let input = json!({
        "columns": values.iter().map(|values| engine_values(values)).collect::<Vec<_>>(),
        "method": settings.method,
        "level": settings.level,
        "order": settings.order,
    });
    let meta =
        json!({ "names": names, "method": settings.method, "level": settings.level, "order": settings.order, "shape": settings.shape });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

/// The level of significance as the level gives it.
pub(crate) fn alpha_of(meta: &Value) -> Option<f64> {
    Some(crate::views::plain::alpha_of(meta["level"].as_f64()?))
}

/// The pairs with an r, the strongest first, by their place in the engine's list.
pub(crate) fn strongest(pairs: &[Value]) -> Vec<usize> {
    let size = |i: usize| pairs[i]["r"].as_f64().map_or(-1.0, f64::abs);
    let mut order: Vec<usize> = (0..pairs.len()).filter(|&i| pairs[i]["r"].is_number()).collect();
    order.sort_by(|&a, &b| size(b).total_cmp(&size(a)));
    order
}

pub fn read_correlation_map(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names: Vec<&str> = meta["names"].as_array()?.iter().map(Value::as_str).collect::<Option<_>>()?;
    let k = names.len();
    let pairs = value["pairs"].as_array()?;
    let order: Vec<usize> = value["order"].as_array()?.iter().map(|at| Some(at.as_u64()? as usize)).collect::<Option<_>>()?;
    let mut seen = order.clone();
    seen.sort_unstable();
    if k < 2 || pairs.len() != k * (k - 1) / 2 || !seen.iter().copied().eq(0..k) {
        return None;
    }
    let alpha = alpha_of(&meta)?;
    let level = num("percent", &meta["level"]);
    let spearman = meta["method"].as_str()? == "spearman";
    let mut at = vec![vec![usize::MAX; k]; k];
    for (place, pair) in pairs.iter().enumerate() {
        let (i, j) = (pair["first"].as_u64()? as usize, pair["second"].as_u64()? as usize);
        *at.get_mut(i)?.get_mut(j)? = place;
        *at.get_mut(j)?.get_mut(i)? = place;
    }
    let below = |pair: &Value, key: &str| pair[key].as_f64().is_some_and(|p| p < alpha);
    // The square in the order drawn, the diagonal left empty.
    let square = |cell: &dyn Fn(&Value) -> Value, own: Value| -> Vec<Vec<Value>> {
        order.iter().map(|&i| order.iter().map(|&j| if i == j { own.clone() } else { cell(&pairs[at[i][j]]) }).collect()).collect()
    };

    let ranked = strongest(pairs);
    let listed = ranked.len().min(MOST_LISTED);
    let (tested, significant, holds) = (value["tested"].as_u64()?, value["significant"].as_u64()?, value["holmSignificant"].as_u64()?);
    let (fewest, most) = (value["fewest"].as_u64()?, value["most"].as_u64()?);
    let critical =
        if fewest == most { pairs.iter().find(|pair| pair["critical"].is_number()).map(|pair| pair["critical"].clone()) } else { None };
    let mut heads = vec![(p("cmPairs"), "count"), (m("cmBelow", &[("alpha", num("number", &json!(alpha)))]), "count")];
    let mut line = vec![json!(tested), json!(significant)];
    heads.push((p("cmExpected"), "sig4"));
    line.push(value["expected"].clone());
    heads.push((m("cmHolmBelow", &[("alpha", num("number", &json!(alpha)))]), "count"));
    line.push(json!(holds));
    if let Some(critical) = &critical {
        heads.push((p("cmCritical"), "fixed4"));
        line.push(critical.clone());
    }
    let mut tables = vec![table(p("cmSummaryCaption"), &heads, vec![line])];
    let name = |index: &Value| json!(names.get(index.as_u64().unwrap_or(u64::MAX) as usize).copied().unwrap_or_default());
    tables.push(table(
        if listed < pairs.len() {
            m("cmPairsCaptionFirst", &[("k", json!(listed.to_string())), ("n", json!(pairs.len().to_string()))])
        } else {
            p("cmPairsCaption")
        },
        &[
            (m("testSampleNumber", &[("k", json!("1"))]), "text"),
            (m("testSampleNumber", &[("k", json!("2"))]), "text"),
            (p("testN"), "count"),
            (p("testCorrelation"), "fixed4"),
            (m("cmInterval", &[("level", level.clone())]), "interval:fixed4"),
            (p("testPValue"), "p"),
            (p("cmHolm"), "p"),
        ],
        ranked[..listed]
            .iter()
            .map(|&i| {
                let pair = &pairs[i];
                vec![
                    name(&pair["first"]),
                    name(&pair["second"]),
                    pair["N"].clone(),
                    pair["r"].clone(),
                    json!([pair["lower"], pair["upper"]]),
                    pair["p"].clone(),
                    pair["holm"].clone(),
                ]
            })
            .collect(),
    ));

    let mut readings = vec![p(if spearman { "testSpearmanNote" } else { "testPearsonNote" })];
    let said = |pair: &Value| {
        vec![
            ("first", name(&pair["first"])),
            ("second", name(&pair["second"])),
            ("r", num("fixed4", &pair["r"])),
            ("p", crate::views::plain::p_shown(pair["p"].as_f64().unwrap_or(f64::NAN))),
            ("holm", crate::views::plain::p_shown(pair["holm"].as_f64().unwrap_or(f64::NAN))),
        ]
    };
    if let Some(&first) = ranked.first() {
        readings.push(m("cmReadStrongest", &said(&pairs[first])));
    }
    if tested > 0 {
        readings.push(m(
            "cmReadCount",
            &[
                ("k", json!(significant.to_string())),
                ("n", json!(tested.to_string())),
                ("alpha", num("number", &json!(alpha))),
                ("expected", num("sig3", &value["expected"])),
            ],
        ));
        readings.push(match holds {
            0 => m("cmReadHolmNone", &[("alpha", num("number", &json!(alpha)))]),
            _ => m("cmReadHolm", &[("k", json!(holds.to_string())), ("alpha", num("number", &json!(alpha)))]),
        });
    }
    if let Some(critical) = &critical {
        readings.push(m(
            "cmReadCritical",
            &[("n", json!(most.to_string())), ("r", num("fixed4", critical)), ("alpha", num("number", &json!(alpha)))],
        ));
    }
    if fewest < most {
        readings.push(m("cmReadRows", &[("fewest", json!(fewest.to_string())), ("most", json!(most.to_string()))]));
    }
    let none = pairs.len() - ranked.len();
    if none > 0 {
        readings.push(m("cmReadNoPair", &[("k", json!(none.to_string()))]));
    }

    let map = json!({
        "kind": if meta["shape"].as_str()? == "square" { "square" } else { "triangle" },
        "title": p(if spearman { "cmTitleSpearman" } else { "cmTitle" }),
        "rowTitle": p("plainEmpty"),
        "columnTitle": p("plainEmpty"),
        "keyTitle": p("testCorrelation"),
        "rows": order.iter().map(|&i| names[i]).collect::<Vec<_>>(),
        "columns": order.iter().map(|&i| names[i]).collect::<Vec<_>>(),
        "values": square(&|pair| pair["r"].clone(), Value::Null),
        "format": "fixed2",
        "show": true,
        "counts": square(&|pair| pair["N"].clone(), json!(0)),
        "p": square(&|pair| pair["p"].clone(), Value::Null),
        "bold": square(&|pair| json!(below(pair, "p")), json!(false)),
        "dots": square(&|pair| json!(below(pair, "holm")), json!(false)),
        "breaks": crate::charts::correlation_map::BREAKS,
        "diverging": true,
        "key": m("cmKey", &[("alpha", num("number", &json!(alpha)))]),
    });
    let mut terms = vec![
        ("testCorrelation", "glossaryTestCorrelation"),
        ("testPValue", "glossaryTestP"),
        ("cmHolm", "glossaryCmHolm"),
        ("cmExpected", "glossaryCmExpected"),
    ];
    if critical.is_some() {
        terms.push(("cmCritical", "glossaryCmCritical"));
    }
    if meta["order"] == "cluster" {
        terms.push(("hmClusterTerm", "glossaryCmCluster"));
    }
    let (plain, details) = crate::views::plain::correlation_map::correlation_map_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "graph.advanced.correlogram",
        "decimals": 0,
        "tables": tables,
        "maps": [map],
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
