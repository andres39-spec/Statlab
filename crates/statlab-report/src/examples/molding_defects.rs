//! Example 2 (v1's `src/examples/moldingDefects.ts`): where do an injection-molding cell's defects
//! come from? Attributes control charts, Pareto charts by count and by cost, bar and pie charts, a
//! cause-and-effect diagram, an attribute agreement study of three inspectors, Xbar-S charts and a dotplot of cap weights by mold cavity, and the
//! tests of a proportion defective, of two inspections' proportions, of a rate of blemishes and of
//! two shifts' rates of short shots, a tally of one shift's rejects, and chi-square tests of the
//! week's mix of defects and of the defect type's link to the shift.

use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::worksheet::ColumnType;

use super::data::{
    MOLD_AUDIT, MOLD_BLEMISHES, MOLD_CAPS_EXAMINED, MOLD_DEFECTIVE, MOLD_INSPECTED, MOLD_SURFACE, MOLD_TEMP, MOLD_WEIGHT, numbers,
};
use super::example::{ColumnValues, Example, ExampleColumn, list, names, number, number_cells, object, step, text, text_cells};
use super::notes::molding as N;
use crate::i18n::{Lang, Localized};

const DAY: f64 = 86_400_000.0;

/// Monday 2 November 2026: the first of 25 production days.
fn start() -> f64 {
    js::date_utc(2026.0, 10.0, 2.0).unwrap_or(f64::NAN)
}

struct Defect {
    en: &'static str,
    es: &'static str,
    shifts: [f64; 3],
    unit_cost: f64,
}

/// The defects found in the 25 days, most frequent first, with the scrap or rework cost of each.
const DEFECTS: [Defect; 7] = [
    Defect { en: "Short shot", es: "Pieza incompleta", shifts: [40.0, 49.0, 76.0], unit_cost: 0.42 },
    Defect { en: "Flash", es: "Rebaba", shifts: [27.0, 44.0, 30.0], unit_cost: 1.1 },
    Defect { en: "Sink mark", es: "Rechupe", shifts: [25.0, 24.0, 20.0], unit_cost: 0.42 },
    Defect { en: "Black specks", es: "Puntos negros", shifts: [15.0, 10.0, 21.0], unit_cost: 0.42 },
    Defect { en: "Warp", es: "Deformación", shifts: [14.0, 7.0, 11.0], unit_cost: 0.42 },
    Defect { en: "Color streaks", es: "Vetas de color", shifts: [8.0, 10.0, 9.0], unit_cost: 0.42 },
    Defect { en: "Bubbles", es: "Burbujas", shifts: [7.0, 8.0, 3.0], unit_cost: 0.42 },
];

/// The defects of the caps rejected on the last night shift, one row per cap, as the inspector
/// logged them: 14 short shots, 6 flash, 4 sink marks, 3 black specks, 2 warps, 2 color streaks
/// and a bubble.
const LAST_SHIFT: [usize; 32] = [0, 1, 0, 2, 0, 3, 0, 1, 4, 0, 5, 0, 2, 0, 1, 3, 0, 6, 0, 1, 2, 0, 4, 0, 5, 1, 0, 3, 2, 0, 1, 0];

/// The inspectors' study: 20 caps, the lab's verdict on each (F for fail), and each inspector's
/// two blind rounds over them, cap 1 to 20.
const LAB: &str = "PPFPPFFPPPFPPFFPPFPF";
const INSPECTORS: [(&str, [&str; 2]); 3] = [
    ("Ana", ["PPFPPFFPPPFPPFFPPFPF", "PPFPPFFPPPFPPFPPPFPF"]),
    ("Luis", ["PPFPPFPPPPFPPFFFPFPF", "PPFPPFFPFPFPPFFFPFPF"]),
    ("Marta", ["PPFPPFPPFPPPPFPPPFPF", "PPPPPFFPPPPPPFFFPFPF"]),
];

fn verdict(letter: u8, lang: Lang) -> &'static str {
    match (letter == b'P', lang) {
        (true, Lang::En) => "Pass",
        (false, Lang::En) => "Fail",
        (true, _) => "Pasa",
        (false, _) => "Rechaza",
    }
}

