//! Plant-floor data entry (P10) on the real engine: its alarms are held to the control charts'
//! own results on seeded data, its limits to the charts' own estimates, and its words to the rules
//! of In plain words. (statlab-report has no engine; this crate has both.)

use statlab_data::json::{self, Js};
use statlab_data::plant_floor::*;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::Worksheet;
use statlab_report::charts::shapes::{APP_PALETTE, drawing_to_svg};
use statlab_report::i18n::Lang;
use statlab_report::plant_floor::chart::{Look, Marks, live_chart};
use statlab_report::plant_floor::live::*;
use statlab_report::plant_floor::words::*;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::views::plain::check;

const US: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy };
const NAMES: Names = Names { time: "Time", size: "Inspected", cause: "Found", action: "Done" };
const LOOK: Look = Look { width: 900.0, height: 520.0, font: 18.0, last: 30 };

fn station(chart: &str) -> Station {
    let counts = matches!(chart, "p" | "np" | "c" | "u");
    Station {
        measure: "Diameter".into(),
        unit: "mm".into(),
        chart: chart.into(),
        size: match chart {
            "xbar-r" => 4.0,
            "xbar-s" => 6.0,
            _ => 200.0,
        },
        lsl: (!counts).then_some(24.95),
        usl: (!counts).then_some(25.05),
        target: None,
        tests: (1..=8).collect(),
        decimals: None,
        fields: vec![],
        causes: vec![],
        actions: vec![],
        from: LimitsFrom::Estimate,
        points: 20,
        limits: None,
        columns: Columns::default(),
        start: 0,
        judged: 0,
        running: true,
        waiting: vec![],
    }
}

/// A station with its worksheet, as the entry screen runs it.
struct Floor {
    station: Station,
    sheet: Worksheet,
}

impl Floor {
    fn new(mut station: Station) -> Floor {
        let sheet = make_columns(&Worksheet::default(), &mut station, None, None, &NAMES);
        Floor { station, sheet }
    }

    fn readings(&self) -> Readings {
        readings(&self.sheet, &find_columns(&self.sheet, &self.station).unwrap())
    }

    /// One entry, and what the station makes of it: limits set as soon as they can be.
    fn enter(&mut self, value: f64, size: Option<f64>) -> Option<Live> {
        let found = find_columns(&self.sheet, &self.station).unwrap();
        self.sheet = add_entry(&self.sheet, &found, &Entry { value, size, ..Entry::default() }).0;
        self.look()
    }

    /// Many entries, looked at while the limits wait and at the end.
    fn enter_all(&mut self, count: usize, mut next: impl FnMut(&Station, usize) -> (f64, Option<f64>)) -> Live {
        for i in 0..count {
            let (value, size) = next(&self.station, i);
            let found = find_columns(&self.sheet, &self.station).unwrap();
            self.sheet = add_entry(&self.sheet, &found, &Entry { value, size, ..Entry::default() }).0;
            if self.station.limits.is_none() && !self.station.pre_control() {
                self.look();
            }
        }
        self.look().unwrap()
    }

    fn look(&mut self) -> Option<Live> {
        let readings = self.readings();
        let answer = ask(&question(&self.station, &readings)?);
        if let Some(limits) = new_limits(&self.station, &readings, &answer) {
            take_limits(&mut self.station, limits);
            return self.look();
        }
        Some(read(&self.station, &readings, &answer).expect("an answer to its question"))
    }

    fn answer(&mut self, row: usize) {
        let found = find_columns(&self.sheet, &self.station).unwrap();
        self.sheet = explain(&self.sheet, &found, row, "Worn tool", "Changed it");
    }
}

fn ask(question: &Question) -> Js {
    // As the app sends it.
    let input = json::stringify(&json::from_serde(&question.input));
    let answer = statlab_engine::run(&question.command, &input).unwrap_or_else(|error| panic!("{}: {error}\n{input}", question.command));
    json::parse(&answer).unwrap()
}

/// SplitMix64, and normal values by the sum of twelve uniforms.
struct Seeded(u64);

