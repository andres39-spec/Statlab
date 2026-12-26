//! The wafer plot (P10): each wafer's outline with its notch, the sites or dies at their places,
//! colored by value on a sequential or a diverging scale, or by code, their values written where
//! they fit, over a smooth shading when asked; one map, or up to 25 side by side with one key.

use std::collections::HashMap;

use super::axes::{clip, text_width};
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, DIVERGING_7, Drawing, Point, RAMP, Shape};

pub struct WaferSite {
    pub x: f64,
    pub y: f64,
    pub value: f64,
    /// Its value as written on it.
    pub text: String,
    /// Its code, on a map of codes.
    pub code: Option<usize>,
    pub excluded: bool,
    pub tip: String,
}

pub struct WaferPanel<'a> {
    pub name: String,
    pub sites: Vec<WaferSite>,
    /// The shading at the nodes of a square mesh around the wafer, from the bottom row up.
    pub shading: &'a [Vec<f64>],
}

/// What the colors mean.
pub enum WaferColors {
    /// Even steps from the lowest value to the highest.
    Sequential { low: f64, high: f64 },
    /// Even steps either side of a target, as far as `reach` from it.
    Diverging { target: f64, reach: f64 },
    /// A color for each failing code; the dies that pass in a quiet one.
    Codes { names: Vec<String>, passes: Vec<bool>, other: String },
}

pub struct WaferInput<'a> {
    pub title: String,
    pub label: String,
    pub key_title: String,
    pub diameter: f64,
    pub exclusion: f64,
    /// "bottom", "top", "left" or "right".
    pub notch: String,
    pub colors: WaferColors,
    pub panels: Vec<WaferPanel<'a>>,
    /// A key's end as text.
    pub number: &'a dyn Fn(f64) -> String,
}

const FONT: f64 = 12.0;
const SMALL: f64 = 11.0;
const KEY_ROOM: f64 = 134.0;
const WIDTH: f64 = 680.0;
/// The most failing codes with a color of their own; the rest share one.
const CODE_COLORS: usize = 6;

impl WaferColors {
    fn step(&self, value: f64) -> usize {
        match self {
            WaferColors::Sequential { low, high } => {
                if high <= low {
                    return 3;
                }
                (((value - low) / (high - low) * 7.0).floor().max(0.0) as usize).min(6)
            }
            WaferColors::Diverging { target, reach } => {
                if *reach <= 0.0 {
                    return 3;
                }
                ((((value - target) / reach + 1.0) * 3.5).floor().max(0.0) as usize).min(6)
            }
            WaferColors::Codes { .. } => 0,
        }
    }

    fn of(&self, value: f64) -> (ColorRole, ColorRole) {
        let step = self.step(value);
        match self {
            WaferColors::Diverging { .. } => (DIVERGING_7[step], if matches!(step, 0 | 6) { ColorRole::Paper } else { ColorRole::Text }),
            _ => (RAMP[step], if step >= 4 { ColorRole::Paper } else { ColorRole::Text }),
        }
    }
}

/// How the failing codes are colored: each its place, those past the sixth sharing the last.
fn code_colors(passes: &[bool]) -> Vec<ColorRole> {
    let mut failing = 0;
    passes
        .iter()
        .map(|pass| {
            if *pass {
                return ColorRole::BoxFill;
            }
            failing += 1;
            if failing > CODE_COLORS { ColorRole::Muted } else { CATEGORY_FILLS[failing] }
        })
        .collect()
}