/// The study's rows: each round, each inspector, caps 1 to 20.
fn study_rows() -> impl Iterator<Item = (usize, &'static str, u8)> {
    (0..2).flat_map(|round| {
        INSPECTORS.iter().flat_map(move |(name, rounds)| rounds[round].bytes().enumerate().map(move |(cap, letter)| (cap, *name, letter)))
    })
}

/// The defects found in the week after the 25 days, in the order of `DEFECTS`.
const THIS_WEEK: [f64; 7] = [70.0, 22.0, 14.0, 10.0, 6.0, 6.0, 3.0];

fn defect_name(defect: &Defect, lang: Lang) -> &'static str {
    if lang == Lang::En { defect.en } else { defect.es }
}

fn total(shifts: &[f64]) -> f64 {
    shifts.iter().fold(0.0, |sum, count| sum + count)
}

const fn cause(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

/// The possible causes of short shots the team brainstormed, by branch.
const CAUSES: [(&str, &[Localized]); 6] = [
    (
        "machine",
        &[
            cause("Worn check ring", "Anillo de retención gastado"),
            cause("Partly blocked vents", "Venteos parcialmente tapados"),
            cause("Heater band failing", "Resistencia de calefacción fallando"),
        ],
    ),
    ("material", &[cause("Resin not dried", "Resina sin secar"), cause("Regrind above 20%", "Molido arriba de 20%")]),
    (
        "method",
        &[
            cause("Injection pressure set low", "Presión de inyección baja"),
            cause("Hold time shortened", "Tiempo de sostenimiento recortado"),
        ],
    ),
    (
        "people",
        &[
            cause("Night shift new to the press", "Turno de noche nuevo en la prensa"),
            cause("Purge skipped at start-up", "Purga omitida al arrancar"),
        ],
    ),
    ("measurement", &[cause("Visual check only, no gauge", "Solo revisión visual, sin calibrador")]),
    ("environment", &[cause("Cold plant at night", "Planta fría de noche"), cause("Humid days", "Días húmedos")]),
];

fn causes_of(branch: &str) -> &'static [Localized] {
    CAUSES.iter().find(|(known, _)| *known == branch).map_or(&[], |(_, causes)| causes)
}

fn causes(branch: &'static str) -> Box<dyn Fn(Lang) -> Vec<statlab_data::worksheet::CellValue>> {
    Box::new(move |lang| text_cells(causes_of(branch).iter().map(|cause| cause.get(lang))))
}

const BRANCHES: [(&str, &str, &str); 6] = [
    ("machine", "Machine", "Máquina"),
    ("material", "Material", "Material"),
    ("method", "Method", "Método"),
    ("people", "People", "Personal"),
    ("measurement", "Measurement", "Medición"),
    ("environment", "Environment", "Entorno"),
];

/// The shift columns: `shift${shift}`, named `Shift ${shift}` and `Turno ${shift}`.
const SHIFTS: [(&str, Localized); 3] = [
    ("shiftA", Localized { en: "Shift A", es: "Turno A" }),
    ("shiftB", Localized { en: "Shift B", es: "Turno B" }),
    ("shiftC", Localized { en: "Shift C", es: "Turno C" }),
];

/// The caps molded between short shots (a cap the mold did not fill), the last eight after a
/// worn check ring let the injection pressure drift.
const SHORT_SHOTS: [f64; 24] = [
    512.0, 233.0, 845.0, 120.0, 402.0, 677.0, 58.0, 390.0, 281.0, 950.0, 164.0, 603.0, 318.0, 77.0, 489.0, 255.0, 96.0, 41.0, 130.0, 62.0,
    88.0, 25.0, 110.0, 70.0,
];

/// The press's running hours between unplanned stops, the last ones after the hopper's dryer began
/// to fail.
const STOP_HOURS: [f64; 20] =
    [41.5, 12.2, 88.0, 33.7, 5.9, 61.3, 27.4, 19.8, 104.6, 46.1, 8.3, 72.9, 36.0, 23.5, 55.2, 14.7, 3.1, 2.4, 1.6, 0.4];