impl Seeded {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / 2f64.powi(64)
    }
    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.uniform()).sum::<f64>() - 6.0
    }
    fn round(x: f64, places: i32) -> f64 {
        (x * 10f64.powi(places)).round() / 10f64.powi(places)
    }
}

/// A process that jumps and drifts, so every test finds something.
fn reading(random: &mut Seeded, i: usize) -> f64 {
    let shift = match i / 40 % 4 {
        1 => 0.018,
        2 => -0.0004 * (i % 40) as f64,
        3 if i.is_multiple_of(2) => 0.02,
        _ => 0.0,
    };
    Seeded::round(25.0 + 0.01 * random.normal() + shift + if i % 57 == 56 { 0.06 } else { 0.0 }, 3)
}

fn count(random: &mut Seeded, i: usize, size: f64) -> f64 {
    let rate = if i % 29 == 28 { 0.12 } else { 0.04 };
    (0..size as usize).filter(|_| random.uniform() < rate).count() as f64
}

/// Without an answer given, the alarms are exactly the points the control chart in the Output pane
/// flags once the limits are set, each run told once when it begins; but for the runs of a moving
/// range chart, which come by themselves, since two ranges in a row share a reading.
#[test]
fn alarms_are_the_control_charts_own_on_seeded_data() {
    for chart in ["i-mr", "xbar-r", "xbar-s", "p", "np", "c", "u"] {
        let mut told = [0usize; 9];
        for seed in 0..6u64 {
            let mut random = Seeded(seed * 1000 + chart.len() as u64);
            let mut floor = Floor::new(station(chart));
            let live = floor.enter_all(320, |station, i| {
                if station.counts() {
                    let size = if i % 3 == 0 { 150.0 } else { 200.0 };
                    (count(&mut random, i, size), station.sized().then_some(size))
                } else {
                    (reading(&mut random, i), None)
                }
            });
            let points_now = points(&floor.station, &floor.readings());
            assert!(points_now >= 50);

            // The same chart as the Output pane runs it, from the same columns with the same limits.
            let found = find_columns(&floor.sheet, &floor.station).unwrap();
            let settings = output_settings(&floor.station, &found);
            let run = analysis_run(&command(&floor.station), &floor.sheet, &settings, US, &|a, b| a.cmp(b)).unwrap();
            let shown = json::parse(&statlab_engine::run(&run.command, &json::stringify(&json::from_serde(&run.input))).unwrap()).unwrap();
            let Js::Object(charts) = &shown else { panic!() };
            let panels = charts[0].1.get("panels").unwrap();
            let Js::Object(panels) = panels else { panic!() };
            for (statistic, panel) in panels {
                let Some(Js::Object(tests)) = panel.get("tests") else { panic!() };
                let flags: Vec<(u8, Vec<usize>)> = tests
                    .iter()
                    .map(|(test, points)| {
                        let points = json::array(Some(points)).unwrap().iter().map(|p| json::number(Some(p)).unwrap() as usize);
                        (test.parse().unwrap(), points.filter(|&p| p < points_now).collect())
                    })
                    .collect();
                let of =
                    |point: usize| flags.iter().filter(|(_, points)| points.contains(&point)).map(|(test, _)| *test).collect::<Vec<_>>();
                for point in 0..points_now {
                    let mine: Vec<u8> = live
                        .alarms
                        .iter()
                        .filter(|alarm| alarm.point == point)
                        .flat_map(|alarm| &alarm.signals)
                        .filter_map(|signal| match signal {
                            Signal::Control { statistic: s, test, .. } if s == statistic => Some(*test),
                            _ => None,
                        })
                        .collect();
                    let mut expected: Vec<u8> = of(point).into_iter().min().into_iter().collect();
                    if point < 20 {
                        expected.clear();
                    }
                    if statistic == "mr" {
                        expected.retain(|&test| test == 1);
                    }
                    if point > 20 {
                        expected.retain(|&test| test == 1 || !of(point - 1).contains(&test));
                    }
                    assert_eq!(mine, expected, "{chart} seed {seed} {statistic} point {point}");
                    for test in mine {
                        told[test as usize] += 1;
                    }
                }
            }
        }
        assert!(told[1] > 0 && told[2] > 0, "{chart}: {told:?}");
        if chart == "i-mr" {
            assert!(told[1..].iter().filter(|&&n| n > 0).count() >= 6, "{told:?}");
        }
    }
}

