//! Example 1 (v1's `src/examples/shaftDiameters.ts`): is a CNC lathe stable and capable?
//! Descriptive statistics, normality, a sign test, graphs over time, variables control charts, a run
//! chart, a runs test, the
//! chunky-data check, a gage R&R study of the micrometer, an expanded one of the plant's
//! micrometers, an attribute study of the snap gauge and
//! capability analysis, then a dominant-cause search: a measurement agreement plot, a multi-vari
//! chart, a variability chart and a realistic tolerance parallelogram.

use statlab_data::json::Js;
use statlab_data::worksheet::ColumnType;

use super::data::{
    SHAFT_BLOCK, SHAFT_BLOCK_READING, SHAFT_CALIPER, SHAFT_COOLANT, SHAFT_DIAMETER, SHAFT_FIRST_READING, SHAFT_GAGE, SHAFT_MICROMETERS,
    SHAFT_MV_DIAMETER, SHAFT_RING, SHAFT_RUNOUT, SHAFT_SECOND_READING, SHAFT_SNAP_ACCEPTED, SHAFT_SNAP_REFERENCE, SHAFT_SPINDLE,
    SHAFT_SPINDLE_DIAMETER, numbers,
};
use super::example::{ColumnValues, Example, ExampleColumn, list, names, number, number_cells, object, step, text, text_cells};
use super::notes::shaft as N;
use crate::i18n::Localized;
use statlab_data::js;

const SUBGROUPS: usize = 25;
const SIZE: usize = 5;
const HOUR: f64 = 3_600_000.0;
/// The gage study: 10 shafts, 3 operators, 2 rounds.
const GAGE_PARTS: usize = 10;
const GAGE_READINGS: usize = 60;
/// The comparison of micrometers: 6 shafts, 3 micrometers, 3 operators, 2 rounds.
const COMPARED_PARTS: usize = 6;
const COMPARED_READINGS: usize = 108;
/// The multi-vari study: 5 hours, 5 consecutive shafts an hour, 3 positions a shaft.
const MV_READINGS: usize = 75;
const MV_POSITIONS: [f64; 3] = [20.0, 60.0, 100.0];

/// 30 November 2026, 06:00, when the first shift starts.
fn start() -> f64 {
    js::date_utc(2026.0, 10.0, 30.0).unwrap_or(f64::NAN) + 6.0 * HOUR
}

fn shift_of(subgroup: usize) -> &'static str {
    if subgroup <= 8 {
        "A"
    } else if subgroup <= 16 {
        "B"
    } else {
        "C"
    }
}

/// `{ lsl: 24.95, usl: 25.05, target: 25 }`.
const LIMITS: [(&str, f64); 3] = [("lsl", 24.95), ("usl", 25.05), ("target", 25.0)];

/// The caliper against the micrometer (P11): 16 turned parts from 10 to 55 mm, each measured
/// twice with the micrometer and twice with the caliper (mm).
const SIZES: [(f64, f64, f64, f64); 16] = [
    (9.998, 9.999, 9.98, 9.98),
    (12.005, 12.004, 12.02, 12.0),
    (14.992, 14.997, 15.0, 15.0),
    (15.982, 15.983, 15.96, 15.98),
    (17.989, 17.992, 17.98, 17.98),
    (19.982, 19.983, 19.98, 19.98),
    (21.999, 22.0, 22.0, 22.0),
    (25.024, 25.024, 25.02, 25.0),
    (27.991, 27.991, 28.0, 27.98),
    (29.989, 29.989, 30.0, 30.0),
    (32.005, 32.007, 32.02, 32.02),
    (35.006, 35.007, 35.0, 35.02),
    (40.002, 40.004, 40.02, 40.02),
    (44.983, 44.981, 45.0, 45.0),
    (49.997, 50.001, 50.02, 50.02),
    (55.012, 55.013, 55.02, 55.04),
];

fn subgroups() -> Js {
    object([("kind", text("number")), ("value", number(SIZE as f64))])
}

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

