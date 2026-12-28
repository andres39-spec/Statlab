//! Help › Simulators' pictures and debriefs (P10): the lathe, the gauge and the catapult drawn as
//! chart shapes, and what really happened told in plain words with the learner's own numbers, with
//! the model's details beside it. The models are statlab-data's `simulators`.

pub mod words;

use statlab_data::js;
use statlab_data::simulators::catapult::{self, Ball, FACTORS, Factor, MIDDLE, Session, Settings};
use statlab_data::simulators::gage::{self, Gauge, Reading, Study};
use statlab_data::simulators::line::{self, Cause, CauseKind, Level, Run};
use statlab_data::simulators::mean;

use crate::charts::axes::{AxisSpec, Decimal, FrameOptions, format_tick, frame, max_of, min_of};
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Point, Shape};
use crate::i18n::{Lang, Localized, translate};
use words::*;

/// The language and the decimal mark of a person's words and pictures.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    pub lang: Lang,
    pub decimal: Decimal,
}

impl Page {
    fn t(self, text: Localized, vars: &[(&str, &str)]) -> String {
        translate(&text, self.lang, vars)
    }

    /// A number with this many decimals, without a minus sign on a zero.
    pub fn number(self, value: f64, decimals: usize) -> String {
        let rounded: f64 = js::to_fixed(value, decimals).parse().unwrap_or(value);
        format_tick(rounded + 0.0, decimals, self.decimal)
    }

    fn whole(self, value: usize) -> String {
        value.to_string()
    }

    /// A count in words: none, one or many.
    fn count(self, n: usize, [none, one, many]: [Localized; 3]) -> String {
        let text = match n {
            0 => none,
            1 => one,
            _ => many,
        };
        self.t(text, &[("n", &n.to_string())])
    }

    /// `a, b and c`.
    fn list(self, items: &[String]) -> String {
        match items {
            [] => String::new(),
            [only] => only.clone(),
            [first @ .., last] => format!("{} {} {last}", first.join(", "), lineAnd.get(self.lang)),
        }
    }
}

/// A debrief: its paragraphs for anyone, and those for a specialist.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub plain: Vec<String>,
    pub details: Vec<String>,
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

// ---- The machining line ---------------------------------------------------------------------------

/// What a stop found, in words.
pub fn found_words(kind: CauseKind) -> Localized {
    match kind {
        CauseKind::Setup => lineFoundSetup,
        CauseKind::Wear => lineFoundWear,
        CauseKind::Chip => lineFoundChip,
        CauseKind::Shift => lineFoundShift,
        CauseKind::Lot => lineFoundLot,
    }
}

fn mark_words(kind: CauseKind) -> Localized {
    match kind {
        CauseKind::Setup => lineMarkSetup,
        CauseKind::Wear => lineMarkWear,
        CauseKind::Chip => lineMarkChip,
        CauseKind::Shift => lineMarkShift,
        CauseKind::Lot => lineMarkLot,
    }
}

/// What the last stop came to, told at once.
pub fn stop_words(run: &Run, page: Page) -> String {
    let Some(stop) = run.stops.last() else { return String::new() };
    if stop.found.is_empty() {
        return if stop.offset == 0.0 {
            page.t(lineFoundNothing, &[])
        } else {
            page.t(lineFoundOffset, &[("offset", &page.number(stop.offset, 3))])
        };
    }
    let found: Vec<String> = stop.found.iter().map(|&i| page.t(found_words(run.process.causes[i].kind), &[])).collect();
    page.t(lineFound, &[("what", &page.list(&found))])
}

/// The hour a minute of the run falls at: the first shift starts at 6:00.
pub fn clock(minute: usize) -> String {
    let at = 6 * 60 + minute;
    format!("{}:{:02}", at / 60 % 24, at % 60)
}

