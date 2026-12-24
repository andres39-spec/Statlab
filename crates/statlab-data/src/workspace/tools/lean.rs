//! The workspace's lean tools: line balancing, quick changeover (SMED), kanban and supermarket sizing,
//! the 5S audit, standard work and the standard work combination chart. Each works out its numbers
//! from what the person types (takt time, the stations' loads, the changeover before and after, the
//! number of kanbans, the audit's scores, the cycle time against takt), and the functions that do it
//! are public, so the drawings in statlab-report use the very same numbers.

use std::collections::HashMap;
use std::rc::Rc;

use super::super::{Memo, Words, data_of, fingerprint, num, remember, rows, txt};
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted};
use crate::json::Js;

fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn text_value(value: &str) -> Js {
    Js::String(value.to_owned())
}

fn number_value(value: Option<f64>) -> Js {
    value.map_or(Js::Null, Js::Number)
}

/// A count that must be whole, rounded up; a value within rounding of a whole number is that number,
/// so 100 × 2 × 1.1 / 20 (11.000000000000002 in doubles) needs 11 kanbans, not 12.
pub fn round_up(x: f64) -> f64 {
    let whole = x.round();
    if (x - whole).abs() <= 1e-9 * whole.abs().max(1.0) { whole } else { x.ceil() }
}

/// A number typed in a row that is 0 or more.
fn non_negative(row: &Js, key: &str) -> Option<f64> {
    num(row, key).filter(|x| *x >= 0.0)
}

/// A number more than 0, such as a container's quantity.
pub fn positive_number(x: f64, _: &Js) -> bool {
    x > 0.0
}

/// A number typed in a row that is more than 0.
fn positive(row: &Js, key: &str) -> Option<f64> {
    num(row, key).filter(|x| *x > 0.0)
}

/// A sum over rows of the values that are there; `None` when none is.
fn sum_some(values: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    values.flatten().fold(None, |sum, x| Some(sum.unwrap_or(0.0) + x))
}

/// A time unit typed in the tool, for labels ("s", "min"), or "".
pub fn time_unit(data: &Js) -> &str {
    txt(data, "unit").trim()
}

const UNIT: super::FieldDef = hinted(
    "unit",
    "Time unit",
    "Unidad de tiempo",
    FieldKind::Text,
    Words::new(
        "Such as s or min; every time in this tool is in this unit.",
        "Como s o min; todos los tiempos de esta herramienta están en esta unidad.",
    ),
);

// ---- Line balancing ------------------------------------------------------------------------------

/// Takt time: the available time over the demand, the pace that meets demand exactly.
pub fn takt(data: &Js, _: &Js) -> Option<f64> {
    Some(positive(data, "available")? / positive(data, "demand")?)
}

/// The work content: every element's time.
fn work_content(data: &Js, _: &Js) -> Option<f64> {
    sum_some(rows(data, "elements").iter().map(|row| non_negative(row, "time")))
}

/// A station's name as the elements are matched to it: trimmed, and the same in any case.
fn station_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Each station's time, the elements assigned to it added up, in the order the stations first
/// appear among the elements; elements with no station are left out.
pub fn station_times(data: &Js) -> Vec<(String, f64)> {
    station_totals(data).0.clone()
}

/// Each station's name and time ([`station_times`]) and where each station's key is among them,
/// worked out once for the data and kept for the next row asked about it.
type StationTotals = (Vec<(String, f64)>, HashMap<String, usize>);

thread_local! {
    static STATIONS: Memo<StationTotals> = const { std::cell::RefCell::new(None) };
}

fn station_totals(data: &Js) -> Rc<StationTotals> {
    remember(&STATIONS, fingerprint(data, &[], "elements", &["station", "time"]), || {
        let mut stations: Vec<(String, f64)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        for row in rows(data, "elements") {
            let name = txt(row, "station").trim();
            if name.is_empty() {
                continue;
            }
            let time = non_negative(row, "time").unwrap_or(0.0);
            match index.get(&station_key(name)) {
                Some(&at) => stations[at].1 += time,
                None => {
                    index.insert(station_key(name), stations.len());
                    stations.push((name.to_owned(), time));
                }
            }
        }
        (stations, index)
    })
}

/// A station's time in the stations table: the elements whose station is this one (0 when none is).
fn station_time(row: &Js, data: &Js) -> Option<f64> {
    let key = station_key(txt(row, "station"));
    if key.is_empty() {
        return None;
    }
    let totals = station_totals(data);
    Some(totals.1.get(&key).map_or(0.0, |&at| totals.0[at].1))
}

/// A station's time as a share of takt time, in percent: above 100 it cannot keep up.
fn station_load(row: &Js, data: &Js) -> Option<f64> {
    Some(100.0 * station_time(row, data)? / takt(data, data)?)
}

/// The fewest stations that could do the work within takt time: ⌈work content / takt⌉.
fn min_stations(data: &Js, _: &Js) -> Option<f64> {
    Some(round_up(work_content(data, data)? / takt(data, data)?))
}

fn stations_used(data: &Js, _: &Js) -> Option<f64> {
    let count = station_times(data).len();
    (count > 0).then_some(count as f64)
}

/// The bottleneck: the station with the longest time, the line's own cycle time; the first such
/// station when two tie.
pub fn bottleneck(data: &Js) -> Option<(String, f64)> {
    station_times(data).into_iter().fold(None, |best, (name, time)| match best {
        Some((_, longest)) if longest >= time => best,
        _ => Some((name, time)),
    })
}

fn bottleneck_time(data: &Js, _: &Js) -> Option<f64> {
    bottleneck(data).map(|(_, time)| time)
}

fn bottleneck_load(data: &Js, _: &Js) -> Option<f64> {
    Some(100.0 * bottleneck_time(data, data)? / takt(data, data)?)
}

/// The line's balance efficiency, in percent: the stations' work over the stations times the
/// bottleneck's time, Σt / (n · t_max). 100% when every station is as busy as the bottleneck.
fn balance_efficiency(data: &Js, _: &Js) -> Option<f64> {
    let stations = station_times(data);
    let longest = bottleneck_time(data, data).filter(|t| *t > 0.0)?;
    let work: f64 = stations.iter().map(|(_, time)| time).sum();
    Some(100.0 * work / (stations.len() as f64 * longest))
}

// ---- Quick changeover (SMED) ---------------------------------------------------------------------

const TYPES: &[(&str, Words)] = &[
    ("internal", Words::new("Internal (machine stopped)", "Interna (máquina parada)")),
    ("external", Words::new("External (machine running)", "Externa (máquina en marcha)")),
];

const NEW_TYPES: &[(&str, Words)] = &[
    ("internal", Words::new("Internal (machine stopped)", "Interna (máquina parada)")),
    ("external", Words::new("External (machine running)", "Externa (máquina en marcha)")),
    ("removed", Words::new("Removed", "Eliminada")),
];

/// The changeover's time before and after the improvement, internal and external.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Changeover {
    pub internal_before: f64,
    pub external_before: f64,
    pub internal_after: f64,
    pub external_after: f64,
    /// Whether any activity has a type and a time.
    pub any: bool,
}

