//! Stat › Time Series › Augmented Dickey-Fuller test (P11). The builder writes Show-code Python that
//! works the test as the Rust engine does (statlab-engine's `dickey_fuller.rs`), by NumPy's QR: the
//! regression of each change on the level before it, the number of lagged changes by AIC, BIC or t
//! tests, and MacKinnon's critical values and approximate p-value. Also the engine's input, and the
//! reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, json_text, values_of};
use crate::views::plain::dickey_fuller::{dickey_fuller_readings, dickey_fuller_story, series_name};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct DickeyFullerSettings {
    pub column: usize,
    /// "none", "constant", "trend" or "quadratic".
    pub terms: String,
    /// "aic", "bic", "t" or "given".
    pub choice: String,
    /// The lagged changes given, or the most to try (none: the usual rule).
    pub lags: Option<usize>,
    /// The differences taken first.
    pub difference: usize,
    pub alpha: f64,
}

const CODE: &str = r#"
MOST_VALUES, FEWEST = 10_000, 10

# MacKinnon's response surfaces for one variable. The critical values at 1, 5 and 10% (2010, table 2)
# are b0 + b1/T + b2/T^2 + b3/T^3 for T rows; the p-value (1994, tables 3 and 4) is the normal
# distribution function of a polynomial in tau, one below the first statistic given and one above it,
# good between the other two.
SURFACES = {
    "none": (0, [[-2.56574, -2.2358, -3.627, 0], [-1.94100, -0.2686, -3.365, 31.223], [-1.61682, 0.2656, -2.714, 25.364]],
             (-1.04, -19.04, math.inf), [0.6344, 1.2378, 3.2496e-2], [0.4797, 9.3557e-1, -0.6999e-1, 3.3066e-2]),
    "constant": (1, [[-3.43035, -6.5393, -16.786, -79.433], [-2.86154, -2.8903, -4.234, -40.040], [-2.56677, -1.5384, -2.809, 0]],
                 (-1.61, -18.83, 2.74), [2.1659, 1.4412, 3.8269e-2], [1.7339, 9.3202e-1, -1.2745e-1, -1.0368e-2]),
    "trend": (2, [[-3.95877, -9.0531, -28.428, -134.155], [-3.41049, -4.3904, -9.036, -45.374], [-3.12705, -2.5856, -3.925, -22.380]],
              (-2.89, -16.18, 0.7), [3.2512, 1.6047, 4.9588e-2], [2.5261, 6.1654e-1, -3.7956e-1, -6.0285e-2]),
    "quadratic": (3, [[-4.37113, -11.5882, -35.819, -334.047], [-3.83239, -5.9057, -12.490, -118.284], [-3.55326, -3.6596, -5.293, -63.559]],
                  (-3.21, -17.17, 0.54), [4.0003, 1.658, 4.8288e-2], [3.0778, 4.9529e-1, -4.1477e-1, -5.9359e-2]),
}
count, critical_surface, (star, least, most), small, large = SURFACES[terms]

# The series between its first and its last value; a gap inside is refused.
rows = [i for i, v in enumerate(values) if v is not None]
if not rows:
    raise ValueError("The series has no values.")
first, last = rows[0], rows[-1]
ys = values[first:last + 1]
if None in ys:
    raise ValueError(f"The Dickey-Fuller test needs a value in every row between the first and the last; row {first + ys.index(None) + 1} is empty.")
if len(ys) > MOST_VALUES:
    raise ValueError(f"The Dickey-Fuller test takes at most {MOST_VALUES} values.")
if len(ys) < FEWEST + difference:
    raise ValueError(f"The Dickey-Fuller test needs at least {FEWEST} values, after any differences.")
size = 2.0 ** math.frexp(max(abs(v) for v in ys))[1]  # the largest value near 1, exactly


def differenced(times):
    """The series after so many differences, each value rounded once."""
    signs = [(-1) ** i * math.comb(times, i) for i in range(times + 1)]
    return np.array([math.fsum(c * ys[t - i] / size for i, c in enumerate(signs)) for t in range(times, len(ys))])


y, change = differenced(difference), differenced(difference + 1)  # change[t - 1] is y[t] - y[t - 1]
n = len(y)
if np.ptp(change) <= 8 * 2.0 ** -52 * np.abs(y).max():
    raise ValueError("Every change from one value to the next is the same, so there is no wandering to test.")


