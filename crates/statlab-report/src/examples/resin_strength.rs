//! Example 3 (v1's `src/examples/resinStrength.ts`): which resin supplier should a lab approve? A
//! calculated column, interval plots, a one-way ANOVA with Tukey's comparisons, analysis of means,
//! a test for equal variances, the Kruskal-Wallis and Mood’s median tests, scatterplots, a matrix plot and a bubble plot, a mixture
//! trial of the three resins blended, a distribution plot of
//! the risk below the minimum strength, a Weibull probability plot of fatigue life, and I and MR
//! charts of incoming lots, T², generalized variance and MEWMA charts of strength and
//! elongation together, and a parallel coordinates plot of the four measurements by supplier.

use statlab_data::json::Js;
use statlab_data::worksheet::ColumnType;

use super::data::{RESIN_AREA, RESIN_CYCLES, RESIN_ELONGATION, RESIN_LOAD, RESIN_MOISTURE, RESIN_TEMPERATURE, RESIN_VISCOSITY, numbers};
use super::example::{
    ColumnValues, Example, ExampleColumn, calculation, list, names, number, number_cells, object, step, text, text_cells,
};
use super::notes::resin as N;
use crate::i18n::Localized;

/// The lowest tensile strength the part's drawing accepts, MPa.
pub const MINIMUM_STRENGTH: f64 = 45.0;
/// Supplier B's strength as the distribution plot draws it: the mean and standard deviation, rounded.
pub const SUPPLIER_B: (f64, f64) = (48.33, 1.44);

/// The blend trial: 300 g batches of the three suppliers' pellets on a {3, 2} simplex lattice with
/// the centroid and the axial check blends, the pure resins and the centroid made twice, each
/// run's grams of A, B and C and the strength of its bars (MPa).
const BLENDS: [(f64, f64, f64, f64); 14] = [
    (300.0, 0.0, 0.0, 52.4),
    (0.0, 300.0, 0.0, 47.7),
    (0.0, 0.0, 300.0, 50.2),
    (150.0, 150.0, 0.0, 51.2),
    (150.0, 0.0, 150.0, 50.0),
    (0.0, 150.0, 150.0, 49.6),
    (100.0, 100.0, 100.0, 50.2),
    (200.0, 50.0, 50.0, 51.7),
    (50.0, 200.0, 50.0, 49.8),
    (50.0, 50.0, 200.0, 49.6),
    (300.0, 0.0, 0.0, 51.6),
    (0.0, 300.0, 0.0, 48.5),
    (0.0, 0.0, 300.0, 49.8),
    (100.0, 100.0, 100.0, 50.7),
];

fn values(column: Vec<f64>) -> Option<ColumnValues> {
    Some(ColumnValues::Same(number_cells(column)))
}

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

fn numeric(key: &'static str, name: Localized, values: &str) -> ExampleColumn {
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(number_cells(numbers(values)))), formula: None }
}

