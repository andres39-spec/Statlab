//! Help › Simulators' models (P10): the same seed gives the same process, large samples have the mean
//! and spread the model says, and each special cause, habit and setting does what it is described to do.

use statlab_data::simulators::catapult::{self, Ball, Catapult, DesignProblem, FACTORS, Factor, Kind, MIDDLE, Session};
use statlab_data::simulators::gage::{self, Gauge, Instrument, Study};
use statlab_data::simulators::line::{self, Act, CauseKind, Level, Process, Run};
use statlab_data::simulators::{deviation, mean, write_run};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn plan(seed: u32, level: Level) -> line::Plan {
    line::Plan { seed, level, size: 5, every: 20 }
}

/// A seed whose run has exactly these causes.
fn seed_with(level: Level, kinds: &[CauseKind]) -> u32 {
    (1..5000)
        .find(|&seed| Process::new(seed, level).causes.iter().map(|cause| cause.kind).collect::<Vec<_>>() == kinds)
        .expect("a seed with these causes")
}

fn turned(run: &Run, from: usize, to: usize) -> Vec<f64> {
    (from..=to).filter_map(|part| run.parts[part - 1]).collect()
}

fn sampled(run: &mut Run) {
    while run.act(Act::Sample) {}
}

/// Within four standard errors: a mean of n values of spread sigma, and their standard deviation.
fn holds(values: &[f64], center: f64, sigma: f64) {
    let n = values.len() as f64;
    let off = (mean(values) - center).abs() / (sigma / n.sqrt());
    assert!(off < 4.0, "the mean is {off} standard errors off");
    let off = (deviation(values) - sigma).abs() / (sigma / (2.0 * (n - 1.0)).sqrt());
    assert!(off < 4.0, "the spread is {off} standard errors off");
}

#[test]
fn a_seed_gives_the_same_run_whatever_is_done() {
    let seed = seed_with(Level::Easy, &[CauseKind::Chip]);
    let mut run = Run::new(plan(seed, Level::Easy));
    for act in [Act::Sample, Act::Adjust(0.004), Act::Sample, Act::Correct(true), Act::Sample, Act::Stop, Act::Sample] {
        assert!(run.act(act));
    }
    let again = Run::replay(run.plan, &run.acts);
    assert_eq!(run.parts, again.parts);
    assert_eq!(run.samples, again.samples);
    // The first twenty parts, before anything was done, are those of a run left alone.
    let mut alone = Run::new(line::Plan { size: 1, every: 60, ..run.plan });
    alone.act(Act::Sample);
    assert_eq!(run.parts[..20], alone.parts[..20]);
    assert_ne!(Process::new(1, Level::Easy).sigma, Process::new(2, Level::Easy).sigma);
}

#[test]
fn samples_are_the_last_parts_and_come_with_their_numbers() {
    let mut run = Run::new(plan(7, Level::Hard));
    run.act(Act::Sample);
    run.act(Act::Stop);
    run.act(Act::Sample);
    assert_eq!(run.samples[0].parts, [16, 17, 18, 19, 20]);
    // Fifteen minutes standing, then twenty more parts.
    assert_eq!(run.now, 55);
    assert_eq!(run.samples[1].parts, [51, 52, 53, 54, 55]);
    assert!(run.parts[20..35].iter().all(Option::is_none));
    let columns = run.columns(["Sample", "Part", "Diameter"]);
    assert_eq!(columns[1].values[5], Some(Value::Number(51.0)));
    assert_eq!(columns[2].values.len(), 10);
    sampled(&mut run);
    assert!(run.is_over() && !run.act(Act::Stop));
    assert!(run.now <= line::PARTS);
}

#[test]
fn the_undisturbed_line_scatters_by_its_sigma_about_the_target() {
    // Every seed's parts before anything happens, standardized by its own σ.
    let mut values = Vec::new();
    for seed in 1..=40 {
        let mut run = Run::new(plan(seed, Level::Easy));
        sampled(&mut run);
        let first = run.process.causes[0].start;
        let sigma = run.process.sigma;
        values.extend(turned(&run, 1, (first - 1).min(run.now)).into_iter().map(|x| (x - line::TARGET) / sigma));
    }
    assert!(values.len() > 8000);
    // Rounding to a micrometer adds 1/12 of its square to the variance, 0.2% of σ here.
    holds(&values, 0.0, 1.0);
}

