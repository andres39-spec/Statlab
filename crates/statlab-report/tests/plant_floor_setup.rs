//! Plant-floor data entry (P10): the setup's fields read as a station and written back.

use statlab_data::plant_floor::*;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_report::i18n::Lang;
use statlab_report::plant_floor::setup::*;

const US: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy };
const ES: Regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };

fn draft(chart: &str) -> Draft {
    Draft { measure: " Diameter ".into(), chart: chart.into(), ..usual(Lang::En) }
}

fn problem(draft: &Draft) -> Field {
    station(draft, US).unwrap_err().0
}

#[test]
fn a_setup_is_read_as_a_station() {
    let typed = Draft {
        unit: "mm".into(),
        lsl: "24.95".into(),
        usl: "25.05".into(),
        decimals: Some(3),
        fields: "Operator: Ana, Luis; Ana\n\nLot".into(),
        causes: "Tool worn\nTool worn\n Chips ".into(),
        ..draft("xbar-r")
    };
    assert_eq!(problem(&typed), Field::Size);
    let read = station(&Draft { size: "5".into(), ..typed.clone() }, US).unwrap();
    assert_eq!((read.measure.as_str(), read.size, read.lsl, read.usl), ("Diameter", 5.0, Some(24.95), Some(25.05)));
    assert_eq!((read.tests.as_slice(), read.points, read.from, read.limits), (&[1, 2, 5, 6][..], 20, LimitsFrom::Estimate, None));
    assert_eq!(read.fields[0], EntryField { name: "Operator".into(), choices: vec!["Ana".into(), "Luis".into()] });
    assert_eq!(read.fields[1], EntryField { name: "Lot".into(), choices: vec![] });
    assert_eq!(read.causes, ["Tool worn", "Chips"]);
    assert_eq!(read.actions.len(), 6);
    // Written back into its fields and read again it is the same, in either convention.
    for regional in [US, ES] {
        assert_eq!(station(&of(&read, regional), regional).unwrap(), read);
    }
    assert_eq!(of(&read, ES).lsl, "24,95");
}

#[test]
fn each_chart_asks_for_what_it_needs() {
    // Counts take four tests and no specification.
    let p = Draft { size: "200".into(), lsl: "not read".into(), tests: vec![1, 2, 5, 8], ..draft("p") };
    let read = station(&p, US).unwrap();
    assert_eq!((read.tests.as_slice(), read.lsl, read.size), (&[1, 2][..], None, 200.0));
    assert_eq!(problem(&Draft { size: "2.5".into(), ..p.clone() }), Field::Size);
    assert_eq!(station(&Draft { size: "2.5".into(), ..draft("u") }, US).unwrap().size, 2.5);

    // Known values: a share below 1, a spread above 0.
    let known = |chart: &str, mean: &str, sigma: &str| Draft {
        from: LimitsFrom::Known,
        size: "200".into(),
        mean: mean.into(),
        sigma: sigma.into(),
        ..draft(chart)
    };
    assert_eq!(station(&known("p", "0.02", ""), US).unwrap().limits, Some(Limits { mean: 0.02, sigma: None, points: 0 }));
    assert_eq!(problem(&known("p", "2", "")), Field::Mean);
    assert_eq!(problem(&known("c", "0", "")), Field::Mean);
    assert_eq!(problem(&known("i-mr", "25", "0")), Field::Sigma);
    assert_eq!(problem(&known("i-mr", "", "1")), Field::Mean);
    assert_eq!(station(&known("i-mr", "-3", "1"), US).unwrap().limits.unwrap().mean, -3.0);

    // Pre-Control: the specification, and a target with one limit.
    assert_eq!(problem(&draft("pre-control")), Field::Lsl);
    let both = Draft { lsl: "1".into(), usl: "2".into(), target: "9".into(), ..draft("pre-control") };
    assert_eq!(station(&both, US).unwrap().target, None);
    let one = Draft { lsl: "10".into(), ..draft("pre-control") };
    assert_eq!(problem(&one), Field::Target);
    assert_eq!(station(&Draft { target: "14".into(), ..one }, US).unwrap().target, Some(14.0));

    // And what no chart can take.
    assert_eq!(problem(&Draft { measure: "  ".into(), ..draft("i-mr") }), Field::Measure);
    assert_eq!(problem(&Draft { lsl: "2".into(), usl: "1".into(), ..draft("i-mr") }), Field::Usl);
    assert_eq!(problem(&Draft { lsl: "x".into(), ..draft("i-mr") }), Field::Lsl);
    assert_eq!(problem(&Draft { points: "1".into(), ..draft("i-mr") }), Field::Points);
    assert_eq!(problem(&Draft { fields: "Lot\nlot".into(), ..draft("i-mr") }), Field::Fields);
    assert_eq!(problem(&Draft { fields: "a\nb\nc\nd\ne\nf\ng".into(), ..draft("i-mr") }), Field::Fields);
}

#[test]
fn limits_stay_while_the_setup_asks_for_the_same() {
    let before = Station { limits: Some(Limits { mean: 25.0, sigma: Some(0.01), points: 20 }), ..station(&draft("i-mr"), US).unwrap() };
    let after = |change: Draft| station(&change, US).unwrap();
    assert!(same_judgment(&before, &after(Draft { causes: "Chips".into(), unit: "in".into(), ..draft("i-mr") })));
    let tighter = after(Draft { usl: "26".into(), ..draft("i-mr") });
    assert!(same_limits(&before, &tighter) && !same_judgment(&before, &tighter));
    assert!(!same_limits(&before, &after(Draft { points: "25".into(), ..draft("i-mr") })));
    assert!(!same_limits(&before, &after(Draft { size: "3".into(), ..draft("xbar-r") })));
}
