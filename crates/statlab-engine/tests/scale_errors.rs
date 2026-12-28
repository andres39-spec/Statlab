//! Where v1's Python raises because the data are too close to 0 or too far apart to divide into
//! equal widths (`math.log10` of 0 underflowed, `math.floor` of infinity), the Rust engine gives an
//! error too, never bars or stacks that look plausible. Found by the R2 gate review.

use statlab_engine::run;

/// [5e-324, 1e-323, 0]: the range / 5 underflows to 0. [1.7e308, -1.7e308, 1]: the range overflows.
const DATASETS: [&str; 3] = ["[5e-324, 1e-323, 0]", "[5e-324, 5e-324]", "[1.7e308, -1.7e308, 1]"];

#[test]
fn histogram_and_graphical_summary_give_an_error() {
    for values in DATASETS {
        let columns = format!(r#"[{{"name": "X", "values": {values}, "decimals": 0}}]"#);
        assert!(run("graph.histogram", &format!(r#"{{"columns": {columns}}}"#)).is_err(), "histogram {values}");
        assert!(
            run("stat.basic.graphical-summary", &format!(r#"{{"columns": {columns}, "confidence": 0.95}}"#)).is_err(),
            "summary {values}"
        );
    }
}

#[test]
fn dotplot_gives_an_error_when_the_range_overflows() {
    let input = r#"{"rows": [{"variable": "X", "group": null, "values": [1.7e308, -1.7e308, 1]}], "decimals": 0}"#;
    assert!(run("graph.dotplot", input).is_err());
}

#[test]
fn ordinary_data_still_run() {
    let columns = r#"[{"name": "X", "values": [1.2, 3.4, 2.2, 5.0, 4.1], "decimals": 1}]"#;
    assert!(run("graph.histogram", &format!(r#"{{"columns": {columns}}}"#)).is_ok());
    assert!(run("stat.basic.graphical-summary", &format!(r#"{{"columns": {columns}, "confidence": 0.95}}"#)).is_ok());
    assert!(run("graph.dotplot", r#"{"rows": [{"variable": "X", "group": null, "values": [1.2, 3.4, 2.2]}], "decimals": 1}"#).is_ok());
}
