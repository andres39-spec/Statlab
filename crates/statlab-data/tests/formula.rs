//! The formula language, held to v1's own cases (src/data/formula.test.ts) and to NIST's
//! certified univariate values (StRD NumAcc1 to NumAcc4).

use serde_json::{Value as Json, json};
use statlab_data::formula::{FormulaValue, FormulaVariables, calculate, code_points, evaluate_formula};
use statlab_data::js::days_from_civil;
use statlab_data::worksheet::Worksheet;

fn day(y: i64, m: i64, d: i64) -> f64 {
    days_from_civil(y, m, d) as f64 * 86_400_000.0
}

fn sheet() -> Worksheet {
    serde_json::from_value(json!({ "columns": [
        { "name": "Diameter", "type": "numeric", "values": [1, 2, 3] },
        { "name": "Line", "type": "text", "values": ["A", "B", "A"] },
        { "name": "When", "type": "date", "values": [day(2026, 12, 1), day(2026, 12, 2), null] },
        { "name": "Gaps", "type": "numeric", "values": [5, null, 7] },
        { "name": "Lot code", "type": "text", "values": [" x1 ", "y2", null] },
    ]}))
    .unwrap()
}

fn one_column(values: &[f64]) -> Worksheet {
    serde_json::from_value(json!({ "columns": [{ "name": "", "type": "numeric", "values": values }] })).unwrap()
}

fn result(text: &str, worksheet: &Worksheet) -> Json {
    match evaluate_formula(text, worksheet, &code_points) {
        Ok(result) => serde_json::to_value(result).unwrap(),
        Err(error) => panic!("{text}: {error:?}"),
    }
}

fn values(text: &str) -> Json {
    result(text, &sheet())["values"].clone()
}

fn number(text: &str, worksheet: &Worksheet) -> f64 {
    result(text, worksheet)["values"][0].as_f64().unwrap_or(f64::NAN)
}

fn error(text: &str) -> Json {
    match evaluate_formula(text, &sheet(), &code_points) {
        Ok(_) => panic!("{text} should fail"),
        Err(error) => serde_json::to_value(error).unwrap(),
    }
}

#[test]
fn does_arithmetic() {
    for (text, want) in [
        ("1 + 2 * 3", 7.0),
        ("(1 + 2) * 3", 9.0),
        ("7 / 2", 3.5),
        ("2 ^ 3", 8.0),
        ("2 ** 3", 8.0),
        ("2 ^ 3 ^ 2", 512.0),
        ("-2 ^ 2", -4.0),
        ("--3", 3.0),
        ("1e3 + .5", 1000.5),
    ] {
        assert_eq!(values(text), json!([want]), "{text}");
    }
    for text in ["1 / 0", "SQRT(-1)", "LN(0)"] {
        assert_eq!(values(text), json!([null]), "{text}");
    }
}

#[test]
fn reads_columns() {
    assert_eq!(values("C1 * 2"), json!([2.0, 4.0, 6.0]));
    assert_eq!(values("c1 * 2"), json!([2.0, 4.0, 6.0]));
    assert_eq!(values("'Diameter' + 1"), json!([2.0, 3.0, 4.0]));
    assert_eq!(values("diameter + 1"), json!([2.0, 3.0, 4.0]));
    assert_eq!(values("LEN('Lot code')"), json!([4.0, 2.0, null]));
    assert_eq!(values("Gaps * 2"), json!([10.0, null, 14.0]));
    assert_eq!(values("IF(C1 > 1, C1, *)"), json!([null, 2.0, 3.0]));
    // A label past the last column is a mistake, not missing values (M4 review).
    assert_eq!(error("C1 + C9")["code"], json!("unknown-column"));
}

