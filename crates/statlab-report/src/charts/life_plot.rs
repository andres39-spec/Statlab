//! Life data's graphs (P11): one panel across, or several two to a row. A panel holds a series for
//! each sample or way to fail, each with its points, its staircase (the share still running, with a
//! tick where a unit was taken off still running) and its fitted line with limits. On a percent or
//! a plain scale the line's value is read up the vertical axis at each time; on a distribution's
//! own scale, where life data from it fall on a straight line, it is the time at each percent.

use super::axes::{AxisSpec, Decimal, Frame, FrameOptions, Tick, format_tick, frame, max_of, min_of};
use super::geometry::{Box, clip_path};
use super::probability_plot::log_ticks;
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape, moved};
use super::thin::{self, Dot};
use statlab_core::life::Base;
use statlab_data::js;

/// How a panel's vertical axis runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LifeScale {
    /// Percents on a distribution's own scale; the times lie across.
    Probability(Base),
    /// Percents from 0 to 100.
    Percent,
    /// Any values from 0, those of the points and lines within the times seen.
    Linear,
}

impl LifeScale {
    pub fn from_id(id: &str) -> Option<LifeScale> {
        Some(match id {
            "smallest" => LifeScale::Probability(Base::SmallestExtreme),
            "largest" => LifeScale::Probability(Base::LargestExtreme),
            "normal" => LifeScale::Probability(Base::Normal),
            "logistic" => LifeScale::Probability(Base::Logistic),
            "percent" => LifeScale::Percent,
            "linear" => LifeScale::Linear,
            _ => return None,
        })
    }
}

/// A fitted line: its value at each time or percent, with its limits; or, with no values, the
/// limits of the staircase.
#[derive(Clone, Debug, Default)]
pub struct LifeLine {
    pub at: Vec<f64>,
    pub value: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Default)]
pub struct LifeSeries {
    /// Left out of the key when empty.
    pub name: String,
    /// The place of its color.
    pub color: usize,
    /// Times and percents.
    pub points: Vec<(f64, f64)>,
    /// The staircase: each time with the percent from it on, 100 before the first.
    pub steps: Vec<(f64, f64)>,
    /// Times at which units still running were taken off.
    pub running: Vec<f64>,
    pub line: Option<LifeLine>,
    pub dashed: bool,
}

pub struct LifePanel {
    pub title: Option<String>,
    pub x_title: String,
    pub y_title: String,
    pub scale: LifeScale,
    /// Times on a log scale (those above 0 are drawn).
    pub log: bool,
    pub series: Vec<LifeSeries>,
}

/// A point's tooltip, from its series' name, its time and its percent.
pub type LifeTip<'a> = &'a dyn Fn(&str, f64, f64) -> String;

pub struct LifePlotInput<'a> {
    pub title: String,
    pub label: String,
    pub panels: Vec<LifePanel>,
    pub tip: LifeTip<'a>,
    pub decimal: Decimal,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 360.0;
const HALF_WIDTH: f64 = 340.0;
const HALF_HEIGHT: f64 = 280.0;
const HEAD: f64 = 30.0;

/// Percents that may be marked on a probability axis, the ones to keep first when they crowd.
const PERCENTS: [f64; 17] = [50.0, 1.0, 99.0, 10.0, 90.0, 20.0, 80.0, 5.0, 95.0, 30.0, 70.0, 2.0, 40.0, 60.0, 0.1, 99.9, 3.0];

fn score(base: Base, percent: f64) -> f64 {
    base.quantile(percent / 100.0, (100.0 - percent) / 100.0)
}

