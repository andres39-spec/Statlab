//! The workspace's Decisions tools: choosing among solutions and ideas (the Pugh matrix, the
//! solution desirability matrix, impact against effort), hearing what customers value (Kano's model
//! and the house of quality) and taking stock (SWOT).
//!
//! Every value these tools work out is a number, since a computed field holds one: the impact and
//! effort quadrant and the Kano category are codes, which their columns name in words
//! ([`QUADRANTS`], [`KANO_CATEGORIES`]) for the editor and the reports to show.

use std::rc::Rc;

use super::super::{Memo, Words, data_of, fingerprint, num, remember, row, rows, seeded, txt};
use super::{Compute, Family, FieldDef, FieldKind, Section, TableDef, ToolDef, field, hinted};
use crate::json::Js;

// ---------------------------------------------------------------------------------------------
// Pugh matrix
// ---------------------------------------------------------------------------------------------

/// A concept's score against the datum on one criterion.
const PUGH_SCORES: &[(&str, Words)] = &[
    ("1", Words::new("+ better than the datum", "+ mejor que la referencia")),
    ("0", Words::new("S same as the datum", "S igual que la referencia")),
    ("-1", Words::new("− worse than the datum", "− peor que la referencia")),
];

/// The concepts' name fields and their score columns, in order.
pub const CONCEPT_NAMES: [&str; 6] = ["concept1", "concept2", "concept3", "concept4", "concept5", "concept6"];
const CONCEPT_COLUMNS: [&str; 6] = ["c1", "c2", "c3", "c4", "c5", "c6"];

/// A criterion's score for concept `k` (0 to 5): +1, 0 or −1, or `None` when not scored.
pub fn pugh_score(row: &Js, k: usize) -> Option<f64> {
    match txt(row, CONCEPT_COLUMNS[k]) {
        "1" => Some(1.0),
        "0" => Some(0.0),
        "-1" => Some(-1.0),
        _ => None,
    }
}

/// A criterion's weight: the number typed, or 1 when it is blank.
fn pugh_weight(row: &Js) -> f64 {
    num(row, "weight").unwrap_or(1.0)
}

/// Whether concept `k` is in use: named, or scored on some criterion.
pub fn pugh_concept_used(data: &Js, k: usize) -> bool {
    !txt(data, CONCEPT_NAMES[k]).trim().is_empty() || rows(data, "criteria").iter().any(|row| pugh_score(row, k).is_some())
}

/// Concept `k`'s totals: how many criteria it beats the datum on, how many it falls short on, its
/// pluses less its minuses, and its scores each times its criterion's weight, added up; `None` for a
/// concept not in use.
pub fn pugh_concept_totals(data: &Js, k: usize) -> Option<[f64; 4]> {
    if !pugh_concept_used(data, k) {
        return None;
    }
    let mut totals = [0.0; 4];
    for row in rows(data, "criteria") {
        let Some(score) = pugh_score(row, k) else { continue };
        totals[0] += f64::from(u8::from(score > 0.0));
        totals[1] += f64::from(u8::from(score < 0.0));
        totals[2] += score;
        totals[3] += pugh_weight(row) * score;
    }
    Some(totals)
}

/// Total `T` (as `pugh_concept_totals` orders them) of concept `K`.
fn pugh_total<const K: usize, const T: usize>(data: &Js, _: &Js) -> Option<f64> {
    Some(pugh_concept_totals(data, K)?[T])
}

/// The four totals of each concept, under the criteria.
macro_rules! pugh_totals {
    ($($k:literal => $n:literal),*) => {
        &[$(
            (Words::new(concat!("Concept ", $n, ": number of +"), concat!("Concepto ", $n, ": número de +")), pugh_total::<$k, 0> as Compute),
            (Words::new(concat!("Concept ", $n, ": number of −"), concat!("Concepto ", $n, ": número de −")), pugh_total::<$k, 1> as Compute),
            (Words::new(concat!("Concept ", $n, ": sum"), concat!("Concepto ", $n, ": suma")), pugh_total::<$k, 2> as Compute),
            (Words::new(concat!("Concept ", $n, ": weighted sum"), concat!("Concepto ", $n, ": suma ponderada")), pugh_total::<$k, 3> as Compute),
        )*]
    };
}

const PUGH_TOTALS: &[(Words, Compute)] = pugh_totals!(0 => "1", 1 => "2", 2 => "3", 3 => "4", 4 => "5", 5 => "6");

// ---------------------------------------------------------------------------------------------
// Solution desirability matrix
// ---------------------------------------------------------------------------------------------

const DIRECTIONS: &[(&str, Words)] =
    &[("higher", Words::new("Higher is better", "Más alto es mejor")), ("lower", Words::new("Lower is better", "Más bajo es mejor"))];

/// A criterion of the desirability matrix: its score column, its weight and direction fields, its
/// name field (for the three the team names) and whether a higher score is better when no
/// direction is chosen.
struct Criterion {
    score: &'static str,
    weight: &'static str,
    direction: &'static str,
    name: Option<&'static str>,
    higher: bool,
}

const fn criterion(
    score: &'static str,
    weight: &'static str,
    direction: &'static str,
    name: Option<&'static str>,
    higher: bool,
) -> Criterion {
    Criterion { score, weight, direction, name, higher }
}

const CRITERIA: [Criterion; 8] = [
    criterion("impact", "impactWeight", "impactDirection", None, true),
    criterion("cost", "costWeight", "costDirection", None, false),
    criterion("time", "timeWeight", "timeDirection", None, false),
    criterion("risk", "riskWeight", "riskDirection", None, false),
    criterion("sustain", "sustainWeight", "sustainDirection", None, false),
    criterion("extra1", "extra1Weight", "extra1Direction", Some("extra1Name"), true),
    criterion("extra2", "extra2Weight", "extra2Direction", Some("extra2Name"), true),
    criterion("extra3", "extra3Weight", "extra3Direction", Some("extra3Name"), true),
];

/// A criterion's weight: the number typed (below 0 counts as 0), or 1 when blank; a criterion the
/// team may name counts only once it is named or weighted.
fn criterion_weight(data: &Js, c: &Criterion) -> f64 {
    match num(data, c.weight) {
        Some(weight) => weight.max(0.0),
        None if c.name.is_some_and(|name| txt(data, name).trim().is_empty()) => 0.0,
        None => 1.0,
    }
}

fn criterion_higher(data: &Js, c: &Criterion) -> bool {
    match txt(data, c.direction) {
        "higher" => true,
        "lower" => false,
        _ => c.higher,
    }
}

/// A solution's weighted desirability, 0 to 100: each criterion's score from 1 to 5 becomes a
/// desirability from 0 to 1, (s − 1)/4 when higher is better and (5 − s)/4 when lower is, and these
/// are averaged with the criteria's weights. A score left blank or outside 1 to 5 leaves its
/// criterion out of that solution's average; a solution with none scored has none.
fn desirability(row: &Js, data: &Js) -> Option<f64> {
    let (mut sum, mut total) = (0.0, 0.0);
    for c in &CRITERIA {
        let weight = criterion_weight(data, c);
        let Some(score) = num(row, c.score).filter(|s| (1.0..=5.0).contains(s)) else { continue };
        if weight <= 0.0 {
            continue;
        }
        let d = if criterion_higher(data, c) { (score - 1.0) / 4.0 } else { (5.0 - score) / 4.0 };
        sum += weight * d;
        total += weight;
    }
    (total > 0.0).then(|| 100.0 * sum / total)
}

