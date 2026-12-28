//! Help › Simulators' debriefs and pictures (P10): over many seeds and ways of playing, in both
//! languages, In plain words keep their rules, no placeholder is left unfilled, and every picture
//! stays inside its frame.

use statlab_data::simulators::catapult::{FACTORS, Factor, Kind, MIDDLE, Session};
use statlab_data::simulators::gage::{Gauge, Instrument, Plan, Study};
use statlab_data::simulators::line::{self, Act, Level, Run};
use statlab_report::charts::axes::Decimal;
use statlab_report::charts::shapes::{APP_PALETTE, Drawing, Kind as ShapeKind, drawing_to_svg};
use statlab_report::i18n::Lang;
use statlab_report::simulators::words::WORDS;
use statlab_report::simulators::{
    Page, StudyResult, Told, catapult_debrief, catapult_picture, crossed_errors, gauge_chart, gauge_debrief, gauge_picture, line_chart,
    line_debrief, line_picture, master_errors, signal_chance, stop_words,
};
use statlab_report::views::plain;

const EN: Page = Page { lang: Lang::En, decimal: Decimal::Point };
const ES: Page = Page { lang: Lang::Es, decimal: Decimal::Comma };

fn is_well_told(told: &Told, page: Page, what: &str) {
    if let Err(problem) = plain::check(&told.plain, page.lang) {
        panic!("{what}: {problem}");
    }
    for text in told.plain.iter().chain(&told.details) {
        assert!(!text.contains(['{', '}']) && !text.contains("NaN") && !text.contains("inf"), "{what}: {text}");
    }
}

/// Every point is inside the drawing, and the drawing has its name.
fn is_inside(drawing: &Drawing, what: &str) {
    assert!(!drawing.label.is_empty() && !drawing.label.contains('{'), "{what}: {}", drawing.label);
    let points: Vec<[f64; 2]> = drawing
        .shapes
        .iter()
        .flat_map(|shape| match &shape.kind {
            ShapeKind::Line { x1, y1, x2, y2, .. } => vec![[*x1, *y1], [*x2, *y2]],
            ShapeKind::Circle { cx, cy, .. } => vec![[*cx, *cy]],
            ShapeKind::Path { points, .. } => points.clone(),
            ShapeKind::Text { x, y, .. } => vec![[*x, *y]],
            _ => Vec::new(),
        })
        .collect();
    for [x, y] in points {
        assert!((-0.5..=drawing.width + 0.5).contains(&x) && (-0.5..=drawing.height + 0.5).contains(&y), "{what}: ({x}, {y})");
    }
    assert!(drawing_to_svg(drawing, &APP_PALETTE).starts_with("<svg"));
}

/// Ways to play the line: leave it alone, stop when a sample's average leaves 3-sigma limits, correct
/// after every sample, or stop for nothing twice.
fn play(seed: u32, level: Level, way: usize) -> Run {
    let mut run = Run::new(line::Plan { seed, level, size: [5, 5, 3, 1][way], every: 20 });
    if way == 2 {
        run.act(Act::Correct(true));
    }
    let limit = 3.0 * run.process.sigma / 5f64.sqrt();
    while run.act(Act::Sample) {
        let off = run.samples.last().unwrap().mean() - line::TARGET;
        if (way == 1 && off.abs() > limit) || (way == 3 && run.samples.len() % 11 == 4) {
            run.act(Act::Stop);
            for page in [EN, ES] {
                assert!(!stop_words(&run, page).contains('{'));
            }
        }
        if way == 3 && run.now > 700 {
            break;
        }
    }
    run
}

#[test]
fn every_run_of_the_line_is_told_in_plain_words() {
    for seed in 1..=80 {
        for level in [Level::Easy, Level::Medium, Level::Hard] {
            for way in 0..4 {
                let run = play(seed, level, way);
                for page in [EN, ES] {
                    let what = format!("line {seed} {level:?} {way} {:?}", page.lang);
                    is_well_told(&line_debrief(&run, page), page, &what);
                    is_inside(&line_chart(&run, true, page), &what);
                    is_inside(&line_chart(&run, false, page), &what);
                    is_inside(&line_picture(&run, page), &what);
                }
            }
        }
    }
    let fresh = Run::new(line::Plan { seed: 1, level: Level::Easy, size: 5, every: 20 });
    is_inside(&line_picture(&fresh, EN), "fresh");
    is_inside(&line_chart(&fresh, false, EN), "fresh");
}

#[test]
fn stopping_at_a_signal_saves_shafts_and_chasing_costs_them() {
    // Over many seeds: a stop at the first point past the limits leaves fewer bad shafts than leaving
    // the lathe alone, and correcting after every shaft scatters a steady lathe more.
    let bad = |way: usize| (1..=60).map(move |seed| play(seed, Level::Easy, way).debrief()).map(|d| (d.bad, d.bad_alone));
    let (with, without) = bad(1).fold((0, 0), |sum, pair| (sum.0 + pair.0, sum.1 + pair.1));
    assert!(with * 4 < without, "{with} {without}");
    let steady = (1..200).find(|&seed| line::Process::new(seed, Level::Hard).causes.is_empty()).unwrap();
    let told = line_debrief(&play(steady, Level::Hard, 2), EN).plain.join(" ");
    assert!(told.contains("Nothing special happened") && told.contains("chasing that luck"), "{told}");
}