/// The percent axis of a distribution's scale: from 1% to 99%, further where points lie beyond.
fn probability_axis(base: Base, panel: &LifePanel, height: f64, decimal: Decimal) -> (f64, f64, Vec<Tick>) {
    let ends = panel.series.iter().flat_map(|s| &s.points).map(|(_, percent)| score(base, *percent));
    let ends: Vec<f64> = ends.filter(|v| v.is_finite()).collect();
    let lo = min_of(score(base, 1.0), ends.iter().copied());
    let hi = max_of(score(base, 99.0), ends.iter().copied());
    let pad = 0.03 * (hi - lo);
    let (lo, hi) = (lo - pad, hi + pad);
    let room = (hi - lo) * 13.0 / (height - 90.0);
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for percent in PERCENTS {
        let at = score(base, percent);
        if at >= lo && at <= hi && kept.iter().all(|(_, other)| (other - at).abs() >= room) {
            kept.push((percent, at));
        }
    }
    kept.sort_by(|a, b| a.1.total_cmp(&b.1));
    let label = |p: f64| format_tick(p, usize::from(!(1.0..=99.0).contains(&p)), decimal);
    (lo, hi, kept.into_iter().map(|(p, at)| Tick { at, label: label(p) }).collect())
}

fn panel_shapes(input: &LifePlotInput, panel: &LifePanel, width: f64, height: f64, size: f64) -> Vec<Shape> {
    let across = matches!(panel.scale, LifeScale::Probability(_));
    let shown = |t: f64| t.is_finite() && (!panel.log || t > 0.0);
    let to_x = |t: f64| if panel.log { libm::log10(t) } else { t };
    // What was seen: the points, the steps and the units still running.
    let mut first = f64::INFINITY;
    let mut last = f64::NEG_INFINITY;
    for s in &panel.series {
        for t in s.points.iter().chain(&s.steps).map(|(t, _)| *t).chain(s.running.iter().copied()).filter(|t| shown(*t)) {
            (first, last) = (js::min(first, to_x(t)), js::max(last, to_x(t)));
        }
    }
    let (lo, hi, y_axis) = match panel.scale {
        LifeScale::Probability(base) => {
            let (lo, hi, ticks) = probability_axis(base, panel, height, input.decimal);
            (lo, hi, AxisSpec::Custom { lo, hi, ticks })
        }
        LifeScale::Percent => (0.0, 100.0, AxisSpec::linear(0.0, 100.0, 0.02)),
        LifeScale::Linear => {
            // The lines within the times seen, their limits up to three times as high.
            let within = |line: &LifeLine| -> Vec<usize> {
                (0..line.at.len()).filter(|i| last < first || (shown(line.at[*i]) && to_x(line.at[*i]) <= last * 1.02 + 1e-300)).collect()
            };
            let of = |values: fn(&LifeLine) -> &Vec<Option<f64>>, cap: f64| {
                let lines = panel.series.iter().filter_map(|s| s.line.as_ref());
                let values = lines.flat_map(|line| within(line).into_iter().filter_map(|i| *values(line).get(i)?).collect::<Vec<_>>());
                max_of(0.0, values.filter(|v| v.is_finite() && *v <= cap))
            };
            let top = of(|line| &line.value, f64::INFINITY);
            let top = js::max(top, js::min(of(|line| &line.upper, f64::INFINITY), 3.0 * top));
            let top = if top > 0.0 { top } else { 1.0 };
            (0.0, top, AxisSpec::linear(0.0, top, 0.04))
        }
    };
    // The horizontal axis: a fitted line's times too, though on a distribution's scale never more
    // than half the times' own range beyond them on either side.
    if across {
        let LifeScale::Probability(base) = panel.scale else { unreachable!("across only on a probability scale") };
        let reach = js::max(last - first, if panel.log { 0.1 } else { 0.0 });
        let (from, to) = (first, last);
        for line in panel.series.iter().filter_map(|s| s.line.as_ref()) {
            for (i, percent) in line.at.iter().enumerate() {
                let at = score(base, *percent);
                if at < lo || at > hi {
                    continue;
                }
                for value in [line.value.get(i), line.lower.get(i), line.upper.get(i)].into_iter().flatten().flatten() {
                    if shown(*value) {
                        first = js::min(first, if from.is_finite() { js::max(to_x(*value), from - 0.5 * reach) } else { to_x(*value) });
                        last = js::max(last, if to.is_finite() { js::min(to_x(*value), to + 0.5 * reach) } else { to_x(*value) });
                    }
                }
            }
        }
    } else {
        for t in panel.series.iter().filter_map(|s| s.line.as_ref()).flat_map(|line| &line.at).filter(|t| shown(**t)) {
            (first, last) = (js::min(first, to_x(*t)), js::max(last, to_x(*t)));
        }
        if !panel.log && first > 0.0 {
            first = 0.0;
        }
    }
    if first > last {
        (first, last) = (0.0, 1.0);
    }
    let x_axis = if panel.log {
        let pad = js::max((last - first) * 0.04, 0.01);
        AxisSpec::Custom { lo: first - pad, hi: last + pad, ticks: log_ticks(first - pad, last + pad, input.decimal) }
    } else {
        AxisSpec::linear(first, last, 0.02)
    };
    let mut options = FrameOptions::new(width, height, size, x_axis, y_axis, input.decimal);
    options.title = panel.title.clone();
    options.x_title = Some(panel.x_title.clone());
    options.y_title = Some(panel.y_title.clone());
    let f = frame(&options);
    let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
    let mut shapes = f.shapes.clone();
    let alone = panel.series.len() == 1;
    for (k, s) in panel.series.iter().enumerate() {
        let color = if alone && s.color == 0 { ColorRole::Curve } else { SERIES[s.color % SERIES.len()] };
        if let Some(line) = &s.line {
            draw_line(&mut shapes, &f, &area, panel, line, color, s.dashed || s.color >= SERIES.len());
        }
        // A line of limits alone goes round the staircase itself.
        let fitted = s.line.as_ref().is_some_and(|line| line.value.iter().any(Option::is_some));
        let step_color = if fitted && alone { ColorRole::Point } else { color };
        if !s.steps.is_empty() {
            draw_steps(&mut shapes, &f, &area, s, step_color, if fitted { 1.2 } else { 2.0 });
        }
        let places: Vec<usize> = (0..s.points.len()).filter(|i| shown(s.points[*i].0)).collect();
        let r = if width < WIDTH { 2.6 } else { 3.2 };
        let up = |percent: f64| match panel.scale {
            LifeScale::Probability(base) => score(base, percent),
            _ => percent,
        };
        let dots: Vec<Dot> =
            places.iter().map(|&i| Dot { x: f.x(to_x(s.points[i].0)), y: f.y(up(s.points[i].1)), covers: r, reach: r }).collect();
        let fill = if alone { ColorRole::Point } else { color };
        for one in thin::seen(&dots, width, height) {
            let (t, percent) = s.points[places[one.dot]];
            shapes.push(
                Shape::circle(dots[one.dot].x, dots[one.dot].y, r, Some(fill), ColorRole::Paper, 0.75)
                    .part("point")
                    .tip((input.tip)(&s.name, t, percent))
                    .stands_for(k, one.stands_for.iter().map(|&other| (places[other], dots[other].x, dots[other].y))),
            );
        }
    }
    shapes
}

