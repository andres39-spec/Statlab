//! Cause-and-effect diagrams as views (`causeEffectView.ts`): the fishbone drawing and a table of
//! every branch's causes.

use super::result_strings as results;
use super::results::CauseEffectResult;
use super::{CellsRow, ResultView, Say, ViewGraph, ViewTable, cells_table, entry, list_separator};
use crate::charts::fishbone::{Branch, FishboneInput, fishbone_drawing};
use crate::i18n::Lang;
use statlab_data::regional::Regional;

pub fn cause_effect_view(result: &CauseEffectResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let separator = list_separator(regional);
    let title = if result.effect.is_empty() { t.t(results::ceTitle) } else { t.v(results::ceTitleFor, &[("effect", &result.effect)]) };
    let total: usize = result.branches.iter().map(|branch| branch.causes.len()).sum();
    let mut explain: Vec<String> = Vec::new();
    if total == 0 {
        explain.push(t.t(results::ceExplainNone));
    } else {
        let mut top = &result.branches[0];
        for branch in &result.branches[1..] {
            if branch.causes.len() > top.causes.len() {
                top = branch;
            }
        }
        let causes = if total == 1 { t.t(results::ceCausesOne) } else { t.v(results::ceCausesMany, &[("n", &total.to_string())]) };
        let branches = if result.branches.len() == 1 {
            t.t(results::ceBranchesOne)
        } else {
            t.v(results::ceBranchesMany, &[("k", &result.branches.len().to_string())])
        };
        let effect = if result.effect.is_empty() { t.t(results::ceTheEffect) } else { result.effect.clone() };
        explain.push(t.v(
            results::ceExplainCount,
            &[
                ("causes", &causes),
                ("effect", &effect),
                ("branches", &branches),
                ("top", &top.label),
                ("count", &top.causes.len().to_string()),
            ],
        ));
        let empty: Vec<&str> =
            result.branches.iter().filter(|branch| branch.causes.is_empty()).map(|branch| branch.label.as_str()).collect();
        if !empty.is_empty() {
            explain.push(t.v(results::ceExplainEmpty, &[("labels", &empty.join(separator))]));
        }
        if result.branches.iter().any(|branch| branch.causes.len() > 12) {
            explain.push(t.t(results::ceExplainCrowded));
        }
        explain.push(t.t(results::ceExplainNext));
    }
    let causes_of = |causes: &[String]| {
        let joined = causes.join(separator);
        if joined.is_empty() { t.t(results::ceNoCauses) } else { joined }
    };
    let list =
        result.branches.iter().map(|branch| format!("{}: {}", branch.label, causes_of(&branch.causes))).collect::<Vec<_>>().join(". ");
    let more = |count: usize| t.v(results::ceMore, &[("count", &count.to_string())]);
    let drawing = fishbone_drawing(&FishboneInput {
        title: title.clone(),
        label: t.v(
            results::ceLabel,
            &[("title", &title), ("k", &result.branches.len().to_string()), ("n", &total.to_string()), ("list", &list)],
        ),
        effect: result.effect.clone(),
        placeholder: t.t(results::ceEffect),
        branches: result.branches.iter().map(|branch| Branch { label: branch.label.clone(), causes: branch.causes.clone() }).collect(),
        more: &more,
    });
    let head = vec![t.t(results::ceBranch), t.t(results::ceCount), t.t(results::ceCauses)];
    let rows: Vec<CellsRow> = result
        .branches
        .iter()
        .map(|branch| CellsRow {
            cells: vec![branch.label.clone(), branch.causes.len().to_string(), causes_of(&branch.causes)],
            values: vec![None, Some(branch.causes.len() as f64), None],
        })
        .collect();
    let table = cells_table(head, &rows, vec![false, true, false]);
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: if result.branches.is_empty() {
            Vec::new()
        } else {
            vec![ViewTable { table, titles: Some(vec![None, Some(t.t(results::ceCountTitle)), None]), caption: None }]
        },
        graphs: vec![ViewGraph { title, drawing, parts: Vec::new(), key: None }],
        explain,
        glossary: vec![
            entry(t.t(results::ceGlossaryEffectTerm), t.t(results::ceGlossaryEffect)),
            entry(t.t(results::ceGlossaryBranchTerm), t.t(results::ceGlossaryBranch)),
        ],
    }
}
