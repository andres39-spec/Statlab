//! Principal components and item analysis (P9) in the app, run in the engine's worker, with
//! numbers worked out by hand and the item analysis Learn article's work instructions survey.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("multivariate principal components: two columns correlated 0.7746 give eigenvalues 1.77460 and 0.225403", principal_components_runs),
    ("multivariate item analysis: the recoded work instructions survey gives alpha 0.8891 and flags Q2", item_runs),
];

fn principal_components_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Speed", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "Wear", "type": "numeric", "values": [2, 4, 5, 4, 5] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Principal components"], "Principal components")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Columns"))?;
    page.pick_options(list, &["C1 Speed"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose 2 to 50 columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(list, &["C1 Speed", "C2 Wear"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // More components than columns is refused.
    type_into(&mut page, dialog, "Number of components (optional)", "3")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Number of components (optional)", "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let scores = page.find(Some(dialog), "checkbox", Name::Is("List every row's scores"))?;
    page.click(scores)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.principal-components");
    assert_eq!(
        call["input"],
        json!({ "columns": [[1, 2, 3, 4, 5], [2, 4, 5, 4, 5]], "matrix": "correlation", "components": null, "scores": true })
    );
    // Σ dx·dy = 6, Σ dx² = 10 and Σ dy² = 6, so r = 6/√60 = 0.774597: the eigenvalues are 1 ± r,
    // carrying 0.887 and 0.113 of the variation, with eigenvectors (0.707, 0.707) and (0.707, −0.707).
    let text = page.text(entry)?;
    for expected in ["Speed", "Wear", "1.77460", "0.225403", "0.887", "0.113", "0.707", "-0.707"] {
        assert!(text.contains(expected) || text.contains(&expected.replace('-', "−")), "{expected} in {text}");
    }
    page.no_errors()
}

fn item_runs(site: &Site) -> Result<()> {
    let answers = [
        [4, 3, 5, 2, 4, 5, 2, 3],
        [3, 3, 4, 3, 5, 4, 2, 4],
        [5, 2, 4, 3, 4, 5, 3, 4],
        [4, 2, 5, 2, 3, 4, 3, 5],
        [3, 3, 4, 2, 3, 5, 2, 4],
    ];
    let columns: Vec<_> = answers
        .iter()
        .enumerate()
        .map(|(j, values)| json!({ "name": format!("Q{}", j + 1), "type": "numeric", "values": values }))
        .collect();
    let mut page = site.open(mx().worksheet(json!(columns)))?;
    page.wait_eq("4".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Item analysis"], "Item analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Items"))?;
    page.pick_options(list, &["C1 Q1"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose 2 to 50 items.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(list, &["C1 Q1", "C2 Q2", "C3 Q3", "C4 Q4", "C5 Q5"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.item");
    assert_eq!(call["input"]["standardize"], false);
    // The item variances sum to 41/7 and the total's to 142/7, so alpha = 5/4·(1 − 41/142) = 0.8891;
    // without Q2 it would be 0.8931, the one item whose removal raises it.
    let text = page.text(entry)?;
    for expected in ["0.8891", "0.8893", "0.8931", "0.8413", "0.5948"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
