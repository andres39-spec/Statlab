//! Stat › Multivariate › Cluster observations and Cluster variables (P9): the Show-code Python that
//! computes them step for step as the Rust engine does (statlab-engine's `cluster.rs`), the same
//! data for the engine, and the reader that turns the engine's output into a "test" result: the
//! amalgamation steps, the final partition and the dendrogram.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The most columns either command takes, as the engine's.
pub const MOST_COLUMNS: usize = 50;
/// The most observations Cluster observations takes, as the engine's.
pub const MOST_OBSERVATIONS: usize = 2000;
/// The most observations whose cluster the result lists one by one.
pub const MOST_LISTED: usize = 500;

/// The settings as the builder takes them. Cluster variables leaves `labels` and `standardize`
/// alone, and its distance is "correlation" or "absolute".
#[derive(Clone, Debug, PartialEq)]
pub struct ClusterSettings {
    pub variables: bool,
    pub columns: Vec<usize>,
    pub labels: Option<usize>,
    pub standardize: bool,
    pub distance: String,
    pub linkage: String,
    /// "clusters" or "similarity".
    pub partition: String,
    pub clusters: f64,
    pub similarity: Option<f64>,
}

/// The Python that joins items by their distances and orders them as the dendrogram draws them, for
/// the heatmap and the correlogram, which order their lines by average linkage.
pub(super) fn ordering_code() -> String {
    let from = CODE.find("def lance_williams").unwrap_or(0);
    let to = CODE.find("def similarity_of").unwrap_or(CODE.len());
    format!(
        "TIE = 1e-12  # distances within this share of the largest of the smallest count as tied\nlinkage = \"average\"\n\n\n{}\n",
        CODE[from..to].trim_end()
    )
}

const CODE: &str = r#"
TIE = 1e-12  # distances within this share of the largest of the smallest count as tied


def fsum(values):
    return math.fsum(values)


def exponent(values):
    """The power of two that brings the largest of the values into [1, 2)."""
    largest = max((abs(v) for v in values), default=0.0)
    return 0 if largest == 0 else math.floor(math.log2(largest))


def lance_williams(dkj, dlj, dkl, nk, nl, nj):
    """The distance from the new cluster k + l to cluster j (Lance and Williams)."""
    nm = nk + nl
    if linkage == "single":
        return min(dkj, dlj)
    if linkage == "complete":
        return max(dkj, dlj)
    if linkage == "average":
        return (nk * dkj + nl * dlj) / nm
    if linkage == "mcquitty":
        return (dkj + dlj) / 2.0
    if linkage == "centroid":
        return (nk * dkj + nl * dlj) / nm - nk * nl * dkl / (nm * nm)
    if linkage == "median":
        return (dkj + dlj) / 2.0 - dkl / 4.0
    return ((nj + nk) * dkj + (nj + nl) * dlj - nj * dkl) / (nj + nm)


def at(n, i, j):
    if i > j:
        i, j = j, i
    return i * (2 * n - i - 1) // 2 + (j - i - 1)