/// The lathe with the shaft it turns, and the last sample between the drawing's limits, much enlarged.
pub fn line_picture(run: &Run, page: Page) -> Drawing {
    let (width, height) = (480.0, 170.0);
    let mut shapes =
        vec![Shape::text(width / 2.0, 14.0, page.t(linePictureTitle, &[]), ColorRole::Text).anchor(Anchor::Middle).bold(true).size(12.0)];
    // The headstock with its chuck, the shaft, the tailstock and the bed.
    let gray = |x: f64, y: f64, w: f64, h: f64| Shape::rect(x, y, w, h, Some(ColorRole::Grid), ColorRole::Axis, 1.0);
    shapes.extend([
        gray(12.0, 46.0, 46.0, 84.0),
        gray(58.0, 60.0, 16.0, 56.0),
        Shape::rect(74.0, 75.0, 150.0, 26.0, Some(ColorRole::Paper), ColorRole::Point, 1.5).part("shaft"),
        Shape::line(68.0, 88.0, 236.0, 88.0, ColorRole::Muted, 1.0).dash(true),
        Shape::polygon(vec![[224.0, 88.0], [238.0, 80.0], [238.0, 96.0]], ColorRole::Grid, ColorRole::Axis, 1.0),
        gray(238.0, 70.0, 24.0, 60.0),
        gray(12.0, 130.0, 250.0, 14.0),
        // The insert and its holder, cutting along the shaft as the run goes on.
        {
            let at = 90.0 + 118.0 * (run.now as f64 / line::PARTS as f64).min(1.0);
            Shape::polygon(
                vec![[at, 101.0], [at + 10.0, 113.0], [at + 10.0, 130.0], [at - 10.0, 130.0], [at - 10.0, 113.0]],
                ColorRole::Series2,
                ColorRole::Axis,
                1.0,
            )
            .part("insert")
        },
    ]);
    // The scale: the drawing's limits, the target and the last sample's shafts.
    let y = |size: f64| 88.0 - (size - line::TARGET) / (line::UPPER - line::TARGET) * 38.0;
    let (left, right) = (300.0, 420.0);
    for (size, color, dash) in
        [(line::UPPER, ColorRole::Limit, false), (line::TARGET, ColorRole::Center, true), (line::LOWER, ColorRole::Limit, false)]
    {
        shapes.push(Shape::line(left, y(size), right, y(size), color, 1.5).dash(dash));
        shapes.push(Shape::text(right + 5.0, y(size) + 4.0, page.number(size, 3), ColorRole::Muted).size(11.0));
    }
    let label = match run.samples.last() {
        None => page.t(linePictureNone, &[]),
        Some(sample) => {
            let step = (right - left) / (sample.sizes.len() + 1) as f64;
            for (i, (&size, part)) in sample.sizes.iter().zip(&sample.parts).enumerate() {
                let color = if line::is_bad(size) { ColorRole::Limit } else { ColorRole::Point };
                let at = y(size).clamp(26.0, height - 8.0);
                shapes.push(Shape::circle(left + step * (i + 1) as f64, at, 4.0, Some(color), color, 1.0).part("dot").tip(format!(
                    "{} {part}: {} mm",
                    page.t(linePart, &[]),
                    page.number(size, 3)
                )));
            }
            page.t(
                linePictureLabel,
                &[
                    ("mean", &page.number(sample.mean(), 4)),
                    ("lower", &page.number(line::LOWER, 3)),
                    ("upper", &page.number(line::UPPER, 3)),
                ],
            )
        }
    };
    Drawing { width, height, label, font_size: 12.0, shapes }
}

/// Every shaft measured, in order, against the drawing's limits; with the truth, where the lathe ran and
/// what happened when. No control limits: drawing those is the learner's part.
pub fn line_chart(run: &Run, truth: bool, page: Page) -> Drawing {
    let points: Vec<(usize, f64)> =
        run.samples.iter().flat_map(|sample| sample.parts.iter().copied().zip(sample.sizes.iter().copied())).collect();
    let center = |part: usize| {
        let moved: f64 = run.moves.iter().filter(|(after, _)| *after < part).map(|(_, by)| by).sum();
        let taken: f64 = run.stops.iter().filter(|stop| stop.after < part).map(|stop| stop.offset).sum();
        run.center(part) + moved - taken
    };
    let sizes = || points.iter().map(|point| point.1);
    let (low, high) = (min_of(line::LOWER, sizes()), max_of(line::UPPER, sizes()));
    let mut options = FrameOptions::new(
        640.0,
        300.0,
        12.0,
        AxisSpec::Linear {
            lo: 0.0,
            hi: if truth { run.now.max(1) } else { line::PARTS } as f64,
            pad: Some(0.02),
            zero: false,
            integer: true,
        },
        AxisSpec::linear(low, high, 0.08),
        page.decimal,
    );
    options.title = Some(page.t(if truth { lineChartTruth } else { lineChartTitle }, &[]));
    options.x_title = Some(page.t(lineChartX, &[]));
    options.y_title = Some(page.t(lineChartY, &[]));
    options.top_room = truth.then_some(28.0);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (size, color, dash) in
        [(line::UPPER, ColorRole::Limit, false), (line::TARGET, ColorRole::Center, true), (line::LOWER, ColorRole::Limit, false)]
    {
        shapes.push(Shape::line(f.left, f.y(size), f.right, f.y(size), color, 1.2).dash(dash).part("spec"));
    }
    for (part, size) in &points {
        let color = if line::is_bad(*size) { ColorRole::Limit } else { ColorRole::Point };
        shapes.push(Shape::circle(f.x(*part as f64), f.y(*size), 2.4, Some(color), color, 1.0).part("dot").tip(format!(
            "{} {part}: {} mm",
            page.t(linePart, &[]),
            page.number(*size, 3)
        )));
    }
    if truth {
        let marks = run
            .process
            .causes
            .iter()
            .filter(|cause| cause.start <= run.now)
            .map(|cause| (cause.start, mark_words(cause.kind), ColorRole::Series2));
        let stops = run.stops.iter().map(|stop| (stop.after, lineMarkStop, ColorRole::Muted));
        // The names on two rows, so neighbors do not cover each other.
        for (i, (at, name, color)) in marks.chain(stops).enumerate() {
            let x = f.x(at as f64);
            shapes.push(Shape::line(x, f.top, x, f.bottom, color, 1.2).dash(true).part("mark"));
            let end = x > (f.left + f.right) / 2.0;
            shapes.push(
                Shape::text(x + if end { -3.0 } else { 3.0 }, f.top - 5.0 - 13.0 * (i % 2) as f64, page.t(name, &[]), color)
                    .anchor(if end { Anchor::End } else { Anchor::Start })
                    .size(11.0),
            );
        }
        let path: Vec<Point> = (1..=run.now)
            .filter(|&part| run.parts[part - 1].is_some())
            .map(|part| [f.x(part as f64), f.y(center(part)).clamp(f.top, f.bottom)])
            .collect();
        if path.len() > 1 {
            shapes.push(Shape::path(path, ColorRole::Series2, 2.0).part("truth"));
        }
    }
    let label = if points.is_empty() {
        page.t(lineChartNone, &[])
    } else {
        page.t(
            lineChartLabel,
            &[
                ("n", &page.whole(points.len())),
                ("low", &page.number(min_of(f64::INFINITY, sizes()), 3)),
                ("high", &page.number(max_of(f64::NEG_INFINITY, sizes()), 3)),
                ("lower", &page.number(line::LOWER, 3)),
                ("upper", &page.number(line::UPPER, 3)),
            ],
        )
    };
    Drawing { width: 640.0, height: 300.0, label, font_size: 12.0, shapes }
}