/// The changeover's totals. An activity counts before by its type and time; after by its new type
/// and new time, each taken from before when left blank, and not at all when removed.
pub fn changeover(data: &Js) -> Changeover {
    let mut totals = Changeover::default();
    for row in rows(data, "activities") {
        let kind = txt(row, "type");
        let Some(time) = non_negative(row, "time") else { continue };
        if kind.is_empty() {
            continue;
        }
        totals.any = true;
        match kind {
            "internal" => totals.internal_before += time,
            _ => totals.external_before += time,
        }
        let new_kind = match txt(row, "newType") {
            "" => kind,
            other => other,
        };
        let new_time = non_negative(row, "newTime").unwrap_or(time);
        match new_kind {
            "internal" => totals.internal_after += new_time,
            "external" => totals.external_after += new_time,
            _ => {}
        }
    }
    totals
}

fn internal_before(data: &Js, _: &Js) -> Option<f64> {
    let totals = changeover(data);
    totals.any.then_some(totals.internal_before)
}

fn external_before(data: &Js, _: &Js) -> Option<f64> {
    let totals = changeover(data);
    totals.any.then_some(totals.external_before)
}

fn internal_after(data: &Js, _: &Js) -> Option<f64> {
    let totals = changeover(data);
    totals.any.then_some(totals.internal_after)
}

fn external_after(data: &Js, _: &Js) -> Option<f64> {
    let totals = changeover(data);
    totals.any.then_some(totals.external_after)
}

/// The changeover (the machine stopped) cut by the improvement, in percent of before.
fn changeover_reduction(data: &Js, _: &Js) -> Option<f64> {
    let totals = changeover(data);
    (totals.any && totals.internal_before > 0.0).then(|| 100.0 * (totals.internal_before - totals.internal_after) / totals.internal_before)
}

// ---- Kanban and supermarket sizing ---------------------------------------------------------------

/// A part's kanbans: ⌈daily demand · lead time in days · (1 + safety %) / container quantity⌉.
fn kanbans(row: &Js, _: &Js) -> Option<f64> {
    let demand = non_negative(row, "demand")?;
    let lead = non_negative(row, "leadTime")?;
    let container = positive(row, "container")?;
    // A blank safety stock is 0; a negative one is invalid, flagged, and gives no count.
    let safety = match num(row, "safety") {
        Some(safety) if safety < 0.0 => return None,
        Some(safety) => safety,
        None => 0.0,
    };
    Some(round_up(demand * lead * (1.0 + safety / 100.0) / container))
}

/// The most of a part the supermarket holds: every kanban full.
fn max_inventory(row: &Js, data: &Js) -> Option<f64> {
    Some(kanbans(row, data)? * positive(row, "container")?)
}

fn total_kanbans(data: &Js, _: &Js) -> Option<f64> {
    sum_some(rows(data, "parts").iter().map(|row| kanbans(row, data)))
}

fn total_inventory(data: &Js, _: &Js) -> Option<f64> {
    sum_some(rows(data, "parts").iter().map(|row| max_inventory(row, data)))
}

// ---- 5S audit ------------------------------------------------------------------------------------
//
// The questions are StatLab's own, written for this tool; they follow the usual meaning of each S
// and copy no published audit form.

/// The five S: each one's key prefix in the audit, its column in the rounds table and its name.
pub const FIVE_S: [(&str, &str, Words); 5] = [
    ("sort", "sort", Words::new("Sort", "Clasificar")),
    ("order", "order", Words::new("Set in order", "Ordenar")),
    ("shine", "shine", Words::new("Shine", "Limpiar")),
    ("standardize", "standardize", Words::new("Standardize", "Estandarizar")),
    ("sustain", "sustain", Words::new("Sustain", "Mantener")),
];

const SCALE: Words = Words::new(
    "0 not at all, 1 a little, 2 partly, 3 mostly, 4 fully and every time.",
    "0 nada, 1 poco, 2 en parte, 3 casi siempre, 4 por completo y siempre.",
);

/// A 5S answer: a whole number from 0 to 4.
pub fn score_0_to_4(x: f64, _: &Js) -> bool {
    x.fract() == 0.0 && (0.0..=4.0).contains(&x)
}

const fn question(key: &'static str, en: &'static str, es: &'static str) -> super::FieldDef {
    hinted(key, en, es, FieldKind::Number, SCALE).checked(score_0_to_4)
}

/// One S's answered questions: their points and how many, or `None` when an answer is not a whole
/// number from 0 to 4, which is flagged as invalid rather than read as unanswered.
fn s_points(data: &Js, prefix: &str) -> Option<(f64, usize)> {
    let mut points = 0.0;
    let mut answered = 0;
    for k in 1..=4 {
        if let Some(score) = num(data, &format!("{prefix}{k}")) {
            if !score_0_to_4(score, data) {
                return None;
            }
            points += score;
            answered += 1;
        }
    }
    Some((points, answered))
}

/// One S's score in percent: its answered questions' points over the largest possible, 4 each.
/// `None` when none is answered, or when an answer is invalid.
pub fn s_score(data: &Js, prefix: &str) -> Option<f64> {
    let (points, answered) = s_points(data, prefix)?;
    (answered > 0).then(|| 100.0 * points / (4.0 * answered as f64))
}

/// The audit's overall score in percent: every answered question's points over the largest possible
/// (4 for each answered question), so with all twenty answered it is the total of 80. `None` when
/// nothing is answered or an answer is invalid.
pub fn overall_score(data: &Js) -> Option<f64> {
    let (mut points, mut answered) = (0.0, 0);
    for (prefix, _, _) in FIVE_S {
        let (p, n) = s_points(data, prefix)?;
        points += p;
        answered += n;
    }
    (answered > 0).then(|| 100.0 * points / (4.0 * answered as f64))
}

fn sort_score(data: &Js, _: &Js) -> Option<f64> {
    s_score(data, "sort")
}

fn order_score(data: &Js, _: &Js) -> Option<f64> {
    s_score(data, "order")
}

fn shine_score(data: &Js, _: &Js) -> Option<f64> {
    s_score(data, "shine")
}

fn standardize_score(data: &Js, _: &Js) -> Option<f64> {
    s_score(data, "standardize")
}

fn sustain_score(data: &Js, _: &Js) -> Option<f64> {
    s_score(data, "sustain")
}

fn overall(data: &Js, _: &Js) -> Option<f64> {
    overall_score(data)
}