/// A week of shifts on the press, Monday to Friday, three shifts a day: the planned time, the
/// breakdowns, the setups and adjustments and the small stops in minutes, the caps molded, the
/// good caps and the caps scrapped while starting up. Wednesday's night shift lost 95 minutes to a
/// failing heater band.
const WEEK: [[f64; 7]; 15] = [
    [450.0, 12.0, 35.0, 18.0, 6150.0, 5985.0, 40.0],
    [450.0, 0.0, 20.0, 22.0, 6480.0, 6330.0, 25.0],
    [450.0, 8.0, 20.0, 30.0, 6020.0, 5810.0, 30.0],
    [450.0, 5.0, 40.0, 15.0, 6100.0, 5950.0, 45.0],
    [450.0, 10.0, 20.0, 20.0, 6390.0, 6240.0, 28.0],
    [450.0, 15.0, 20.0, 35.0, 5850.0, 5620.0, 35.0],
    [450.0, 0.0, 25.0, 16.0, 6560.0, 6420.0, 30.0],
    [450.0, 6.0, 20.0, 19.0, 6420.0, 6280.0, 26.0],
    [450.0, 95.0, 20.0, 28.0, 4720.0, 4510.0, 60.0],
    [450.0, 4.0, 45.0, 17.0, 6050.0, 5900.0, 50.0],
    [450.0, 0.0, 20.0, 21.0, 6510.0, 6370.0, 24.0],
    [450.0, 12.0, 20.0, 33.0, 5900.0, 5680.0, 32.0],
    [450.0, 8.0, 30.0, 18.0, 6260.0, 6110.0, 38.0],
    [450.0, 3.0, 20.0, 20.0, 6470.0, 6330.0, 25.0],
    [450.0, 10.0, 20.0, 31.0, 5960.0, 5740.0, 33.0],
];

/// P11: a trial of the caps' surface finish, 40 caps graded at each mold temperature (°C) on each
/// press: how many came out glossy, hazy and dull.
const FINISH: [(u8, f64, [f64; 3]); 8] = [
    (1, 30.0, [7.0, 12.0, 21.0]),
    (1, 40.0, [10.0, 19.0, 11.0]),
    (1, 50.0, [25.0, 13.0, 2.0]),
    (1, 60.0, [30.0, 9.0, 1.0]),
    (2, 30.0, [6.0, 7.0, 27.0]),
    (2, 40.0, [9.0, 15.0, 16.0]),
    (2, 50.0, [15.0, 18.0, 7.0]),
    (2, 60.0, [27.0, 10.0, 3.0]),
];

/// The mold temperature planned next, on both presses, with no caps graded yet.
const NEXT_MOLD: f64 = 55.0;

const GRADES: [Localized; 3] =
    [Localized { en: "Glossy", es: "Brillante" }, Localized { en: "Hazy", es: "Velada" }, Localized { en: "Dull", es: "Opaca" }];

/// P11: the caps rejected at each barrel temperature (°C) on each press, by the defect that rejected
/// them: short shots, flash and black specks.
const REJECTS: [(u8, f64, [f64; 3]); 8] = [
    (1, 206.0, [35.0, 2.0, 1.0]),
    (1, 212.0, [26.0, 4.0, 1.0]),
    (1, 218.0, [20.0, 6.0, 7.0]),
    (1, 224.0, [11.0, 13.0, 18.0]),
    (2, 206.0, [25.0, 9.0, 1.0]),
    (2, 212.0, [15.0, 12.0, 3.0]),
    (2, 218.0, [16.0, 16.0, 5.0]),
    (2, 224.0, [6.0, 22.0, 13.0]),
];

/// The defects of `REJECTS`, by their place in `DEFECTS`.
const REJECT_DEFECTS: [usize; 3] = [0, 1, 3];

fn press(number: u8, lang: Lang) -> String {
    if lang == Lang::En { format!("Press {number}") } else { format!("Prensa {number}") }
}