/// The limits of a fitted share still running, which never rises with time: at each time, no lower
/// than the lower limits after it, and no higher than the upper limits before it. Only just past a
/// threshold, where the limits run to 0 and 100%, does this change them.
fn falling(limits: &[Option<f64>], lower: bool) -> Vec<Option<f64>> {
    let mut out = limits.to_vec();
    let mut held: Option<f64> = None;
    let mut hold = |limit: &mut Option<f64>| {
        if let Some(value) = limit {
            let kept = held.map_or(*value, |h| if lower { js::max(h, *value) } else { js::min(h, *value) });
            (*value, held) = (kept, Some(kept));
        }
    };
    if lower {
        out.iter_mut().rev().for_each(&mut hold);
    } else {
        out.iter_mut().for_each(&mut hold);
    }
    out
}

/// A fitted line with its dashed limits, each cut at the frame.
fn draw_line(shapes: &mut Vec<Shape>, f: &Frame, area: &Box, panel: &LifePanel, line: &LifeLine, color: ColorRole, dashed: bool) {
    let place = |at: f64, value: f64| -> Option<Point> {
        let (t, up) = match panel.scale {
            LifeScale::Probability(base) => (value, score(base, at)),
            _ => (at, value),
        };
        let ok = t.is_finite() && up.is_finite() && (!panel.log || t > 0.0);
        ok.then(|| [f.x(if panel.log { libm::log10(t) } else { t }), f.y(up)])
    };
    let fitted = line.value.iter().any(Option::is_some);
    let (lower, upper) = if panel.scale == LifeScale::Percent && fitted {
        (falling(&line.lower, true), falling(&line.upper, false))
    } else {
        (line.lower.clone(), line.upper.clone())
    };
    for (values, part, dash, width) in [(&lower, "lower", true, 1.0), (&upper, "upper", true, 1.0), (&line.value, "fit", dashed, 1.8)] {
        let points: Vec<Point> = line.at.iter().zip(values).filter_map(|(at, value)| place(*at, (*value)?)).collect();
        for piece in clip_path(&points, area) {
            shapes.push(Shape::path(piece, color, width).part(part).dash(dash));
        }
    }
}