#[test]
fn each_cause_moves_the_line_as_described() {
    for (kind, level) in [
        (CauseKind::Setup, Level::Easy),
        (CauseKind::Chip, Level::Medium),
        (CauseKind::Shift, Level::Easy),
        (CauseKind::Lot, Level::Easy),
        (CauseKind::Wear, Level::Easy),
    ] {
        let mut run = Run::new(plan(seed_with(level, &[kind]), level));
        sampled(&mut run);
        let cause = run.process.causes[0];
        let sigma = run.process.sigma;
        let after = turned(&run, cause.start, run.now);
        match kind {
            CauseKind::Lot => {
                assert!((2.2..=2.6).contains(&cause.size));
                holds(&after, line::TARGET, sigma * cause.size);
            }
            CauseKind::Wear => {
                // Without its climb, what is left is the lathe's own scatter.
                let flat: Vec<f64> = after.iter().enumerate().map(|(i, x)| x - cause.size * (i + 1) as f64 / 100.0).collect();
                holds(&flat, line::TARGET, sigma);
                assert!((1.0..=1.3).contains(&(cause.size / sigma)));
            }
            _ => {
                holds(&after, line::TARGET + cause.size, sigma);
                let (low, high) = if level == Level::Easy { (2.5, 3.5) } else { (1.5, 2.5) };
                assert!((low..=high).contains(&(cause.size.abs() / sigma)));
                assert!(kind != CauseKind::Chip || cause.size > 0.0);
            }
        }
        assert_eq!(
            cause.start,
            match kind {
                CauseKind::Setup => 1,
                CauseKind::Shift => 481,
                _ => cause.start,
            }
        );
    }
}

#[test]
fn levels_have_as_many_causes_as_they_say() {
    let counts = |level: Level| (1..=300).map(|seed| Process::new(seed, level).causes.len()).collect::<Vec<_>>();
    assert!(counts(Level::Easy).iter().all(|&n| n == 1));
    let medium = counts(Level::Medium);
    assert!(medium.iter().all(|n| (1..=2).contains(n)) && medium.contains(&1) && medium.contains(&2));
    let hard = counts(Level::Hard);
    assert!((0..=3).all(|n| hard.contains(&n)) && hard.iter().all(|&n| n <= 3));
}

#[test]
fn a_stop_finds_what_is_there_and_nothing_else() {
    let seed = seed_with(Level::Easy, &[CauseKind::Chip]);
    let mut run = Run::new(plan(seed, Level::Easy));
    let chip = run.process.causes[0];
    // Too early: a false alarm.
    run.act(Act::Sample);
    run.act(Act::Stop);
    assert!(run.stops[0].found.is_empty());
    while run.now < chip.start {
        run.act(Act::Sample);
    }
    run.act(Act::Stop);
    assert_eq!(run.stops[1].found, [0]);
    let from = run.now + 1;
    sampled(&mut run);
    holds(&turned(&run, from, run.now), line::TARGET, run.process.sigma);
    let debrief = run.debrief();
    assert_eq!(debrief.false_stops, 1);
    assert_eq!(debrief.causes[0].found, Some(run.stops[1].after));
    assert_eq!(debrief.causes[0].parts, run.stops[1].after + 1 - chip.start);
    assert_eq!(debrief.made, run.now - 2 * line::STOP_MINUTES);
    assert!(debrief.bad < debrief.bad_alone);
}

#[test]
fn an_adjustment_moves_every_later_part_and_a_stop_takes_it_out() {
    let mut run = Run::new(plan(3, Level::Hard));
    run.act(Act::Sample);
    assert!(run.act(Act::Adjust(0.0101)));
    assert_eq!(run.offset, 0.01);
    run.act(Act::Sample);
    let mut alone = Run::new(run.plan);
    alone.act(Act::Sample);
    alone.act(Act::Sample);
    for (moved, left) in run.parts[20..].iter().zip(&alone.parts[20..]) {
        assert!((moved.unwrap() - left.unwrap() - 0.01).abs() < 1e-9);
    }
    run.act(Act::Stop);
    assert_eq!(run.offset, 0.0);
    assert!(!run.act(Act::Adjust(f64::NAN)) && !run.act(Act::Adjust(2.0)) && !run.act(Act::Adjust(0.0002)));
    assert_eq!(run.moves.len(), 1);
}

