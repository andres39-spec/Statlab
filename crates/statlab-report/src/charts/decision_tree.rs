//! A decision tree drawn as an outline (P12): the first question at the top, and under each question
//! its two answers, set in from it and joined to it by lines, as folders are listed in a file manager.
//! A row each, whatever the tree's shape, so a deep or wide tree stays as readable on a phone as a
//! small one, and a page may break between any two rows. Each row says the answer that leads to it,
//! its rows and what the tree predicts there, with a bar of its classes' shares or the place of its
//! mean among the others'.

use super::axes::{clip, text_width};
use super::shapes::{CATEGORY_FILLS, ColorRole, Drawing, Shape, stack_drawings};

/// What a node's bar shows.
pub enum NodeBar {
    /// Each class's share, in the classes' order.
    Shares(Vec<f64>),
    /// Where its mean lies between the least and the greatest drawn, from 0 to 1.
    At(f64),
}

pub struct OutlineNode {
    pub parent: Option<usize>,
    /// The answer that leads here.
    pub test: String,
    /// Its rows and what is predicted there.
    pub says: String,
    /// What stands above its bar: the leaves folded under it.
    pub note: String,
    /// The whole of both, and more, for a mouse.
    pub tip: String,
    pub leaf: bool,
    pub bar: NodeBar,
}

pub struct OutlineInput<'a> {
    pub title: String,
    pub label: String,
    /// The classes' names, for the key; none for a tree of numbers.
    pub classes: &'a [String],
    /// Each node after its parent, depth first.
    pub nodes: &'a [OutlineNode],
}

/// Narrow enough to stand whole in a phone's pane, since the app draws no graph below 85% of its width.
const WIDTH: f64 = 330.0;
const FONT: f64 = 12.0;
const SMALL: f64 = 11.0;
/// A row's height, and the rows of one piece.
const ROW: f64 = 37.0;
const PIECE: usize = 12;
const LEFT: f64 = 8.0;
/// The bar's width and height.
const BAR: (f64, f64) = (66.0, 9.0);