/// The staircase from 100% at the left, out to the last time, with a tick for each unit taken off.
fn draw_steps(shapes: &mut Vec<Shape>, f: &Frame, area: &Box, s: &LifeSeries, color: ColorRole, width: f64) {
    let start = if s.steps[0].0 < 0.0 { s.steps[0].0 } else { 0.0 };
    let mut points: Vec<Point> = vec![[js::max(f.x(start), area.left), f.y(100.0)]];
    let mut level = 100.0;
    for (t, percent) in &s.steps {
        points.push([f.x(*t), f.y(level)]);
        points.push([f.x(*t), f.y(*percent)]);
        level = *percent;
    }
    let end = max_of(s.steps[s.steps.len() - 1].0, s.running.iter().copied());
    if level > 0.0 {
        points.push([f.x(end), f.y(level)]);
    }
    shapes.push(Shape::path(thin::line(&points), color, width).part("steps"));
    // A tick where units came off still running, one for each place on the screen.
    let mut seen = f64::NEG_INFINITY;
    for t in &s.running {
        let x = f.x(*t);
        if x - seen < 1.0 {
            continue;
        }
        seen = x;
        let i = s.steps.partition_point(|(at, _)| at <= t);
        let y = f.y(if i == 0 { 100.0 } else { s.steps[i - 1].1 });
        shapes.push(Shape::line(x, y - 4.0, x, y + 4.0, color, 1.2).part("running"));
    }
}

