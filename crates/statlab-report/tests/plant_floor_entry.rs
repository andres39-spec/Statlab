//! Plant-floor data entry (P10): what a keypad, a gauge or the clipboard sends, and the question
//! asked before a reading nobody would expect.

use statlab_data::plant_floor::{Columns, Limits, LimitsFrom, Readings, Station};
use statlab_report::plant_floor::entry::*;

#[test]
fn a_point_or_a_comma_is_the_decimal_mark() {
    for (text, value) in [
        ("25.01", 25.01),
        ("25,01", 25.01),
        (" 25.01 mm\r", 25.01),
        ("25,01mm", 25.01),
        ("+0.003", 0.003),
        ("-0,003", -0.003),
        ("\u{2212}4", -4.0),
        (",5", 0.5),
        ("1.234", 1.234),
        ("1,234", 1.234),
        ("12", 12.0),
        ("1.5e-3", 0.0015),
        // A gauge's frame: a channel, then the reading with its sign.
        ("01A+00012.345", 12.345),
        ("01A-00000.120", -0.12),
        ("ch2 25.01 mm", 25.01),
        ("25.01 mm2", 25.01),
        ("7 pcs", 7.0),
    ] {
        assert_eq!(read_number(text), Some(value), "{text:?}");
    }
    for text in ["", "abc", "-", ".", "1.2.3", "1,234.5", "12 13", "25.01 25.02", "inf", "nan", "1e999", "2026-12-25 25.01.3", "--5"] {
        assert_eq!(read_number(text), None, "{text:?}");
    }
}

#[test]
fn a_pasted_block_is_readings_in_order() {
    assert_eq!(read_pasted("25.01\r\n25,02\n\n25.03 mm\n"), Ok(vec![25.01, 25.02, 25.03]));
    assert_eq!(read_pasted("25,01\t25,02;25,03"), Ok(vec![25.01, 25.02, 25.03]));
    assert_eq!(read_pasted("25.01 25.02"), Ok(vec![25.01, 25.02]));
    assert_eq!(read_pasted(" \n"), Ok(vec![]));
    assert_eq!(read_pasted("25.01\nDiameter\n25.02"), Err("Diameter".to_owned()));
}

fn station(chart: &str, limits: Option<(f64, Option<f64>)>, spec: Option<(f64, f64)>) -> Station {
    Station {
        measure: "Diameter".into(),
        unit: "mm".into(),
        chart: chart.into(),
        size: 100.0,
        lsl: spec.map(|spec| spec.0),
        usl: spec.map(|spec| spec.1),
        target: None,
        tests: vec![1],
        decimals: None,
        fields: vec![],
        causes: vec![],
        actions: vec![],
        from: LimitsFrom::Estimate,
        points: 20,
        limits: limits.map(|(mean, sigma)| Limits { mean, sigma, points: 20 }),
        columns: Columns::default(),
        start: 0,
        judged: 0,
        running: true,
        waiting: vec![],
    }
}

fn seen(values: &[f64]) -> Readings {
    Readings {
        values: values.iter().map(|&x| Some(x)).collect(),
        sizes: values.iter().map(|_| Some(100.0)).collect(),
        explained: vec![false; values.len()],
    }
}

#[test]
fn a_reading_nobody_would_expect_is_asked_about() {
    let with_limits = station("i-mr", Some((25.0, Some(0.01))), None);
    let none = seen(&[]);
    // An alarm is not a doubt: a broken tool gives readings well past the limits.
    assert_eq!(doubt(&with_limits, &none, 25.07, None), None);
    // A decimal mark left out, or in the wrong place, is offered back.
    assert_eq!(doubt(&with_limits, &none, 2501.0, None), Some(Doubt { instead: Some(25.01) }));
    assert_eq!(doubt(&with_limits, &none, 2.501, None), Some(Doubt { instead: Some(25.01) }));
    assert_eq!(doubt(&with_limits, &none, 26.0, None), Some(Doubt { instead: None }));

    // The specification alone: a whole tolerance past a limit.
    let spec = station("i-mr", None, Some((24.95, 25.05)));
    assert_eq!(doubt(&spec, &none, 25.14, None), None);
    assert_eq!(doubt(&spec, &none, 25.16, None), Some(Doubt { instead: None }));
    assert_eq!(doubt(&spec, &none, 250.0, None), Some(Doubt { instead: Some(25.0) }));

    // Nothing but the readings so far: from five on, three times their spread beyond them.
    let bare = station("xbar-r", None, None);
    assert_eq!(doubt(&bare, &seen(&[5.0, 5.1, 5.2, 5.3]), 52.0, None), None);
    assert_eq!(doubt(&bare, &seen(&[5.0, 5.1, 5.2, 5.3, 5.4]), 6.5, None), None);
    assert_eq!(doubt(&bare, &seen(&[5.0, 5.1, 5.2, 5.3, 5.4]), 52.0, None), Some(Doubt { instead: Some(5.2) }));
    assert_eq!(doubt(&bare, &seen(&[5.0; 6]), 52.0, None), None, "no spread, nothing to go by");
}

#[test]
fn a_count_is_whole_and_no_more_than_was_inspected() {
    let p = station("p", Some((0.02, None)), None);
    assert_eq!(refusal(&p, 3.0, Some(100.0)), None);
    assert_eq!(refusal(&p, 100.0, Some(100.0)), None);
    assert_eq!(refusal(&p, 101.0, Some(100.0)), Some(Refusal::MoreThanInspected));
    assert_eq!(refusal(&p, 2.5, Some(100.0)), Some(Refusal::NotACount));
    assert_eq!(refusal(&p, -1.0, Some(100.0)), Some(Refusal::NotACount));
    for size in [None, Some(0.0), Some(99.5)] {
        assert_eq!(refusal(&p, 1.0, size), Some(Refusal::BadSize), "{size:?}");
    }
    let u = station("u", None, None);
    assert_eq!(refusal(&u, 300.0, Some(2.5)), None, "units may be a length or an area, with many defects");
    assert_eq!(refusal(&station("c", None, None), 7.0, None), None);
    assert_eq!(refusal(&station("i-mr", None, None), -7.5, None), None);
    // Two in a hundred expected: 5 is an alarm's business, 60 a slip's.
    assert_eq!(doubt(&p, &seen(&[]), 5.0, Some(100.0)), None);
    assert_eq!(doubt(&p, &seen(&[]), 60.0, Some(100.0)), Some(Doubt { instead: None }));
}
