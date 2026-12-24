//! The workspace's Ideas and causes tools: the fishbone, the mind map, the critical-to (CT) tree,
//! the 5 Whys and the cause-and-effect matrix.

use std::collections::HashMap;
use std::rc::Rc;

use super::super::{Memo, Words, data_of, fingerprint, num, remember, row, rows, txt};
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted};
use crate::json::Js;

/// Text compared as people read it: trimmed, and the same in upper and lower case.
fn key(text: &str) -> String {
    text.trim().to_lowercase()
}

// ---------------------------------------------------------------------------------------------
// Fishbone

/// A fishbone's causes grouped by category, each group in the order its category first appears,
/// each cause once. A category is matched trimmed and in any case, keeping its first spelling; the
/// causes with no category make one group named "".
pub fn fishbone_branches(data: &Js) -> Vec<(String, Vec<String>)> {
    let mut branches: Vec<(String, Vec<String>)> = Vec::new();
    for item in rows(data, "causes") {
        let cause = txt(item, "cause").trim();
        if cause.is_empty() {
            continue;
        }
        let category = txt(item, "category").trim();
        let at = match branches.iter().position(|(name, _)| key(name) == key(category)) {
            Some(at) => at,
            None => {
                branches.push((category.to_owned(), Vec::new()));
                branches.len() - 1
            }
        };
        let causes = &mut branches[at].1;
        if !causes.iter().any(|known| key(known) == key(cause)) {
            causes.push(cause.to_owned());
        }
    }
    branches
}

fn cause_count(data: &Js, _: &Js) -> Option<f64> {
    Some(fishbone_branches(data).iter().map(|(_, causes)| causes.len()).sum::<usize>() as f64)
}

fn category_count(data: &Js, _: &Js) -> Option<f64> {
    Some(fishbone_branches(data).len() as f64)
}

// ---------------------------------------------------------------------------------------------
// Mind map

/// The mind map's nodes: the rows with a name.
fn named_nodes(data: &Js) -> Vec<&Js> {
    rows(data, "nodes").iter().filter(|item| !txt(item, "node").trim().is_empty()).collect()
}

/// A node's level below the central topic, by its parent links: 1 for a node on the topic (a blank
/// parent, the topic's own name, or a name no node has), one more than its parent's otherwise, and
/// `None` for a node whose links go round in a circle. A parent is found by its name, trimmed and in
/// any case; when two nodes share a name, the first is the parent.
pub fn mind_map_depth(row: &Js, data: &Js) -> Option<f64> {
    if txt(row, "node").trim().is_empty() {
        return None;
    }
    let levels = mind_map_levels(data);
    levels.depth_below(&key(txt(row, "parent")))
}

/// A mind map's levels, worked out once for its data: each named node's first place by its name,
/// each named node's level, and the topic's key.
struct MindMapLevels {
    first: HashMap<String, usize>,
    depths: Vec<Option<f64>>,
    topic: String,
}

impl MindMapLevels {
    /// The level of a node whose parent has this key.
    fn depth_below(&self, parent: &str) -> Option<f64> {
        if parent.is_empty() || parent == self.topic {
            return Some(1.0);
        }
        match self.first.get(parent) {
            Some(&up) => self.depths[up].map(|depth| depth + 1.0),
            None => Some(1.0),
        }
    }
}

thread_local! {
    static MIND_MAP: Memo<MindMapLevels> = const { std::cell::RefCell::new(None) };
}