fn cause_words(cause: &Cause, page: Page) -> String {
    let start = page.whole(cause.start);
    let size = match cause.kind {
        CauseKind::Lot => page.number(cause.size, 1),
        _ => page.number(cause.size.abs(), 3),
    };
    let up = cause.size > 0.0;
    let (text, way) = match cause.kind {
        CauseKind::Setup => (linePlainSetup, if up { lineLarge } else { lineSmall }),
        CauseKind::Wear => (linePlainWear, lineLarger),
        CauseKind::Chip => (linePlainChip, lineLarger),
        CauseKind::Shift => (linePlainShift, if up { lineLarger } else { lineSmaller }),
        CauseKind::Lot => (linePlainLot, lineLarger),
    };
    page.t(text, &[("start", &start), ("size", &size), ("way", way.get(page.lang))])
}

/// The machining line's truth.
pub fn line_debrief(run: &Run, page: Page) -> Told {
    let d = run.debrief();
    let count = |n: usize| page.whole(n);
    let bad = |n: usize| page.count(n, [lineBadNone, lineBadOne, lineBadMany]);
    let mut opening = vec![page.t(linePlainMade, &[("made", &count(d.made)), ("bad", &bad(d.bad))])];
    let alone = page.count(d.bad_alone, [lineShaftsNone, lineShaftsOne, lineShaftsMany]);
    opening.push(match d.bad.cmp(&d.bad_alone) {
        std::cmp::Ordering::Less => page.t(linePlainBetter, &[("alone", &alone), ("saved", &count(d.bad_alone - d.bad))]),
        std::cmp::Ordering::Greater if d.bad_alone == 0 => page.t(linePlainWorseNone, &[("saved", &count(d.bad))]),
        std::cmp::Ordering::Greater => page.t(linePlainWorse, &[("alone", &alone), ("saved", &count(d.bad - d.bad_alone))]),
        std::cmp::Ordering::Equal => page.t(linePlainSame, &[]),
    });
    let mut plain = vec![opening.join(" ")];
    if d.causes.is_empty() {
        plain.push(page.t(linePlainQuiet, &[]));
    }
    for caught in &d.causes {
        let numbers = [("parts", &*count(caught.parts)), ("bad", &*bad(caught.bad))];
        let end = match (caught.begun, caught.found) {
            (false, _) => page.t(linePlainAhead, &[]),
            (true, Some(_)) => page.t(linePlainFound, &numbers),
            (true, None) => page.t(linePlainMissed, &numbers),
        };
        plain.push(format!("{} {end}", cause_words(&caught.cause, page)));
    }
    match d.false_stops {
        0 => {}
        1 => plain.push(page.t(linePlainFalseOne, &[])),
        n => plain.push(page.t(linePlainFalse, &[("n", &count(n))])),
    }
    let missed = d.causes.iter().any(|caught| caught.begun && caught.found.is_none());
    let mut chased = false;
    if d.moves > 0 {
        let times = d.spread / d.spread_alone;
        if times > 1.03 {
            chased = true;
            plain.push(page.t(linePlainChased, &[("n", &count(d.moves)), ("times", &page.number(times, 2))]));
        } else if missed && times < 0.97 {
            plain.push(page.t(linePlainHelped, &[("n", &count(d.moves))]));
        }
    }
    let late = d.causes.iter().any(|caught| caught.bad >= 5);
    let next = if missed || late {
        linePlainNextMissed
    } else if chased {
        linePlainNextLeave
    } else if run.plan.level == Level::Hard {
        linePlainNextHard
    } else {
        linePlainNextGood
    };
    plain.push(page.t(next, &[]));

    let sigma = run.process.sigma;
    let mut details = vec![
        page.t(
            lineDetailsModel,
            &[("sigma", &page.number(sigma, 5)), ("cp", &page.number((line::UPPER - line::LOWER) / (6.0 * sigma), 2))],
        ),
        page.t(lineDetailsSpread, &[("spread", &page.number(d.spread, 5)), ("alone", &page.number(d.spread_alone, 5))]),
    ];
    for cause in &run.process.causes {
        let name = capital(mark_words(cause.kind).get(page.lang));
        let delta = if cause.kind == CauseKind::Lot { cause.size } else { cause.size / sigma };
        let mut vars = vec![("cause", name), ("delta", page.number(delta, 2))];
        let text = match cause.kind {
            CauseKind::Wear => lineDetailsWear,
            CauseKind::Lot => lineDetailsLot,
            _ => {
                let power = signal_chance(delta, run.plan.size);
                vars.extend([("n", count(run.plan.size)), ("power", page.number(power, 4)), ("arl", page.number(1.0 / power, 1))]);
                lineDetailsShift
            }
        };
        details.push(page.t(text, &vars.iter().map(|(key, value)| (*key, value.as_str())).collect::<Vec<_>>()));
    }
    Told { plain, details }
}

