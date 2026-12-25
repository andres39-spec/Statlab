//! Cluster observations and Cluster variables (P9), held to scripts/references/cluster.py (mpmath at
//! 50 digits): Johnson and Wichern's five objects (Examples 12.3 and 12.5), the Learn article's
//! extrusion dies, the coffees of Help › Examples, every linkage with every distance, and the
//! edges (missing values, identical observations, the fewest rows, a billion off, near 1e±150).

use serde_json::{Value, json};
use statlab_engine::cluster::{ObservationsInput, VariablesInput, amalgamate, cluster_observations, cluster_variables, leaf_order};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/cluster.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest size of each key's numbers in the reference, the scale a number that is 0 in exact
/// arithmetic (a centroid of standardized values, a cluster of one) is held against.
fn scales(path: &str, value: &Value, out: &mut std::collections::HashMap<String, f64>) {
    match value {
        Value::Object(map) => map.iter().for_each(|(key, value)| scales(key, value, out)),
        Value::Array(items) => items.iter().for_each(|item| scales(path, item, out)),
        Value::Number(number) => {
            let entry = out.entry(path.to_owned()).or_insert(0.0);
            *entry = entry.max(number.as_f64().unwrap().abs());
        }
        _ => {}
    }
}

fn worst(
    standardized: bool,
    path: &str,
    key: &str,
    got: &Value,
    expected: &Value,
    scale: &std::collections::HashMap<String, f64>,
    out: &mut (f64, String),
) {
    match expected {
        Value::Object(map) => {
            for (k, value) in map {
                worst(standardized, &format!("{path}.{k}"), k, &got[k.as_str()], value, scale, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {got} against {expected}"));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(standardized, &format!("{path}[{i}]"), key, &got[i], item, scale, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let floor = match key {
                "similarity" => 100.0,
                "centroids" | "grand" if standardized => 1.0,
                "correlations" => 1.0,
                _ => scale.get(key).copied().unwrap_or(0.0),
            };
            let gap = (have - want).abs() / want.abs().max(floor).max(1e-300);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        _ => {}
    }
}

fn run(case: &Value) -> Value {
    let input = case["input"].clone();
    match case["command"].as_str().unwrap() {
        "observations" => cluster_observations(&serde_json::from_value::<ObservationsInput>(input).unwrap()).unwrap(),
        "variables" => cluster_variables(&serde_json::from_value::<VariablesInput>(input).unwrap()).unwrap(),
        _ => {
            let rows: Vec<Vec<f64>> = serde_json::from_value(input["distances"].clone()).unwrap();
            let n = rows.len();
            // The lower triangle, row by row, as the condensed upper one: d(i, j) for i < j.
            let d: Vec<f64> = (0..n).flat_map(|i| rows[i + 1..].iter().map(move |row| row[i])).collect();
            let dmax = d.iter().copied().fold(0.0f64, f64::max);
            let joins = amalgamate(n, d, input["linkage"].as_str().unwrap());
            json!({
                "steps": joins.iter().map(|j| json!({
                    "joined": [j.a + 1, j.b + 1],
                    "distance": j.distance,
                    "similarity": 100.0 * (1.0 - j.distance / dmax),
                    "size": j.size,
                })).collect::<Vec<_>>(),
                "order": leaf_order(n, &joins).into_iter().map(|i| i + 1).collect::<Vec<_>>(),
            })
        }
    }
}

#[test]
fn every_reference_case() {
    let mut failures = Vec::new();
    for case in cases() {
        let got = run(&case);
        let mut scale = std::collections::HashMap::new();
        scales("", &case["expected"], &mut scale);
        let mut out = (0.0, String::new());
        worst(case["input"]["standardize"] == true, "", "", &got, &case["expected"], &scale, &mut out);
        if out.0 > 1e-12 {
            failures.push(format!("{}: {:.1e} at {}", case["name"], out.0, out.1));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn case(name: &str) -> Value {
    cases().into_iter().find(|c| c["name"] == name).unwrap()
}

#[test]
fn johnson_and_wichern() {
    let single = run(&case("Johnson and Wichern, Example 12.3 (single linkage)"));
    let heights: Vec<f64> = single["steps"].as_array().unwrap().iter().map(|s| s["distance"].as_f64().unwrap()).collect();
    assert_eq!(heights, [2.0, 3.0, 5.0, 6.0]);
    let complete = run(&case("Johnson and Wichern, Example 12.5 (complete linkage)"));
    let heights: Vec<f64> = complete["steps"].as_array().unwrap().iter().map(|s| s["distance"].as_f64().unwrap()).collect();
    assert_eq!(heights, [2.0, 5.0, 9.0, 11.0]);
    assert_eq!(complete["steps"][1]["joined"], json!([2, 4]));
}

/// The Learn article's dies, to every digit it prints.
#[test]
fn the_extrusion_dies() {
    let got = run(&case("The extrusion dies (the Learn article)"));
    let joins: Vec<String> = got["steps"].as_array().unwrap().iter().map(|s| format!("{:.3}", s["distance"].as_f64().unwrap())).collect();
    assert_eq!(joins, ["0.382", "0.683", "0.698", "0.874", "1.244", "2.041", "3.193"]);
    assert_eq!(got["clusters"], json!([[1, 3, 5], [2, 6, 7], [4, 8]]));
    // Each printed number is the engine's rounded to the printed digits, halves rounded up as on paper.
    let prints = |value: &Value, printed: f64, decimals: i32| {
        let v = value.as_f64().unwrap();
        let unit = 10f64.powi(-decimals);
        assert!((v - printed).abs() <= unit / 2.0 * (1.0 + 1e-9), "{v} does not print as {printed}");
    };
    for (k, printed) in [[0.040, 0.90, 414.0], [0.081, 1.10, 458.0], [0.115, 1.62, 381.0]].iter().enumerate() {
        prints(&got["means"][k][0], printed[0], 3);
        prints(&got["means"][k][1], printed[1], 2);
        prints(&got["means"][k][2], printed[2], 0);
    }
    for (j, (mean, sd)) in [(0.0739, 0.0328), (1.155, 0.326), (422.0, 33.4)].into_iter().enumerate() {
        let decimals = [4, 3, 1][j];
        prints(&got["grandMeans"][j], mean, decimals);
        prints(&got["sds"][j], sd, decimals);
    }
    // The similarity levels the article quotes, from the first join to the last.
    let steps = got["steps"].as_array().unwrap();
    prints(&steps[0]["similarity"], 89.9034, 4);
    prints(&steps[6]["similarity"], 15.4993, 4);
}

fn observations(columns: Value, extra: Value) -> Result<Value, String> {
    let mut input = json!({"columns": columns, "standardize": false, "distance": "euclidean", "linkage": "single", "partition": "clusters", "clusters": 1});
    for (k, v) in extra.as_object().unwrap() {
        input[k] = v.clone();
    }
    cluster_observations(&serde_json::from_value(input).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn refusals() {
    let flat = json!([[1.0, 2.0, 3.0], [4.0, 4.0, 4.0]]);
    let e = observations(flat.clone(), json!({"standardize": true})).unwrap_err();
    assert!(e.contains("column 2"), "{e}");
    assert!(observations(flat.clone(), json!({"distance": "pearson"})).is_err());
    assert!(observations(flat, json!({})).is_ok());
    assert!(observations(json!([[1.0], [2.0]]), json!({})).is_err());
    assert!(observations(json!([[1.0, null], [2.0, 3.0]]), json!({})).is_err());
    assert!(observations(json!([[1.0, 2.0, 3.0]]), json!({})).is_err());
    assert!(observations(json!([[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]]), json!({"clusters": 4})).is_err());
    assert!(observations(json!([[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]]), json!({"clusters": 1.5})).is_err());
    assert!(observations(json!([[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]]), json!({"linkage": "nearest"})).is_err());
    assert!(observations(json!([[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]]), json!({"partition": "similarity"})).is_err());
    assert!(observations(json!([[1e308, -1e308, 0.0], [1.0, 2.0, 3.0]]), json!({"distance": "squaredEuclidean"})).is_err());
    let flat = VariablesInput {
        columns: vec![vec![Some(1.0), Some(2.0)], vec![Some(3.0), Some(3.0)]],
        distance: "correlation".into(),
        linkage: "single".into(),
        partition: "clusters".into(),
        clusters: 1.0,
        similarity: None,
    };
    assert!(cluster_variables(&flat).is_err());
}

/// The final partition by similarity stops at the first join below the level, even when a later
/// join (centroid or median linkage) comes back above it.
#[test]
fn partition_by_similarity_stops_at_the_first_join_below() {
    let got =
        observations(json!([[0.0, 1.0, 5.0, 6.0, 20.0], [0.0, 0.0, 0.0, 0.0, 0.0]]), json!({"partition": "similarity", "similarity": 90}))
            .unwrap();
    assert_eq!(got["done"], 2);
    assert_eq!(got["clusters"], json!([[1, 2], [3, 4], [5]]));
}

/// Two thousand observations, the most, in well under a few seconds.
#[test]
fn two_thousand_observations() {
    let mut state = 1u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / (1u64 << 53) as f64
    };
    let columns: Vec<Vec<f64>> = (0..3).map(|_| (0..2000).map(|_| next()).collect()).collect();
    let start = std::time::Instant::now();
    let got = observations(json!(columns), json!({"linkage": "average", "distance": "squaredEuclidean", "clusters": 5})).unwrap();
    assert_eq!(got["steps"].as_array().unwrap().len(), 1999);
    assert!(start.elapsed().as_secs_f64() < 30.0);
}

/// The Learn article on clustering variables: eight extrusion signals from their correlations, by
/// average linkage on 1 − |r| (similarity 100(1 − d), since d_max = 1) and, for its last
/// paragraph, on 1 − r.
#[test]
fn the_extrusion_signals() {
    let r = [
        [1.0, 0.81, 0.65, -0.03, -0.23, 0.01, 0.12, -0.02],
        [0.81, 1.0, 0.65, -0.05, -0.24, 0.08, 0.16, -0.14],
        [0.65, 0.65, 1.0, 0.15, 0.02, 0.21, 0.05, -0.11],
        [-0.03, -0.05, 0.15, 1.0, 0.84, 0.86, 0.35, -0.17],
        [-0.23, -0.24, 0.02, 0.84, 1.0, 0.79, 0.26, -0.07],
        [0.01, 0.08, 0.21, 0.86, 0.79, 1.0, 0.38, -0.19],
        [0.12, 0.16, 0.05, 0.35, 0.26, 0.38, 1.0, -0.69],
        [-0.02, -0.14, -0.11, -0.17, -0.07, -0.19, -0.69, 1.0],
    ];
    let condensed = |f: fn(f64) -> f64| -> Vec<f64> { (0..8).flat_map(|i| ((i + 1)..8).map(move |j| f(r[i][j]))).collect() };
    let joins = amalgamate(8, condensed(|r| 1.0 - r.abs()), "average");
    let printed: Vec<String> = joins.iter().map(|j| format!("{:.3}", j.distance)).collect();
    assert_eq!(printed, ["0.140", "0.185", "0.190", "0.310", "0.350", "0.763", "0.892"]);
    let similarity: Vec<String> = joins.iter().map(|j| format!("{:.1}", 100.0 * (1.0 - j.distance))).collect();
    assert_eq!(similarity, ["86.0", "81.5", "81.0", "69.0", "65.0", "23.7", "10.8"]);
    // Speed and output first, then motor load joins them (the average of 1 − 0.84 and 1 − 0.79).
    assert_eq!((joins[0].a, joins[0].b), (3, 5));
    assert_eq!(joins[1].b, 4);
    // On 1 − r, die pressure and screen age are 1.69 apart, and screen age joins last, alone.
    let signed = amalgamate(8, condensed(|r| 1.0 - r), "average");
    assert_eq!(signed.last().map(|j| j.b), Some(7));
}

/// The joins as `amalgamate` found them before the P9 gate review, searching again every row whose
/// nearest item joined: the result must not change by a bit.
fn amalgamate_plainly(n: usize, mut d: Vec<f64>, linkage: &str) -> Vec<statlab_engine::cluster::Join> {
    use statlab_engine::cluster::{Join, TIE, lance_williams};
    let at = |i: usize, j: usize| {
        let (i, j) = if i < j { (i, j) } else { (j, i) };
        i * (2 * n - i - 1) / 2 + (j - i - 1)
    };
    let dmax = d.iter().copied().fold(0.0f64, f64::max);
    let mut active = vec![true; n];
    let mut size = vec![1usize; n];
    let mut joins = Vec::new();
    for _ in 1..n {
        let mut smallest = f64::INFINITY;
        for i in 0..n {
            for j in i + 1..n {
                if active[i] && active[j] {
                    smallest = smallest.min(d[at(i, j)]);
                }
            }
        }
        let cut = smallest + TIE * dmax;
        let (a, b) =
            (0..n).filter(|&i| active[i]).find_map(|i| (i + 1..n).find(|&j| active[j] && d[at(i, j)] <= cut).map(|j| (i, j))).unwrap();
        let dab = d[at(a, b)];
        let (na, nb) = (size[a] as f64, size[b] as f64);
        for j in 0..n {
            if active[j] && j != a && j != b {
                d[at(a, j)] = lance_williams(linkage, d[at(a, j)], d[at(b, j)], dab, na, nb, size[j] as f64);
            }
        }
        active[b] = false;
        size[a] += size[b];
        joins.push(Join { a, b, distance: dab, size: size[a] });
    }
    joins
}

/// The search for the closest pair keeps every join, tie and distance, bit for bit, on random
/// points with many repeats and ties, by every linkage.
#[test]
fn the_closest_pair_as_before() {
    let mut state = 3u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as usize
    };
    for trial in 0..60 {
        let n = 2 + next() % 60;
        let levels = 1 + next() % 5;
        let points: Vec<[f64; 2]> = (0..n).map(|_| [(next() % levels) as f64, (next() % levels) as f64 * 0.5]).collect();
        let d: Vec<f64> = (0..n)
            .flat_map(|i| {
                let points = &points;
                (i + 1..n).map(move |j| ((points[i][0] - points[j][0]).powi(2) + (points[i][1] - points[j][1]).powi(2)).sqrt())
            })
            .collect();
        for linkage in statlab_engine::cluster::LINKAGES {
            assert_eq!(amalgamate(n, d.clone(), linkage), amalgamate_plainly(n, d.clone(), linkage), "trial {trial}, {linkage}");
        }
    }
}

/// Two thousand observations that are nearly all the same row, or two 0/1 columns: 7.8 s and 2.0 s
/// at the P9 gate review, since every row whose nearest item joined was searched again.
#[test]
fn two_thousand_repeated_observations() {
    let same: Vec<Vec<f64>> = (0..3).map(|c| (0..2000).map(|i| if i == 1500 { 5.0 + c as f64 } else { 1.0 }).collect()).collect();
    let mut state = 9u64;
    let mut bit = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 63) as f64
    };
    let bits: Vec<Vec<f64>> = (0..2).map(|_| (0..2000).map(|_| bit()).collect()).collect();
    for (name, columns) in [("repeated", same), ("0/1", bits)] {
        for linkage in ["single", "complete", "average", "ward"] {
            let start = std::time::Instant::now();
            let got = observations(json!(columns), json!({"linkage": linkage, "clusters": 2})).unwrap();
            let took = start.elapsed().as_secs_f64();
            eprintln!("{name}, {linkage}: {took:.2} s");
            assert_eq!(got["steps"].as_array().unwrap().len(), 1999);
            assert!(took < 10.0, "{name}, {linkage}: {took} s");
        }
    }
}

/// Fifty variables of 100,000 rows, the most: 4.4 s at the P9 gate review, its correlations summed
/// one pair at a time.
#[test]
fn fifty_variables_of_the_most_rows() {
    let mut state = 5u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / (1u64 << 53) as f64
    };
    let columns: Vec<Vec<Option<f64>>> = (0..50).map(|_| (0..100_000).map(|_| Some(next())).collect()).collect();
    let input = VariablesInput {
        columns,
        distance: "correlation".into(),
        linkage: "average".into(),
        partition: "clusters".into(),
        clusters: 3.0,
        similarity: None,
    };
    let start = std::time::Instant::now();
    let got = cluster_variables(&input).unwrap();
    let took = start.elapsed().as_secs_f64();
    eprintln!("50 variables × 100,000 rows: {took:.2} s");
    assert_eq!(got["steps"].as_array().unwrap().len(), 49);
    assert!(took < 60.0, "{took} s");
}
