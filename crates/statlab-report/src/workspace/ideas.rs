//! The drawings of the workspace's Ideas and causes tools: the fishbone (through the cause-and-effect
//! diagram's own drawing), the mind map and the CT tree as trees, and the cause-and-effect matrix's
//! inputs ranked by their totals.

use super::count_of;
use super::maps::{fmt, say, wrap};
use crate::charts::axes::{clip, text_width};
use crate::charts::fishbone::{Branch, FishboneInput, fishbone_drawing};
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Shape};
use statlab_data::json::Js;
use statlab_data::workspace::tools::ideas::{CT_CATEGORIES, ce_mean_total, ce_ranked, fishbone_branches, mind_map_parents};
use statlab_data::workspace::{num, rows, txt};

const FONT: f64 = 12.0;

/// An ideas tool's drawing, or `None` for a tool with none or with nothing to draw yet.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "fishbone" => fishbone(data, lang),
        "mind-map" => mind_map(data, lang),
        "ct-tree" => ct_tree(data, lang),
        "ce-matrix" => ce_matrix(data, lang),
        _ => None,
    }
}

fn fishbone(data: &Js, lang: &str) -> Option<Drawing> {
    let effect = txt(data, "effect").trim().to_owned();
    let branches = fishbone_branches(data);
    if branches.is_empty() && effect.is_empty() {
        return None;
    }
    let other = say(lang, "Other", "Otras");
    let branches: Vec<Branch> = branches
        .into_iter()
        .map(|(label, causes)| Branch { label: if label.is_empty() { other.to_owned() } else { label }, causes })
        .collect();
    let title = if effect.is_empty() {
        say(lang, "Possible causes", "Causas posibles").to_owned()
    } else {
        format!("{} {effect}", say(lang, "Possible causes of", "Causas posibles de"))
    };
    let total: usize = branches.iter().map(|branch| branch.causes.len()).sum();
    let list = branches.iter().map(|branch| format!("{}: {}", branch.label, branch.causes.join(", "))).collect::<Vec<_>>().join(". ");
    let label = match lang {
        "es" => format!(
            "{title}: {} en {}. {list}.",
            count_of(lang, total, ("", ""), ("causa", "causas")),
            count_of(lang, branches.len(), ("", ""), ("rama", "ramas"))
        ),
        _ => format!(
            "{title}: {} on {}. {list}.",
            count_of(lang, total, ("cause", "causes"), ("", "")),
            count_of(lang, branches.len(), ("branch", "branches"), ("", ""))
        ),
    };
    let more = |count: usize| match lang {
        "es" => format!("+{count} más"),
        _ => format!("+{count} more"),
    };
    Some(fishbone_drawing(&FishboneInput {
        title,
        label,
        effect,
        placeholder: say(lang, "Effect", "Efecto").to_owned(),
        branches,
        more: &more,
    }))
}

// ---------------------------------------------------------------------------------------------
// Trees

/// A node of a tree drawing: its text, an optional second line, and its children.
struct Node {
    text: String,
    detail: Option<String>,
    part: &'static str,
    children: Vec<Node>,
}

impl Node {
    fn new(text: String, part: &'static str) -> Node {
        Node { text, detail: None, part, children: Vec::new() }
    }
}

const COLUMN: f64 = 196.0;
const NODE_W: f64 = 168.0;
const GAP: f64 = 10.0;
const LINE: f64 = FONT + 3.0;

fn lines_of(node: &Node) -> (Vec<String>, Option<String>) {
    let lines = wrap(&node.text, 25, 3);
    let lines = if lines.is_empty() { vec!["…".to_owned()] } else { lines };
    (lines, node.detail.as_ref().map(|detail| clip(detail, NODE_W - 10.0, FONT * 0.85)))
}

fn node_height(node: &Node) -> f64 {
    let (lines, detail) = lines_of(node);
    (lines.len() + usize::from(detail.is_some())) as f64 * LINE + 12.0
}

