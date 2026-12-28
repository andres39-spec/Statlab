//! Which section of the Learn formulas page (content/learn/<lang>/formulas.md) gives the formulas
//! behind each tool, so the app's dialogs and results can link straight to it. Sections are named by
//! their heading in each language; the build checks that every heading exists and gives the app the
//! addresses. A translation of v1's `src/site/formulaSections.ts`.

use statlab_report::i18n::Localized;

use crate::Lang;
use crate::articles::{Article, article_path};
use crate::markdown::anchor_for;

/// The id of the formulas article.
pub const FORMULAS_ARTICLE: &str = "formulas";

pub struct FormulaSection {
    pub heading: Localized,
    /// The menu tools whose formulas the section gives, by dotted id.
    pub tools: &'static [&'static str],
}

pub const FORMULA_SECTIONS: &[FormulaSection] = &[
    FormulaSection {
        heading: Localized { en: "Descriptive statistics", es: "Estadísticas descriptivas" },
        tools: &["stat.basic.descriptive", "stat.basic.graphical-summary", "graph.boxplot"],
    },
    FormulaSection { heading: Localized { en: "Normality tests", es: "Pruebas de normalidad" }, tools: &["stat.basic.normality"] },
    FormulaSection {
        heading: Localized { en: "Tests of means", es: "Pruebas de medias" },
        tools: &["stat.basic.one-z", "stat.basic.one-t", "stat.basic.two-t", "stat.basic.paired-t"],
    },
    FormulaSection {
        heading: Localized { en: "Tests of proportions, rates and variances", es: "Pruebas de proporciones, tasas y varianzas" },
        tools: &[
            "stat.basic.one-proportion",
            "stat.basic.two-proportions",
            "stat.basic.one-poisson",
            "stat.basic.two-poisson",
            "stat.basic.one-variance",
            "stat.basic.two-variances",
        ],
    },
    FormulaSection {
        heading: Localized {
            en: "Correlation, covariance, outliers and Poisson fit",
            es: "Correlación, covarianza, valores atípicos y ajuste de Poisson",
        },
        tools: &[
            "stat.basic.correlation",
            "stat.basic.covariance",
            "stat.basic.outlier",
            "stat.basic.poisson-fit",
            "graph.advanced.correlogram",
        ],
    },
    FormulaSection { heading: Localized { en: "One-way ANOVA", es: "ANOVA de un factor" }, tools: &["stat.anova.one-way"] },
    FormulaSection { heading: Localized { en: "Analysis of means", es: "Análisis de medias" }, tools: &["stat.anova.means"] },
    FormulaSection {
        heading: Localized { en: "Test for equal variances", es: "Prueba de varianzas iguales" },
        tools: &["stat.anova.equal-variances"],
    },
    FormulaSection {
        heading: Localized { en: "Main effects and interaction plots", es: "Gráficas de efectos principales y de interacción" },
        tools: &["stat.anova.main-effects", "stat.anova.interaction"],
    },
    FormulaSection {
        heading: Localized { en: "Tables", es: "Tablas" },
        tools: &["stat.tables.tally", "stat.tables.cross-tabulation", "stat.tables.chi-square-fit", "stat.tables.tabulated"],
    },
    FormulaSection {
        heading: Localized { en: "Nonparametric tests", es: "Pruebas no paramétricas" },
        tools: &[
            "stat.nonparametrics.sign",
            "stat.nonparametrics.wilcoxon",
            "stat.nonparametrics.mann-whitney",
            "stat.nonparametrics.kruskal-wallis",
            "stat.nonparametrics.mood-median",
            "stat.nonparametrics.friedman",
            "stat.nonparametrics.runs",
        ],
    },
    FormulaSection {
        heading: Localized { en: "Equivalence tests", es: "Pruebas de equivalencia" },
        tools: &["stat.equivalence.one-sample", "stat.equivalence.two-sample", "stat.equivalence.paired", "stat.equivalence.crossover"],
    },
    FormulaSection {
        heading: Localized { en: "Power and sample size", es: "Potencia y tamaño de muestra" },
        tools: &[
            "stat.power.one-z",
            "stat.power.one-t",
            "stat.power.two-t",
            "stat.power.paired-t",
            "stat.power.one-proportion",
            "stat.power.two-proportions",
            "stat.power.one-variance",
            "stat.power.two-variances",
            "stat.power.one-way",
            "stat.power.estimation",
            "stat.power.tolerance-intervals",
        ],
    },
    FormulaSection {
        heading: Localized { en: "Power and sample size for designs", es: "Potencia y tamaño de muestra para diseños" },
        tools: &["stat.power.factorial", "stat.power.plackett-burman"],
    },
    FormulaSection {
        heading: Localized { en: "Resampling", es: "Remuestreo" },
        tools: &["stat.resampling.bootstrap-one", "stat.resampling.bootstrap-two", "stat.resampling.randomization"],
    },
    FormulaSection {
        heading: Localized { en: "Charts for subgroups", es: "Gráficas de subgrupos" },
        tools: &[
            "stat.control-charts.subgroups.xbar-r",
            "stat.control-charts.subgroups.xbar-s",
            "stat.control-charts.subgroups.xbar",
            "stat.control-charts.subgroups.r",
            "stat.control-charts.subgroups.s",
        ],
    },
    FormulaSection {
        heading: Localized { en: "Charts for individuals", es: "Gráficas de valores individuales" },
        tools: &["stat.control-charts.individuals.i-mr", "stat.control-charts.individuals.i", "stat.control-charts.individuals.mr"],
    },
    FormulaSection {
        heading: Localized { en: "Attributes charts", es: "Gráficas de atributos" },
        tools: &[
            "stat.control-charts.attributes.p",
            "stat.control-charts.attributes.np",
            "stat.control-charts.attributes.c",
            "stat.control-charts.attributes.u",
        ],
    },
    FormulaSection {
        heading: Localized { en: "Time-weighted charts", es: "Gráficas ponderadas en el tiempo" },
        tools: &[
            "stat.control-charts.time-weighted.moving-average",
            "stat.control-charts.time-weighted.ewma",
            "stat.control-charts.time-weighted.cusum",
        ],
    },
    FormulaSection {
        heading: Localized {
            en: "Charts for large samples, short runs and between/within variation",
            es: "Gráficas para muestras grandes, corridas cortas y variación entre/dentro",
        },
        tools: &[
            "stat.control-charts.attributes.laney-p",
            "stat.control-charts.attributes.laney-u",
            "stat.control-charts.individuals.z-mr",
            "stat.control-charts.subgroups.i-mr-r-s",
            "stat.control-charts.subgroups.zone",
        ],
    },
    FormulaSection {
        heading: Localized {
            en: "Charts for rare events and for several variables",
            es: "Gráficas para eventos poco frecuentes y para varias variables",
        },
        tools: &[
            "stat.control-charts.rare-events.g",
            "stat.control-charts.rare-events.t",
            "stat.control-charts.multivariate.t-squared",
            "stat.control-charts.multivariate.generalized-variance",
            "stat.control-charts.multivariate.mewma",
        ],
    },
    FormulaSection {
        heading: Localized { en: "Acceptance control chart", es: "Gráfica de control de aceptación" },
        tools: &["stat.control-charts.acceptance"],
    },
    FormulaSection { heading: Localized { en: "Pre-Control", es: "Precontrol" }, tools: &["stat.dominant-cause.pre-control"] },
    FormulaSection {
        heading: Localized { en: "Process capability", es: "Capacidad de proceso" },
        tools: &[
            "stat.quality.capability.normal",
            "stat.quality.capability.summary",
            "stat.quality.capability.nonnormal",
            "stat.quality.capability.nonparametric",
            "stat.quality.capability.between-within",
            "stat.quality.capability.batch",
            "stat.quality.capability.binomial",
            "stat.quality.capability.poisson",
            "stat.quality.box-cox",
            // P11: distribution identification, the Johnson transformation and automated capability.
            "stat.quality.distribution-id",
            "stat.quality.johnson",
            "stat.quality.capability.automated",
        ],
    },
    FormulaSection {
        heading: Localized { en: "Tolerance intervals and acceptance sampling", es: "Intervalos de tolerancia y muestreo de aceptación" },
        tools: &["stat.quality.tolerance-intervals", "stat.quality.acceptance-sampling"],
    },
    FormulaSection { heading: Localized { en: "OEE calculator", es: "Calculadora de OEE" }, tools: &["stat.quality.oee"] },
    // P9: cluster observations and cluster variables.
    FormulaSection {
        heading: Localized {
            en: "Cluster observations and cluster variables",
            es: "Conglomerado de observaciones y conglomerado de variables",
        },
        tools: &["stat.multivariate.cluster-observations", "stat.multivariate.cluster-variables"],
    },
    // P9: principal components and item analysis.
    FormulaSection {
        heading: Localized { en: "Principal components", es: "Componentes principales" },
        tools: &["stat.multivariate.principal-components"],
    },
    FormulaSection { heading: Localized { en: "Item analysis", es: "Análisis de ítems" }, tools: &["stat.multivariate.item"] },
    FormulaSection { heading: Localized { en: "Run chart", es: "Gráfica de corridas" }, tools: &["stat.quality.run-chart"] },
    FormulaSection {
        heading: Localized { en: "Chunky-data check", es: "Revisión de resolución de los datos" },
        tools: &["stat.quality.chunky-data"],
    },
    FormulaSection {
        heading: Localized { en: "Gage R&R (crossed)", es: "R&R del sistema de medición (cruzado)" },
        tools: &["stat.quality.gage.crossed"],
    },
    FormulaSection {
        heading: Localized { en: "Gage R&R (nested)", es: "R&R del sistema de medición (anidado)" },
        tools: &["stat.quality.gage.nested"],
    },
    FormulaSection {
        heading: Localized { en: "Expanded gage R&R", es: "R&R del sistema de medición ampliado" },
        tools: &["stat.quality.gage.expanded"],
    },
    FormulaSection { heading: Localized { en: "EMP crossed", es: "EMP cruzado" }, tools: &["stat.quality.gage.emp"] },
    FormulaSection {
        heading: Localized { en: "Gage run chart", es: "Gráfica de corridas del sistema de medición" },
        tools: &["stat.quality.gage.run-chart"],
    },
    FormulaSection {
        heading: Localized { en: "Gage linearity and bias", es: "Linealidad y sesgo del sistema de medición" },
        tools: &["stat.quality.gage.linearity-bias"],
    },
    FormulaSection {
        heading: Localized { en: "Type 1 gage study", es: "Estudio tipo 1 del sistema de medición" },
        tools: &["stat.quality.gage.type-1"],
    },
    FormulaSection {
        heading: Localized { en: "Attribute gage study", es: "Estudio del sistema de medición por atributos" },
        tools: &["stat.quality.gage.attribute"],
    },
    FormulaSection {
        heading: Localized { en: "Attribute agreement analysis", es: "Análisis de concordancia de atributos" },
        tools: &["stat.quality.attribute-agreement"],
    },
    FormulaSection { heading: Localized { en: "VDA 5 study", es: "Estudio VDA 5" }, tools: &["stat.quality.gage.vda-5"] },
    // P5: the charts of variation and two dominant-cause tools.
    FormulaSection {
        heading: Localized { en: "Multi-vari and variability charts", es: "Gráficas multi-vari y de variabilidad" },
        tools: &["stat.quality.multi-vari", "stat.quality.variability"],
    },
    FormulaSection {
        heading: Localized { en: "Measurement agreement plot", es: "Gráfica de concordancia de mediciones" },
        tools: &["stat.dominant-cause.measurement-agreement"],
    },
    FormulaSection {
        heading: Localized { en: "Realistic tolerance parallelogram", es: "Paralelogramo de tolerancia realista" },
        tools: &["stat.dominant-cause.tolerance-parallelogram"],
    },
    FormulaSection {
        heading: Localized { en: "Fitted line plot", es: "Gráfica de línea ajustada" },
        tools: &["stat.regression.fitted-line"],
    },
    FormulaSection {
        heading: Localized { en: "Fit regression model", es: "Ajustar modelo de regresión" },
        tools: &["stat.regression.fit"],
    },
    FormulaSection { heading: Localized { en: "General linear model", es: "Modelo lineal general" }, tools: &["stat.anova.glm"] },
    // P11: MANOVA.
    FormulaSection { heading: Localized { en: "MANOVA", es: "MANOVA" }, tools: &["stat.anova.manova"] },
    FormulaSection {
        heading: Localized { en: "Correspondence analysis", es: "Análisis de correspondencia" },
        tools: &["stat.multivariate.correspondence"],
    },
    FormulaSection {
        heading: Localized { en: "Discriminant analysis", es: "Análisis discriminante" },
        tools: &["stat.multivariate.discriminant"],
    },
    // P12: the decision tree.
    FormulaSection { heading: Localized { en: "Decision tree", es: "Árbol de decisión" }, tools: &["stat.predictive.decision-tree"] },
    // P12: the random forest.
    FormulaSection { heading: Localized { en: "Random forest", es: "Bosque aleatorio" }, tools: &["stat.predictive.random-forest"] },
    // P12: gradient boosting.
    FormulaSection {
        heading: Localized { en: "Gradient boosting", es: "Potenciación del gradiente" },
        tools: &["stat.predictive.gradient-boosting"],
    },
    // P12: model comparison.
    FormulaSection {
        heading: Localized { en: "Automated model comparison", es: "Comparación automática de modelos" },
        tools: &["stat.predictive.model-comparison"],
    },
    FormulaSection { heading: Localized { en: "Factor analysis", es: "Análisis factorial" }, tools: &["stat.multivariate.factor"] },
    // P11: the mixed effects model.
    FormulaSection { heading: Localized { en: "Mixed effects model", es: "Modelo de efectos mixtos" }, tools: &["stat.anova.mixed"] },
    FormulaSection { heading: Localized { en: "Best subsets", es: "Mejores subconjuntos" }, tools: &["stat.regression.best-subsets"] },
    FormulaSection {
        heading: Localized { en: "Binary logistic and Poisson regression", es: "Regresión logística binaria y de Poisson" },
        tools: &["stat.regression.binary-logistic", "stat.regression.poisson"],
    },
    // P11: nonlinear, orthogonal and partial least squares regression.
    FormulaSection { heading: Localized { en: "Nonlinear regression", es: "Regresión no lineal" }, tools: &["stat.regression.nonlinear"] },
    FormulaSection {
        heading: Localized { en: "Orthogonal regression", es: "Regresión ortogonal" },
        tools: &["stat.regression.orthogonal"],
    },
    FormulaSection {
        heading: Localized { en: "Partial least squares", es: "Mínimos cuadrados parciales" },
        tools: &["stat.regression.pls"],
    },
    FormulaSection {
        heading: Localized { en: "Ordinal and nominal logistic regression", es: "Regresión logística ordinal y nominal" },
        tools: &["stat.regression.ordinal-logistic", "stat.regression.nominal-logistic"],
    },
    FormulaSection {
        heading: Localized { en: "Response optimizer", es: "Optimizador de respuesta" },
        tools: &["stat.regression.optimizer"],
    },
    FormulaSection {
        heading: Localized { en: "Analyze factorial design", es: "Analizar diseño factorial" },
        tools: &["stat.doe.factorial.analyze"],
    },
    FormulaSection {
        heading: Localized { en: "Analyze binary response", es: "Analizar respuesta binaria" },
        tools: &["stat.doe.factorial.binary"],
    },
    // P11: screening and split-plot designs.
    FormulaSection {
        heading: Localized { en: "Analyze screening design", es: "Analizar diseño de cribado" },
        tools: &["stat.doe.screening.analyze"],
    },
    FormulaSection {
        heading: Localized { en: "Analyze split-plot design", es: "Analizar diseño de parcelas divididas" },
        tools: &["stat.doe.factorial.analyze-split-plot"],
    },
    FormulaSection {
        heading: Localized { en: "Analyze response surface design", es: "Analizar diseño de superficie de respuesta" },
        tools: &["stat.doe.response-surface.analyze"],
    },
    FormulaSection {
        heading: Localized { en: "Analyze mixture design", es: "Analizar diseño de mezclas" },
        tools: &["stat.doe.mixture.analyze"],
    },
    FormulaSection {
        heading: Localized { en: "Analyze Taguchi design", es: "Analizar diseño de Taguchi" },
        tools: &["stat.doe.taguchi.analyze"],
    },
    // P5's dominant-cause tools.
    FormulaSection {
        heading: Localized { en: "Components search and variables search", es: "Búsqueda de componentes y búsqueda de variables" },
        tools: &["stat.dominant-cause.components-search", "stat.dominant-cause.variables-search"],
    },
    FormulaSection {
        heading: Localized { en: "Concentration chart", es: "Gráfica de concentración" },
        tools: &["stat.dominant-cause.concentration"],
    },
    FormulaSection {
        heading: Localized { en: "Contour, surface and wireframe plots", es: "Gráficas de contorno, de superficie y de malla" },
        tools: &["graph.3d.contour", "graph.3d.surface", "graph.3d.wireframe"],
    },
    // P10: the parallel coordinates, binned scatter and wafer plots.
    FormulaSection {
        heading: Localized { en: "Parallel coordinates plot", es: "Gráfica de coordenadas paralelas" },
        tools: &["graph.advanced.parallel"],
    },
    FormulaSection {
        heading: Localized { en: "Binned scatterplot", es: "Gráfica de dispersión agrupada" },
        tools: &["graph.advanced.binned-scatterplot"],
    },
    FormulaSection { heading: Localized { en: "Wafer plot", es: "Gráfica de oblea" }, tools: &["graph.advanced.wafer"] },
    FormulaSection {
        heading: Localized { en: "End-count and B vs C tests", es: "Pruebas de conteo de extremos y B vs C" },
        tools: &[
            "stat.dominant-cause.end-count",
            "stat.dominant-cause.b-vs-c",
            "stat.dominant-cause.paired-comparisons",
            "stat.dominant-cause.product-process-search",
        ],
    },
    // P9: trend analysis and decomposition.
    FormulaSection { heading: Localized { en: "Trend analysis", es: "Análisis de tendencia" }, tools: &["stat.time-series.trend"] },
    FormulaSection { heading: Localized { en: "Decomposition", es: "Descomposición" }, tools: &["stat.time-series.decomposition"] },
    // P9: the correlograms.
    FormulaSection {
        heading: Localized { en: "Autocorrelation and cross correlation", es: "Autocorrelación y correlación cruzada" },
        tools: &["stat.time-series.autocorrelation", "stat.time-series.partial-autocorrelation", "stat.time-series.cross-correlation"],
    },
    // P9: moving average, single and double exponential smoothing.
    FormulaSection {
        heading: Localized { en: "Moving average and exponential smoothing", es: "Promedio móvil y suavización exponencial" },
        tools: &["stat.time-series.moving-average", "stat.time-series.single-exponential", "stat.time-series.double-exponential"],
    },
    // P9: Winters' method.
    FormulaSection { heading: Localized { en: "Winters' method", es: "Método de Winters" }, tools: &["stat.time-series.winters"] },
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    FormulaSection {
        heading: Localized { en: "ARIMA models", es: "Modelos ARIMA" },
        tools: &["stat.time-series.arima", "stat.time-series.best-arima"],
    },
    FormulaSection {
        heading: Localized { en: "Augmented Dickey-Fuller test", es: "Prueba de Dickey-Fuller aumentada" },
        tools: &["stat.time-series.dickey-fuller"],
    },
    // P11: Cox regression and repairable systems.
    FormulaSection { heading: Localized { en: "Cox regression", es: "Regresión de Cox" }, tools: &["stat.reliability.cox"] },
    FormulaSection { heading: Localized { en: "Repairable systems", es: "Sistemas reparables" }, tools: &["stat.reliability.repairable"] },
    // P11: the distribution analysis of life data.
    FormulaSection {
        heading: Localized { en: "Life data and their distributions", es: "Datos de vida y sus distribuciones" },
        tools: &["stat.reliability.distribution"],
    },
    // P11: accelerated life testing, regression with life data and probit analysis.
    FormulaSection {
        heading: Localized { en: "Accelerated life testing", es: "Pruebas de vida acelerada" },
        tools: &["stat.reliability.accelerated-life"],
    },
    FormulaSection {
        heading: Localized { en: "Regression with life data", es: "Regresión con datos de vida" },
        tools: &["stat.reliability.life-regression"],
    },
    FormulaSection { heading: Localized { en: "Probit analysis", es: "Análisis probit" }, tools: &["stat.reliability.probit"] },
    // P11: test plans, warranty analysis and the stability study.
    FormulaSection {
        heading: Localized { en: "Reliability test plans", es: "Planes de prueba de confiabilidad" },
        tools: &["stat.reliability.test-plans"],
    },
    FormulaSection { heading: Localized { en: "Warranty analysis", es: "Análisis de garantía" }, tools: &["stat.reliability.warranty"] },
    FormulaSection { heading: Localized { en: "Stability study", es: "Estudio de estabilidad" }, tools: &["stat.reliability.stability"] },
    FormulaSection { heading: Localized { en: "Probability plots", es: "Gráficas de probabilidad" }, tools: &["graph.probability"] },
    FormulaSection {
        heading: Localized { en: "Graphs", es: "Gráficas" },
        tools: &[
            "graph.histogram",
            "graph.interval",
            "graph.scatterplot",
            "graph.matrix",
            "graph.bar",
            "graph.pie",
            "graph.advanced.heatmap",
            "graph.builder",
        ],
    },
    // P10: the Assistant's report cards.
    FormulaSection {
        heading: Localized { en: "The Assistant's report cards", es: "Las boletas de revisión del Asistente" },
        tools: &[
            "assistant.msa",
            "assistant.capability",
            "assistant.tests",
            "assistant.regression",
            "assistant.doe",
            "assistant.control-charts",
        ],
    },
];

