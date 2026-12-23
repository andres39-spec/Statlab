//! The workspace's Maps tools: the process map with swimlanes, the value stream map and the data
//! collection plan.

use super::super::{Words, num, rows, txt};
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted};
use crate::json::Js;

// ---------------------------------------------------------------------------------------------
// Process map

/// The kinds of step a process map draws, each with its own shape.
pub const STEP_KINDS: &[(&str, Words)] = &[
    ("terminal", Words::new("Start or end", "Inicio o fin")),
    ("task", Words::new("Task", "Tarea")),
    ("decision", Words::new("Decision", "Decisión")),
    ("wait", Words::new("Wait", "Espera")),
    ("inspection", Words::new("Inspection", "Inspección")),
    ("transport", Words::new("Transport", "Traslado")),
];

/// A step's following steps, from text such as "3, 5" or "4; 7": every number in it, in order.
pub fn next_steps(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|part| part.trim_matches('.').parse::<f64>().ok())
        .filter(|x| x.is_finite())
        .collect()
}

/// Whether a process map's row holds a step: a description or a kind.
fn is_step(row: &Js) -> bool {
    !txt(row, "description").trim().is_empty() || !txt(row, "kind").is_empty()
}

fn step_count(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "steps").iter().filter(|row| is_step(row)).count() as f64)
}

/// A step's time when it is 0 or more; a negative time is invalid, flagged and not added.
fn step_time(row: &Js) -> Option<f64> {
    num(row, "time").filter(|x| *x >= 0.0)
}

/// The sum of the steps' times, or `None` when no step has one.
fn total_time(data: &Js, _: &Js) -> Option<f64> {
    let times: Vec<f64> = rows(data, "steps").iter().filter_map(step_time).collect();
    (!times.is_empty()).then(|| times.iter().sum())
}

/// The sum of the times of the steps that add value.
fn value_adding_time(data: &Js, _: &Js) -> Option<f64> {
    total_time(data, data)?;
    Some(
        rows(data, "steps")
            .iter()
            .filter(|row| matches!(row.get("valueAdding"), Some(Js::Bool(true))))
            .filter_map(step_time)
            .sum(),
    )
}

/// The value-adding time's share of the total, in percent.
fn value_adding_share(data: &Js, _: &Js) -> Option<f64> {
    let total = total_time(data, data)?;
    (total > 0.0).then(|| 100.0 * value_adding_time(data, data).unwrap_or(0.0) / total)
}

/// The process map's totals, for its drawing: steps, total time, value-adding time and share.
pub fn process_totals(data: &Js) -> (usize, Option<f64>, Option<f64>, Option<f64>) {
    (step_count(data, data).unwrap_or(0.0) as usize, total_time(data, data), value_adding_time(data, data), value_adding_share(data, data))
}

// ---------------------------------------------------------------------------------------------
// Value stream map

/// Takt time: the available time a day over the customer's demand a day, in seconds a unit.
pub fn takt(data: &Js, _: &Js) -> Option<f64> {
    let (available, demand) = (num(data, "available")?, num(data, "demand")?);
    (demand > 0.0 && available >= 0.0).then(|| available / demand)
}

/// An inventory in days of demand: as typed when the map counts inventory in days, else its units
/// over the demand a day.
fn days_of(inventory: Option<f64>, data: &Js) -> Option<f64> {
    let inventory = inventory?;
    if txt(data, "inventoryIn") == "days" {
        return Some(inventory);
    }
    let demand = num(data, "demand")?;
    (demand > 0.0).then(|| inventory / demand)
}

/// The inventory waiting before a process box, in days.
pub fn inventory_days(row: &Js, data: &Js) -> Option<f64> {
    days_of(num(row, "inventory"), data)
}

/// A box's cycle time as a share of takt time, in percent: above 100 it cannot keep up.
fn takt_share(row: &Js, data: &Js) -> Option<f64> {
    let (cycle, takt) = (num(row, "cycle")?, takt(data, data)?);
    (takt > 0.0).then(|| 100.0 * cycle / takt)
}

/// The days of inventory in the stream: before every box and the finished goods.
pub fn stream_inventory_days(data: &Js, _: &Js) -> Option<f64> {
    let days: Vec<f64> =
        rows(data, "steps").iter().filter_map(|row| inventory_days(row, data)).chain(days_of(num(data, "finished"), data)).collect();
    (!days.is_empty()).then(|| days.iter().sum())
}

