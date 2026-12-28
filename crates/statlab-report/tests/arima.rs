//! ARIMA, Forecast with best ARIMA and the augmented Dickey-Fuller test (P11) through the report:
//! the readers make a "test" result of an engine's output, and In plain words and The details fill
//! every placeholder and keep their rules in both languages on every branch a result can take. (The
//! engine's own numbers are held in statlab-engine's tests, and `cargo xtask referee` reads every
//! reference case through these readers.)

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_report::i18n::Lang;
use statlab_report::scripts::arima::read_arima;
use statlab_report::scripts::dickey_fuller::read_dickey_fuller;

const N: usize = 60;

/// An engine's output for a series of 60 values, changed as asked: AR(1) with a constant.
fn arima_output(change: &Value) -> Value {
    let fits: Vec<f64> = (0..N).map(|i| 10.0 + (i % 7) as f64 * 0.2).collect();
    let residuals: Vec<f64> = (0..N).map(|i| (i % 5) as f64 * 0.1 - 0.2).collect();
    let rows = |key: &str| (1..=15).map(|lag| json!({ "lag": lag, key: 0.1 / lag as f64, "limit": 0.25 })).collect::<Vec<_>>();
    let mut value = json!({
        "n": N, "first": 0, "used": N, "ar": 1, "difference": 0, "ma": 0, "seasonalAr": 0, "seasonalDifference": 0, "seasonalMa": 0,
        "period": 1, "constant": true, "method": "likelihood",
        "estimates": [
            { "kind": "ar", "lag": 1, "estimate": 0.62, "se": 0.1, "t": 6.2, "p": 1e-7 },
            { "kind": "constant", "lag": 0, "estimate": 3.9, "se": 0.3, "t": 13.0, "p": 1e-12 },
            { "kind": "mean", "lag": 0, "estimate": 10.3, "se": 0.4 },
        ],
        "correlations": [[], [0.02]],
        "ss": 11.6, "df": 58, "ms": 0.2, "sigma": 0.447, "variance": 0.193, "logLikelihood": -35.9, "aic": 77.8, "aicc": 78.2, "bic": 84.1,
        "ljungBox": [{ "lag": 12, "q": 8.1, "df": 11, "p": 0.703 }, { "lag": 24, "q": 19.0, "df": 23, "p": 0.70 }],
        "acf": rows("r"), "pacf": { "limit": 0.25, "rows": rows("phi") },
        "fits": fits, "residuals": residuals,
        "roots": { "ar": 0.62, "sar": null, "ma": null, "sma": null }, "apart": { "plain": null, "seasonal": null },
        "held": [], "peaks": 1, "rival": null, "edge": false,
        "origin": N, "confidence": 0.95, "z": 1.959964,
    });
    let forecast = |h: usize| json!({ "period": N + h, "forecast": 10.4, "se": 0.5, "lower": 9.42, "upper": 11.38 });
    value["forecasts"] = json!((1..=3).map(forecast).collect::<Vec<_>>());
    for (key, new) in change.as_object().into_iter().flatten() {
        value[key] = new.clone();
    }
    value
}

fn arima_meta() -> Value {
    json!({ "name": "Exhaust", "decimals": 1, "values": (0..N).map(|i| 10.0 + (i % 7) as f64 * 0.2).collect::<Vec<_>>(), "residuals": true })
}

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    let messages: Vec<Value> = result[key].as_array().cloned().unwrap_or_default();
    statlab_report::views::test_result::render(&messages, 0.0, statlab_data::regional::DEFAULT_REGIONAL, lang)
}

/// The result's words, held to their rules in both languages; the English of each part.
fn held(result: &Value, label: &str) -> (String, String, String) {
    for lang in [Lang::En, Lang::Es] {
        let plain = texts(result, "plain", lang);
        statlab_report::views::plain::check(&plain, lang).unwrap_or_else(|error| panic!("{label}: {error}"));
        for key in ["plain", "details", "readings"] {
            let words = texts(result, key, lang);
            assert!(!words.is_empty() && !words.iter().any(|text| text.contains(['{', '}'])), "{label}: {key}: {words:?}");
        }
    }
    let of = |key| texts(result, key, Lang::En).join(" ");
    (of("plain"), of("details"), of("readings"))
}

fn arima(change: Value) -> (String, String, String) {
    let read = read_arima(&from_serde(&arima_meta()), Some(&from_serde(&arima_output(&change))));
    held(&to_serde(&read.unwrap_or_else(|| panic!("no result: {change}"))), &change.to_string())
}