def amalgamate(n, d):
    """Every join of n items as (a, b, distance, size), a < b, from their condensed distances. The
    closest pair joins; a tie goes to the lowest pair; the new cluster keeps the smaller number.
    Each item keeps a lower bound of its nearest distance to the items after it, with the item that
    gave it, searched again only when it is needed and no longer exact."""
    dmax = max(d, default=0.0)
    tol = TIE * dmax
    active = [True] * n
    size = [1] * n

    def forward(i):
        best, at_j = math.inf, -1
        for j in range(i + 1, n):
            if active[j]:
                v = d[at(n, i, j)]
                if v < best:
                    best, at_j = v, j
        return best, at_j

    def exact(i):
        j = nearest[i][1]
        return j < 0 or (active[j] and d[at(n, i, j)] == nearest[i][0])

    nearest = [forward(i) for i in range(n)]
    joins = []
    for _ in range(1, n):
        while True:
            i = min((i for i in range(n) if active[i]), key=lambda i: nearest[i][0])
            if exact(i):
                break
            nearest[i] = forward(i)
        cut = nearest[i][0] + tol
        pair = None
        for i in range(n):
            if not active[i] or nearest[i][0] > cut:
                continue
            if not exact(i):
                nearest[i] = forward(i)
                if nearest[i][0] > cut:
                    continue
            for j in range(i + 1, n):
                if active[j] and d[at(n, i, j)] <= cut:
                    pair = (i, j)
                    break
            if pair:
                break
        a, b = pair
        dab = d[at(n, a, b)]
        na, nb = float(size[a]), float(size[b])
        for j in range(n):
            if active[j] and j != a and j != b:
                d[at(n, a, j)] = lance_williams(d[at(n, a, j)], d[at(n, b, j)], dab, na, nb, float(size[j]))
        active[b] = False
        size[a] += size[b]
        joins.append((a, b, dab, size[a]))
        nearest[a] = forward(a)
        for i in range(a):
            if active[i] and d[at(n, i, a)] < nearest[i][0]:
                nearest[i] = (d[at(n, i, a)], a)
    return joins


def leaf_order(n, joins):
    """The dendrogram's order: from the last join down, the smaller-numbered cluster on the left."""
    nodes = [("leaf", i) for i in range(n)]
    holder = list(range(n))
    for a, b, _, _ in joins:
        nodes.append(("join", holder[a], holder[b]))
        holder[a] = len(nodes) - 1
    out, stack = [], [len(nodes) - 1]
    while stack:
        node = nodes[stack.pop()]
        if node[0] == "leaf":
            out.append(node[1])
        else:
            stack += [node[2], node[1]]
    return out


def similarity_of(distance, dmax):
    return 100.0 if dmax == 0 else 100.0 * (1.0 - distance / dmax)


def steps_done(n, similarities):
    if partition == "clusters":
        if clusters != int(clusters) or clusters < 1:
            raise ValueError("The final partition's number of clusters is a whole number, 1 or more.")
        if clusters > n:
            raise ValueError(f"The final partition asks for {clusters} clusters, but only {n} items have every value.")
        return n - int(clusters)
    if similarity is None:
        raise ValueError("Give the final partition's similarity level.")
    done = 0
    while done < len(similarities) and similarities[done] >= similarity:
        done += 1
    return done


def final_clusters(n, joins, done):
    group = {i: [i] for i in range(n)}
    for a, b, _, _ in joins[:done]:
        group[a] = group[a] + group.pop(b)
    return [sorted(group[i]) for i in sorted(group)]


def steps_of(joins, ids, scale, dmax):
    steps, sims = [], []
    for step, (a, b, dist, size) in enumerate(joins):
        s = similarity_of(dist, dmax)
        sims.append(s)
        steps.append({"joined": [ids[a], ids[b]], "distance": scale(dist), "similarity": s, "clusters": len(ids) - step - 1, "size": size})
    return steps, sims


if linkage not in ("single", "complete", "average", "centroid", "median", "mcquitty", "ward"):
    raise ValueError("The linkage is single, complete, average, centroid, median, McQuitty or Ward.")
if not 2 <= len(columns) <= 50:
    raise ValueError("Clustering takes 2 to 50 columns.")
# The rows with a value in every column; the others are left out.
used = [i for i in range(len(columns[0])) if all(c[i] is not None for c in columns)]
left_out = [i for i in range(len(columns[0])) if i not in used]
n, p = len(used), len(columns)
if n < 2:
    raise ValueError("Clustering needs at least 2 rows with a value in every column.")


class Column:
    """A column's departures from its first value (for distances), its mean, and its departures from
    the mean in units of a power of two (exact), so values a billion off keep their digits."""

    def __init__(self, values):
        self.first = values[0]
        self.shifted = [x - self.first for x in values]
        self.mean_shift = fsum(self.shifted) / len(values)
        deviations = [u - self.mean_shift for u in self.shifted]
        self.power = exponent(deviations)
        self.spread = any(dv != 0 for dv in deviations)
        self.scaled = [math.ldexp(dv, -self.power) for dv in deviations]