pub fn resin_strength() -> Example {
    let load = numbers(RESIN_LOAD);
    Example {
        id: "resin-strength",
        file: named("resin-strength", "resistencia-de-resina"),
        title: named("Choosing a resin supplier in the lab", "Elegir proveedor de resina en el laboratorio"),
        summary: named(
            "Which supplier’s resin is strong enough? 45 test bars from three suppliers: a column made with the calculator, an interval plot, a one-way ANOVA with Tukey’s comparisons, a test for equal variances, the Kruskal-Wallis and Mood’s median tests, scatter, matrix, bubble and parallel coordinates plots, a regression of strength on mold temperature, moisture and supplier with its terms chosen stepwise, the best subsets of the bars’ measurements, the settings that best meet the strength and elongation goals at once, a mixture trial of the three resins blended, the risk below the minimum strength on a distribution plot, fatigue life on a Weibull plot, I and MR charts of incoming lots, and T², generalized variance and MEWMA charts of strength and elongation together.",
            "¿La resina de qué proveedor es suficientemente resistente? 45 probetas de tres proveedores: una columna hecha con la calculadora, una gráfica de intervalos, un ANOVA de un factor con las comparaciones de Tukey, una prueba de varianzas iguales, las pruebas de Kruskal-Wallis y de la mediana de Mood, gráficas de dispersión, de matriz, de burbujas y de coordenadas paralelas, una regresión de la resistencia sobre la temperatura del molde, la humedad y el proveedor con sus términos elegidos por pasos, los mejores subconjuntos de las mediciones de las probetas, los valores que mejor cumplen a la vez las metas de resistencia y elongación, un experimento de mezclas de las tres resinas, el riesgo bajo la resistencia mínima en una gráfica de distribución, la vida a fatiga en una gráfica de Weibull, gráficas I y MR de los lotes que llegan y gráficas T², de varianza generalizada y MEWMA de la resistencia y la elongación juntas.",
        ),
        columns: vec![
            ExampleColumn {
                key: "supplier",
                name: named("Supplier", "Proveedor"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::Same(text_cells((0..load.len()).map(|i| &"ABC"[i / 15..i / 15 + 1])))),
                formula: None,
            },
            numeric("temperature", named("Mold temp", "Temp molde"), RESIN_TEMPERATURE),
            numeric("moisture", named("Moisture", "Humedad"), RESIN_MOISTURE),
            numeric("area", named("Area", "Área"), RESIN_AREA),
            numeric("load", named("Load", "Carga"), RESIN_LOAD),
            ExampleColumn {
                key: "strength",
                name: named("Strength", "Resistencia"),
                kind: ColumnType::Numeric,
                values: None,
                formula: Some(Box::new(|c| format!("round('{}' / '{}', 2)", c("load"), c("area")))),
            },
            numeric("elongation", named("Elongation", "Elongación"), RESIN_ELONGATION),
            numeric("viscosity", named("Viscosity", "Viscosidad"), RESIN_VISCOSITY),
            numeric("cycles", named("Cycles", "Ciclos"), RESIN_CYCLES),
            ExampleColumn {
                key: "blendA",
                name: named("Blend A (g)", "Mezcla A (g)"),
                kind: ColumnType::Numeric,
                values: values(BLENDS.iter().map(|b| b.0).collect()),
                formula: None,
            },
            ExampleColumn {
                key: "blendB",
                name: named("Blend B (g)", "Mezcla B (g)"),
                kind: ColumnType::Numeric,
                values: values(BLENDS.iter().map(|b| b.1).collect()),
                formula: None,
            },
            ExampleColumn {
                key: "blendC",
                name: named("Blend C (g)", "Mezcla C (g)"),
                kind: ColumnType::Numeric,
                values: values(BLENDS.iter().map(|b| b.2).collect()),
                formula: None,
            },
            ExampleColumn {
                key: "blendStrength",
                name: named("Blend strength", "Resistencia mezcla"),
                kind: ColumnType::Numeric,
                values: values(BLENDS.iter().map(|b| b.3).collect()),
                formula: None,
            },
        ],
        givens: &["0.01", "10,000", "446"],
        items: vec![
            N::intro,
            calculation("strength"),
            N::calculation,
            step("stat.basic.descriptive", |c, _| object([("columns", names(c, ["strength", "elongation"]))])),
            N::descriptive,
            step("graph.interval", |c, _| {
                object([
                    ("columns", names(c, ["strength"])),
                    ("group", text(c("supplier"))),
                    ("bars", text("ci")),
                    ("level", number(95.0)),
                    ("showData", Js::Bool(true)),
                ])
            }),
            N::interval,
            step("stat.anova.one-way", |c, _| {
                object([
                    ("columns", names(c, ["strength"])),
                    ("factor", text(c("supplier"))),
                    ("equalVariances", Js::Bool(true)),
                    ("level", number(95.0)),
                    ("comparisons", list([text("tukey")])),
                ])
            }),
            N::anova,
            step("stat.power.one-way", |_, _| {
                object([
                    ("levels", number(3.0)),
                    ("sizes", list([number(15.0)])),
                    ("differences", list([number(1.0), number(2.0)])),
                    ("powers", list([])),
                    ("sigma", number(1.7)),
                ])
            }),
            N::powerAnova,
            step("stat.anova.means", |c, _| {
                object([
                    ("column", text(c("strength"))),
                    ("distribution", text("normal")),
                    ("factor", text(c("supplier"))),
                    ("factor2", Js::Null),
                    ("size", Js::Null),
                    ("alpha", number(0.05)),
                ])
            }),
            N::anom,
            step("stat.anova.equal-variances", |c, _| {
                object([
                    ("columns", names(c, ["strength"])),
                    ("factor", text(c("supplier"))),
                    ("level", number(95.0)),
                    ("normal", Js::Bool(false)),
                ])
            }),
            N::equal_variances,
            step("stat.nonparametrics.kruskal-wallis", |c, _| object([("column", text(c("strength"))), ("factor", text(c("supplier")))])),
            N::kruskal,
            step("stat.nonparametrics.mood-median", |c, _| object([("column", text(c("strength"))), ("factor", text(c("supplier")))])),
            N::mood,
            step("stat.control-charts.individuals.z-mr", |c, _| {
                object([("columns", names(c, ["strength"])), ("part", text(c("supplier"))), ("sigmaBy", text("parts"))])
            }),
            N::zMr,
            step("stat.quality.capability.batch", |c, _| {
                object([
                    ("columns", names(c, ["strength"])),
                    ("subgroup", object([("kind", text("column")), ("column", text(c("supplier")))])),
                    ("lsl", number(45.0)),
                ])
            }),
            N::capabilityBatch,
            step("graph.scatterplot", |c, _| {
                object([
                    ("ys", names(c, ["strength"])),
                    ("x", text(c("temperature"))),
                    ("group", text(c("supplier"))),
                    ("line", text("linear")),
                ])
            }),
            N::scatterplot,
            step("graph.matrix", |c, _| {
                object([
                    ("columns", names(c, ["strength", "elongation", "temperature", "moisture"])),
                    ("layout", text("lower")),
                    ("line", Js::Bool(true)),
                ])
            }),
            N::matrix,
            step("stat.basic.correlation", |c, _| object([("columns", names(c, ["strength", "elongation", "temperature", "moisture"]))])),
            N::correlation,
            step("stat.basic.covariance", |c, _| object([("columns", names(c, ["strength", "moisture"]))])),
            N::covariance,
            step("stat.regression.fitted-line", |c, _| {
                object([
                    ("response", text(c("strength"))),
                    ("predictor", text(c("moisture"))),
                    ("model", text("linear")),
                    ("level", number(95.0)),
                    ("predict", list([number(0.05), number(0.15)])),
                    ("showCi", Js::Bool(true)),
                    ("showPi", Js::Bool(true)),
                    ("residuals", Js::Bool(true)),
                ])
            }),
            N::fitted_line,
            step("stat.regression.fit", |c, _| {
                object([
                    ("response", text(c("strength"))),
                    ("continuous", names(c, ["temperature", "moisture"])),
                    ("categorical", names(c, ["supplier"])),
                    ("model", text("linear")),
                    ("residuals", Js::Bool(true)),
                ])
            }),
            N::fit_regression,
            step("stat.regression.fit", |c, _| {
                object([
                    ("response", text(c("strength"))),
                    ("continuous", names(c, ["temperature", "moisture"])),
                    ("categorical", names(c, ["supplier"])),
                    ("model", text("interactions")),
                    ("selection", text("stepwise")),
                ])
            }),
            N::fit_stepwise,
            step("stat.regression.best-subsets", |c, _| {
                object([("response", text(c("strength"))), ("free", names(c, ["temperature", "moisture", "area"])), ("best", number(2.0))])
            }),
            N::best_subsets,
            step("stat.regression.optimizer", |c, _| {
                object([
                    (
                        "responses",
                        list([
                            object([
                                ("response", text(c("strength"))),
                                ("goal", text("maximize")),
                                ("lower", number(MINIMUM_STRENGTH)),
                                ("target", number(54.0)),
                                ("upper", Js::Null),
                                ("weight", number(1.0)),
                                ("importance", number(2.0)),
                            ]),
                            object([
                                ("response", text(c("elongation"))),
                                ("goal", text("maximize")),
                                ("lower", number(7.0)),
                                ("target", number(10.0)),
                                ("upper", Js::Null),
                                ("weight", number(1.0)),
                                ("importance", number(1.0)),
                            ]),
                        ]),
                    ),
                    ("continuous", names(c, ["temperature", "moisture"])),
                    ("categorical", names(c, ["supplier"])),
                    ("model", text("quadratic")),
                    ("level", number(95.0)),
                ])
            }),
            N::optimizer,
            step("stat.doe.mixture.analyze", |c, _| {
                object([
                    ("response", text(c("blendStrength"))),
                    ("components", names(c, ["blendA", "blendB", "blendC"])),
                    ("blocks", Js::Null),
                    ("model", text("quadratic")),
                ])
            }),
            N::blend,
            step("graph.bubble", |c, _| {
                object([
                    ("y", text(c("strength"))),
                    ("x", text(c("temperature"))),
                    ("size", text(c("moisture"))),
                    ("group", text(c("supplier"))),
                ])
            }),
            N::bubble,
            step("graph.distribution", |_, _| {
                object([
                    (
                        "distributions",
                        list([object([("id", text("normal")), ("values", list([number(SUPPLIER_B.0), number(SUPPLIER_B.1)]))])]),
                    ),
                    ("shade", object([("by", text("x")), ("area", text("left")), ("values", list([number(MINIMUM_STRENGTH)]))])),
                ])
            }),
            N::distribution,
            step("graph.probability", |c, _| object([("columns", names(c, ["cycles"])), ("distribution", text("weibull"))])),
            N::weibull,
            step("stat.control-charts.individuals.i", |c, _| object([("columns", names(c, ["viscosity"]))])),
            step("stat.control-charts.individuals.mr", |c, _| object([("columns", names(c, ["viscosity"]))])),
            N::lots,
            step("stat.control-charts.multivariate.t-squared", |c, _| object([("columns", names(c, ["strength", "elongation"]))])),
            N::tSquared,
            step("stat.control-charts.multivariate.generalized-variance", |c, _| {
                object([("columns", names(c, ["strength", "elongation"])), ("size", number(5.0))])
            }),
            N::generalizedVariance,
            step("stat.control-charts.multivariate.mewma", |c, _| object([("columns", names(c, ["strength", "elongation"]))])),
            N::mewma,
            step("graph.advanced.correlogram", |c, _| {
                object([("columns", names(c, ["strength", "elongation", "temperature", "moisture", "area"])), ("order", text("cluster"))])
            }),
            N::correlogram,
            step("graph.advanced.parallel", |c, _| {
                object([
                    ("columns", names(c, ["temperature", "moisture", "strength", "elongation"])),
                    ("group", text(c("supplier"))),
                    ("top", text("B")),
                ])
            }),
            N::parallel,
            step("graph.builder", |c, _| {
                object([
                    ("type", text("scatter")),
                    ("ys", names(c, ["strength"])),
                    ("x", text(c("moisture"))),
                    ("color", text(c("supplier"))),
                    ("fit", statlab_data::json::Js::Bool(true)),
                ])
            }),
            N::builder,
            N::conclusion,
        ],
    }
}