/// The limits are the control chart's estimates from the first 20 points alone, held from then on.
#[test]
fn limits_are_worked_out_once_from_the_first_points() {
    for chart in ["i-mr", "xbar-r", "xbar-s", "p", "u"] {
        let mut random = Seeded(7);
        let mut floor = Floor::new(station(chart));
        let per = floor.station.subgroup();
        let mut set = None;
        for i in 0..30 * per {
            let (value, size) =
                if floor.station.counts() { (count(&mut random, i, 200.0), Some(200.0)) } else { (reading(&mut random, i), None) };
            floor.enter(value, size);
            assert_eq!(floor.station.limits.is_some(), i + 1 >= 20 * per, "{chart} {i}");
            set = set.or(floor.station.limits);
            assert_eq!(floor.station.limits, set);
        }
        let limits = set.unwrap();
        let first = Readings { values: floor.readings().values[..20 * per].to_vec(), sizes: vec![Some(200.0); 20], ..floor.readings() };
        let mut alone = floor.station.clone();
        alone.limits = None;
        let answer = ask(&question(&alone, &Readings { explained: vec![false; 20 * per], ..first }).unwrap());
        assert_eq!(
            new_limits(
                &alone,
                &Readings {
                    values: floor.readings().values[..20 * per].to_vec(),
                    sizes: vec![Some(200.0); 20],
                    explained: vec![false; 20 * per]
                },
                &answer
            ),
            Some(limits)
        );
        assert_eq!(limits.points, 20);
        assert_eq!(limits.sigma.is_none(), floor.station.counts());
    }
}

/// Readings that show no spread cannot give limits: the station waits until they do.
#[test]
fn readings_all_the_same_wait_for_a_spread() {
    let mut floor = Floor::new(Station { points: 5, ..station("i-mr") });
    for _ in 0..8 {
        floor.enter(25.0, None);
    }
    assert_eq!(floor.station.limits, None);
    let words = limits_words(&floor.station, &floor.readings(), None, Lang::En).unwrap();
    assert!(words.contains("no difference"), "{words}");
    floor.enter(25.01, None);
    assert_eq!(floor.station.limits.map(|limits| limits.points), Some(9));
}

fn known(chart: &str) -> Station {
    let limits = Limits { mean: 25.0, sigma: Some(0.01), points: 0 };
    Station { from: LimitsFrom::Known, limits: Some(limits), tests: USUAL_TESTS.to_vec(), lsl: None, usl: None, ..station(chart) }
}

/// An answered alarm no longer waits, stays in the list with its ✓, and the runs start over after
/// it; an undo that takes its reading back takes the alarm with it.
#[test]
fn an_answer_ends_the_alarm_and_starts_the_runs_over() {
    let mut floor = Floor::new(known("i-mr"));
    for i in 0..8 {
        let live = floor.enter(25.004 + 0.001 * f64::from(i % 2), None).unwrap();
        assert_eq!(live.waiting().count(), 0, "{i}");
    }
    let ninth = floor.enter(25.004, None).unwrap();
    let waiting: Vec<_> = ninth.waiting().cloned().collect();
    assert_eq!((waiting.len(), waiting[0].row), (1, 8));
    assert!(matches!(&waiting[0].signals[..], [Signal::Control { test: 2, high: true, .. }]));
    assert!(ninth.new_since(&[]) && !ninth.new_since(&ninth.alarms));
    // The run goes on: nothing new to answer.
    let tenth = floor.enter(25.005, None).unwrap();
    assert_eq!(tenth.waiting().count(), 1);
    assert!(!tenth.new_since(&ninth.alarms));

    floor.answer(8);
    let live = floor.look().unwrap();
    assert_eq!((live.waiting().count(), live.alarms.len()), (0, 1));
    // Nine more on that side, counted from the point after the answer, before it speaks again.
    for i in 0..8 {
        let live = floor.enter(25.004, None).unwrap();
        assert_eq!(live.waiting().map(|alarm| alarm.row).collect::<Vec<_>>(), if i == 7 { vec![17] } else { vec![] }, "{i}");
    }

    // A spike: its reading and the step up to it, one alarm; answered, the step back down is part
    // of the same story and asks nothing.
    let mut floor = Floor::new(known("i-mr"));
    for x in [25.0, 25.001, 24.999, 25.06] {
        floor.enter(x, None);
    }
    let live = floor.look().unwrap();
    assert_eq!(live.alarms.len(), 1);
    assert_eq!(live.alarms[0].signals.len(), 2, "the reading and the step");
    floor.answer(3);
    let live = floor.enter(25.0, None).unwrap();
    assert_eq!(live.waiting().count(), 0);
    let (drawing, marks) = live_chart(&floor.station, &floor.readings(), &live, LOOK, US, Lang::En).unwrap();
    assert_eq!(marks, Marks { alarm: true, explained: true, spec: false });
    assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("explained")).count(), 2);

    // Undo back past the spike: no alarm is left.
    for left in [4, 3] {
        let found = find_columns(&floor.sheet, &floor.station).unwrap();
        floor.sheet = remove_last(&floor.sheet, &floor.station, &found).unwrap().0;
        assert_eq!(floor.readings().rows(), left);
    }
    assert!(floor.look().unwrap().alarms.is_empty());
}