/// The M4 review's formula cases: counts of a column's own rows, exact remainders, rounding a
/// number with no decimals to round, and formulas too deep to evaluate safely.
#[test]
fn counts_remainders_rounding_and_size() {
    assert_eq!(values("COUNT(Diameter)"), json!([3.0]));
    let short_and_long: Worksheet = serde_json::from_value(json!({ "columns": [
        { "name": "y", "type": "numeric", "values": [1, 2, 3] },
        { "name": "z", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7, 8] },
    ]}))
    .unwrap();
    assert_eq!(number("COUNT(y) + 0 * SUM(z)", &short_and_long), 3.0);
    assert_eq!(number("NMISS(y) + 0 * SUM(z)", &short_and_long), 0.0);
    assert_eq!(number("COUNT(y) + 0 * z", &short_and_long), 3.0);
    assert_eq!(values("MOD(1e20, 3)"), json!([1.0]));
    assert_eq!(values("MOD(-7, 3)"), json!([2.0]));
    assert_eq!(values("MOD(7, -3)"), json!([-2.0]));
    assert_eq!(values("MOD(5.5, 2)"), json!([1.5]));
    assert_eq!(values("ROUND(1e300, 10)"), json!([1e300]));
    assert_eq!(values("ROUND(-1e300, 2)"), json!([-1e300]));
    assert_eq!(values("ROUND(1.005, 2)"), json!([1.01]));
    let deep = format!("{}1{}", "(".repeat(101), ")".repeat(101));
    assert_eq!(error(&deep)["code"], json!("too-complex"));
    let ok = format!("{}1{}", "(".repeat(100), ")".repeat(100));
    assert_eq!(values(&ok), json!([1.0]));
    let long = vec!["1"; 600].join(" + ");
    assert_eq!(error(&long)["code"], json!("too-complex"));
    let fine = vec!["1"; 400].join(" + ");
    assert_eq!(values(&fine), json!([400.0]));
}

#[test]
fn compares_and_combines() {
    assert_eq!(result("C1 >= 2", &sheet()), json!({ "type": "numeric", "values": [0.0, 1.0, 1.0] }));
    for (text, want) in [
        ("Line = \"A\"", [1.0, 0.0, 1.0]),
        ("Line == \"A\"", [1.0, 0.0, 1.0]),
        ("Line <> \"A\"", [0.0, 1.0, 0.0]),
        ("Line != \"A\"", [0.0, 1.0, 0.0]),
        ("C1 > 1 AND Line = \"A\"", [0.0, 0.0, 1.0]),
        ("C1 > 1 && Line = \"A\"", [0.0, 0.0, 1.0]),
        ("C1 = 1 OR Line = \"B\"", [1.0, 1.0, 0.0]),
        ("NOT (C1 = 1)", [0.0, 1.0, 1.0]),
        ("!(C1 = 1)", [0.0, 1.0, 1.0]),
    ] {
        assert_eq!(values(text), json!(want), "{text}");
    }
}

#[test]
fn works_with_text() {
    assert_eq!(result("Line & \"-\" & C1", &sheet()), json!({ "type": "text", "values": ["A-1", "B-2", "A-3"] }));
    for (text, want) in [
        ("UPPER(\"abc\")", "ABC"),
        ("LOWER(\"ABC\")", "abc"),
        ("LEFT(\"Diameter\", 3)", "Dia"),
        ("RIGHT(\"Diameter\", 3)", "ter"),
        ("MID(\"Diameter\", 2, 3)", "iam"),
        ("TRIM(\"  a b  \")", "a b"),
        ("CONCATENATE(\"a\", 1, \"b\")", "a1b"),
        ("TEXT(2.5)", "2.5"),
    ] {
        assert_eq!(values(text), json!([want]), "{text}");
    }
    assert_eq!(values("VALUE(\"2,5\") + VALUE(\"1.5\")"), json!([4.0]));
    assert_eq!(values("VALUE(\"n/a\")"), json!([null]));
}

#[test]
fn works_with_dates() {
    assert_eq!(values("YEAR(When)"), json!([2026.0, 2026.0, null]));
    assert_eq!(values("MONTH(When) * 100 + DAY(When)"), json!([1201.0, 1202.0, null]));
    assert_eq!(values("WEEKDAY(DATE(2026, 12, 2))"), json!([3.0])); // A Wednesday; Monday is 1.
    assert_eq!(result("When + 1", &sheet()), json!({ "type": "date", "values": [day(2026, 12, 2), day(2026, 12, 3), null] }));
    assert_eq!(values("When - DATE(2026, 11, 30)"), json!([1.0, 2.0, null]));
    assert_eq!(values("DATE(2026, 2, 29)"), json!([null]));
    assert_eq!(values("DATE(2024, 2, 29)"), json!([day(2024, 2, 29)]));
}