pub fn life_plot_drawing(input: &LifePlotInput) -> Drawing {
    let several = input.panels.len() > 1;
    let (width, height, size) = if several { (HALF_WIDTH, HALF_HEIGHT, 11.0) } else { (WIDTH, HEIGHT, 12.0) };
    let columns = input.panels.len().clamp(1, 2);
    let whole = width * columns as f64;
    let mut shapes =
        vec![Shape::text(whole / 2.0, 19.0, input.title.clone(), ColorRole::Text).anchor(Anchor::Middle).size(14.0).bold(true)];
    for (k, panel) in input.panels.iter().enumerate() {
        let (dx, dy) = ((k % 2) as f64 * width, HEAD + (k / 2) as f64 * height);
        shapes.extend(panel_shapes(input, panel, width, height, size).iter().map(|shape| moved(shape, dx, dy)));
    }
    let mut total = HEAD + input.panels.len().div_ceil(2) as f64 * height;
    // A key: each color's series once.
    let mut key: Vec<(&str, usize, bool)> = Vec::new();
    for s in input.panels.iter().flat_map(|p| &p.series).filter(|s| !s.name.is_empty()) {
        if !key.iter().any(|(_, color, _)| *color == s.color) {
            key.push((&s.name, s.color, s.dashed || s.color >= SERIES.len()));
        }
    }
    if key.len() > 1 {
        let left = 40.0;
        let (mut cursor, mut row) = (left, 0.0);
        for (name, color, dashed) in key {
            let item = 30.0 + js::length(name) as f64 * 12.0 * 0.56 + 18.0;
            if cursor + item > whole - 8.0 && cursor > left {
                row += 1.0;
                cursor = left;
            }
            let y = total + 8.0 + row * 20.0;
            shapes.push(Shape::line(cursor, y, cursor + 22.0, y, SERIES[color % SERIES.len()], 2.0).part("legend").dash(dashed));
            shapes.push(Shape::text(cursor + 28.0, y + 4.0, name.to_owned(), ColorRole::Text).anchor(Anchor::Start).size(12.0));
            cursor += item;
        }
        total += 16.0 + (row + 1.0) * 20.0;
    }
    Drawing { width: whole, height: total, label: input.label.clone(), font_size: 12.0, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(scale: LifeScale, log: bool, color: usize) -> LifePanel {
        let across = matches!(scale, LifeScale::Probability(_));
        let line = if across {
            LifeLine {
                at: vec![1.0, 50.0, 99.0],
                value: vec![Some(20.0), Some(300.0), Some(900.0)],
                lower: vec![Some(0.0), Some(200.0), None],
                upper: vec![Some(60.0), Some(450.0), Some(1e300)],
            }
        } else {
            LifeLine {
                at: vec![0.0, 400.0, 1000.0],
                value: vec![Some(100.0), Some(60.0), Some(5.0)],
                lower: vec![Some(100.0), Some(40.0), Some(1.0)],
                upper: vec![Some(100.0), Some(80.0), Some(1e200)],
            }
        };
        LifePanel {
            title: None,
            x_title: "Hours".to_owned(),
            y_title: "Percent".to_owned(),
            scale,
            log,
            series: vec![LifeSeries {
                name: format!("Design {color}"),
                color,
                points: if across { vec![(120.0, 15.0), (300.0, 40.0), (700.0, 65.0)] } else { Vec::new() },
                steps: if across { Vec::new() } else { vec![(120.0, 80.0), (300.0, 60.0), (700.0, 30.0)] },
                running: vec![200.0, 1000.0],
                line: Some(line),
                dashed: false,
            }],
        }
    }

    fn draw(panels: Vec<LifePanel>) -> Drawing {
        life_plot_drawing(&LifePlotInput {
            title: "Life".to_owned(),
            label: "Life".to_owned(),
            panels,
            tip: &|name, t, percent| format!("{name} {t} {percent}"),
            decimal: Decimal::Point,
        })
    }

    #[test]
    fn draws_every_scale_with_no_shape_off_the_page() {
        for (scale, log) in [
            (LifeScale::Probability(Base::SmallestExtreme), true),
            (LifeScale::Probability(Base::Normal), false),
            (LifeScale::Probability(Base::LargestExtreme), true),
            (LifeScale::Probability(Base::Logistic), true),
            (LifeScale::Percent, false),
            (LifeScale::Linear, false),
        ] {
            let drawing = draw(vec![panel(scale, log, 0)]);
            let text = format!("{:?}", drawing.shapes);
            assert!(!text.contains("NaN") && !text.contains("inf"), "{scale:?}: {text}");
            assert_eq!((drawing.width, drawing.height), (640.0, 390.0), "{scale:?}");
            let points = drawing.shapes.iter().filter(|s| s.is_part("point")).count();
            assert_eq!(points, if matches!(scale, LifeScale::Probability(_)) { 3 } else { 0 });
        }
    }

    #[test]
    fn draws_two_to_a_row_with_one_key() {
        let panels: Vec<LifePanel> = (0..3).map(|k| panel(LifeScale::Percent, false, k)).collect();
        let drawing = draw(panels);
        assert_eq!((drawing.width, drawing.height), (680.0, 30.0 + 2.0 * 280.0 + 36.0));
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("legend")).count(), 3);
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("running")).count(), 6);
    }

    #[test]
    fn the_limits_of_a_share_never_rise() {
        let some = |values: &[f64]| values.iter().map(|v| Some(*v)).collect::<Vec<_>>();
        assert_eq!(falling(&some(&[100.0, 0.0, 60.0, 88.0, 40.0]), true), some(&[100.0, 88.0, 88.0, 88.0, 40.0]));
        assert_eq!(falling(&some(&[100.0, 98.0, 100.0, 70.0]), false), some(&[100.0, 98.0, 98.0, 70.0]));
        assert_eq!(falling(&[Some(9.0), None, Some(3.0)], true), [Some(9.0), None, Some(3.0)]);
    }

    #[test]
    fn a_panel_with_nothing_seen_still_has_its_axes() {
        let empty = LifePanel { series: vec![LifeSeries::default()], ..panel(LifeScale::Probability(Base::Normal), true, 0) };
        let drawing = draw(vec![empty]);
        assert!(!format!("{:?}", drawing.shapes).contains("NaN"));
    }
}