/// A reading out of specification is said apart from the control chart's tests, from the first one
/// on, and not for what was there before the station began.
#[test]
fn out_of_specification_is_its_own_alarm() {
    let mut floor = Floor::new(station("xbar-r"));
    floor.enter(25.051, None);
    floor.enter(25.0, None);
    // A subgroup still filling has no point yet; the engine is not asked, the station still knows.
    assert_eq!(question(&floor.station, &floor.readings()), None);
    floor.enter(24.949, None);
    let live = floor.enter(25.05, None).unwrap();
    let rows: Vec<usize> = live.waiting().map(|alarm| alarm.row).collect();
    assert_eq!(rows, [0, 2], "on a limit is within it");
    assert_eq!(live.alarms[0].signals, [Signal::OutOfSpec { high: true, value: 25.051, limit: 25.05 }]);
    assert_eq!(spec_alarms(&floor.station, &floor.readings()), live.alarms, "told without the engine too");
    assert!(new_since(&live.alarms, &live.alarms[..1]) && !new_since(&live.alarms, &live.alarms));

    let mut later = floor.station.clone();
    later.start = 3;
    let answer = ask(&question(&later, &floor.readings()).unwrap());
    assert_eq!(read(&later, &floor.readings(), &answer).unwrap().alarms, []);
}

/// Pre-Control: five greens to start, then pairs; the engine's decisions are the alarms.
#[test]
fn pre_control_adjusts_and_stops() {
    let zones = Station { limits: None, ..station(PRE_CONTROL) };
    let mut floor = Floor::new(zones);
    let states: Vec<(String, usize)> = [25.0, 25.01, 25.03, 25.0, 25.0, 25.0, 25.0, 25.0, 25.03, 25.0, 25.03, 25.04, 25.06]
        .into_iter()
        .map(|x| {
            let live = floor.enter(x, None).unwrap();
            (state_words(&live, Lang::En), live.waiting().count())
        })
        .collect();
    assert_eq!(states[1].0, "Before starting: 2 of 5 parts in a row in the green zone.");
    assert_eq!(states[2].0, "Before starting: 0 of 5 parts in a row in the green zone.");
    assert_eq!(states[7].0, "Running. Measure two parts in a row at each check.");
    assert_eq!(states[8].0, "Running. Measure the second part of the pair now.");
    assert_eq!(states[9], ("Running. Measure two parts in a row at each check.".to_owned(), 0));
    assert_eq!(states[11].1, 1, "two yellows on the high side");
    let live = floor.look().unwrap();
    assert!(matches!(&live.alarms[0].signals[..], [Signal::PreControl { decision, high: true, running: true }] if decision == "adjust"));
    // The red after it, while qualifying again: out of specification, and not ready to start.
    assert_eq!((live.alarms[1].row, live.alarms[1].signals.len()), (12, 2));
    let (drawing, _) = live_chart(&floor.station, &floor.readings(), &live, Look { last: 5, ..LOOK }, US, Lang::Es).unwrap();
    let svg = drawing_to_svg(&drawing, &APP_PALETTE);
    assert!(svg.contains("LSE=25.05") && svg.contains(">13<") && !svg.contains(">1<"), "{svg}");
}