cols = [Column([c[i] for i in used]) for c in columns]
"#;

const OBSERVATIONS: &str = r#"
def distance(a, b):
    if distance_kind == "manhattan":
        total = 0.0
        for x, y in zip(a, b):
            total += abs(x - y)
        return total
    total = 0.0
    for x, y in zip(a, b):
        total += (x - y) * (x - y)
    return total if distance_kind in ("squaredEuclidean", "squaredPearson") else math.sqrt(total)


if n > 2000:
    raise ValueError(f"Cluster observations takes at most 2000 observations; these data have {n}.")
pearson = distance_kind in ("pearson", "squaredPearson")
for j, c in enumerate(cols):
    if (standardize or pearson) and not c.spread:
        raise ValueError(f"Column {j + 1} has one value in every row used.")
# The standardized values, each column's deviations over its standard deviation (n − 1).
z = []
for c in cols:
    sd = math.sqrt(fsum(dv * dv for dv in c.scaled) / (n - 1))
    # A column with one value is standardized only when it is not used.
    z.append([dv / sd for dv in c.scaled] if sd > 0 else [math.nan] * n)
# The data's own departures, every column in units of one power of two.
raw_power = exponent([u for c in cols for u in c.shifted])
raw = [[math.ldexp(u, -raw_power) for u in c.shifted] for c in cols]
clustered = z if standardize else raw
measured = z if pearson else clustered
points = [[measured[j][i] for j in range(p)] for i in range(n)]
d = [distance(points[i], points[j]) for i in range(n) for j in range(i + 1, n)]
unit_power = 0 if (pearson or standardize) else raw_power
squared = distance_kind.startswith("squared")


def scale_d(v):
    return math.ldexp(math.ldexp(v, unit_power), unit_power) if squared else math.ldexp(v, unit_power)


dmax = max(d)
if not math.isfinite(dmax) or not math.isfinite(scale_d(dmax)):
    raise ValueError("The values are too far apart to measure distances between them.")
joins = amalgamate(n, list(d))
ids = [i + 1 for i in used]
steps, sims = steps_of(joins, ids, scale_d, dmax)
done = steps_done(n, sims)
groups = final_clusters(n, joins, done)


def mean_of(coords, members, j):
    return fsum(coords[j][i] for i in members) / len(members)


def clustered_value(j, v):
    return v if standardize else cols[j].first + math.ldexp(v, raw_power)


def wss_unit(v):
    return v if standardize else math.ldexp(math.ldexp(v, raw_power), raw_power)


stats, centroids, means, measured_centroids = [], [], [], []
for members in groups:
    c = [mean_of(clustered, members, j) for j in range(p)]
    cm = [mean_of(measured, members, j) for j in range(p)]
    wss = fsum((clustered[j][i] - c[j]) * (clustered[j][i] - c[j]) for i in members for j in range(p))
    dists = [scale_d(distance(points[i], cm)) for i in members]
    stats.append({"size": len(members), "wss": wss_unit(wss), "average": fsum(dists) / len(dists), "maximum": max(dists)})
    centroids.append([clustered_value(j, c[j]) for j in range(p)])
    means.append([cols[j].first + math.ldexp(mean_of(raw, members, j), raw_power) for j in range(p)])
    measured_centroids.append(cm)
everyone = list(range(n))
result = {
    "n": n,
    "leftOut": left_out,
    "dMax": scale_d(dmax),
    "steps": steps,
    "done": done,
    "clusters": [[ids[i] for i in g] for g in groups],
    "stats": stats,
    "centroids": centroids,
    "grand": [clustered_value(j, mean_of(clustered, everyone, j)) for j in range(p)],
    "means": means,
    "grandMeans": [c.first + c.mean_shift for c in cols],
    "between": [[scale_d(distance(a, b)) for b in measured_centroids] for a in measured_centroids],
    "order": [ids[i] for i in leaf_order(n, joins)],
    "sds": [math.ldexp(math.sqrt(fsum(dv * dv for dv in c.scaled) / (n - 1)), c.power) for c in cols],
    "monotone": all(joins[k + 1][2] >= joins[k][2] for k in range(len(joins) - 1)),
}
"#;

