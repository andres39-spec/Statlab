//! The workspace's Improve tools: containing a problem while it is solved, piloting the fix, handing
//! it to the process owner and keeping what the team learned.

use super::super::{Words, data_of, num, rows, txt};
use super::define::padded;
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted};
use crate::json::Js;

/// An object of the given fields, for seeds.
fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

// Containment.

/// A count found bad: a whole number, 0 or more, and no more than the parts checked when those are
/// given.
fn bad_count_ok(x: f64, row: &Js) -> bool {
    super::whole_zero_or_more(x, row) && num(row, "checked").filter(|checked| *checked >= 0.0).is_none_or(|checked| x <= checked)
}

/// A row's counts when they make sense: parts checked (more than 0) and found bad, each a whole
/// number, the bad no more than the checked. A row with a negative count or more bad than checked
/// is flagged as invalid and left out of the share and of both totals alike.
fn counts(row: &Js) -> Option<(f64, f64)> {
    let (checked, bad) = (num(row, "checked")?, num(row, "bad")?);
    (checked > 0.0 && super::whole_zero_or_more(checked, row) && bad_count_ok(bad, row)).then_some((checked, bad))
}

/// The share of the parts checked that were found bad, in percent; `None` when nothing was
/// checked or the counts do not make sense.
fn share_bad(row: &Js, _: &Js) -> Option<f64> {
    let (checked, bad) = counts(row)?;
    Some(100.0 * bad / checked)
}

/// The rows' counts that make sense, added up: (checked, bad); the same rows as the share.
fn counted(data: &Js) -> Option<(f64, f64)> {
    let all: Vec<(f64, f64)> = rows(data, "actions").iter().filter_map(counts).collect();
    (!all.is_empty()).then(|| all.iter().fold((0.0, 0.0), |(c, b), (checked, bad)| (c + checked, b + bad)))
}

fn total_checked(data: &Js, _: &Js) -> Option<f64> {
    counted(data).map(|(checked, _)| checked)
}

fn total_bad(data: &Js, _: &Js) -> Option<f64> {
    counted(data).map(|(_, bad)| bad)
}

/// The share bad over the same rows as the totals, in percent.
fn overall_share_bad(data: &Js, _: &Js) -> Option<f64> {
    let (checked, bad) = counted(data)?;
    (checked > 0.0).then(|| 100.0 * bad / checked)
}

fn verified_count(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "actions").iter().filter(|row| matches!(row.get("verified"), Some(Js::Bool(true)))).count() as f64)
}

// Pilot plan.

const DECISIONS: &[(&str, Words)] = &[
    ("go", Words::new("Go: roll it out", "Adelante: extenderla")),
    ("adjust", Words::new("Adjust and pilot again", "Ajustar y volver a probar")),
    ("stop", Words::new("Stop: it does not work", "Detener: no funciona")),
];

/// The pilot's calendar days, its start and end both counted.
fn pilot_days(data: &Js, _: &Js) -> Option<f64> {
    let (start, end) = (super::define::day_number(txt(data, "start"))?, super::define::day_number(txt(data, "end"))?);
    (end >= start).then(|| (end - start + 1) as f64)
}

/// The pilot's result less the baseline, in the metric's units.
fn pilot_change(data: &Js, _: &Js) -> Option<f64> {
    Some(num(data, "pilot")? - num(data, "baseline")?)
}

/// The change as a share of the baseline, in percent.
fn pilot_change_percent(data: &Js, _: &Js) -> Option<f64> {
    let (baseline, pilot) = (num(data, "baseline")?, num(data, "pilot")?);
    (baseline != 0.0).then(|| 100.0 * (pilot - baseline) / baseline.abs())
}

/// How much of the way from the baseline to the goal the pilot went, in percent.
fn goal_reached(data: &Js, _: &Js) -> Option<f64> {
    let (baseline, goal, pilot) = (num(data, "baseline")?, num(data, "goal")?, num(data, "pilot")?);
    (goal != baseline).then(|| 100.0 * (pilot - baseline) / (goal - baseline))
}