fn tie(kind: &str, lag: usize, estimate: f64, p: Value) -> Value {
    json!({ "kind": kind, "lag": lag, "estimate": estimate, "se": if p.is_null() { Value::Null } else { json!(0.1) }, "t": if p.is_null() { Value::Null } else { json!(2.0) }, "p": p })
}

#[test]
fn arima_says_what_it_learned_and_what_it_expects() {
    let (plain, details, readings) = arima(json!({}));
    assert!(plain.contains("about 62% of the gap is still there one period later"), "{plain}");
    assert!(plain.contains("That tie to the past stands out from luck"), "{plain}");
    assert!(plain.contains("For period 63 it expects 10.4"), "{plain}");
    assert!(details.contains("ARIMA(1, 0, 0), for wₜ"), "{details}");
    assert!(details.contains("AICc = AIC + 2c(c + 1)/(m − c − 1) = 78.2"), "{details}");
    assert!(readings.contains("Every term differs from 0 at the 0.05 level."), "{readings}");

    // A negative tie, one that could be luck, and each of them on the changes.
    let (plain, ..) = arima(json!({ "estimates": [tie("ar", 1, -0.4, json!(0.3))] }));
    assert!(plain.contains("tends to be followed by one below it"), "{plain}");
    assert!(plain.contains("could be luck: without one, an estimate this strong would still turn up about 30 times in 100"), "{plain}");
    let changes = |estimate: f64| json!({ "difference": 1, "estimates": [tie("ar", 1, estimate, json!(0.01))] });
    assert!(arima(changes(0.5)).0.contains("about 50% of each change carries over"));
    assert!(arima(changes(-0.5)).0.contains("a rise tends to be followed by a fall"));

    // The residuals' histogram says what its bars count.
    let read = to_serde(&read_arima(&from_serde(&arima_meta()), Some(&from_serde(&arima_output(&json!({}))))).unwrap());
    let key = vec![read["histograms"][0]["key"].clone()];
    let said = statlab_report::views::test_result::render(&key, 0.0, statlab_data::regional::DEFAULT_REGIONAL, Lang::En);
    assert!(said[0].starts_with("Each bar counts the residuals"), "{said:?}");

    // A series far from 0 keeps the digits its limits differ in.
    let far = json!([{ "period": 61, "forecast": 1_000_000_005.04, "se": 0.5, "lower": 1_000_000_004.06, "upper": 1_000_000_006.02 }]);
    let (plain, _, readings) = arima(json!({ "forecasts": far }));
    assert!(plain.contains("For period 61 it expects 1000000005.04"), "{plain}");
    assert!(readings.contains("1000000004.06 to 1000000006.02") || readings.contains("1000000004.06 and 1000000006.02"), "{readings}");

    // No terms, on the values and on their changes; and no forecasts.
    let none = json!({ "ar": 0, "estimates": [], "correlations": [], "constant": false, "roots": {}, "forecasts": [] });
    let (plain, details, _) = arima(none.clone());
    assert!(plain.contains("takes each value as a fresh draw around one average"), "{plain}");
    assert!(plain.contains("No forecasts were asked for"), "{plain}");
    assert!(!details.contains("inverse roots"), "{details}");
    let mut wander = none;
    wander["difference"] = json!(1);
    assert!(arima(wander).0.contains("each change is a fresh draw"));

    // Several ties: all, some or none of them clear.
    let several = |a: f64, b: f64| json!({ "ar": 2, "ma": 0, "estimates": [tie("ar", 1, 0.5, json!(a)), tie("ar", 2, 0.2, json!(b))] });
    assert!(arima(several(0.01, 0.01)).0.contains("Each of the 2 ties"));
    assert!(arima(several(0.01, 0.4)).0.contains("Luck does not explain 1 of the 2 ties"));
    let (plain, _, readings) = arima(several(0.2, 0.4));
    assert!(plain.contains("None of the 2 ties"), "{plain}");
    assert!(readings.contains("Terms that do not differ from 0 at the 0.05 level: AR 1 and AR 2."), "{readings}");
}