/// P11's columns: the surface finish trial and the rejects by defect, one row per grade or defect.
fn logistic_columns() -> Vec<ExampleColumn> {
    let words = |key, name, values: fn(Lang) -> Vec<statlab_data::worksheet::CellValue>| ExampleColumn {
        key,
        name,
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(values))),
        formula: None,
    };
    vec![
        words("finishPress", named("Finish press", "Prensa del acabado"), |lang| {
            text_cells(FINISH.iter().flat_map(|row| [row.0; 3]).chain([1, 2]).map(|number| press(number, lang)))
        }),
        numeric("moldTemp", named("Mold temp", "Temp. molde"), FINISH.iter().flat_map(|row| [row.1; 3]).chain([NEXT_MOLD; 2]).collect()),
        words("finish", named("Surface finish", "Acabado"), |lang| {
            text_cells(FINISH.iter().flat_map(|_| GRADES).map(|grade| grade.get(lang)))
        }),
        numeric("graded", named("Caps graded", "Tapas calificadas"), FINISH.iter().flat_map(|row| row.2).collect()),
        words("rejectPress", named("Reject press", "Prensa del rechazo"), |lang| {
            text_cells(REJECTS.iter().flat_map(|row| [row.0; 3]).map(|number| press(number, lang)))
        }),
        numeric("rejectTemp", named("Reject barrel temp", "Temp. barril del rechazo"), REJECTS.iter().flat_map(|row| [row.1; 3]).collect()),
        words("rejectDefect", named("Reject defect", "Defecto del rechazo"), |lang| {
            text_cells(REJECTS.iter().flat_map(|_| REJECT_DEFECTS).map(|i| defect_name(&DEFECTS[i], lang)))
        }),
        numeric("rejected", named("Caps rejected", "Tapas rechazadas"), REJECTS.iter().flat_map(|row| row.2).collect()),
    ]
}

/// The press's ideal cycle time for one cap: a 14-second shot of a four-cavity mold, in seconds.
pub const CAP_CYCLE: f64 = 3.5;

fn week_shift(i: usize, lang: Lang) -> String {
    let days = if lang == Lang::En { ["Mon", "Tue", "Wed", "Thu", "Fri"] } else { ["Lun", "Mar", "Mié", "Jue", "Vie"] };
    format!("{} {}", days[i / 3], i % 3 + 1)
}

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

fn numeric(key: &'static str, name: Localized, values: Vec<f64>) -> ExampleColumn {
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(number_cells(values))), formula: None }
}

fn sizes(c: &super::example::ColumnName, key: &str) -> statlab_data::json::Js {
    object([("kind", text("column")), ("column", text(c(key)))])
}

fn fixed_size(value: f64) -> statlab_data::json::Js {
    object([("kind", text("number")), ("value", number(value))])
}