/// A pilot plan's first data: the first charter's metric, unit, baseline and goal that has any.
fn pilot_seed(workspace: &Js) -> Js {
    let mut fields = vec![("risks", Js::Array(padded(Vec::new(), 3)))];
    let charter = data_of(workspace, "charter")
        .into_iter()
        .find(|data| !txt(data, "metric").trim().is_empty() || num(data, "baseline").is_some() || num(data, "goal").is_some());
    if let Some(charter) = charter {
        fields.push(("metric", Js::String(txt(charter, "metric").to_owned())));
        fields.push(("unit", Js::String(txt(charter, "unit").to_owned())));
        for key in ["baseline", "goal"] {
            if let Some(value) = num(charter, key) {
                fields.push((key, Js::Number(value)));
            }
        }
    }
    object(fields)
}

// Handoff.

/// The items written down.
fn items_named(data: &Js) -> impl Iterator<Item = &Js> {
    rows(data, "items").iter().filter(|row| !txt(row, "item").trim().is_empty())
}

/// How many of the items written down are done.
fn items_done(data: &Js, _: &Js) -> Option<f64> {
    Some(items_named(data).filter(|row| matches!(row.get("done"), Some(Js::Bool(true)))).count() as f64)
}

/// The share of the items written down that are done, in percent.
fn items_done_percent(data: &Js, _: &Js) -> Option<f64> {
    let named = items_named(data).count();
    (named > 0).then(|| 100.0 * items_done(data, data).unwrap_or(0.0) / named as f64)
}

