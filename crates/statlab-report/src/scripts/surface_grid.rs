//! Graph › 3D › Contour plot, 3D surface plot and 3D wireframe plot: the Show-code Python that
//! builds their grid with `math.fsum`, step for step as the Rust engine does (statlab-engine's
//! `surface_grid.rs`), the same data for the engine, and the reader that turns the engine's
//! output into a "test" result with its plot.

use serde_json::{Value, json};
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::{Built, PythonScript, json_texts, values_of};

/// The fewest and the most nodes along each side of the mesh, as the engine's.
pub const FEWEST_MESH: usize = 2;
pub const MOST_MESH: usize = 100;
/// The mesh's nodes along each side when the settings give none, as the engine's.
pub const DEFAULT_MESH: usize = 25;
/// The most contour levels, as the engine's.
pub const MOST_LEVELS: usize = 6;

/// The highest point's Z less the lowest's, as the explanations quote it.
pub(crate) fn difference(high: &Value, low: &Value) -> Value {
    match (high["z"].as_f64(), low["z"].as_f64()) {
        (Some(high), Some(low)) if (high - low).is_finite() => json!(high - low),
        _ => Value::Null,
    }
}

/// Which of the three plots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacePlotKind {
    Contour,
    Surface,
    Wireframe,
}

impl SurfacePlotKind {
    pub fn of(command: &str) -> Option<Self> {
        match command {
            "graph.3d.contour" => Some(Self::Contour),
            "graph.3d.surface" => Some(Self::Surface),
            "graph.3d.wireframe" => Some(Self::Wireframe),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Contour => "contour",
            Self::Surface => "surface",
            Self::Wireframe => "wireframe",
        }
    }

    pub fn command(self) -> &'static str {
        match self {
            Self::Contour => "graph.3d.contour",
            Self::Surface => "graph.3d.surface",
            Self::Wireframe => "graph.3d.wireframe",
        }
    }
}

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacePlotSettings {
    pub z: usize,
    pub y: usize,
    pub x: usize,
    /// The mesh's nodes along each side, for data not on a grid.
    pub mesh: usize,
    /// How many contour levels, evenly spaced; 0 for round values.
    pub levels: usize,
}

const CODE: &str = r#"

MOST_GRID = 101  # the most different values of X or Y taken as a grid as they are
MOST_LEVELS = 6


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly: what rounding m leaves of the mean."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def mean(data):
    """The mean: the sum's mean, corrected by what its rounding leaves."""
    rough = math.fsum(data) / len(data)
    return rough + remainder(data, rough)


def round_number(k, c10, e):
    """k * (c10/10) * 10**e, the double nearest the round number, from its decimal digits."""
    return float(f"{k * c10}e{e - 1}")


def contour_levels(low, high, count):
    r = high - low
    if not r > 0 or not math.isfinite(r):
        return []
    if count:
        return [v for v in (low + i * (high - low) / (count + 1) for i in range(1, count + 1)) if low < v < high]
    # The smallest round step (1, 2, 2.5 or 5 times a power of 10) with at most 6 levels.
    e = math.floor(math.log10(r)) - 3
    while True:
        for c10 in (10, 20, 25, 50):
            step = round_number(1, c10, e)
            if step > 0 and r / step <= MOST_LEVELS:
                k = math.floor(low / step) - 1
                out = []
                while True:
                    level = round_number(k, c10, e)
                    if not level < high:
                        break
                    if level > low and (not out or out[-1] != level):
                        out.append(level)
                    k += 1
                return out
        e += 1


def present(v):
    return v is not None and not (isinstance(v, float) and math.isnan(v))


# The rows used: X, Y and Z all have a value; a row with nothing at all is not counted. -0 is 0.
length = max(len(x), len(y), len(z))
cell = lambda column, i: column[i] if i < len(column) else None
xs, ys, zs, missing = [], [], [], 0
for i in range(length):
    row = [cell(x, i), cell(y, i), cell(z, i)]
    if all(present(v) for v in row):
        xs.append(row[0] + 0.0)
        ys.append(row[1] + 0.0)
        zs.append(row[2] + 0.0)
    elif any(present(v) for v in row):
        missing += 1
