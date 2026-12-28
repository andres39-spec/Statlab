//! Stat › Quality Tools › Attribute agreement analysis: the Show-code Python that computes it step
//! for step as the Rust engine does (statlab-engine's `attribute_agreement.rs`), the same data for
//! the engine, and the reader that turns the engine's output into a "test" result: the agreement
//! tables with their intervals, Fleiss' kappas, Kendall's coefficients for ordered categories, the
//! disagreements for two categories, and a bar chart of each appraiser's percent matched.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::variable_name;
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_texts, values_of};

/// The settings of an attribute agreement analysis as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeAgreementSettings {
    /// Each rating, a row each.
    pub rating: usize,
    pub sample: usize,
    pub appraiser: usize,
    /// Each sample's known standard rating, if known.
    pub standard: Option<usize>,
    /// Whether the categories are ordered (Kendall's coefficients).
    pub ordered: bool,
    /// The confidence level, a fraction (recipes write it in percent).
    pub level: f64,
}

/// The most samples, ratings of a sample and categories (as the engine takes them).
pub const MOST_SAMPLES: usize = 10_000;
pub const MOST_RATINGS: usize = 1_000;
pub const MOST_CATEGORIES: usize = 100;

const CODE: &str = r#"

A, n, k = len(appraisers), len(samples), len(categories)
m = len(ratings[0][0])  # trials: each appraiser rates each sample m times
alpha = 1 - level


def upper_tail(z):
    """P(Z > z), down into the subnormals: SciPy's ndtr gives 0 past z of about 37.5, where the
    tail is still about 1e-308, so it is taken there from the logarithm of the tail."""
    p = float(special.ndtr(-z))
    return p if p > 0 or not math.isfinite(z) else math.exp(float(special.log_ndtr(-z)))


def interval(x, N):
    """Clopper and Pearson's interval for x matched of N, in percent (one-sided at 0% and 100%)."""
    lower = 0.0 if x == 0 else float(stats.beta.ppf(alpha if x == N else alpha / 2, x, N - x + 1))
    upper = 1.0 if x == N else float(stats.beta.isf(alpha if x == 0 else alpha / 2, x + 1, N - x))
    return 100 * lower, 100 * upper


def agreement(matched, kappa, kendall):
    lower, upper = interval(matched, n)
    return {"inspected": n, "matched": matched, "percent": 100 * matched / n, "lower": lower, "upper": upper,
            "kappa": kappa, "kendall": kendall}


def fleiss(rows):
    """Fleiss' kappa and its variance for each category, then overall (None where undefined).
    rows[s] holds the ratings of sample s; the sums are whole numbers, divided once."""
    mm = len(rows[0])
    nm = len(rows) * mm
    totals, agree, squares = [0] * k, [0] * k, 0
    for row in rows:
        for j in range(k):
            x = row.count(j)
            totals[j] += x
            agree[j] += x * (mm - x)
            squares += x * x
    base = 2 / (nm * (mm - 1))
    out = []
    for j in range(k):
        spread = (mm - 1) * totals[j] * (nm - totals[j])
        out.append(((spread - agree[j] * nm) / spread if spread else None, base))
    q = sum(s * (nm - s) for s in totals)
    if q == 0:
        out.append((None, None))
    else:
        spread = (mm - 1) * q
        cubic = sum(s * (nm - s) * (nm - 2 * s) for s in totals)
        out.append(((spread - (nm * mm - squares) * nm) / spread, base * ((q * q - nm * cubic) / (q * q))))
    return out


def kappa_rows(parts):
    rows = []
    for kappa, var in parts:
        se = None if var is None else math.sqrt(var)
        if kappa is None or not se:
            rows.append({"kappa": kappa, "se": se, "z": None, "p": None})
        else:
            z = kappa / se
            rows.append({"kappa": kappa, "se": se, "z": z, "p": upper_tail(z)})
    return rows


def against_standard(trials):
    """Each trial paired with the standard as two ratings; the kappas averaged, variances over T²."""
    sets = [fleiss([[r, s] for r, s in zip(trial, standard)]) for trial in trials]
    T = len(sets)
    out = []
    for j in range(k + 1):
        kappas, variances = [s[j][0] for s in sets], [s[j][1] for s in sets]
        out.append((None if None in kappas else math.fsum(kappas) / T, None if None in variances else math.fsum(variances) / T**2))
    return kappa_rows(out)