pub fn shaft_diameters() -> Example {
    Example {
        id: "shaft-diameters",
        file: named("shaft-diameters", "diametros-de-ejes"),
        title: named("Shaft diameters on a CNC lathe", "Diámetros de ejes en un torno CNC"),
        summary: named(
            "Is a lathe stable and capable? 125 pump shafts in 25 hourly subgroups: descriptive statistics, normality, a sign test of the median, control charts that catch a chipped insert, a runs test, a caliper too coarse for the job, a gage R&R study of the micrometer, an orthogonal regression of a caliper against it from 10 to 55 mm, Cp and Cpk against 25.000 ± 0.050 mm with the drift between hours counted, the capability of the shafts' skewed runout by a Weibull fit, a Box-Cox transformation and the data's own percentiles, and a dominant-cause search: a measurement agreement plot, a multi-vari chart and a variability chart that point to the morning's drift, and a tolerance parallelogram for the spindle's temperature.",
            "¿El torno es estable y capaz? 125 ejes de bomba en 25 subgrupos por hora: estadística descriptiva, normalidad, una prueba de los signos de la mediana, gráficas de control que detectan un inserto despostillado, una prueba de corridas, un calibrador demasiado burdo para el trabajo, un estudio R&R del micrómetro, una regresión ortogonal de un calibrador contra él de 10 a 55 mm, Cp y Cpk contra 25.000 ± 0.050 mm contando la deriva entre horas, la capacidad del cabeceo sesgado de los ejes con un ajuste de Weibull, una transformación de Box-Cox y los percentiles de los propios datos, y una búsqueda de la causa dominante: una gráfica de concordancia de mediciones, una gráfica multi-vari y una de variabilidad que apuntan a la deriva de la mañana, y un paralelogramo de tolerancia para la temperatura del husillo.",
        ),
        columns: vec![
            ExampleColumn {
                key: "subgroup",
                name: named("Subgroup", "Subgrupo"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((0..SUBGROUPS * SIZE).map(|i| (i / SIZE + 1) as f64)))),
                formula: None,
            },
            ExampleColumn {
                key: "shift",
                name: named("Shift", "Turno"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::Same(text_cells((0..SUBGROUPS * SIZE).map(|i| shift_of(i / SIZE + 1))))),
                formula: None,
            },
            ExampleColumn {
                key: "diameter",
                name: named("Diameter", "Diámetro"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_DIAMETER)))),
                formula: None,
            },
            ExampleColumn {
                key: "runout",
                name: named("Runout", "Cabeceo"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_RUNOUT)))),
                formula: None,
            },
            ExampleColumn {
                key: "caliper",
                name: named("Caliper", "Calibrador"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_CALIPER)))),
                formula: None,
            },
            ExampleColumn {
                key: "hour",
                name: named("Hour", "Hora"),
                kind: ColumnType::Date,
                values: Some(ColumnValues::Same(number_cells((0..SUBGROUPS).map(|i| start() + i as f64 * HOUR)))),
                formula: None,
            },
            ExampleColumn {
                key: "coolant",
                name: named("Coolant", "Refrigerante"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_COOLANT)))),
                formula: None,
            },
            ExampleColumn {
                key: "gagePart",
                name: named("Study shaft", "Eje del estudio"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((0..GAGE_READINGS).map(|i| (i % GAGE_PARTS + 1) as f64)))),
                formula: None,
            },
            ExampleColumn {
                key: "operator",
                name: named("Operator", "Operador"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::Same(text_cells((0..GAGE_READINGS).map(|i| ["A", "B", "C"][i / GAGE_PARTS % 3])))),
                formula: None,
            },
            ExampleColumn {
                key: "micrometer",
                name: named("Micrometer", "Micrómetro"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_GAGE)))),
                formula: None,
            },
            ExampleColumn {
                key: "ring",
                name: named("Setting ring", "Anillo patrón"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_RING)))),
                formula: None,
            },
            ExampleColumn {
                key: "block",
                name: named("Gauge block", "Bloque patrón"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_BLOCK)))),
                formula: None,
            },
            ExampleColumn {
                key: "blockReading",
                name: named("Block reading", "Lectura del bloque"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_BLOCK_READING)))),
                formula: None,
            },
            ExampleColumn {
                key: "snapShaft",
                name: named("Snap gauge shaft", "Eje del calibre de herradura"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((1..=8).map(f64::from)))),
                formula: None,
            },
            ExampleColumn {
                key: "snapReference",
                name: named("True diameter", "Diámetro verdadero"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_SNAP_REFERENCE)))),
                formula: None,
            },
            ExampleColumn {
                key: "snapAccepted",
                name: named("Snap gauge passes", "Pases del calibre"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_SNAP_ACCEPTED)))),
                formula: None,
            },
            ExampleColumn {
                key: "mvHour",
                name: named("Study hour", "Hora del estudio"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((0..MV_READINGS).map(|i| (i / 15 + 1) as f64)))),
                formula: None,
            },
            ExampleColumn {
                key: "mvShaft",
                name: named("Shaft in the hour", "Eje de la hora"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((0..MV_READINGS).map(|i| (i / 3 % 5 + 1) as f64)))),
                formula: None,
            },
            ExampleColumn {
                key: "mvPosition",
                name: named("Position (mm)", "Posición (mm)"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((0..MV_READINGS).map(|i| MV_POSITIONS[i % 3])))),
                formula: None,
            },
            ExampleColumn {
                key: "mvDiameter",
                name: named("Diameter at position", "Diámetro en la posición"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_MV_DIAMETER)))),
                formula: None,
            },
            ExampleColumn {
                key: "firstReading",
                name: named("First reading", "Primera lectura"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_FIRST_READING)))),
                formula: None,
            },
            ExampleColumn {
                key: "secondReading",
                name: named("Second reading", "Segunda lectura"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_SECOND_READING)))),
                formula: None,
            },
            ExampleColumn {
                key: "spindle",
                name: named("Spindle temperature", "Temperatura del husillo"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_SPINDLE)))),
                formula: None,
            },
            ExampleColumn {
                key: "spindleDiameter",
                name: named("Diameter at temperature", "Diámetro a esa temperatura"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_SPINDLE_DIAMETER)))),
                formula: None,
            },
            // The comparison of micrometers, for the expanded gage R&R.
            ExampleColumn {
                key: "comparedShaft",
                name: named("Comparison shaft", "Eje de comparación"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells((0..COMPARED_READINGS).map(|i| (i % COMPARED_PARTS + 1) as f64)))),
                formula: None,
            },
            ExampleColumn {
                key: "comparedBy",
                name: named("Compared by", "Comparado por"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::Same(text_cells((0..COMPARED_READINGS).map(|i| ["A", "B", "C"][i / (3 * COMPARED_PARTS) % 3])))),
                formula: None,
            },
            ExampleColumn {
                key: "comparedMicrometer",
                name: named("Which micrometer", "Cuál micrómetro"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::Same(text_cells((0..COMPARED_READINGS).map(|i| ["M1", "M2", "M3"][i / COMPARED_PARTS % 3])))),
                formula: None,
            },
            ExampleColumn {
                key: "comparedReading",
                name: named("Comparison reading", "Lectura de comparación"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(numbers(SHAFT_MICROMETERS)))),
                formula: None,
            },
            // P11: the caliper against the micrometer over every size.
            ExampleColumn {
                key: "sizeMicrometer1",
                name: named("Sizes, micrometer 1", "Tamaños, micrómetro 1"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(SIZES.map(|size| size.0)))),
                formula: None,
            },
            ExampleColumn {
                key: "sizeMicrometer2",
                name: named("Sizes, micrometer 2", "Tamaños, micrómetro 2"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(SIZES.map(|size| size.1)))),
                formula: None,
            },
            ExampleColumn {
                key: "sizeCaliper1",
                name: named("Sizes, caliper 1", "Tamaños, calibrador 1"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(SIZES.map(|size| size.2)))),
                formula: None,
            },
            ExampleColumn {
                key: "sizeCaliper2",
                name: named("Sizes, caliper 2", "Tamaños, calibrador 2"),
                kind: ColumnType::Numeric,
                values: Some(ColumnValues::Same(number_cells(SIZES.map(|size| size.3)))),
                formula: None,
            },
        ],
        givens: &["25.000", "0.050", "0.003"],
        items: vec![
            N::intro,
            step("stat.basic.descriptive", |c, _| object([("columns", names(c, ["diameter"]))])),
            N::descriptive,
            step("graph.histogram", |c, _| object([("columns", names(c, ["diameter"])), ("fit", Js::Bool(true))])),
            N::histogram,
            step("stat.basic.normality", |c, _| object([("column", text(c("diameter"))), ("test", text("ad"))])),
            N::normality,
            step("stat.basic.graphical-summary", |c, _| object([("columns", names(c, ["diameter"]))])),
            N::graphicalSummary,
            step("stat.basic.one-t", |c, _| object([("columns", names(c, ["diameter"])), ("hypothesized", number(25.0))])),
            N::oneT,
            step("stat.power.one-t", |_, _| {
                object([
                    ("sizes", list([number(125.0)])),
                    ("differences", list([number(0.002), number(0.004)])),
                    ("powers", list([])),
                    ("sigma", number(0.012)),
                ])
            }),
            N::powerOneT,
            step("stat.power.estimation", |_, _| {
                object([("parameter", text("mean")), ("planning", number(0.012)), ("margins", list([number(0.002), number(0.001)]))])
            }),
            N::estimation,
            step("stat.nonparametrics.sign", |c, _| object([("columns", names(c, ["diameter"])), ("hypothesized", number(25.0))])),
            N::sign,
            step("graph.probability", |c, _| object([("columns", names(c, ["diameter"])), ("distribution", text("normal"))])),
            N::probability,
            step("graph.time-series", |c, _| object([("columns", names(c, ["coolant"])), ("stamp", text(c("hour")))])),
            N::timeSeries,
            step("stat.control-charts.individuals.i-mr", |c, _| object([("columns", names(c, ["coolant"]))])),
            N::coolantChart,
            step("stat.control-charts.subgroups.xbar-r", |c, _| {
                object([
                    ("columns", names(c, ["diameter"])),
                    ("subgroup", object([("kind", text("column")), ("column", text(c("subgroup")))])),
                ])
            }),
            N::xbarR,
            step("stat.control-charts.subgroups.xbar", |c, _| {
                object([
                    ("columns", names(c, ["diameter"])),
                    ("subgroup", subgroups()),
                    ("sigma", text("pooled")),
                    ("tests", list((1..=8).map(|test| number(f64::from(test))))),
                ])
            }),
            step("stat.control-charts.subgroups.r", |c, _| object([("columns", names(c, ["diameter"])), ("subgroup", subgroups())])),
            N::xbarAndR,
            step("stat.control-charts.subgroups.i-mr-r-s", |c, _| {
                object([
                    ("columns", names(c, ["diameter"])),
                    ("subgroup", object([("kind", text("column")), ("column", text(c("subgroup")))])),
                ])
            }),
            N::betweenWithin,
            step("stat.control-charts.subgroups.zone", |c, _| object([("columns", names(c, ["diameter"])), ("subgroup", subgroups())])),
            N::zone,
            step("stat.control-charts.acceptance", |c, _| {
                let [lsl, usl, _] = LIMITS.map(|(key, value)| (key, number(value)));
                object([("columns", names(c, ["diameter"])), ("subgroup", subgroups()), lsl, usl, ("p1", number(0.1)), ("p2", number(2.0))])
            }),
            N::acceptanceChart,
            step("stat.quality.run-chart", |c, _| {
                object([("columns", names(c, ["diameter"])), ("subgroup", subgroups()), ("plot", text("mean"))])
            }),
            N::runChart,
            step("stat.nonparametrics.runs", |c, _| object([("columns", names(c, ["diameter"]))])),
            N::runs,
            step("graph.boxplot", |c, _| {
                object([("columns", names(c, ["diameter"])), ("group", text(c("shift"))), ("showMean", Js::Bool(true))])
            }),
            step("graph.individual-value", |c, _| {
                object([("columns", names(c, ["diameter"])), ("group", text(c("shift"))), ("showMean", Js::Bool(true))])
            }),
            N::shifts,
            step("stat.quality.chunky-data", |c, _| object([("columns", names(c, ["caliper"])), ("subgroup", subgroups())])),
            step("stat.quality.chunky-data", |c, _| object([("columns", names(c, ["diameter"])), ("subgroup", subgroups())])),
            N::chunky,
            step("stat.basic.paired-t", |c, _| object([("first", text(c("caliper"))), ("second", text(c("diameter")))])),
            N::paired,
            step("stat.power.paired-t", |_, _| {
                object([
                    ("sizes", list([])),
                    ("differences", list([number(0.001), number(0.002)])),
                    ("powers", list([number(0.9)])),
                    ("sigma", number(0.006)),
                ])
            }),
            N::powerPaired,
            step("stat.equivalence.paired", |c, _| {
                object([
                    ("test", text(c("caliper"))),
                    ("reference", text(c("diameter"))),
                    ("lower", number(-0.005)),
                    ("upper", number(0.005)),
                ])
            }),
            N::equivalence,
            step("stat.quality.gage.crossed", |c, _| {
                object([
                    ("part", text(c("gagePart"))),
                    ("operator", text(c("operator"))),
                    ("column", text(c("micrometer"))),
                    ("method", text("anova")),
                    ("lower", number(24.95)),
                    ("upper", number(25.05)),
                    ("historical", number(0.012)),
                ])
            }),
            step("stat.quality.gage.crossed", |c, _| {
                object([
                    ("part", text(c("gagePart"))),
                    ("operator", text(c("operator"))),
                    ("column", text(c("micrometer"))),
                    ("method", text("xbarR")),
                    ("tolerance", number(0.1)),
                ])
            }),
            N::gage,
            step("stat.quality.gage.emp", |c, _| {
                object([("part", text(c("gagePart"))), ("operator", text(c("operator"))), ("column", text(c("micrometer")))])
            }),
            N::gageEmp,
            step("stat.quality.gage.run-chart", |c, _| {
                object([("part", text(c("gagePart"))), ("operator", text(c("operator"))), ("column", text(c("micrometer")))])
            }),
            N::gageRun,
            step("stat.quality.gage.type-1", |c, _| {
                object([
                    ("column", text(c("ring"))),
                    ("reference", number(25.0)),
                    ("lower", number(24.95)),
                    ("upper", number(25.05)),
                    ("resolution", number(0.001)),
                ])
            }),
            N::gageType1,
            step("stat.quality.gage.linearity-bias", |c, _| {
                object([("reference", text(c("block"))), ("column", text(c("blockReading"))), ("variation", number(0.072))])
            }),
            N::gageLinearity,
            step("stat.quality.gage.attribute", |c, _| {
                object([
                    ("part", text(c("snapShaft"))),
                    ("reference", text(c("snapReference"))),
                    ("column", text(c("snapAccepted"))),
                    ("trials", number(20.0)),
                    ("side", text("lower")),
                    ("limit", number(24.95)),
                ])
            }),
            N::gageAttribute,
            step("stat.quality.gage.vda-5", |c, _| {
                let component = |name: &str, stage: &str, kind: &str, value: f64, k: Option<f64>| {
                    object([
                        ("name", text(name)),
                        ("stage", text(stage)),
                        ("kind", text(kind)),
                        ("value", number(value)),
                        ("k", k.map_or(Js::Null, number)),
                    ])
                };
                object([
                    (
                        "components",
                        list([
                            component("Setting ring calibration", "ms", "expanded", 0.0006, Some(2.0)),
                            component("Micrometer step", "ms", "resolution", 0.001, None),
                            component("Shafts measured again", "mp", "repeatability", 0.00109, None),
                            component("Operators", "mp", "standard", 0.000868, None),
                            component("Room temperature", "mp", "rectangular", 0.0006, None),
                        ]),
                    ),
                    ("readings", text(c("ring"))),
                    ("reference", number(25.0)),
                    ("lsl", number(24.95)),
                    ("usl", number(25.05)),
                ])
            }),
            N::vda5,
            step("stat.quality.capability.normal", |c, _| {
                let [lsl, usl, target] = LIMITS.map(|(key, value)| (key, number(value)));
                object([
                    ("columns", names(c, ["diameter"])),
                    ("subgroup", subgroups()),
                    lsl,
                    usl,
                    target,
                    ("confidence", object([("level", number(95.0)), ("sides", text("two"))])),
                ])
            }),
            N::capability,
            step("stat.quality.capability.summary", |c, _| {
                let [lsl, usl, target] = LIMITS.map(|(key, value)| (key, number(value)));
                object([("columns", names(c, ["diameter"])), ("subgroup", subgroups()), lsl, usl, target])
            }),
            N::capabilitySummary,
            step("stat.quality.capability.between-within", |c, _| {
                let [lsl, usl, _] = LIMITS.map(|(key, value)| (key, number(value)));
                object([("columns", names(c, ["diameter"])), ("subgroup", subgroups()), lsl, usl])
            }),
            N::capabilityBetweenWithin,
            step("stat.quality.capability.nonnormal", |c, _| {
                object([("columns", names(c, ["runout"])), ("usl", number(20.0)), ("distribution", text("weibull"))])
            }),
            N::runoutNonnormal,
            step("stat.quality.box-cox", |c, _| object([("columns", names(c, ["runout"])), ("usl", number(20.0))])),
            N::runoutBoxCox,
            step("stat.quality.capability.nonparametric", |c, _| object([("columns", names(c, ["runout"])), ("usl", number(20.0))])),
            N::runoutNonparametric,
            step("stat.dominant-cause.measurement-agreement", |c, _| {
                object([("first", text(c("firstReading"))), ("second", text(c("secondReading")))])
            }),
            N::measurementAgreement,
            step("stat.quality.multi-vari", |c, _| {
                object([("response", text(c("mvDiameter"))), ("factors", names(c, ["mvHour", "mvShaft", "mvPosition"]))])
            }),
            N::multiVari,
            step("stat.quality.variability", |c, _| {
                object([("response", text(c("mvDiameter"))), ("factors", names(c, ["mvHour", "mvPosition"])), ("model", text("crossed"))])
            }),
            N::variability,
            step("stat.dominant-cause.tolerance-parallelogram", |c, _| {
                object([("x", text(c("spindle"))), ("y", text(c("spindleDiameter"))), ("lsl", number(24.95)), ("usl", number(25.05))])
            }),
            N::parallelogram,
            // P11: orthogonal regression of the caliper on the micrometer over every size.
            step("stat.regression.orthogonal", |c, _| {
                object([
                    ("response", names(c, ["sizeCaliper1", "sizeCaliper2"])),
                    ("predictor", names(c, ["sizeMicrometer1", "sizeMicrometer2"])),
                    // The errors' ratio from the repeats.
                    ("ratio", Js::Null),
                    ("at", list([number(10.0), number(25.0), number(50.0)])),
                ])
            }),
            N::sizes,
            step("assistant.capability", |c, _| {
                let [lsl, usl, target] = LIMITS.map(|(key, value)| (key, number(value)));
                let settings = object([("columns", names(c, ["diameter"])), ("subgroup", subgroups()), lsl, usl, target]);
                object([("analysis", object([("command", text("stat.quality.capability.normal")), ("settings", settings)]))])
            }),
            N::reportCard,
            // P11: one micrometer among the plant's many.
            step("stat.quality.gage.expanded", |c, _| {
                object([
                    ("part", text(c("comparedShaft"))),
                    ("operator", text(c("comparedBy"))),
                    ("factors", list([text(c("comparedMicrometer"))])),
                    ("column", text(c("comparedReading"))),
                    ("lower", number(24.95)),
                    ("upper", number(25.05)),
                    ("historical", number(0.012)),
                ])
            }),
            N::gageExpanded,
            // P11: distribution identification, the Johnson transformation and automated capability.
            step("stat.quality.distribution-id", |c, _| object([("columns", names(c, ["runout"]))])),
            N::runoutIdentified,
            step("stat.quality.johnson", |c, _| object([("columns", names(c, ["runout"]))])),
            N::runoutJohnson,
            step("stat.quality.capability.automated", |c, _| {
                object([("columns", names(c, ["runout"])), ("subgroup", subgroups()), ("usl", number(20.0))])
            }),
            N::runoutAutomated,
            N::conclusion,
        ],
    }
}