/// A solution's rank by desirability: 1 for the most desirable, ties sharing the better rank.
fn desirability_rank(row: &Js, data: &Js) -> Option<f64> {
    let own = desirability(row, data)?;
    let all = desirabilities(data);
    // Sorted from the highest: the solutions above this one are those before the first not above it.
    Some(all.partition_point(|d| *d > own) as f64 + 1.0)
}

thread_local! {
    static DESIRABILITIES: Memo<Vec<f64>> = const { std::cell::RefCell::new(None) };
}

/// Every solution's desirability, highest first, worked out once for the data and kept for the
/// next row asked about it.
fn desirabilities(data: &Js) -> Rc<Vec<f64>> {
    let mut fields = Vec::with_capacity(3 * CRITERIA.len());
    let mut scores = Vec::with_capacity(CRITERIA.len());
    for c in &CRITERIA {
        fields.extend([c.weight, c.direction]);
        fields.extend(c.name);
        scores.push(c.score);
    }
    remember(&DESIRABILITIES, fingerprint(data, &fields, "solutions", &scores), || {
        let mut all: Vec<f64> = rows(data, "solutions").iter().filter_map(|other| desirability(other, data)).collect();
        all.sort_by(|a, b| b.total_cmp(a));
        all
    })
}

/// A new desirability matrix: each criterion's usual direction, and the concepts of the latest Pugh
/// matrix as its solutions (three empty rows when there is none).
fn desirability_seed(workspace: &Js) -> Js {
    let concepts: Vec<Js> = data_of(workspace, "pugh")
        .last()
        .map(|pugh| {
            CONCEPT_NAMES
                .iter()
                .map(|key| txt(pugh, key).trim())
                .filter(|name| !name.is_empty())
                .map(|name| row(&[("solution", name)]))
                .collect()
        })
        .unwrap_or_default();
    let solutions = if concepts.is_empty() { (0..3).map(|_| row(&[])).collect() } else { concepts };
    let mut data = seeded("solutions", solutions);
    if let Js::Object(fields) = &mut data {
        for c in &CRITERIA {
            let direction = if c.higher { "higher" } else { "lower" };
            fields.push((c.direction.to_owned(), Js::String(direction.to_owned())));
        }
    }
    data
}

const SCORE_HINT: Words = Words::new("1 to 5", "1 a 5");

/// A desirability score: from 1 to 5.
fn score_1_to_5(x: f64, _: &Js) -> bool {
    (1.0..=5.0).contains(&x)
}

/// An impact or an effort: from 1 to 10.
fn score_1_to_10(x: f64, _: &Js) -> bool {
    (1.0..=10.0).contains(&x)
}

// ---------------------------------------------------------------------------------------------
// Impact against effort
// ---------------------------------------------------------------------------------------------

/// Where impact and effort, each scored 1 to 10, count as high: above 5.5, the middle of the scale.
pub const IMPACT_EFFORT_CUT: f64 = 5.5;

/// The quadrants' codes in words.
pub const QUADRANTS: &[(f64, Words)] = &[
    (1.0, Words::new("Quick win", "Victoria rápida")),
    (2.0, Words::new("Major project", "Proyecto mayor")),
    (3.0, Words::new("Fill-in", "Relleno")),
    (4.0, Words::new("Thankless task", "Tarea ingrata")),
];

/// An idea's quadrant: 1 quick win (high impact, low effort), 2 major project (high impact, high
/// effort), 3 fill-in (low impact, low effort), 4 thankless task (low impact, high effort). A score
/// is high when above 5.5, so 5.5 itself is low; a score blank or outside 1 to 10 gives none.
pub fn quadrant(row: &Js, _: &Js) -> Option<f64> {
    let in_scale = |x: &f64| (1.0..=10.0).contains(x);
    let impact = num(row, "impact").filter(in_scale)? > IMPACT_EFFORT_CUT;
    let effort = num(row, "effort").filter(in_scale)? > IMPACT_EFFORT_CUT;
    Some(match (impact, effort) {
        (true, false) => 1.0,
        (true, true) => 2.0,
        (false, false) => 3.0,
        (false, true) => 4.0,
    })
}

// ---------------------------------------------------------------------------------------------
// Kano model
// ---------------------------------------------------------------------------------------------

/// The answers to "How would you feel if the product had this feature?" (functional) and "…if it
/// did not?" (dysfunctional).
const KANO_ANSWERS: &[(&str, Words)] = &[
    ("like", Words::new("I would like it", "Me gustaría")),
    ("expect", Words::new("I expect it", "Lo doy por hecho")),
    ("neutral", Words::new("I don't mind", "Me da igual")),
    ("live-with", Words::new("I can live with it", "Puedo tolerarlo")),
    ("dislike", Words::new("I would dislike it", "Me disgustaría")),
];

/// The Kano categories' codes, as the computed columns give them.
pub const ATTRACTIVE: f64 = 1.0;
pub const ONE_DIMENSIONAL: f64 = 2.0;
pub const MUST_BE: f64 = 3.0;
pub const INDIFFERENT: f64 = 4.0;
pub const REVERSE: f64 = 5.0;
pub const QUESTIONABLE: f64 = 6.0;

fn kano_index(answer: &str) -> Option<usize> {
    ["like", "expect", "neutral", "live-with", "dislike"].iter().position(|a| *a == answer)
}

/// The category of one pair of answers, by the usual Kano logic, read row by row from the answer to
/// the functional question and column by column from the answer to the dysfunctional one:
///
/// - Liking the feature and disliking its absence: one-dimensional (more is better).
/// - Liking it, and being anything short of displeased without it: attractive (a delighter).
/// - Disliking its absence while only expecting, not minding or tolerating its presence: must-be.
/// - Liking or disliking it both ways (like/like, dislike/dislike): questionable, an answer that
///   contradicts itself.
/// - Disliking it, or being less pleased with it than without it: reverse (people want it absent).
/// - Anything in the middle (expect, don't mind or tolerate both ways): indifferent.
///
/// Written in our own words from the model as Kano and his colleagues published it (1984).
pub fn kano_category(functional: &str, dysfunctional: &str) -> Option<f64> {
    const A: f64 = ATTRACTIVE;
    const O: f64 = ONE_DIMENSIONAL;
    const M: f64 = MUST_BE;
    const I: f64 = INDIFFERENT;
    const R: f64 = REVERSE;
    const Q: f64 = QUESTIONABLE;
    // Rows: functional like, expect, neutral, live with, dislike; columns: dysfunctional likewise.
    const GRID: [[f64; 5]; 5] = [[Q, A, A, A, O], [R, I, I, I, M], [R, I, I, I, M], [R, I, I, I, M], [R, R, R, R, Q]];
    Some(GRID[kano_index(functional)?][kano_index(dysfunctional)?])
}