#[test]
fn correcting_after_every_part_spreads_a_steady_line_by_the_root_of_two() {
    // Chasing a single part's error doubles the variance: each part carries its own luck and the last
    // one's. Hard runs without a cause are the steady ones.
    let (mut chased, mut alone) = (Vec::new(), Vec::new());
    for seed in 1..400 {
        if !Process::new(seed, Level::Hard).causes.is_empty() {
            continue;
        }
        let mut run = Run::new(line::Plan { seed, level: Level::Hard, size: 1, every: 10 });
        run.act(Act::Correct(true));
        sampled(&mut run);
        // One value a sample: within an interval the parts share the offset.
        let sigma = run.process.sigma;
        chased.extend(run.samples[1..].iter().map(|sample| (sample.sizes[0] - line::TARGET) / sigma));
        let debrief = run.debrief();
        assert!(debrief.spread > debrief.spread_alone);
        alone.push(debrief.spread_alone / sigma);
    }
    assert!(chased.len() > 5000);
    // Neighbors share a term, so the spread's own error is larger than for independent values: 1.5 times.
    let n = chased.len() as f64;
    assert!((deviation(&chased) - 2f64.sqrt()).abs() < 4.0 * 1.5 * 2f64.sqrt() / (2.0 * n).sqrt(), "{}", deviation(&chased));
    assert!((mean(&alone) - 1.0).abs() < 0.01);
}

// ---- The gauge ------------------------------------------------------------------------------------

fn study(seed: u32, instrument: Instrument) -> gage::Plan {
    gage::Plan { seed, instrument, study: Study::Crossed, parts: 10, operators: 3, trials: 3, shuffled: true }
}

#[test]
fn a_larger_study_repeats_a_smaller_ones_readings() {
    let gauge = Gauge::new(11, Instrument::Average);
    let small = gauge.crossed(&study(11, Instrument::Average));
    let large = gauge.crossed(&gage::Plan { parts: 20, operators: 5, trials: 5, ..study(11, Instrument::Average) });
    assert_eq!(small.len(), 90);
    for reading in &small {
        let same = large.iter().find(|r| (r.trial, r.operator, r.part) == (reading.trial, reading.operator, reading.part));
        assert_eq!(same.unwrap().value, reading.value);
    }
    assert!(small.windows(2).any(|pair| pair[1].part != pair[0].part + 1));
}

#[test]
fn readings_have_the_bias_the_slope_and_the_scatter_of_the_model() {
    for instrument in [Instrument::Good, Instrument::Average, Instrument::Poor] {
        // Each reading's error less what the model expects, over its standard deviation with the rounding's.
        let mut errors = Vec::new();
        for seed in 1..=30 {
            let gauge = Gauge::new(seed, instrument);
            let step = (1.0 / gauge.steps).powi(2) / 12.0;
            for r in gauge.crossed(&gage::Plan { parts: 20, operators: 5, trials: 5, ..study(seed, instrument) }) {
                let size = gauge.sizes[r.part];
                let sigma = ((gauge.sigma * gauge.habits[r.operator].scatter).powi(2) + step).sqrt();
                errors.push((r.value - size - gauge.error_at(size, r.operator)) / sigma);
            }
        }
        holds(&errors, 0.0, 1.0);
    }
}

#[test]
fn the_three_instruments_are_what_they_are_called() {
    let shares = |instrument: Instrument| {
        (1..=200).map(|seed| Gauge::new(seed, instrument).truth(&study(seed, instrument)).share).collect::<Vec<_>>()
    };
    let good = mean(&shares(Instrument::Good));
    assert!((5.0..10.0).contains(&good), "{good}");
    let average = mean(&shares(Instrument::Average));
    assert!((12.0..28.0).contains(&average), "{average}");
    let poor = mean(&shares(Instrument::Poor));
    assert!(poor > 30.0, "{poor}");
    let mut seen: Vec<Instrument> = (1..30).map(|seed| Gauge::new(seed, Instrument::Unknown).instrument).collect();
    seen.dedup();
    assert!([Instrument::Good, Instrument::Average, Instrument::Poor].iter().all(|kind| seen.contains(kind)));
}