#[test]
fn reduces_columns() {
    assert_eq!(values("MEAN(C1)"), json!([2.0]));
    assert_eq!(values("C1 - MEAN(C1)"), json!([-1.0, 0.0, 1.0]));
    assert_eq!(values("MEAN(Gaps)"), json!([6.0]));
    assert_eq!(values("N(Gaps)"), json!([2.0]));
    assert_eq!(values("NMISS(Gaps)"), json!([1.0]));
    assert_eq!(values("COUNT(Gaps)"), json!([3.0]));
    let five = one_column(&[5.0, 1.0, 3.0, 2.0, 4.0]);
    for (name, want) in [("SUM", 15.0), ("MIN", 1.0), ("MAX", 5.0), ("RANGE", 4.0), ("MEDIAN", 3.0)] {
        assert_eq!(number(&format!("{name}(C1)"), &five), want, "{name}");
    }
    assert_eq!(number("MEDIAN(C1)", &one_column(&[4.0, 1.0, 3.0, 2.0])), 2.5);
    // NaN has no place in the order, so there is no median (the R5 gate review: the sort panicked).
    assert_eq!(result("MEDIAN(IF(C1 > 2, C1, MOD(1e400, 2)))", &one_column(&[4.0, 1.0, 3.0, 2.0]))["values"], json!([null]));
    let s = number("STDEV(C1)", &one_column(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]));
    assert!((s - (32.0_f64 / 7.0).sqrt()).abs() < 1e-12);
    // A column past the number of values JavaScript can spread into Math.min (v1 failed there
    // until R5).
    let long: Vec<f64> = (0..200_000).map(f64::from).collect();
    assert_eq!(number("MAX(C1) - MIN(C1)", &one_column(&long)), 199_999.0);
}

/// NIST Statistical Reference Datasets, univariate summary statistics: NumAcc1 to NumAcc4
/// (https://www.itl.nist.gov/div898/strd/univ/). Certified mean and standard deviation; the
/// Validation plan asks for a log relative error of at least 6.
#[test]
fn matches_nist_numacc() {
    let alternating = |first: f64, low: f64, high: f64| -> Vec<f64> {
        std::iter::once(first).chain((0..1000).map(|i| if i % 2 == 0 { low } else { high })).collect()
    };
    let lre = |computed: f64, certified: f64| -((computed - certified).abs() / certified.abs()).log10();
    for (name, data, mean, sd) in [
        ("NumAcc1", vec![10000001.0, 10000003.0, 10000002.0], 10000002.0, 1.0),
        ("NumAcc2", alternating(1.2, 1.1, 1.3), 1.2, 0.1),
        ("NumAcc3", alternating(1000000.2, 1000000.1, 1000000.3), 1000000.2, 0.1),
        ("NumAcc4", alternating(10000000.2, 10000000.1, 10000000.3), 10000000.2, 0.1),
    ] {
        let worksheet = one_column(&data);
        let (m, s) = (number("MEAN(C1)", &worksheet), number("STDEV(C1)", &worksheet));
        assert!(m == mean || lre(m, mean) >= 6.0, "{name} mean {m}");
        assert!(s == sd || lre(s, sd) >= 6.0, "{name} sd {s}");
    }
}

#[test]
fn has_row_functions() {
    let ws = sheet();
    for (text, want) in [
        ("ABS(-2)", 2.0),
        ("SQRT(16)", 4.0),
        ("EXP(0)", 1.0),
        ("LN(EXP(2))", 2.0),
        ("LOG10(1000)", 3.0),
        ("LOG(100)", 2.0),
        ("ROUND(2.5)", 3.0),
        ("ROUND(-2.5)", -3.0),
        ("ROUND(1.005, 2)", 1.01),
        ("ROUND(1234, -2)", 1200.0),
        ("ROUND(C1 / 3; 2)", 0.33),
        ("MOD(-7, 3)", 2.0),
        ("SIGN(-4)", -1.0),
        ("FLOOR(2.7)", 2.0),
        ("CEILING(2.1)", 3.0),
        ("PI()", std::f64::consts::PI),
        ("2 * pi", 2.0 * std::f64::consts::PI),
    ] {
        assert!((number(text, &ws) - want).abs() <= 1e-12 * want.abs().max(1.0), "{text}");
    }
    assert_eq!(values("ISMISSING(Gaps)"), json!([0.0, 1.0, 0.0]));
}