fn row_category(row: &Js) -> Option<f64> {
    kano_category(txt(row, "functional"), txt(row, "dysfunctional"))
}

/// Whether a survey answer is about a feature: the names match, ignoring case and outer spaces.
fn same_feature(a: &str, b: &str) -> bool {
    let a = a.trim();
    !a.is_empty() && a.to_lowercase() == b.trim().to_lowercase()
}

/// How many survey answers about a feature fall in each category, or `None` when none does.
pub fn kano_counts(feature: &str, data: &Js) -> Option<[f64; 6]> {
    let mut counts = [0.0; 6];
    for answer in rows(data, "responses") {
        if same_feature(txt(answer, "feature"), feature)
            && let Some(category) = row_category(answer)
        {
            counts[category as usize - 1] += 1.0;
        }
    }
    (counts.iter().sum::<f64>() > 0.0).then_some(counts)
}

/// A feature's category: from its own pair of answers, or, when those are not both given, the
/// category most of its survey answers fall in, ties going to must-be, then one-dimensional,
/// attractive, indifferent, reverse and questionable (the order in which they matter most to fix).
fn feature_category(row: &Js, data: &Js) -> Option<f64> {
    if let Some(category) = row_category(row) {
        return Some(category);
    }
    let counts = kano_counts(txt(row, "feature"), data)?;
    let order = [MUST_BE, ONE_DIMENSIONAL, ATTRACTIVE, INDIFFERENT, REVERSE, QUESTIONABLE];
    let most = counts.iter().copied().fold(0.0, f64::max);
    order.into_iter().find(|code| counts[*code as usize - 1] == most)
}

fn answer_category(row: &Js, _: &Js) -> Option<f64> {
    row_category(row)
}

fn kano_count<const C: usize>(row: &Js, data: &Js) -> Option<f64> {
    Some(kano_counts(txt(row, "feature"), data)?[C])
}

/// The better coefficient, (A + O)/(A + O + M + I): how much satisfaction the feature can add,
/// 0 to 1. Reverse and questionable answers are left out.
pub fn kano_better(row: &Js, data: &Js) -> Option<f64> {
    let [a, o, m, i, _, _] = kano_counts(txt(row, "feature"), data)?;
    let total = a + o + m + i;
    (total > 0.0).then(|| (a + o) / total)
}

/// The worse coefficient, −(O + M)/(A + O + M + I): how much satisfaction its absence takes away,
/// 0 to −1.
pub fn kano_worse(row: &Js, data: &Js) -> Option<f64> {
    let [a, o, m, i, _, _] = kano_counts(txt(row, "feature"), data)?;
    let total = a + o + m + i;
    (total > 0.0).then(|| -(o + m) / total)
}

const KANO_CODES: Words = Words::new(
    "Attractive, one-dimensional, must-be, indifferent, reverse or questionable (answers that contradict each other).",
    "Atractiva, unidimensional, obligatoria, indiferente, inversa o dudosa (respuestas que se contradicen).",
);

/// The Kano categories' codes in words.
pub const KANO_CATEGORIES: &[(f64, Words)] = &[
    (ATTRACTIVE, Words::new("Attractive", "Atractiva")),
    (ONE_DIMENSIONAL, Words::new("One-dimensional (performance)", "Unidimensional (de desempeño)")),
    (MUST_BE, Words::new("Must-be", "Obligatoria")),
    (INDIFFERENT, Words::new("Indifferent", "Indiferente")),
    (REVERSE, Words::new("Reverse", "Inversa")),
    (QUESTIONABLE, Words::new("Questionable", "Dudosa")),
];

// ---------------------------------------------------------------------------------------------
// House of quality
// ---------------------------------------------------------------------------------------------

pub const REQUIREMENT_NAMES: [&str; 8] = ["req1", "req2", "req3", "req4", "req5", "req6", "req7", "req8"];
const RELATION_COLUMNS: [&str; 8] = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"];

const RELATIONS: &[(&str, Words)] = &[
    ("0", Words::new("0 none", "0 ninguna")),
    ("1", Words::new("1 weak", "1 débil")),
    ("3", Words::new("3 medium", "3 media")),
    ("9", Words::new("9 strong", "9 fuerte")),
];

const REQUIREMENT_DIRECTIONS: &[(&str, Words)] = &[
    ("up", Words::new("More is better", "Más es mejor")),
    ("down", Words::new("Less is better", "Menos es mejor")),
    ("target", Words::new("Hit the target", "Llegar al objetivo")),
];

/// A relationship cell: 0, 1, 3 or 9, blank counting as 0.
fn relation(row: &Js, k: usize) -> f64 {
    txt(row, RELATION_COLUMNS[k]).parse().unwrap_or(0.0)
}

/// Whether requirement `k` (0 to 7) is in use: named, or related to some need.
pub fn requirement_used(data: &Js, k: usize) -> bool {
    !txt(data, REQUIREMENT_NAMES[k]).trim().is_empty() || rows(data, "needs").iter().any(|row| relation(row, k) > 0.0)
}

/// Requirement `k`'s absolute importance, Σ importance × relationship over the needs; a need with
/// no importance, or one below 0, adds nothing.
pub fn absolute_importance(data: &Js, k: usize) -> f64 {
    rows(data, "needs").iter().map(|row| num(row, "importance").filter(|w| *w > 0.0).unwrap_or(0.0) * relation(row, k)).sum()
}

fn absolute<const K: usize>(data: &Js, _: &Js) -> Option<f64> {
    requirement_used(data, K).then(|| absolute_importance(data, K))
}

/// Requirement `K`'s share of all the requirements' absolute importance, in percent.
fn relative<const K: usize>(data: &Js, _: &Js) -> Option<f64> {
    let total: f64 = (0..8).map(|k| absolute_importance(data, k)).sum();
    (requirement_used(data, K) && total > 0.0).then(|| 100.0 * absolute_importance(data, K) / total)
}

macro_rules! hoq_totals {
    ($($k:literal => $n:literal),*) => {
        &[
            $((Words::new(concat!("Requirement ", $n, ": absolute importance"), concat!("Requisito ", $n, ": importancia absoluta")), absolute::<$k> as Compute),)*
            $((Words::new(concat!("Requirement ", $n, ": relative importance, %"), concat!("Requisito ", $n, ": importancia relativa, %")), relative::<$k> as Compute),)*
        ]
    };
}

const HOQ_TOTALS: &[(Words, Compute)] = hoq_totals!(0 => "1", 1 => "2", 2 => "3", 3 => "4", 4 => "5", 5 => "6", 6 => "7", 7 => "8");