#[test]
fn a_remembered_order_makes_the_gauge_look_steadier() {
    // The spread of each cell's repeats about its mean, pooled over many studies, against the truth.
    let within = |shuffled: bool| {
        let mut sum = 0.0;
        for seed in 1..=60 {
            let gauge = Gauge::new(seed, Instrument::Average);
            let plan = gage::Plan { shuffled, ..study(seed, Instrument::Average) };
            let truth = gauge.truth(&plan).repeatability;
            let readings = gauge.crossed(&plan);
            for cell in 0..30 {
                let values: Vec<f64> = readings.iter().filter(|r| r.operator * 10 + r.part == cell).map(|r| r.value).collect();
                sum += (deviation(&values) / truth).powi(2) / 1800.0;
            }
        }
        sum
    };
    // 3,600 degrees of freedom: a standard error of 2.4%, more with the operators' own scatters.
    assert!((within(true) - 1.0).abs() < 0.12, "{}", within(true));
    // Later readings keep 40% of their own luck: 0.16 of the variance.
    assert!((within(false) - 0.16).abs() < 0.03, "{}", within(false));
}

#[test]
fn the_masters_show_the_bias_a_crossed_study_cannot() {
    let mut errors = Vec::new();
    for seed in 1..=40 {
        let gauge = Gauge::new(seed, Instrument::Good);
        let readings = gauge.masters();
        assert_eq!(readings.len(), 50);
        let sigma = ((gauge.sigma * gauge.habits[0].scatter).powi(2) + 1e-6 / 12.0).sqrt();
        errors.extend(readings.iter().map(|&(m, y)| (y - gage::MASTERS[m] - gauge.error_at(gage::MASTERS[m], 0)) / sigma));
        assert!((0.001..=0.006).contains(&gauge.bias.abs()));
    }
    holds(&errors, 0.0, 1.0);
}

// ---- The catapult ---------------------------------------------------------------------------------

#[test]
fn distances_follow_the_mechanics() {
    let catapult = Catapult::new(5);
    // Worked out apart from the engine: the band's work by quadrature and the flight by SciPy's DOP853 at a
    // tolerance of 1e-12, for this seed's band.
    assert!((catapult.stiffness - 42.874117459385154).abs() < 1e-9 && (catapult.efficiency - 0.5855743902436332).abs() < 1e-12);
    assert!((catapult.expected(&MIDDLE, 0) - 218.255229456797).abs() < 0.002);
    let foam = MIDDLE.with(Factor::Ball, 0.0).with(Factor::Stop, 137.0).with(Factor::Pull, 178.0);
    assert!((catapult.expected(&foam, 0) - 212.350765810810).abs() < 0.002);
    let middle = catapult.expected(&MIDDLE, 0);
    assert!((100.0..400.0).contains(&middle), "{middle}");
    let effects = catapult.effects(&MIDDLE);
    // A longer pull and a tighter band throw farther.
    assert!(effects[0] > 30.0 && effects[3] > 30.0, "{effects:?}");
    // The stop angle bends: the middle throws farther than the mean of its ends.
    let at = |factor: Factor, value: f64| catapult.expected(&MIDDLE.with(factor, value), 0);
    assert!(at(Factor::Stop, 120.0) > 0.5 * (at(Factor::Stop, 100.0) + at(Factor::Stop, 140.0)) + 5.0);
    // And the pull matters more at a stop far from it than at one near it: they work together.
    let pull_at = |stop: f64| {
        let here = MIDDLE.with(Factor::Stop, stop);
        catapult.expected(&here.with(Factor::Pull, 180.0), 0) - catapult.expected(&here.with(Factor::Pull, 150.0), 0)
    };
    assert!((pull_at(130.0) - pull_at(105.0)).abs() > 15.0, "{} {}", pull_at(105.0), pull_at(130.0));
    // Every setting of every catapult gives a finite throw.
    for seed in 1..=20 {
        let catapult = Catapult::new(seed);
        for corner in 0..64_u32 {
            let settings = FACTORS.iter().enumerate().fold(MIDDLE, |s, (i, &factor)| {
                let (low, high) = factor.range().unwrap_or((0.0, 1.0));
                s.with(factor, if corner >> i & 1 == 1 { high } else { low })
            });
            let distance = catapult.expected(&settings, 0);
            assert!((0.0..700.0).contains(&distance), "{settings:?}: {distance}");
        }
        // The target can be reached from the middle settings.
        let reach: Vec<f64> = [150.0, 180.0]
            .map(|pull| catapult.expected(&MIDDLE.with(Factor::Pull, pull).with(Factor::Tension, if pull > 160.0 { 12.0 } else { 4.0 }), 0))
            .to_vec();
        assert!(reach[0] < catapult.target && catapult.target < reach[1], "{reach:?} {}", catapult.target);
    }
}