/// The chance that one sample's average crosses 3-sigma limits after a shift of `delta` standard
/// deviations.
pub fn signal_chance(delta: f64, n: usize) -> f64 {
    let away = delta.abs() * (n as f64).sqrt();
    statlab_core::scipy::ndtr(away - 3.0) + statlab_core::scipy::ndtr(-away - 3.0)
}

// ---- The gauge ------------------------------------------------------------------------------------

/// What the learner's own study came to, read from the engine's results.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StudyResult {
    /// The crossed gage R&R's standard deviations and %Study Var.
    Crossed { repeatability: f64, reproducibility: f64, gauge: f64, part: f64, share: f64 },
    /// Gage linearity and bias: the slope and the average bias.
    Masters { slope: f64, bias: f64 },
}

impl StudyResult {
    /// The settings of the command that analyzes the gauge simulator's columns, as a recipe gives them.
    pub fn settings(plan: &gage::Plan, names: &[String]) -> Option<(&'static str, serde_json::Value)> {
        match (plan.study, names) {
            (Study::Crossed, [part, operator, _, reading]) => Some((
                "stat.quality.gage.crossed",
                serde_json::json!({
                    "part": part,
                    "operator": if plan.operators > 1 { Some(operator) } else { None },
                    "column": reading,
                    "lower": gage::LOWER,
                    "upper": gage::UPPER,
                }),
            )),
            (Study::Masters, [master, reading]) => {
                Some(("stat.quality.gage.linearity-bias", serde_json::json!({ "reference": master, "column": reading })))
            }
            _ => None,
        }
    }

    /// The numbers of the engine's answer to those commands.
    pub fn read(plan: &gage::Plan, output: &serde_json::Value) -> Option<StudyResult> {
        if plan.study == Study::Masters {
            return Some(StudyResult::Masters {
                slope: output.pointer("/fit/slope")?.as_f64()?,
                bias: output.pointer("/average/bias")?.as_f64()?,
            });
        }
        let row = |source: &str| output["components"].as_array()?.iter().find(|row| row["source"] == source);
        let sd = |source: &str| row(source)?["stdev"].as_f64();
        Some(StudyResult::Crossed {
            repeatability: sd("repeatability")?,
            reproducibility: sd("reproducibility").unwrap_or(0.0),
            gauge: sd("gage")?,
            part: sd("part")?,
            share: row("gage")?["studyPercent"].as_f64()?,
        })
    }
}

/// The instrument on a pin, showing the last reading.
pub fn gauge_picture(value: Option<f64>, steps: f64, page: Page) -> Drawing {
    let (width, height) = (320.0, 130.0);
    let shown = value.map(|value| page.number(value, 3));
    let gray = |x: f64, y: f64, w: f64, h: f64| Shape::rect(x, y, w, h, Some(ColorRole::Grid), ColorRole::Axis, 1.0);
    let mut shapes = vec![
        // The frame, its anvil and spindle, and the pin between them.
        gray(20.0, 78.0, 118.0, 18.0),
        gray(20.0, 32.0, 14.0, 46.0),
        gray(34.0, 40.0, 16.0, 14.0),
        Shape::circle(68.0, 47.0, 18.0, Some(ColorRole::Paper), ColorRole::Point, 1.5).part("pin"),
        gray(86.0, 40.0, 40.0, 14.0),
        gray(126.0, 26.0, 164.0, 48.0),
        Shape::rect(140.0, 33.0, 104.0, 34.0, Some(ColorRole::Paper), ColorRole::Axis, 1.0),
        Shape::text(238.0, 57.0, shown.clone().unwrap_or_else(|| "--".to_owned()), ColorRole::Text)
            .anchor(Anchor::End)
            .bold(true)
            .size(20.0)
            .part("reading"),
        Shape::text(252.0, 57.0, "mm", ColorRole::Muted).size(12.0),
        Shape::text(290.0, 92.0, format!("{} mm", page.number(1.0 / steps, 3)), ColorRole::Muted).anchor(Anchor::End).size(11.0),
    ];
    shapes.push(Shape::line(20.0, 112.0, 300.0, 112.0, ColorRole::Grid, 1.0));
    let label = shown.map_or_else(|| page.t(gagePictureNone, &[]), |value| page.t(gagePictureLabel, &[("value", &value)]));
    Drawing { width, height, label, font_size: 12.0, shapes }
}

