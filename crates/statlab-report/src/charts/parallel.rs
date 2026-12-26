//! The parallel coordinates plot (P10): an axis for each column side by side, each with the
//! values at its ends, and each row a line across them, broken where a value is missing. With
//! groups, each in its color, the one chosen last and thicker, on top of the rest.

use super::axes::clip;
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Point, Shape};
use super::thin;
use std::collections::HashMap;

pub struct ParallelAxis {
    pub name: String,
    /// What is written at the axis's top and bottom.
    pub top: String,
    pub bottom: String,
}

pub struct ParallelLine {
    pub group: usize,
    /// Its place on each axis, 0 at the bottom and 1 at the top.
    pub at: Vec<Option<f64>>,
    pub tip: Option<String>,
}

pub struct ParallelInput {
    pub title: String,
    pub label: String,
    pub axes: Vec<ParallelAxis>,
    pub lines: Vec<ParallelLine>,
    /// The groups' column and names; none without groups.
    pub group_title: String,
    pub groups: Vec<String>,
    /// The group drawn last.
    pub top: Option<usize>,
}

const FONT: f64 = 12.0;
const SMALL: f64 = 11.0;
const HEIGHT: f64 = 400.0;
const KEY_ROOM: f64 = 128.0;

pub fn parallel_drawing(input: &ParallelInput) -> Drawing {
    let count = input.axes.len().max(2);
    let key = if input.groups.is_empty() { 0.0 } else { KEY_ROOM };
    // Room between the axes for the lines to tell apart: at least 58 a gap.
    let (margin, least) = (46.0, 58.0);
    let width = f64::max(640.0, 2.0 * margin + key + least * (count - 1) as f64);
    let gap = (width - 2.0 * margin - key) / (count - 1) as f64;
    let (top, bottom) = (62.0, HEIGHT - 52.0);
    let x = |k: usize| margin + gap * k as f64;
    let y = |at: f64| bottom - at * (bottom - top);
    let mut shapes = vec![Shape::text(width / 2.0, FONT * 1.6, input.title.clone(), ColorRole::Text).anchor(Anchor::Middle).bold(true)];

    let color = |group: usize| if input.groups.is_empty() { ColorRole::Point } else { CATEGORY_FILLS[group % CATEGORY_FILLS.len()] };
    // Fewer lines can be thicker; the top group stands out in either case.
    let slim = if input.lines.len() > 300 { 0.6 } else { 1.2 };
    // Of many thousands of lines, one that follows another of its group to the half pixel is left
    // out, and the last of them, on top, stands for it too.
    let path_of = |line: &ParallelLine| -> (usize, Vec<Option<i32>>) {
        (line.group, line.at.iter().map(|at| at.map(|at| (at * (bottom - top) * 2.0).round() as i32)).collect())
    };
    let mut same: HashMap<(usize, Vec<Option<i32>>), Vec<usize>> = HashMap::new();
    if input.lines.len() > thin::WHOLE {
        for (i, line) in input.lines.iter().enumerate() {
            same.entry(path_of(line)).or_default().push(i);
        }
    }
    let mut draw = |index: usize, line: &ParallelLine, thickness: f64| {
        let alike = if same.is_empty() { vec![index] } else { same[&path_of(line)].clone() };
        if alike.last() != Some(&index) {
            return;
        }
        let mut places: Vec<usize> = Vec::new();
        let mut run: Vec<Point> = Vec::new();
        let mut end = |run: &mut Vec<Point>, places: &mut Vec<usize>| {
            let shape = match run.as_slice() {
                [] => return,
                [[cx, cy]] => Shape::circle(*cx, *cy, 2.0, Some(color(line.group)), color(line.group), 0.0),
                points => Shape::path(points.to_vec(), color(line.group), thickness),
            };
            let marks = alike
                .iter()
                .flat_map(|&row| places.iter().filter_map(move |&k| Some((row, x(k), y(input.lines[row].at.get(k).copied().flatten()?)))));
            shapes.push(shape.part("row").maybe_tip(line.tip.clone()).stands_for(0, marks));
            run.clear();
            places.clear();
        };
        for (k, at) in line.at.iter().enumerate() {
            match at {
                Some(at) => {
                    run.push([x(k), y(*at)]);
                    places.push(k);
                }
                None => end(&mut run, &mut places),
            }
        }
        end(&mut run, &mut places);
    };
    let on_top = |line: &ParallelLine| Some(line.group) == input.top && !input.groups.is_empty();
    for (i, line) in input.lines.iter().enumerate().filter(|(_, line)| !on_top(line)) {
        draw(i, line, slim);
    }
    for (i, line) in input.lines.iter().enumerate().filter(|(_, line)| on_top(line)) {
        draw(i, line, slim + 0.8);
    }

    for (k, axis) in input.axes.iter().enumerate() {
        let room = gap - 6.0;
        shapes.push(Shape::line(x(k), top, x(k), bottom, ColorRole::Text, 1.2).part("axis"));
        let word =
            |text: &str, at: f64, role: ColorRole| Shape::text(x(k), at, clip(text, room, SMALL), role).anchor(Anchor::Middle).size(SMALL);
        shapes.push(word(&axis.top, top - 6.0, ColorRole::Muted).part("axis-top"));
        shapes.push(word(&axis.bottom, bottom + 14.0, ColorRole::Muted).part("axis-bottom"));
        shapes.push(word(&axis.name, bottom + 32.0, ColorRole::Text).part("axis-name").tip(axis.name.clone()));
    }

    if !input.groups.is_empty() {
        let left = width - KEY_ROOM + 4.0;
        let room = KEY_ROOM - 10.0;
        shapes.push(
            Shape::text(left, top + 4.0, clip(&input.group_title, room, SMALL), ColorRole::Text)
                .anchor(Anchor::Start)
                .size(SMALL)
                .bold(true)
                .part("key-title"),
        );
        for (g, name) in input.groups.iter().enumerate() {
            let at = top + 24.0 + g as f64 * 20.0;
            let thickness = if Some(g) == input.top { 3.4 } else { 1.8 };
            shapes.push(Shape::line(left, at - 4.0, left + 16.0, at - 4.0, color(g), thickness).part("key-line"));
            shapes.push(
                Shape::text(left + 22.0, at, clip(name, room - 22.0, SMALL), ColorRole::Text)
                    .anchor(Anchor::Start)
                    .size(SMALL)
                    .part("key-label")
                    .tip(name.clone()),
            );
        }
    }
    Drawing { width, height: HEIGHT, label: input.label.clone(), font_size: FONT, shapes }
}