n = len(xs)
if not all(math.isfinite(v) for v in (*xs, *ys, *zs)):
    raise ValueError("X, Y and Z must be finite numbers.")
if n < 3:
    raise ValueError("Give at least 3 rows with X, Y and Z.")
x_values, y_values = sorted(set(xs)), sorted(set(ys))
if len(x_values) < 2 or len(y_values) < 2:
    raise ValueError("X and Y each need at least two different values.")
x_low, x_high, y_low, y_high = x_values[0], x_values[-1], y_values[0], y_values[-1]
x_range, y_range = x_high - x_low, y_high - y_low
if not all(math.isfinite(v) for v in (x_range, y_range, max(zs) - min(zs))):
    raise ValueError("X, Y or Z spans too wide a range to draw.")

# On a grid: every pairing of X's and Y's values has a row; each node is the mean of its rows.
cells, repeats = {}, 0
for xv, yv, zv in zip(xs, ys, zs):
    if (xv, yv) in cells:
        repeats += 1
    cells.setdefault((xv, yv), []).append(zv)
grid = len(x_values) <= MOST_GRID and len(y_values) <= MOST_GRID and len(cells) == len(x_values) * len(y_values)
if grid:
    node_x, node_y = x_values, y_values
    surface = [[mean(cells[(xv, yv)]) for xv in x_values] for yv in y_values]
    points = []
else:
    # Otherwise Shepard's inverse distance (power 2) over a mesh, X and Y each scaled by its range;
    # each weight is the nearest row's d² over this row's, so none overflows.
    def nodes(low, high):
        return [high if i == mesh - 1 else low + (high - low) * i / (mesh - 1) for i in range(mesh)]
    node_x, node_y = nodes(x_low, x_high), nodes(y_low, y_high)
    u = [(xv - x_low) / x_range for xv in xs]
    v = [(yv - y_low) / y_range for yv in ys]
    centre = mean(zs)
    departures = [zv - centre for zv in zs]
    surface = []
    for ny in node_y:
        vn = (ny - y_low) / y_range
        line = []
        for nx in node_x:
            un = (nx - x_low) / x_range
            d2 = [(uk - un) * (uk - un) + (vk - vn) * (vk - vn) for uk, vk in zip(u, v)]
            on = [zv for zv, d in zip(zs, d2) if d == 0.0]
            if on:
                line.append(mean(on))
            else:
                nearest = min(d2)
                weights = [nearest / d for d in d2]
                line.append(centre + math.fsum(w * d for w, d in zip(weights, departures)) / math.fsum(weights))
        surface.append(line)
    points = [[xv, yv, zv] for xv, yv, zv in zip(xs, ys, zs)]

flat = [value for line in surface for value in line]
z_min, z_max = min(flat), max(flat)
# The highest and lowest: of the nodes on a grid, of the rows otherwise; the first where several tie.
if grid:
    candidates = [(xv, yv, surface[j][i]) for j, yv in enumerate(node_y) for i, xv in enumerate(node_x)]
else:
    candidates = list(zip(xs, ys, zs))
edge = lambda xv, yv: xv in (x_low, x_high) or yv in (y_low, y_high)
high = max(range(len(candidates)), key=lambda k: (candidates[k][2], -k))
low = min(range(len(candidates)), key=lambda k: (candidates[k][2], k))
extreme = lambda c: {"x": c[0], "y": c[1], "z": c[2], "edge": edge(c[0], c[1])}
result = {
    "N": n, "missing": missing, "grid": grid, "repeats": repeats,
    "xs": node_x, "ys": node_y, "z": surface, "zMin": z_min, "zMax": z_max,
    "levels": contour_levels(z_min, z_max, levels),
    "highest": extreme(candidates[high]), "lowest": extreme(candidates[low]), "points": points,
}
print(f"{'grid' if grid else 'mesh'} of {len(node_x)} by {len(node_y)}, Z from {z_min} to {z_max}")
print(f"highest {result['highest']}, lowest {result['lowest']}")
print(f"contour levels {result['levels']}")
"#;