/// Every alarm an operator can read keeps the rules of In plain words, in both languages.
#[test]
fn alarms_are_written_in_plain_words() {
    let regional = US;
    let mut seen = std::collections::BTreeSet::new();
    let hold = |floor: &Floor, live: &Live, seen: &mut std::collections::BTreeSet<String>| {
        for alarm in &live.alarms {
            for signal in &alarm.signals {
                for lang in [Lang::En, Lang::Es] {
                    let (title, why) = signal_words(signal, alarm, &floor.station, &floor.readings(), regional, lang);
                    assert!(!title.contains('{') && !why.contains('{'), "{title} {why}");
                    check(&[format!("{title}. {why}")], lang).unwrap_or_else(|error| panic!("{error}"));
                    seen.insert(why);
                }
            }
        }
    };
    for chart in CHARTS {
        for seed in 0..12u64 {
            let mut random = Seeded(seed + 90);
            let mut floor = Floor::new(station(chart));
            let live = floor.enter_all(240, |station, i| {
                if station.counts() {
                    (if i > 60 && i % 31 == 0 { 0.0 } else { count(&mut random, i, 200.0) }, station.sized().then_some(200.0))
                } else {
                    let quiet = if i > 200 { 0.1 } else { 1.0 };
                    (25.0 + quiet * (reading(&mut random, i) - 25.0), None)
                }
            });
            hold(&floor, &live, &mut seen);
        }
    }
    assert!(seen.len() >= 24, "{} kinds of alarm: {seen:#?}", seen.len());
    for lang in [Lang::En, Lang::Es] {
        let floor = Floor::new(station("i-mr"));
        let words = limits_words(&floor.station, &floor.readings(), None, lang).unwrap();
        check(&[words], lang).unwrap();
    }
}

/// The chart keeps to the screen it is given and draws the last points only.
#[test]
fn the_chart_draws_the_last_points_at_the_screens_size() {
    let mut random = Seeded(3);
    let mut floor = Floor::new(station("xbar-r"));
    let live = floor.enter_all(200, |_, i| (reading(&mut random, i), None));
    for (look, points) in [(LOOK, 30), (Look { width: 340.0, height: 300.0, font: 13.0, last: 20 }, 20)] {
        let (drawing, _) = live_chart(&floor.station, &floor.readings(), &live, look, US, Lang::En).unwrap();
        assert_eq!((drawing.width, drawing.font_size), (look.width, look.font));
        assert!((drawing.height - look.height).abs() < 1.0, "{}", drawing.height);
        let drawn = drawing.shapes.iter().filter(|shape| shape.is_part("point") || shape.is_part("alarm")).count();
        assert_eq!(drawn, 2 * points);
        assert!(drawing.label.starts_with("Live chart of Diameter, 50 points. The last is "), "{}", drawing.label);
    }
}

