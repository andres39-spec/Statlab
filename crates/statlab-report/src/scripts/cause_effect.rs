//! v1's `causeEffect.ts`, its build half: Stat › Quality Tools › Cause-and-effect diagram, the
//! problem at the head and the possible causes on branches, one worksheet column of causes per branch.

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::descriptive::variable_name;
use super::{Built, PythonScript, fill, json_text, py_bool};

/// `CauseEffectBranchSetting`, with -1 (no column) as `None`.
#[derive(Clone, Debug)]
pub struct CauseEffectBranchSetting {
    /// The branch's name; when blank, the column's name.
    pub label: String,
    /// The column that lists the branch's causes; `None` for a branch without causes yet.
    pub column: Option<usize>,
}

/// `CauseEffectSettings`.
#[derive(Clone, Debug)]
pub struct CauseEffectSettings {
    /// The problem at the head of the diagram.
    pub effect: String,
    pub branches: Vec<CauseEffectBranchSetting>,
    /// Leave out branches that have no causes.
    pub drop_empty: bool,
}

/// Most causes a branch may hold; the diagram stays readable well below this.
pub const MAX_CAUSES: usize = 200;

/// Placeholders: `effect_json`, `branches`, `dropEmpty`, `MAX_CAUSES`.
pub const CODE: &str = r#"# Cause-and-effect diagram, as drawn by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the diagram.

# The problem at the head of the diagram.
effect = ${effect_json}
# Each branch, with the cells of its column of causes (None for an empty cell).
branches = [
${branches}
]
# Leave out branches that have no causes.
drop_empty = ${dropEmpty}


def causes_of(cells):
    """A branch's causes: blank cells and repeats left out, in the order they first appear."""
    causes = []
    for cell in cells:
        text = (cell or "").strip()
        if text and text not in causes:
            causes.append(text)
    return causes[:${MAX_CAUSES}]


result = {"effect": effect, "branches": [{"label": label, "causes": causes_of(cells)} for label, cells in branches]}
if drop_empty:
    result["branches"] = [branch for branch in result["branches"] if branch["causes"]]

print(f"Effect: {effect or '(not named)'}")
for branch in result["branches"]:
    print(f"{branch['label']}: {'; '.join(branch['causes']) or '(no causes listed)'}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots(figsize=(10, 5))
    ax.axis("off")
    ax.plot([0, 10], [0, 0], color="black")
    ax.text(10.1, 0, effect, va="center", bbox={"edgecolor": "black", "facecolor": "white"})
    half = (len(result["branches"]) + 1) // 2
    for k, branch in enumerate(result["branches"]):
        side = 1 if k % 2 == 0 else -1
        x = 1 + (k // 2) * 8 / max(1, half)
        ax.plot([x, x + 1.5], [side * 3, 0], color="black")
        ax.text(x, side * 3.3, branch["label"], ha="center", va="bottom" if side > 0 else "top", weight="bold")
        for j, cause in enumerate(branch["causes"][:8]):
            y = side * (2.6 - j * 0.32)
            ax.text(x + 1.5 * (1 - abs(y) / 3) - 0.1, y, cause, ha="right", va="center", fontsize=8)
    plt.show()
"#;

/// `causeEffectScript`: the Python behind a cause-and-effect diagram.
pub fn cause_effect_script(worksheet: &Worksheet, settings: &CauseEffectSettings, regional: Regional) -> Built {
    let branches: Vec<(String, Vec<Option<String>>)> = settings
        .branches
        .iter()
        .filter(|branch| !js::trim(&branch.label).is_empty() || branch.column.is_some())
        .map(|branch| {
            let column = branch.column.and_then(|index| worksheet.columns.get(index));
            let trimmed = js::trim(&branch.label);
            let label = if !trimmed.is_empty() {
                trimmed.to_owned()
            } else {
                branch.column.map_or_else(String::new, |index| variable_name(worksheet, index))
            };
            let cells = column.map_or_else(Vec::new, |column| {
                column.values.iter().map(|value| value.as_ref().map(|_| display_value(value, column.kind, regional))).collect()
            });
            (label, cells)
        })
        .collect();
    let literals: Vec<String> = branches
        .iter()
        .map(|(label, cells)| {
            let items: Vec<String> = cells.iter().map(|cell| cell.as_deref().map_or_else(|| "None".to_owned(), json_text)).collect();
            let lines: Vec<String> = items.chunks(6).map(|chunk| format!("        {},", chunk.join(", "))).collect();
            let inner = if lines.is_empty() { String::new() } else { format!("\n{}\n    ", lines.join("\n")) };
            format!("    ({}, [{inner}]),", json_text(label))
        })
        .collect();
    let effect = js::trim(&settings.effect).to_owned();
    let code = fill(
        CODE,
        &[
            ("effect_json", &json_text(&effect)),
            ("branches", &literals.join("\n")),
            ("dropEmpty", py_bool(settings.drop_empty)),
            ("MAX_CAUSES", &MAX_CAUSES.to_string()),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec![] },
        input: json!({
            "effect": effect,
            "branches": branches.iter().map(|(label, cells)| json!({ "label": label, "cells": cells })).collect::<Vec<_>>(),
            "drop_empty": settings.drop_empty,
        }),
        meta: Value::Null,
    }
}