def regress(k, start):
    """Each change on the terms, the level before it and k lagged changes, over rows start to n - 1:
    the coefficients, their standard errors, the residual sum of squares and its degrees of freedom."""
    t = np.arange(start, n)
    z = change[t - 1]
    middle, reach = t.mean() + 1, max(1.0, np.ptp(t) / 2)  # the level and the time about their middles, for the arithmetic
    level = y[t - 1].mean() if count else 0.0
    u = (t + 1 - middle) / reach
    columns = [u ** i for i in range(count)] + [y[t - 1] - level] + [change[t - 1 - j] for j in range(1, k + 1)]
    X = np.column_stack(columns)
    scales = np.sqrt((X * X).sum(axis=0))
    q, r = np.linalg.qr(X / scales)
    beta = np.linalg.solve(r, q.T @ z)
    # Back to the terms in t and the level about 0: each coefficient is a row of `back` times beta.
    back = np.eye(X.shape[1])
    if count:
        back[0, :count] = [(-middle / reach) ** i for i in range(count)]
        back[0, count] = -level
    if count > 1:
        back[1, 1] = 1 / reach
        if count > 2:
            back[1, 2], back[2, 2] = -2 * middle / reach ** 2, 1 / reach ** 2
    back = back / scales
    rss = float(((z - (X / scales) @ beta) ** 2).sum())
    df = len(t) - X.shape[1]
    if rss <= 1e-28 * float((z * z).sum()):
        raise ValueError("The regression fits the changes exactly, so the test has no scatter to work with.")
    spread = np.sqrt((np.linalg.solve(r.T, back.T) ** 2).sum(axis=0) * rss / df)
    return back @ beta, spread, rss, df


def two_sided(t, df):
    return float(2 * special.stdtr(df, -abs(t)))


# The most lagged changes: given, or Schwert's (1989) rule and what the rows allow.
def room(k):
    return n - 1 - k - (count + 1 + k) >= 2


