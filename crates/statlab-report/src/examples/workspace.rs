//! The project workspace of a Help › Examples project (P4): the fill weights example walks a DMAIC
//! project, its charter, SIPOC, fishbone, cause-and-effect matrix, PFMEA and control plan filled in
//! for the story, each analysis of its Output attached to the phase that asked for it, and Define to
//! Analyze passed at their tollgates. The tools take their first rows from one another as the app's do
//! (the matrix from the fishbone, the PFMEA from the matrix, the control plan from the PFMEA).

use statlab_data::json::Js;
use statlab_data::workspace::{add_tool, link_entry, new_workspace, read_workspace, update_phase, update_tool, with_field};

use crate::i18n::Lang;

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn n(value: f64) -> Js {
    Js::Number(value)
}

fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

/// Which phase of the fill weights project asked for an analysis.
fn phase_of(analysis: &str) -> &'static str {
    if analysis.starts_with("stat.control-charts") || analysis == "stat.quality.tolerance-intervals" {
        "control"
    } else if analysis.starts_with("stat.power") {
        "improve"
    } else if analysis == "stat.basic.descriptive" || analysis == "graph.boxplot" || analysis.starts_with("stat.basic.outlier") {
        "measure"
    } else {
        "analyze"
    }
}

/// The workspace of the example `id` in `lang`, with its Output's `entries`, or `null` when the
/// example has none. `now` is the examples' date as ISO 8601.
pub fn example_workspace(id: &str, lang: Lang, entries: &[Js], now: &str) -> Js {
    if id != "fill-weights" {
        return Js::Null;
    }
    let t = |en: &'static str, es: &'static str| if lang == Lang::En { en } else { es };
    let Some(mut workspace) = new_workspace("dmaic") else { return Js::Null };
    let add = |workspace: &mut Js, kind: &str, phase: &str, data: &dyn Fn(&Js) -> Js| {
        let (next, tool) = add_tool(workspace, kind, phase, "", now).expect("a known tool");
        *workspace = update_tool(&next, &tool, |item| {
            let data = data(item.get("data").unwrap_or(&Js::Null));
            with_field(item, "data", data)
        });
    };
    add(&mut workspace, "charter", "define", &|_| {
        object(vec![
            (
                "businessCase",
                s(t(
                    "Head 1 fills jars about 1.7 g above the 502 g target and scatters more than Head 2, so the line gives away product and risks underfilled jars.",
                    "El cabezal 1 llena los frascos unos 1.7 g por encima del objetivo de 502 g y se dispersa más que el cabezal 2, así que la línea regala producto y arriesga frascos con poco peso.",
                )),
            ),
            (
                "goalStatement",
                s(t(
                    "Bring both heads within 1 g of the 502 g target, with a spread no wider than Head 2's, by the end of the quarter.",
                    "Llevar ambos cabezales a 1 g del objetivo de 502 g, con una dispersión no mayor que la del cabezal 2, antes de que termine el trimestre.",
                )),
            ),
            ("metric", s(t("Mean fill weight of Head 1", "Peso medio de llenado del cabezal 1"))),
            ("unit", s("g")),
            ("baseline", n(503.7)),
            ("goal", n(502.5)),
            ("sponsor", s(t("Plant manager", "Gerente de planta"))),
            ("leader", s(t("Process engineer", "Ingeniero de proceso"))),
        ])
    });
    add(&mut workspace, "sipoc", "define", &|_| {
        let row = |supplier: &str, input: &str, step: &str, output: &str, customer: &str| {
            object(vec![
                ("supplier", s(supplier)),
                ("input", s(input)),
                ("step", s(step)),
                ("output", s(output)),
                ("customer", s(customer)),
            ])
        };
        object(vec![
            ("process", s(t("Filling jars", "Llenado de frascos"))),
            ("starts", s(t("Empty jar on the conveyor", "Frasco vacío en el transportador"))),
            ("ends", s(t("Capped jar weighed", "Frasco tapado y pesado"))),
            (
                "rows",
                Js::Array(vec![
                    row(
                        t("Glassworks", "Vidriera"),
                        t("Jars", "Frascos"),
                        t("Fill", "Llenar"),
                        t("Filled jar", "Frasco lleno"),
                        t("Capping", "Tapado"),
                    ),
                    row(
                        t("Kitchen", "Cocina"),
                        t("Sauce", "Salsa"),
                        t("Fill", "Llenar"),
                        t("Filled jar", "Frasco lleno"),
                        t("Capping", "Tapado"),
                    ),
                    row(
                        t("Capping", "Tapado"),
                        t("Capped jar", "Frasco tapado"),
                        t("Weigh", "Pesar"),
                        t("Checked jar", "Frasco revisado"),
                        t("Packing", "Empaque"),
                    ),
                ]),
            ),
        ])
    });
    add(&mut workspace, "fishbone", "analyze", &|_| {
        let cause = |category: &str, cause: &str| object(vec![("category", s(category)), ("cause", s(cause)), ("notes", s(""))]);
        object(vec![
            ("effect", s(t("Head 1 overfills and scatters", "El cabezal 1 sobrellena y se dispersa"))),
            (
                "causes",
                Js::Array(vec![
                    cause(t("Machine", "Máquina"), t("Worn piston seal on Head 1", "Sello de pistón gastado en el cabezal 1")),
                    cause(t("Machine", "Máquina"), t("Nozzle drips after the cut-off", "La boquilla gotea después del corte")),
                    cause(t("Method", "Método"), t("Volume set by eye after changeovers", "Volumen ajustado a ojo después de los cambios")),
                    cause(t("Material", "Material"), t("Sauce thicker at the start of a batch", "Salsa más espesa al inicio de cada lote")),
                    cause(t("Measurement", "Medición"), t("Check scale read to 0.5 g", "Báscula de control con lectura de 0.5 g")),
                ]),
            ),
        ])
    });
    // The matrix starts from the fishbone's causes; the team scored them against two outputs.
    add(&mut workspace, "ce-matrix", "analyze", &|data| {
        let scores = [[9.0, 9.0], [3.0, 9.0], [9.0, 3.0], [3.0, 3.0], [1.0, 3.0]];
        let inputs = statlab_data::json::array(data.get("inputs")).unwrap_or_default();
        let inputs = inputs
            .iter()
            .zip(scores)
            .map(|(input, [first, second])| {
                let input = with_field(input, "s1", n(first));
                with_field(&input, "s2", n(second))
            })
            .collect();
        let outputs = vec![
            object(vec![("output", s(t("Mean on target", "Media en el objetivo"))), ("weight", n(10.0))]),
            object(vec![("output", s(t("Small spread", "Dispersión pequeña"))), ("weight", n(8.0))]),
        ];
        let data = with_field(data, "outputs", Js::Array(outputs));
        with_field(&data, "inputs", Js::Array(inputs))
    });
    // The PFMEA starts from the matrix's inputs at or above its mean total.
    add(&mut workspace, "pfmea", "improve", &|data| {
        let ratings = [(7.0, 6.0, 4.0), (7.0, 4.0, 5.0), (6.0, 5.0, 6.0)];
        let rows = statlab_data::json::array(data.get("rows")).unwrap_or_default();
        let rows = rows
            .iter()
            .zip(ratings)
            .map(|(row, (severity, occurrence, detection))| {
                let row = with_field(row, "mode", s(t("Jar overfilled or underfilled", "Frasco sobrellenado o con poco peso")));
                let row = with_field(
                    &row,
                    "effect",
                    s(t("Product given away; short-weight complaints", "Producto regalado; reclamos por peso bajo")),
                );
                let row = with_field(&row, "severity", n(severity));
                let row = with_field(&row, "occurrence", n(occurrence));
                let row = with_field(&row, "detection", n(detection));
                let row =
                    with_field(&row, "prevention", s(t("Set-up sheet with the piston volume", "Hoja de ajuste con el volumen del pistón")));
                with_field(&row, "detectionControl", s(t("EWMA chart of every tenth jar", "Gráfica EWMA de cada décimo frasco")))
            })
            .collect();
        let data = with_field(data, "process", s(t("Filling jars", "Llenado de frascos")));
        with_field(&data, "rows", Js::Array(rows))
    });
    // The control plan starts from the PFMEA's rows.
    add(&mut workspace, "control-plan", "control", &|data| data.clone());
    for entry in entries {
        if let (Some(Js::String(id)), Some(Js::String(analysis))) = (entry.get("id"), entry.get("analysis")) {
            workspace = link_entry(&workspace, id, Some(phase_of(analysis)));
        }
    }
    for phase in ["define", "measure", "analyze"] {
        workspace = update_phase(&workspace, phase, |item| {
            let checks = match item.get("checks") {
                Some(Js::Array(checks)) => Js::Array(checks.iter().map(|_| Js::Bool(true)).collect()),
                _ => Js::Array(Vec::new()),
            };
            let item = with_field(item, "status", s("passed"));
            let item = with_field(&item, "checks", checks);
            let item = with_field(&item, "signedBy", s(t("Plant manager", "Gerente de planta")));
            with_field(&item, "signedAt", s(&now[..10]))
        });
    }
    workspace = with_field(&workspace, "current", s("improve"));
    read_workspace(Some(&workspace))
}