/// The whole drawing and its pieces.
pub fn outline_drawing(input: &OutlineInput) -> (Drawing, Vec<Drawing>) {
    let count = input.nodes.len();
    let mut depth = vec![0usize; count];
    // The last child of each node: the line down from a node ends there.
    let mut last = vec![None; count];
    for (i, node) in input.nodes.iter().enumerate() {
        if let Some(parent) = node.parent.filter(|&parent| parent < i) {
            depth[i] = depth[parent] + 1;
            last[parent] = Some(i);
        }
    }
    let deepest = depth.iter().copied().max().unwrap_or(0);
    let step = (110.0 / deepest.max(1) as f64).clamp(3.0, 16.0);
    let knob = |k: usize| LEFT + 4.0 + step * depth[k] as f64;
    let drawing = |height: f64, shapes| Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes };

    let mut pieces = Vec::new();
    // The title and the classes' colors, as many lines as the names take.
    let mut head = vec![
        Shape::text(WIDTH / 2.0, 14.0, clip(&input.title, WIDTH - 12.0, FONT + 1.0), ColorRole::Text)
            .bold(true)
            .size(FONT + 1.0)
            .anchor(super::shapes::Anchor::Middle)
            .part("title"),
    ];
    let (mut x, mut y) = (LEFT, 36.0);
    for (k, name) in input.classes.iter().enumerate() {
        let shown = clip(name, WIDTH - 2.0 * LEFT - 16.0, SMALL);
        let wide = 16.0 + text_width(&shown, SMALL) + 14.0;
        if x > LEFT && x + wide > WIDTH {
            (x, y) = (LEFT, y + 16.0);
        }
        let fill = CATEGORY_FILLS[k % CATEGORY_FILLS.len()];
        head.push(Shape::rect(x, y - 5.0, 10.0, 10.0, Some(fill), fill, 0.0).part("legend"));
        head.push(Shape::text(x + 15.0, y + 4.0, shown, ColorRole::Text).size(SMALL).part("legend"));
        x += wide;
    }
    let top = if input.classes.is_empty() { 28.0 } else { y + 14.0 };

    let mut start = 0;
    while start < count || pieces.is_empty() {
        let end = (start + PIECE).min(count);
        let offset = if start == 0 { top } else { 0.0 };
        let mut shapes = if start == 0 { std::mem::take(&mut head) } else { Vec::new() };
        for i in start..end {
            let node = &input.nodes[i];
            let row = offset + ROW * (i - start) as f64;
            let middle = row + 11.0;
            let own = knob(i);
            // The lines of the questions above it that go on past this row, and its own elbow.
            let mut above = node.parent;
            let mut child = i;
            while let Some(k) = above.filter(|&k| k < child) {
                let x = knob(k);
                let on = last[k].is_some_and(|end| end > i);
                if child == i {
                    shapes.push(Shape::line(x, row, x, if on { row + ROW } else { middle }, ColorRole::Muted, 1.0).part("branch"));
                    shapes.push(Shape::line(x, middle, own, middle, ColorRole::Muted, 1.0).part("branch"));
                } else if on {
                    shapes.push(Shape::line(x, row, x, row + ROW, ColorRole::Muted, 1.0).part("branch"));
                }
                (child, above) = (k, input.nodes[k].parent);
            }
            if last[i].is_some() {
                shapes.push(Shape::line(own, middle, own, row + ROW, ColorRole::Muted, 1.0).part("branch"));
            }
            let color = match &node.bar {
                NodeBar::Shares(shares) => {
                    let most = shares.iter().enumerate().fold(0, |best, (k, share)| if *share > shares[best] { k } else { best });
                    CATEGORY_FILLS[most % CATEGORY_FILLS.len()]
                }
                NodeBar::At(_) => ColorRole::Point,
            };
            let mark = if node.leaf {
                Shape::rect(own - 4.0, middle - 4.0, 8.0, 8.0, Some(color), color, 1.0)
            } else {
                Shape::circle(own, middle, 3.5, Some(ColorRole::Paper), ColorRole::Muted, 1.5)
            };
            shapes.push(mark.part("node").tip(node.tip.clone()));
            let text = own + 10.0;
            let bar = WIDTH - 8.0 - BAR.0;
            let free = if node.note.is_empty() { WIDTH - 6.0 } else { bar - 8.0 };
            shapes.push(Shape::text(text, middle + 4.0, clip(&node.test, free - text, FONT), ColorRole::Text).bold(node.leaf).part("test"));
            let under = middle + 15.0;
            if !node.note.is_empty() {
                shapes.push(Shape::text(bar, middle + 4.0, clip(&node.note, BAR.0, SMALL), ColorRole::Muted).size(SMALL).part("note"));
            }
            shapes
                .push(Shape::text(text, under + 4.0, clip(&node.says, bar - 8.0 - text, SMALL), ColorRole::Muted).size(SMALL).part("says"));
            match &node.bar {
                NodeBar::Shares(shares) => {
                    let mut x = bar;
                    for (k, share) in shares.iter().enumerate().filter(|(_, share)| **share > 0.0) {
                        let fill = CATEGORY_FILLS[k % CATEGORY_FILLS.len()];
                        let wide = BAR.0 * share;
                        shapes.push(
                            Shape::rect(x, under - BAR.1 / 2.0, wide, BAR.1, Some(fill), ColorRole::Paper, 0.5)
                                .part("share")
                                .tip(node.tip.clone()),
                        );
                        x += wide;
                    }
                }
                NodeBar::At(at) => {
                    shapes.push(Shape::line(bar, under, bar + BAR.0, under, ColorRole::Axis, 1.0).part("track"));
                    shapes.push(
                        Shape::circle(bar + 4.0 + (BAR.0 - 8.0) * at, under, 4.0, Some(ColorRole::Point), ColorRole::Paper, 0.75)
                            .part("mean")
                            .tip(node.tip.clone()),
                    );
                }
            }
        }
        pieces.push(drawing(offset + ROW * (end - start) as f64, shapes));
        start = end.max(start + 1);
    }
    let whole = stack_drawings(&pieces, &input.label).unwrap_or_else(|| drawing(top, Vec::new()));
    (whole, if pieces.len() > 1 { pieces } else { Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(parent: Option<usize>, leaf: bool) -> OutlineNode {
        OutlineNode {
            parent,
            test: "Temperature ≤ 180".into(),
            says: "12 rows: Leaking".into(),
            note: "+ 3 leaves".into(),
            tip: "tip".into(),
            leaf,
            bar: NodeBar::Shares(vec![0.25, 0.75]),
        }
    }

    #[test]
    fn a_row_for_each_node_and_pieces_a_page_can_break() {
        let classes = ["Good".to_owned(), "Leaking".to_owned()];
        // A chain of ten questions, each with a leaf first.
        let mut nodes = vec![node(None, false)];
        let mut parent = 0;
        for _ in 0..10 {
            nodes.push(node(Some(parent), true));
            nodes.push(node(Some(parent), false));
            parent = nodes.len() - 1;
        }
        let input = OutlineInput { title: "The tree".into(), label: "The tree".into(), classes: &classes, nodes: &nodes };
        let (whole, pieces) = outline_drawing(&input);
        assert_eq!(whole.shapes.iter().filter(|s| s.is_part("node")).count(), 21);
        assert_eq!(whole.shapes.iter().filter(|s| s.is_part("share")).count(), 42);
        assert_eq!(pieces.len(), 2);
        assert_eq!(whole.height, pieces.iter().map(|p| p.height).sum::<f64>());
        assert!(whole.width <= 330.0);
    }

    #[test]
    fn a_tree_that_asks_nothing() {
        let nodes = [OutlineNode { bar: NodeBar::At(0.5), ..node(None, true) }];
        let (whole, pieces) = outline_drawing(&OutlineInput { title: "T".into(), label: "T".into(), classes: &[], nodes: &nodes });
        assert!(pieces.is_empty());
        assert_eq!(whole.shapes.iter().filter(|s| s.is_part("mean")).count(), 1);
    }
}
