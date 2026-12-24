//! The workspace's tools for locking an improvement in (P5), the last phase of a dominant-cause
//! search: the key-settings lock plan, which says who may change each key setting, how it is
//! locked, where and how often it is checked; and process certification, the checklist that says
//! whether a process is ready for production, area by area.
//!
//! The lock plan starts from the control plan's characteristics, or else from the
//! cause-and-effect matrix's top inputs; process certification starts with one row for each area.

use super::super::{Words, data_of, row, rows, txt};
use super::define::padded;
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted, ideas};
use crate::json::Js;

/// An object of the given fields, for seeds.
fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

// ---- Key-settings lock plan -------------------------------------------------------------------

/// How a setting is locked.
pub const LOCKS: &[(&str, Words)] = &[
    ("physical", Words::new("Physical lock or seal", "Candado o sello físico")),
    ("fixture", Words::new("Fixture or fixed stop", "Dispositivo o tope fijo")),
    ("software", Words::new("Software lock or password", "Bloqueo de software o contraseña")),
    ("interlock", Words::new("Interlock", "Enclavamiento")),
    ("visual", Words::new("Visual control (marks, colors)", "Control visual (marcas, colores)")),
    ("other", Words::new("Other", "Otro")),
];

/// The settings written down.
fn settings_named(data: &Js) -> impl Iterator<Item = &Js> {
    rows(data, "settings").iter().filter(|row| !txt(row, "setting").trim().is_empty())
}

/// The share of the settings written down whose cells under the keys are all filled in, in percent.
fn share_filled(data: &Js, keys: &[&str]) -> Option<f64> {
    let named: Vec<&Js> = settings_named(data).collect();
    let filled = named.iter().filter(|row| keys.iter().all(|key| !txt(row, key).trim().is_empty())).count();
    (!named.is_empty()).then(|| 100.0 * filled as f64 / named.len() as f64)
}

fn settings_count(data: &Js, _: &Js) -> Option<f64> {
    Some(settings_named(data).count() as f64)
}

fn with_owner(data: &Js, _: &Js) -> Option<f64> {
    share_filled(data, &["owner"])
}

fn with_lock(data: &Js, _: &Js) -> Option<f64> {
    share_filled(data, &["lock"])
}

fn with_check(data: &Js, _: &Js) -> Option<f64> {
    share_filled(data, &["frequency"])
}

fn fully_locked(data: &Js, _: &Js) -> Option<f64> {
    share_filled(data, &["owner", "lock", "frequency"])
}

/// The most settings a lock plan takes from the control plan or the cause-and-effect matrix.
pub const SEEDED_SETTINGS: usize = 15;

/// A new lock plan: the last control plan's part or process and each of its characteristics with
/// its step, specification as the tolerance, owner and reaction plan; or, without one, the last
/// cause-and-effect matrix's top inputs ([`ideas::ce_top_inputs`]) with their steps; at most
/// [`SEEDED_SETTINGS`], and three empty rows when there are none.
pub fn seed_lock_plan(workspace: &Js) -> Js {
    let mut process = String::new();
    let mut settings: Vec<Js> = Vec::new();
    if let Some(plan) = data_of(workspace, "control-plan").last().copied() {
        process = txt(plan, "part").trim().to_owned();
        settings = rows(plan, "rows")
            .iter()
            .filter(|item| !txt(item, "characteristic").trim().is_empty())
            .take(SEEDED_SETTINGS)
            .map(|item| {
                row(&[
                    ("setting", txt(item, "characteristic").trim()),
                    ("step", txt(item, "step").trim()),
                    ("tolerance", txt(item, "spec").trim()),
                    ("owner", txt(item, "owner").trim()),
                    ("reaction", txt(item, "reaction").trim()),
                ])
            })
            .collect();
    }
    if settings.is_empty()
        && let Some(matrix) = data_of(workspace, "ce-matrix").last()
    {
        settings = ideas::ce_top_inputs(matrix)
            .iter()
            .take(SEEDED_SETTINGS)
            .map(|(step, input, _)| row(&[("setting", input.trim()), ("step", step.trim())]))
            .collect();
    }
    let mut fields = vec![("settings", Js::Array(padded(settings, 3)))];
    if !process.is_empty() {
        fields.insert(0, ("process", Js::String(process)));
    }
    object(fields)
}

// ---- Process certification --------------------------------------------------------------------