/// A handoff's first items: every action of the action plans not yet done, with its owner and due
/// date, so the process owner takes them over; five empty rows when there are none.
fn handoff_seed(workspace: &Js) -> Js {
    let mut items = Vec::new();
    for data in data_of(workspace, "action-plan") {
        for action in rows(data, "actions") {
            let text = txt(action, "action").trim();
            if !text.is_empty() && txt(action, "status") != "done" {
                items.push(super::super::row(&[("item", text), ("owner", txt(action, "owner")), ("date", txt(action, "due"))]));
            }
        }
    }
    object(vec![("items", Js::Array(padded(items, 5)))])
}

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "containment",
        name: Words::new("Containment actions", "Acciones de contención"),
        family: super::Family::Improve,
        purpose: Words::new(
            "Protects the customer while the cause is found: where suspect product was checked, how many were bad, who did it and whether it was verified.",
            "Protege al cliente mientras se encuentra la causa: dónde se revisó el producto sospechoso, cuántos salieron mal, quién lo hizo y si se verificó.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    hinted(
                        "suspect",
                        "Suspect product",
                        "Producto sospechoso",
                        FieldKind::LongText,
                        Words::new(
                            "Which parts, lots or dates may be affected, and why those.",
                            "Qué piezas, lotes o fechas pueden estar afectados, y por qué esos.",
                        ),
                    ),
                    field("customerTold", "Customer informed", "Cliente informado", FieldKind::Check),
                ],
            },
            Section::Table(TableDef {
                key: "actions",
                label: Words::new("Actions", "Acciones"),
                columns: &[
                    field("action", "Action", "Acción", FieldKind::Text),
                    hinted(
                        "where",
                        "Where",
                        "Dónde",
                        FieldKind::Text,
                        Words::new(
                            "At the customer, in transit, in stock, on the line…",
                            "En el cliente, en tránsito, en almacén, en la línea…",
                        ),
                    ),
                    field("checked", "Quantity checked", "Cantidad revisada", FieldKind::Number).checked(super::whole_zero_or_more),
                    field("bad", "Quantity found bad", "Cantidad mala", FieldKind::Number).checked(bad_count_ok),
                    field("share", "Bad, %", "Malas, %", FieldKind::Computed(share_bad)),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                    field("date", "Date", "Fecha", FieldKind::Date),
                    field("verified", "Verified", "Verificada", FieldKind::Check),
                ],
                start_rows: 4,
                totals: &[
                    (Words::new("Checked", "Revisadas"), total_checked),
                    (Words::new("Found bad", "Malas"), total_bad),
                    (Words::new("Bad, %", "Malas, %"), overall_share_bad),
                    (Words::new("Actions verified", "Acciones verificadas"), verified_count),
                ],
            }),
        ],
        seed: None,
        learn: "containment-actions",
    },
    ToolDef {
        kind: "pilot-plan",
        name: Words::new("Pilot plan", "Plan piloto"),
        family: super::Family::Improve,
        purpose: Words::new(
            "Tries the fix on a small scale first: where and when, what is measured, what counts as success, the result against the baseline and the decision.",
            "Prueba la solución primero en pequeño: dónde y cuándo, qué se mide, qué cuenta como éxito, el resultado contra la línea base y la decisión.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("The pilot", "El piloto")),
                fields: &[
                    hinted(
                        "scope",
                        "Scope",
                        "Alcance",
                        FieldKind::LongText,
                        Words::new(
                            "Which line, shift, product or area tries the change.",
                            "Qué línea, turno, producto o área prueba el cambio.",
                        ),
                    ),
                    field("change", "What changes", "Qué cambia", FieldKind::LongText),
                    field("start", "Start", "Inicio", FieldKind::Date),
                    field("end", "End", "Fin", FieldKind::Date),
                    field("days", "Days", "Días", FieldKind::Computed(pilot_days)),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("What is measured", "Qué se mide")),
                fields: &[
                    field("metric", "Metric", "Métrica", FieldKind::Text),
                    field("unit", "Unit", "Unidad", FieldKind::Text),
                    hinted(
                        "criteria",
                        "Success criteria",
                        "Criterios de éxito",
                        FieldKind::LongText,
                        Words::new(
                            "Decided before the pilot starts: the result that means it works.",
                            "Decididos antes de empezar: el resultado que significa que funciona.",
                        ),
                    ),
                    field("baseline", "Baseline", "Línea base", FieldKind::Number),
                    field("goal", "Goal", "Meta", FieldKind::Number),
                    field("pilot", "Pilot result", "Resultado del piloto", FieldKind::Number),
                    field("delta", "Change", "Cambio", FieldKind::Computed(pilot_change)),
                    field(
                        "deltaPercent",
                        "Change, % of the baseline",
                        "Cambio, % de la línea base",
                        FieldKind::Computed(pilot_change_percent),
                    ),
                    hinted(
                        "goalReached",
                        "Way to the goal, %",
                        "Camino a la meta, %",
                        FieldKind::Computed(goal_reached),
                        Words::new("100 when the pilot reached the goal.", "100 cuando el piloto llegó a la meta."),
                    ),
                ],
            },
            Section::Table(TableDef {
                key: "risks",
                label: Words::new("Risks", "Riesgos"),
                columns: &[
                    field("risk", "Risk", "Riesgo", FieldKind::Text),
                    field("mitigation", "How we limit it", "Cómo lo limitamos", FieldKind::Text),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Fields {
                heading: Some(Words::new("Decision", "Decisión")),
                fields: &[
                    field("decision", "Decision", "Decisión", FieldKind::Choice(DECISIONS)),
                    field("decidedBy", "Decided by", "Decidido por", FieldKind::Text),
                    field("decidedAt", "Decided on", "Decidido el", FieldKind::Date),
                    field("why", "Why", "Por qué", FieldKind::LongText),
                ],
            },
        ],
        seed: Some(pilot_seed),
        learn: "pilot-plan",
    },
    ToolDef {
        kind: "handoff",
        name: Words::new("Project handoff", "Entrega del proyecto"),
        family: super::Family::Improve,
        purpose: Words::new(
            "Hands the improved process to its owner, item by item in order, each with who does it and when, ending with the owner's sign-off.",
            "Entrega el proceso mejorado a su dueño, punto por punto y en orden, cada uno con quién lo hace y cuándo, y termina con la firma del dueño.",
        ),
        sections: &[
            Section::Table(TableDef {
                key: "items",
                label: Words::new("Handoff checklist, in order", "Lista de entrega, en orden"),
                columns: &[
                    hinted(
                        "item",
                        "Item",
                        "Punto",
                        FieldKind::Text,
                        Words::new(
                            "Control plan, training, documents, charts, open actions, confirmed savings…",
                            "Plan de control, capacitación, documentos, gráficas, acciones abiertas, ahorros confirmados…",
                        ),
                    ),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                    field("done", "Done", "Hecho", FieldKind::Check),
                    field("date", "Date", "Fecha", FieldKind::Date),
                    field("notes", "Notes", "Notas", FieldKind::Text),
                ],
                start_rows: 5,
                totals: &[(Words::new("Items done", "Puntos hechos"), items_done), (Words::new("Done, %", "Hecho, %"), items_done_percent)],
            }),
            Section::Fields {
                heading: Some(Words::new("Process owner's sign-off", "Firma del dueño del proceso")),
                fields: &[
                    field("processOwner", "Process owner", "Dueño del proceso", FieldKind::Text),
                    field("accepted", "Accepts the process as handed over", "Acepta el proceso como se entrega", FieldKind::Check),
                    field("signedAt", "Signed on", "Firmado el", FieldKind::Date),
                    field("comments", "Comments", "Comentarios", FieldKind::LongText),
                ],
            },
        ],
        seed: Some(handoff_seed),
        learn: "project-handoff",
    },
    ToolDef {
        kind: "lessons",
        name: Words::new("Lessons learned", "Lecciones aprendidas"),
        family: super::Family::Improve,
        purpose: Words::new(
            "Keeps what went well, what to do differently next time and what could be used elsewhere, so the next team starts ahead.",
            "Guarda lo que salió bien, lo que conviene hacer distinto la próxima vez y lo que serviría en otro lado, para que el siguiente equipo empiece con ventaja.",
        ),
        sections: &[
            Section::Table(TableDef {
                key: "wentWell",
                label: Words::new("What went well", "Lo que salió bien"),
                columns: &[
                    field("what", "What", "Qué", FieldKind::Text),
                    field("why", "Why it worked", "Por qué funcionó", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Table(TableDef {
                key: "toChange",
                label: Words::new("What to change next time", "Qué cambiar la próxima vez"),
                columns: &[
                    field("what", "What", "Qué", FieldKind::Text),
                    field("instead", "What to do instead", "Qué hacer en su lugar", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Table(TableDef {
                key: "reuse",
                label: Words::new("What to reuse elsewhere", "Qué aprovechar en otro lado"),
                columns: &[
                    field("what", "What", "Qué", FieldKind::Text),
                    field("where", "Where else it applies", "Dónde más aplica", FieldKind::Text),
                    field("owner", "Who shares it", "Quién lo comparte", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "lessons-learned",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;
    use crate::workspace::{add_tool, new_workspace, update_tool, with_field, workspace_tools};

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    #[test]
    fn containment_counts_the_share_found_bad() {
        let data = js(r#"{"actions":[
            {"action":"Sort stock","checked":400,"bad":6,"verified":true},
            {"action":"Sort at customer","checked":1200,"bad":18,"verified":false},
            {"action":"Typo","checked":10,"bad":12},
            {"action":"Nothing yet","checked":0,"bad":0}]}"#);
        let actions = rows(&data, "actions");
        // 6 of 400 is 1.5%.
        assert_eq!(share_bad(&actions[0], &data), Some(1.5));
        assert_eq!(share_bad(&actions[2], &data), None, "more bad than checked");
        assert_eq!(share_bad(&actions[3], &data), None, "nothing checked");
        // The totals and the share use the same rows, those whose counts make sense: 400 + 1200 =
        // 1600 checked, 6 + 18 = 24 bad, 24 of 1600 is 1.5%; the typo (12 bad of 10) is in none.
        assert_eq!(total_checked(&data, &data), Some(1600.0));
        assert_eq!(total_bad(&data, &data), Some(24.0));
        assert_eq!(overall_share_bad(&data, &data), Some(1.5));
        assert_eq!(verified_count(&data, &data), Some(1.0));
        assert_eq!(overall_share_bad(&js("{}"), &js("{}")), None);
        // The typo is flagged, and so are a negative count and a count that is not whole.
        let def = crate::workspace::tool("containment").unwrap();
        let flagged = |data: &Js| -> Vec<(&str, usize)> {
            crate::workspace::invalid_entries(def, data).iter().map(|e| (e.field.key, e.table.unwrap().1)).collect()
        };
        assert_eq!(flagged(&data), [("bad", 2)]);
        let odd = js(r#"{"actions":[{"checked":-5,"bad":0},{"checked":10,"bad":-1},{"checked":10.5,"bad":1},{"checked":100,"bad":3}]}"#);
        assert_eq!(flagged(&odd), [("checked", 0), ("bad", 1), ("checked", 2)]);
        assert_eq!((total_checked(&odd, &odd), total_bad(&odd, &odd), overall_share_bad(&odd, &odd)), (Some(100.0), Some(3.0), Some(3.0)));
    }

    #[test]
    fn a_pilot_compares_its_result_with_the_baseline_and_the_goal() {
        let data = js(r#"{"start":"2027-03-01","end":"2027-03-14","baseline":4.0,"goal":1.0,"pilot":1.6}"#);
        // 1 to 14 March, both counted.
        assert_eq!(pilot_days(&data, &data), Some(14.0));
        // 1.6 − 4 = −2.4, which is −60% of 4, and 2.4 of the 3 to the goal is 80% of the way.
        let close = |value: Option<f64>, want: f64| assert!((value.unwrap() - want).abs() < 1e-12, "{value:?} against {want}");
        close(pilot_change(&data, &data), -2.4);
        close(pilot_change_percent(&data, &data), -60.0);
        close(goal_reached(&data, &data), 80.0);
        let flat = js(r#"{"baseline":0,"goal":0,"pilot":2}"#);
        assert_eq!(pilot_change(&flat, &flat), Some(2.0));
        assert_eq!(pilot_change_percent(&flat, &flat), None, "no share of a baseline of 0");
        assert_eq!(goal_reached(&flat, &flat), None, "a goal equal to the baseline");
        assert_eq!(pilot_days(&js(r#"{"start":"2027-03-14","end":"2027-03-01"}"#), &Js::Null), None);
    }

    #[test]
    fn a_pilot_plan_takes_the_charter_s_metric() {
        let workspace = new_workspace("dmaic").unwrap();
        let (workspace, charter) = add_tool(&workspace, "charter", "define", "", "").unwrap();
        let workspace = update_tool(&workspace, &charter, |tool| {
            with_field(tool, "data", js(r#"{"metric":"Scrap rate","unit":"%","baseline":4.2,"goal":1.5,"team":[]}"#))
        });
        let (workspace, _) = add_tool(&workspace, "pilot-plan", "improve", "", "").unwrap();
        let data = workspace_tools(&workspace)[1].get("data").unwrap();
        assert_eq!(txt(data, "metric"), "Scrap rate");
        assert_eq!(txt(data, "unit"), "%");
        assert_eq!(num(data, "baseline"), Some(4.2));
        assert_eq!(num(data, "goal"), Some(1.5));
        assert_eq!(data.get("pilot"), Some(&Js::Null));
        assert_eq!(rows(data, "risks").len(), 3);
        // With no charter, blank, with its three risk rows.
        let (workspace, _) = add_tool(&new_workspace("dmaic").unwrap(), "pilot-plan", "improve", "", "").unwrap();
        let data = workspace_tools(&workspace)[0].get("data").unwrap();
        assert_eq!((txt(data, "metric"), data.get("baseline")), ("", Some(&Js::Null)));
        assert_eq!(rows(data, "risks").len(), 3);
    }

    #[test]
    fn a_handoff_takes_over_the_open_actions() {
        let workspace = new_workspace("pdca").unwrap();
        let phase = crate::workspace::roadmap("pdca").unwrap().phases[0].id;
        let (workspace, plan) = add_tool(&workspace, "action-plan", phase, "", "").unwrap();
        let workspace = update_tool(&workspace, &plan, |tool| {
            with_field(
                tool,
                "data",
                js(r#"{"actions":[
                    {"action":"Fix the guard","owner":"Ana","due":"2027-02-01","status":"done","notes":""},
                    {"action":"Train shift B","owner":"Luis","due":"2027-02-15","status":"doing","notes":""},
                    {"action":"","owner":"x","due":"","status":"open","notes":""},
                    {"action":"Update the SOP","owner":"","due":"","status":"","notes":""}]}"#),
            )
        });
        let (workspace, _) = add_tool(&workspace, "handoff", phase, "", "").unwrap();
        let items = rows(workspace_tools(&workspace)[1].get("data").unwrap(), "items");
        assert_eq!(items.len(), 5, "two open actions and three empty rows");
        assert_eq!((txt(&items[0], "item"), txt(&items[0], "owner"), txt(&items[0], "date")), ("Train shift B", "Luis", "2027-02-15"));
        assert_eq!(txt(&items[1], "item"), "Update the SOP");
        assert_eq!(items[0].get("done"), Some(&Js::Bool(false)));
    }

    #[test]
    fn a_handoff_counts_its_items_done() {
        let data = js(r#"{"items":[{"item":"Control plan","done":true},{"item":"Training","done":false},
            {"item":"Charts","done":true},{"item":"","done":true}]}"#);
        // Three rows ticked, of which two have an item: 2 of 3 named items, 66.67%.
        assert_eq!(items_done(&data, &data), Some(2.0));
        assert_eq!(items_done_percent(&data, &data), Some(200.0 / 3.0));
        assert_eq!(items_done_percent(&js(r#"{"items":[{"item":""}]}"#), &Js::Null), None);
    }
}