def midranks(values):
    """Twice each value's mid-rank (whole numbers), and the sum of t^3 - t over its ties."""
    twice, below, ties = {}, 0, 0
    for c in range(k):
        t = values.count(c)
        twice[c] = 2 * below + t + 1
        ties += t**3 - t
        below += t
    return [twice[v] for v in values], ties


def concordance(trials):
    """Kendall's coefficient of concordance of the trials, with its chi-square test."""
    judges, N = len(trials), len(trials[0])
    sums, ties = [0] * N, 0
    for trial in trials:
        twice, t = midranks(trial)
        ties += t
        sums = [s + r for s, r in zip(sums, twice)]
    numerator = 3 * sum(s * s for s in sums) - 3 * judges**2 * N * (N + 1) ** 2  # 12 sum R^2 - 3k^2 N (N+1)^2, R = s/2
    denominator = judges**2 * N * (N * N - 1) - judges * ties
    if N < 2 or denominator <= 0:
        return None
    chi = judges * (N - 1) * numerator / denominator
    return {"coef": numerator / denominator, "chiSquare": chi, "df": N - 1, "p": float(stats.chi2.sf(chi, N - 1))}


def correlation(trials):
    """Kendall's tau-b of each trial with the standard, averaged, with its z test."""
    taus = [stats.kendalltau(trial, standard).statistic for trial in trials]
    if any(math.isnan(t) for t in taus):
        return None
    judges, N = len(trials), n
    coef = math.fsum(taus) / judges
    pairs = judges * N * (N - 1)
    se = math.sqrt(2 * (2 * N + 5)) / (3 * math.sqrt(pairs))
    z = (max(coef - 2 / pairs, 0.0) if coef > 0 else min(coef + 2 / pairs, 0.0)) / se
    return {"coef": coef, "se": se, "z": z, "p": upper_tail(z)}


def trials_of(a):
    return [[ratings[a][s][t] for s in range(n)] for t in range(m)]


alike = lambda row: len(set(row)) == 1
within = None
if m >= 2:
    within = [agreement(sum(alike(r) for r in ratings[a]), kappa_rows(fleiss(ratings[a])),
                        concordance(trials_of(a)) if ordered else None) for a in range(A)]
vs_standard = None
if standard is not None:
    vs_standard = []
    for a in range(A):
        rows = ratings[a]
        entry = agreement(sum(set(r) == {s} for r, s in zip(rows, standard)), against_standard(trials_of(a)),
                          correlation(trials_of(a)) if ordered else None)
        entry["disagreement"] = None
        if k == 2:
            first = [s for s in range(n) if standard[s] == 0]
            second = [s for s in range(n) if standard[s] == 1]
            entry["disagreement"] = {
                "firstAsSecond": sum(set(rows[s]) == {1} for s in first), "firstSamples": len(first),
                "secondAsFirst": sum(set(rows[s]) == {0} for s in second), "secondSamples": len(second),
                "mixed": sum(not alike(r) for r in rows) if m >= 2 else None,
            }
        vs_standard.append(entry)
pooled = [[r for a in range(A) for r in ratings[a][s]] for s in range(n)]
every_trial = [trial for a in range(A) for trial in trials_of(a)]
between = None
if A >= 2:
    between = agreement(sum(alike(r) for r in pooled), kappa_rows(fleiss(pooled)), concordance(every_trial) if ordered else None)
all_vs_standard = None
if standard is not None:
    all_vs_standard = agreement(sum(set(r) == {s} for r, s in zip(pooled, standard)), against_standard(every_trial),
                                correlation(every_trial) if ordered else None)

result = {"appraisers": A, "samples": n, "trials": m, "categories": k, "within": within, "vsStandard": vs_standard,
          "between": between, "allVsStandard": all_vs_standard}

for name, part in [("Within appraisers", within), ("Each appraiser vs standard", vs_standard)]:
    for appraiser, entry in zip(appraisers, part or []):
        print(f"{name}, {appraiser}: {entry['matched']} of {n} matched, kappa = {entry['kappa'][-1]['kappa']}")
for name, entry in [("Between appraisers", between), ("All appraisers vs standard", all_vs_standard)]:
    if entry is not None:
        print(f"{name}: {entry['matched']} of {n} matched, kappa = {entry['kappa'][-1]['kappa']}")
"#;

/// The study from the worksheet: the categories in order, the appraisers and samples, each
/// appraiser's trials on each sample (in the worksheet's order) and each sample's standard.
pub struct AgreementData {
    pub categories: Vec<String>,
    pub appraisers: Vec<String>,
    pub samples: Vec<String>,
    pub ratings: Vec<Vec<Vec<usize>>>,
    pub standard: Option<Vec<usize>>,
}

