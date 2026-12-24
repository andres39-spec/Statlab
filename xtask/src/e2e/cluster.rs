//! Cluster observations and Cluster variables (P9) in the app, run in the engine's worker, with
//! the Learn article's eight extrusion dies.

use serde_json::{Value, json};

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("cluster observations: the eight dies by average linkage on standardized values make three clusters", observations_run),
    ("cluster variables: die wear and roughness join first, at similarity 87.4680", variables_run),
];

fn dies() -> Value {
    json!([
        { "name": "Wear", "type": "numeric", "values": [0.046, 0.079, 0.021, 0.113, 0.052, 0.082, 0.082, 0.116] },
        { "name": "Roughness", "type": "numeric", "values": [0.92, 1.18, 1.07, 1.75, 0.72, 0.97, 1.15, 1.48] },
        { "name": "Output", "type": "numeric", "values": [413, 448, 424, 376, 405, 465, 460, 385] },
        { "name": "Die", "type": "text", "values": ["D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8"] },
    ])
}

fn observations_run(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(dies()))?;
    page.wait_eq("0.046".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Cluster observations"], "Cluster observations")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The variables are still to choose.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let variables = page.find(Some(dialog), "listbox", Name::Starts("Variables"))?;
    page.pick_options(variables, &["C1 Wear", "C2 Roughness", "C3 Output"], true)?;
    let labels = page.find(Some(dialog), "combobox", Name::Starts("Observation labels"))?;
    page.select(labels, "3")?;
    let standardize = page.find(Some(dialog), "checkbox", Name::Is("Standardize the variables"))?;
    page.click(standardize)?;
    let average = page.find(Some(dialog), "radio", Name::Is("Average"))?;
    page.click(average)?;
    type_into(&mut page, dialog, "Number of clusters", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Number of clusters", "3")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.cluster-observations");
    assert_eq!(call["input"]["linkage"], "average");
    assert_eq!(call["input"]["standardize"], true);
    // D2 and D7 join first at 0.381569 (similarity 89.9034), the last join at 3.19342; three
    // clusters: D1, D3 and D5; D2, D6 and D7; D4 and D8.
    let text = page.text(entry)?;
    for expected in ["0.381569", "89.9034", "3.19342", "D2, D7", "D4", "In plain words", "Dendrogram of the observations"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn variables_run(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(dies()))?;
    page.wait_eq("0.046".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Cluster variables"], "Cluster variables")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let variables = page.find(Some(dialog), "listbox", Name::Starts("Variables"))?;
    page.pick_options(variables, &["C1 Wear", "C2 Roughness", "C3 Output"], true)?;
    let by_similarity = page.find(Some(dialog), "radio", Name::Is("Similarity level"))?;
    page.click(by_similarity)?;
    type_into(&mut page, dialog, "Similarity level", "50")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.cluster-variables");
    assert_eq!(call["input"]["similarity"], 50.0);
    // r = 0.749360 between wear and roughness, similarity 87.4680; output joins at 36.6360, below
    // the level, so it stays apart.
    let text = page.text(entry)?;
    for expected in ["0.74936", "87.4680", "36.6360", "Wear, Roughness", "Dendrogram of the variables"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