#[test]
fn shots_scatter_about_the_expected_distance_and_the_band_tires() {
    // Each shot less what its place in the session expects, over many catapults.
    let (mut errors, mut late) = (Vec::new(), Vec::new());
    for seed in 1..=30 {
        let catapult = Catapult::new(seed);
        for shot in 0..catapult::MOST_SHOTS {
            let expected = catapult.expected(&MIDDLE, shot);
            let (_, distance) = catapult.shoot(&MIDDLE, shot);
            assert_eq!(distance, distance.round());
            errors.push((distance - expected) / expected);
            if shot >= 100 {
                late.push(expected / catapult.expected(&MIDDLE, 0));
            }
        }
    }
    let spread = deviation(&errors);
    assert!((mean(&errors)).abs() < 4.0 * spread / (errors.len() as f64).sqrt() + 1e-4);
    // The speed's 0.8% makes about 1.4% of the distance; the angle and the tape add a little.
    assert!((0.010..0.022).contains(&spread), "{spread}");
    assert!(late.iter().all(|&left| (0.80..0.98).contains(&left)));
}

#[test]
fn a_session_replays_and_counts_the_shots_at_the_target() {
    let mut session = Session::new(9);
    let aim = MIDDLE.with(Factor::Pull, 170.0);
    session.shoot(&MIDDLE, Kind::Free);
    session.shoot(&MIDDLE, Kind::Aimed);
    for _ in 0..5 {
        session.shoot(&aim, Kind::Aimed);
    }
    let (settings, distances) = session.at_target().unwrap();
    assert_eq!((settings, distances.len()), (aim, 5));
    let acts: Vec<_> = session.shots.iter().zip(&session.kinds).map(|((s, _), kind)| (*s, *kind)).collect();
    assert_eq!(Session::replay(9, &acts).shots, session.shots);
    assert_eq!(session.shoot(&MIDDLE.with(Factor::Cup, 31.0), Kind::Free), None);
    session.shoot(&MIDDLE, Kind::Design);
    session.shoot(&MIDDLE, Kind::Free);
    let names = ["Shot", "Pull", "Stop", "Hook", "Tension", "Cup", "Ball", "Distance"].map(str::to_owned);
    let columns = catapult::shot_columns(&session, &names, ["Foam", "Rubber"]);
    assert_eq!(columns[0].values.len(), 8);
    assert_eq!(columns[0].values[7], Some(Value::Number(9.0)));
    assert_eq!(columns[6].values[0], Some(Value::Text("Rubber".to_owned())));
}