/// Every named node's level, each found once (a node's level waits for its parent's), so a map of
/// 2,000 nodes takes as long as reading them; kept for the next row asked about the same data.
fn mind_map_levels(data: &Js) -> Rc<MindMapLevels> {
    let print = fingerprint(data, &["topic"], "nodes", &["node", "parent"]);
    remember(&MIND_MAP, print, || {
        let nodes = named_nodes(data);
        let mut first = HashMap::with_capacity(nodes.len());
        for (at, node) in nodes.iter().enumerate() {
            first.entry(key(txt(node, "node"))).or_insert(at);
        }
        let topic = key(txt(data, "topic"));
        let parents: Vec<Option<usize>> = nodes
            .iter()
            .map(|node| {
                let parent = key(txt(node, "parent"));
                if parent.is_empty() || parent == topic { None } else { first.get(&parent).copied() }
            })
            .collect();
        // 0 not yet found, 1 being found, 2 found.
        let mut state = vec![0_u8; nodes.len()];
        let mut depths: Vec<Option<f64>> = vec![None; nodes.len()];
        for start in 0..nodes.len() {
            let mut path = Vec::new();
            let mut at = start;
            loop {
                if state[at] == 2 {
                    break;
                }
                if state[at] == 1 {
                    // A circle: every node on it, and every node hanging below it on this path,
                    // has no level.
                    for &node in &path {
                        state[node] = 2;
                    }
                    path.clear();
                    break;
                }
                state[at] = 1;
                path.push(at);
                match parents[at] {
                    Some(up) => at = up,
                    None => break,
                }
            }
            while let Some(node) = path.pop() {
                depths[node] = match parents[node] {
                    None => Some(1.0),
                    Some(up) => depths[up].map(|depth| depth + 1.0),
                };
                state[node] = 2;
            }
        }
        MindMapLevels { first, depths, topic }
    })
}

/// Each named node's parent among the named nodes (by index into them), or `None` for a node on the
/// central topic, as [`mind_map_depth`] reads the links; a node in a circle hangs on the topic.
pub fn mind_map_parents(data: &Js) -> Vec<(String, Option<usize>)> {
    let levels = mind_map_levels(data);
    named_nodes(data)
        .iter()
        .enumerate()
        .map(|(at, node)| {
            let name = txt(node, "node").trim().to_owned();
            let up = match levels.depths[at] {
                Some(d) if d > 1.0 => levels.first.get(&key(txt(node, "parent"))).copied(),
                _ => None,
            };
            (name, up)
        })
        .collect()
}

fn node_count(data: &Js, _: &Js) -> Option<f64> {
    Some(named_nodes(data).len() as f64)
}

fn deepest_node(data: &Js, _: &Js) -> Option<f64> {
    mind_map_levels(data).depths.iter().flatten().copied().reduce(f64::max)
}

// ---------------------------------------------------------------------------------------------
// CT tree

/// The critical-to categories, in the order the tree draws them.
pub const CT_CATEGORIES: &[(&str, Words)] = &[
    ("quality", Words::new("Quality", "Calidad")),
    ("delivery", Words::new("Delivery", "Entrega")),
    ("cost", Words::new("Cost", "Costo")),
    ("safety", Words::new("Safety", "Seguridad")),
    ("other", Words::new("Other", "Otro")),
];

fn requirement_count(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "requirements").iter().filter(|item| !txt(item, "requirement").trim().is_empty()).count() as f64)
}

fn requirements_measured(data: &Js, _: &Js) -> Option<f64> {
    let measured = |item: &&Js| ["target", "lower", "upper"].iter().any(|k| num(item, k).is_some());
    Some(rows(data, "requirements").iter().filter(|item| !txt(item, "requirement").trim().is_empty()).filter(measured).count() as f64)
}

// ---------------------------------------------------------------------------------------------
// 5 Whys

/// Where a row is in its table: the very row when the caller passes one of the data's own, else
/// the first row equal to it.
fn index_of(row: &Js, all: &[Js]) -> Option<usize> {
    all.iter().position(|item| std::ptr::eq(item, row)).or_else(|| all.iter().position(|item| item == row))
}

/// A why's number in its chain: 1 for the chain's first answered why, 2 for the next, and so on.
/// Rows with no answer have none; the chains are told apart by their name, trimmed and in any case.
pub fn why_level(row: &Js, data: &Js) -> Option<f64> {
    if txt(row, "answer").trim().is_empty() {
        return None;
    }
    let all = rows(data, "whys");
    let at = index_of(row, all)?;
    let chain = key(txt(row, "chain"));
    Some(all[..=at].iter().filter(|item| key(txt(item, "chain")) == chain && !txt(item, "answer").trim().is_empty()).count() as f64)
}