/// The process time: the sum of the boxes' cycle times, in seconds.
pub fn process_time(data: &Js, _: &Js) -> Option<f64> {
    let cycles: Vec<f64> = rows(data, "steps").iter().filter_map(|row| num(row, "cycle")).collect();
    (!cycles.is_empty()).then(|| cycles.iter().sum())
}

/// The lead time in days: the days of inventory plus the process time, counted in working days of
/// the available time.
pub fn lead_time(data: &Js, _: &Js) -> Option<f64> {
    let available = num(data, "available").filter(|x| *x > 0.0)?;
    let inventory = stream_inventory_days(data, data).unwrap_or(0.0);
    let process = process_time(data, data);
    if process.is_none() && stream_inventory_days(data, data).is_none() {
        return None;
    }
    Some(inventory + process.unwrap_or(0.0) / available)
}

/// The process cycle efficiency: the process time's share of the lead time, in percent.
pub fn cycle_efficiency(data: &Js, _: &Js) -> Option<f64> {
    let (process, lead, available) = (process_time(data, data)?, lead_time(data, data)?, num(data, "available")?);
    (lead > 0.0).then(|| 100.0 * process / (lead * available))
}

// ---------------------------------------------------------------------------------------------
// Data collection plan

fn measure_count(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "measures").iter().filter(|row| !txt(row, "measure").trim().is_empty()).count() as f64)
}