/// The truth of a gauge study: each reading's error against its pin's true size, one color a person.
pub fn gauge_chart(gauge: &Gauge, errors: &[(usize, f64, f64)], page: Page) -> Drawing {
    let (xs, ys) = (|| errors.iter().map(|e| e.1), || errors.iter().map(|e| e.2));
    let mut options = FrameOptions::new(
        640.0,
        300.0,
        12.0,
        AxisSpec::linear(min_of(f64::INFINITY, xs()), max_of(f64::NEG_INFINITY, xs()), 0.05),
        AxisSpec::linear(min_of(0.0, ys()), max_of(0.0, ys()), 0.08),
        page.decimal,
    );
    options.title = Some(page.t(gageChartTitle, &[]));
    options.x_title = Some(page.t(gageChartX, &[]));
    options.y_title = Some(page.t(gageChartY, &[]));
    options.top_room = Some(18.0);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    shapes.push(Shape::line(f.left, f.y(0.0), f.right, f.y(0.0), ColorRole::Center, 1.5).part("zero"));
    let colors = [ColorRole::Point, ColorRole::Series2, ColorRole::Series3, ColorRole::Series4, ColorRole::Series5];
    let people = 1 + errors.iter().map(|e| e.0).max().unwrap_or(0);
    let (from, to) = (min_of(f64::INFINITY, xs()), max_of(f64::NEG_INFINITY, xs()));
    let mut x = f.left;
    for (person, &color) in colors.iter().enumerate().take(people) {
        let line = |size: f64| f.y(gauge.error_at(size, person)).clamp(f.top, f.bottom);
        shapes.push(Shape::line(f.x(from), line(from), f.x(to), line(to), color, 1.5).part("truth"));
        shapes.push(Shape::circle(x + 4.0, f.top - 9.0, 3.5, Some(color), color, 1.0));
        shapes.push(Shape::text(x + 11.0, f.top - 5.0, gage::OPERATORS[person], ColorRole::Text).size(11.0));
        x += 62.0;
    }
    for (person, size, error) in errors {
        let color = colors[*person];
        shapes.push(Shape::circle(f.x(*size), f.y(*error), 3.0, None, color, 1.3).part("dot").tip(format!(
            "{}, {} mm: {} mm",
            gage::OPERATORS[*person],
            page.number(*size, 4),
            page.number(*error, 4)
        )));
    }
    let label = page.t(
        gageChartLabel,
        &[
            ("n", &page.whole(errors.len())),
            ("low", &page.number(min_of(f64::INFINITY, ys()), 4)),
            ("high", &page.number(max_of(f64::NEG_INFINITY, ys()), 4)),
        ],
    );
    Drawing { width: 640.0, height: 300.0, label, font_size: 12.0, shapes }
}

/// Each reading's person, its pin's true size and its error, for the chart.
pub fn crossed_errors(gauge: &Gauge, readings: &[Reading]) -> Vec<(usize, f64, f64)> {
    readings.iter().map(|r| (r.operator, gauge.sizes[r.part], r.value - gauge.sizes[r.part])).collect()
}

pub fn master_errors(readings: &[(usize, f64)]) -> Vec<(usize, f64, f64)> {
    readings.iter().map(|&(master, value)| (0, gage::MASTERS[master], value - gage::MASTERS[master])).collect()
}

/// The gauge's truth beside what the learner's study said.
pub fn gauge_debrief(gauge: &Gauge, plan: &gage::Plan, study: Option<StudyResult>, page: Page) -> Told {
    match plan.study {
        Study::Crossed => crossed_debrief(gauge, plan, study, page),
        Study::Masters => masters_debrief(gauge, study, page),
    }
}

fn model_details(gauge: &Gauge, page: Page) -> String {
    page.t(
        gageDetailsModel,
        &[
            ("step", &page.number(1.0 / gauge.steps, 3)),
            ("bias", &page.number(gauge.bias, 4)),
            ("slope", &page.number(gauge.slope, 4)),
            ("sigma", &page.number(gauge.sigma, 5)),
        ],
    )
}