/// Whether a column holds at least one number.
fn has_numbers(values: &[CellValue]) -> bool {
    values.iter().any(|cell| matches!(cell, Some(statlab_data::worksheet::Value::Number(v)) if v.is_finite()))
}

/// The run of a contour, surface or wireframe plot: its Python, its meta and the engine's input.
pub fn surface_plot_script(worksheet: &Worksheet, settings: &SurfacePlotSettings, kind: SurfacePlotKind) -> Result<Built, String> {
    if settings.x == settings.y || settings.x == settings.z || settings.y == settings.z {
        return Err("Choose three different columns for Z, Y and X.".to_owned());
    }
    if !(FEWEST_MESH..=MOST_MESH).contains(&settings.mesh) {
        return Err(format!("The mesh must have from {FEWEST_MESH} to {MOST_MESH} nodes a side."));
    }
    if settings.levels > MOST_LEVELS {
        return Err(format!("Give at most {MOST_LEVELS} contour levels."));
    }
    let names: Vec<String> = [settings.x, settings.y, settings.z].iter().map(|&c| variable_name(worksheet, c)).collect();
    let columns: Vec<&[CellValue]> = [settings.x, settings.y, settings.z].iter().map(|&c| values_of(worksheet, c)).collect();
    for (name, column) in names.iter().zip(&columns) {
        if !has_numbers(column) {
            return Err(format!("{name} has no numbers."));
        }
    }
    let title = match kind {
        SurfacePlotKind::Contour => "Contour plot",
        SurfacePlotKind::Surface => "3D surface plot",
        SurfacePlotKind::Wireframe => "3D wireframe plot",
    };
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3.\nimport math\n\nnan = float(\"nan\")\n"
    );
    code.push_str(&format!(
        "\n# The mesh's nodes along each side (for data not on a grid) and the contour levels (0 for round values).\nmesh = {}\nlevels = {}\n",
        settings.mesh, settings.levels
    ));
    for ((variable, name), column) in ["x", "y", "z"].iter().zip(&names).zip(&columns) {
        code.push_str(&format!(
            "\n# {} (nan marks a missing value).\n{variable} = [\n{}\n]\n",
            json_texts(std::slice::from_ref(name)),
            python_values(column)
        ));
    }
    code.push_str(CODE);
    let input = json!({
        "x": engine_values(columns[0]),
        "y": engine_values(columns[1]),
        "z": engine_values(columns[2]),
        "mesh": settings.mesh,
        "levels": settings.levels,
    });
    let meta = json!({
        "kind": kind.key(),
        "x": names[0],
        "y": names[1],
        "z": names[2],
        "mesh": settings.mesh,
        "levels": settings.levels,
        "decimals": data_decimals(columns.iter().flat_map(|column| column.iter())),
    });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A plain name as a message.
fn name(text: &Value) -> Value {
    m("anomName", &[("name", text.clone())])
}

/// A contour, surface or wireframe plot result, from the engine's output and the builder's meta.
pub fn read_surface_plot(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let kind = match meta["kind"].as_str()? {
        "contour" => SurfacePlotKind::Contour,
        "surface" => SurfacePlotKind::Surface,
        "wireframe" => SurfacePlotKind::Wireframe,
        _ => return None,
    };
    let (x, y, z) = (json!(meta["x"].as_str()?), json!(meta["y"].as_str()?), json!(meta["z"].as_str()?));
    let names = [("x", x.clone()), ("y", y.clone()), ("z", z.clone())];
    let grid = value["grid"].as_bool()?;
    let xs = value["xs"].as_array()?;
    let ys = value["ys"].as_array()?;
    let levels = value["levels"].as_array()?;
    let n = value["N"].as_u64()?;
    let repeats = value["repeats"].as_u64()?;
    let (high, low) = (&value["highest"], &value["lowest"]);

    let mut tables = vec![table(
        p("svGridCaption"),
        &[
            (p("testN"), "count"),
            (p("svDrawnFrom"), "text"),
            (m("svValuesOf", &[("name", x.clone())]), "count"),
            (m("svValuesOf", &[("name", y.clone())]), "count"),
            (p("svRepeated"), "count"),
        ],
        vec![vec![
            json!(n),
            if grid { p("svOnGrid") } else { m("svOnMesh", &[("m", json!(meta["mesh"].as_u64()?.to_string()))]) },
            json!(xs.len()),
            json!(ys.len()),
            json!(repeats),
        ]],
    )];
    let edge = |point: &Value| p(if point["edge"].as_bool() == Some(true) { "svYes" } else { "svNo" });
    tables.push(table(
        m("svExtremesCaption", &[("z", z.clone())]),
        &[(p("svPoint"), "text"), (name(&x), "sig6"), (name(&y), "sig6"), (name(&z), "sig6"), (p("svOnEdge"), "text")],
        vec![
            vec![p("svHighest"), high["x"].clone(), high["y"].clone(), high["z"].clone(), edge(high)],
            vec![p("svLowest"), low["x"].clone(), low["y"].clone(), low["z"].clone(), edge(low)],
            vec![p("svDifference"), Value::Null, Value::Null, difference(high, low), json!("")],
        ],
    ));
    if kind != SurfacePlotKind::Wireframe && !levels.is_empty() {
        tables.push(table(
            p("svLevelsCaption"),
            &[(p("svLevel"), "count"), (name(&z), "sig6")],
            levels.iter().enumerate().map(|(i, level)| vec![json!(i + 1), level.clone()]).collect(),
        ));
    }

    let mut readings = Vec::new();
    readings.push(if grid {
        let mut values = names.to_vec();
        values.extend([("nx", json!(xs.len().to_string())), ("ny", json!(ys.len().to_string()))]);
        m("svReadGrid", &values)
    } else {
        let mut values = names.to_vec();
        values.extend([("n", json!(n.to_string())), ("m", json!(meta["mesh"].as_u64()?.to_string()))]);
        m("svReadMesh", &values)
    });
    if repeats > 0 {
        readings.push(m("svReadRepeats", &[("count", json!(repeats.to_string())), ("x", x.clone()), ("y", y.clone())]));
    }
    if high["z"] == low["z"] {
        readings.push(m("svReadFlat", &[("z", z.clone()), ("value", num("sig6", &high["z"]))]));
    } else {
        for (key, point, edge_key) in [("svReadHighest", high, "svReadHighEdge"), ("svReadLowest", low, "svReadLowEdge")] {
            let mut values = names.to_vec();
            values.extend([("value", num("sig6", &point["z"])), ("xv", num("sig6", &point["x"])), ("yv", num("sig6", &point["y"]))]);
            readings.push(m(key, &values));
            if point["edge"].as_bool() == Some(true) {
                readings.push(p(edge_key));
            }
        }
    }
    match value["missing"].as_u64().unwrap_or(0) {
        0 => {}
        1 => readings.push(m("svReadMissingOne", &names)),
        count => {
            let mut values = names.to_vec();
            values.push(("count", json!(count.to_string())));
            readings.push(m("svReadMissing", &values));
        }
    }

    let (title_key, key_key) = match kind {
        SurfacePlotKind::Contour => ("svContourTitle", if grid { "svContourKey" } else { "svContourKeyPoints" }),
        SurfacePlotKind::Surface => ("svSurfaceTitle", "svSurfaceKey"),
        SurfacePlotKind::Wireframe => ("svWireframeTitle", "svWireframeKey"),
    };
    let surface = json!({
        "title": m(title_key, &names),
        "xTitle": name(&x),
        "yTitle": name(&y),
        "zTitle": name(&z),
        "kind": kind.key(),
        "xs": xs,
        "ys": ys,
        "z": value["z"],
        "levels": if kind == SurfacePlotKind::Wireframe { json!([]) } else { json!(levels) },
        "points": if kind == SurfacePlotKind::Contour { value["points"].clone() } else { json!([]) },
        "key": m(key_key, &names),
    });
    let mut terms = vec![("svGridTerm", "glossarySvGrid")];
    if kind == SurfacePlotKind::Contour {
        terms.insert(0, ("svContourTerm", "glossarySvContour"));
    }
    if !grid {
        terms.push(("svInterpolationTerm", "glossarySvInterpolation"));
    }
    let (plain, details) = crate::views::plain::surface_plots::surface_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": kind.command(),
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "surfaces": [surface],
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
