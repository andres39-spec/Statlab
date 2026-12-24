//! Stat › Dominant-Cause Tools › Concentration chart (P5). The Show-code Python that works the chart
//! out as the Rust engine does (statlab-engine's `concentration.rs`): the defects counted by zone or
//! by the cells of a grid, each zone's expected count from its share of the area, Pearson's
//! chi-square test of an even spread and, when an expected count is small, the exact multinomial or
//! simulated p-value. Also the engine's input, and the reader that turns the engine's output into a
//! "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::variable_name;
use super::tables::{engine_factor, factor, python_factor};
use super::{Built, Natural, PythonScript, finite, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ConcentrationSettings {
    /// "zones" or "grid".
    pub layout: String,
    pub zones: Option<usize>,
    pub x: Option<usize>,
    pub y: Option<usize>,
    pub counts: Option<usize>,
    pub areas: Option<usize>,
    pub columns: usize,
    pub rows: usize,
    pub x_range: Option<[f64; 2]>,
    pub y_range: Option<[f64; 2]>,
    pub seed: f64,
    pub simulations: f64,
}

const CODE: &str = r#"
def chi_square(observed, expected):
    """Pearson's chi-square, each sum correctly rounded."""
    return math.fsum((o - e) * (o - e) / e for o, e in zip(observed, expected))


def exact_p(n, shares, expected, cutoff):
    """The multinomial chance of every table of n defects whose chi-square is at least cutoff."""
    logs = [math.log(p) for p in shares]
    head = math.lgamma(n + 1)
    chances = []

    def walk(zone, left, table):
        if zone == len(shares) - 1:
            table.append(left)
            if chi_square(table, expected) >= cutoff:
                chances.append(math.exp(head + math.fsum(0.0 if x == 0 else x * l - math.lgamma(x + 1) for x, l in zip(table, logs))))
            table.pop()
            return
        for x in range(left, -1, -1):
            table.append(x)
            walk(zone + 1, left - x, table)
            table.pop()

    walk(0, n, [])
    return min(math.fsum(chances), 1.0)


observed, areas, missing, outside, grid = [], [], 0.0, 0.0, None
if layout == "zones":
    k = len(zone_names)
    if k < 2:
        raise ValueError("A concentration chart needs at least 2 zones.")
    observed = [0.0] * k
    area = [None] * k
    for row, zone in enumerate(zone_of):
        count = 1.0 if counts is None else counts[row]
        if count is not None and not (count >= 0 and count == int(count)):
            raise ValueError("The counts must be whole numbers of 0 or more.")
        if zone_areas is not None and zone is not None and zone_areas[row] is not None:
            if area[zone] is not None and area[zone] != zone_areas[row]:
                raise ValueError("A zone is given two different areas.")
            area[zone] = zone_areas[row]
        if zone is not None and count is not None:
            observed[zone] += count
        elif zone is None and count is not None and counts is not None:
            missing += count
    if zone_areas is not None and (None in area or min(area) <= 0):
        raise ValueError("Give every zone an area above 0, or no areas at all.")
    areas = area if zone_areas is not None else [1.0] * k
else:
    points = []
    for row in range(max(len(xs), len(ys))):
        x = xs[row] if row < len(xs) else None
        y = ys[row] if row < len(ys) else None
        count = 1.0 if counts is None else counts[row]
        if count is not None and not (count >= 0 and count == int(count)):
            raise ValueError("The counts must be whole numbers of 0 or more.")
        if x is not None and y is not None:
            if count is not None:
                points.append((x, y, count))
        elif x is None and y is None:
            if counts is not None:
                missing += count or 0.0
        else:
            missing += count or 0.0
    if not points:
        raise ValueError("No defect has both its x and its y.")
    x_range = x_range or [min(p[0] for p in points), max(p[0] for p in points)]
    y_range = y_range or [min(p[1] for p in points), max(p[1] for p in points)]
    if not (x_range[0] < x_range[1] and y_range[0] < y_range[1]):
        raise ValueError("The part's extent must run from a lower to a higher number on each side.")

    def cell(v, lo, hi, n):
        if not lo <= v <= hi:
            return None
        return min(max(math.floor((v - lo) / (hi - lo) * n), 0), n - 1)

    table = [[0.0] * columns for _ in range(rows)]
    for x, y, count in points:
        i, j = cell(x, x_range[0], x_range[1], columns), cell(y, y_range[0], y_range[1], rows)
        if i is None or j is None:
            outside += count
        else:
            table[j][i] += count
    observed = [c for row in table for c in row]
    areas = [1.0] * len(observed)
    edges = lambda lo, hi, n: [hi if i == n else lo + (hi - lo) * i / n for i in range(n + 1)]
    grid = {"columns": columns, "rows": rows, "xEdges": edges(*x_range, columns), "yEdges": edges(*y_range, rows), "counts": table}

# The test of an even spread: each zone expects its share of the area.
k = len(observed)
n = math.fsum(observed)
if n < 1:
    raise ValueError("There are no defects to chart.")
total_area = math.fsum(areas)
shares = [a / total_area for a in areas]
expected = [n * p for p in shares]
statistic = chi_square(observed, expected)
p_value = float(stats.chi2.sf(statistic, k - 1))
densities = [o / e for o, e in zip(observed, expected)]
order = sorted(range(k), key=lambda i: (-densities[i], i))
held, half = 0.0, []
for i in order:
    if 2 * held >= n:
        break
    held += observed[i]
    half.append(i)
small = sum(e < 5 for e in expected)

# With an expected count below 5: the exact chance by every table, or by simulation.
tolerance = 1e-9 * max(statistic, 1.0)
small_p = None
if small:
    tables = math.comb(int(n) + k - 1, k - 1)
    if tables * k <= 2e6:
        small_p = {"method": "exact", "p": exact_p(int(n), shares, expected, statistic - tolerance), "tables": tables}
    elif n * simulations <= 2e7:
        cdf = np.cumsum(shares)
        cdf = cdf / cdf[-1]
        rng = np.random.default_rng(seed)
        extreme = 0
        for _ in range(int(simulations)):
            cells = np.minimum(np.searchsorted(cdf, rng.random(int(n)), side="right"), k - 1)
            counts_drawn = np.bincount(cells, minlength=k).astype(float)
            extreme += chi_square(counts_drawn, expected) >= statistic - tolerance
        small_p = {"method": "simulated", "p": (1 + extreme) / (1 + simulations), "extreme": int(extreme),
                   "simulations": simulations, "seed": seed}
    else:
        small_p = {"method": "none"}

result = {
    "layout": layout, "zones": k, "N": n, "missing": missing, "outside": outside, "observed": observed, "areas": areas,
    "shares": shares, "expected": expected, "contributions": [(o - e) * (o - e) / e for o, e in zip(observed, expected)],
    "residuals": [(o - e) / math.sqrt(e) for o, e in zip(observed, expected)], "densities": densities,
    "statistic": statistic, "df": k - 1, "p": p_value, "small": small, "smallest": min(expected), "smallP": small_p,
    "hottest": order[0], "half": half, "halfDefects": held / n, "halfArea": math.fsum(shares[i] for i in half), "grid": grid,
}
print(f"{n:g} defects in {k} zones: chi-square {statistic:.6g} on {k - 1} degrees of freedom, p = {p_value:.4g}")
if small_p and small_p["method"] != "none":
    print(f"Small expected counts: the {small_p['method']} p-value is {small_p['p']:.4g}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn numbers(worksheet: &Worksheet, index: Option<usize>) -> Option<Vec<Option<f64>>> {
    index.map(|index| values_of(worksheet, index).iter().map(finite).collect())
}

fn python_list(values: &[Option<f64>]) -> String {
    format!("[{}]", values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of a concentration chart: its Python, its meta and the engine's input.
pub fn concentration_script(
    worksheet: &Worksheet,
    settings: &ConcentrationSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let counts = numbers(worksheet, settings.counts);
    let mut code = "# Concentration chart, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import stats\n\n".to_owned();
    code.push_str(&format!("layout = {}\n", super::json_text(&settings.layout)));
    let mut input = json!({
        "layout": settings.layout,
        "seed": settings.seed,
        "simulations": settings.simulations,
    });
    if let Some(counts) = &counts {
        input["counts"] = json!(counts);
    }
    let mut meta = json!({ "layout": settings.layout, "countsName": settings.counts.map(|index| variable_name(worksheet, index)) });
    if settings.layout == "zones" {
        let index = settings.zones.ok_or("Choose the column of zones.")?;
        let zones = factor(worksheet, index, regional, natural)?;
        let areas = numbers(worksheet, settings.areas);
        let (levels, rows) = python_factor(&zones);
        code.push_str(&format!(
            "# {}: each zone's name, and each row's zone (None where it is missing).\nzone_names = {levels}\nzone_of = {rows}\n# Each row's count of defects (None for one defect a row).\ncounts = {}\n# Each row's zone area (None for zones of equal area).\nzone_areas = {}\n",
            zones.name.replace('\n', " "),
            counts.as_deref().map_or_else(|| "None".to_owned(), python_list),
            areas.as_deref().map_or_else(|| "None".to_owned(), python_list),
        ));
        input["zones"] = engine_factor(&zones);
        if let Some(areas) = &areas {
            input["areas"] = json!(areas);
        }
        meta["name"] = json!(zones.name);
        meta["labels"] = json!(zones.labels);
    } else {
        let (x, y) = (settings.x.ok_or("Choose the x and y columns.")?, settings.y.ok_or("Choose the x and y columns.")?);
        let (xs, ys) = (numbers(worksheet, Some(x)).unwrap_or_default(), numbers(worksheet, Some(y)).unwrap_or_default());
        let range = |r: Option<[f64; 2]>| {
            r.map_or_else(|| "None".to_owned(), |[a, b]| format!("[{}, {}]", js::number_to_string(a), js::number_to_string(b)))
        };
        code.push_str(&format!(
            "# Each defect's position: {} across and {} up (None where one is missing).\nxs = {}\nys = {}\n# Each row's count of defects (None for one defect a row).\ncounts = {}\n# The grid's columns and rows, and the part's extent (None for the data's range).\ncolumns, rows = {}, {}\nx_range, y_range = {}, {}\n",
            variable_name(worksheet, x).replace('\n', " "),
            variable_name(worksheet, y).replace('\n', " "),
            python_list(&xs),
            python_list(&ys),
            counts.as_deref().map_or_else(|| "None".to_owned(), python_list),
            settings.columns,
            settings.rows,
            range(settings.x_range),
            range(settings.y_range),
        ));
        input["x"] = json!(xs);
        input["y"] = json!(ys);
        input["columns"] = json!(settings.columns);
        input["rows"] = json!(settings.rows);
        if let Some(r) = settings.x_range {
            input["xRange"] = json!(r);
        }
        if let Some(r) = settings.y_range {
            input["yRange"] = json!(r);
        }
        meta["xName"] = json!(variable_name(worksheet, x));
        meta["yName"] = json!(variable_name(worksheet, y));
    }
    code.push_str(&format!(
        "# The seed and simulations of the simulated p-value, for small expected counts.\nseed, simulations = {}, {}\n",
        js::number_to_string(settings.seed),
        js::number_to_string(settings.simulations)
    ));
    code.push_str(CODE);
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// Each zone's name: its label, or its cell of the grid (column and row from the bottom left).
pub(crate) fn zone_names(meta: &Value, value: &Value) -> Option<Vec<Value>> {
    let k = value["zones"].as_u64()? as usize;
    if meta["layout"] == "zones" {
        let labels = meta["labels"].as_array()?;
        (labels.len() == k).then(|| labels.iter().map(|label| m("testText", &[("text", label.clone())])).collect())
    } else {
        let columns = value["grid"]["columns"].as_u64()? as usize;
        (columns > 0).then(|| {
            (0..k)
                .map(|i| {
                    m("cnCell", &[("column", json!(((i % columns) + 1).to_string())), ("row", json!(((i / columns) + 1).to_string()))])
                })
                .collect()
        })
    }
}

/// A concentration chart's result, from the engine's output and the builder's meta.
pub fn read_concentration(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names = zone_names(&meta, &value)?;
    let k = names.len();
    let field = |key: &str| value[key].as_array().filter(|items| items.len() == k);
    let (observed, expected, shares, residuals, contributions, densities) =
        (field("observed")?, field("expected")?, field("shares")?, field("residuals")?, field("contributions")?, field("densities")?);
    let grid = meta["layout"] == "grid";

    let rows: Vec<Vec<Value>> = (0..k)
        .map(|i| {
            vec![
                names[i].clone(),
                observed[i].clone(),
                json!(shares[i].as_f64().unwrap_or(f64::NAN) * 100.0),
                expected[i].clone(),
                densities[i].clone(),
                residuals[i].clone(),
                contributions[i].clone(),
            ]
        })
        .collect();
    let mut tables = vec![table(
        p("cnZonesTable"),
        &[
            (p(if grid { "cnCellHead" } else { "cnZone" }), "text"),
            (p("cnObserved"), "count"),
            (p("cnAreaShare"), "fixed2"),
            (p("cnExpected"), "sig4"),
            (p("cnDensity"), "sig4"),
            (p("cnStdResidual"), "sig4"),
            (p("cnContribution"), "sig4"),
        ],
        rows,
    )];
    let mut test = vec![
        vec![p("cnDefects"), value["N"].clone()],
        vec![p("cnZonesCount"), value["zones"].clone()],
        vec![p("cnChiSquare"), value["statistic"].clone()],
        vec![p("cnDfHead"), value["df"].clone()],
        vec![p("cnPChi"), value["p"].clone()],
        vec![p("cnSmallest"), value["smallest"].clone()],
    ];
    match value["smallP"]["method"].as_str() {
        Some("exact") => test.push(vec![p("cnPExact"), value["smallP"]["p"].clone()]),
        Some("simulated") => test.push(vec![p("cnPSimulated"), value["smallP"]["p"].clone()]),
        _ => {}
    }
    if value["missing"].as_f64().is_some_and(|v| v > 0.0) {
        test.push(vec![p("cnMissingHead"), value["missing"].clone()]);
    }
    if value["outside"].as_f64().is_some_and(|v| v > 0.0) {
        test.push(vec![p("cnOutsideHead"), value["outside"].clone()]);
    }
    tables.push(table(p("cnTest"), &[(p("cnItem"), "text"), (p("cnValue"), "sig6")], test));

    let mut result = json!({
        "kind": "test",
        "command": "stat.dominant-cause.concentration",
        "decimals": 0,
        "tables": tables,
        "glossary": glossary(&[
            ("cnGlossExpected", "cnGlossExpectedText"),
            ("cnGlossDensity", "cnGlossDensityText"),
            ("cnGlossChi", "cnGlossChiText"),
        ]),
    });
    if grid {
        let g = &value["grid"];
        result["heatmaps"] = json!([{
            "title": m("cnHeatTitle", &[]),
            "xTitle": m("testText", &[("text", meta["xName"].clone())]),
            "yTitle": m("testText", &[("text", meta["yName"].clone())]),
            "keyTitle": p("cnObserved"),
            "xEdges": g["xEdges"],
            "yEdges": g["yEdges"],
            "counts": g["counts"],
            "key": p("cnHeatKey"),
        }]);
    } else {
        result["bars"] = json!([{
            "title": m("cnBarsTitle", &[("name", meta["name"].clone())]),
            "yTitle": p("cnDefectsAxis"),
            "categories": names,
            "series": [
                { "name": p("cnObserved"), "values": observed },
                { "name": p("cnExpected"), "values": expected },
            ],
        }]);
    }
    let readings = crate::views::plain::dominant_cause::concentration_readings(&meta, &value);
    let (plain, details) = crate::views::plain::dominant_cause::concentration_story(&meta, &value);
    result["readings"] = json!(readings);
    result["plain"] = json!(plain);
    result["details"] = json!(details);
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