macro_rules! requirement_fields {
    ($($n:literal),*) => {
        &[$(
            field(concat!("req", $n), concat!("Requirement ", $n), concat!("Requisito ", $n), FieldKind::Text),
            field(concat!("dir", $n), concat!("Requirement ", $n, ": direction"), concat!("Requisito ", $n, ": dirección"), FieldKind::Choice(REQUIREMENT_DIRECTIONS)),
            field(concat!("target", $n), concat!("Requirement ", $n, ": target and unit"), concat!("Requisito ", $n, ": objetivo y unidad"), FieldKind::Text),
        )*]
    };
}

const REQUIREMENT_FIELDS: &[FieldDef] = requirement_fields!("1", "2", "3", "4", "5", "6", "7", "8");

macro_rules! relation_columns {
    ($($n:literal),*) => {
        [$(field(concat!("r", $n), concat!("Requirement ", $n), concat!("Requisito ", $n), FieldKind::Choice(RELATIONS)),)*]
    };
}

const RELATION_FIELDS: [FieldDef; 8] = relation_columns!("1", "2", "3", "4", "5", "6", "7", "8");

const NEED_COLUMNS: [FieldDef; 13] = [
    field("need", "Customer need", "Necesidad del cliente", FieldKind::Text),
    hinted("importance", "Importance", "Importancia", FieldKind::Number, Words::new("1 (low) to 5 (high)", "1 (baja) a 5 (alta)")),
    RELATION_FIELDS[0],
    RELATION_FIELDS[1],
    RELATION_FIELDS[2],
    RELATION_FIELDS[3],
    RELATION_FIELDS[4],
    RELATION_FIELDS[5],
    RELATION_FIELDS[6],
    RELATION_FIELDS[7],
    hinted(
        "ours",
        "Our rating",
        "Nuestra calificación",
        FieldKind::Number,
        Words::new("How customers rate us, 1 to 5", "Cómo nos califican los clientes, 1 a 5"),
    ),
    field("ratingA", "Competitor A's rating", "Calificación del competidor A", FieldKind::Number),
    field("ratingB", "Competitor B's rating", "Calificación del competidor B", FieldKind::Number),
];

// ---------------------------------------------------------------------------------------------
// SWOT
// ---------------------------------------------------------------------------------------------

const STRATEGY_PAIRS: &[(&str, Words)] = &[
    ("so", Words::new("SO: use a strength to seize an opportunity", "FO: usar una fortaleza para aprovechar una oportunidad")),
    ("wo", Words::new("WO: overcome a weakness by seizing an opportunity", "DO: superar una debilidad aprovechando una oportunidad")),
    ("st", Words::new("ST: use a strength to meet a threat", "FA: usar una fortaleza para enfrentar una amenaza")),
    ("wt", Words::new("WT: shrink a weakness to avoid a threat", "DA: reducir una debilidad para evitar una amenaza")),
];

const SWOT_COLUMNS: &[FieldDef] =
    &[field("item", "Item", "Elemento", FieldKind::Text), field("notes", "Evidence or notes", "Evidencia o notas", FieldKind::Text)];