pub fn molding_defects() -> Example {
    let inspected = numbers(MOLD_INSPECTED);
    let weight = numbers(MOLD_WEIGHT);
    let mut columns = vec![
        ExampleColumn {
            key: "day",
            name: named("Day", "Día"),
            kind: ColumnType::Date,
            values: Some(ColumnValues::Same(number_cells((0..inspected.len()).map(|i| start() + i as f64 * DAY)))),
            formula: None,
        },
        numeric("inspected", named("Inspected", "Inspeccionadas"), inspected),
        numeric("defective", named("Defective", "Defectuosas"), numbers(MOLD_DEFECTIVE)),
        numeric("audit", named("Audit defective", "Defectuosas auditoría"), numbers(MOLD_AUDIT)),
        numeric("blemishes", named("Tray blemishes", "Manchas charola"), numbers(MOLD_BLEMISHES)),
        numeric("examined", named("Caps examined", "Tapas revisadas"), numbers(MOLD_CAPS_EXAMINED)),
        numeric("surface", named("Surface defects", "Defectos superficie"), numbers(MOLD_SURFACE)),
        numeric("barrel", named("Barrel temp", "Temp. barril"), numbers(MOLD_TEMP)),
        ExampleColumn {
            key: "defect",
            name: named("Defect", "Defecto"),
            kind: ColumnType::Text,
            values: Some(ColumnValues::ByLang(Box::new(|lang| {
                text_cells(DEFECTS.iter().map(|defect| if lang == Lang::En { defect.en } else { defect.es }))
            }))),
            formula: None,
        },
        numeric("count", named("Count", "Cantidad"), DEFECTS.iter().map(|defect| total(&defect.shifts)).collect()),
        numeric(
            "cost",
            named("Cost", "Costo"),
            DEFECTS.iter().map(|defect| js::round(total(&defect.shifts) * defect.unit_cost * 100.0) / 100.0).collect(),
        ),
    ];
    for (i, (key, name)) in SHIFTS.into_iter().enumerate() {
        columns.push(numeric(key, name, DEFECTS.iter().map(|defect| defect.shifts[i]).collect()));
    }
    for (key, en, es) in BRANCHES {
        columns.push(ExampleColumn {
            key,
            name: named(en, es),
            kind: ColumnType::Text,
            values: Some(ColumnValues::ByLang(causes(key))),
            formula: None,
        });
    }
    columns.push(ExampleColumn {
        key: "rejects",
        name: named("Last shift rejects", "Rechazos último turno"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| text_cells(LAST_SHIFT.iter().map(|&i| defect_name(&DEFECTS[i], lang)))))),
        formula: None,
    });
    columns.push(numeric("shortShots", named("Caps between short shots", "Tapas entre piezas incompletas"), SHORT_SHOTS.to_vec()));
    columns.push(numeric("stopHours", named("Hours between stops", "Horas entre paros"), STOP_HOURS.to_vec()));
    columns.push(numeric("thisWeek", named("This week", "Esta semana"), THIS_WEEK.to_vec()));
    // The 25 days' defects by type and shift, one row per pair: the shift columns stacked.
    columns.push(ExampleColumn {
        key: "type",
        name: named("Defect type", "Tipo de defecto"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| text_cells(DEFECTS.iter().flat_map(|defect| [defect_name(defect, lang); 3]))))),
        formula: None,
    });
    columns.push(ExampleColumn {
        key: "shift",
        name: named("Shift", "Turno"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::Same(text_cells(DEFECTS.iter().flat_map(|_| ["A", "B", "C"])))),
        formula: None,
    });
    columns.push(numeric("defects", named("Defects", "Defectos"), DEFECTS.iter().flat_map(|defect| defect.shifts).collect()));
    columns.push(numeric("cap", named("Cap", "Tapa"), study_rows().map(|(cap, _, _)| (cap + 1) as f64).collect()));
    columns.push(ExampleColumn {
        key: "inspector",
        name: named("Inspector", "Inspector"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::Same(text_cells(study_rows().map(|(_, name, _)| name)))),
        formula: None,
    });
    columns.push(ExampleColumn {
        key: "verdict",
        name: named("Verdict", "Veredicto"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| text_cells(study_rows().map(|(_, _, letter)| verdict(letter, lang)))))),
        formula: None,
    });
    columns.push(ExampleColumn {
        key: "lab",
        name: named("Lab verdict", "Veredicto laboratorio"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| text_cells(study_rows().map(|(cap, _, _)| verdict(LAB.as_bytes()[cap], lang)))))),
        formula: None,
    });
    columns.push(ExampleColumn {
        key: "pressShift",
        name: named("Press shift", "Turno de la prensa"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| text_cells((0..WEEK.len()).map(|i| week_shift(i, lang)))))),
        formula: None,
    });
    for (k, (key, en, es)) in [
        ("planned", "Planned min", "Min planificados"),
        ("breakdowns", "Breakdown min", "Min de averías"),
        ("setups", "Setup min", "Min de preparación"),
        ("smallStops", "Small stop min", "Min de paradas menores"),
        ("molded", "Caps molded", "Tapas moldeadas"),
        ("good", "Good caps", "Tapas buenas"),
        ("startup", "Startup scrap", "Desecho de arranque"),
    ]
    .into_iter()
    .enumerate()
    {
        columns.push(numeric(key, named(en, es), WEEK.iter().map(|row| row[k]).collect()));
    }
    let cavity = (0..weight.len()).map(|i| (i % 4 + 1) as f64).collect();
    columns.push(numeric("weight", named("Weight", "Peso"), weight));
    columns.push(numeric("cavity", named("Cavity", "Cavidad"), cavity));
    // P11: ordinal and nominal logistic regression.
    columns.extend(logistic_columns());

    Example {
        id: "molding-defects",
        file: named("molding-defects", "defectos-de-moldeo"),
        title: named("Defects in an injection-molding cell", "Defectos en una celda de moldeo por inyección"),
        summary: named(
            "Where do the defects come from? 25 days of inspection data from a cap-molding cell: P, NP, C and U charts that find one bad day, Pareto charts by count and by cost, bar and pie charts by shift, tests of the proportion defective and of the rates of blemishes and short shots, logistic and Poisson regressions of the rejects and surface defects on the barrel temperature, ordinal and nominal logistic regressions of the surface finish and of the kind of defect on the temperature and the press, a tally of one shift's rejects, chi-square tests of the defect mix and of its link to the shift, a cause-and-effect diagram, an agreement study of the cap inspectors against the lab, G and T charts of the caps and hours between short shots and stops, the OEE of a week of shifts, and cap weights by mold cavity.",
            "¿De dónde vienen los defectos? 25 días de inspección en una celda que moldea tapas: gráficas P, NP, C y U que encuentran un mal día, diagramas de Pareto por cantidad y por costo, gráficas de barras y circulares por turno, pruebas de la proporción defectuosa y de las tasas de manchas y de piezas incompletas, regresiones logística y de Poisson de los rechazos y los defectos de superficie sobre la temperatura del barril, regresiones logísticas ordinal y nominal del acabado y del tipo de defecto sobre la temperatura y la prensa, un recuento de los rechazos de un turno, pruebas de chi-cuadrada de la mezcla de defectos y de su relación con el turno, un diagrama de causa y efecto, un estudio de concordancia de los inspectores de tapas frente al laboratorio, gráficas G y T de las tapas y las horas entre piezas incompletas y entre paros, la OEE de una semana de turnos, y el peso de las tapas por cavidad.",
        ),
        columns,
        givens: &["4.2", "500", "610", "200", "1.10", "0.42", "3.5", "14", "40"],
        items: vec![
            N::intro,
            step("stat.control-charts.attributes.p", |c, _| {
                object([("columns", names(c, ["defective"])), ("subgroup", sizes(c, "inspected"))])
            }),
            N::pChart,
            step("stat.control-charts.attributes.laney-p", |c, _| {
                object([("columns", names(c, ["defective"])), ("subgroup", sizes(c, "inspected"))])
            }),
            N::laneyP,
            step("stat.control-charts.attributes.np", |c, _| object([("columns", names(c, ["audit"])), ("subgroup", fixed_size(200.0))])),
            N::npChart,
            step("stat.basic.one-proportion", |_, _| {
                object([
                    ("summary", object([("events", number(458.0)), ("trials", number(13909.0))])),
                    ("hypothesized", number(0.04)),
                    ("alternative", text("less")),
                ])
            }),
            N::oneProportion,
            step("stat.power.one-proportion", |_, _| {
                object([
                    ("sizes", list([])),
                    ("proportions", list([number(0.035), number(0.037)])),
                    ("powers", list([number(0.9)])),
                    ("hypothesized", number(0.04)),
                    ("alternative", text("less")),
                ])
            }),
            N::powerOneProportion,
            step("stat.basic.two-proportions", |_, _| {
                object([(
                    "summary",
                    object([
                        ("first", object([("events", number(458.0)), ("trials", number(13909.0))])),
                        ("second", object([("events", number(156.0)), ("trials", number(5000.0))])),
                    ]),
                )])
            }),
            N::twoProportions,
            step("stat.power.two-proportions", |_, _| {
                object([
                    ("sizes", list([number(5000.0)])),
                    ("proportions", list([number(0.04), number(0.045)])),
                    ("powers", list([])),
                    ("baseline", number(0.033)),
                ])
            }),
            N::powerTwoProportions,
            step("stat.control-charts.attributes.c", |c, _| object([("columns", names(c, ["blemishes"]))])),
            N::cChart,
            step("stat.basic.one-poisson", |c, _| {
                object([("columns", names(c, ["blemishes"])), ("hypothesized", number(5.0)), ("alternative", text("less"))])
            }),
            N::onePoisson,
            step("stat.basic.poisson-fit", |c, _| object([("column", text(c("blemishes")))])),
            N::poissonFit,
            step("stat.control-charts.attributes.u", |c, _| {
                object([("columns", names(c, ["surface"])), ("subgroup", sizes(c, "examined"))])
            }),
            N::uChart,
            step("stat.control-charts.attributes.laney-u", |c, _| {
                object([("columns", names(c, ["surface"])), ("subgroup", sizes(c, "examined"))])
            }),
            N::laneyU,
            step("stat.quality.capability.binomial", |c, _| {
                object([("columns", names(c, ["defective"])), ("size", sizes(c, "inspected"))])
            }),
            N::capabilityBinomial,
            step("stat.quality.capability.poisson", |c, _| {
                object([("columns", names(c, ["surface"])), ("size", sizes(c, "examined")), ("opportunities", number(6.0))])
            }),
            N::capabilityPoisson,
            step("stat.control-charts.rare-events.g", |c, _| object([("columns", names(c, ["shortShots"])), ("baseline", number(16.0))])),
            N::gChart,
            step("stat.control-charts.rare-events.t", |c, _| object([("columns", names(c, ["stopHours"])), ("baseline", number(16.0))])),
            N::tChart,
            step("stat.quality.oee", |c, _| {
                object([
                    ("labels", text(c("pressShift"))),
                    ("planned", text(c("planned"))),
                    ("breakdowns", text(c("breakdowns"))),
                    ("setups", text(c("setups"))),
                    ("smallStops", text(c("smallStops"))),
                    ("cycleValue", number(CAP_CYCLE)),
                    ("total", text(c("molded"))),
                    ("good", text(c("good"))),
                    ("startupRejects", text(c("startup"))),
                ])
            }),
            N::oee,
            step("stat.regression.binary-logistic", |c, _| {
                object([
                    ("response", text(c("defective"))),
                    ("trials", text(c("inspected"))),
                    ("continuous", names(c, ["barrel"])),
                    ("predict", Js::Bool(true)),
                ])
            }),
            N::binaryLogistic,
            step("stat.regression.poisson", |c, _| {
                object([("response", text(c("surface"))), ("exposure", text(c("examined"))), ("continuous", names(c, ["barrel"]))])
            }),
            N::poissonRegression,
            step("stat.quality.pareto", |c, _| object([("defects", text(c("defect"))), ("frequencies", text(c("count")))])),
            N::paretoCount,
            step("stat.quality.pareto", |c, _| object([("defects", text(c("defect"))), ("frequencies", text(c("cost")))])),
            N::paretoCost,
            step("stat.tables.tally", |c, _| object([("columns", names(c, ["rejects"])), ("cumulative", Js::Bool(true))])),
            N::tally,
            step("stat.tables.chi-square-fit", |c, _| {
                object([
                    ("column", text(c("thisWeek"))),
                    ("names", text(c("defect"))),
                    ("test", text("historical")),
                    ("proportions", text(c("count"))),
                ])
            }),
            N::chiSquareFit,
            step("graph.bar", |c, _| {
                object([
                    ("bars", text("table")),
                    ("ys", names(c, ["shiftA", "shiftB", "shiftC"])),
                    ("categories", names(c, ["defect"])),
                    ("layout", text("cluster")),
                    ("order", text("worksheet")),
                ])
            }),
            N::barChart,
            step("stat.tables.cross-tabulation", |c, _| {
                object([
                    ("rowVariable", text(c("type"))),
                    ("columnVariable", text(c("shift"))),
                    ("frequencies", text(c("defects"))),
                    ("percents", text("column")),
                    ("residuals", Js::Bool(true)),
                ])
            }),
            N::crossTabulation,
            step("stat.basic.two-poisson", |_, _| {
                object([
                    (
                        "summary",
                        object([
                            ("first", object([("total", number(40.0)), ("n", number(25.0))])),
                            ("second", object([("total", number(76.0)), ("n", number(25.0))])),
                        ]),
                    ),
                    ("alternative", text("less")),
                ])
            }),
            N::twoPoisson,
            step("graph.pie", |c, _| {
                object([
                    ("pies", text("table")),
                    ("columns", names(c, ["shiftA", "shiftB", "shiftC"])),
                    ("categories", text(c("defect"))),
                    ("order", text("worksheet")),
                ])
            }),
            N::pieChart,
            step("stat.quality.cause-effect", |c, lang| {
                object([
                    ("effect", text(N::effect.get(lang))),
                    ("branches", list(BRANCHES.map(|(key, _, _)| object([("label", text(c(key))), ("column", text(c(key)))])))),
                ])
            }),
            N::causeEffect,
            step("stat.quality.attribute-agreement", |c, _| {
                object([
                    ("rating", text(c("verdict"))),
                    ("sample", text(c("cap"))),
                    ("appraiser", text(c("inspector"))),
                    ("standard", text(c("lab"))),
                ])
            }),
            N::agreement,
            step("stat.quality.acceptance-sampling", |_, _| object([("aql", number(1.0)), ("rql", number(5.0)), ("lot", number(5000.0))])),
            N::acceptancePlan,
            step("stat.quality.acceptance-sampling", |_, _| {
                object([
                    ("mode", text("compare")),
                    ("aql", number(1.0)),
                    ("rql", number(5.0)),
                    ("lot", number(5000.0)),
                    ("sizes", list([number(50.0), number(132.0)])),
                    ("acceptance", list([number(1.0), number(3.0)])),
                ])
            }),
            N::acceptanceCompare,
            step("stat.control-charts.subgroups.xbar-s", |c, _| {
                object([("columns", names(c, ["weight"])), ("subgroup", fixed_size(10.0))])
            }),
            step("stat.control-charts.subgroups.s", |c, _| object([("columns", names(c, ["weight"])), ("subgroup", fixed_size(10.0))])),
            N::weightCharts,
            step("graph.dotplot", |c, _| object([("columns", names(c, ["weight"])), ("group", text(c("cavity")))])),
            N::dotplot,
            step("graph.advanced.heatmap", |c, _| {
                object([
                    ("rowVariable", text(c("type"))),
                    ("columnVariable", text(c("shift"))),
                    ("value", text(c("defects"))),
                    ("statistic", text("sum")),
                ])
            }),
            N::heatmap,
            step("stat.tables.tabulated", |c, _| {
                object([
                    ("rowVariable", text(c("cavity"))),
                    ("columns", names(c, ["weight"])),
                    ("statistics", list(["count", "mean", "stdev", "minimum", "maximum"].map(text))),
                ])
            }),
            N::tabulated,
            // P11: ordinal and nominal logistic regression.
            step("stat.regression.ordinal-logistic", |c, lang| {
                object([
                    ("response", text(c("finish"))),
                    ("frequencies", text(c("graded"))),
                    ("order", list(GRADES.map(|grade| text(grade.get(lang))))),
                    ("continuous", names(c, ["moldTemp"])),
                    ("categorical", names(c, ["finishPress"])),
                    ("predict", Js::Bool(true)),
                ])
            }),
            N::ordinalLogistic,
            step("stat.regression.nominal-logistic", |c, lang| {
                object([
                    ("response", text(c("rejectDefect"))),
                    ("frequencies", text(c("rejected"))),
                    ("reference", text(defect_name(&DEFECTS[0], lang))),
                    ("continuous", names(c, ["rejectTemp"])),
                    ("categorical", names(c, ["rejectPress"])),
                ])
            }),
            N::nominalLogistic,
            N::conclusion,
        ],
    }
}