/// The marks' half width and height in mm: a regular grid's own pitch, else from the median
/// distance to the nearest site; and whether the sites are a grid of dies.
fn mark_size(sites: &[WaferSite], codes: bool) -> (f64, f64, bool) {
    let different = |at: fn(&WaferSite) -> f64| {
        let mut values: Vec<f64> = sites.iter().map(at).collect();
        values.sort_by(f64::total_cmp);
        let reach = values.last().copied().unwrap_or(0.0) - values.first().copied().unwrap_or(0.0);
        values.dedup_by(|a, b| (*a - *b).abs() <= 1e-6 * reach);
        values
    };
    let (xs, ys) = (different(|s| s.x), different(|s| s.y));
    let pitch = |values: &[f64]| values.windows(2).map(|w| w[1] - w[0]).fold(f64::INFINITY, f64::min);
    // Dies fill most of the grid of their columns and rows.
    let grid = xs.len() > 1 && ys.len() > 1 && xs.len() * ys.len() <= 2 * sites.len() && (codes || sites.len() > 40);
    if grid {
        return (pitch(&xs) / 2.0, pitch(&ys) / 2.0, true);
    }
    let mut nearest: Vec<f64> = sites
        .iter()
        .take(400)
        .enumerate()
        .map(|(i, a)| {
            sites.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| (a.x - b.x).hypot(a.y - b.y)).fold(f64::INFINITY, f64::min)
        })
        .filter(|d| d.is_finite())
        .collect();
    nearest.sort_by(f64::total_cmp);
    let half = nearest.get(nearest.len() / 2).copied().unwrap_or(f64::INFINITY) / 2.0;
    (half, half, false)
}

/// The mesh's value at a place, in shares of the wafer's square from its lower left corner.
fn between(shading: &[Vec<f64>], u: f64, v: f64) -> f64 {
    let last = shading.len() - 1;
    let place = |t: f64| {
        let at = (t.clamp(0.0, 1.0) * last as f64).min(last as f64);
        let low = (at.floor() as usize).min(last - 1);
        (low, at - low as f64)
    };
    let ((a, s), (b, t)) = (place(u), place(v));
    let row = |b: usize| shading[b][a] * (1.0 - s) + shading[b][a + 1] * s;
    row(b) * (1.0 - t) + row(b + 1) * t
}

fn circle_path(cx: f64, cy: f64, r: f64) -> Vec<Point> {
    (0..=72).map(|k| f64::from(k) * std::f64::consts::PI / 36.0).map(|a| [cx + r * a.cos(), cy + r * a.sin()]).collect()
}