fn measures_accepted(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "measures").iter().filter(|row| !txt(row, "measure").trim().is_empty() && txt(row, "msa") == "accepted").count() as f64)
}

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "process-map",
        name: Words::new("Process map", "Mapa del proceso"),
        family: super::Family::Maps,
        purpose: Words::new(
            "Draws the process step by step in swimlanes, one for each person or area, with its decisions, waits, checks and moves, so the team sees who does what, where work waits and how little of the time adds value.",
            "Dibuja el proceso paso a paso en carriles, uno por persona o área, con sus decisiones, esperas, revisiones y traslados, para que el equipo vea quién hace qué, dónde se detiene el trabajo y qué poco del tiempo agrega valor.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("process", "Process", "Proceso", FieldKind::Text),
                    field("starts", "Starts when", "Empieza cuando", FieldKind::Text),
                    field("ends", "Ends when", "Termina cuando", FieldKind::Text),
                    hinted(
                        "timeUnit",
                        "Time unit",
                        "Unidad de tiempo",
                        FieldKind::Text,
                        Words::new(
                            "The unit of every step's time: seconds, minutes, hours or days.",
                            "La unidad del tiempo de cada paso: segundos, minutos, horas o días.",
                        ),
                    ),
                ],
            },
            Section::Table(TableDef {
                key: "lanes",
                label: Words::new("Swimlanes", "Carriles"),
                columns: &[
                    field("lane", "Lane (person, role or area)", "Carril (persona, puesto o área)", FieldKind::Text),
                    field("notes", "Notes", "Notas", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Table(TableDef {
                key: "steps",
                label: Words::new("Steps", "Pasos"),
                columns: &[
                    field("step", "Step number", "Número de paso", FieldKind::Number),
                    field("lane", "Lane", "Carril", FieldKind::Text),
                    field("kind", "Kind", "Tipo", FieldKind::Choice(STEP_KINDS)),
                    field("description", "Description", "Descripción", FieldKind::Text),
                    hinted(
                        "next",
                        "Next step(s)",
                        "Paso(s) siguiente(s)",
                        FieldKind::Text,
                        Words::new(
                            "The numbers of the steps that follow, as 3, 5 after a decision; blank for the next step in order.",
                            "Los números de los pasos que siguen, como 3, 5 después de una decisión; en blanco para el siguiente paso en orden.",
                        ),
                    ),
                    hinted(
                        "valueAdding",
                        "Adds value",
                        "Agrega valor",
                        FieldKind::Check,
                        Words::new(
                            "Ticked when the step changes the product or service in a way the customer would pay for, and is done right the first time.",
                            "Marcado cuando el paso cambia el producto o servicio de una forma por la que el cliente pagaría, y se hace bien a la primera.",
                        ),
                    ),
                    field("time", "Time", "Tiempo", FieldKind::Number).checked(super::zero_or_more),
                ],
                start_rows: 5,
                totals: &[
                    (Words::new("Steps", "Pasos"), step_count),
                    (Words::new("Total time", "Tiempo total"), total_time),
                    (Words::new("Value-adding time", "Tiempo que agrega valor"), value_adding_time),
                    (Words::new("Value-adding share (%)", "Porción que agrega valor (%)"), value_adding_share),
                ],
            }),
        ],
        seed: None,
        learn: "process-map",
    },
    ToolDef {
        kind: "vsm",
        name: Words::new("Value stream map", "Mapa de la cadena de valor"),
        family: super::Family::Maps,
        purpose: Words::new(
            "Follows one product family from order to shipment: the takt time the customer sets, each process with its cycle time, changeover and uptime, and the inventory between them, adding up the lead time and how little of it is work.",
            "Sigue a una familia de productos desde el pedido hasta el envío: el takt que marca el cliente, cada proceso con su tiempo de ciclo, cambio de modelo y disponibilidad, y el inventario entre ellos, sumando el tiempo de entrega y qué poco de él es trabajo.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("The customer", "El cliente")),
                fields: &[
                    field("product", "Product family", "Familia de productos", FieldKind::Text),
                    field("customer", "Customer", "Cliente", FieldKind::Text),
                    field("demand", "Demand (units a day)", "Demanda (unidades al día)", FieldKind::Number),
                    hinted(
                        "available",
                        "Available time (seconds a day)",
                        "Tiempo disponible (segundos al día)",
                        FieldKind::Number,
                        Words::new(
                            "The working time a day less breaks, in seconds: two shifts of 8 hours less two 30-minute breaks is 54,000.",
                            "El tiempo de trabajo al día menos descansos, en segundos: dos turnos de 8 horas menos dos descansos de 30 minutos son 54,000.",
                        ),
                    ),
                    field("takt", "Takt time (seconds a unit)", "Takt (segundos por unidad)", FieldKind::Computed(takt)),
                    field(
                        "inventoryIn",
                        "Inventory counted in",
                        "Inventario contado en",
                        FieldKind::Choice(&[
                            ("units", Words::new("Units", "Unidades")),
                            ("days", Words::new("Days of demand", "Días de demanda")),
                        ]),
                    ),
                    field("finished", "Finished goods waiting to ship", "Producto terminado en espera de envío", FieldKind::Number),
                ],
            },
            Section::Table(TableDef {
                key: "steps",
                label: Words::new("Processes, in order", "Procesos, en orden"),
                columns: &[
                    field("process", "Process", "Proceso", FieldKind::Text),
                    field("inventory", "Inventory before it", "Inventario antes de él", FieldKind::Number),
                    field("inventoryDays", "Inventory, days", "Inventario, días", FieldKind::Computed(inventory_days)),
                    field("cycle", "Cycle time (s)", "Tiempo de ciclo (s)", FieldKind::Number),
                    field("taktShare", "Cycle time, % of takt", "Tiempo de ciclo, % del takt", FieldKind::Computed(takt_share)),
                    field("changeover", "Changeover (min)", "Cambio de modelo (min)", FieldKind::Number),
                    field("uptime", "Uptime (%)", "Disponibilidad (%)", FieldKind::Number),
                    field("operators", "Operators", "Operadores", FieldKind::Number),
                    field("notes", "Notes", "Notas", FieldKind::Text),
                ],
                start_rows: 4,
                totals: &[
                    (Words::new("Inventory, days", "Inventario, días"), stream_inventory_days),
                    (Words::new("Process time (s)", "Tiempo de proceso (s)"), process_time),
                    (Words::new("Lead time (days)", "Tiempo de entrega (días)"), lead_time),
                    (Words::new("Process cycle efficiency (%)", "Eficiencia del ciclo del proceso (%)"), cycle_efficiency),
                ],
            }),
        ],
        seed: None,
        learn: "value-stream-map",
    },
    ToolDef {
        kind: "data-collection",
        name: Words::new("Data collection plan", "Plan de recolección de datos"),
        family: super::Family::Maps,
        purpose: Words::new(
            "Says what to measure and how before anyone collects data: each measure's operational definition, its type, where and with what gauge, how many and how often, who records it and how, and whether its measurement system has been checked.",
            "Dice qué medir y cómo antes de que alguien recoja datos: la definición operativa de cada medida, su tipo, dónde y con qué instrumento, cuántos y cada cuándo, quién la registra y cómo, y si su sistema de medición ya se revisó.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    hinted(
                        "question",
                        "Question the data answer",
                        "Pregunta que responden los datos",
                        FieldKind::LongText,
                        Words::new(
                            "What the team wants to learn, such as how large the scrap is on each shift.",
                            "Lo que el equipo quiere saber, como de qué tamaño es el desperdicio en cada turno.",
                        ),
                    ),
                    field("start", "Collection starts", "Inicio de la recolección", FieldKind::Date),
                    field("end", "Collection ends", "Fin de la recolección", FieldKind::Date),
                ],
            },
            Section::Table(TableDef {
                key: "measures",
                label: Words::new("Measures", "Medidas"),
                columns: &[
                    field("measure", "What to measure", "Qué medir", FieldKind::Text),
                    hinted(
                        "definition",
                        "Operational definition",
                        "Definición operativa",
                        FieldKind::Text,
                        Words::new(
                            "Exactly what counts and how it is read, so two people record the same thing.",
                            "Exactamente qué cuenta y cómo se lee, para que dos personas registren lo mismo.",
                        ),
                    ),
                    field(
                        "type",
                        "Data type",
                        "Tipo de dato",
                        FieldKind::Choice(&[
                            ("continuous", Words::new("Continuous (a measurement)", "Continuo (una medición)")),
                            ("count", Words::new("Count", "Conteo")),
                            ("attribute", Words::new("Attribute (pass or fail, a category)", "Atributo (pasa o no pasa, una categoría)")),
                        ]),
                    ),
                    field("where", "Where", "Dónde", FieldKind::Text),
                    field("gauge", "How (gauge or method)", "Cómo (instrumento o método)", FieldKind::Text),
                    field("sampleSize", "Sample size", "Tamaño de muestra", FieldKind::Number),
                    field("frequency", "How often", "Cada cuándo", FieldKind::Text),
                    field("who", "Who", "Quién", FieldKind::Text),
                    field("recorded", "How it is recorded", "Cómo se registra", FieldKind::Text),
                    field(
                        "msa",
                        "Measurement system",
                        "Sistema de medición",
                        FieldKind::Choice(&[
                            ("not-checked", Words::new("Not checked yet", "Aún sin revisar")),
                            ("planned", Words::new("Study planned", "Estudio planeado")),
                            ("accepted", Words::new("Accepted", "Aceptado")),
                            ("marginal", Words::new("Marginal", "Marginal")),
                            ("rejected", Words::new("Not acceptable", "No aceptable")),
                        ]),
                    ),
                ],
                start_rows: 3,
                totals: &[
                    (Words::new("Measures", "Medidas"), measure_count),
                    (Words::new("With an accepted measurement system", "Con un sistema de medición aceptado"), measures_accepted),
                ],
            }),
        ],
        seed: None,
        learn: "data-collection-plan",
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
    fn next_steps_reads_every_number() {
        assert_eq!(next_steps("3, 5"), vec![3.0, 5.0]);
        assert_eq!(next_steps("4;7 y 9"), vec![4.0, 7.0, 9.0]);
        assert_eq!(next_steps("2.5."), vec![2.5]);
        assert!(next_steps("").is_empty() && next_steps("end").is_empty());
    }

    #[test]
    fn a_process_map_adds_up_its_time() {
        // Times 2 + 10 + 3 + 5 = 20 (the blank time is left out); the value-adding steps take
        // 10 + 5 = 15, so 15 / 20 = 75%. Five rows hold a step; the empty row does not.
        let data = js(r#"{"steps":[
            {"step":1,"kind":"terminal","description":"Order in","time":2,"valueAdding":false},
            {"step":2,"kind":"task","description":"Cut","time":10,"valueAdding":true},
            {"step":3,"kind":"wait","description":"Queue","time":3},
            {"step":4,"kind":"task","description":"Weld","time":5,"valueAdding":true},
            {"step":5,"kind":"terminal","description":"Ship","time":null},
            {"step":null,"kind":"","description":"","time":null}]}"#);
        assert_eq!(step_count(&data, &data), Some(5.0));
        assert_eq!(total_time(&data, &data), Some(20.0));
        assert_eq!(value_adding_time(&data, &data), Some(15.0));
        assert_eq!(value_adding_share(&data, &data), Some(75.0));
        assert_eq!(process_totals(&data), (5, Some(20.0), Some(15.0), Some(75.0)));
        let none = js(r#"{"steps":[{"description":"Cut"}]}"#);
        assert_eq!(total_time(&none, &none), None);
        assert_eq!(value_adding_share(&none, &none), None);
        let zero = js(r#"{"steps":[{"description":"Cut","time":0}]}"#);
        assert_eq!(value_adding_share(&zero, &zero), None, "no share of no time");
        // A negative time is invalid: flagged and not added, 10 + 5 = 15 of which 10 adds value.
        let negative = js(r#"{"steps":[{"description":"Cut","time":10,"valueAdding":true},{"description":"Typo","time":-4,"valueAdding":true},{"description":"Wait","time":5}]}"#);
        assert_eq!(process_totals(&negative), (3, Some(15.0), Some(10.0), Some(100.0 * 10.0 / 15.0)));
        let def = crate::workspace::tool("process-map").unwrap();
        let flagged: Vec<(&str, usize)> =
            crate::workspace::invalid_entries(def, &negative).iter().map(|e| (e.field.key, e.table.unwrap().1)).collect();
        assert_eq!(flagged, [("time", 1)]);
    }

    /// A small stream: 400 units a day in 54,000 s (two shifts of 7.5 h), so takt is
    /// 54,000 / 400 = 135 s. Inventory of 2,000, 1,200 and 800 units before cutting, welding and
    /// assembly is 5, 3 and 2 days, and 1,600 finished units 4 days: 14 days in all. The cycle times
    /// 40 + 90 + 120 = 250 s add 250 / 54,000 = 0.00462963 days, so the lead time is
    /// 14.00462963 days, 756,250 s of working time, and the process cycle efficiency
    /// 100 × 250 / 756,250 = 0.0330578512%.
    fn stream() -> Js {
        js(r#"{"demand":400,"available":54000,"inventoryIn":"units","finished":1600,"steps":[
            {"process":"Cut","inventory":2000,"cycle":40},
            {"process":"Weld","inventory":1200,"cycle":90},
            {"process":"Assemble","inventory":800,"cycle":120},
            {"process":"","inventory":null,"cycle":null}]}"#)
    }

    #[test]
    fn a_value_stream_gives_takt_lead_time_and_efficiency() {
        let data = stream();
        let steps = rows(&data, "steps");
        assert_eq!(takt(&data, &data), Some(135.0));
        assert_eq!(steps.iter().map(|row| inventory_days(row, &data)).collect::<Vec<_>>(), [Some(5.0), Some(3.0), Some(2.0), None]);
        // Cycle time over takt: 40 / 135 = 29.63%, 90 / 135 = 66.67%, 120 / 135 = 88.89%.
        let shares: Vec<f64> = steps.iter().filter_map(|row| takt_share(row, &data)).collect();
        assert_eq!(shares.len(), 3);
        assert!((shares[0] - 29.629_629_629_6).abs() < 1e-9 && (shares[1] - 66.666_666_666_7).abs() < 1e-9);
        assert!((shares[2] - 88.888_888_888_9).abs() < 1e-9);
        assert_eq!(stream_inventory_days(&data, &data), Some(14.0));
        assert_eq!(process_time(&data, &data), Some(250.0));
        let lead = lead_time(&data, &data).unwrap();
        assert!((lead - 14.004_629_629_63).abs() < 1e-10, "{lead}");
        let pce = cycle_efficiency(&data, &data).unwrap();
        assert!((pce - 0.033_057_851_24).abs() < 1e-11, "{pce}");
    }

    #[test]
    fn a_value_stream_can_count_inventory_in_days() {
        // In days, the inventory is taken as typed: 1.5 + 0.5 = 2 days, and 2 finished, 4 in all.
        let data = js(r#"{"demand":0,"available":28800,"inventoryIn":"days","finished":2,"steps":[
            {"process":"Mold","inventory":1.5,"cycle":30},{"process":"Pack","inventory":0.5,"cycle":15}]}"#);
        assert_eq!(takt(&data, &data), None, "no demand, no takt");
        assert_eq!(stream_inventory_days(&data, &data), Some(4.0));
        // 45 s of process time is 45 / 28,800 = 0.0015625 days: lead time 4.0015625 days,
        // PCE 100 × 45 / (4.0015625 × 28,800) = 100 × 45 / 115,245 = 0.0390472472%.
        assert_eq!(lead_time(&data, &data), Some(4.0015625));
        assert!((cycle_efficiency(&data, &data).unwrap() - 0.039_047_247_17).abs() < 1e-11);
        let empty = js(r#"{"available":28800,"steps":[]}"#);
        assert_eq!(lead_time(&empty, &empty), None);
        let unknown = js(r#"{"steps":[{"cycle":5}]}"#);
        assert_eq!(lead_time(&unknown, &unknown), None, "no available time, no working days");
    }

    #[test]
    fn a_data_collection_plan_counts_its_measures() {
        // Three measures named (the blank row is not one), one of them accepted.
        let data = js(r#"{"measures":[
            {"measure":"Diameter","msa":"accepted"},{"measure":"Scrap count","msa":"planned"},
            {"measure":"Finish","msa":""},{"measure":" ","msa":"accepted"}]}"#);
        assert_eq!(measure_count(&data, &data), Some(3.0));
        assert_eq!(measures_accepted(&data, &data), Some(1.0));
    }
}