#[test]
fn reaches_the_probability_functions() {
    let ws = sheet();
    let close = |text: &str, want: f64| assert!((number(text, &ws) - want).abs() <= 1e-12 * want.abs(), "{text}");
    close("NORMCDF(1.96)", 0.9750021048517795);
    close("NORMINV(0.975, 10, 2)", 13.919927969080108);
    close("BINOMCDF(2, 10, 0.1)", 0.9298091736);
    close("POISSONPDF(0, 2)", (-2.0_f64).exp());
    assert_eq!(values("ROUND(TINV(0.975, 10), 3)"), json!([2.228]));
    assert_eq!(values("ROUND(CHISQINV(0.95, 10), 3)"), json!([18.307]));
    assert_eq!(values("ROUND(FINV(0.95, 3, 10), 3)"), json!([3.708]));
    assert_eq!(values("NORMSDIST(0)"), json!([0.5]));
    assert_eq!(values("NORMSINV(0.5)"), json!([0.0]));
    // Row by row over a column, and a missing value carried through.
    let cdf = values("NORMCDF(Diameter, 2, 1)");
    assert!((cdf[0].as_f64().unwrap() - 0.15865525393145707).abs() < 1e-15, "{cdf}");
    assert_eq!(cdf[1], json!(0.5));
    assert!((cdf[2].as_f64().unwrap() - 0.8413447460685429).abs() < 1e-15, "{cdf}");
    let gaps = values("NORMCDF(Gaps, 6, 1)");
    assert!((gaps[0].as_f64().unwrap() - 0.15865525393145707).abs() < 1e-15, "{gaps}");
    assert_eq!(gaps[1], json!(null));
    assert!((gaps[2].as_f64().unwrap() - 0.8413447460685429).abs() < 1e-15, "{gaps}");
    assert_eq!(values("NORMINV(1.5)"), json!([null]));
    assert_eq!(values("TCDF(1, -1)"), json!([null]));
    assert_eq!(values("FACT(5)"), json!([120.0]));
    assert_eq!(values("COMBIN(52, 5)"), json!([2598960.0]));
    assert_eq!(values("FACT(-1)"), json!([null]));
    assert_eq!(error("TCDF(1)"), json!({ "code": "arguments", "position": 0, "detail": "TCDF" }));
    assert_eq!(error("NORMCDF(1, 2, 3, 4)"), json!({ "code": "arguments", "position": 0, "detail": "NORMCDF" }));
    assert_eq!(error("NORMCDF(Line)"), json!({ "code": "needs-numbers", "position": 0, "detail": "NORMCDF" }));
}

fn scalar(x: f64) -> FormulaValue {
    serde_json::from_value(json!({ "type": "numeric", "values": [x], "scalar": true })).unwrap()
}

fn calc(input: &str, variables: &FormulaVariables) -> Json {
    match calculate(input, &sheet(), variables, &code_points) {
        Ok(calculation) => serde_json::to_value(calculation).unwrap(),
        Err(error) => panic!("{input}: {error:?}"),
    }
}

fn failure(input: &str) -> Json {
    match calculate(input, &sheet(), &[], &code_points) {
        Ok(_) => panic!("{input} should fail"),
        Err(error) => serde_json::to_value(error).unwrap(),
    }
}