const VARIABLES: &str = r#"
for j, c in enumerate(cols):
    if not c.spread:
        raise ValueError(f"Column {j + 1} has one value in every row used.")
# Pearson's correlations, from the deviations in units of a power of two.
squares = [fsum(dv * dv for dv in c.scaled) for c in cols]
r = [[1.0] * p for _ in range(p)]
for i in range(p):
    for j in range(i + 1, p):
        sxy = fsum(a * b for a, b in zip(cols[i].scaled, cols[j].scaled))
        r[i][j] = r[j][i] = max(-1.0, min(1.0, sxy / math.sqrt(squares[i] * squares[j])))
absolute = distance_kind == "absolute"
d = [1.0 - (abs(r[i][j]) if absolute else r[i][j]) for i in range(p) for j in range(i + 1, p)]
dmax = 1.0 if absolute else 2.0
joins = amalgamate(p, d)
ids = list(range(1, p + 1))
steps, sims = steps_of(joins, ids, lambda v: v, dmax)
done = steps_done(p, sims)
groups = final_clusters(p, joins, done)
result = {
    "n": n,
    "leftOut": left_out,
    "dMax": dmax,
    "correlations": r,
    "steps": steps,
    "done": done,
    "clusters": [[i + 1 for i in g] for g in groups],
    "order": [i + 1 for i in leaf_order(p, joins)],
    "monotone": all(joins[k + 1][2] >= joins[k][2] for k in range(len(joins) - 1)),
}
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// A cell's text, for an observation's label.
fn cell_text(worksheet: &Worksheet, column: usize, row: usize) -> Option<String> {
    match values_of(worksheet, column).get(row)?.as_ref()? {
        statlab_data::worksheet::Value::Number(x) => Some(js::number_to_string(*x)),
        statlab_data::worksheet::Value::Text(text) => Some(text.clone()),
    }
}

