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

/// The drying trial (P11): pellets of the approved resin left in the dryer, sampled over 12 hours:
/// the hours and the moisture still in them (%).
const DRYING: [(f64, f64); 14] = [
    (0.0, 0.62),
    (0.5, 0.523),
    (1.0, 0.434),
    (1.5, 0.347),
    (2.0, 0.291),
    (2.5, 0.241),
    (3.0, 0.213),
    (4.0, 0.152),
    (5.0, 0.122),
    (6.0, 0.075),
    (7.0, 0.089),
    (8.0, 0.064),
    (10.0, 0.06),
    (12.0, 0.047),
];

/// The near-infrared probe (P11): the absorbance of each bar's pellets, and of three new batches
/// after them, at eight wavelengths (nm) around water's band near 1940.
const SPECTRA: [&str; 8] = [
    "
    0.3825 0.3818 0.3888 0.4088 0.3649 0.4254 0.3849 0.4502 0.4537 0.4513 0.4383 0.4269 0.4536 0.468
    0.3976 0.4485 0.4129 0.4686 0.4009 0.4109 0.4313 0.4335 0.376 0.4424 0.4209 0.412 0.4203 0.4312
    0.3601 0.4748 0.4061 0.3721 0.406 0.4609 0.4027 0.4757 0.4587 0.3964 0.3509 0.3951 0.4574 0.4058
    0.3867 0.3971 0.4288 0.423 0.4593 0.4508
    ",
    "
    0.4098 0.4001 0.4103 0.4252 0.3818 0.4653 0.4237 0.4782 0.4958 0.4815 0.463 0.4449 0.4842 0.4909
    0.4289 0.4842 0.4413 0.5056 0.4137 0.4363 0.4645 0.4562 0.4125 0.4756 0.4587 0.4503 0.4565 0.4655
    0.384 0.5136 0.4293 0.4041 0.4245 0.4799 0.4262 0.5127 0.4926 0.43 0.3796 0.419 0.4815 0.4305
    0.4191 0.4302 0.4668 0.442 0.4868 0.4956
    ",
    "
    0.4655 0.4247 0.4465 0.4453 0.4202 0.518 0.4758 0.5173 0.5532 0.5231 0.4957 0.4608 0.5357 0.5071
    0.4778 0.5308 0.4675 0.5569 0.4336 0.4464 0.5168 0.4931 0.4715 0.5339 0.5076 0.4999 0.4965 0.5074
    0.4092 0.571 0.4862 0.457 0.4472 0.5097 0.4581 0.5697 0.5335 0.4746 0.4211 0.4477 0.5177 0.4725
    0.4732 0.4766 0.52 0.4641 0.5218 0.5446
    ",
    "
    0.4927 0.4417 0.472 0.4612 0.451 0.5469 0.5125 0.5403 0.5905 0.5529 0.5144 0.4748 0.5745 0.5289
    0.5126 0.5682 0.4907 0.5823 0.4524 0.4619 0.5481 0.5163 0.5112 0.5683 0.5364 0.5337 0.5297 0.55
    0.4383 0.6097 0.5166 0.4849 0.4637 0.5337 0.4806 0.6044 0.5678 0.5107 0.442 0.4762 0.5513 0.4916
    0.5051 0.5113 0.5654 0.4797 0.5448 0.5807
    ",
    "
    0.4802 0.4435 0.4725 0.4697 0.4384 0.5386 0.5059 0.5422 0.5762 0.552 0.5203 0.4855 0.5615 0.5351
    0.5014 0.5554 0.4947 0.5777 0.4553 0.468 0.5365 0.5124 0.4984 0.5534 0.5284 0.5303 0.5201 0.5375
    0.4432 0.5926 0.5042 0.4664 0.4782 0.5362 0.4947 0.5864 0.5675 0.4974 0.4395 0.4719 0.5457 0.4955
    0.4953 0.4947 0.5466 0.4846 0.5377 0.5709
    ",
    "
    0.4568 0.4496 0.4559 0.4755 0.4224 0.5026 0.4841 0.5279 0.5469 0.5492 0.515 0.4917 0.5402 0.5312
    0.4886 0.531 0.4957 0.5502 0.4628 0.4748 0.5188 0.5015 0.4645 0.5284 0.5013 0.5084 0.5016 0.5169
    0.4412 0.5657 0.4827 0.4374 0.4843 0.5358 0.48 0.5543 0.5542 0.4829 0.4287 0.4599 0.5342 0.4787
    0.4683 0.4734 0.5147 0.4858 0.5253 0.5464
    ",
    "
    0.4439 0.4526 0.4493 0.4887 0.422 0.4888 0.4806 0.5198 0.5313 0.5461 0.5212 0.4935 0.5283 0.5351
    0.4857 0.5159 0.4968 0.5425 0.4668 0.4828 0.5048 0.5058 0.4582 0.5099 0.4999 0.4996 0.499 0.5102
    0.4494 0.5429 0.4655 0.4281 0.5023 0.5433 0.4845 0.5446 0.5539 0.4729 0.4273 0.453 0.5347 0.4703
    0.4551 0.4566 0.4957 0.4957 0.5184 0.5322
    ",
    "
    0.4476 0.4622 0.4588 0.4982 0.4311 0.4932 0.4907 0.5278 0.5367 0.5614 0.5311 0.5005 0.5315 0.5465
    0.4977 0.5199 0.5116 0.5494 0.4779 0.4905 0.5243 0.5133 0.4638 0.5114 0.501 0.5102 0.4966 0.5221
    0.4608 0.5548 0.4736 0.4266 0.5192 0.5517 0.4936 0.5485 0.5579 0.4865 0.4333 0.4631 0.5436 0.4761
    0.4584 0.4583 0.5025 0.5064 0.5243 0.5361
    ",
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
            "Which supplier’s resin is strong enough? 45 test bars from three suppliers: a column made with the calculator, an interval plot, a one-way ANOVA with Tukey’s comparisons and those with the current supplier (Dunnett’s) and with the best (Hsu’s), a test for equal variances, the Kruskal-Wallis and Mood’s median tests, scatter, matrix, bubble and parallel coordinates plots, a regression of strength on mold temperature, moisture and supplier with its terms chosen stepwise, the best subsets of the bars’ measurements, the settings that best meet the strength and elongation goals at once, a drying curve, a near-infrared probe calibrated by partial least squares, a mixture trial of the three resins blended, the risk below the minimum strength on a distribution plot, fatigue life on a Weibull plot, I and MR charts of incoming lots, and T², generalized variance and MEWMA charts of strength and elongation together.",
            "¿La resina de qué proveedor es suficientemente resistente? 45 probetas de tres proveedores: una columna hecha con la calculadora, una gráfica de intervalos, un ANOVA de un factor con las comparaciones de Tukey y las comparaciones con el proveedor actual (Dunnett) y con el mejor (Hsu), una prueba de varianzas iguales, las pruebas de Kruskal-Wallis y de la mediana de Mood, gráficas de dispersión, de matriz, de burbujas y de coordenadas paralelas, una regresión de la resistencia sobre la temperatura del molde, la humedad y el proveedor con sus términos elegidos por pasos, los mejores subconjuntos de las mediciones de las probetas, los valores que mejor cumplen a la vez las metas de resistencia y elongación, una curva de secado, una sonda de infrarrojo cercano calibrada por mínimos cuadrados parciales, un experimento de mezclas de las tres resinas, el riesgo bajo la resistencia mínima en una gráfica de distribución, la vida a fatiga en una gráfica de Weibull, gráficas I y MR de los lotes que llegan y gráficas T², de varianza generalizada y MEWMA de la resistencia y la elongación juntas.",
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
            // P11: the drying trial.
            ExampleColumn {
                key: "dryingTime",
                name: named("Drying (h)", "Secado (h)"),
                kind: ColumnType::Numeric,
                values: values(DRYING.iter().map(|d| d.0).collect()),
                formula: None,
            },
            ExampleColumn {
                key: "dryingMoisture",
                name: named("Pellet moisture", "Humedad del pellet"),
                kind: ColumnType::Numeric,
                values: values(DRYING.iter().map(|d| d.1).collect()),
                formula: None,
            },
            // P11: the near-infrared probe.
            numeric("nir1880", named("NIR 1880", "NIR 1880"), SPECTRA[0]),
            numeric("nir1900", named("NIR 1900", "NIR 1900"), SPECTRA[1]),
            numeric("nir1920", named("NIR 1920", "NIR 1920"), SPECTRA[2]),
            numeric("nir1940", named("NIR 1940", "NIR 1940"), SPECTRA[3]),
            numeric("nir1960", named("NIR 1960", "NIR 1960"), SPECTRA[4]),
            numeric("nir1980", named("NIR 1980", "NIR 1980"), SPECTRA[5]),
            numeric("nir2000", named("NIR 2000", "NIR 2000"), SPECTRA[6]),
            numeric("nir2020", named("NIR 2020", "NIR 2020"), SPECTRA[7]),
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
            // P11: the newcomers against the current supplier, and which supplier may be the best.
            step("stat.anova.one-way", |c, _| {
                object([
                    ("columns", names(c, ["strength"])),
                    ("factor", text(c("supplier"))),
                    ("equalVariances", Js::Bool(true)),
                    ("level", number(95.0)),
                    ("comparisons", list([text("dunnett"), text("hsu")])),
                    ("control", text("B")),
                    ("alternative", text("greater")),
                    ("best", text("largest")),
                ])
            }),
            N::anovaControl,
            // P11: nonlinear regression of the drying trial.
            step("stat.regression.nonlinear", |c, lang| {
                object([
                    ("response", text(c("dryingMoisture"))),
                    ("predictors", names(c, ["dryingTime"])),
                    ("curve", text("own")),
                    ("formula", text(named("floor + (start - floor)*exp(-rate*x)", "piso + (inicio - piso)*exp(-tasa*x)").get(lang))),
                    ("predict", list([number(4.0), number(6.0), number(8.0)])),
                ])
            }),
            N::drying,
            // P11: partial least squares of moisture on the probe's readings.
            step("stat.regression.pls", |c, _| {
                object([
                    ("responses", names(c, ["moisture"])),
                    ("continuous", names(c, ["nir1880", "nir1900", "nir1920", "nir1940", "nir1960", "nir1980", "nir2000", "nir2020"])),
                    ("predict", Js::Bool(true)),
                ])
            }),
            N::probe,
            N::conclusion,
        ],
    }
}