/// The chains of answered whys, each with its answers in order, in the order the chains appear.
pub fn why_chains(data: &Js) -> Vec<(String, Vec<String>)> {
    let mut chains: Vec<(String, Vec<String>)> = Vec::new();
    for item in rows(data, "whys") {
        let answer = txt(item, "answer").trim();
        if answer.is_empty() {
            continue;
        }
        let chain = txt(item, "chain").trim();
        match chains.iter_mut().find(|(name, _)| key(name) == key(chain)) {
            Some((_, answers)) => answers.push(answer.to_owned()),
            None => chains.push((chain.to_owned(), vec![answer.to_owned()])),
        }
    }
    chains
}

fn chain_count(data: &Js, _: &Js) -> Option<f64> {
    Some(why_chains(data).len() as f64)
}

fn deepest_chain(data: &Js, _: &Js) -> Option<f64> {
    why_chains(data).iter().map(|(_, answers)| answers.len() as f64).reduce(f64::max)
}

// ---------------------------------------------------------------------------------------------
// Cause-and-effect matrix

/// The score columns, against outputs 1 to 6.
const SCORES: [&str; 6] = ["s1", "s2", "s3", "s4", "s5", "s6"];

/// An input's total: each score times its output's weight, added up (a blank score or weight
/// counts 0), or `None` when the input has no score.
pub fn ce_total(row: &Js, data: &Js) -> Option<f64> {
    let outputs = rows(data, "outputs");
    let mut scored = false;
    let mut total = 0.0;
    for (k, score) in SCORES.iter().enumerate() {
        if let Some(score) = num(row, score) {
            scored = true;
            total += score * outputs.get(k).and_then(|output| num(output, "weight")).unwrap_or(0.0);
        }
    }
    scored.then_some(total)
}

/// The inputs that have a name and a total, highest total first (ties in the table's order): each
/// its step, its input and its total.
pub fn ce_ranked(data: &Js) -> Vec<(String, String, f64)> {
    let mut ranked: Vec<(String, String, f64)> = rows(data, "inputs")
        .iter()
        .filter(|item| !txt(item, "input").trim().is_empty())
        .filter_map(|item| Some((txt(item, "step").trim().to_owned(), txt(item, "input").trim().to_owned(), ce_total(item, data)?)))
        .collect();
    ranked.sort_by(|a, b| b.2.total_cmp(&a.2));
    ranked
}

fn ce_grand_total(data: &Js, _: &Js) -> Option<f64> {
    let ranked = ce_ranked(data);
    (!ranked.is_empty()).then(|| ranked.iter().map(|(_, _, total)| total).sum())
}

/// The mean total of the scored inputs (those with a name and at least one score; an input not yet
/// scored is not counted): the inputs at or above it are the ones to carry into the FMEA. The one
/// mean the matrix shows and the PFMEA's seed uses.
pub fn ce_mean_total(data: &Js, _: &Js) -> Option<f64> {
    let ranked = ce_ranked(data);
    (!ranked.is_empty()).then(|| ranked.iter().map(|(_, _, total)| total).sum::<f64>() / ranked.len() as f64)
}

/// The scored inputs at or above the mean total, highest first (ties in the table's order): each
/// its step, its input and its total. "At or above" is total · n ≥ Σ totals, exact for whole-number
/// scores and weights, so an input exactly at the mean is kept.
pub fn ce_top_inputs(data: &Js) -> Vec<(String, String, f64)> {
    let ranked = ce_ranked(data);
    let sum: f64 = ranked.iter().map(|(_, _, total)| total).sum();
    let n = ranked.len() as f64;
    ranked.into_iter().filter(|(_, _, total)| total * n >= sum).collect()
}