/// The run of Cluster observations or Cluster variables: its Python, its meta and the engine's input.
pub fn cluster_script(worksheet: &Worksheet, settings: &ClusterSettings) -> Result<Built, String> {
    let command = if settings.variables { "Cluster variables" } else { "Cluster observations" };
    if !(2..=MOST_COLUMNS).contains(&settings.columns.len()) {
        return Err(format!("{command} takes 2 to {MOST_COLUMNS} columns."));
    }
    let rows = settings.columns.iter().map(|&c| values_of(worksheet, c).len()).max().unwrap_or(0);
    let columns: Vec<Vec<Option<f64>>> = settings
        .columns
        .iter()
        .map(|&c| {
            let values = values_of(worksheet, c);
            (0..rows).map(|i| values.get(i).and_then(finite)).collect()
        })
        .collect();
    if !settings.variables && rows > 100_000 {
        return Err(format!("{command} takes at most 100000 rows."));
    }
    let names: Vec<String> = settings.columns.iter().map(|&c| variable_name(worksheet, c)).collect();
    let labels: Vec<String> = (0..rows)
        .map(|i| {
            settings.labels.filter(|_| !settings.variables).and_then(|c| cell_text(worksheet, c, i)).unwrap_or_else(|| (i + 1).to_string())
        })
        .collect();
    let title = command;
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3.\nimport math\n\n# The columns ({}), each a list of its rows; None where a value is missing.\ncolumns = [\n{}\n]\n",
        names.join(", "),
        columns
            .iter()
            .map(|c| format!("    [{}],", c.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", ")))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    if settings.variables {
        code.push_str(&format!(
            "# The distance between variables: \"correlation\" (1 − r) or \"absolute\" (1 − |r|).\ndistance_kind = {}\n",
            json!(settings.distance)
        ));
    } else {
        code.push_str(&format!(
            "# Standardize each column to (x − mean)/s first; the distance: \"euclidean\", \"squaredEuclidean\",\n# \"manhattan\", \"pearson\" or \"squaredPearson\".\nstandardize = {}\ndistance_kind = {}\n",
            if settings.standardize { "True" } else { "False" },
            json!(settings.distance)
        ));
    }
    code.push_str(&format!(
        "# The linkage: \"single\", \"complete\", \"average\", \"centroid\", \"median\", \"mcquitty\" or \"ward\".\nlinkage = {}\n# The final partition: by a number of \"clusters\" or a \"similarity\" level.\npartition = {}\nclusters = {}\nsimilarity = {}\n",
        json!(settings.linkage),
        json!(settings.partition),
        js::number_to_string(settings.clusters),
        number_or_none(settings.similarity),
    ));
    code.push_str(CODE);
    code.push_str(if settings.variables { VARIABLES } else { OBSERVATIONS });
    let mut input = json!({
        "columns": columns,
        "distance": settings.distance,
        "linkage": settings.linkage,
        "partition": settings.partition,
        "clusters": settings.clusters,
        "similarity": settings.similarity,
    });
    if !settings.variables {
        input["standardize"] = json!(settings.standardize);
    }
    let cells = settings.columns.iter().flat_map(|&c| values_of(worksheet, c).iter());
    let meta = json!({
        "kind": if settings.variables { "variables" } else { "observations" },
        "names": names,
        "labels": if settings.variables { Value::Null } else { json!(labels) },
        "labelColumn": settings.labels.filter(|_| !settings.variables).map(|c| variable_name(worksheet, c)),
        "standardize": settings.standardize && !settings.variables,
        "distance": settings.distance,
        "linkage": settings.linkage,
        "partition": settings.partition,
        "clusters": settings.clusters,
        "similarity": settings.similarity,
        "decimals": data_decimals(cells),
    });
    Ok(Built { script: PythonScript { code, packages: Vec::new() }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn ids_of(value: &Value) -> Option<Vec<usize>> {
    value.as_array()?.iter().map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The name of item `id` (from 1): an observation's label or a variable's column name.
pub(crate) fn item_name(meta: &Value, id: usize) -> String {
    let key = if meta["kind"] == "variables" { "names" } else { "labels" };
    meta[key].get(id.wrapping_sub(1)).and_then(Value::as_str).map_or_else(|| id.to_string(), str::to_owned)
}

/// The linkage's name, as a message.
pub(crate) fn linkage_name(linkage: &str) -> Value {
    p(match linkage {
        "single" => "clLinkSingle",
        "complete" => "clLinkComplete",
        "average" => "clLinkAverage",
        "centroid" => "clLinkCentroid",
        "median" => "clLinkMedian",
        "mcquitty" => "clLinkMcquitty",
        _ => "clLinkWard",
    })
}

/// The distance's name, as a message.
pub(crate) fn distance_name(distance: &str) -> Value {
    p(match distance {
        "euclidean" => "clDistEuclidean",
        "squaredEuclidean" => "clDistSquaredEuclidean",
        "manhattan" => "clDistManhattan",
        "pearson" => "clDistPearson",
        "squaredPearson" => "clDistSquaredPearson",
        "absolute" => "clDistAbsolute",
        _ => "clDistCorrelation",
    })
}

/// The dendrogram: the items in the engine's order, each join's nodes by place, each item's final
/// cluster, and the cut between the last join carried out and the next.
fn dendrogram(meta: &Value, value: &Value, groups: &[Vec<usize>]) -> Option<Value> {
    let order = ids_of(&value["order"])?;
    let n = order.len();
    let steps = value["steps"].as_array()?;
    let done = value["done"].as_u64()? as usize;
    let mut holder = std::collections::HashMap::new();
    for (place, id) in order.iter().enumerate() {
        holder.insert(*id, place);
    }
    let mut joins = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        let pair = ids_of(&step["joined"])?;
        let (a, b) = (*pair.first()?, *pair.get(1)?);
        let (left, right) = (*holder.get(&a)?, *holder.get(&b)?);
        joins.push(json!([left, right, step["distance"].as_f64()?]));
        holder.insert(a, n + i);
    }
    let cluster_of: std::collections::HashMap<usize, usize> =
        groups.iter().enumerate().flat_map(|(g, members)| members.iter().map(move |id| (*id, g))).collect();
    let height = |k: usize| steps.get(k).and_then(|s| s["distance"].as_f64());
    let cut = match (done.checked_sub(1).and_then(height), height(done)) {
        (Some(a), Some(b)) => Some((a + b) / 2.0),
        (None, Some(b)) => Some(b / 2.0),
        _ => None,
    };
    let variables = meta["kind"] == "variables";
    Some(json!({
        "title": p(if variables { "clDendrogramVariables" } else { "clDendrogramObservations" }),
        "yTitle": p("clDistanceLevel"),
        "labels": order.iter().map(|id| item_name(meta, *id)).collect::<Vec<_>>(),
        "joins": joins,
        "groups": order.iter().map(|id| cluster_of.get(id).copied().unwrap_or(0)).collect::<Vec<_>>(),
        "cut": cut.filter(|_| groups.len() > 1),
        "key": p(if variables { "clDendrogramKeyVariables" } else { "clDendrogramKey" }),
    }))
}

/// A Cluster observations or Cluster variables result, from the engine's output and the builder's meta.
pub fn read_cluster(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let variables = meta["kind"].as_str()? == "variables";
    let names: Vec<String> = meta["names"].as_array()?.iter().map(|n| n.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let steps = value["steps"].as_array()?;
    let groups: Vec<Vec<usize>> = value["clusters"].as_array()?.iter().map(ids_of).collect::<Option<_>>()?;
    if groups.is_empty() || names.len() < 2 {
        return None;
    }
    let mut tables = Vec::new();
    if variables {
        let r = value["correlations"].as_array()?;
        let mut columns: Vec<(Value, &str)> = vec![(p("clVariable"), "text")];
        columns.extend(names.iter().map(|name| (m("anomName", &[("name", json!(name))]), "sig6")));
        let rows: Vec<Vec<Value>> = names
            .iter()
            .zip(r)
            .map(|(name, row)| {
                let mut cells = vec![json!(name)];
                cells.extend(row.as_array().into_iter().flatten().cloned());
                cells
            })
            .collect();
        if rows.iter().any(|row| row.len() != columns.len()) {
            return None;
        }
        tables.push(table(p("clCorrelations"), &columns, rows));
    }
    // The amalgamation steps.
    let step_rows: Vec<Vec<Value>> = steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let pair = ids_of(&step["joined"]).unwrap_or_default();
            let joined = pair.iter().map(|id| item_name(&meta, *id)).collect::<Vec<_>>().join(", ");
            vec![
                json!(i + 1),
                step["clusters"].clone(),
                step["similarity"].clone(),
                step["distance"].clone(),
                json!(joined),
                json!(pair.first().map(|id| item_name(&meta, *id)).unwrap_or_default()),
                step["size"].clone(),
            ]
        })
        .collect();
    tables.push(table(
        p("clSteps"),
        &[
            (p("clStep"), "count"),
            (p("clClustersLeft"), "count"),
            (p("clSimilarity"), "fixed4"),
            (p("clDistance"), "sig6"),
            (p("clJoined"), "text"),
            (p("clNewCluster"), "text"),
            (p(if variables { "clSizeVariables" } else { "clSize" }), "count"),
        ],
        step_rows,
    ));
    let cluster_name = |g: usize| m("clClusterName", &[("k", json!({ "f": "count", "v": g + 1 }))]);
    if variables {
        let rows: Vec<Vec<Value>> = groups
            .iter()
            .enumerate()
            .map(|(g, members)| {
                vec![
                    cluster_name(g),
                    json!(members.len()),
                    json!(members.iter().map(|id| item_name(&meta, *id)).collect::<Vec<_>>().join(", ")),
                ]
            })
            .collect();
        tables.push(table(
            p("clFinalVariables"),
            &[(p("clCluster"), "text"), (p("clSizeVariables"), "count"), (p("clMembers"), "text")],
            rows,
        ));
    } else {
        let stats = value["stats"].as_array()?;
        let rows: Vec<Vec<Value>> = stats
            .iter()
            .enumerate()
            .map(|(g, s)| vec![cluster_name(g), s["size"].clone(), s["wss"].clone(), s["average"].clone(), s["maximum"].clone()])
            .collect();
        tables.push(table(
            p("clFinal"),
            &[(p("clCluster"), "text"), (p("clSize"), "count"), (p("clWss"), "sig6"), (p("clAverage"), "sig6"), (p("clMaximum"), "sig6")],
            rows,
        ));
        // The centroids, in the units clustered, and the means in the data's units when standardized.
        let by_variable = |caption: &str, key: &str, grand: &str, format: &'static str| -> Value {
            let rows: Vec<Vec<Value>> = names
                .iter()
                .enumerate()
                .map(|(j, name)| {
                    let mut row = vec![json!(name)];
                    row.extend((0..groups.len()).map(|g| value[key][g][j].clone()));
                    row.push(value[grand][j].clone());
                    row
                })
                .collect();
            let mut columns: Vec<(Value, &str)> = vec![(p("clVariable"), "text")];
            columns.extend((0..groups.len()).map(|g| (cluster_name(g), format)));
            columns.push((p("clOverall"), format));
            table(p(caption), &columns, rows)
        };
        let standardized = meta["standardize"].as_bool() == Some(true);
        tables.push(by_variable(if standardized { "clCentroidsStandardized" } else { "clCentroids" }, "centroids", "grand", "sig6"));
        if standardized {
            tables.push(by_variable("clMeans", "means", "grandMeans", "stat"));
        }
        let between = value["between"].as_array()?;
        let mut columns: Vec<(Value, &str)> = vec![(p("clCluster"), "text")];
        columns.extend((0..groups.len()).map(|g| (cluster_name(g), "sig6")));
        let rows: Vec<Vec<Value>> = between
            .iter()
            .enumerate()
            .map(|(g, row)| {
                let mut cells = vec![cluster_name(g)];
                cells.extend(row.as_array().into_iter().flatten().cloned());
                cells
            })
            .collect();
        if groups.len() > 1 {
            tables.push(table(p("clBetween"), &columns, rows));
        }
        // Each observation's cluster, in the worksheet's order.
        let mut members: Vec<(usize, usize)> = groups.iter().enumerate().flat_map(|(g, ids)| ids.iter().map(move |id| (*id, g))).collect();
        members.sort_unstable();
        if members.len() <= MOST_LISTED {
            let rows: Vec<Vec<Value>> = members.iter().map(|(id, g)| vec![json!(item_name(&meta, *id)), cluster_name(*g)]).collect();
            tables.push(table(p("clMembership"), &[(p("clObservation"), "text"), (p("clCluster"), "text")], rows));
        }
    }
    // The readings.
    let mut readings = vec![m(
        if variables { "clReadVariables" } else { "clReadObservations" },
        &[
            ("n", json!({ "f": "count", "v": value["n"] })),
            ("p", json!({ "f": "count", "v": names.len() })),
            ("linkage", linkage_name(meta["linkage"].as_str().unwrap_or("single"))),
            ("distance", distance_name(meta["distance"].as_str().unwrap_or("euclidean"))),
            ("k", json!({ "f": "count", "v": groups.len() })),
        ],
    )];
    let left = value["leftOut"].as_array().map_or(0, Vec::len);
    if left > 0 {
        readings.push(m("clReadLeftOut", &[("count", json!({ "f": "count", "v": left }))]));
    }
    if value["monotone"].as_bool() == Some(false) {
        readings.push(p("clReadInversion"));
    }
    let plot = dendrogram(&meta, &value, &groups)?;
    let (plain, details) = crate::views::plain::cluster::cluster_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": if variables { "stat.multivariate.cluster-variables" } else { "stat.multivariate.cluster-observations" },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "dendrograms": [plot],
        "readings": readings,
        "glossary": glossary(&[("clLinkageTerm", "glossaryClLinkage"), ("clSimilarityTerm", "glossaryClSimilarity"), ("clDendrogramTerm", "glossaryClDendrogram")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