const fn swot_list(key: &'static str, en: &'static str, es: &'static str) -> Section {
    Section::Table(TableDef { key, label: Words::new(en, es), columns: SWOT_COLUMNS, start_rows: 3, totals: &[] })
}

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "pugh",
        name: Words::new("Pugh matrix", "Matriz de Pugh"),
        family: Family::Decisions,
        purpose: Words::new(
            "Compares up to six concepts with a datum, the current design or the favorite, criterion by criterion: better, the same or worse, so the team sees each concept's strengths and can combine the best of them.",
            "Compara hasta seis conceptos con una referencia, el diseño actual o el favorito, criterio por criterio: mejor, igual o peor, para que el equipo vea los puntos fuertes de cada concepto y combine lo mejor de ellos.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("The concepts", "Los conceptos")),
                fields: &[
                    hinted(
                        "datum",
                        "Datum (reference concept)",
                        "Referencia (concepto base)",
                        FieldKind::Text,
                        Words::new(
                            "Usually the current design or the favorite; every concept is scored against it.",
                            "Por lo general el diseño actual o el favorito; cada concepto se califica contra él.",
                        ),
                    ),
                    field("concept1", "Concept 1", "Concepto 1", FieldKind::Text),
                    field("concept2", "Concept 2", "Concepto 2", FieldKind::Text),
                    field("concept3", "Concept 3", "Concepto 3", FieldKind::Text),
                    field("concept4", "Concept 4", "Concepto 4", FieldKind::Text),
                    field("concept5", "Concept 5", "Concepto 5", FieldKind::Text),
                    field("concept6", "Concept 6", "Concepto 6", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "criteria",
                label: Words::new("Criteria and scores against the datum", "Criterios y calificaciones contra la referencia"),
                columns: &[
                    field("criterion", "Criterion", "Criterio", FieldKind::Text),
                    hinted(
                        "weight",
                        "Weight",
                        "Peso",
                        FieldKind::Number,
                        Words::new("How much it matters; blank counts as 1.", "Cuánto importa; en blanco cuenta como 1."),
                    ),
                    field("c1", "Concept 1", "Concepto 1", FieldKind::Choice(PUGH_SCORES)),
                    field("c2", "Concept 2", "Concepto 2", FieldKind::Choice(PUGH_SCORES)),
                    field("c3", "Concept 3", "Concepto 3", FieldKind::Choice(PUGH_SCORES)),
                    field("c4", "Concept 4", "Concepto 4", FieldKind::Choice(PUGH_SCORES)),
                    field("c5", "Concept 5", "Concepto 5", FieldKind::Choice(PUGH_SCORES)),
                    field("c6", "Concept 6", "Concepto 6", FieldKind::Choice(PUGH_SCORES)),
                ],
                start_rows: 5,
                totals: PUGH_TOTALS,
            }),
        ],
        seed: None,
        learn: "pugh-matrix",
    },
    ToolDef {
        kind: "desirability",
        name: Words::new("Solution desirability matrix", "Matriz de deseabilidad de soluciones"),
        family: Family::Decisions,
        purpose: Words::new(
            "Scores each candidate solution from 1 to 5 on impact, cost, time to implement, risk and the effort to sustain it, weighs the criteria and ranks the solutions by one desirability from 0 to 100.",
            "Califica cada solución candidata de 1 a 5 en impacto, costo, tiempo para implantarla, riesgo y esfuerzo para sostenerla, pondera los criterios y ordena las soluciones por una conveniencia de 0 a 100.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("The criteria's weights and directions", "Pesos y direcciones de los criterios")),
                fields: &[
                    hinted(
                        "impactWeight",
                        "Impact: weight",
                        "Impacto: peso",
                        FieldKind::Number,
                        Words::new("Blank counts as 1; 0 leaves the criterion out.", "En blanco cuenta como 1; 0 deja fuera el criterio."),
                    ),
                    field("impactDirection", "Impact: direction", "Impacto: dirección", FieldKind::Choice(DIRECTIONS)),
                    field("costWeight", "Cost: weight", "Costo: peso", FieldKind::Number),
                    field("costDirection", "Cost: direction", "Costo: dirección", FieldKind::Choice(DIRECTIONS)),
                    field("timeWeight", "Time to implement: weight", "Tiempo para implantar: peso", FieldKind::Number),
                    field(
                        "timeDirection",
                        "Time to implement: direction",
                        "Tiempo para implantar: dirección",
                        FieldKind::Choice(DIRECTIONS),
                    ),
                    field("riskWeight", "Risk: weight", "Riesgo: peso", FieldKind::Number),
                    field("riskDirection", "Risk: direction", "Riesgo: dirección", FieldKind::Choice(DIRECTIONS)),
                    field("sustainWeight", "Effort to sustain: weight", "Esfuerzo para sostener: peso", FieldKind::Number),
                    field(
                        "sustainDirection",
                        "Effort to sustain: direction",
                        "Esfuerzo para sostener: dirección",
                        FieldKind::Choice(DIRECTIONS),
                    ),
                    hinted(
                        "extra1Name",
                        "Criterion 6: name",
                        "Criterio 6: nombre",
                        FieldKind::Text,
                        Words::new(
                            "Up to three criteria of your own; each counts once it is named.",
                            "Hasta tres criterios propios; cada uno cuenta en cuanto tiene nombre.",
                        ),
                    ),
                    field("extra1Weight", "Criterion 6: weight", "Criterio 6: peso", FieldKind::Number),
                    field("extra1Direction", "Criterion 6: direction", "Criterio 6: dirección", FieldKind::Choice(DIRECTIONS)),
                    field("extra2Name", "Criterion 7: name", "Criterio 7: nombre", FieldKind::Text),
                    field("extra2Weight", "Criterion 7: weight", "Criterio 7: peso", FieldKind::Number),
                    field("extra2Direction", "Criterion 7: direction", "Criterio 7: dirección", FieldKind::Choice(DIRECTIONS)),
                    field("extra3Name", "Criterion 8: name", "Criterio 8: nombre", FieldKind::Text),
                    field("extra3Weight", "Criterion 8: weight", "Criterio 8: peso", FieldKind::Number),
                    field("extra3Direction", "Criterion 8: direction", "Criterio 8: dirección", FieldKind::Choice(DIRECTIONS)),
                ],
            },
            Section::Table(TableDef {
                key: "solutions",
                label: Words::new("Solutions and their scores", "Soluciones y sus calificaciones"),
                columns: &[
                    field("solution", "Solution", "Solución", FieldKind::Text),
                    hinted("impact", "Impact", "Impacto", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("cost", "Cost", "Costo", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("time", "Time to implement", "Tiempo para implantar", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("risk", "Risk", "Riesgo", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("sustain", "Effort to sustain", "Esfuerzo para sostener", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("extra1", "Criterion 6", "Criterio 6", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("extra2", "Criterion 7", "Criterio 7", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted("extra3", "Criterion 8", "Criterio 8", FieldKind::Number, SCORE_HINT).checked(score_1_to_5),
                    hinted(
                        "desirability",
                        "Weighted desirability",
                        "Conveniencia ponderada",
                        FieldKind::Computed(desirability),
                        Words::new(
                            "0 to 100: each score as a share of the way from the worst end of the scale to the best, averaged with the weights.",
                            "0 a 100: cada calificación como la parte del camino del peor extremo de la escala al mejor, promediada con los pesos.",
                        ),
                    ),
                    field("rank", "Rank", "Lugar", FieldKind::Computed(desirability_rank)),
                ],
                start_rows: 3,
                totals: &[],
            }),
        ],
        seed: Some(desirability_seed),
        learn: "solution-desirability-matrix",
    },
    ToolDef {
        kind: "impact-effort",
        name: Words::new("Impact vs. effort", "Impacto contra esfuerzo"),
        family: Family::Decisions,
        purpose: Words::new(
            "Places each idea by its impact and the effort it takes, each scored 1 to 10, so the team starts with the quick wins and plans the major projects.",
            "Ubica cada idea por su impacto y el esfuerzo que requiere, cada uno calificado de 1 a 10, para que el equipo empiece por las victorias rápidas y planee los proyectos mayores.",
        ),
        sections: &[Section::Table(TableDef {
            key: "ideas",
            label: Words::new("Ideas", "Ideas"),
            columns: &[
                field("idea", "Idea", "Idea", FieldKind::Text),
                hinted("impact", "Impact", "Impacto", FieldKind::Number, Words::new("1 (little) to 10 (a lot)", "1 (poco) a 10 (mucho)"))
                    .checked(score_1_to_10),
                hinted("effort", "Effort", "Esfuerzo", FieldKind::Number, Words::new("1 (little) to 10 (a lot)", "1 (poco) a 10 (mucho)"))
                    .checked(score_1_to_10),
                hinted(
                    "quadrant",
                    "Quadrant",
                    "Cuadrante",
                    FieldKind::Computed(quadrant),
                    Words::new(
                        "Quick win (high impact, low effort), major project (both high), fill-in (both low) or thankless task (low impact, high effort). A score above 5.5 counts as high, 5.5 or less as low.",
                        "Victoria rápida (impacto alto, esfuerzo bajo), proyecto mayor (ambos altos), relleno (ambos bajos) o tarea ingrata (impacto bajo, esfuerzo alto). Una calificación mayor que 5.5 cuenta como alta; 5.5 o menos, como baja.",
                    ),
                )
                .coded(QUADRANTS),
                field("owner", "Owner", "Responsable", FieldKind::Text),
            ],
            start_rows: 5,
            totals: &[],
        })],
        seed: None,
        learn: "impact-effort-matrix",
    },
    ToolDef {
        kind: "kano",
        name: Words::new("Kano model", "Modelo de Kano"),
        family: Family::Decisions,
        purpose: Words::new(
            "Sorts features by how customers feel with and without them: must-be, one-dimensional, attractive, indifferent or reverse, so the team secures the basics before adding delights.",
            "Clasifica las características por cómo se sienten los clientes con y sin ellas: obligatorias, unidimensionales, atractivas, indiferentes o inversas, para que el equipo asegure lo básico antes de añadir lo que encanta.",
        ),
        sections: &[
            Section::Table(TableDef {
                key: "features",
                label: Words::new("Features", "Características"),
                columns: &[
                    field("feature", "Feature", "Característica", FieldKind::Text),
                    hinted(
                        "functional",
                        "If it has the feature",
                        "Si tiene la característica",
                        FieldKind::Choice(KANO_ANSWERS),
                        Words::new(
                            "How would the customer feel if the product had it?",
                            "¿Cómo se sentiría el cliente si el producto la tuviera?",
                        ),
                    ),
                    hinted(
                        "dysfunctional",
                        "If it lacks the feature",
                        "Si no tiene la característica",
                        FieldKind::Choice(KANO_ANSWERS),
                        Words::new("How would the customer feel if it did not?", "¿Y cómo se sentiría si no la tuviera?"),
                    ),
                    hinted("category", "Category", "Categoría", FieldKind::Computed(feature_category), KANO_CODES).coded(KANO_CATEGORIES),
                    field("attractive", "Survey: attractive", "Encuesta: atractiva", FieldKind::Computed(kano_count::<0>)),
                    field("oneDimensional", "Survey: one-dimensional", "Encuesta: unidimensional", FieldKind::Computed(kano_count::<1>)),
                    field("mustBe", "Survey: must-be", "Encuesta: obligatoria", FieldKind::Computed(kano_count::<2>)),
                    field("indifferent", "Survey: indifferent", "Encuesta: indiferente", FieldKind::Computed(kano_count::<3>)),
                    field("reverse", "Survey: reverse", "Encuesta: inversa", FieldKind::Computed(kano_count::<4>)),
                    field("questionable", "Survey: questionable", "Encuesta: dudosa", FieldKind::Computed(kano_count::<5>)),
                    hinted(
                        "better",
                        "Better coefficient",
                        "Coeficiente de satisfacción",
                        FieldKind::Computed(kano_better),
                        Words::new(
                            "(A + O)/(A + O + M + I), 0 to 1: how much having it can please.",
                            "(A + O)/(A + O + M + I), 0 a 1: cuánto puede agradar tenerla.",
                        ),
                    ),
                    hinted(
                        "worse",
                        "Worse coefficient",
                        "Coeficiente de insatisfacción",
                        FieldKind::Computed(kano_worse),
                        Words::new(
                            "−(O + M)/(A + O + M + I), 0 to −1: how much lacking it can displease.",
                            "−(O + M)/(A + O + M + I), 0 a −1: cuánto puede desagradar no tenerla.",
                        ),
                    ),
                ],
                start_rows: 5,
                totals: &[],
            }),
            Section::Table(TableDef {
                key: "responses",
                label: Words::new("Survey answers (optional)", "Respuestas de la encuesta (opcional)"),
                columns: &[
                    field("respondent", "Respondent", "Encuestado", FieldKind::Text),
                    hinted(
                        "feature",
                        "Feature",
                        "Característica",
                        FieldKind::Text,
                        Words::new("Its name as in the features above.", "Su nombre como en las características de arriba."),
                    ),
                    field("functional", "If it has the feature", "Si tiene la característica", FieldKind::Choice(KANO_ANSWERS)),
                    field("dysfunctional", "If it lacks the feature", "Si no tiene la característica", FieldKind::Choice(KANO_ANSWERS)),
                    hinted("category", "Category", "Categoría", FieldKind::Computed(answer_category), KANO_CODES).coded(KANO_CATEGORIES),
                ],
                start_rows: 0,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "kano-model",
    },
    ToolDef {
        kind: "house-of-quality",
        name: Words::new("House of quality", "Casa de la calidad"),
        family: Family::Decisions,
        purpose: Words::new(
            "Turns what customers need into up to eight design requirements, rates how strongly each requirement serves each need, and ranks the requirements by the importance they carry.",
            "Convierte lo que los clientes necesitan en hasta ocho requisitos de diseño, califica qué tanto sirve cada requisito a cada necesidad y ordena los requisitos por la importancia que llevan.",
        ),
        sections: &[
            Section::Fields { heading: Some(Words::new("Design requirements", "Requisitos de diseño")), fields: REQUIREMENT_FIELDS },
            Section::Fields {
                heading: Some(Words::new("Competitors (optional)", "Competidores (opcional)")),
                fields: &[
                    field("competitorA", "Competitor A", "Competidor A", FieldKind::Text),
                    field("competitorB", "Competitor B", "Competidor B", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "needs",
                label: Words::new(
                    "Customer needs and their relationships to the requirements",
                    "Necesidades del cliente y su relación con los requisitos",
                ),
                columns: &NEED_COLUMNS,
                start_rows: 5,
                totals: HOQ_TOTALS,
            }),
        ],
        seed: None,
        learn: "house-of-quality",
    },
    ToolDef {
        kind: "swot",
        name: Words::new("SWOT analysis", "Análisis FODA"),
        family: Family::Decisions,
        purpose: Words::new(
            "Lists the strengths and weaknesses inside the organization and the opportunities and threats outside it, then pairs them into strategies.",
            "Enumera las fortalezas y debilidades dentro de la organización y las oportunidades y amenazas fuera de ella, y luego las combina en estrategias.",
        ),
        sections: &[
            Section::Fields { heading: None, fields: &[field("subject", "What is assessed", "Qué se evalúa", FieldKind::Text)] },
            swot_list("strengths", "Strengths (inside, helpful)", "Fortalezas (internas, a favor)"),
            swot_list("weaknesses", "Weaknesses (inside, harmful)", "Debilidades (internas, en contra)"),
            swot_list("opportunities", "Opportunities (outside, helpful)", "Oportunidades (externas, a favor)"),
            swot_list("threats", "Threats (outside, harmful)", "Amenazas (externas, en contra)"),
            Section::Table(TableDef {
                key: "strategies",
                label: Words::new("Strategies", "Estrategias"),
                columns: &[
                    field("pair", "Pairs", "Combina", FieldKind::Choice(STRATEGY_PAIRS)),
                    field("strategy", "Strategy", "Estrategia", FieldKind::Text),
                    hinted(
                        "uses",
                        "Builds on",
                        "Se apoya en",
                        FieldKind::Text,
                        Words::new("The items it pairs, as S1 and O2.", "Los elementos que combina, como F1 y O2."),
                    ),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                ],
                start_rows: 2,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "swot-analysis",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    fn totals(def: &ToolDef) -> &'static [(Words, Compute)] {
        def.sections
            .iter()
            .find_map(|section| match section {
                Section::Table(table) if !table.totals.is_empty() => Some(table.totals),
                _ => None,
            })
            .unwrap()
    }

    fn total(kind: &str, label: &str, data: &Js) -> Option<f64> {
        let def = super::super::tool(kind).unwrap();
        let (_, f) = totals(def).iter().find(|(words, _)| words.en == label).unwrap_or_else(|| panic!("{label}"));
        f(data, data)
    }

    #[test]
    fn pugh_totals_count_add_and_weigh() {
        // Concept 1 scores +, +, −, S on weights 3, blank (1), 2, 5:
        //   pluses 2, minuses 1, sum 1 + 1 − 1 + 0 = 1, weighted 3·1 + 1·1 + 2·(−1) + 5·0 = 2.
        // Concept 2 scores −, S, −, + on the same weights:
        //   pluses 1, minuses 2, sum −1, weighted −3 + 0 − 2 + 5 = 0.
        // Concept 3 is named but unscored: zeros. Concept 4 is neither: blank.
        let data = js(r#"{"concept1":"Clamp","concept2":"Magnet","concept3":"Pin","criteria":[
            {"criterion":"Cost","weight":3,"c1":"1","c2":"-1"},
            {"criterion":"Speed","weight":null,"c1":"1","c2":"0"},
            {"criterion":"Safety","weight":2,"c1":"-1","c2":"-1"},
            {"criterion":"Life","weight":5,"c1":"0","c2":"1"}]}"#);
        assert_eq!(total("pugh", "Concept 1: number of +", &data), Some(2.0));
        assert_eq!(total("pugh", "Concept 1: number of −", &data), Some(1.0));
        assert_eq!(total("pugh", "Concept 1: sum", &data), Some(1.0));
        assert_eq!(total("pugh", "Concept 1: weighted sum", &data), Some(2.0));
        assert_eq!(total("pugh", "Concept 2: number of +", &data), Some(1.0));
        assert_eq!(total("pugh", "Concept 2: number of −", &data), Some(2.0));
        assert_eq!(total("pugh", "Concept 2: sum", &data), Some(-1.0));
        assert_eq!(total("pugh", "Concept 2: weighted sum", &data), Some(0.0));
        assert_eq!(total("pugh", "Concept 3: sum", &data), Some(0.0));
        assert_eq!(total("pugh", "Concept 3: weighted sum", &data), Some(0.0));
        assert_eq!(total("pugh", "Concept 4: sum", &data), None);
        assert_eq!(total("pugh", "Concept 6: number of +", &data), None);
        assert_eq!(PUGH_TOTALS.len(), 24);
    }

    #[test]
    fn desirability_averages_with_weights_and_directions() {
        // Impact weight 3 (higher is better), cost weight 2 (lower is better), time weight 0 (left
        // out), the rest unscored.
        // A: impact 5 → (5 − 1)/4 = 1, cost 4 → (5 − 4)/4 = 0.25: 100·(3·1 + 2·0.25)/5 = 70.
        // B: impact 3 → 0.5, cost 1 → 1: 100·(3·0.5 + 2·1)/5 = 70 too.
        // C: impact 1 → 0, cost 5 → 0, time 1 (weight 0, ignored): 0.
        // D: cost 2 → 0.75, impact 7 (outside 1 to 5, ignored): 100·(2·0.75)/2 = 75.
        // E: nothing scored, no value. Ranks: D 1, A and B share 2, C 4.
        let data = js(r#"{"impactWeight":3,"impactDirection":"higher","costWeight":2,"costDirection":"lower","timeWeight":0,
            "solutions":[{"solution":"A","impact":5,"cost":4},{"solution":"B","impact":3,"cost":1},
                         {"solution":"C","impact":1,"cost":5,"time":1},{"solution":"D","impact":7,"cost":2},{"solution":"E"}]}"#);
        let solutions = rows(&data, "solutions");
        let d: Vec<Option<f64>> = solutions.iter().map(|row| desirability(row, &data)).collect();
        assert_eq!(d, [Some(70.0), Some(70.0), Some(0.0), Some(75.0), None]);
        let ranks: Vec<Option<f64>> = solutions.iter().map(|row| desirability_rank(row, &data)).collect();
        assert_eq!(ranks, [Some(2.0), Some(2.0), Some(4.0), Some(1.0), None]);
        // With no direction chosen, cost keeps its usual one (lower is better), and a blank weight
        // counts as 1: impact 4 → 0.75, cost 2 → 0.75, risk 5 (lower is better) → 0:
        // 100·(0.75 + 0.75 + 0)/3 = 50.
        let plain = js(r#"{"solutions":[{"impact":4,"cost":2,"risk":5}]}"#);
        assert_eq!(desirability(&rows(&plain, "solutions")[0], &plain), Some(50.0));
        // A criterion of one's own counts once named: higher is better by default, score 2 → 0.25,
        // with impact 5 → 1: 100·(1 + 0.25)/2 = 62.5; unnamed, only impact counts: 100.
        let named = js(r#"{"extra1Name":"Ergonomics","solutions":[{"impact":5,"extra1":2}]}"#);
        assert_eq!(desirability(&rows(&named, "solutions")[0], &named), Some(62.5));
        let unnamed = js(r#"{"solutions":[{"impact":5,"extra1":2}]}"#);
        assert_eq!(desirability(&rows(&unnamed, "solutions")[0], &unnamed), Some(100.0));
    }

    #[test]
    fn desirability_takes_the_pugh_concepts_as_its_solutions() {
        let workspace = js(r#"{"tools":[{"kind":"pugh","data":{"concept1":"Clamp","concept2":" ","concept3":"Pin"}}]}"#);
        let seed = desirability_seed(&workspace);
        let names: Vec<&str> = rows(&seed, "solutions").iter().map(|row| txt(row, "solution")).collect();
        assert_eq!(names, ["Clamp", "Pin"]);
        assert_eq!(txt(&seed, "costDirection"), "lower");
        assert_eq!(txt(&seed, "impactDirection"), "higher");
        assert_eq!(rows(&desirability_seed(&js(r#"{"tools":[]}"#)), "solutions").len(), 3);
    }

    #[test]
    fn the_desirability_matrix_has_the_menu_s_and_the_article_s_spanish_name() {
        assert_eq!(crate::workspace::tool("desirability").unwrap().name.es, "Matriz de deseabilidad de soluciones");
    }

    #[test]
    fn coded_columns_name_their_codes_in_both_languages() {
        let column = |kind: &str, table: &str, key: &str| -> FieldDef {
            crate::workspace::tool(kind)
                .unwrap()
                .sections
                .iter()
                .find_map(|section| match section {
                    Section::Table(def) if def.key == table => def.columns.iter().find(|c| c.key == key).copied(),
                    _ => None,
                })
                .unwrap()
        };
        let quadrant = column("impact-effort", "ideas", "quadrant");
        assert_eq!(quadrant.code_text(1.0, "en"), Some("Quick win"));
        assert_eq!(quadrant.code_text(4.0, "es"), Some("Tarea ingrata"));
        assert_eq!(quadrant.code_text(5.0, "en"), None);
        for (table, key) in [("features", "category"), ("responses", "category")] {
            let category = column("kano", table, key);
            let names: Vec<_> = (1..=6).map(|code| category.code_text(f64::from(code), "en").unwrap()).collect();
            assert_eq!(names, ["Attractive", "One-dimensional (performance)", "Must-be", "Indifferent", "Reverse", "Questionable"]);
            assert_eq!(category.code_text(MUST_BE, "es"), Some("Obligatoria"));
        }
        // Scores outside their scales are flagged.
        let data = js(r#"{"ideas":[{"impact":0,"effort":5},{"impact":11,"effort":2},{"impact":7,"effort":3}]}"#);
        let flagged = crate::workspace::invalid_entries(crate::workspace::tool("impact-effort").unwrap(), &data);
        assert_eq!(flagged.iter().map(|e| e.table.unwrap().1).collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn quadrants_cut_at_five_and_a_half() {
        let q = |impact: &str, effort: &str| quadrant(&js(&format!(r#"{{"impact":{impact},"effort":{effort}}}"#)), &Js::Null);
        // High impact is above 5.5, so 5.5 is low and 5.6 high; the same for effort.
        assert_eq!(q("8", "2"), Some(1.0), "quick win");
        assert_eq!(q("5.6", "5.5"), Some(1.0), "quick win at the edges");
        assert_eq!(q("8", "9"), Some(2.0), "major project");
        assert_eq!(q("6", "5.6"), Some(2.0));
        assert_eq!(q("2", "3"), Some(3.0), "fill-in");
        assert_eq!(q("5.5", "5.5"), Some(3.0), "5.5 is low on both");
        assert_eq!(q("5.5", "5.6"), Some(4.0), "thankless task");
        assert_eq!(q("1", "10"), Some(4.0));
        assert_eq!(q("0", "5"), None, "below the scale");
        assert_eq!(q("7", "11"), None, "above the scale");
        assert_eq!(q("null", "5"), None);
    }

    #[test]
    fn the_kano_grid_cell_by_cell() {
        let answers = ["like", "expect", "neutral", "live-with", "dislike"];
        // Rows: the functional answer; columns: the dysfunctional one.
        let expected = [
            ["Q", "A", "A", "A", "O"],
            ["R", "I", "I", "I", "M"],
            ["R", "I", "I", "I", "M"],
            ["R", "I", "I", "I", "M"],
            ["R", "R", "R", "R", "Q"],
        ];
        let code = |letter: &str| match letter {
            "A" => ATTRACTIVE,
            "O" => ONE_DIMENSIONAL,
            "M" => MUST_BE,
            "I" => INDIFFERENT,
            "R" => REVERSE,
            _ => QUESTIONABLE,
        };
        for (f, functional) in answers.iter().enumerate() {
            for (d, dysfunctional) in answers.iter().enumerate() {
                assert_eq!(kano_category(functional, dysfunctional), Some(code(expected[f][d])), "{functional}/{dysfunctional}");
            }
        }
        assert_eq!(kano_category("", "dislike"), None);
        assert_eq!(kano_category("like", "maybe"), None);
    }

    #[test]
    fn kano_survey_counts_and_coefficients() {
        // Five answers about "Quiet": like/dislike O, like/neutral A, like/live-with A,
        // expect/dislike M, neutral/neutral I; one about "quiet " (same feature) like/like Q, and one
        // about "Fast". So A 2, O 1, M 1, I 1, R 0, Q 1.
        // Better (2 + 1)/(2 + 1 + 1 + 1) = 0.6; worse −(1 + 1)/5 = −0.4.
        // The feature row has no answers of its own: its category is the most frequent, A (2).
        let data = js(
            r#"{"features":[{"feature":"Quiet"},{"feature":"Fast","functional":"expect","dysfunctional":"dislike"},{"feature":"Cheap"}],
            "responses":[
              {"feature":"Quiet","functional":"like","dysfunctional":"dislike"},
              {"feature":"Quiet","functional":"like","dysfunctional":"neutral"},
              {"feature":"Quiet","functional":"like","dysfunctional":"live-with"},
              {"feature":"Quiet","functional":"expect","dysfunctional":"dislike"},
              {"feature":"Quiet","functional":"neutral","dysfunctional":"neutral"},
              {"feature":"quiet ","functional":"like","dysfunctional":"like"},
              {"feature":"Quiet","functional":"like"},
              {"feature":"Fast","functional":"like","dysfunctional":"dislike"}]}"#,
        );
        let features = rows(&data, "features");
        assert_eq!(kano_counts("Quiet", &data), Some([2.0, 1.0, 1.0, 1.0, 0.0, 1.0]));
        assert_eq!(kano_count::<0>(&features[0], &data), Some(2.0));
        assert_eq!(kano_count::<5>(&features[0], &data), Some(1.0));
        assert_eq!(kano_better(&features[0], &data), Some(0.6));
        assert_eq!(kano_worse(&features[0], &data), Some(-0.4));
        assert_eq!(feature_category(&features[0], &data), Some(ATTRACTIVE));
        // "Fast" has its own answers (expect/dislike, must-be) though its one survey answer says
        // one-dimensional: its own answers win. The coefficients come from the survey alone:
        // better (0 + 1)/1 = 1, worse −(1 + 0)/1 = −1.
        assert_eq!(feature_category(&features[1], &data), Some(MUST_BE));
        assert_eq!(kano_better(&features[1], &data), Some(1.0));
        assert_eq!(kano_worse(&features[1], &data), Some(-1.0));
        // "Cheap" has neither.
        assert_eq!(feature_category(&features[2], &data), None);
        assert_eq!(kano_count::<0>(&features[2], &data), None);
        assert_eq!(kano_better(&features[2], &data), None);
        // A tie between attractive and must-be goes to must-be; answers that are all reverse give no
        // coefficient (nothing in A + O + M + I).
        let tie = js(r#"{"responses":[{"feature":"X","functional":"like","dysfunctional":"neutral"},
            {"feature":"X","functional":"expect","dysfunctional":"dislike"},
            {"feature":"Y","functional":"dislike","dysfunctional":"like"}]}"#);
        assert_eq!(feature_category(&js(r#"{"feature":"X"}"#), &tie), Some(MUST_BE));
        assert_eq!(feature_category(&js(r#"{"feature":"Y"}"#), &tie), Some(REVERSE));
        assert_eq!(kano_better(&js(r#"{"feature":"Y"}"#), &tie), None);
    }

    #[test]
    fn house_of_quality_importance() {
        // Needs (importance): Quiet (5), Cheap (3), Light (blank, adds nothing).
        // Requirement 1 relates 9 to Quiet and 1 to Cheap: 5·9 + 3·1 = 48.
        // Requirement 2 relates 3 to Quiet and 9 to Cheap and Light: 5·3 + 3·9 = 42.
        // Requirement 3 is named but related to nothing: 0. Requirement 4 is not in use: blank.
        // Total 90: relative 48/90 = 53.33…%, 42/90 = 46.66…%, 0%.
        let data = js(r#"{"req1":"Fan speed","req2":"Housing mass","req3":"Color",
            "needs":[{"need":"Quiet","importance":5,"r1":"9","r2":"3"},
                     {"need":"Cheap","importance":3,"r1":"1","r2":"9"},
                     {"need":"Light","importance":null,"r2":"9"}]}"#);
        assert_eq!(total("house-of-quality", "Requirement 1: absolute importance", &data), Some(48.0));
        assert_eq!(total("house-of-quality", "Requirement 2: absolute importance", &data), Some(42.0));
        assert_eq!(total("house-of-quality", "Requirement 3: absolute importance", &data), Some(0.0));
        assert_eq!(total("house-of-quality", "Requirement 4: absolute importance", &data), None);
        let r1 = total("house-of-quality", "Requirement 1: relative importance, %", &data).unwrap();
        let r2 = total("house-of-quality", "Requirement 2: relative importance, %", &data).unwrap();
        assert!((r1 - 160.0 / 3.0).abs() < 1e-12 && (r2 - 140.0 / 3.0).abs() < 1e-12, "{r1} {r2}");
        assert_eq!(total("house-of-quality", "Requirement 3: relative importance, %", &data), Some(0.0));
        assert_eq!(total("house-of-quality", "Requirement 8: relative importance, %", &data), None);
        assert_eq!(HOQ_TOTALS.len(), 16);
        // With nothing related, no share can be taken.
        let none = js(r#"{"req1":"Fan speed","needs":[{"need":"Quiet","importance":5}]}"#);
        assert_eq!(total("house-of-quality", "Requirement 1: relative importance, %", &none), None);
    }
}