/// A fishbone cause as the matrix takes it: the cause with its category after it, as "Worn die
/// (Machines)", since a category is not a process step; the cause alone when it has none.
pub fn cause_with_category(category: &str, cause: &str) -> String {
    if category.trim().is_empty() { cause.trim().to_owned() } else { format!("{} ({})", cause.trim(), category.trim()) }
}

/// A new matrix's rows: every cause on the workspace's fishbones as an input, written with its
/// category ([`cause_with_category`]), its process step left for the team, each pair once; three
/// outputs to weigh.
fn ce_seed(workspace: &Js) -> Js {
    let mut inputs: Vec<Js> = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();
    for data in data_of(workspace, "fishbone") {
        for (category, causes) in fishbone_branches(data) {
            for cause in causes {
                let pair = (key(&category), key(&cause));
                if !seen.contains(&pair) {
                    seen.push(pair);
                    inputs.push(row(&[("input", &cause_with_category(&category, &cause))]));
                }
            }
        }
    }
    if inputs.is_empty() {
        inputs = (0..5).map(|_| row(&[])).collect();
    }
    Js::Object(vec![("outputs".to_owned(), Js::Array((0..3).map(|_| row(&[])).collect())), ("inputs".to_owned(), Js::Array(inputs))])
}

const SCORE_HINT: Words = Words::new(
    "0, 1, 3 or 9: how strongly the input moves this output (none, weak, moderate, strong).",
    "0, 1, 3 o 9: cuánto mueve la entrada a esta salida (nada, poco, moderado, mucho).",
);

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "fishbone",
        name: Words::new("Fishbone", "Diagrama de espina de pescado"),
        family: super::Family::Ideas,
        purpose: Words::new(
            "Gathers the team's possible causes of one effect, sorted into categories such as people, machines, methods, materials, measurements and environment, so no area is forgotten before the data pick the ones that matter.",
            "Reúne las posibles causas de un efecto que propone el equipo, ordenadas en categorías como personas, máquinas, métodos, materiales, mediciones y entorno, para no olvidar ningún área antes de que los datos elijan las que importan.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[hinted(
                    "effect",
                    "Effect (the problem)",
                    "Efecto (el problema)",
                    FieldKind::Text,
                    Words::new(
                        "The problem as the charter states it, such as cracked housings on line 3.",
                        "El problema como lo plantea el acta, como carcasas agrietadas en la línea 3.",
                    ),
                )],
            },
            Section::Table(TableDef {
                key: "causes",
                label: Words::new("Possible causes", "Causas posibles"),
                columns: &[
                    hinted(
                        "category",
                        "Category",
                        "Categoría",
                        FieldKind::Text,
                        Words::new(
                            "People, machines, methods, materials, measurements, environment, or a category of your own; each becomes a branch.",
                            "Personas, máquinas, métodos, materiales, mediciones, entorno, o una categoría propia; cada una es una rama.",
                        ),
                    ),
                    field("cause", "Possible cause", "Causa posible", FieldKind::Text),
                    field("notes", "Notes", "Notas", FieldKind::Text),
                ],
                start_rows: 6,
                totals: &[(Words::new("Causes", "Causas"), cause_count), (Words::new("Categories", "Categorías"), category_count)],
            }),
        ],
        seed: None,
        learn: "cause-and-effect-diagram",
    },
    ToolDef {
        kind: "mind-map",
        name: Words::new("Mind map", "Mapa mental"),
        family: super::Family::Ideas,
        purpose: Words::new(
            "Spreads ideas out from one central topic, each linked to the idea it grew from, so a brainstorm keeps its shape and its gaps show.",
            "Despliega ideas a partir de un tema central, cada una ligada a la idea de la que surgió, para que una lluvia de ideas conserve su forma y se vean sus huecos.",
        ),
        sections: &[
            Section::Fields { heading: None, fields: &[field("topic", "Central topic", "Tema central", FieldKind::Text)] },
            Section::Table(TableDef {
                key: "nodes",
                label: Words::new("Ideas", "Ideas"),
                columns: &[
                    field("node", "Idea", "Idea", FieldKind::Text),
                    hinted(
                        "parent",
                        "Grows from",
                        "Surge de",
                        FieldKind::Text,
                        Words::new(
                            "The idea it branches from, written as in its own row; blank for one on the central topic.",
                            "La idea de la que se ramifica, escrita como en su propia fila; en blanco para una sobre el tema central.",
                        ),
                    ),
                    field("level", "Level", "Nivel", FieldKind::Computed(mind_map_depth)),
                    field("notes", "Notes", "Notas", FieldKind::Text),
                ],
                start_rows: 5,
                totals: &[(Words::new("Ideas", "Ideas"), node_count), (Words::new("Deepest level", "Nivel más profundo"), deepest_node)],
            }),
        ],
        seed: None,
        learn: "mind-map",
    },
    ToolDef {
        kind: "ct-tree",
        name: Words::new("CT tree", "Árbol CT"),
        family: super::Family::Ideas,
        purpose: Words::new(
            "Breaks a business need into what is critical to quality, delivery, cost or safety, then into the drivers behind each and a requirement you can measure, with its target and limits.",
            "Desglosa una necesidad del negocio en lo crítico para la calidad, la entrega, el costo o la seguridad, luego en los impulsores de cada uno y en un requisito que se pueda medir, con su meta y sus límites.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[hinted(
                    "need",
                    "Business need",
                    "Necesidad del negocio",
                    FieldKind::Text,
                    Words::new(
                        "What the business or the customer needs, in a few words.",
                        "Lo que el negocio o el cliente necesita, en pocas palabras.",
                    ),
                )],
            },
            Section::Table(TableDef {
                key: "requirements",
                label: Words::new("Critical-to requirements", "Requisitos críticos"),
                columns: &[
                    field("category", "Critical to", "Crítico para", FieldKind::Choice(CT_CATEGORIES)),
                    field("driver", "Driver", "Impulsor", FieldKind::Text),
                    field("requirement", "Measurable requirement", "Requisito medible", FieldKind::Text),
                    field("unit", "Unit", "Unidad", FieldKind::Text),
                    field("target", "Target", "Meta", FieldKind::Number),
                    field("lower", "Lower limit", "Límite inferior", FieldKind::Number),
                    field("upper", "Upper limit", "Límite superior", FieldKind::Number),
                ],
                start_rows: 4,
                totals: &[
                    (Words::new("Requirements", "Requisitos"), requirement_count),
                    (Words::new("With a target or a limit", "Con meta o límite"), requirements_measured),
                ],
            }),
        ],
        seed: None,
        learn: "ct-tree",
    },
    ToolDef {
        kind: "five-whys",
        name: Words::new("5 Whys", "5 porqués"),
        family: super::Family::Ideas,
        purpose: Words::new(
            "Asks why the problem happened, then why that happened, until the answer is a cause the team can act on, with evidence for each answer; several chains when the problem has more than one path.",
            "Pregunta por qué ocurrió el problema, luego por qué ocurrió eso, hasta que la respuesta sea una causa sobre la que el equipo pueda actuar, con evidencia para cada respuesta; varias cadenas cuando el problema tiene más de un camino.",
        ),
        sections: &[
            Section::Fields { heading: None, fields: &[field("problem", "Problem", "Problema", FieldKind::LongText)] },
            Section::Table(TableDef {
                key: "whys",
                label: Words::new("Whys", "Porqués"),
                columns: &[
                    hinted(
                        "chain",
                        "Chain",
                        "Cadena",
                        FieldKind::Text,
                        Words::new(
                            "A name for each line of questioning, such as A and B; blank when there is one.",
                            "Un nombre para cada línea de preguntas, como A y B; en blanco cuando hay una sola.",
                        ),
                    ),
                    field("level", "Why number", "Número de porqué", FieldKind::Computed(why_level)),
                    field("answer", "Because…", "Porque…", FieldKind::Text),
                    field("evidence", "Evidence", "Evidencia", FieldKind::Text),
                ],
                start_rows: 5,
                totals: &[
                    (Words::new("Chains", "Cadenas"), chain_count),
                    (Words::new("Most whys in a chain", "Más porqués en una cadena"), deepest_chain),
                ],
            }),
            Section::Table(TableDef {
                key: "roots",
                label: Words::new("Root causes and countermeasures", "Causas raíz y contramedidas"),
                columns: &[
                    field("chain", "Chain", "Cadena", FieldKind::Text),
                    field("rootCause", "Root cause", "Causa raíz", FieldKind::Text),
                    field("countermeasure", "Countermeasure", "Contramedida", FieldKind::Text),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                    field("due", "Due", "Fecha límite", FieldKind::Date),
                ],
                start_rows: 1,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "five-whys",
    },
    ToolDef {
        kind: "ce-matrix",
        name: Words::new("Cause-and-effect matrix", "Matriz de causa y efecto"),
        family: super::Family::Ideas,
        purpose: Words::new(
            "Scores how strongly each input moves each output the customer cares about, weighs the outputs, and ranks the inputs by their totals, so the team takes the few that matter into the FMEA and the data collection.",
            "Califica cuánto mueve cada entrada a cada salida que le importa al cliente, pondera las salidas y ordena las entradas por su total, para que el equipo lleve las pocas que importan al AMEF y a la recolección de datos.",
        ),
        sections: &[
            Section::Table(TableDef {
                key: "outputs",
                label: Words::new("Outputs, in order (at most 6)", "Salidas, en orden (6 como máximo)"),
                columns: &[
                    field("output", "Output", "Salida", FieldKind::Text),
                    hinted(
                        "weight",
                        "Weight",
                        "Peso",
                        FieldKind::Number,
                        Words::new(
                            "1 to 10: how much the customer cares about this output.",
                            "1 a 10: cuánto le importa al cliente esta salida.",
                        ),
                    ),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Table(TableDef {
                key: "inputs",
                label: Words::new("Inputs", "Entradas"),
                columns: &[
                    field("step", "Process step", "Paso del proceso", FieldKind::Text),
                    field("input", "Input", "Entrada", FieldKind::Text),
                    hinted("s1", "Output 1", "Salida 1", FieldKind::Number, SCORE_HINT),
                    hinted("s2", "Output 2", "Salida 2", FieldKind::Number, SCORE_HINT),
                    hinted("s3", "Output 3", "Salida 3", FieldKind::Number, SCORE_HINT),
                    hinted("s4", "Output 4", "Salida 4", FieldKind::Number, SCORE_HINT),
                    hinted("s5", "Output 5", "Salida 5", FieldKind::Number, SCORE_HINT),
                    hinted("s6", "Output 6", "Salida 6", FieldKind::Number, SCORE_HINT),
                    field("total", "Total", "Total", FieldKind::Computed(ce_total)),
                ],
                start_rows: 5,
                totals: &[
                    (Words::new("All inputs", "Todas las entradas"), ce_grand_total),
                    (Words::new("Mean total", "Total promedio"), ce_mean_total),
                ],
            }),
        ],
        seed: Some(ce_seed),
        learn: "cause-and-effect-matrix",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    #[test]
    fn a_fishbone_groups_its_causes_by_category() {
        // Machines (spelled twice in different case) holds Worn die and Low pressure; Methods holds
        // Setup; the blank category holds Humidity. The repeated Worn die and the empty cause are
        // left out: 4 causes on 3 branches.
        let data = js(r#"{"effect":"Cracks","causes":[
            {"category":"Machines","cause":"Worn die"},{"category":"Methods","cause":"Setup"},
            {"category":" machines ","cause":"Low pressure"},{"category":"Machines","cause":"worn die"},
            {"category":"","cause":"Humidity"},{"category":"Methods","cause":"  "}]}"#);
        let branches = fishbone_branches(&data);
        assert_eq!(
            branches,
            vec![
                ("Machines".to_owned(), vec!["Worn die".to_owned(), "Low pressure".to_owned()]),
                ("Methods".to_owned(), vec!["Setup".to_owned()]),
                (String::new(), vec!["Humidity".to_owned()]),
            ]
        );
        assert_eq!(cause_count(&data, &data), Some(4.0));
        assert_eq!(category_count(&data, &data), Some(3.0));
    }

    #[test]
    fn a_mind_map_finds_each_ideas_level() {
        // Scrap is the topic. Material and Machine hang on it (level 1, Machine's parent written as
        // the topic); Supplier on Material (2); Lot mixing on Supplier (3); Stray on a parent no idea
        // has (1); Loop A and Loop B point at each other (none). Deepest: 3.
        let data = js(r#"{"topic":"Scrap","nodes":[
            {"node":"Material","parent":""},{"node":"Machine","parent":"scrap"},
            {"node":"Supplier","parent":"material"},{"node":"Lot mixing","parent":"Supplier"},
            {"node":"Stray","parent":"Nowhere"},{"node":"Loop A","parent":"Loop B"},{"node":"Loop B","parent":"Loop A"},
            {"node":"","parent":"Material"}]}"#);
        let levels: Vec<Option<f64>> = rows(&data, "nodes").iter().map(|item| mind_map_depth(item, &data)).collect();
        assert_eq!(levels, [Some(1.0), Some(1.0), Some(2.0), Some(3.0), Some(1.0), None, None, None]);
        assert_eq!(node_count(&data, &data), Some(7.0));
        assert_eq!(deepest_node(&data, &data), Some(3.0));
        let parents: Vec<Option<usize>> = mind_map_parents(&data).into_iter().map(|(_, up)| up).collect();
        assert_eq!(parents, [None, None, Some(0), Some(2), None, None, None], "a circle hangs on the topic");
        let me = js(r#"{"topic":"T","nodes":[{"node":"Self","parent":"self"}]}"#);
        assert_eq!(mind_map_depth(&rows(&me, "nodes")[0], &me), None, "an idea that grows from itself is a circle");
    }

    #[test]
    fn a_ct_tree_counts_its_requirements() {
        // Three requirements written, two with a target or a limit; the row with only a driver is
        // not a requirement.
        let data = js(r#"{"need":"On-time delivery","requirements":[
            {"category":"delivery","driver":"Lead time","requirement":"Days from order to ship","target":5,"upper":7},
            {"category":"quality","driver":"Fit","requirement":"Bore diameter","lower":24.98},
            {"category":"cost","driver":"Scrap","requirement":"Scrap rate"},
            {"category":"safety","driver":"Guarding","requirement":""}]}"#);
        assert_eq!(requirement_count(&data, &data), Some(3.0));
        assert_eq!(requirements_measured(&data, &data), Some(2.0));
    }

    #[test]
    fn five_whys_number_each_chain_on_its_own() {
        // Chain A: answers 1, 2 and 3 (the blank answer between them has no number); chain B (written
        // b) has 1 and 2. Two chains, the longest with 3 whys.
        let data = js(r#"{"whys":[
            {"chain":"A","answer":"Bolt loose"},{"chain":"B","answer":"Torque low"},{"chain":"A","answer":""},
            {"chain":"A","answer":"No torque check"},{"chain":"b","answer":"Tool not calibrated"},{"chain":"A","answer":"Not in the standard"}]}"#);
        let whys = rows(&data, "whys");
        let levels: Vec<Option<f64>> = whys.iter().map(|item| why_level(item, &data)).collect();
        assert_eq!(levels, [Some(1.0), Some(1.0), None, Some(2.0), Some(2.0), Some(3.0)]);
        let copy = whys[3].clone();
        assert_eq!(why_level(&copy, &data), Some(2.0), "a copy of a row finds its place too");
        assert_eq!(chain_count(&data, &data), Some(2.0));
        assert_eq!(deepest_chain(&data, &data), Some(3.0));
        assert_eq!(why_chains(&data)[1], ("B".to_owned(), vec!["Torque low".to_owned(), "Tool not calibrated".to_owned()]));
    }

    /// Outputs weighted 10, 6 and 3. Worn die scores 9, 3, 1: 90 + 18 + 3 = 111. Setup scores 3, 9
    /// and blank: 30 + 54 = 84. Humidity scores 1, 0, 0: 10. Gauge scores 0 on output 4, which has no
    /// weight: 0. The unscored and the unnamed inputs are left out. Grand total 111 + 84 + 10 + 0 =
    /// 205, mean 205 / 4 = 51.25.
    fn matrix() -> Js {
        js(r#"{"outputs":[{"output":"Cracks","weight":10},{"output":"Flatness","weight":6},{"output":"Color","weight":3}],
            "inputs":[
              {"step":"Press","input":"Setup","s1":3,"s2":9},
              {"step":"Press","input":"Worn die","s1":9,"s2":3,"s3":1},
              {"step":"Dry","input":"Humidity","s1":1,"s2":0,"s3":0},
              {"step":"Check","input":"Gauge","s4":0},
              {"step":"Press","input":"Unscored"},
              {"step":"Press","input":"","s1":9}]}"#)
    }

    #[test]
    fn a_ce_matrix_weighs_and_ranks_its_inputs() {
        let data = matrix();
        let totals: Vec<Option<f64>> = rows(&data, "inputs").iter().map(|item| ce_total(item, &data)).collect();
        assert_eq!(totals, [Some(84.0), Some(111.0), Some(10.0), Some(0.0), None, Some(90.0)]);
        let ranked = ce_ranked(&data);
        assert_eq!(
            ranked.iter().map(|(_, input, total)| (input.as_str(), *total)).collect::<Vec<_>>(),
            [("Worn die", 111.0), ("Setup", 84.0), ("Humidity", 10.0), ("Gauge", 0.0)]
        );
        assert_eq!(ce_grand_total(&data, &data), Some(205.0));
        assert_eq!(ce_mean_total(&data, &data), Some(51.25));
        let empty = js(r#"{"outputs":[],"inputs":[]}"#);
        assert_eq!(ce_mean_total(&empty, &empty), None);
        // The inputs to carry on: at or above 51.25, Worn die and Setup; the unscored input counts
        // neither in the mean nor among them.
        let top: Vec<String> = ce_top_inputs(&data).into_iter().map(|(_, input, _)| input).collect();
        assert_eq!(top, ["Worn die", "Setup"]);
    }

    #[test]
    fn a_ce_matrix_starts_from_the_fishbones_causes() {
        let workspace = js(r#"{"tools":[
            {"kind":"fishbone","data":{"causes":[{"category":"Machines","cause":"Worn die"},{"category":"Methods","cause":"Setup"},{"category":"","cause":"Humidity"}]}},
            {"kind":"sipoc","data":{}},
            {"kind":"fishbone","data":{"causes":[{"category":"machines","cause":"worn die"},{"category":"Materials","cause":"Resin lot"}]}}]}"#);
        let seed = ce_seed(&workspace);
        let inputs: Vec<(&str, &str)> = rows(&seed, "inputs").iter().map(|item| (txt(item, "step"), txt(item, "input"))).collect();
        assert_eq!(
            inputs,
            [("", "Worn die (Machines)"), ("", "Setup (Methods)"), ("", "Humidity"), ("", "Resin lot (Materials)")],
            "a category is not a process step"
        );
        assert_eq!(rows(&seed, "outputs").len(), 3);
        let none = ce_seed(&js(r#"{"tools":[]}"#));
        assert_eq!(rows(&none, "inputs").len(), 5, "with no fishbone, five empty inputs");
    }
}