fn crossed_debrief(gauge: &Gauge, plan: &gage::Plan, study: Option<StudyResult>, page: Page) -> Told {
    let truth = gauge.truth(plan);
    let share = page.number(truth.share, 1);
    let mine = match study {
        Some(StudyResult::Crossed { repeatability, reproducibility, gauge, part, share }) => {
            Some([repeatability, reproducibility, gauge, part, share])
        }
        _ => None,
    };
    let first = match mine {
        Some(mine) => page.t(gagePlainStudy, &[("study", &page.number(mine[4], 1)), ("truth", &share)]),
        None => page.t(gagePlainTruth, &[("truth", &share)]),
    };
    let verdict = match truth.share {
        share if share < 10.0 => gagePlainGood,
        share if share <= 30.0 => gagePlainFair,
        _ => gagePlainPoor,
    };
    let mut plain = vec![format!("{first} {}", page.t(verdict, &[]))];
    if truth.share >= 10.0 {
        plain.push(if truth.reproducibility > truth.repeatability {
            let offsets: Vec<f64> = gauge.habits[..plan.operators].iter().map(|habit| habit.offset).collect();
            // The person furthest from the mean of the others.
            let away = |i: usize| (offsets[i] * plan.operators as f64 - offsets.iter().sum::<f64>()) / (plan.operators - 1) as f64;
            let person = (0..plan.operators).max_by(|&a, &b| away(a).abs().total_cmp(&away(b).abs())).unwrap_or(0);
            let way = if away(person) > 0.0 { gageHigher } else { gageLower };
            page.t(
                gagePlainPeople,
                &[("name", gage::OPERATORS[person]), ("size", &page.number(away(person).abs(), 3)), ("way", way.get(page.lang))],
            )
        } else {
            page.t(gagePlainRepeat, &[])
        });
    }
    if !plan.shuffled {
        plain.push(page.t(gagePlainMemory, &[]));
    }
    let bias = gauge.bias + mean(&gauge.habits[..plan.operators].iter().map(|habit| habit.offset).collect::<Vec<_>>());
    if bias.abs() >= 0.0005 {
        let way = if bias > 0.0 { gageHigh } else { gageLow };
        plain.push(page.t(gagePlainBias, &[("size", &page.number(bias.abs(), 3)), ("way", way.get(page.lang))]));
    }

    let people: Vec<String> = gauge.habits[..plan.operators]
        .iter()
        .zip(gage::OPERATORS)
        .map(|(habit, name)| format!("{name} {} × {}", page.number(habit.offset, 4), page.number(habit.scatter, 2)))
        .collect();
    let beside = |value: f64, i: usize, decimals: usize, unit: &str| {
        let own = mine.map(|mine| format!(" [{}{unit}]", page.number(mine[i], decimals))).unwrap_or_default();
        format!("{}{unit}{own}", page.number(value, decimals))
    };
    let mut details = vec![
        model_details(gauge, page),
        page.t(gageDetailsPeople, &[("list", &people.join("; "))]),
        page.t(
            gageDetailsTruth,
            &[
                ("repeat", &beside(truth.repeatability, 0, 5, "")),
                ("people", &beside(truth.reproducibility, 1, 5, "")),
                ("gauge", &beside(truth.gauge, 2, 5, "")),
                ("part", &beside(truth.part, 3, 5, "")),
                ("share", &beside(truth.share, 4, 2, "%")),
                ("tolerance", &format!("{}%", page.number(truth.tolerance_share, 2))),
                ("categories", &page.whole(truth.categories)),
            ],
        ),
    ];
    if plan.operators > 1 {
        details.push(page.t(gageDetailsSpread, &[("people", &page.whole(plan.operators)), ("df", &page.whole(plan.operators - 1))]));
    }
    Told { plain, details }
}

fn masters_debrief(gauge: &Gauge, study: Option<StudyResult>, page: Page) -> Told {
    let at = |i: usize| gauge.error_at(gage::MASTERS[i], 0);
    let truth = mean(&[at(0), at(1), at(2), at(3), at(4)]);
    let mut first = page.t(
        gagePlainMasters,
        &[
            ("name", gage::OPERATORS[0]),
            ("low", &page.number(at(0), 4)),
            ("middle", &page.number(at(2), 4)),
            ("high", &page.number(at(4), 4)),
        ],
    );
    let mine = match study {
        Some(StudyResult::Masters { slope, bias }) => Some((slope, bias)),
        _ => None,
    };
    if let Some((_, bias)) = mine {
        first =
            format!("{first} {}", page.t(gagePlainMastersStudy, &[("study", &page.number(bias, 4)), ("truth", &page.number(truth, 4))]));
    }
    // Over the range the slope moves the error by less than half a step: no one could see it.
    let sloped = (at(4) - at(0)).abs() > 0.002;
    let mut details = vec![model_details(gauge, page)];
    if let Some((slope, bias)) = mine {
        details.push(page.t(
            gageDetailsMasters,
            &[
                ("slope", &page.number(slope, 4)),
                ("truth", &page.number(gauge.slope, 4)),
                ("study", &page.number(bias, 5)),
                ("bias", &page.number(truth, 5)),
            ],
        ));
    }
    Told { plain: vec![first, page.t(if sloped { gagePlainSloped } else { gagePlainFlat }, &[])], details }
}