/// A mistyped reading among those the limits came from: taken away, the limits wait for it again,
/// and one judged by limits given beforehand is judged again.
#[test]
fn an_undo_brings_the_limits_back_in_step() {
    let mut floor = Floor::new(station("i-mr"));
    let mut random = Seeded(5);
    for i in 0..20 {
        let value = if i == 19 { 25.9 } else { 25.0 + 0.01 * random.normal() };
        floor.enter(value, None);
    }
    let wrong = floor.station.limits.unwrap();
    assert_eq!((wrong.points, floor.station.judged), (20, 20));
    let undo = |floor: &mut Floor| {
        let found = find_columns(&floor.sheet, &floor.station).unwrap();
        floor.sheet = remove_last(&floor.sheet, &floor.station, &found).unwrap().0;
        settle(&mut floor.station, &readings(&floor.sheet, &found))
    };
    assert!(undo(&mut floor));
    assert_eq!(floor.station.limits, None);
    floor.enter(25.003, None);
    assert!(floor.station.limits.unwrap().sigma < wrong.sigma);
    // Past them, an undo changes nothing.
    floor.enter(25.0, None);
    assert!(!undo(&mut floor));
    assert_eq!(floor.station.judged, 20);

    let limits = Limits { mean: 25.0, sigma: Some(0.01), points: 0 };
    let mut known = Floor::new(Station { from: LimitsFrom::Known, limits: Some(limits), ..station("i-mr") });
    assert_eq!(known.enter(25.0, None).unwrap().alarms, []);
    assert_eq!(known.enter(25.045, None).unwrap().alarms.len(), 1);
    // Rows cleared in the worksheet itself, from where the station began on.
    known.station.start = 2;
    known.station.judged = 2;
    known.sheet = Worksheet::default();
    known.sheet = make_columns(&known.sheet, &mut known.station, None, None, &NAMES);
    let readings = known.readings();
    assert!(settle(&mut known.station, &readings));
    assert_eq!((known.station.start, known.station.judged, known.station.limits), (0, 0, Some(limits)));
}

/// The shift worked in the Learn article `plant-floor-data-entry`, to the digits it prints.
#[test]
fn the_learn_articles_shift() {
    let setup = Station {
        measure: "Diameter".into(),
        lsl: Some(7.95),
        usl: Some(8.05),
        tests: USUAL_TESTS.to_vec(),
        decimals: Some(3),
        ..station("i-mr")
    };
    let mut floor = Floor::new(setup);
    let first = [
        8.002, 7.996, 8.005, 7.999, 8.008, 7.994, 8.001, 8.004, 7.997, 8.0, 8.006, 7.993, 8.003, 7.998, 8.007, 8.001, 7.995, 8.002, 7.999,
        8.004,
    ];
    let words = |floor: &Floor, live: &Live| -> Vec<(String, String)> {
        let Some(alarm) = live.waiting().next() else { return vec![] };
        alarm.signals.iter().map(|signal| signal_words(signal, alarm, &floor.station, &floor.readings(), US, Lang::En)).collect()
    };
    for value in first {
        // Nothing to ask the engine about until the second reading.
        let live = floor.enter(value, None);
        assert!(live.is_none_or(|live| words(&floor, &live).is_empty()));
    }
    let limits = floor.station.limits.unwrap();
    assert_eq!((format!("{:.4}", limits.mean), format!("{:.5}", limits.sigma.unwrap())), ("8.0007".into(), "0.00625".into()));
    let live = floor.look().unwrap();
    let Points::Control { panels, .. } = &live.points else { panic!() };
    assert_eq!(
        (format!("{:.3}", panels[0].ucl[0].unwrap()), format!("{:.3}", panels[0].lcl[0].unwrap())),
        ("8.019".into(), "7.982".into())
    );
    assert!(live.odd.is_empty(), "the first readings are steady");

    floor.enter(8.003, None);
    floor.enter(7.999, None);
    let live = floor.enter(8.024, None).unwrap();
    let said = words(&floor, &live);
    assert_eq!(said[0].0, "Reading 23 is unusually high");
    assert!(said[0].1.starts_with("It comes to 8.024, above the top line of the chart, 8.0195."), "{}", said[0].1);
    assert_eq!(said[1].0, "Readings 22 and 23 are unusually far apart");
    floor.answer(22);
    // The decimal mark slips.
    let doubted = statlab_report::plant_floor::entry::doubt(&floor.station, &floor.readings(), 80.02, None).unwrap();
    assert_eq!(doubted.instead, Some(8.002));
    for value in [8.002, 7.998, 8.005, 8.008, 8.01, 8.012] {
        let live = floor.enter(value, None).unwrap();
        assert_eq!(words(&floor, &live), []);
    }
    let live = floor.enter(8.011, None).unwrap();
    assert_eq!(words(&floor, &live)[0].0, "4 of the last 5 readings lean toward the top line");
    floor.answer(29);
    for value in [8.001, 7.997] {
        let live = floor.enter(value, None).unwrap();
        assert_eq!(live.waiting().count(), 0);
    }
}