/// The areas a process is certified in.
pub const AREAS: &[(&str, Words)] = &[
    ("management", Words::new("Management", "Dirección")),
    ("equipment", Words::new("Equipment", "Equipo")),
    ("materials", Words::new("Materials", "Materiales")),
    ("measurement", Words::new("Measurement", "Medición")),
    ("method", Words::new("Method", "Método")),
    ("environment", Words::new("Environment", "Entorno")),
    ("people", Words::new("People", "Personal")),
];

/// An item's status.
pub const STATUSES: &[(&str, Words)] = &[
    ("ready", Words::new("Ready", "Listo")),
    ("not-ready", Words::new("Not ready", "No listo")),
    ("na", Words::new("Not applicable", "No aplica")),
];

/// The items that count: written down or given a status, and not marked not applicable. An item
/// with no status yet counts as not ready, since no one has confirmed it.
fn applicable<'a>(data: &'a Js, area: Option<&'a str>) -> impl Iterator<Item = &'a Js> {
    rows(data, "items").iter().filter(move |row| {
        let named = !txt(row, "item").trim().is_empty() || !txt(row, "status").is_empty();
        named && txt(row, "status") != "na" && area.is_none_or(|area| txt(row, "area") == area)
    })
}

/// The share of the applicable items in an area (or all) that are ready, in percent; none when the
/// area has no applicable item.
pub fn readiness(data: &Js, area: Option<&str>) -> Option<f64> {
    let items: Vec<&Js> = applicable(data, area).collect();
    let ready = items.iter().filter(|row| txt(row, "status") == "ready").count();
    (!items.is_empty()).then(|| 100.0 * ready as f64 / items.len() as f64)
}

/// Whether production may start: 1 when every applicable item is ready, 0 when one is not, none
/// when there is no applicable item yet.
pub fn may_start(data: &Js, _: &Js) -> Option<f64> {
    readiness(data, None).map(|share| if share == 100.0 { 1.0 } else { 0.0 })
}

fn overall(data: &Js, _: &Js) -> Option<f64> {
    readiness(data, None)
}

fn not_ready(data: &Js, _: &Js) -> Option<f64> {
    Some(applicable(data, None).filter(|row| txt(row, "status") != "ready").count() as f64)
}

macro_rules! area_readiness {
    ($($name:ident: $area:literal),*) => {
        $(fn $name(data: &Js, _: &Js) -> Option<f64> { readiness(data, Some($area)) })*
    };
}
area_readiness!(management: "management", equipment: "equipment", materials: "materials", measurement: "measurement", method: "method", environment: "environment", people: "people");

const START_CODES: &[(f64, Words)] = &[(1.0, Words::new("Yes", "Sí")), (0.0, Words::new("Not yet", "Todavía no"))];