#[test]
fn arima_warns_of_what_the_fit_shows() {
    // Residuals with a pattern left, and a series too short to look.
    let left = json!([{ "lag": 12, "q": 40.0, "df": 11, "p": 0.00004 }]);
    let (plain, _, readings) = arima(json!({ "ljungBox": left }));
    assert!(plain.contains("still holds a pattern over 12 periods"), "{plain}");
    assert!(plain.contains("let Forecast with best ARIMA look for a better model"), "{plain}");
    assert!(readings.contains("The residuals still hold a pattern"), "{readings}");
    let (plain, details, _) = arima(json!({ "ljungBox": [] }));
    assert!(plain.contains("too short to check"), "{plain}");
    assert!(!details.contains("Ljung and Box"), "{details}");

    // A root held on the unit circle, with differences and without; the edge; two parts that cancel.
    let held_ma = |d: usize| {
        json!({
            "ar": 0, "ma": 1, "difference": d, "estimates": [tie("ma", 1, 1.0, Value::Null)], "correlations": [[]], "constant": false,
            "held": ["ma"], "roots": { "ma": 1.0 },
        })
    };
    let (plain, details, readings) = arima(held_ma(1));
    assert!(plain.contains("compared with its past once too often"), "{plain}");
    assert!(details.contains("a root of the moving average part on the unit circle"), "{details}");
    assert!(readings.contains("usually means one difference too many"), "{readings}");
    assert!(arima(held_ma(0)).0.contains("more terms than the data can pin down"));
    let (plain, details, _) = arima(json!({ "edge": true }));
    assert!(plain.contains("two parts of the model grow alike"), "{plain}");
    assert!(details.contains("the estimates are the best peak inside"), "{details}");
    let near = json!({ "apart": { "plain": 0.04, "seasonal": null }, "rival": 0.3, "peaks": 2 });
    let (plain, details, _) = arima(near);
    assert!(plain.contains("two parts of the model nearly cancel"), "{plain}");
    assert!(plain.contains("Another set of numbers fits these data almost as well"), "{plain}");
    assert!(details.contains("lie only 0.04 apart") && details.contains("stands 0.3 below the first"), "{details}");

    // A pull so weak that a difference may serve better, plain and seasonal.
    assert!(arima(json!({ "roots": { "ar": 0.98 } })).0.contains("comes close to wandering freely"));
    assert!(arima(json!({ "roots": { "ar": 0.5, "sar": 0.97 } })).0.contains("hardly fades from one cycle to the next"));

    // Two differences, and a seasonal model.
    let airline = json!({
        "ar": 0, "difference": 2, "ma": 1, "seasonalDifference": 1, "seasonalMa": 1, "period": 12, "constant": false,
        "estimates": [tie("ma", 1, 0.4, json!(0.001)), tie("sma", 12, 0.5, json!(0.001))], "correlations": [[], [-0.1]],
        "roots": { "ma": 0.4, "sma": 0.5 }, "used": N - 14,
    });
    let (plain, details, _) = arima(airline);
    assert!(
        plain.contains("compares each value with the one 12 periods before") && plain.contains("the changes of the changes"),
        "{plain}"
    );
    assert!(details.contains("ARIMA(0, 2, 1)(0, 1, 1) with a season of 12"), "{details}");
    assert!(details.contains("moving average 0.4000 and seasonal moving average 0.5000"), "{details}");
}

#[test]
fn arima_by_least_squares_and_forecasts_from_inside() {
    let (_, details, _) =
        arima(json!({ "method": "leastSquares", "variance": null, "logLikelihood": null, "aic": null, "aicc": null, "bic": null }));
    assert!(details.contains("unconditional least squares on the 60 values"), "{details}");
    assert!(!details.contains("BIC"), "{details}");
    assert!(arima(json!({ "aicc": null })).1.contains("too short for AICc"));

    let from = |origin: usize, count: usize| {
        let rows: Vec<Value> =
            (1..=count).map(|h| json!({ "period": origin + h, "forecast": 10.6, "se": 0.3, "lower": 10.1, "upper": 11.1 })).collect();
        json!({ "origin": origin, "forecasts": rows })
    };
    let (plain, ..) = arima(from(50, 12));
    assert!(plain.contains("so the 10 values after period 50 show how they would have done: the ranges catch 8 of them"), "{plain}");
    let (inside, outside) = (arima(from(59, 1)).0, arima(from(56, 1)).0);
    assert!(inside.contains("and that value falls inside its range"), "{inside}");
    assert!(outside.contains("and that value falls outside its range"), "{outside}");
}