/// Lays the tree out left to right: each node's centre, its depth and its parent's index, in the
/// order drawn. The leaves are stacked from `cursor` down; a parent sits midway along its children.
fn place(node: &Node, depth: usize, cursor: &mut f64, out: &mut Vec<(f64, usize, Option<usize>)>, parent: Option<usize>) -> f64 {
    let at = out.len();
    out.push((0.0, depth, parent));
    let height = node_height(node);
    let top = *cursor;
    let centre = if node.children.is_empty() {
        *cursor += height + GAP;
        top + height / 2.0
    } else {
        let centres: Vec<f64> = node.children.iter().map(|child| place(child, depth + 1, cursor, out, Some(at))).collect();
        let middle = (centres[0] + centres[centres.len() - 1]) / 2.0;
        // A parent taller than its children's span pushes the next leaves down.
        *cursor = cursor.max(middle + height / 2.0 + GAP);
        middle
    };
    out[at].0 = centre;
    centre
}

fn flatten<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
    out.push(node);
    for child in &node.children {
        flatten(child, out);
    }
}

fn tree_drawing(root: &Node, title: String, label: String) -> Drawing {
    let top = FONT * 3.0;
    let mut cursor = top;
    let mut placed = Vec::new();
    place(root, 0, &mut cursor, &mut placed, None);
    let mut nodes = Vec::new();
    flatten(root, &mut nodes);
    let depth = placed.iter().map(|(_, depth, _)| *depth).max().unwrap_or(0);
    let width = 16.0 + depth as f64 * COLUMN + NODE_W + 16.0;
    let height = cursor + 6.0;
    let mut shapes = vec![
        Shape::text(width / 2.0, FONT * 1.6, clip(&title, width - 16.0, FONT * 1.1), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true)
            .size(FONT * 1.1),
    ];
    let x_of = |depth: usize| 16.0 + depth as f64 * COLUMN;
    for (centre, depth, parent) in &placed {
        if let Some(parent) = parent {
            let (pc, pd, _) = placed[*parent];
            let (x1, x2) = (x_of(pd) + NODE_W, x_of(*depth));
            let mid = (x1 + x2) / 2.0;
            shapes.push(Shape::path(vec![[x1, pc], [mid, pc], [mid, *centre], [x2, *centre]], ColorRole::Axis, 1.2).part("link"));
        }
    }
    for (node, (centre, depth, _)) in nodes.iter().zip(&placed) {
        let (lines, detail) = lines_of(node);
        let h = node_height(node);
        let (x, y) = (x_of(*depth), centre - h / 2.0);
        let root = *depth == 0;
        let fill = if root { ColorRole::BoxFill } else { ColorRole::Paper };
        shapes.push(
            Shape::rect(x, y, NODE_W, h, Some(fill), ColorRole::Box, if root { 1.6 } else { 1.0 }).part(node.part).tip(node.text.clone()),
        );
        for (j, line) in lines.iter().enumerate() {
            shapes.push(
                Shape::text(x + NODE_W / 2.0, y + 6.0 + (j as f64 + 0.5) * LINE + FONT * 0.35, line.clone(), ColorRole::Text)
                    .part(if root { "root-text" } else { "node-text" })
                    .anchor(Anchor::Middle)
                    .bold(root || node.part == "category"),
            );
        }
        if let Some(detail) = detail {
            shapes.push(
                Shape::text(x + NODE_W / 2.0, y + 6.0 + (lines.len() as f64 + 0.5) * LINE + FONT * 0.3, detail, ColorRole::Muted)
                    .part("node-detail")
                    .anchor(Anchor::Middle)
                    .size(FONT * 0.85),
            );
        }
    }
    Drawing { width, height, label, font_size: FONT, shapes }
}

/// The tree as text for screen readers: each node with its children in brackets.
fn spoken(node: &Node) -> String {
    let mut text = node.text.clone();
    if let Some(detail) = &node.detail {
        text.push_str(&format!(" ({detail})"));
    }
    if !node.children.is_empty() {
        text.push_str(&format!(" [{}]", node.children.iter().map(spoken).collect::<Vec<_>>().join("; ")));
    }
    text
}