#[test]
fn a_design_is_read_from_its_columns() {
    let number = |name: &str, values: &[f64]| Column {
        name: name.to_owned(),
        kind: ColumnType::Numeric,
        values: values.iter().map(|&x| if x.is_nan() { None } else { Some(Value::Number(x)) }).collect(),
    };
    let words = |values: &[&str]| Column {
        name: "Ball".to_owned(),
        kind: ColumnType::Text,
        values: values.iter().map(|x| Some(Value::Text((*x).to_owned()))).collect(),
    };
    let sheet = Worksheet { columns: vec![number("Pull", &[150.0, 180.0]), words(&["Foam", " goma "])] };
    let columns = [Some(0), None, None, None, None, Some(1)];
    let balls: [&[&str]; 2] = [&["Foam", "Espuma"], &["Rubber", "Goma"]];
    let runs = catapult::read_design(&sheet, &columns, &MIDDLE, balls).unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!((runs[0].1.pull, runs[0].1.ball), (150.0, Ball::Foam));
    assert_eq!((runs[1].1.ball, runs[1].1.stop), (Ball::Rubber, 120.0));
    let far = Worksheet { columns: vec![number("Pull", &[150.0, 190.0])] };
    let one = [Some(0), None, None, None, None, None];
    assert_eq!(catapult::read_design(&far, &one, &MIDDLE, balls), Err(DesignProblem::Cell { row: 1, factor: Factor::Pull }));
    let blank = Worksheet { columns: vec![number("Pull", &[f64::NAN])] };
    assert_eq!(catapult::read_design(&blank, &one, &MIDDLE, balls), Err(DesignProblem::Empty));
}

// ---- The worksheet --------------------------------------------------------------------------------

#[test]
fn a_run_writes_new_columns_once_and_then_its_new_rows() {
    let mut run = Run::new(plan(2, Level::Easy));
    let names = ["Sample", "Part", "Diameter"];
    let mine = Column { name: "Part".to_owned(), kind: ColumnType::Text, values: vec![Some(Value::Text("mine".to_owned()))] };
    run.act(Act::Sample);
    let (sheet, written) = write_run(&Worksheet { columns: vec![mine.clone()] }, &run.columns(names), &[], 0);
    assert_eq!(written, ["Sample", "Part_2", "Diameter"]);
    assert_eq!(sheet.columns[0], mine);
    // A cell the learner changed stays; the next sample goes under it.
    let mut edited = sheet;
    edited.columns[3].values[0] = Some(Value::Number(1.0));
    run.act(Act::Sample);
    let (sheet, again) = write_run(&edited, &run.columns(names), &written, 5);
    assert_eq!(again, written);
    assert_eq!(sheet.columns[3].values.len(), 10);
    assert_eq!(sheet.columns[3].values[0], Some(Value::Number(1.0)));
    // A sample taken back with Undo comes back with the next one.
    let mut undone = sheet.clone();
    undone.columns[1..].iter_mut().for_each(|column| column.values.truncate(5));
    let mut more = run.clone();
    more.act(Act::Sample);
    let (whole, _) = write_run(&undone, &more.columns(names), &written, 10);
    assert_eq!(whole.columns[2].values[5..], more.columns(names)[1].values[5..]);
    // A renamed column: the whole run goes into new ones.
    let mut renamed = sheet;
    renamed.columns[3].name = "Mine".to_owned();
    let (sheet, new) = write_run(&renamed, &run.columns(names), &written, 5);
    assert_eq!(new, ["Sample_2", "Part_3", "Diameter"]);
    assert_eq!(sheet.columns[6].values.len(), 10);
}

#[test]
fn what_the_browser_keeps_plays_back() {
    use statlab_data::simulators::saved::{CatapultSaved, Design, LineSaved, Saved, Which};
    let mut run = Run::new(plan(21, Level::Medium));
    for act in [Act::Sample, Act::Adjust(-0.003), Act::Correct(true), Act::Sample, Act::Stop] {
        run.act(act);
    }
    let design = Design { shot: 3, response: Some("Distance".to_owned()), ..Design::default() };
    let saved = Saved {
        which: Which::Catapult,
        line: Some(LineSaved { plan: run.plan, acts: run.acts.clone(), names: vec!["Sample".to_owned()], over: true }),
        gage: None,
        catapult: Some(CatapultSaved {
            seed: 4,
            shots: vec![(MIDDLE, Kind::Aimed)],
            names: Vec::new(),
            over: false,
            design: design.clone(),
        }),
    };
    let back = Saved::read(&saved.text().unwrap()).unwrap();
    assert_eq!(back.which, Which::Catapult);
    let line = back.line.unwrap();
    assert_eq!(Run::replay(line.plan, &line.acts).parts, run.parts);
    let catapult = back.catapult.unwrap();
    assert_eq!((catapult.shots, catapult.design), (vec![(MIDDLE, Kind::Aimed)], design));
    assert!(Saved::read("{\"line\": 3}").is_none() && Saved::read("").is_none());
}