// ---- The catapult ---------------------------------------------------------------------------------

pub fn factor_words(factor: Factor) -> Localized {
    match factor {
        Factor::Pull => catPull,
        Factor::Stop => catStop,
        Factor::Hook => catHook,
        Factor::Tension => catTension,
        Factor::Cup => catCup,
        Factor::Ball => catBall,
    }
}

pub fn ball_words(ball: Ball) -> Localized {
    if ball == Ball::Foam { catFoam } else { catRubber }
}

/// A setting's range with its unit, such as "from 150 to 180 degrees".
pub fn range_words(factor: Factor, page: Page) -> String {
    let Some((low, high)) = factor.range() else { return format!("{} / {}", catFoam.get(page.lang), catRubber.get(page.lang)) };
    let unit = match factor {
        Factor::Pull | Factor::Stop => catUnitDegrees,
        Factor::Tension => catUnitNewtons,
        _ => catUnitCentimeters,
    };
    format!("{} {}", page.t(catRange, &[("low", &page.number(low, 0)), ("high", &page.number(high, 0))]), unit.get(page.lang))
}

/// The catapult at its settings, the target, the last shot's flight and where earlier shots landed.
pub fn catapult_picture(session: &Session, settings: &Settings, page: Page) -> Drawing {
    let (width, height) = (640.0, 240.0);
    let target = session.catapult.target;
    let last = session.shots.len().checked_sub(1).map(|i| (session.catapult.shoot(&session.shots[i].0, i).0, session.shots[i]));
    let settings = last.as_ref().map_or(settings, |(_, shot)| &shot.0);
    let top = last.iter().flat_map(|(path, _)| path.iter().map(|point| 100.0 * point[1]));
    let reach = max_of(target + 40.0, session.shots.iter().map(|shot| shot.1 + 15.0));
    let mut options = FrameOptions::new(
        width,
        height,
        12.0,
        AxisSpec::Linear { lo: -45.0, hi: reach, pad: Some(0.0), zero: false, integer: false },
        AxisSpec::Linear { lo: 0.0, hi: max_of(60.0, top) * 1.05, pad: Some(0.0), zero: true, integer: false },
        page.decimal,
    );
    options.x_title = Some(page.t(catPictureX, &[]));
    options.grid = false;
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    let at = |x: f64, y: f64| [f.x(x), f.y(y)];
    // The target: 10 cm each way counts as a hit.
    let (from, to) = (f.x(target - catapult::HIT), f.x(target + catapult::HIT));
    shapes.push(Shape::rect(from, f.bottom - 7.0, to - from, 7.0, Some(ColorRole::Center), ColorRole::Center, 1.0).part("target"));
    shapes.push(
        Shape::text((from + to) / 2.0, f.bottom - 12.0, format!("{} cm", page.number(target, 0)), ColorRole::Center)
            .anchor(Anchor::Middle)
            .size(11.0),
    );
    // The base, the post with its hook, the arm at the stop and, dashed, where it was pulled to.
    let arm = |degrees: f64| {
        let turn = degrees * std::f64::consts::PI / 180.0;
        at(settings.cup * libm::cos(turn), 10.0 + settings.cup * libm::sin(turn))
    };
    let (pivot, stop, pulled) = (at(0.0, 10.0), arm(settings.stop), arm(settings.pull));
    let segment = |a: Point, b: Point, color: ColorRole, w: f64| Shape::line(a[0], a[1], b[0], b[1], color, w);
    shapes.push(segment(at(-14.0, 0.0), pivot, ColorRole::Axis, 2.0));
    shapes.push(segment(at(6.0, 0.0), pivot, ColorRole::Axis, 2.0));
    shapes.push(segment(at(10.0, 0.0), at(10.0, 10.0 + settings.hook), ColorRole::Axis, 3.0));
    shapes.push(segment(pivot, pulled, ColorRole::Muted, 1.5).dash(true));
    shapes.push(segment(pivot, stop, ColorRole::Text, 3.0).part("arm"));
    let band = settings.stop * std::f64::consts::PI / 180.0;
    shapes.push(
        segment(at(10.0, 10.0 + settings.hook), at(12.0 * libm::cos(band), 10.0 + 12.0 * libm::sin(band)), ColorRole::Series2, 1.5)
            .part("band"),
    );
    let ball = if settings.ball == Ball::Foam { ColorRole::Series3 } else { ColorRole::Point };
    shapes.push(Shape::circle(stop[0], stop[1], 4.0, Some(ball), ball, 1.0));
    let earlier = session.shots.len().saturating_sub(40);
    for (i, (_, distance)) in session.shots.iter().enumerate().skip(earlier) {
        shapes.push(
            Shape::circle(f.x(*distance), f.bottom - 3.5, 3.0, None, ColorRole::Point, 1.2)
                .part("landing")
                .tip(page.t(catShot, &[("n", &page.whole(i + 1)), ("distance", &page.number(*distance, 0))])),
        );
    }
    let to_target = [("target", page.number(target, 0))];
    let label = match last {
        None => page.t(catPictureLabel, &[("stop", &page.number(settings.stop, 1)), ("target", &to_target[0].1)]),
        Some((path, (_, distance))) => {
            shapes.push(
                Shape::path(path.iter().step_by(4).chain(path.last()).map(|p| at(100.0 * p[0], 100.0 * p[1])).collect(), ball, 1.8)
                    .part("flight"),
            );
            page.t(catPictureShot, &[("distance", &page.number(distance, 0)), ("target", &to_target[0].1)])
        }
    };
    Drawing { width, height, label, font_size: 12.0, shapes }
}