/// The categories in order, and each row's rating and standard as a category's number.
type Categorized = (Vec<String>, Vec<Option<usize>>, Vec<Option<usize>>);

/// Each row's category label and the categories in order: by value when the ratings and standards
/// are numbers, else in the natural order of their labels.
fn categories(
    worksheet: &Worksheet,
    settings: &AttributeAgreementSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Categorized, String> {
    let columns: Vec<usize> = std::iter::once(settings.rating).chain(settings.standard).collect();
    let numeric = columns.iter().all(|&c| worksheet.columns.get(c).is_some_and(|column| column.kind != ColumnType::Text));
    // Each column's label for each row.
    let mut labelled: Vec<Vec<Option<String>>> = Vec::new();
    let mut found: Vec<(f64, String)> = Vec::new();
    for &c in &columns {
        let index = group_index(worksheet, Some(c), regional, natural).ok_or("An attribute agreement analysis needs its columns.")?;
        let values = values_of(worksheet, c);
        let labels: Vec<Option<String>> = index.of.iter().map(|of| of.map(|i| index.labels[i].clone())).collect();
        if numeric {
            for (row, label) in labels.iter().enumerate() {
                if let (Some(label), Some(value)) = (label, values.get(row).and_then(finite)) {
                    found.push((value, label.clone()));
                }
            }
        } else {
            found.extend(index.labels.iter().map(|label| (0.0, label.clone())));
        }
        labelled.push(labels);
    }
    if numeric {
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.dedup_by(|a, b| a.0 == b.0);
    } else {
        found.sort_by(|a, b| natural(&a.1, &b.1));
        found.dedup_by(|a, b| a.1 == b.1);
    }
    let names: Vec<String> = found.into_iter().map(|(_, label)| label).collect();
    let position = |label: &Option<String>| label.as_ref().and_then(|label| names.iter().position(|name| name == label));
    let rows = |i: usize| -> Vec<Option<usize>> { labelled.get(i).map(|labels| labels.iter().map(position).collect()).unwrap_or_default() };
    let (ratings, standards) = (rows(0), if settings.standard.is_some() { rows(1) } else { Vec::new() });
    Ok((names, ratings, standards))
}

pub fn agreement_data(
    worksheet: &Worksheet,
    settings: &AttributeAgreementSettings,
    regional: Regional,
    natural: Natural,
) -> Result<AgreementData, String> {
    let samples = group_index(worksheet, Some(settings.sample), regional, natural)
        .ok_or("An attribute agreement analysis needs its sample column.")?;
    let appraisers = group_index(worksheet, Some(settings.appraiser), regional, natural)
        .ok_or("An attribute agreement analysis needs its appraiser column.")?;
    let (names, ratings, standards) = categories(worksheet, settings, regional, natural)?;
    if names.len() < 2 {
        return Err(format!("The ratings must take at least 2 values; {} has {}.", variable_name(worksheet, settings.rating), names.len()));
    }
    if names.len() > MOST_CATEGORIES {
        return Err(format!("An attribute agreement analysis takes at most {MOST_CATEGORIES} categories."));
    }
    if samples.labels.len() > MOST_SAMPLES {
        return Err(format!("An attribute agreement analysis takes at most {MOST_SAMPLES} samples."));
    }
    let (a, n) = (appraisers.labels.len(), samples.labels.len());
    let mut cells: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); n]; a];
    let mut standard: Vec<Option<usize>> = vec![None; n];
    for (row, rating) in ratings.iter().enumerate() {
        let (Some(Some(s)), Some(Some(j)), Some(r)) = (samples.of.get(row), appraisers.of.get(row), rating) else { continue };
        cells[*j][*s].push(*r);
        if settings.standard.is_some() {
            let Some(Some(value)) = standards.get(row) else { continue };
            if standard[*s].is_some_and(|known| known != *value) {
                return Err(format!("Sample {} has more than one standard rating.", samples.labels[*s]));
            }
            standard[*s] = Some(*value);
        }
    }
    let m = cells.first().and_then(|first| first.first()).map_or(0, Vec::len);
    if m == 0 || cells.iter().flatten().any(|trials| trials.len() != m) {
        return Err("Each appraiser must rate every sample the same number of times.".to_owned());
    }
    if a * m > MOST_RATINGS {
        return Err(format!("An attribute agreement analysis takes at most {MOST_RATINGS} ratings of each sample."));
    }
    if a == 1 && m == 1 && settings.standard.is_none() {
        return Err("With one appraiser rating each sample once and no standard, there is nothing to compare: add a second trial, another appraiser or the standard.".to_owned());
    }
    let standard = match settings.standard {
        Some(_) => Some(
            standard
                .iter()
                .enumerate()
                .map(|(s, value)| value.ok_or_else(|| format!("Sample {} has no standard rating.", samples.labels[s])))
                .collect::<Result<Vec<usize>, String>>()?,
        ),
        None => None,
    };
    Ok(AgreementData { categories: names, appraisers: appraisers.labels, samples: samples.labels, ratings: cells, standard })
}