fn panel(shapes: &mut Vec<Shape>, input: &WaferInput, panel: &WaferPanel, series: usize, (cx, cy, r): (f64, f64, f64), alone: bool) {
    let radius = input.diameter / 2.0;
    let scale = r / radius;
    let codes = match &input.colors {
        WaferColors::Codes { passes, .. } => Some(code_colors(passes)),
        _ => None,
    };
    shapes.push(Shape::circle(cx, cy, r, Some(ColorRole::Paper), ColorRole::Axis, 0.0).part("wafer"));
    let shaded = panel.shading.len() >= 2 && codes.is_none();
    if shaded {
        // Rows of short runs, each one color, cut at the wafer's edge.
        let cell = if alone { 2.0 } else { 3.0 };
        let rows = (2.0 * r / cell).ceil() as usize;
        let tall = 2.0 * r / rows as f64;
        for row in 0..rows {
            let middle = -r + (row as f64 + 0.5) * tall;
            let reach = (r * r - middle * middle).max(0.0).sqrt();
            let steps = ((2.0 * reach / cell).ceil() as usize).max(1);
            let wide = 2.0 * reach / steps as f64;
            let mut run: Option<(usize, ColorRole)> = None;
            let color_at = |k: usize| {
                let x = -reach + (k as f64 + 0.5) * wide;
                input.colors.of(between(panel.shading, (x / r + 1.0) / 2.0, (1.0 - middle / r) / 2.0)).0
            };
            for k in 0..=steps {
                let color = (k < steps).then(|| color_at(k));
                if let Some((from, held)) = run {
                    if color != Some(held) {
                        // Down into the next row, which is drawn over it, so no seam shows between them.
                        let left = cx - reach + from as f64 * wide;
                        shapes.push(
                            Shape::rect(
                                left,
                                cy + middle - tall / 2.0,
                                (k - from) as f64 * wide,
                                if row + 1 < rows { tall + 1.0 } else { tall },
                                Some(held),
                                held,
                                0.0,
                            )
                            .part("shade"),
                        );
                        run = color.map(|color| (k, color));
                    }
                } else {
                    run = color.map(|color| (k, color));
                }
            }
        }
    }
    let (half_w, half_h, dies) = mark_size(&panel.sites, codes.is_some());
    let (half_w, half_h) = (half_w * scale, half_h * scale);
    let most = if alone { 17.0 } else { 8.0 };
    let dot = (half_w.min(half_h) * 0.9).clamp(1.6, most);
    let font = if alone { SMALL } else { 9.0 };
    // Whether every value fits on its mark, or under it.
    let widest = panel.sites.iter().map(|s| text_width(&s.text, font)).fold(0.0, f64::max);
    let (inside, under) = if dies {
        (2.0 * half_w * 0.94 >= widest + 2.0 && 2.0 * half_h * 0.94 >= font + 2.0, false)
    } else {
        let small = dot.min(6.0);
        (2.0 * dot >= widest + 4.0, 2.0 * half_w.min(half_h) >= widest.max(small * 2.0 + font * 1.4))
    };
    let radius_of = if !dies && !inside && under { dot.min(6.0) } else { dot };
    for (index, site) in panel.sites.iter().enumerate() {
        let (x, y) = (cx + site.x * scale, cy - site.y * scale);
        let (fill, ink) = match (&codes, site.code) {
            (Some(colors), Some(code)) => {
                let color = colors.get(code).copied().unwrap_or(ColorRole::Muted);
                (color, if color == ColorRole::BoxFill { ColorRole::Text } else { ColorRole::Paper })
            }
            (Some(_), None) => (RAMP[2], ColorRole::Text),
            (None, _) => input.colors.of(site.value),
        };
        let (fill, line, thick, ink) = if site.excluded {
            (None, ColorRole::Muted, 1.0, ColorRole::Muted)
        } else {
            (Some(fill), if dies { ColorRole::Paper } else { ColorRole::Text }, 0.8, ink)
        };
        let shape = if dies {
            let (w, h) = (half_w * 1.88, half_h * 1.88);
            Shape::rect(x - w / 2.0, y - h / 2.0, w, h, fill, line, if site.excluded { 0.6 } else { 0.0 })
        } else {
            Shape::circle(x, y, radius_of, fill, line, thick)
        };
        shapes.push(shape.part("site").tip(site.tip.clone()).stands_for(series, [(index, x, y)]));
        if inside || under {
            let below = y + radius_of + font;
            let (at, ink) = if inside {
                (y + font * 0.35, ink)
            } else {
                // Over the site rather than under it where the wafer's edge or the notch would cross it.
                let crossed = ((x - cx).abs() + text_width(&site.text, font) / 2.0).hypot(below - cy) > r - 2.0;
                let at = if crossed || below > cy + r - 10.0 { y - radius_of - 4.0 } else { below };
                (at, if shaded { shade_ink(input, panel, site) } else { ColorRole::Text })
            };
            shapes.push(Shape::text(x, at, site.text.clone(), ink).anchor(Anchor::Middle).size(font).part("value"));
        }
    }
    shapes.push(Shape::circle(cx, cy, r, None, ColorRole::Text, 1.4).part("edge"));
    if input.exclusion > 0.0 {
        let inner = r * (1.0 - input.exclusion / radius);
        shapes.push(Shape::path(circle_path(cx, cy, inner), ColorRole::Muted, 0.8).dash(true).part("exclusion"));
    }
    // The notch, a small wedge cut into the edge.
    let (dx, dy) = match input.notch.as_str() {
        "top" => (0.0, -1.0),
        "left" => (-1.0, 0.0),
        "right" => (1.0, 0.0),
        _ => (0.0, 1.0),
    };
    let (deep, wide) = (if alone { 9.0 } else { 5.0 }, if alone { 7.0 } else { 4.0 });
    let edge = |along: f64, out: f64| [cx + dx * out - dy * along, cy + dy * out + dx * along];
    shapes.push(
        Shape::polygon(vec![edge(-wide, r + 1.5), edge(0.0, r - deep), edge(wide, r + 1.5)], ColorRole::Text, ColorRole::Paper, 0.0)
            .part("notch"),
    );
}