#[test]
fn the_chance_of_a_signal_is_the_xbar_charts() {
    // Montgomery, Introduction to Statistical Quality Control, section 6.2.6: with n = 5 and L = 3 a shift
    // of 2 standard deviations is missed with β = 0.0708 (Φ(−1.47), which rounds the argument).
    assert!((signal_chance(2.0, 5) - (1.0 - 0.0705)).abs() < 5e-4);
    assert!((signal_chance(0.0, 5) - 0.0026998).abs() < 1e-7);
}

#[test]
fn every_gauge_study_is_told_in_plain_words() {
    for seed in 1..=60 {
        for instrument in [Instrument::Good, Instrument::Average, Instrument::Poor, Instrument::Unknown] {
            let gauge = Gauge::new(seed, instrument);
            for (operators, shuffled) in [(3, true), (2, false), (1, true), (5, true)] {
                let plan = Plan { seed, instrument, study: Study::Crossed, parts: 10, operators, trials: 2, shuffled };
                let truth = gauge.truth(&plan);
                let study = StudyResult::Crossed {
                    repeatability: truth.repeatability,
                    reproducibility: truth.reproducibility,
                    gauge: truth.gauge,
                    part: truth.part,
                    share: truth.share,
                };
                for (page, study) in [(EN, Some(study)), (ES, Some(study)), (EN, None)] {
                    let what = format!("gauge {seed} {instrument:?} {operators}");
                    is_well_told(&gauge_debrief(&gauge, &plan, study, page), page, &what);
                    let readings = gauge.crossed(&plan);
                    is_inside(&gauge_chart(&gauge, &crossed_errors(&gauge, &readings), page), &what);
                    is_inside(&gauge_picture(readings.last().map(|r| r.value), gauge.steps, page), &what);
                }
            }
            let plan = Plan { seed, instrument, study: Study::Masters, parts: 10, operators: 3, trials: 3, shuffled: true };
            for page in [EN, ES] {
                let what = format!("masters {seed} {instrument:?}");
                let study = StudyResult::Masters { slope: gauge.slope, bias: gauge.bias };
                is_well_told(&gauge_debrief(&gauge, &plan, Some(study), page), page, &what);
                is_inside(&gauge_chart(&gauge, &master_errors(&gauge.masters()), page), &what);
            }
        }
    }
    is_inside(&gauge_picture(None, 1000.0, ES), "no reading");
}

#[test]
fn every_session_of_the_catapult_is_told_in_plain_words() {
    for seed in 1..=60 {
        let mut session = Session::new(seed);
        for page in [EN, ES] {
            is_well_told(&catapult_debrief(&session, page), page, "no shots");
            is_inside(&catapult_picture(&session, &MIDDLE, page), "no shots");
        }
        for (i, factor) in FACTORS.iter().cycle().take(14).enumerate() {
            let (low, high) = factor.range().unwrap_or((0.0, 1.0));
            session.shoot(&MIDDLE.with(*factor, if i < 6 { low } else { high }), Kind::Free);
            is_inside(&catapult_picture(&session, &MIDDLE, EN), "a shot");
        }
        // Aim by moving the pull angle until the long run is on the target, and once without doing so.
        let aim = (150..=180).map(f64::from).min_by(|a, b| {
            let off = |pull: f64| (session.catapult.expected(&MIDDLE.with(Factor::Pull, pull), 14) - session.catapult.target).abs();
            off(*a).total_cmp(&off(*b))
        });
        for (pull, shots) in [(150.0, 5), (aim.unwrap(), 5), (180.0, 1)] {
            for _ in 0..shots {
                session.shoot(&MIDDLE.with(Factor::Pull, pull), Kind::Aimed);
            }
            for page in [EN, ES] {
                is_well_told(&catapult_debrief(&session, page), page, &format!("catapult {seed}"));
                is_inside(&catapult_picture(&session, &MIDDLE, page), "aimed");
            }
        }
    }
}

#[test]
fn every_word_is_in_both_languages_with_the_same_places() {
    let places = |text: &str| {
        let mut found: Vec<String> =
            text.split('{').skip(1).filter_map(|rest| rest.split_once('}')).map(|(name, _)| name.to_owned()).collect();
        found.sort();
        found.dedup();
        found
    };
    for (key, words) in WORDS {
        assert!(!words.en.is_empty() && !words.es.is_empty(), "{key}");
        if *key != "linePlainWear" {
            assert_eq!(places(words.en), places(words.es), "{key}");
        }
    }
    let keys: std::collections::HashSet<_> = WORDS.iter().map(|(key, _)| key).collect();
    assert_eq!(keys.len(), WORDS.len());
}