#[test]
fn calculates_with_variables() {
    let one = |x: f64| json!({ "type": "numeric", "values": [x], "scalar": true });
    assert_eq!(calc("1 + 2", &[]), json!({ "name": null, "value": one(3.0) }));
    assert_eq!(calc("MEAN(Diameter)", &[]), json!({ "name": null, "value": one(2.0) }));
    assert_eq!(calc("Diameter * 2", &[])["value"], json!({ "type": "numeric", "values": [2.0, 4.0, 6.0], "scalar": false }));
    assert_eq!(calc("UPPER(Line)", &[])["value"], json!({ "type": "text", "values": ["A", "B", "A"], "scalar": false }));
    // A variable can hold a column, which column functions then read.
    let d: FormulaValue = serde_json::from_value(calc("Diameter - 1", &[])["value"].clone()).unwrap();
    assert_eq!(calc("MEAN(d)", &[("d".to_owned(), d.clone())])["value"], one(1.0));
    assert_eq!(calc("d * 2", &[("d".to_owned(), d)])["value"], json!({ "type": "numeric", "values": [0.0, 2.0, 4.0], "scalar": false }));
    assert_eq!(calc("x = 2 + 3", &[]), json!({ "name": "x", "value": one(5.0) }));
    assert_eq!(calc("Total := SUM(Diameter)", &[]), json!({ "name": "Total", "value": one(6.0) }));
    assert_eq!(calc("let k1 = 4", &[]), json!({ "name": "k1", "value": one(4.0) }));
    assert_eq!(calc("ratio=1/4", &[]), json!({ "name": "ratio", "value": one(0.25) }));
    let variables = [("x".to_owned(), scalar(5.0)), ("ans".to_owned(), scalar(1.0))];
    assert_eq!(calc("X * 2 + ans", &variables)["value"], one(11.0));
    let shadow = [("diameter".to_owned(), scalar(10.0))];
    assert_eq!(calc("Diameter + 1", &shadow)["value"], one(11.0));
    assert_eq!(calc("'Diameter' + 1", &shadow)["value"]["values"], json!([2.0, 3.0, 4.0]));
    assert_eq!(calc("C1 + 1", &shadow)["value"]["values"], json!([2.0, 3.0, 4.0]));
    let long: FormulaValue = serde_json::from_value(json!({ "type": "numeric", "values": [1, 2, 3, 4, 5], "scalar": false })).unwrap();
    assert_eq!(calc("long + Diameter", &[("long".to_owned(), long)])["value"]["values"], json!([2.0, 4.0, 6.0, null, null]));
    assert_eq!(calc("x == 5", &[("x".to_owned(), scalar(5.0))])["value"], one(1.0));
    assert_eq!(calc("C1 = 2", &[])["value"]["values"], json!([0.0, 1.0, 0.0]));
    assert_eq!(calc("TRUE = 1", &[])["value"], one(1.0));
}

#[test]
fn refuses_reserved_names_and_points_at_errors() {
    assert_eq!(failure("mean = 2"), json!({ "code": "reserved-name", "position": 0, "detail": "mean" }));
    assert_eq!(failure("  ANS := 2"), json!({ "code": "reserved-name", "position": 2, "detail": "ANS" }));
    assert_eq!(failure("and = 1"), json!({ "code": "reserved-name", "position": 0, "detail": "and" }));
    assert_eq!(failure("let pi = 3"), json!({ "code": "reserved-name", "position": 4, "detail": "pi" }));
    assert_eq!(failure("y + 1"), json!({ "code": "unknown-name", "position": 0, "detail": "y" }));
    assert_eq!(failure("x = 1 +"), json!({ "code": "unexpected-end", "position": 7 }));
    assert_eq!(failure("x = "), json!({ "code": "empty", "position": 4 }));
    assert_eq!(failure("'y' + 1"), json!({ "code": "unknown-column", "position": 0, "detail": "y" }));
    assert_eq!(error("ans + 1"), json!({ "code": "unknown-column", "position": 0, "detail": "ans" }));
    for (text, want) in [
        ("", json!({ "code": "empty", "position": 0 })),
        ("1 +", json!({ "code": "unexpected-end", "position": 3 })),
        ("(1 + 2", json!({ "code": "unclosed", "position": 0 })),
        ("MEAN(C1", json!({ "code": "unclosed", "position": 4 })),
        ("1 2", json!({ "code": "unexpected", "position": 2, "detail": "2" })),
        ("\"abc", json!({ "code": "unterminated-text", "position": 0 })),
        ("Diametr + 1", json!({ "code": "unknown-column", "position": 0, "detail": "Diametr" })),
        ("'Width' + 1", json!({ "code": "unknown-column", "position": 0, "detail": "Width" })),
        ("FOO(1)", json!({ "code": "unknown-function", "position": 0, "detail": "FOO" })),
        ("SQRT(1, 2)", json!({ "code": "arguments", "position": 0, "detail": "SQRT" })),
        ("\"a\" * 2", json!({ "code": "needs-numbers", "position": 4, "detail": "*" })),
        ("UPPER(C1)", json!({ "code": "needs-text", "position": 0, "detail": "UPPER" })),
        ("YEAR(C1)", json!({ "code": "needs-dates", "position": 0, "detail": "YEAR" })),
        ("Line < C1", json!({ "code": "cannot-compare", "position": 5, "detail": "<" })),
        ("IF(C1 > 1, \"x\", 2)", json!({ "code": "if-types", "position": 0, "detail": "IF" })),
        // Positions count UTF-16 units, as JavaScript does: the emoji takes two.
        ("\"😀\" + 1 1", json!({ "code": "unexpected", "position": 9, "detail": "1" })),
    ] {
        assert_eq!(error(text), want, "{text:?}");
    }
}