#[test]
fn the_best_model_is_weighed_against_the_others() {
    let model = |ar: usize, ma: usize, constant: bool, aicc: Value| {
        let fitted = aicc.is_number();
        json!({
            "ar": ar, "ma": ma, "seasonalAr": 0, "seasonalMa": 0, "constant": constant, "held": false, "edge": false,
            "logLikelihood": if fitted { json!(-36.0) } else { Value::Null }, "aicc": aicc, "aic": if fitted { json!(77.0) } else { Value::Null },
            "bic": if fitted { json!(84.0) } else { Value::Null },
        })
    };
    let search = |others: Vec<Value>| {
        let mut models = vec![model(1, 0, true, json!(78.2))];
        models.extend(others);
        json!({ "criterion": "aicc", "best": 0, "models": models })
    };
    let (plain, details, readings) = arima(search(vec![
        model(0, 1, true, json!(78.9)),
        model(2, 0, true, json!(80.1)),
        model(2, 2, true, Value::Null),
        model(0, 0, true, json!(99.0)),
    ]));
    assert!(plain.contains("This tried 5 of them") && plain.contains("2 of the others come almost as close"), "{plain}");
    assert!(plain.contains("could not be fitted"), "{plain}");
    assert!(details.contains("The next is ARIMA(0, 0, 1), 0.700 above"), "{details}");
    assert!(readings.contains("ARIMA(1, 0, 0) has the lowest AICc, 78.200, of the 5 models tried."), "{readings}");
    assert!(arima(search(vec![model(0, 1, true, json!(78.9))])).0.contains("One other comes almost as close"));
    assert!(arima(search(vec![model(0, 1, true, json!(90.0))])).0.contains("None of the others comes close"));
    let (plain, details, _) = arima(search(vec![]));
    assert!(plain.contains("Only one model lay within the limits"), "{plain}");
    assert!(!details.contains("The next is"), "{details}");
    let mut twice = search(vec![model(0, 1, true, json!(78.9))]);
    twice["difference"] = json!(2);
    twice["ljungBox"] = json!([{ "lag": 12, "q": 40.0, "df": 11, "p": 0.00004 }]);
    let (plain, details, _) = arima(twice);
    assert!(plain.contains("raise the limits of the search"), "{plain}");
    assert!(details.contains("no model has a constant"), "{details}");

    // The table: the best first, the ones that could not be fitted last.
    let change = search(vec![model(2, 2, true, Value::Null), model(0, 1, false, json!(78.9))]);
    let read = read_arima(&from_serde(&arima_meta()), Some(&from_serde(&arima_output(&change)))).unwrap();
    let table = &to_serde(&read)["tables"][0];
    let notes: Vec<&str> = table["rows"].as_array().unwrap().iter().map(|row| row[6]["key"].as_str().unwrap_or("")).collect();
    assert_eq!(notes, ["ariChosen", "", "ariNotFitted"]);
}

/// An engine's output for the Dickey-Fuller test on 60 values, changed as asked.
fn dickey_fuller(change: Value) -> (String, String, String) {
    let part = |n: usize| {
        let rows = |key: &str| (1..=15).map(|lag| json!({ "lag": lag, key: 0.1 / lag as f64, "limit": 0.25 })).collect::<Vec<_>>();
        json!({ "values": (0..n).map(|i| (i % 7) as f64).collect::<Vec<_>>(), "acf": rows("r"), "pacf": { "limit": 0.25, "rows": rows("phi") } })
    };
    let row = |lags: usize, tau: f64| json!({ "lags": lags, "aic": 70.0, "bic": 75.0, "tau": tau, "used": 59 - lags, "t": if lags > 0 { json!(2.1) } else { Value::Null }, "p": if lags > 0 { json!(0.04) } else { Value::Null } });
    let mut value = json!({
        "n": 60, "first": 0, "difference": 0, "terms": "constant", "choice": "aic", "most": 10, "common": 49, "lags": 1, "used": 58, "df": 55,
        "sigma": 0.42, "tau": -1.97, "p": 0.2999, "bound": null,
        "critical": [{ "alpha": 0.01, "value": -3.5485 }, { "alpha": 0.05, "value": -2.9128 }, { "alpha": 0.1, "value": -2.5941 }],
        "alpha": 0.05, "rejected": false,
        "estimates": [
            { "kind": "constant", "lag": 0, "estimate": 2.7, "se": 1.38, "t": 1.95, "p": null },
            { "kind": "level", "lag": 1, "estimate": -0.0891, "se": 0.0452, "t": -1.97, "p": null },
            { "kind": "change", "lag": 1, "estimate": 0.482, "se": 0.121, "t": 3.97, "p": 0.0002 },
        ],
        "table": [row(0, -0.93), row(1, -1.97), row(2, -2.1)],
        "series": part(60), "changes": part(59),
    });
    for (key, new) in change.as_object().into_iter().flatten() {
        value[key] = new.clone();
    }
    let meta = json!({ "name": "Tank", "decimals": 1 });
    let read = read_dickey_fuller(&from_serde(&meta), Some(&from_serde(&value))).unwrap_or_else(|| panic!("no result: {change}"));
    let result = to_serde(&read);
    assert_eq!(result["curves"].as_array().unwrap().len(), 2);
    assert_eq!(result["correlograms"].as_array().unwrap().len(), 4);
    held(&result, &change.to_string())
}