/// A new certification: one row for each area, its item left for the team.
pub fn seed_certification(_: &Js) -> Js {
    let items = AREAS.iter().map(|(area, _)| row(&[("area", area)])).collect();
    object(vec![("items", Js::Array(items))])
}

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "key-settings-lock",
        name: Words::new("Key-settings lock plan", "Plan de bloqueo de ajustes clave"),
        family: super::Family::Risk,
        purpose: Words::new(
            "Locks each key setting found by the search: its target and tolerance, who may change it, how it is locked, where, how often it is checked and what to do when it has moved; it starts from the control plan or the cause-and-effect matrix.",
            "Fija cada ajuste clave que encontró la búsqueda: su objetivo y tolerancia, quién puede cambiarlo, cómo se bloquea, dónde, con qué frecuencia se revisa y qué hacer cuando se movió; parte del plan de control o de la matriz causa-efecto.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("process", "Process or machine", "Proceso o máquina", FieldKind::Text),
                    field("owner", "Process owner", "Dueño del proceso", FieldKind::Text),
                    field("date", "Date", "Fecha", FieldKind::Date),
                    field("revision", "Revision", "Revisión", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "settings",
                label: Words::new("Key settings", "Ajustes clave"),
                columns: &[
                    hinted(
                        "setting",
                        "Key setting",
                        "Ajuste clave",
                        FieldKind::Text,
                        Words::new(
                            "A setting of the process that drives the output: the dominant cause and any other that matters.",
                            "Un ajuste del proceso que determina la salida: la causa dominante y cualquier otro que importe.",
                        ),
                    ),
                    field("step", "Process step", "Paso del proceso", FieldKind::Text),
                    field("target", "Target", "Objetivo", FieldKind::Text),
                    hinted(
                        "tolerance",
                        "Tolerance",
                        "Tolerancia",
                        FieldKind::Text,
                        Words::new(
                            "The range the setting may move in, from a realistic tolerance parallelogram if you ran one.",
                            "El rango en que puede moverse el ajuste, de un paralelogramo de tolerancia realista si lo hiciste.",
                        ),
                    ),
                    hinted(
                        "owner",
                        "Who may change it",
                        "Quién puede cambiarlo",
                        FieldKind::Text,
                        Words::new("A role or a person; no one else touches it.", "Un puesto o una persona; nadie más lo toca."),
                    ),
                    field("lock", "How it is locked", "Cómo se bloquea", FieldKind::Choice(LOCKS)),
                    field("where", "Where", "Dónde", FieldKind::Text),
                    hinted(
                        "frequency",
                        "How often it is checked",
                        "Con qué frecuencia se revisa",
                        FieldKind::Text,
                        Words::new("Each shift, each setup, weekly…", "Cada turno, cada preparación, cada semana…"),
                    ),
                    hinted(
                        "reaction",
                        "Reaction plan",
                        "Plan de reacción",
                        FieldKind::Text,
                        Words::new(
                            "What to do, and with the parts made, when the setting is found off or the lock broken.",
                            "Qué hacer, y con las piezas hechas, cuando el ajuste se encuentra movido o el bloqueo roto.",
                        ),
                    ),
                ],
                start_rows: 3,
                totals: &[
                    (Words::new("Key settings", "Ajustes clave"), settings_count),
                    (Words::new("With an owner, %", "Con responsable, %"), with_owner),
                    (Words::new("With a lock method, %", "Con método de bloqueo, %"), with_lock),
                    (Words::new("With a check frequency, %", "Con frecuencia de revisión, %"), with_check),
                    (Words::new("Fully locked (all three), %", "Bloqueados por completo (los tres), %"), fully_locked),
                ],
            }),
        ],
        seed: Some(seed_lock_plan),
        learn: "key-settings-lock-plan",
    },
    ToolDef {
        kind: "process-certification",
        name: Words::new("Process certification", "Certificación del proceso"),
        family: super::Family::Risk,
        purpose: Words::new(
            "Checks that a process is ready for production before it starts: each area's items marked ready, not ready or not applicable, the readiness of each area and overall, and whether production may start.",
            "Revisa que un proceso esté listo para producir antes de arrancar: los puntos de cada área marcados como listos, no listos o no aplicables, la preparación de cada área y en total, y si se puede empezar a producir.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("process", "Process", "Proceso", FieldKind::Text),
                    field("team", "Certified by", "Certificado por", FieldKind::Text),
                    field("date", "Date", "Fecha", FieldKind::Date),
                    hinted(
                        "readiness",
                        "Readiness, %",
                        "Preparación, %",
                        FieldKind::Computed(overall),
                        Words::new(
                            "The share of the applicable items that are ready; an item with no status counts as not ready.",
                            "La parte de los puntos aplicables que están listos; un punto sin estado cuenta como no listo.",
                        ),
                    ),
                    hinted(
                        "start",
                        "Production may start",
                        "Se puede empezar a producir",
                        FieldKind::Computed(may_start),
                        Words::new(
                            "Yes only when every applicable item is ready.",
                            "Sí solo cuando todos los puntos aplicables están listos.",
                        ),
                    )
                    .coded(START_CODES),
                ],
            },
            Section::Table(TableDef {
                key: "items",
                label: Words::new("Checklist", "Lista de verificación"),
                columns: &[
                    field("area", "Area", "Área", FieldKind::Choice(AREAS)),
                    hinted(
                        "item",
                        "Item",
                        "Punto",
                        FieldKind::Text,
                        Words::new(
                            "Something that must be true before production: the gauges calibrated, the settings locked, the operators trained…",
                            "Algo que debe cumplirse antes de producir: los instrumentos calibrados, los ajustes bloqueados, los operadores capacitados…",
                        ),
                    ),
                    field("status", "Status", "Estado", FieldKind::Choice(STATUSES)),
                    field("note", "Note", "Nota", FieldKind::Text),
                ],
                start_rows: 7,
                totals: &[
                    (Words::new("Readiness, %", "Preparación, %"), overall),
                    (Words::new("Items not ready", "Puntos no listos"), not_ready),
                    (Words::new("Management, %", "Dirección, %"), management),
                    (Words::new("Equipment, %", "Equipo, %"), equipment),
                    (Words::new("Materials, %", "Materiales, %"), materials),
                    (Words::new("Measurement, %", "Medición, %"), measurement),
                    (Words::new("Method, %", "Método, %"), method),
                    (Words::new("Environment, %", "Entorno, %"), environment),
                    (Words::new("People, %", "Personal, %"), people),
                ],
            }),
        ],
        seed: Some(seed_certification),
        learn: "process-certification",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::{array, parse, text};

    fn js(source: &str) -> Js {
        parse(source).unwrap()
    }

    fn workspace(tools: &str) -> Js {
        js(&format!(r#"{{"roadmap":"dominant-cause","phase":"lock","tools":[{tools}]}}"#))
    }

    #[test]
    fn the_lock_plan_counts_the_settings_with_an_owner_a_lock_and_a_check() {
        let data = js(r#"{"settings":[
            {"setting":"Mold temperature","owner":"Setter","lock":"software","frequency":"Each shift"},
            {"setting":"Hold pressure","owner":"Setter","lock":"","frequency":""},
            {"setting":"Screw speed","owner":"","lock":"fixture","frequency":"Weekly"},
            {"setting":"Cooling time"},
            {"setting":"  ","owner":"Nobody"}
        ]}"#);
        assert_eq!(settings_count(&data, &data), Some(4.0));
        assert_eq!(with_owner(&data, &data), Some(50.0));
        assert_eq!(with_lock(&data, &data), Some(50.0));
        assert_eq!(with_check(&data, &data), Some(50.0));
        assert_eq!(fully_locked(&data, &data), Some(25.0));
        let empty = js(r#"{"settings":[{},{}]}"#);
        assert_eq!(with_owner(&empty, &empty), None);
        assert_eq!(settings_count(&empty, &empty), Some(0.0));
    }

    #[test]
    fn a_new_lock_plan_takes_the_control_plan_first_then_the_matrix() {
        let plan = r#"{"kind":"control-plan","data":{"part":"Press 4","rows":[
            {"step":"Mold","characteristic":"Barrel temperature","spec":"210 ± 3 °C","owner":"Setter","reaction":"Stop and reset"},
            {"step":"Mold","characteristic":""}
        ]}}"#;
        let matrix = r#"{"kind":"ce-matrix","data":{"outputs":[{"output":"Short shots","weight":10}],
            "inputs":[{"step":"Dry","input":"Dryer dew point","s1":9},{"step":"Mold","input":"Vent depth","s1":1}]}}"#;
        let seed = seed_lock_plan(&workspace(&format!("{plan},{matrix}")));
        assert_eq!(text(seed.get("process")), Some("Press 4"));
        let rows = array(seed.get("settings")).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(text(rows[0].get("setting")), Some("Barrel temperature"));
        assert_eq!(text(rows[0].get("tolerance")), Some("210 ± 3 °C"));
        assert_eq!(text(rows[0].get("reaction")), Some("Stop and reset"));
        let from_matrix = seed_lock_plan(&workspace(matrix));
        let first = &array(from_matrix.get("settings")).unwrap()[0];
        assert_eq!((text(first.get("setting")), text(first.get("step"))), (Some("Dryer dew point"), Some("Dry")));
        assert_eq!(array(seed_lock_plan(&workspace("")).get("settings")).unwrap().len(), 3);
    }

    #[test]
    fn certification_starts_production_only_when_every_applicable_item_is_ready() {
        let data = js(r#"{"items":[
            {"area":"equipment","item":"Gauges calibrated","status":"ready"},
            {"area":"equipment","item":"Spare heater bands","status":"na"},
            {"area":"people","item":"Operators trained","status":"not-ready"},
            {"area":"method","item":"Work instruction posted"},
            {"area":"materials"}
        ]}"#);
        assert_eq!(readiness(&data, None), Some(100.0 / 3.0));
        assert_eq!(readiness(&data, Some("equipment")), Some(100.0));
        assert_eq!(readiness(&data, Some("people")), Some(0.0));
        assert_eq!(readiness(&data, Some("materials")), None);
        assert_eq!(not_ready(&data, &data), Some(2.0));
        assert_eq!(may_start(&data, &data), Some(0.0));
        let ready = js(r#"{"items":[{"area":"equipment","item":"Gauges","status":"ready"},{"area":"people","item":"x","status":"na"}]}"#);
        assert_eq!(may_start(&ready, &ready), Some(1.0));
        assert_eq!(may_start(&js(r#"{"items":[{"area":"people"}]}"#), &Js::Null), None);
        let seed = seed_certification(&Js::Null);
        let areas: Vec<_> = array(seed.get("items")).unwrap().iter().map(|row| text(row.get("area")).unwrap().to_owned()).collect();
        assert_eq!(areas, AREAS.iter().map(|(area, _)| (*area).to_owned()).collect::<Vec<_>>());
    }
}