/// A round's overall score: the mean of its five S that were recorded, each S worth the same, as
/// each has four questions; `None` when a percentage is outside 0 to 100 (flagged as invalid).
fn round_overall(row: &Js, _: &Js) -> Option<f64> {
    let values: Vec<f64> = FIVE_S.iter().filter_map(|(_, column, _)| num(row, column)).collect();
    if values.iter().any(|x| !super::percent_0_to_100(*x, row)) {
        return None;
    }
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

/// A new audit starts from the last one: its area, its rounds and, as one more round, its own scores.
fn seed_five_s(workspace: &Js) -> Js {
    let Some(last) = data_of(workspace, "five-s").pop() else { return object(Vec::new()) };
    let mut rounds = rows(last, "rounds").to_vec();
    if overall_score(last).is_some() {
        let mut cells = vec![("date", text_value(txt(last, "date"))), ("auditor", text_value(txt(last, "auditor")))];
        cells.extend(FIVE_S.iter().map(|(prefix, column, _)| (*column, number_value(s_score(last, prefix)))));
        rounds.push(object(cells));
    }
    object(vec![("area", text_value(txt(last, "area"))), ("rounds", Js::Array(rounds))])
}

// ---- Standard work -------------------------------------------------------------------------------

fn steps_time(data: &Js, _: &Js) -> Option<f64> {
    sum_some(rows(data, "steps").iter().map(|row| non_negative(row, "time")))
}

fn steps_time_vs_takt(data: &Js, _: &Js) -> Option<f64> {
    Some(100.0 * steps_time(data, data)? / positive(data, "takt")?)
}

fn safety_steps(data: &Js, _: &Js) -> Option<f64> {
    let steps = rows(data, "steps");
    (!steps.is_empty()).then(|| steps.iter().filter(|row| matches!(row.get("safety"), Some(Js::Bool(true)))).count() as f64)
}

/// The takt time and time unit of the workspace's last line balance, as a later tool's start.
fn takt_from_balance(workspace: &Js) -> Vec<(&'static str, Js)> {
    match data_of(workspace, "line-balancing").pop() {
        Some(balance) => vec![("unit", text_value(time_unit(balance))), ("takt", number_value(takt(balance, balance)))],
        None => Vec::new(),
    }
}

fn seed_standard_work(workspace: &Js) -> Js {
    object(takt_from_balance(workspace))
}

// ---- Standard work combination chart -------------------------------------------------------------

/// A step of the combination chart on the operator's timeline.
#[derive(Clone, Debug, PartialEq)]
pub struct Combined {
    pub step: String,
    /// When the operator starts it.
    pub start: f64,
    pub manual: f64,
    pub auto: f64,
    pub walk: f64,
}

/// The steps with a time, each starting when the operator has finished the one before and walked
/// on: start₁ = 0, startᵢ₊₁ = startᵢ + manualᵢ + walkᵢ. The machine's automatic time runs from the
/// end of the manual work.
pub fn combination(data: &Js) -> Vec<Combined> {
    let mut start = 0.0;
    let mut steps = Vec::new();
    for row in rows(data, "steps") {
        let (manual, auto, walk) = (non_negative(row, "manual"), non_negative(row, "auto"), non_negative(row, "walk"));
        if manual.is_none() && auto.is_none() && walk.is_none() {
            continue;
        }
        let (manual, auto, walk) = (manual.unwrap_or(0.0), auto.unwrap_or(0.0), walk.unwrap_or(0.0));
        steps.push(Combined { step: txt(row, "step").trim().to_owned(), start, manual, auto, walk });
        start += manual + walk;
    }
    steps
}

/// The operator's time around the loop: every step's manual work and walk, Σ(manual + walk).
pub fn operator_time(data: &Js) -> Option<f64> {
    let steps = combination(data);
    (!steps.is_empty()).then(|| steps.iter().map(|step| step.manual + step.walk).sum())
}

/// The cycle time: the operator's loop, or a machine's own cycle (its loading by hand and its
/// automatic time) when that is longer, since the operator then waits for it:
/// max(Σ(manual + walk), maxᵢ(manualᵢ + autoᵢ)).
pub fn cycle_time(data: &Js) -> Option<f64> {
    let loop_time = operator_time(data)?;
    Some(combination(data).iter().map(|step| step.manual + step.auto).fold(loop_time, f64::max))
}

fn manual_total(data: &Js, _: &Js) -> Option<f64> {
    let steps = combination(data);
    (!steps.is_empty()).then(|| steps.iter().map(|step| step.manual).sum())
}

fn walk_total(data: &Js, _: &Js) -> Option<f64> {
    let steps = combination(data);
    (!steps.is_empty()).then(|| steps.iter().map(|step| step.walk).sum())
}

fn operator(data: &Js, _: &Js) -> Option<f64> {
    operator_time(data)
}

fn cycle(data: &Js, _: &Js) -> Option<f64> {
    cycle_time(data)
}

/// The cycle time less takt time: above 0 the job cannot keep up with demand.
fn cycle_over_takt(data: &Js, _: &Js) -> Option<f64> {
    Some(cycle_time(data)? - positive(data, "takt")?)
}

fn cycle_vs_takt(data: &Js, _: &Js) -> Option<f64> {
    Some(100.0 * cycle_time(data)? / positive(data, "takt")?)
}

/// A combination chart starts from the last standard work sheet (its steps' times as manual work,
/// its takt time and unit), or else from the last line balance's takt time.
fn seed_work_combination(workspace: &Js) -> Js {
    let Some(sheet) = data_of(workspace, "standard-work").pop() else { return object(takt_from_balance(workspace)) };
    let steps = rows(sheet, "steps")
        .iter()
        .map(|row| object(vec![("step", text_value(txt(row, "step"))), ("manual", number_value(non_negative(row, "time")))]))
        .collect();
    object(vec![
        ("job", text_value(txt(sheet, "job"))),
        ("unit", text_value(time_unit(sheet))),
        ("takt", number_value(positive(sheet, "takt"))),
        ("steps", Js::Array(steps)),
    ])
}

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "line-balancing",
        name: Words::new("Line balancing", "Balanceo de línea"),
        family: super::Family::Lean,
        purpose: Words::new(
            "Shares the work among stations so each one finishes within takt time, and shows the bottleneck and how evenly the work is spread.",
            "Reparte el trabajo entre estaciones para que cada una termine dentro del tiempo takt, y muestra el cuello de botella y qué tan pareja queda la carga.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("Demand and takt time", "Demanda y tiempo takt")),
                fields: &[
                    field("line", "Line or cell", "Línea o celda", FieldKind::Text),
                    UNIT,
                    hinted(
                        "available",
                        "Available time per shift",
                        "Tiempo disponible por turno",
                        FieldKind::Number,
                        Words::new(
                            "The shift less breaks and planned stops, in the time unit above: 7.5 hours is 27000 s.",
                            "El turno menos descansos y paros planeados, en la unidad de tiempo de arriba: 7.5 horas son 27000 s.",
                        ),
                    ),
                    field("demand", "Demand per shift (units)", "Demanda por turno (unidades)", FieldKind::Number)
                        .checked(super::zero_or_more),
                    field("takt", "Takt time", "Tiempo takt", FieldKind::Computed(takt)),
                ],
            },
            Section::Table(TableDef {
                key: "elements",
                label: Words::new("Work elements", "Elementos de trabajo"),
                columns: &[
                    field("station", "Station", "Estación", FieldKind::Text),
                    field("element", "Work element", "Elemento de trabajo", FieldKind::Text),
                    field("time", "Time", "Tiempo", FieldKind::Number).checked(super::zero_or_more),
                ],
                start_rows: 6,
                totals: &[(Words::new("Work content", "Contenido de trabajo"), work_content)],
            }),
            Section::Table(TableDef {
                key: "stations",
                label: Words::new("Stations", "Estaciones"),
                columns: &[
                    field("station", "Station", "Estación", FieldKind::Text),
                    field("operator", "Operator", "Operador", FieldKind::Text),
                    field("time", "Station time", "Tiempo de la estación", FieldKind::Computed(station_time)),
                    field("load", "Share of takt time, %", "Porcentaje del tiempo takt", FieldKind::Computed(station_load)),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Fields {
                heading: Some(Words::new("The balance", "El balance")),
                fields: &[
                    field("workContent", "Work content", "Contenido de trabajo", FieldKind::Computed(work_content)),
                    field(
                        "minStations",
                        "Fewest stations for takt time",
                        "Mínimo de estaciones para el tiempo takt",
                        FieldKind::Computed(min_stations),
                    ),
                    field("stationsUsed", "Stations used", "Estaciones usadas", FieldKind::Computed(stations_used)),
                    field(
                        "bottleneck",
                        "Bottleneck's time (the line's cycle time)",
                        "Tiempo del cuello de botella (tiempo de ciclo de la línea)",
                        FieldKind::Computed(bottleneck_time),
                    ),
                    field(
                        "bottleneckLoad",
                        "Bottleneck's share of takt time, %",
                        "Porcentaje del tiempo takt del cuello de botella",
                        FieldKind::Computed(bottleneck_load),
                    ),
                    field("efficiency", "Balance efficiency, %", "Eficiencia del balance, %", FieldKind::Computed(balance_efficiency)),
                ],
            },
        ],
        seed: None,
        learn: "line-balancing",
    },
    ToolDef {
        kind: "smed",
        name: Words::new("Quick changeover (SMED)", "Cambio rápido (SMED)"),
        family: super::Family::Lean,
        purpose: Words::new(
            "Lists every activity of a changeover, moves what can be done with the machine running outside the stop, and shortens the rest.",
            "Lista cada actividad de un cambio, saca del paro lo que se puede hacer con la máquina en marcha y acorta lo demás.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("machine", "Machine or process", "Máquina o proceso", FieldKind::Text),
                    field("from", "Changing from", "Cambio de", FieldKind::Text),
                    field("to", "Changing to", "Cambio a", FieldKind::Text),
                    UNIT,
                ],
            },
            Section::Table(TableDef {
                key: "activities",
                label: Words::new("Activities", "Actividades"),
                columns: &[
                    field("activity", "Activity", "Actividad", FieldKind::Text),
                    field("time", "Time", "Tiempo", FieldKind::Number).checked(super::zero_or_more),
                    field("type", "Type", "Tipo", FieldKind::Choice(TYPES)),
                    hinted(
                        "change",
                        "How it changes",
                        "Cómo cambia",
                        FieldKind::Text,
                        Words::new(
                            "Do it before the stop, prepare it, simplify it, do it in parallel or remove it.",
                            "Hacerla antes del paro, prepararla, simplificarla, hacerla en paralelo o eliminarla.",
                        ),
                    ),
                    hinted(
                        "newType",
                        "New type",
                        "Tipo nuevo",
                        FieldKind::Choice(NEW_TYPES),
                        Words::new("Blank keeps the type it had.", "En blanco conserva el tipo que tenía."),
                    ),
                    hinted(
                        "newTime",
                        "New time",
                        "Tiempo nuevo",
                        FieldKind::Number,
                        Words::new("Blank keeps the time it had.", "En blanco conserva el tiempo que tenía."),
                    )
                    .checked(super::zero_or_more),
                ],
                start_rows: 6,
                totals: &[],
            }),
            Section::Fields {
                heading: Some(Words::new("Before and after", "Antes y después")),
                fields: &[
                    field(
                        "internalBefore",
                        "Changeover time before (internal)",
                        "Tiempo de cambio antes (interno)",
                        FieldKind::Computed(internal_before),
                    ),
                    field("externalBefore", "External time before", "Tiempo externo antes", FieldKind::Computed(external_before)),
                    field(
                        "internalAfter",
                        "Changeover time after (internal)",
                        "Tiempo de cambio después (interno)",
                        FieldKind::Computed(internal_after),
                    ),
                    field("externalAfter", "External time after", "Tiempo externo después", FieldKind::Computed(external_after)),
                    field(
                        "reduction",
                        "Changeover time cut, %",
                        "Reducción del tiempo de cambio, %",
                        FieldKind::Computed(changeover_reduction),
                    ),
                ],
            },
        ],
        seed: None,
        learn: "smed-quick-changeover",
    },
    ToolDef {
        kind: "kanban",
        name: Words::new("Kanban and supermarket sizing", "Dimensionamiento de kanban y supermercado"),
        family: super::Family::Lean,
        purpose: Words::new(
            "Works out how many kanban cards each part needs to cover its demand over the replenishment time, and the most the supermarket will hold.",
            "Calcula cuántas tarjetas kanban necesita cada parte para cubrir su demanda durante el tiempo de reposición, y lo máximo que tendrá el supermercado.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("supermarket", "Supermarket or location", "Supermercado o ubicación", FieldKind::Text),
                    field("supplier", "Supplying process", "Proceso que surte", FieldKind::Text),
                    field("customer", "Customer process", "Proceso cliente", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "parts",
                label: Words::new("Parts", "Partes"),
                columns: &[
                    field("part", "Part", "Parte", FieldKind::Text),
                    field("demand", "Daily demand", "Demanda diaria", FieldKind::Number).checked(super::zero_or_more),
                    hinted(
                        "leadTime",
                        "Replenishment time, days",
                        "Tiempo de reposición, días",
                        FieldKind::Number,
                        Words::new(
                            "From the moment a card is freed until its full container is back, waiting included.",
                            "Desde que se libera una tarjeta hasta que su contenedor vuelve lleno, con las esperas.",
                        ),
                    )
                    .checked(super::zero_or_more),
                    hinted(
                        "safety",
                        "Safety, %",
                        "Seguridad, %",
                        FieldKind::Number,
                        Words::new(
                            "Extra stock for swings in demand or supply; blank is 0.",
                            "Inventario extra por variaciones de demanda o surtido; en blanco es 0.",
                        ),
                    )
                    .checked(super::zero_or_more),
                    field("container", "Container quantity", "Cantidad por contenedor", FieldKind::Number).checked(positive_number),
                    field("kanbans", "Kanbans", "Kanbans", FieldKind::Computed(kanbans)),
                    field("maxInventory", "Most in the supermarket", "Máximo en el supermercado", FieldKind::Computed(max_inventory)),
                ],
                start_rows: 4,
                totals: &[
                    (Words::new("Kanbans in all", "Kanbans en total"), total_kanbans),
                    (Words::new("Most in the supermarket, parts", "Máximo en el supermercado, piezas"), total_inventory),
                ],
            }),
        ],
        seed: None,
        learn: "kanban-sizing",
    },
    ToolDef {
        kind: "five-s",
        name: Words::new("5S audit", "Auditoría 5S"),
        family: super::Family::Lean,
        purpose: Words::new(
            "Scores an area on sort, set in order, shine, standardize and sustain, and keeps each audit's scores so progress shows.",
            "Califica un área en clasificar, ordenar, limpiar, estandarizar y mantener, y guarda las calificaciones de cada auditoría para que se vea el avance.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("area", "Area", "Área", FieldKind::Text),
                    field("auditor", "Auditor", "Auditor", FieldKind::Text),
                    field("date", "Date", "Fecha", FieldKind::Date),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Sort", "Clasificar")),
                fields: &[
                    question(
                        "sort1",
                        "Only what the current work needs is in the area.",
                        "En el área solo está lo que el trabajo actual necesita.",
                    ),
                    question(
                        "sort2",
                        "Items nobody needs are tagged and taken to a holding place with a date to decide.",
                        "Lo que nadie necesita se etiqueta y se lleva a un lugar de espera con fecha para decidir.",
                    ),
                    question(
                        "sort3",
                        "Aisles, benches and floors hold nothing that does not belong there.",
                        "Pasillos, bancos y pisos no tienen nada que no pertenezca ahí.",
                    ),
                    question(
                        "sort4",
                        "Nothing broken or out of date is kept in drawers, cabinets or racks.",
                        "No se guarda nada roto ni obsoleto en cajones, gabinetes o estantes.",
                    ),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Set in order", "Ordenar")),
                fields: &[
                    question(
                        "order1",
                        "Every tool and material has a marked place, and it is in it.",
                        "Cada herramienta y material tiene un lugar marcado, y está en él.",
                    ),
                    question(
                        "order2",
                        "Labels tell anyone what goes where and how many.",
                        "Las etiquetas le dicen a cualquiera qué va dónde y cuántos.",
                    ),
                    question(
                        "order3",
                        "What is used most is kept closest to where it is used.",
                        "Lo que más se usa está más cerca de donde se usa.",
                    ),
                    question(
                        "order4",
                        "Anything missing shows at a glance, as an empty outline or a gap.",
                        "Lo que falta se ve de un vistazo, como una silueta vacía o un hueco.",
                    ),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Shine", "Limpiar")),
                fields: &[
                    question("shine1", "Floors, machines and benches are clean.", "Pisos, máquinas y bancos están limpios."),
                    question(
                        "shine2",
                        "Where dirt, leaks and chips come from is known and being dealt with.",
                        "Se sabe de dónde vienen la suciedad, las fugas y la viruta, y se está atendiendo.",
                    ),
                    question(
                        "shine3",
                        "Cleaning doubles as inspection: loose, worn or damaged parts get reported.",
                        "Limpiar también sirve para inspeccionar: se reportan partes flojas, gastadas o dañadas.",
                    ),
                    question(
                        "shine4",
                        "Cleaning supplies are at hand and in their place.",
                        "Los artículos de limpieza están a la mano y en su lugar.",
                    ),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Standardize", "Estandarizar")),
                fields: &[
                    question(
                        "standardize1",
                        "The first three S are written as simple routines: who does what, and when.",
                        "Las tres primeras S están escritas como rutinas sencillas: quién hace qué, y cuándo.",
                    ),
                    question(
                        "standardize2",
                        "Colors, labels and floor markings follow the same rules across the area.",
                        "Colores, etiquetas y marcas en el piso siguen las mismas reglas en toda el área.",
                    ),
                    question(
                        "standardize3",
                        "A photo or checklist shows how the area looks when it is right.",
                        "Una foto o una lista muestra cómo se ve el área cuando está bien.",
                    ),
                    question(
                        "standardize4",
                        "Anything out of place is easy to spot because the normal state is defined.",
                        "Lo que está fuera de lugar se nota fácilmente porque el estado normal está definido.",
                    ),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Sustain", "Mantener")),
                fields: &[
                    question(
                        "sustain1",
                        "Audits like this one are held on schedule and their results posted.",
                        "Auditorías como esta se hacen a tiempo y sus resultados se publican.",
                    ),
                    question(
                        "sustain2",
                        "The actions from the last audit are done or under way.",
                        "Las acciones de la auditoría anterior están hechas o en curso.",
                    ),
                    question(
                        "sustain3",
                        "People keep the routines without being reminded.",
                        "La gente cumple las rutinas sin que se lo recuerden.",
                    ),
                    question(
                        "sustain4",
                        "Leaders walk the area and talk about what they see.",
                        "Los líderes recorren el área y hablan de lo que ven.",
                    ),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Scores", "Calificaciones")),
                fields: &[
                    field("sortScore", "Sort, %", "Clasificar, %", FieldKind::Computed(sort_score)),
                    field("orderScore", "Set in order, %", "Ordenar, %", FieldKind::Computed(order_score)),
                    field("shineScore", "Shine, %", "Limpiar, %", FieldKind::Computed(shine_score)),
                    field("standardizeScore", "Standardize, %", "Estandarizar, %", FieldKind::Computed(standardize_score)),
                    field("sustainScore", "Sustain, %", "Mantener, %", FieldKind::Computed(sustain_score)),
                    field("overall", "Overall, %", "General, %", FieldKind::Computed(overall)),
                ],
            },
            Section::Table(TableDef {
                key: "rounds",
                label: Words::new("Earlier audits", "Auditorías anteriores"),
                columns: &[
                    field("date", "Date", "Fecha", FieldKind::Date),
                    field("auditor", "Auditor", "Auditor", FieldKind::Text),
                    field("sort", "Sort, %", "Clasificar, %", FieldKind::Number).checked(super::percent_0_to_100),
                    field("order", "Set in order, %", "Ordenar, %", FieldKind::Number).checked(super::percent_0_to_100),
                    field("shine", "Shine, %", "Limpiar, %", FieldKind::Number).checked(super::percent_0_to_100),
                    field("standardize", "Standardize, %", "Estandarizar, %", FieldKind::Number).checked(super::percent_0_to_100),
                    field("sustain", "Sustain, %", "Mantener, %", FieldKind::Number).checked(super::percent_0_to_100),
                    field("overall", "Overall, %", "General, %", FieldKind::Computed(round_overall)),
                ],
                start_rows: 0,
                totals: &[],
            }),
        ],
        seed: Some(seed_five_s),
        learn: "five-s-audit",
    },
    ToolDef {
        kind: "standard-work",
        name: Words::new("Standard work", "Trabajo estandarizado"),
        family: super::Family::Lean,
        purpose: Words::new(
            "Writes down the best known way to do a job: its steps in order, the key points and why they matter, safety, the time each takes and the takt time it must meet.",
            "Pone por escrito la mejor forma conocida de hacer un trabajo: sus pasos en orden, los puntos clave y por qué importan, la seguridad, el tiempo de cada uno y el tiempo takt que debe cumplir.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("job", "Job", "Trabajo", FieldKind::Text),
                    field("area", "Area or station", "Área o estación", FieldKind::Text),
                    UNIT,
                    field("takt", "Takt time", "Tiempo takt", FieldKind::Number),
                    field("wip", "Standard work in process (pieces)", "Inventario en proceso estándar (piezas)", FieldKind::Number),
                    field("approvedBy", "Approved by", "Aprobado por", FieldKind::Text),
                    field("revised", "Revised", "Revisado", FieldKind::Date),
                ],
            },
            Section::Table(TableDef {
                key: "steps",
                label: Words::new("Steps", "Pasos"),
                columns: &[
                    field("step", "Step", "Paso", FieldKind::Text),
                    hinted(
                        "keyPoints",
                        "Key points",
                        "Puntos clave",
                        FieldKind::Text,
                        Words::new(
                            "What makes or breaks the step: quality, safety, ease.",
                            "Lo que hace bien o mal el paso: calidad, seguridad, facilidad.",
                        ),
                    ),
                    field("reasons", "Why", "Por qué", FieldKind::Text),
                    field("safety", "Safety point", "Punto de seguridad", FieldKind::Check),
                    field("time", "Time", "Tiempo", FieldKind::Number).checked(super::zero_or_more),
                ],
                start_rows: 5,
                totals: &[(Words::new("Total time", "Tiempo total"), steps_time)],
            }),
            Section::Fields {
                heading: Some(Words::new("Against takt time", "Contra el tiempo takt")),
                fields: &[
                    field("total", "Total time", "Tiempo total", FieldKind::Computed(steps_time)),
                    field(
                        "totalVsTakt",
                        "Total time as % of takt time",
                        "Tiempo total como % del tiempo takt",
                        FieldKind::Computed(steps_time_vs_takt),
                    ),
                    field("safetySteps", "Steps with a safety point", "Pasos con punto de seguridad", FieldKind::Computed(safety_steps)),
                ],
            },
        ],
        seed: Some(seed_standard_work),
        learn: "standard-work",
    },
    ToolDef {
        kind: "work-combination",
        name: Words::new("Standard work combination chart", "Hoja de combinación de trabajo estandarizado"),
        family: super::Family::Lean,
        purpose: Words::new(
            "Draws a job's manual work, machine time and walking on one time scale, to see the cycle time against takt time and where the operator waits.",
            "Dibuja el trabajo manual, el tiempo de máquina y las caminatas de un trabajo en una misma escala de tiempo, para ver el tiempo de ciclo contra el tiempo takt y dónde espera el operador.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("job", "Job", "Trabajo", FieldKind::Text),
                    UNIT,
                    field("takt", "Takt time", "Tiempo takt", FieldKind::Number),
                ],
            },
            Section::Table(TableDef {
                key: "steps",
                label: Words::new("Steps", "Pasos"),
                columns: &[
                    field("step", "Step", "Paso", FieldKind::Text),
                    field("manual", "Manual time", "Tiempo manual", FieldKind::Number).checked(super::zero_or_more),
                    hinted(
                        "auto",
                        "Automatic time",
                        "Tiempo automático",
                        FieldKind::Number,
                        Words::new(
                            "The machine runs on its own after the manual work.",
                            "La máquina trabaja sola después del trabajo manual.",
                        ),
                    )
                    .checked(super::zero_or_more),
                    hinted(
                        "walk",
                        "Walk to the next step",
                        "Caminata al siguiente paso",
                        FieldKind::Number,
                        Words::new("The last step's walk is back to the first.", "La caminata del último paso es de regreso al primero."),
                    )
                    .checked(super::zero_or_more),
                ],
                start_rows: 5,
                totals: &[],
            }),
            Section::Fields {
                heading: Some(Words::new("Cycle time", "Tiempo de ciclo")),
                fields: &[
                    field("manualTotal", "Manual time", "Tiempo manual", FieldKind::Computed(manual_total)),
                    field("walkTotal", "Walking time", "Tiempo de caminata", FieldKind::Computed(walk_total)),
                    field(
                        "operatorTime",
                        "Operator's loop (manual and walking)",
                        "Recorrido del operador (manual y caminata)",
                        FieldKind::Computed(operator),
                    ),
                    hinted(
                        "cycle",
                        "Cycle time",
                        "Tiempo de ciclo",
                        FieldKind::Computed(cycle),
                        Words::new(
                            "The operator's loop, or a machine's loading and automatic time when that is longer.",
                            "El recorrido del operador, o la carga y el tiempo automático de una máquina cuando es mayor.",
                        ),
                    ),
                    field(
                        "overTakt",
                        "Cycle time less takt time",
                        "Tiempo de ciclo menos tiempo takt",
                        FieldKind::Computed(cycle_over_takt),
                    ),
                    field(
                        "cycleVsTakt",
                        "Cycle time as % of takt time",
                        "Tiempo de ciclo como % del tiempo takt",
                        FieldKind::Computed(cycle_vs_takt),
                    ),
                ],
            },
        ],
        seed: Some(seed_work_combination),
        learn: "standard-work-combination-chart",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;
    use crate::workspace::{computed, tool, with_field};

    fn js(text: &str) -> Js {
        json::parse(text).unwrap()
    }

    /// A computed field of a lean tool on its data.
    fn value(kind: &str, key: &str, data: &Js) -> Option<f64> {
        for section in tool(kind).unwrap().sections {
            match section {
                Section::Fields { fields, .. } => {
                    if let Some(field) = fields.iter().find(|field| field.key == key) {
                        return computed(&field.kind, data, data);
                    }
                }
                Section::Table(_) => {}
            }
        }
        panic!("{kind} has no field {key}");
    }

    /// A lean tool's table.
    fn table_def(kind: &str, table: &str) -> &'static TableDef {
        tool(kind)
            .unwrap()
            .sections
            .iter()
            .find_map(|section| match section {
                Section::Table(def) if def.key == table => Some(def),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{kind} has no table {table}"))
    }

    /// A computed column of a lean tool's table on each of its rows.
    fn column(kind: &str, table: &str, key: &str, data: &Js) -> Vec<Option<f64>> {
        let column = table_def(kind, table).columns.iter().find(|column| column.key == key).unwrap();
        rows(data, table).iter().map(|row| computed(&column.kind, row, data)).collect()
    }

    /// A table's totals on the data.
    fn totals(kind: &str, table: &str, data: &Js) -> Vec<Option<f64>> {
        table_def(kind, table).totals.iter().map(|(_, total)| total(data, data).filter(|x| x.is_finite())).collect()
    }

    fn close(a: Option<f64>, b: f64) -> bool {
        a.is_some_and(|a| (a - b).abs() <= 1e-9 * b.abs().max(1.0))
    }

    fn balance() -> Js {
        js(r#"{"available":27000,"demand":450,"unit":"s",
            "elements":[
              {"station":"S1","element":"Load frame","time":20},
              {"station":"S1","element":"Fit bearing","time":25},
              {"station":"S2","element":"Press shaft","time":30},
              {"station":" s2 ","element":"Torque nuts","time":28},
              {"station":"S3","element":"Test","time":40},
              {"station":"","element":"Not yet assigned","time":7},
              {"station":"S3","element":"Blank time","time":null}
            ],
            "stations":[{"station":"S1"},{"station":"s2"},{"station":"S3"},{"station":"S4"},{"station":""}]}"#)
    }

    #[test]
    fn line_balancing_works_out_takt_stations_efficiency_and_the_bottleneck() {
        let data = balance();
        // Takt = 27000 s / 450 units = 60 s.
        assert!(close(value("line-balancing", "takt", &data), 60.0));
        // Work content = 20 + 25 + 30 + 28 + 40 + 7 = 150 s (the blank time adds nothing).
        assert!(close(value("line-balancing", "workContent", &data), 150.0));
        assert_eq!(totals("line-balancing", "elements", &data), [Some(150.0)]);
        // Fewest stations = ⌈150 / 60⌉ = ⌈2.5⌉ = 3.
        assert_eq!(value("line-balancing", "minStations", &data), Some(3.0));
        // Stations S1 = 20 + 25 = 45, S2 = 30 + 28 = 58 (" s2 " is S2), S3 = 40; the unassigned 7 s is in none.
        assert_eq!(station_times(&data), [("S1".to_owned(), 45.0), ("S2".to_owned(), 58.0), ("S3".to_owned(), 40.0)]);
        assert_eq!(value("line-balancing", "stationsUsed", &data), Some(3.0));
        // The bottleneck is S2 at 58 s, 58 / 60 = 96.666…% of takt.
        assert_eq!(bottleneck(&data), Some(("S2".to_owned(), 58.0)));
        assert_eq!(value("line-balancing", "bottleneck", &data), Some(58.0));
        assert!(close(value("line-balancing", "bottleneckLoad", &data), 96.666_666_666_666_67));
        // Efficiency = (45 + 58 + 40) / (3 · 58) = 143 / 174 = 82.183908…%.
        assert!(close(value("line-balancing", "efficiency", &data), 100.0 * 143.0 / 174.0));
        // The stations table: each station's time and its share of 60 s; S4 has no elements (0 s),
        // and a blank station has none.
        assert_eq!(column("line-balancing", "stations", "time", &data), [Some(45.0), Some(58.0), Some(40.0), Some(0.0), None]);
        let load = column("line-balancing", "stations", "load", &data);
        assert!(close(load[0], 75.0) && close(load[1], 96.666_666_666_666_67) && close(load[2], 66.666_666_666_666_67));
        assert!(close(load[3], 0.0) && load[4].is_none());
    }

    #[test]
    fn line_balancing_without_demand_or_elements_works_out_nothing() {
        let data = js(r#"{"available":27000,"demand":0,"elements":[],"stations":[]}"#);
        for key in ["takt", "workContent", "minStations", "stationsUsed", "bottleneck", "bottleneckLoad", "efficiency"] {
            assert_eq!(value("line-balancing", key, &data), None, "{key}");
        }
        // A tie for the bottleneck keeps the first station: S1 = S2 = 30.
        let tie = js(r#"{"elements":[{"station":"S1","time":30},{"station":"S2","time":30}]}"#);
        assert_eq!(bottleneck(&tie), Some(("S1".to_owned(), 30.0)));
        // Efficiency (30 + 30) / (2 · 30) = 100%.
        assert!(close(value("line-balancing", "efficiency", &tie), 100.0));
    }

    #[test]
    fn smed_works_out_the_changeover_before_and_after() {
        let data = js(r#"{"activities":[
            {"activity":"Fetch the new die","time":10,"type":"internal","newType":"external","newTime":8},
            {"activity":"Unbolt the old die","time":12,"type":"internal","newTime":4},
            {"activity":"Set the new die","time":15,"type":"internal","newType":"internal","newTime":6},
            {"activity":"Look for shims","time":5,"type":"internal","newType":"removed"},
            {"activity":"Preheat the die","time":20,"type":"external"},
            {"activity":"No type","time":9,"type":""},
            {"activity":"No time","type":"internal"}
          ]}"#);
        // Before: internal 10 + 12 + 15 + 5 = 42, external 20.
        assert_eq!(value("smed", "internalBefore", &data), Some(42.0));
        assert_eq!(value("smed", "externalBefore", &data), Some(20.0));
        // After: internal 4 (unbolting, still internal) + 6 = 10; external 8 (fetching, now before
        // the stop) + 20 (preheating, unchanged) = 28; the shims are removed.
        assert_eq!(value("smed", "internalAfter", &data), Some(10.0));
        assert_eq!(value("smed", "externalAfter", &data), Some(28.0));
        // Cut = (42 − 10) / 42 = 76.190476…%.
        assert!(close(value("smed", "reduction", &data), 100.0 * 32.0 / 42.0));
        let empty = js(r#"{"activities":[{"activity":"","time":null,"type":""}]}"#);
        for key in ["internalBefore", "externalBefore", "internalAfter", "externalAfter", "reduction"] {
            assert_eq!(value("smed", key, &empty), None, "{key}");
        }
    }

    #[test]
    fn kanban_counts_round_up_and_size_the_supermarket() {
        let data = js(r#"{"parts":[
            {"part":"Bracket","demand":100,"leadTime":2,"safety":10,"container":20},
            {"part":"Spacer","demand":480,"leadTime":0.5,"safety":20,"container":50},
            {"part":"Bolt","demand":1000,"leadTime":1,"container":250},
            {"part":"Washer","demand":120,"leadTime":1.5,"safety":null,"container":0},
            {"part":"Clip"}
          ]}"#);
        // Bracket: 100 · 2 · 1.10 / 20 = 11 exactly (11.000000000000002 in doubles), 11 kanbans, 220 parts.
        // Spacer: 480 · 0.5 · 1.20 / 50 = 5.76, rounded up to 6 kanbans, 300 parts.
        // Bolt: 1000 · 1 · 1 / 250 = 4 kanbans, safety blank is 0, 1000 parts.
        // Washer: a container of 0 gives none; Clip has nothing typed.
        assert_eq!(column("kanban", "parts", "kanbans", &data), [Some(11.0), Some(6.0), Some(4.0), None, None]);
        assert_eq!(column("kanban", "parts", "maxInventory", &data), [Some(220.0), Some(300.0), Some(1000.0), None, None]);
        // Totals: 11 + 6 + 4 = 21 kanbans, 220 + 300 + 1000 = 1520 parts.
        assert_eq!(totals("kanban", "parts", &data), [Some(21.0), Some(1520.0)]);
        assert_eq!(round_up(4.000_01), 5.0, "past rounding is a whole kanban more");
        // A negative safety stock is invalid, not read as 0: no kanbans, and it is flagged.
        let negative = js(r#"{"parts":[{"part":"Nut","demand":100,"leadTime":1,"safety":-10,"container":10}]}"#);
        assert_eq!(column("kanban", "parts", "kanbans", &negative), [None]);
        let flagged: Vec<&str> =
            crate::workspace::invalid_entries(tool("kanban").unwrap(), &negative).iter().map(|e| e.field.key).collect();
        assert_eq!(flagged, ["safety"]);
        assert_eq!(round_up(0.0), 0.0);
    }

    #[test]
    fn five_s_scores_each_s_and_the_whole_audit_in_percent() {
        let data = js(r#"{"area":"Cell 4","date":"2026-12-01","auditor":"Ana",
            "sort1":4,"sort2":3,"sort3":2,"sort4":3,
            "order1":2,"order2":2,"order3":null,"order4":1,
            "shine1":4,"shine2":4,"shine3":4,"shine4":4,
            "standardize1":0,"standardize2":1,"standardize3":0,"standardize4":7,
            "rounds":[{"date":"2026-11-01","sort":50,"order":25,"shine":75,"standardize":0,"sustain":null}]}"#);
        // Sort: (4 + 3 + 2 + 3) / (4 · 4) = 12 / 16 = 75%.
        assert_eq!(value("five-s", "sortScore", &data), Some(75.0));
        // Set in order: one blank, (2 + 2 + 1) / (4 · 3) = 5 / 12 = 41.666…%.
        assert!(close(value("five-s", "orderScore", &data), 500.0 / 12.0));
        // Shine: 16 / 16 = 100%.
        assert_eq!(value("five-s", "shineScore", &data), Some(100.0));
        // Standardize: 7 is not a score from 0 to 4, so it is flagged and Standardize has no score.
        assert_eq!(value("five-s", "standardizeScore", &data), None);
        let def = tool("five-s").unwrap();
        let flagged: Vec<&str> = crate::workspace::invalid_entries(def, &data).iter().map(|entry| entry.field.key).collect();
        assert_eq!(flagged, ["standardize4"]);
        // Sustain: nothing scored.
        assert_eq!(value("five-s", "sustainScore", &data), None);
        // Overall: none while an answer is invalid.
        assert_eq!(value("five-s", "overall", &data), None);
        // The earlier round: (50 + 25 + 75 + 0) / 4 = 37.5%.
        assert_eq!(column("five-s", "rounds", "overall", &data), [Some(37.5)]);
        // Without the 7: Standardize (0 + 1 + 0) / (4 · 3) = 8.333…%, and overall the points over
        // the largest possible, (12 + 5 + 16 + 1) / (4 · 14) = 34 / 56 = 60.714…%, not the mean of
        // the S percentages (56.25%).
        let fixed = with_field(&data, "standardize4", Js::Null);
        assert!(close(value("five-s", "standardizeScore", &fixed), 100.0 / 12.0));
        assert!(close(value("five-s", "overall", &fixed), 100.0 * 34.0 / 56.0));
        assert!(crate::workspace::invalid_entries(def, &fixed).is_empty());
        // The article's workshop: 12 + 9 + 13 + 6 + 5 = 45 of 80 is 56.25%.
        let mut cells = Vec::new();
        for (prefix, points) in [
            ("sort", [3.0, 3.0, 3.0, 3.0]),
            ("order", [3.0, 2.0, 2.0, 2.0]),
            ("shine", [4.0, 3.0, 3.0, 3.0]),
            ("standardize", [2.0, 2.0, 1.0, 1.0]),
            ("sustain", [2.0, 1.0, 1.0, 1.0]),
        ] {
            for (k, score) in points.iter().enumerate() {
                cells.push((format!("{prefix}{}", k + 1), Js::Number(*score)));
            }
        }
        assert_eq!(value("five-s", "overall", &Js::Object(cells)), Some(56.25));
        // A score that is not whole is invalid too, and a round's percentage outside 0 to 100.
        assert_eq!(value("five-s", "sortScore", &with_field(&fixed, "sort1", Js::Number(2.5))), None);
        let rounds = js(r#"{"rounds":[{"sort":150,"order":50},{"sort":-1},{"sort":40,"order":60}]}"#);
        assert_eq!(column("five-s", "rounds", "overall", &rounds), [None, None, Some(50.0)]);
        assert_eq!(crate::workspace::invalid_entries(def, &rounds).len(), 2);
    }

    #[test]
    fn a_new_five_s_audit_brings_the_last_ones_scores_as_a_round() {
        let earlier = js(r#"{"area":"Cell 4","date":"2026-12-01","auditor":"Ana","sort1":4,"sort2":4,"sort3":4,"sort4":4,
            "rounds":[{"date":"2026-11-01","auditor":"Luis","sort":50}]}"#);
        let workspace = Js::Object(vec![(
            "tools".into(),
            Js::Array(vec![Js::Object(vec![("kind".into(), Js::String("five-s".into())), ("data".into(), earlier)])]),
        )]);
        let seed = seed_five_s(&workspace);
        assert_eq!(txt(&seed, "area"), "Cell 4");
        let rounds = rows(&seed, "rounds");
        assert_eq!(rounds.len(), 2);
        assert_eq!(txt(&rounds[1], "date"), "2026-12-01");
        assert_eq!(num(&rounds[1], "sort"), Some(100.0));
        assert_eq!(rounds[1].get("order"), Some(&Js::Null));
        assert_eq!(seed_five_s(&js(r#"{"tools":[]}"#)), js("{}"));
    }

    #[test]
    fn standard_work_totals_its_steps_against_takt() {
        let data = js(r#"{"takt":60,"steps":[
            {"step":"Pick housing","time":8,"safety":false},
            {"step":"Press bearing","time":22,"safety":true},
            {"step":"Inspect","time":15.5},
            {"step":"Label"}
          ]}"#);
        // Total = 8 + 22 + 15.5 = 45.5; 45.5 / 60 = 75.833…% of takt; one safety point.
        assert_eq!(value("standard-work", "total", &data), Some(45.5));
        assert_eq!(totals("standard-work", "steps", &data), [Some(45.5)]);
        assert!(close(value("standard-work", "totalVsTakt", &data), 100.0 * 45.5 / 60.0));
        assert_eq!(value("standard-work", "safetySteps", &data), Some(1.0));
        assert_eq!(value("standard-work", "totalVsTakt", &js(r#"{"takt":0,"steps":[{"time":3}]}"#)), None);
    }

    fn cell() -> Js {
        js(r#"{"takt":60,"unit":"s","steps":[
            {"step":"Load lathe","manual":6,"auto":30,"walk":3},
            {"step":"Load mill","manual":8,"auto":45,"walk":4},
            {"step":"Deburr","manual":12,"walk":2},
            {"step":"Gauge and pack","manual":10,"walk":5},
            {"step":""}
          ]}"#)
    }

    #[test]
    fn the_combination_chart_works_out_the_cycle_time_against_takt() {
        let data = cell();
        // Starts: 0, 0 + 6 + 3 = 9, 9 + 8 + 4 = 21, 21 + 12 + 2 = 35; the empty step is left out.
        let starts: Vec<f64> = combination(&data).iter().map(|step| step.start).collect();
        assert_eq!(starts, [0.0, 9.0, 21.0, 35.0]);
        // Manual 6 + 8 + 12 + 10 = 36, walking 3 + 4 + 2 + 5 = 14, the operator's loop 50.
        assert_eq!(value("work-combination", "manualTotal", &data), Some(36.0));
        assert_eq!(value("work-combination", "walkTotal", &data), Some(14.0));
        assert_eq!(value("work-combination", "operatorTime", &data), Some(50.0));
        // The mill's own cycle, 8 + 45 = 53, is longer than the loop of 50, so the cycle is 53:
        // 7 s under takt, 53 / 60 = 88.333…%.
        assert_eq!(value("work-combination", "cycle", &data), Some(53.0));
        assert_eq!(value("work-combination", "overTakt", &data), Some(-7.0));
        assert!(close(value("work-combination", "cycleVsTakt", &data), 100.0 * 53.0 / 60.0));
        // With the mill's automatic time at 40, its cycle (48) fits in the loop, which sets the cycle.
        let faster = js(
            r#"{"takt":45,"steps":[{"manual":6,"auto":30,"walk":3},{"manual":8,"auto":40,"walk":4},{"manual":12,"walk":2},{"manual":10,"walk":5}]}"#,
        );
        assert_eq!(cycle_time(&faster), Some(50.0));
        // 50 − 45 = 5 over takt, 111.1…%.
        assert_eq!(value("work-combination", "overTakt", &faster), Some(5.0));
        assert_eq!(value("work-combination", "cycle", &js(r#"{"steps":[]}"#)), None);
    }

    #[test]
    fn standard_work_and_the_combination_chart_start_from_earlier_tools() {
        let balance = balance();
        let sheet = js(r#"{"job":"Assemble pump","unit":"s","takt":60,"steps":[{"step":"Pick","time":8},{"step":"Press","time":null}]}"#);
        let tool = |kind: &str, data: Js| Js::Object(vec![("kind".into(), Js::String(kind.into())), ("data".into(), data)]);
        let only_balance = Js::Object(vec![("tools".into(), Js::Array(vec![tool("line-balancing", balance.clone())]))]);
        // A standard work sheet takes the balance's takt time, 27000 / 450 = 60 s.
        let seed = seed_standard_work(&only_balance);
        assert_eq!((num(&seed, "takt"), txt(&seed, "unit")), (Some(60.0), "s"));
        assert_eq!(num(&seed_work_combination(&only_balance), "takt"), Some(60.0));
        let both = Js::Object(vec![("tools".into(), Js::Array(vec![tool("line-balancing", balance), tool("standard-work", sheet)]))]);
        let seed = seed_work_combination(&both);
        assert_eq!(txt(&seed, "job"), "Assemble pump");
        assert_eq!(seed.get("steps"), Some(&js(r#"[{"step":"Pick","manual":8},{"step":"Press","manual":null}]"#)));
        assert_eq!(seed_standard_work(&js(r#"{"tools":[]}"#)), js("{}"));
    }
}