fn py_nested(ratings: &[Vec<Vec<usize>>]) -> String {
    let appraisers: Vec<String> = ratings
        .iter()
        .map(|samples| {
            let inner: Vec<String> =
                samples.iter().map(|trials| format!("[{}]", trials.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))).collect();
            format!("    [{}]", inner.join(", "))
        })
        .collect();
    format!("[\n{},\n]", appraisers.join(",\n"))
}

/// The run of an attribute agreement analysis: its Python, its meta and the engine's input.
pub fn attribute_agreement_script(
    worksheet: &Worksheet,
    settings: &AttributeAgreementSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let data = agreement_data(worksheet, settings, regional, natural)?;
    let level = settings.level;
    let mut code = String::from(
        "# Attribute agreement analysis, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\nfrom scipy import special, stats\n",
    );
    let standard = data
        .standard
        .as_ref()
        .map_or("None".to_owned(), |s| format!("[{}]", s.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")));
    code.push_str(&format!(
        "\n# The categories in order (numbered from 0), the appraisers and the samples.\ncategories = {}\nappraisers = {}\nsamples = {}\n# ratings[a][s]: appraiser a's trials on sample s, in the worksheet's order, as category numbers.\nratings = {}\n# Each sample's standard rating, or None.\nstandard = {}\nordered = {}\nlevel = {}\n",
        json_texts(&data.categories),
        json_texts(&data.appraisers),
        json_texts(&data.samples),
        py_nested(&data.ratings),
        standard,
        if settings.ordered { "True" } else { "False" },
        statlab_data::js::number_to_string(level),
    ));
    code.push_str(CODE);
    let meta = json!({
        "rating": variable_name(worksheet, settings.rating),
        "sample": variable_name(worksheet, settings.sample),
        "appraiser": variable_name(worksheet, settings.appraiser),
        "standard": settings.standard.map(|c| variable_name(worksheet, c)),
        "categories": data.categories,
        "appraisers": data.appraisers,
        "ordered": settings.ordered,
        "level": level,
    });
    let input = json!({
        "categories": data.categories.len(),
        "ratings": data.ratings,
        "standard": data.standard,
        "ordered": settings.ordered,
        "level": level,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// An attribute agreement analysis result, from the engine's output and the builder's meta.
pub fn read_attribute_agreement(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names: Vec<Value> = meta["appraisers"].as_array()?.clone();
    let categories: Vec<Value> = meta["categories"].as_array()?.clone();
    if names.is_empty() || categories.len() < 2 || value["appraisers"].as_u64()? as usize != names.len() {
        return None;
    }
    if value["categories"].as_u64()? as usize != categories.len() {
        return None;
    }
    let level = num("percent", &meta["level"]);
    let appraiser_head = m("anomName", &[("name", json!(meta["appraiser"].as_str().unwrap_or_default()))]);
    let rating_head = m("anomName", &[("name", json!(meta["rating"].as_str().unwrap_or_default()))]);
    let agreement_columns = |first: Option<&Value>| -> Vec<(Value, &'static str)> {
        let mut columns: Vec<(Value, &str)> = first.map(|head| vec![(head.clone(), "text")]).unwrap_or_default();
        columns.extend([
            (p("agreeInspected"), "count"),
            (p("agreeMatched"), "count"),
            (p("agreePercent"), "fixed2"),
            (m("anovaCiHead", &[("level", level.clone())]), "interval:fixed2"),
        ]);
        columns
    };
    let agreement_row = |entry: &Value| -> Vec<Value> {
        vec![entry["inspected"].clone(), entry["matched"].clone(), entry["percent"].clone(), json!([entry["lower"], entry["upper"]])]
    };
    let kappa_columns = |first: Option<&Value>| -> Vec<(Value, &'static str)> {
        let mut columns: Vec<(Value, &str)> = first.map(|head| vec![(head.clone(), "text")]).unwrap_or_default();
        columns.extend([
            (rating_head.clone(), "text"),
            (p("agreeKappa"), "fixed5"),
            (p("agreeSeKappa"), "sig6"),
            (p("agreeZ"), "fixed4"),
            (p("agreePKappa"), "p"),
        ]);
        columns
    };
    let kappa_rows = |entry: &Value, who: Option<&Value>| -> Vec<Vec<Value>> {
        let rows = entry["kappa"].as_array().cloned().unwrap_or_default();
        rows.iter()
            .enumerate()
            .map(|(j, row)| {
                let mut cells = Vec::new();
                if let Some(who) = who {
                    cells.push(if j == 0 { who.clone() } else { json!("") });
                }
                cells.push(categories.get(j).cloned().unwrap_or_else(|| p("agreeOverall")));
                cells.extend([row["kappa"].clone(), row["se"].clone(), row["z"].clone(), row["p"].clone()]);
                cells
            })
            .collect()
    };
    let concordance_columns = |first: Option<&Value>| -> Vec<(Value, &'static str)> {
        let mut columns: Vec<(Value, &str)> = first.map(|head| vec![(head.clone(), "text")]).unwrap_or_default();
        columns.extend([(p("agreeCoef"), "fixed5"), (p("agreeChiSq"), "sig6"), (p("agreeDf"), "df"), (p("agreeP"), "p")]);
        columns
    };
    let correlation_columns = |first: Option<&Value>| -> Vec<(Value, &'static str)> {
        let mut columns: Vec<(Value, &str)> = first.map(|head| vec![(head.clone(), "text")]).unwrap_or_default();
        columns.extend([(p("agreeCoef"), "fixed6"), (p("agreeSeCoef"), "sig6"), (p("agreeZ"), "fixed4"), (p("agreeP"), "p")]);
        columns
    };
    let kendall_cells = |kendall: &Value| -> Option<Vec<Value>> {
        if kendall.get("chiSquare").is_some() {
            Some(vec![kendall["coef"].clone(), kendall["chiSquare"].clone(), kendall["df"].clone(), kendall["p"].clone()])
        } else if kendall.is_object() {
            Some(vec![kendall["coef"].clone(), kendall["se"].clone(), kendall["z"].clone(), kendall["p"].clone()])
        } else {
            None
        }
    };
    let mut tables = Vec::new();
    // Each appraiser's tables (within, and against the standard).
    for (part, caption, kappa_caption, kendall_caption, concordant) in [
        ("within", "agreeWithinCaption", "agreeWithinKappaCaption", "agreeWithinKendallCaption", true),
        ("vsStandard", "agreeVsCaption", "agreeVsKappaCaption", "agreeVsKendallCaption", false),
    ] {
        let Some(entries) = value[part].as_array() else { continue };
        if entries.len() != names.len() {
            return None;
        }
        let rows = entries
            .iter()
            .zip(&names)
            .map(|(entry, name)| {
                let mut row = vec![name.clone()];
                row.extend(agreement_row(entry));
                row
            })
            .collect();
        tables.push(table(p(caption), &agreement_columns(Some(&appraiser_head)), rows));
        let rows = entries.iter().zip(&names).flat_map(|(entry, name)| kappa_rows(entry, Some(name))).collect();
        tables.push(table(p(kappa_caption), &kappa_columns(Some(&appraiser_head)), rows));
        let rows: Vec<Vec<Value>> = entries
            .iter()
            .zip(&names)
            .filter_map(|(entry, name)| {
                let mut row = vec![name.clone()];
                row.extend(kendall_cells(&entry["kendall"])?);
                Some(row)
            })
            .collect();
        if !rows.is_empty() {
            let columns = if concordant { concordance_columns(Some(&appraiser_head)) } else { correlation_columns(Some(&appraiser_head)) };
            tables.push(table(p(kendall_caption), &columns, rows));
        }
        if part == "vsStandard" {
            let rows: Vec<Vec<Value>> = entries
                .iter()
                .zip(&names)
                .filter_map(|(entry, name)| {
                    let d = entry["disagreement"].as_object()?;
                    let share = |count: &Value, of: &Value| match (count.as_f64(), of.as_f64()) {
                        (Some(c), Some(o)) if o > 0.0 => json!(100.0 * c / o),
                        _ => Value::Null,
                    };
                    let samples = value["samples"].clone();
                    Some(vec![
                        name.clone(),
                        d["firstAsSecond"].clone(),
                        share(&d["firstAsSecond"], &d["firstSamples"]),
                        d["secondAsFirst"].clone(),
                        share(&d["secondAsFirst"], &d["secondSamples"]),
                        d["mixed"].clone(),
                        share(&d["mixed"], &samples),
                    ])
                })
                .collect();
            if !rows.is_empty() {
                let (first, second) = (&categories[0], &categories[1]);
                tables.push(table(
                    p("agreeDisagreeCaption"),
                    &[
                        (appraiser_head.clone(), "text"),
                        (m("agreeRatedAs", &[("rated", second.clone()), ("standard", first.clone())]), "count"),
                        (p("agreePercent"), "fixed2"),
                        (m("agreeRatedAs", &[("rated", first.clone()), ("standard", second.clone())]), "count"),
                        (p("agreePercent"), "fixed2"),
                        (p("agreeMixed"), "count"),
                        (p("agreePercent"), "fixed2"),
                    ],
                    rows,
                ));
            }
        }
    }
    // All appraisers together (with each other, and against the standard).
    for (part, caption, kappa_caption, kendall_caption, concordant) in [
        ("between", "agreeBetweenCaption", "agreeBetweenKappaCaption", "agreeBetweenKendallCaption", true),
        ("allVsStandard", "agreeAllCaption", "agreeAllKappaCaption", "agreeAllKendallCaption", false),
    ] {
        let entry = &value[part];
        if !entry.is_object() {
            continue;
        }
        tables.push(table(p(caption), &agreement_columns(None), vec![agreement_row(entry)]));
        tables.push(table(p(kappa_caption), &kappa_columns(None), kappa_rows(entry, None)));
        if let Some(cells) = kendall_cells(&entry["kendall"]) {
            let columns = if concordant { concordance_columns(None) } else { correlation_columns(None) };
            tables.push(table(p(kendall_caption), &columns, vec![cells]));
        }
    }
    if tables.is_empty() {
        return None;
    }
    // The readings.
    let mut readings = Vec::new();
    let overall =
        |entry: &Value| entry["kappa"].as_array().and_then(|rows| rows.last()).map(|row| row["kappa"].clone()).unwrap_or(Value::Null);
    let mut read = |entry: &Value, key: &str, who: Option<&Value>| {
        let mut values = vec![
            ("matched", num("count", &entry["matched"])),
            ("inspected", num("count", &entry["inspected"])),
            ("percent", num("fixed2", &entry["percent"])),
            ("kappa", num("fixed5", &overall(entry))),
        ];
        if let Some(who) = who {
            values.push(("who", who.clone()));
        }
        readings.push(m(key, &values));
    };
    for (part, key) in [("within", "agreeReadWithin"), ("vsStandard", "agreeReadVs")] {
        for (entry, name) in value[part].as_array().into_iter().flatten().zip(&names) {
            read(entry, key, Some(name));
        }
    }
    if value["between"].is_object() {
        read(&value["between"], "agreeReadBetween", None);
    }
    if value["allVsStandard"].is_object() {
        read(&value["allVsStandard"], "agreeReadAll", None);
    }
    readings.push(p("agreeKappaGuide"));
    // Each appraiser's percent matched, within and against the standard.
    let mut series = Vec::new();
    for (part, name) in [("within", "agreeWithinSeries"), ("vsStandard", "agreeVsSeries")] {
        if let Some(entries) = value[part].as_array() {
            series.push(json!({ "name": p(name), "values": entries.iter().map(|e| e["percent"].clone()).collect::<Vec<_>>() }));
        }
    }
    let bars: Vec<Value> = if series.is_empty() {
        Vec::new()
    } else {
        vec![json!({
            "title": p("agreeBarsTitle"),
            "yTitle": p("agreePercentMatched"),
            "categories": names.iter().map(|name| m("anomName", &[("name", name.clone())])).collect::<Vec<_>>(),
            "series": series,
        })]
    };
    let (plain, details) = crate::views::plain::attribute_agreement::story(&meta, &value);
    let mut result = json!({
        "kind": "test",
        "command": "stat.quality.attribute-agreement",
        "plain": plain,
        "details": details,
        "decimals": 0,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[("agreeKappaTerm", "glossaryAgreeKappa"), ("agreeKendallTerm", "glossaryAgreeKendall")]),
    });
    if !bars.is_empty() {
        result["bars"] = json!(bars);
    }
    finish(result)
}