if lags is None:
    lags = min(int(12 * (n / 100) ** 0.25), n // 2 - 3)
    while lags > 0 and not room(lags):
        lags -= 1
elif not room(lags):
    raise ValueError(f"A series of {n} values has no room for {lags} lagged changes in this regression.")
table, k = [], lags
if choice != "given":
    shared = n - 1 - lags  # AIC and BIC compare every number of lagged changes on the rows they share
    for j in range(lags + 1):
        c = count + 1 + j
        base = shared * (math.log(regress(j, lags + 1)[2] / shared) + 2 * math.log(size) + 1 + math.log(2 * math.pi))
        beta, spread, _, df = regress(j, j + 1)
        t = float(beta[-1] / spread[-1]) if j else None
        table.append({"lags": j, "aic": base + 2 * (c + 1), "bic": base + (c + 1) * math.log(shared),
                      "tau": float(beta[count] / spread[count]), "used": n - 1 - j, "t": t, "p": two_sided(t, df) if j else None})
    if choice == "t":
        k = next((row["lags"] for row in reversed(table) if row["p"] is not None and row["p"] < 0.05), 0)
    else:
        k = min(table, key=lambda row: row[choice])["lags"]

beta, spread, rss, df = regress(k, k + 1)
used = n - 1 - k
tau = float(beta[count] / spread[count])


def polynomial(c, x):
    return math.fsum(b * x ** i for i, b in enumerate(c))


at = min(max(tau, least), most)
p = float(special.ndtr(polynomial(small if at <= star else large, at)))
critical = [{"alpha": a, "value": polynomial(c, 1 / used)} for a, c in zip((0.01, 0.05, 0.1), critical_surface)]
# At 1%, 5% and 10% the critical value decides; at any other level the approximate p-value does, held
# between its neighbours' critical values, since it is worked out for long series.
stricter = [tau <= row["value"] for row in critical if row["alpha"] <= alpha][-1:]
looser = [tau <= row["value"] for row in critical if row["alpha"] >= alpha][:1]
if any(row["alpha"] == alpha for row in critical):
    rejected = stricter[0]
else:
    rejected = any(stricter) or (p < alpha and all(looser))
names = [("constant", 0), ("trend", 0), ("square", 0)][:count] + [("level", 1)] + [("change", j) for j in range(1, k + 1)]
estimates = []
for i, (kind, lag) in enumerate(names):
    unit = size if i < count else 1.0
    t = float(beta[i] / spread[i])
    estimates.append({"kind": kind, "lag": lag, "estimate": float(beta[i]) * unit, "se": float(spread[i]) * unit, "t": t,
                      "p": two_sided(t, df) if kind == "change" else None})
result = {
    "n": n, "first": first, "difference": difference, "terms": terms, "choice": choice, "most": lags,
    "common": n - 1 - lags, "lags": k, "used": used, "df": df,
    "sigma": math.sqrt(rss / df) * size, "tau": tau, "p": p, "bound": "less" if tau < least else "more" if tau > most else None,
    "critical": critical, "alpha": alpha, "rejected": rejected, "estimates": estimates, "table": table,
}
print(f"tau = {tau:.4f} with {k} lagged changes on {used} rows; approximate p-value {p:.4g}")
print("Critical values: " + ", ".join(f"{100 * row['alpha']:g}%: {row['value']:.4f}" for row in critical))
print("A unit root is rejected: no difference is needed." if rejected else "A unit root is not rejected: take a difference.")
"#;

/// The run of the test: its Python, its meta and the engine's input.
pub fn dickey_fuller_script(worksheet: &Worksheet, settings: &DickeyFullerSettings) -> Result<Built, String> {
    let s = settings;
    let cells = values_of(worksheet, s.column);
    let values: Vec<Option<f64>> = cells.iter().map(finite).collect();
    let name = variable_name(worksheet, s.column);
    let number = |v: &Option<f64>| v.map_or_else(|| "None".to_owned(), js::number_to_string);
    let lines: Vec<String> = values.chunks(10).map(|chunk| chunk.iter().map(number).collect::<Vec<_>>().join(", ")).collect();
    let mut code = format!(
        "# Augmented Dickey-Fuller test, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import special\n\n# {name}, in time order (None where a value is missing).\nvalues = [\n    {}\n]\n",
        lines.join(",\n    "),
    );
    code.push_str(&format!(
        "terms = {}  # none, constant, trend or quadratic\nchoice = {}  # the lagged changes by aic, bic or t, or given\nlags = {}  # the number given, or the most to try (None: the usual rule)\ndifference = {}  # differences taken first\nalpha = {}\n",
        json_text(&s.terms),
        json_text(&s.choice),
        s.lags.map_or_else(|| "None".to_owned(), |k| k.to_string()),
        s.difference,
        js::number_to_string(s.alpha),
    ));
    code.push_str(CODE);
    let input = json!({
        "values": values,
        "terms": s.terms,
        "choice": s.choice,
        "lags": s.lags,
        "difference": s.difference,
        "alpha": s.alpha,
    });
    let meta = json!({ "name": name, "decimals": data_decimals(cells.iter()) });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// The test's result, from the engine's output and the builder's meta.
pub fn read_dickey_fuller(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    value["tau"].as_f64()?;
    let first = value["first"].as_u64()? as usize;
    let difference = value["difference"].as_u64()? as usize;
    let name = m("testText", &[("text", json!(meta["name"].as_str().unwrap_or("")))]);
    let k = value["lags"].as_u64()?;

    let mut tables = vec![table(
        p("dfTest"),
        &[(p("dfItem"), "text"), (p("dfValue"), "sig6")],
        vec![
            vec![p("dfTau"), value["tau"].clone()],
            vec![
                p(match value["bound"].as_str() {
                    Some("less") => "dfPLess",
                    Some("more") => "dfPMore",
                    _ => "dfP",
                }),
                value["p"].clone(),
            ],
            vec![p("dfLags"), value["lags"].clone()],
            vec![p("dfUsed"), value["used"].clone()],
            vec![p("dfSigma"), value["sigma"].clone()],
        ],
    )];
    let tau = value["tau"].as_f64()?;
    let verdict = |critical: &Value| p(if critical.as_f64().is_some_and(|c| tau <= c) { "dfRejected" } else { "dfNotRejected" });
    tables.push(table(
        p("dfCritical"),
        &[(p("dfLevel"), "percent"), (p("dfCriticalValue"), "fixed4"), (p("dfVerdict"), "text")],
        list(&value["critical"]).iter().map(|row| vec![row["alpha"].clone(), row["value"].clone(), verdict(&row["value"])]).collect(),
    ));
    let term = |row: &Value| match row["kind"].as_str() {
        Some("constant") => p("dfConstant"),
        Some("trend") => p("dfTrend"),
        Some("square") => p("dfSquare"),
        Some("level") => p("dfLevelTerm"),
        _ => m("dfChangeTerm", &[("lag", crate::views::plain::num("count", row["lag"].as_f64().unwrap_or(f64::NAN)))]),
    };
    tables.push(table(
        p("dfRegression"),
        &[(p("dfTerm"), "text"), (p("ariCoef"), "sig6"), (p("ariSe"), "sig6"), (p("ariT"), "fixed4"), (p("ariP"), "p")],
        list(&value["estimates"])
            .iter()
            .map(|row| vec![term(row), row["estimate"].clone(), row["se"].clone(), row["t"].clone(), row["p"].clone()])
            .collect(),
    ));
    let tried = list(&value["table"]);
    if !tried.is_empty() {
        let word = |text: &str| m("testText", &[("text", json!(text))]);
        let rows = tried
            .iter()
            .map(|row| {
                let note = if row["lags"].as_u64() == Some(k) { p("ariChosen") } else { json!("") };
                let mut cells: Vec<Value> = ["lags", "aic", "bic", "used", "tau", "t", "p"].iter().map(|key| row[*key].clone()).collect();
                cells.push(note);
                cells
            })
            .collect();
        tables.push(table(
            p("dfTried"),
            &[
                (p("dfLagsHead"), "count"),
                (word("AIC"), "fixed3"),
                (word("BIC"), "fixed3"),
                (p("dfRows"), "count"),
                (p("dfTauHead"), "fixed4"),
                (p("dfLastT"), "fixed2"),
                (p("ariP"), "p"),
                (p("ariNote"), "text"),
            ],
            rows,
        ));
    }

    // The series tested and its differences, each with what it shares with its own past.
    let mut curves = Vec::new();
    let mut correlograms = Vec::new();
    for (key, times) in [("series", difference), ("changes", difference + 1)] {
        let part = &value[key];
        let values = list(&part["values"]);
        if values.is_empty() {
            return None;
        }
        let title = series_name(&name, times);
        let xs: Vec<Value> = (0..values.len()).map(|i| json!(first + times + i + 1)).collect();
        curves.push(json!({
            "title": title,
            "xTitle": p("ariPeriod"),
            "yTitle": title,
            "series": [{ "name": title, "xs": xs, "ys": values, "color": 0 }],
            "marks": [],
            "fitY": true,
            "key": p(if key == "series" { "dfSeriesKey" } else { "dfChangesKey" }),
        }));
        for (title_key, y_title, words, rows, field) in [
            ("dfAcfTitle", "cgAcfAxis", "cgAcfKey", list(&part["acf"]), "r"),
            ("dfPacfTitle", "cgPacfAxis", "cgPacfKey", list(&part["pacf"]["rows"]), "phi"),
        ] {
            if rows.is_empty() {
                continue;
            }
            let limit = |row: &Value| if field == "r" { row["limit"].clone() } else { part["pacf"]["limit"].clone() };
            correlograms.push(json!({
                "title": m(title_key, &[("name", title.clone())]),
                "xTitle": p("cgLagAxis"),
                "yTitle": p(y_title),
                "key": p(words),
                "limitLine": p("cgLimitLine"),
                "lags": rows.iter().map(|r| r["lag"].clone()).collect::<Vec<_>>(),
                "values": rows.iter().map(|r| r[field].clone()).collect::<Vec<_>>(),
                "limits": rows.iter().map(limit).collect::<Vec<_>>(),
            }));
        }
    }

    let (plain, details) = dickey_fuller_story(&name, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.time-series.dickey-fuller",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"].as_u64().unwrap_or(2),
        "tables": tables,
        "curves": curves,
        "correlograms": correlograms,
        "readings": dickey_fuller_readings(&value),
        "glossary": glossary(&[
            ("dfTermRoot", "glossaryDfRoot"),
            ("dfTermTau", "glossaryDfTau"),
            ("dfTermCritical", "glossaryDfCritical"),
            ("dfTermLags", "glossaryDfLags"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