fn mind_map(data: &Js, lang: &str) -> Option<Drawing> {
    let ideas = mind_map_parents(data);
    let topic = txt(data, "topic").trim();
    if ideas.is_empty() && topic.is_empty() {
        return None;
    }
    let topic = if topic.is_empty() { say(lang, "Central topic", "Tema central").to_owned() } else { topic.to_owned() };
    fn grow(at: Option<usize>, ideas: &[(String, Option<usize>)], seen: &mut Vec<bool>) -> Vec<Node> {
        let mut children = Vec::new();
        for (k, (name, parent)) in ideas.iter().enumerate() {
            if *parent == at && !seen[k] {
                seen[k] = true;
                let mut node = Node::new(name.clone(), "idea");
                node.children = grow(Some(k), ideas, seen);
                children.push(node);
            }
        }
        children
    }
    let mut seen = vec![false; ideas.len()];
    let mut root = Node::new(topic, "topic");
    root.children = grow(None, &ideas, &mut seen);
    let title = format!("{}: {}", say(lang, "Mind map", "Mapa mental"), root.text);
    let label = format!("{title}. {}.", spoken(&root));
    Some(tree_drawing(&root, title, label))
}

/// A requirement's target and limits, as "target 5 · 3 to 7 d".
fn requirement_detail(item: &Js, lang: &str) -> Option<String> {
    let unit = txt(item, "unit").trim();
    let with_unit = |x: f64| if unit.is_empty() { fmt(x) } else { format!("{} {unit}", fmt(x)) };
    let mut parts = Vec::new();
    if let Some(target) = num(item, "target") {
        parts.push(format!("{} {}", say(lang, "target", "meta"), with_unit(target)));
    }
    match (num(item, "lower"), num(item, "upper")) {
        (Some(lower), Some(upper)) => parts.push(format!("{} {} {}", fmt(lower), say(lang, "to", "a"), with_unit(upper))),
        (Some(lower), None) => parts.push(format!("≥ {}", with_unit(lower))),
        (None, Some(upper)) => parts.push(format!("≤ {}", with_unit(upper))),
        (None, None) => {}
    }
    if parts.is_empty() && !unit.is_empty() {
        parts.push(unit.to_owned());
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn ct_tree(data: &Js, lang: &str) -> Option<Drawing> {
    let items: Vec<&Js> = rows(data, "requirements")
        .iter()
        .filter(|item| !txt(item, "driver").trim().is_empty() || !txt(item, "requirement").trim().is_empty())
        .collect();
    if items.is_empty() {
        return None;
    }
    let need = txt(data, "need").trim();
    let need = if need.is_empty() { say(lang, "Business need", "Necesidad del negocio").to_owned() } else { need.to_owned() };
    let mut root = Node::new(need, "need");
    for (id, words) in CT_CATEGORIES {
        let in_category: Vec<&&Js> =
            items.iter().filter(|item| txt(item, "category") == *id || (*id == "other" && txt(item, "category").is_empty())).collect();
        if in_category.is_empty() {
            continue;
        }
        let mut category = Node::new(words.get(lang).to_owned(), "category");
        for item in in_category {
            let driver = txt(item, "driver").trim();
            let requirement = txt(item, "requirement").trim();
            let leaf = (!requirement.is_empty()).then(|| {
                let mut node = Node::new(requirement.to_owned(), "requirement");
                node.detail = requirement_detail(item, lang);
                node
            });
            if driver.is_empty() {
                category.children.extend(leaf);
                continue;
            }
            let at = match category
                .children
                .iter()
                .position(|node| node.part == "driver" && node.text.to_lowercase() == driver.to_lowercase())
            {
                Some(at) => at,
                None => {
                    category.children.push(Node::new(driver.to_owned(), "driver"));
                    category.children.len() - 1
                }
            };
            category.children[at].children.extend(leaf);
        }
        root.children.push(category);
    }
    let title = format!("{}: {}", say(lang, "CT tree", "Árbol CT"), root.text);
    let label = format!("{title}. {}.", spoken(&root));
    Some(tree_drawing(&root, title, label))
}

// ---------------------------------------------------------------------------------------------
// Cause-and-effect matrix

/// The inputs a chart shows; the rest are counted on one more line.
const SHOWN: usize = 40;

fn ce_matrix(data: &Js, lang: &str) -> Option<Drawing> {
    let ranked = ce_ranked(data);
    if ranked.is_empty() {
        return None;
    }
    let mean = ce_mean_total(data, data);
    let width = 760.0;
    let (left, right) = (250.0, width - 70.0);
    let row = 22.0;
    let top = FONT * 3.4;
    let shown = ranked.len().min(SHOWN);
    let largest = ranked.iter().map(|(_, _, total)| *total).fold(0.0, f64::max);
    let scale = |x: f64| if largest > 0.0 { (right - left) * x.max(0.0) / largest } else { 0.0 };
    let title = say(lang, "Inputs ranked by weighted total", "Entradas ordenadas por total ponderado").to_owned();
    let mut shapes = vec![
        Shape::text(width / 2.0, FONT * 1.6, title.clone(), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true)
            .size(FONT * 1.1),
    ];
    for (k, (step, input, total)) in ranked.iter().take(shown).enumerate() {
        let y = top + k as f64 * row;
        let name = if step.is_empty() { input.clone() } else { format!("{step}: {input}") };
        let high = mean.is_some_and(|mean| *total >= mean);
        shapes.push(
            Shape::text(left - 8.0, y + row / 2.0 + FONT * 0.35, clip(&name, left - 20.0, FONT), ColorRole::Text)
                .part("input")
                .anchor(Anchor::End)
                .tip(name.clone()),
        );
        let fill = if high { ColorRole::Point } else { ColorRole::Axis };
        shapes.push(
            Shape::rect(left, y + 3.0, scale(*total), row - 6.0, Some(fill), fill, 0.0)
                .part(if high { "bar-high" } else { "bar" })
                .tip(format!("{name}: {}", fmt(*total))),
        );
        shapes.push(
            Shape::text(left + scale(*total) + 6.0, y + row / 2.0 + FONT * 0.35, fmt(*total), ColorRole::Text)
                .part("total")
                .size(FONT * 0.9),
        );
    }
    let mut bottom = top + shown as f64 * row;
    if ranked.len() > shown {
        let more = match lang {
            "es" => format!("+{} más", count_of(lang, ranked.len() - shown, ("", ""), ("entrada", "entradas"))),
            _ => format!("+{} more", count_of(lang, ranked.len() - shown, ("input", "inputs"), ("", ""))),
        };
        shapes.push(Shape::text(left - 8.0, bottom + FONT, more, ColorRole::Muted).part("more").anchor(Anchor::End));
        bottom += row;
    }
    shapes.push(Shape::line(left, top - 4.0, left, bottom, ColorRole::Axis, 1.0).part("axis"));
    if let Some(mean) = mean {
        let x = left + scale(mean);
        shapes.push(Shape::line(x, top - 6.0, x, bottom, ColorRole::Limit, 1.2).part("mean").dash(true));
        let text = format!("{} {}", say(lang, "Mean", "Promedio"), fmt(mean));
        let tx = (x - text_width(&text, FONT * 0.85) / 2.0).max(left);
        shapes.push(Shape::text(tx, top - 10.0, text, ColorRole::Limit).part("mean-label").size(FONT * 0.85));
    }
    let list = ranked.iter().map(|(_, input, total)| format!("{input} {}", fmt(*total))).collect::<Vec<_>>().join(", ");
    let mut label = format!("{title}: {list}.");
    if let Some(mean) = mean {
        label.push_str(&format!(" {} {}.", say(lang, "Mean", "Promedio"), fmt(mean)));
    }
    Some(Drawing { width, height: bottom + 12.0, label, font_size: FONT, shapes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{Kind, PRINT_PALETTE, drawing_to_svg};
    use statlab_data::json::parse;

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    fn texts(drawing: &Drawing, part: &str) -> Vec<String> {
        drawing
            .shapes
            .iter()
            .filter(|shape| shape.is_part(part))
            .filter_map(|shape| match &shape.kind {
                Kind::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    fn count(drawing: &Drawing, part: &str) -> usize {
        drawing.shapes.iter().filter(|shape| shape.is_part(part)).count()
    }

    #[test]
    fn a_fishbone_draws_a_branch_for_each_category() {
        let data = js(r#"{"effect":"Cracked housings","causes":[
            {"category":"Machines","cause":"Worn die"},{"category":"Materials","cause":"Wet resin"},
            {"category":"machines","cause":"Low pressure"},{"category":"","cause":"Humidity"},{"category":"Methods","cause":""}]}"#);
        let drawing = draw("fishbone", &data, "en").unwrap();
        assert_eq!(texts(&drawing, "branch-name"), ["Machines", "Materials", "Other"]);
        assert_eq!(texts(&drawing, "cause"), ["Worn die", "Low pressure", "Wet resin", "Humidity"]);
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        assert!(svg.contains("Cracked housings") && svg.contains("Possible causes of Cracked housings"));
        assert!(drawing.label.contains("4 causes on 3 branches"));
        assert_eq!(texts(&draw("fishbone", &data, "es").unwrap(), "branch-name")[2], "Otras");
        assert!(draw("fishbone", &js(r#"{"effect":" ","causes":[{"category":"Machines","cause":""}]}"#), "en").is_none());
    }

    #[test]
    fn a_mind_map_is_drawn_as_a_tree() {
        let data = js(r#"{"topic":"Scrap","nodes":[
            {"node":"Material","parent":""},{"node":"Supplier","parent":"Material"},{"node":"Lot mixing","parent":"supplier"},
            {"node":"Machine","parent":"Scrap"},{"node":"Loop A","parent":"Loop B"},{"node":"Loop B","parent":"Loop A"}]}"#);
        let drawing = draw("mind-map", &data, "en").unwrap();
        assert_eq!(count(&drawing, "topic"), 1);
        assert_eq!(count(&drawing, "idea"), 6, "ideas in a circle hang on the topic");
        assert_eq!(count(&drawing, "link"), 6);
        assert_eq!(texts(&drawing, "root-text"), ["Scrap"]);
        // Lot mixing is three levels out: its box starts at 16 + 3 × 196 = 604.
        let lot = drawing.shapes.iter().find(|shape| shape.tip.as_deref() == Some("Lot mixing")).unwrap();
        assert!(matches!(lot.kind, Kind::Rect { x, .. } if x == 604.0));
        assert_eq!(drawing.width, 16.0 + 3.0 * 196.0 + 168.0 + 16.0);
        assert!(drawing.label.contains("Scrap [Material [Supplier [Lot mixing]]; Machine; Loop A; Loop B]"), "{}", drawing.label);
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        assert!(svg.contains("Supplier") && svg.contains("Mind map: Scrap"));
        assert!(draw("mind-map", &js(r#"{"topic":"","nodes":[{"node":" ","parent":""}]}"#), "en").is_none());
        let topic_only = draw("mind-map", &js(r#"{"topic":"Scrap","nodes":[]}"#), "es").unwrap();
        assert_eq!(count(&topic_only, "topic"), 1);
    }

    #[test]
    fn tree_parents_sit_midway_along_their_children() {
        // Two leaves of one line (height 15 + 12 = 27) stacked from y = 36 with a gap of 10: their
        // centres are 49.5 and 86.5, so the parent's is 68.
        let mut root = Node::new("Root".to_owned(), "topic");
        root.children = vec![Node::new("A".to_owned(), "idea"), Node::new("B".to_owned(), "idea")];
        let (mut cursor, mut placed) = (36.0, Vec::new());
        place(&root, 0, &mut cursor, &mut placed, None);
        assert_eq!(placed, [(68.0, 0, None), (49.5, 1, Some(0)), (86.5, 1, Some(0))]);
        assert_eq!(cursor, 36.0 + 2.0 * 37.0);
    }

    #[test]
    fn a_ct_tree_groups_requirements_by_category_and_driver() {
        let data = js(r#"{"need":"On-time delivery","requirements":[
            {"category":"delivery","driver":"Lead time","requirement":"Days from order to ship","unit":"d","target":5,"lower":3,"upper":7},
            {"category":"quality","driver":"Fit","requirement":"Bore diameter","unit":"mm","lower":24.98},
            {"category":"delivery","driver":"lead time","requirement":"Late orders","upper":2,"unit":"%"},
            {"category":"","driver":"","requirement":"Noise"},
            {"category":"cost","driver":"","requirement":""}]}"#);
        let drawing = draw("ct-tree", &data, "en").unwrap();
        // Quality comes before delivery, as the categories are listed; a blank one is Other.
        assert_eq!(count(&drawing, "category"), 3);
        assert_eq!(count(&drawing, "driver"), 2, "Lead time once, whatever its case");
        assert_eq!(count(&drawing, "requirement"), 4);
        assert_eq!(texts(&drawing, "node-detail"), ["≥ 24.98 mm", "target 5 d · 3 to 7 d", "≤ 2 %"]);
        assert!(drawing.label.contains("Quality [Fit [Bore diameter (≥ 24.98 mm)]]; Delivery [Lead time"), "{}", drawing.label);
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        assert!(svg.contains("On-time delivery") && svg.contains("Noise"));
        assert_eq!(texts(&draw("ct-tree", &data, "es").unwrap(), "node-detail")[1], "meta 5 d · 3 a 7 d");
        assert!(draw("ct-tree", &js(r#"{"need":"x","requirements":[{"category":"cost"}]}"#), "en").is_none());
    }

    #[test]
    fn a_ce_matrix_ranks_its_inputs_against_the_mean() {
        // The matrix of the tool's tests: Worn die 111, Setup 84, Humidity 10, Gauge 0; mean 51.25,
        // so the first two are at or above it.
        let data = js(r#"{"outputs":[{"output":"Cracks","weight":10},{"output":"Flatness","weight":6},{"output":"Color","weight":3}],
            "inputs":[
              {"step":"Press","input":"Setup","s1":3,"s2":9},{"step":"Press","input":"Worn die","s1":9,"s2":3,"s3":1},
              {"step":"Dry","input":"Humidity","s1":1,"s2":0,"s3":0},{"step":"","input":"Gauge","s4":0}]}"#);
        let drawing = draw("ce-matrix", &data, "en").unwrap();
        assert_eq!(texts(&drawing, "input"), ["Press: Worn die", "Press: Setup", "Dry: Humidity", "Gauge"]);
        assert_eq!(texts(&drawing, "total"), ["111", "84", "10", "0"]);
        assert_eq!(count(&drawing, "bar-high"), 2);
        assert_eq!(count(&drawing, "bar"), 2);
        assert_eq!(texts(&drawing, "mean-label"), ["Mean 51.25"]);
        // Bars run from 250 to 690: 440 for the largest, 111; Setup's is 440 × 84 / 111.
        let setup = drawing.shapes.iter().find(|shape| shape.tip.as_deref() == Some("Press: Setup: 84")).unwrap();
        assert!(matches!(setup.kind, Kind::Rect { w, .. } if (w - 440.0 * 84.0 / 111.0).abs() < 1e-9));
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        assert!(svg.contains("Worn die") && svg.contains("Inputs ranked by weighted total"));
        assert_eq!(texts(&draw("ce-matrix", &data, "es").unwrap(), "mean-label"), ["Promedio 51.25"]);
        assert!(draw("ce-matrix", &js(r#"{"outputs":[],"inputs":[{"input":"x"}]}"#), "en").is_none());
        assert!(draw("five-whys", &data, "en").is_none());
    }
}