#[test]
fn dickey_fuller_says_whether_to_take_a_difference() {
    let (plain, details, readings) = dickey_fuller(json!({}));
    assert!(plain.contains("The data cannot rule out that it drifts") && plain.contains("about 30 times in 100"), "{plain}");
    assert!(plain.contains("Run this again with 1 for the differences"), "{plain}");
    assert!(details.contains("τ = -0.0891/0.0452 = -1.9700") || details.contains("τ = −0.0891/0.0452 = −1.9700"), "{details}");
    assert!(details.contains("the lowest AIC from 0 to 10"), "{details}");
    assert!(readings.contains("take a difference and test again"), "{readings}");

    // Rejected, on the values, about a line and on their changes.
    let yes = |more: Value| {
        let mut change = json!({ "tau": -4.8, "p": 0.00006, "rejected": true, "table": [] });
        for (key, new) in more.as_object().into_iter().flatten() {
            change[key] = new.clone();
        }
        dickey_fuller(change)
    };
    let (plain, _, readings) = yes(json!({}));
    assert!(plain.contains("good reason to conclude that it is pulled back to one usual level"), "{plain}");
    assert!(plain.contains("to the values as they are, with no differences"), "{plain}");
    assert!(readings.contains("no further difference is called for"), "{readings}");
    assert!(yes(json!({ "terms": "trend" })).0.contains("take that line or curve out first"));
    assert!(yes(json!({ "terms": "quadratic" })).0.contains("one smooth curve"));
    assert!(yes(json!({ "terms": "none", "difference": 1 })).0.contains("fit a model such as ARIMA with 1 for its differences"));

    // Differences taken, few values, a series that runs away, and a verdict that hangs on k.
    let (plain, ..) = dickey_fuller(json!({ "difference": 2 }));
    assert!(plain.contains("more than two rounds of changes is seldom wise"), "{plain}");
    assert!(dickey_fuller(json!({ "difference": 1 })).0.contains("Run this again with 2"));
    let runs = json!([{ "kind": "level", "lag": 1, "estimate": 0.02, "se": 0.01, "t": 2.0, "p": null }]);
    let (plain, details, _) = dickey_fuller(json!({ "n": 20, "terms": "none", "estimates": runs, "tau": 2.0, "p": 0.99, "bound": "more" }));
    assert!(plain.contains("tend to move further from zero") && plain.contains("With only 20 values"), "{plain}");
    assert!(details.contains("only a bound"), "{details}");
    let mut hangs = json!({ "table": [] });
    hangs["table"] = json!([
        { "lags": 0, "aic": 1.0, "bic": 1.0, "tau": -3.4, "used": 59, "t": null, "p": null },
        { "lags": 1, "aic": 0.5, "bic": 0.5, "tau": -1.97, "used": 58, "t": 2.0, "p": 0.05 },
    ]);
    let (plain, details, readings) = dickey_fuller(hangs);
    assert!(plain.contains("it comes out the other way in 1 of 2 tries"), "{plain}");
    assert!(details.contains("the other verdict for 1 of the 2"), "{details}");
    assert!(readings.contains("The verdict depends on the number of lagged changes"), "{readings}");

    // A level with no critical value of its own takes the p-value; the other ways to choose k.
    let (_, details, readings) = dickey_fuller(json!({ "alpha": 0.025, "choice": "t" }));
    assert!(details.contains("so at 2.5% the verdict takes his approximate p-value"), "{details}");
    assert!(details.contains("Ng and Perron"), "{details}");
    assert!(readings.contains("is not below 2.5%"), "{readings}");
    assert!(yes(json!({ "alpha": 0.025, "choice": "bic" })).2.contains("is below 2.5%"));
    assert!(dickey_fuller(json!({ "choice": "given", "table": [] })).1.contains("k = 1 was given"));
}
