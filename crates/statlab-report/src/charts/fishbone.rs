//! Cause-and-effect (fishbone) diagrams (`src/charts/fishbone.ts`): the effect in a box at the head,
//! a spine leading to it, and the branches slanting into the spine, above and below in turn, each
//! with its causes written on short lines that meet the branch.

use super::axes::{clip, max_of, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Shape};
use statlab_data::js;

#[derive(Clone, Debug)]
pub struct Branch {
    pub label: String,
    pub causes: Vec<String>,
}

pub struct FishboneInput<'a> {
    pub title: String,
    pub label: String,
    /// The effect; empty when none was named.
    pub effect: String,
    /// Shown in the box when there is no effect.
    pub placeholder: String,
    pub branches: Vec<Branch>,
    /// "+3 more", in the chosen language.
    pub more: &'a dyn Fn(usize) -> String,
}

const WIDTH: f64 = 760.0;
const FONT: f64 = 12.0;
/// Causes written on a branch; the rest are counted on one more line (the table lists them all).
const SHOWN: usize = 12;
const ROW: f64 = 17.0;
const LABEL_HEIGHT: f64 = 22.0;

/// Words wrapped to lines of at most `chars` characters, up to `lines` lines.
fn wrap(text: &str, chars: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(js::is_space).filter(|word| !word.is_empty()) {
        let next = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if js::length(&next) <= chars || line.is_empty() {
            line = next;
        } else {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    let cut = |text: &str| format!("{}…", js::slice(text, 0.0, Some((chars - 1) as f64)));
    if out.len() > lines {
        let mut kept: Vec<String> = out[..lines].to_vec();
        kept[lines - 1] = cut(&kept[lines - 1]);
        return kept;
    }
    out.into_iter().map(|text| if js::length(&text) > chars { cut(&text) } else { text }).collect()
}

pub fn fishbone_drawing(input: &FishboneInput) -> Drawing {
    let small = FONT * 0.92;
    let mut shapes = vec![
        Shape::text(WIDTH / 2.0, FONT * 1.3, clip(&input.title, WIDTH - 8.0, FONT), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
    ];
    let top = js::round(FONT * 2.4);
    let rows = |causes: &[String]| (causes.len().min(SHOWN) + usize::from(causes.len() > SHOWN)) as f64;
    let above: Vec<&Branch> = input.branches.iter().step_by(2).collect();
    let below: Vec<&Branch> = input.branches.iter().skip(1).step_by(2).collect();
    let height_of = |side: &[&Branch]| js::max(70.0, 30.0 + max_of(0.0, side.iter().map(|branch| rows(&branch.causes))) * ROW);
    let upper = height_of(&above);
    let lower = if below.is_empty() { 40.0 } else { height_of(&below) };
    let spine_y = top + LABEL_HEIGHT + 4.0 + upper;
    let height = js::round(spine_y + lower + if below.is_empty() { 10.0 } else { LABEL_HEIGHT + 14.0 });

    // The effect at the head.
    let named = !input.effect.is_empty();
    let lines = wrap(if named { &input.effect } else { &input.placeholder }, 22, 5);
    let box_w = js::min(180.0, max_of(90.0, lines.iter().map(|line| text_width(line, FONT) + 18.0)));
    let box_h = lines.len() as f64 * (FONT + 4.0) + 14.0;
    let box_x = WIDTH - 8.0 - box_w;
    shapes.push(Shape::rect(box_x, spine_y - box_h / 2.0, box_w, box_h, Some(ColorRole::BoxFill), ColorRole::Box, 1.4).part("effect"));
    for (k, line) in lines.iter().enumerate() {
        let y = spine_y - ((lines.len() - 1) as f64 * (FONT + 4.0)) / 2.0 + k as f64 * (FONT + 4.0) + FONT * 0.35;
        shapes.push(
            Shape::text(box_x + box_w / 2.0, y, line.clone(), if named { ColorRole::Text } else { ColorRole::Muted })
                .part("effect-text")
                .anchor(Anchor::Middle)
                .bold(named),
        );
    }

    // The spine, with an arrowhead at the effect.
    let spine_start = 14.0;
    let spine_end = box_x - 2.0;
    shapes.push(Shape::line(spine_start, spine_y, spine_end - 8.0, spine_y, ColorRole::Text, 2.0).part("spine"));
    shapes.push(
        Shape::polygon(
            vec![[spine_end, spine_y], [spine_end - 10.0, spine_y - 5.0], [spine_end - 10.0, spine_y + 5.0]],
            ColorRole::Text,
            ColorRole::Text,
            1.0,
        )
        .part("arrow"),
    );

    // The branches: column c holds one branch above the spine and one below.
    let columns = js::max(1.0, above.len() as f64);
    let col_w = (spine_end - 16.0 - spine_start) / columns;
    for (k, branch) in input.branches.iter().enumerate() {
        let up = k % 2 == 0;
        let length = if up { upper } else { lower };
        let slant = js::min(length * 0.45, col_w * 0.4);
        let base_x = spine_start + ((k / 2) + 1) as f64 * col_w;
        let end_x = base_x - slant;
        let end_y = if up { spine_y - length } else { spine_y + length };
        let x_at = |y: f64| base_x - (slant * (y - spine_y).abs()) / length;
        shapes.push(Shape::line(end_x, end_y, base_x, spine_y, ColorRole::Box, 1.6).part("branch"));

        // The branch's name in a box at its far end.
        let name = clip(&branch.label, col_w - 20.0, FONT);
        let name_w = js::min(col_w - 8.0, text_width(&name, FONT) + 16.0);
        let name_y = if up { end_y - LABEL_HEIGHT - 2.0 } else { end_y + 2.0 };
        shapes.push(
            Shape::rect(end_x - name_w / 2.0, name_y, name_w, LABEL_HEIGHT, Some(ColorRole::Paper), ColorRole::Box, 1.0)
                .part("branch-box")
                .maybe_tip((branch.causes.len() > SHOWN).then(|| branch.causes.join("; "))),
        );
        shapes.push(
            Shape::text(end_x, name_y + LABEL_HEIGHT / 2.0 + FONT * 0.35, name, ColorRole::Text)
                .part("branch-name")
                .anchor(Anchor::Middle)
                .bold(true),
        );

        // Its causes, from the far end toward the spine.
        let mut shown: Vec<(String, String, &str)> =
            branch.causes.iter().take(SHOWN).map(|cause| (cause.clone(), cause.clone(), "cause")).collect();
        if branch.causes.len() > SHOWN {
            shown.push(((input.more)(branch.causes.len() - SHOWN), branch.causes[SHOWN..].join("; "), "cause-more"));
        }
        for (j, (text, tip, part)) in shown.iter().enumerate() {
            let y = if up { end_y + 18.0 + j as f64 * ROW } else { spine_y + 22.0 + j as f64 * ROW };
            let x = x_at(y);
            let text = clip(text, col_w - 26.0, small);
            let w = text_width(&text, small) + 8.0;
            shapes.push(Shape::line(x - w, y, x, y, ColorRole::Axis, 1.0).part("cause-line"));
            shapes.push(
                Shape::text(x - 4.0, y - 3.0, text, if *part == "cause" { ColorRole::Text } else { ColorRole::Muted })
                    .part(part)
                    .anchor(Anchor::End)
                    .size(small)
                    .tip(tip.clone()),
            );
        }
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}