/// Ink that reads on the shading under a site's value.
fn shade_ink(input: &WaferInput, panel: &WaferPanel, site: &WaferSite) -> ColorRole {
    let share = |v: f64| (v / input.diameter * 2.0 + 1.0) / 2.0;
    input.colors.of(between(panel.shading, share(site.x), share(site.y))).1
}

pub fn wafer_drawing(input: &WaferInput) -> Drawing {
    let count = input.panels.len().max(1);
    let alone = count == 1;
    let columns = if alone { 1 } else { ((count as f64).sqrt().ceil() as usize).clamp(2, 5) };
    let rows = count.div_ceil(columns);
    let room = WIDTH - KEY_ROOM;
    let (cell_w, title) = (room / columns as f64, FONT * 2.6);
    let label = if alone { 0.0 } else { 18.0 };
    let r = if alone { 206.0 } else { cell_w / 2.0 - 8.0 };
    let cell_h = 2.0 * r + 16.0 + label;
    let height = f64::max(title + cell_h * rows as f64 + 8.0, 260.0);
    let mut shapes = vec![Shape::text(WIDTH / 2.0, FONT * 1.6, input.title.clone(), ColorRole::Text).anchor(Anchor::Middle).bold(true)];
    for (k, map) in input.panels.iter().enumerate() {
        let (cx, top) = (cell_w * ((k % columns) as f64 + 0.5), title + cell_h * (k / columns) as f64);
        if !alone {
            shapes.push(
                Shape::text(cx, top + 11.0, clip(&map.name, cell_w - 8.0, SMALL), ColorRole::Text)
                    .anchor(Anchor::Middle)
                    .size(SMALL)
                    .part("wafer-name"),
            );
        }
        panel(&mut shapes, input, map, k, (cx, top + label + r + 6.0, r), alone);
    }

    let left = room + 12.0;
    let top = title + 6.0;
    shapes.push(
        Shape::text(left, top + SMALL, clip(&input.key_title, KEY_ROOM - 16.0, SMALL), ColorRole::Text)
            .anchor(Anchor::Start)
            .size(SMALL)
            .bold(true)
            .part("key-title"),
    );
    let mut row = 0;
    let mut entry = |color: ColorRole, name: String| {
        let y = top + SMALL * 1.9 + f64::from(row) * 20.0;
        shapes.push(Shape::rect(left, y, 14.0, 14.0, Some(color), ColorRole::Axis, 0.5).part("key-swatch").tip(name.clone()));
        shapes.push(
            Shape::text(left + 20.0, y + 11.0, clip(&name, KEY_ROOM - 34.0, SMALL), ColorRole::Muted)
                .anchor(Anchor::Start)
                .size(SMALL)
                .part("key-label")
                .tip(name),
        );
        row += 1;
    };
    let mut ramp = |ramp: &[ColorRole; 7], low: f64, high: f64| {
        if high <= low {
            entry(ramp[3], (input.number)(low));
            return;
        }
        for step in (0..7).rev() {
            let at = |k: usize| (input.number)(low + (high - low) * k as f64 / 7.0);
            entry(ramp[step], format!("{} – {}", at(step), at(step + 1)));
        }
    };
    match &input.colors {
        WaferColors::Sequential { low, high } => ramp(&RAMP, *low, *high),
        WaferColors::Diverging { target, reach } => ramp(&DIVERGING_7, target - reach, target + reach),
        WaferColors::Codes { names, passes, other } => {
            let colors = code_colors(passes);
            let mut named: HashMap<bool, usize> = HashMap::new();
            for ((name, pass), color) in names.iter().zip(passes).zip(&colors) {
                let seen = named.entry(*pass).or_insert(0);
                *seen += 1;
                if *pass || *seen <= CODE_COLORS {
                    entry(*color, name.clone());
                } else if *seen == CODE_COLORS + 1 {
                    entry(*color, other.clone());
                }
            }
        }
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}