/// The catapult's truth.
pub fn catapult_debrief(session: &Session, page: Page) -> Told {
    let catapult = &session.catapult;
    let cm = |value: f64| page.number(value, 0);
    let target = cm(catapult.target);
    let shots = session.shots.len();
    let mut plain = Vec::new();
    match session.at_target() {
        None => plain.push(page.t(catPlainNone, &[("target", &target)])),
        Some((settings, distances)) => {
            let hits = distances.iter().filter(|&&x| (x - catapult.target).abs() <= catapult::HIT).count();
            let told = [
                ("n", page.whole(distances.len())),
                ("mean", cm(mean(&distances))),
                ("target", target.clone()),
                ("hits", page.count(hits, [catHitsNone, catHitsOne, catHitsMany])),
            ];
            let told: Vec<(&str, &str)> = told.iter().map(|(key, value)| (*key, value.as_str())).collect();
            let expected = catapult.expected(&settings, shots);
            let off = expected - catapult.target;
            let way = if off > 0.0 { catLong } else { catShort };
            let run = if off.abs() <= 5.0 { catPlainOn } else { catPlainOff };
            plain.push(format!(
                "{} {}",
                page.t(if distances.len() == 1 { catPlainAimedOne } else { catPlainAimed }, &told),
                page.t(run, &[("truth", &cm(expected)), ("off", &cm(off.abs())), ("way", way.get(page.lang))])
            ));
        }
    }
    let effects = catapult.effects(&MIDDLE);
    let mut order: Vec<usize> = (0..FACTORS.len()).collect();
    order.sort_by(|&a, &b| effects[b].abs().total_cmp(&effects[a].abs()));
    let the = [catThePull, catTheStop, catTheHook, catTheTension, catTheCup, catTheBall];
    let name = |i: usize| the[i].get(page.lang).to_owned();
    let each = |i: usize, text: Localized| {
        let way = if effects[i] > 0.0 { catFarther } else { catNearer };
        page.t(text, &[("name", &name(i)), ("size", &cm(effects[i].abs())), ("way", way.get(page.lang))])
    };
    let rest: Vec<String> = order[1..4].iter().map(|&i| each(i, catPlainEach)).collect();
    plain.push(format!("{} {}", each(order[0], catPlainFirst), page.t(catPlainThen, &[("list", &page.list(&rest))])));
    let farthest = (100..=140).max_by(|&a, &b| {
        let at = |stop: i32| catapult.expected(&MIDDLE.with(Factor::Stop, f64::from(stop)), 0);
        at(a).total_cmp(&at(b))
    });
    plain.push(page.t(catPlainBend, &[("best", &cm(f64::from(farthest.unwrap_or(120))))]));
    // How much the pull does at the two ends of the stop.
    let pull_at = |stop: f64| catapult.effects(&MIDDLE.with(Factor::Stop, stop))[0];
    plain.push(page.t(catPlainTogether, &[("a", &name(0)), ("b", &name(1)), ("low", &cm(pull_at(100.0))), ("high", &cm(pull_at(140.0)))]));
    let lost = catapult.expected(&MIDDLE, 0) - catapult.expected(&MIDDLE, shots);
    if lost >= 1.0 {
        plain.push(page.t(catPlainTires, &[("n", &page.whole(shots)), ("lost", &cm(lost))]));
    }
    let list: Vec<String> = (0..FACTORS.len())
        .map(|i| format!("{} {}", factor_words(FACTORS[i]).get(page.lang).to_lowercase(), page.number(effects[i], 1)))
        .collect();
    let percent = |value: f64, decimals: usize| format!("{}%", page.number(100.0 * value, decimals));
    Told {
        plain,
        details: vec![
            page.t(catDetailsModel, &[("k", &page.number(catapult.stiffness, 1)), ("share", &percent(catapult.efficiency, 1))]),
            page.t(catDetailsNoise, &[("tiring", &percent(catapult.tiring, 3))]),
            page.t(catDetailsEffects, &[("list", &list.join("; "))]),
        ],
    }
}