/// For each tool with a section, in the order first given, its address in each language.
pub type FormulaLinks = Vec<(String, Vec<(Lang, String)>)>;

/// The headings `/^#{2,3} +(.+?) *$/gm` finds in a body.
fn headings(body: &str) -> Vec<&str> {
    body.split('\n')
        .filter_map(|line| {
            let hashes = line.len() - line.trim_start_matches('#').len();
            let rest = &line[hashes.min(3)..];
            if !(2..=3).contains(&hashes) || !rest.starts_with(' ') {
                return None;
            }
            let text = rest.trim_start_matches(' ').trim_end_matches(' ');
            (!text.is_empty()).then_some(text)
        })
        .collect()
}

/// The address of each tool's section on the formulas page, and a problem for each heading the
/// page lacks (its tools then get no link in that language).
pub fn formula_links(articles: &[Article]) -> (FormulaLinks, Vec<String>) {
    let mut links: FormulaLinks = Vec::new();
    let mut problems = Vec::new();
    for article in articles.iter().filter(|a| a.id == FORMULAS_ARTICLE) {
        let found = headings(&article.body);
        for FormulaSection { heading, tools } in FORMULA_SECTIONS {
            let text = heading.get(article.lang.into());
            if !found.contains(&text) {
                let more = if tools.len() > 1 { format!(" and {} more", tools.len() - 1) } else { String::new() };
                problems.push(format!("{}/{}: no heading \"{text}\", the section for {}{more}", article.lang.code(), article.id, tools[0]));
                continue;
            }
            for tool in *tools {
                let address = format!("{}#{}", article_path(article), anchor_for(text));
                match links.iter_mut().find(|(t, _)| t == tool) {
                    Some((_, by_lang)) => match by_lang.iter_mut().find(|(l, _)| *l == article.lang) {
                        Some((_, a)) => *a = address,
                        None => by_lang.push((article.lang, address)),
                    },
                    None => links.push(((*tool).to_owned(), vec![(article.lang, address)])),
                }
            }
        }
    }
    (links, problems)
}
