//! The menus with their labels, from v1's `src/app/menus.ts`, for the file for AI assistants (each
//! command under its menus, and what is planned by phase) and `commandTitle`
//! (`src/app/commandTitle.ts`). Since R8 the interface's menu bar
//! (statlab-web's `ui`) shows this tree, with its shortcuts; `statlab_data::menu_leaves` lists the
//! same leaves (a test checks), and `src/recipes/aiFile.differential.test.ts` held it to v1's until R11.

use crate::i18n::{Localized, strings as ui};

/// A Ctrl shortcut (Cmd on a Mac), such as Ctrl+S or Ctrl+Shift+S (v1's `src/app/shortcuts.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub key: &'static str,
    pub shift: bool,
}

/// A menu command: one analysis, graph or tool. `phase` is the build phase that delivers it,
/// absent once the command works; `shortcut` is a working command's keyboard shortcut.
#[derive(Clone, Copy, Debug)]
pub struct MenuLeaf {
    pub id: &'static str,
    pub label: Localized,
    pub phase: Option<&'static str>,
    pub shortcut: Option<Shortcut>,
}

/// An entry that opens a further menu. Top-level menus are submenus too.
#[derive(Clone, Copy, Debug)]
pub struct Submenu {
    pub id: &'static str,
    pub label: Localized,
    pub children: &'static [MenuEntry],
}

#[derive(Clone, Copy, Debug)]
pub enum MenuEntry {
    Leaf(MenuLeaf),
    Submenu(Submenu),
    Separator,
}

/// A leaf or a submenu: what a path through the menus passes.
#[derive(Clone, Copy, Debug)]
pub enum MenuNode {
    Leaf(MenuLeaf),
    Submenu(Submenu),
}

impl MenuNode {
    pub fn id(&self) -> &'static str {
        match self {
            MenuNode::Leaf(leaf) => leaf.id,
            MenuNode::Submenu(submenu) => submenu.id,
        }
    }

    pub fn label(&self) -> Localized {
        match self {
            MenuNode::Leaf(leaf) => leaf.label,
            MenuNode::Submenu(submenu) => submenu.label,
        }
    }
}

/// A command still to build, with the phase that delivers it. Since P12 none is left; the next one
/// planned starts here.
#[allow(dead_code)]
const fn leaf(id: &'static str, en: &'static str, es: &'static str, phase: &'static str) -> MenuEntry {
    MenuEntry::Leaf(MenuLeaf { id, label: Localized { en, es }, phase: Some(phase), shortcut: None })
}

/// A working command.
const fn command(id: &'static str, en: &'static str, es: &'static str) -> MenuEntry {
    MenuEntry::Leaf(MenuLeaf { id, label: Localized { en, es }, phase: None, shortcut: None })
}

/// A working command with a keyboard shortcut.
const fn command_with(id: &'static str, en: &'static str, es: &'static str, key: &'static str, shift: bool) -> MenuEntry {
    MenuEntry::Leaf(MenuLeaf { id, label: Localized { en, es }, phase: None, shortcut: Some(Shortcut { key, shift }) })
}

const fn submenu(id: &'static str, en: &'static str, es: &'static str, children: &'static [MenuEntry]) -> MenuEntry {
    MenuEntry::Submenu(Submenu { id, label: Localized { en, es }, children })
}

const SEP: MenuEntry = MenuEntry::Separator;

const FILE: MenuEntry = submenu(
    "file",
    "File",
    "Archivo",
    &[
        command("new", "New project", "Proyecto nuevo"),
        SEP,
        command_with("open", "Open project…", "Abrir proyecto…", "o", false),
        command_with("save", "Save project", "Guardar proyecto", "s", false),
        command_with("save-as", "Save project as…", "Guardar proyecto como…", "s", true),
        command("share", "Download a copy to share", "Descargar una copia para compartir"),
        command("details", "Project details…", "Datos del proyecto…"),
        command("report", "Report…", "Reporte…"),
        SEP,
        command("run-recipe", "Run recipe…", "Ejecutar receta…"),
        command("save-recipe", "Save recipe…", "Guardar receta…"),
        command("history", "Command history…", "Historial de comandos…"),
        SEP,
        command("import", "Import data…", "Importar datos…"),
        submenu(
            "export",
            "Export data",
            "Exportar datos",
            &[command("csv", "CSV file…", "Archivo CSV…"), command("xlsx", "Excel workbook (.xlsx)…", "Libro de Excel (.xlsx)…")],
        ),
        SEP,
        command("preferences", "Preferences…", "Preferencias…"),
    ],
);

const DATA: MenuEntry = submenu(
    "data",
    "Data",
    "Datos",
    &[
        command("sort", "Sort…", "Ordenar…"),
        command("subset", "Subset worksheet…", "Subconjunto de la hoja…"),
        SEP,
        command("stack", "Stack columns…", "Apilar columnas…"),
        command("unstack", "Unstack column…", "Desapilar columna…"),
        SEP,
        command("recode", "Recode values…", "Recodificar valores…"),
        command("change-type", "Change data type…", "Cambiar tipo de datos…"),
        command("extract-date", "Extract from date/time…", "Extraer de fecha/hora…"),
        SEP,
        command("insert-rows", "Insert rows", "Insertar filas"),
        command("delete-rows", "Delete rows", "Eliminar filas"),
        command("insert-columns", "Insert columns", "Insertar columnas"),
        command("delete-columns", "Delete columns", "Eliminar columnas"),
        SEP,
        command("plant-floor", "Plant-floor data entry…", "Captura en planta…"),
    ],
);

const CALC: MenuEntry = submenu(
    "calc",
    "Calc",
    "Calc",
    &[
        command("calculator", "Calculator…", "Calculadora…"),
        command_with("super", "Super calculator", "Supercalculadora", "k", false),
        command("patterned", "Make patterned data…", "Crear datos con patrón…"),
        SEP,
        command("random", "Random data…", "Datos aleatorios…"),
        command("distributions", "Probability distributions…", "Distribuciones de probabilidad…"),
    ],
);

const STAT: MenuEntry = submenu(
    "stat",
    "Stat",
    "Estadísticas",
    &[
        submenu(
            "basic",
            "Basic Statistics",
            "Estadística básica",
            &[
                command("descriptive", "Descriptive statistics…", "Estadísticas descriptivas…"),
                command("graphical-summary", "Graphical summary…", "Resumen gráfico…"),
                command("normality", "Normality test…", "Prueba de normalidad…"),
                SEP,
                command("one-z", "1-sample Z…", "Z de 1 muestra…"),
                command("one-t", "1-sample t…", "t de 1 muestra…"),
                command("two-t", "2-sample t…", "t de 2 muestras…"),
                command("paired-t", "Paired t…", "t pareada…"),
                SEP,
                command("one-proportion", "1 proportion…", "1 proporción…"),
                command("two-proportions", "2 proportions…", "2 proporciones…"),
                command("one-poisson", "1-sample Poisson rate…", "Tasa de Poisson de 1 muestra…"),
                command("two-poisson", "2-sample Poisson rate…", "Tasa de Poisson de 2 muestras…"),
                SEP,
                command("one-variance", "1 variance…", "1 varianza…"),
                command("two-variances", "2 variances…", "2 varianzas…"),
                SEP,
                command("correlation", "Correlation…", "Correlación…"),
                command("covariance", "Covariance…", "Covarianza…"),
                SEP,
                command("outlier", "Outlier test…", "Prueba de valores atípicos…"),
                command("poisson-fit", "Goodness-of-fit test for Poisson…", "Prueba de bondad de ajuste para Poisson…"),
            ],
        ),
        submenu(
            "regression",
            "Regression",
            "Regresión",
            &[
                command("fit", "Fit regression model…", "Ajustar modelo de regresión…"),
                command("best-subsets", "Best subsets…", "Mejores subconjuntos…"),
                command("fitted-line", "Fitted line plot…", "Gráfica de línea ajustada…"),
                command("optimizer", "Response optimizer…", "Optimizador de respuesta…"),
                SEP,
                command("nonlinear", "Nonlinear regression…", "Regresión no lineal…"),
                command("orthogonal", "Orthogonal regression…", "Regresión ortogonal…"),
                command("pls", "Partial least squares…", "Mínimos cuadrados parciales…"),
                SEP,
                command("binary-logistic", "Binary logistic regression…", "Regresión logística binaria…"),
                command("ordinal-logistic", "Ordinal logistic regression…", "Regresión logística ordinal…"),
                command("nominal-logistic", "Nominal logistic regression…", "Regresión logística nominal…"),
                command("poisson", "Poisson regression…", "Regresión de Poisson…"),
            ],
        ),
        submenu(
            "anova",
            "ANOVA",
            "ANOVA",
            &[
                command("one-way", "One-way ANOVA…", "ANOVA de un factor…"),
                command("means", "Analysis of means…", "Análisis de medias…"),
                command("equal-variances", "Test for equal variances…", "Prueba de varianzas iguales…"),
                SEP,
                command("main-effects", "Main effects plot…", "Gráfica de efectos principales…"),
                command("interaction", "Interaction plot…", "Gráfica de interacción…"),
                SEP,
                command("glm", "General linear model…", "Modelo lineal general…"),
                command("manova", "MANOVA…", "MANOVA…"),
                command("mixed", "Mixed effects model…", "Modelo de efectos mixtos…"),
            ],
        ),
        submenu(
            "doe",
            "DOE",
            "DOE",
            &[
                submenu(
                    "factorial",
                    "Factorial design",
                    "Diseño factorial",
                    &[
                        command("create", "Create 2-level factorial design…", "Crear diseño factorial de 2 niveles…"),
                        command("general", "Create general full factorial design…", "Crear diseño factorial completo general…"),
                        command("split-plot", "Create split-plot design…", "Crear diseño de parcelas divididas…"),
                        SEP,
                        command("analyze", "Analyze factorial design…", "Analizar diseño factorial…"),
                        command("binary", "Analyze binary response…", "Analizar respuesta binaria…"),
                        command("analyze-split-plot", "Analyze split-plot design…", "Analizar diseño de parcelas divididas…"),
                    ],
                ),
                submenu(
                    "screening",
                    "Screening design",
                    "Diseño de cribado",
                    &[
                        command("plackett-burman", "Create Plackett-Burman design…", "Crear diseño de Plackett-Burman…"),
                        command("definitive", "Create definitive screening design…", "Crear diseño de cribado definitivo…"),
                        SEP,
                        command("analyze", "Analyze screening design…", "Analizar diseño de cribado…"),
                    ],
                ),
                submenu(
                    "response-surface",
                    "Response surface design",
                    "Diseño de superficie de respuesta",
                    &[
                        command("create", "Create response surface design…", "Crear diseño de superficie de respuesta…"),
                        SEP,
                        command("analyze", "Analyze response surface design…", "Analizar diseño de superficie de respuesta…"),
                    ],
                ),
                submenu(
                    "mixture",
                    "Mixture design",
                    "Diseño de mezclas",
                    &[
                        command("create", "Create mixture design…", "Crear diseño de mezclas…"),
                        SEP,
                        command("analyze", "Analyze mixture design…", "Analizar diseño de mezclas…"),
                    ],
                ),
                submenu(
                    "taguchi",
                    "Taguchi design",
                    "Diseño de Taguchi",
                    &[
                        command("create", "Create Taguchi design…", "Crear diseño de Taguchi…"),
                        SEP,
                        command("analyze", "Analyze Taguchi design…", "Analizar diseño de Taguchi…"),
                    ],
                ),
                command("optimal", "Optimal design…", "Diseño óptimo…"),
            ],
        ),
        SEP,
        submenu(
            "control-charts",
            "Control Charts",
            "Gráficas de control",
            &[
                submenu(
                    "subgroups",
                    "Variables charts for subgroups",
                    "Gráficas de variables para subgrupos",
                    &[
                        command("xbar-r", "Xbar-R chart…", "Gráfica Xbarra-R…"),
                        command("xbar-s", "Xbar-S chart…", "Gráfica Xbarra-S…"),
                        command("xbar", "Xbar chart…", "Gráfica Xbarra…"),
                        command("r", "R chart…", "Gráfica R…"),
                        command("s", "S chart…", "Gráfica S…"),
                        SEP,
                        command("i-mr-r-s", "I-MR-R/S chart (between/within)…", "Gráfica I-MR-R/S (entre/dentro)…"),
                        command("zone", "Zone chart…", "Gráfica de zonas…"),
                    ],
                ),
                submenu(
                    "individuals",
                    "Variables charts for individuals",
                    "Gráficas de variables para individuos",
                    &[
                        command("i-mr", "I-MR chart…", "Gráfica I-MR…"),
                        command("i", "Individuals chart…", "Gráfica de individuos…"),
                        command("mr", "Moving range chart…", "Gráfica de rango móvil…"),
                        SEP,
                        command("z-mr", "Z-MR chart…", "Gráfica Z-MR…"),
                    ],
                ),
                submenu(
                    "attributes",
                    "Attributes charts",
                    "Gráficas de atributos",
                    &[
                        command("p", "P chart…", "Gráfica P…"),
                        command("np", "NP chart…", "Gráfica NP…"),
                        command("c", "C chart…", "Gráfica C…"),
                        command("u", "U chart…", "Gráfica U…"),
                        SEP,
                        command("laney-p", "Laney P′ chart…", "Gráfica P′ de Laney…"),
                        command("laney-u", "Laney U′ chart…", "Gráfica U′ de Laney…"),
                    ],
                ),
                submenu(
                    "time-weighted",
                    "Time-weighted charts",
                    "Gráficas ponderadas en el tiempo",
                    &[
                        command("moving-average", "Moving average chart…", "Gráfica de promedio móvil…"),
                        command("ewma", "EWMA chart…", "Gráfica EWMA…"),
                        command("cusum", "CUSUM chart…", "Gráfica CUSUM…"),
                    ],
                ),
                submenu(
                    "multivariate",
                    "Multivariate charts",
                    "Gráficas multivariadas",
                    &[
                        command("t-squared", "T² chart…", "Gráfica T²…"),
                        command("generalized-variance", "Generalized variance chart…", "Gráfica de varianza generalizada…"),
                        command("mewma", "MEWMA chart…", "Gráfica MEWMA…"),
                    ],
                ),
                submenu(
                    "rare-events",
                    "Rare event charts",
                    "Gráficas de eventos poco frecuentes",
                    &[command("g", "G chart…", "Gráfica G…"), command("t", "T chart…", "Gráfica T…")],
                ),
                SEP,
                command("acceptance", "Acceptance control chart…", "Gráfica de control de aceptación…"),
            ],
        ),
        submenu(
            "quality",
            "Quality Tools",
            "Herramientas de calidad",
            &[
                command("run-chart", "Run chart…", "Gráfica de corridas…"),
                command("pareto", "Pareto chart…", "Diagrama de Pareto…"),
                command("cause-effect", "Cause-and-effect diagram…", "Diagrama de causa y efecto…"),
                command("chunky-data", "Chunky-data check…", "Revisión de resolución de datos…"),
                SEP,
                submenu(
                    "capability",
                    "Capability analysis",
                    "Análisis de capacidad",
                    &[
                        command("normal", "Normal…", "Normal…"),
                        command("summary", "Capability summary (normal)…", "Resumen de capacidad (normal)…"),
                        SEP,
                        command("nonnormal", "Nonnormal…", "No normal…"),
                        command("nonparametric", "Nonparametric…", "No paramétrica…"),
                        command("between-within", "Between/within…", "Entre/dentro…"),
                        command("batch", "Batch…", "Por lotes…"),
                        command("binomial", "Binomial…", "Binomial…"),
                        command("poisson", "Poisson…", "Poisson…"),
                        command("automated", "Automated…", "Automatizada…"),
                    ],
                ),
                command("distribution-id", "Individual distribution identification…", "Identificación de distribución individual…"),
                command("box-cox", "Box-Cox transformation…", "Transformación de Box-Cox…"),
                command("johnson", "Johnson transformation…", "Transformación de Johnson…"),
                SEP,
                submenu(
                    "gage",
                    "Gage study",
                    "Estudio del sistema de medición",
                    &[
                        command("worksheet", "Create gage R&R study worksheet…", "Crear hoja de trabajo para estudio R&R…"),
                        command("crossed", "Gage R&R (crossed)…", "R&R del sistema de medición (cruzado)…"),
                        command("nested", "Gage R&R (nested)…", "R&R del sistema de medición (anidado)…"),
                        command("expanded", "Expanded gage R&R…", "R&R del sistema de medición ampliado…"),
                        command("run-chart", "Gage run chart…", "Gráfica de corridas del sistema de medición…"),
                        command("linearity-bias", "Gage linearity and bias…", "Linealidad y sesgo del sistema de medición…"),
                        command("type-1", "Type 1 gage study…", "Estudio tipo 1 del sistema de medición…"),
                        command("attribute", "Attribute gage study…", "Estudio del sistema de medición por atributos…"),
                        command("emp", "EMP crossed…", "EMP cruzado…"),
                        SEP,
                        command("vda-5", "VDA 5 study…", "Estudio VDA 5…"),
                    ],
                ),
                command("attribute-agreement", "Attribute agreement analysis…", "Análisis de concordancia de atributos…"),
                SEP,
                command("multi-vari", "Multi-vari chart…", "Gráfica multi-vari…"),
                command("variability", "Variability chart…", "Gráfica de variabilidad…"),
                SEP,
                command("tolerance-intervals", "Tolerance intervals…", "Intervalos de tolerancia…"),
                command("acceptance-sampling", "Acceptance sampling…", "Muestreo de aceptación…"),
                SEP,
                command("oee", "OEE calculator…", "Calculadora de OEE…"),
            ],
        ),
        submenu(
            "dominant-cause",
            "Dominant-Cause Tools",
            "Herramientas de causa dominante",
            &[
                command("concentration", "Concentration chart…", "Gráfica de concentración…"),
                command("components-search", "Components search…", "Búsqueda de componentes…"),
                command("paired-comparisons", "Paired comparisons…", "Comparaciones pareadas…"),
                command("product-process-search", "Product/process search…", "Búsqueda de producto/proceso…"),
                command("variables-search", "Variables search…", "Búsqueda de variables…"),
                SEP,
                command("b-vs-c", "B vs C test…", "Prueba B vs C…"),
                command("end-count", "Tukey end-count test…", "Prueba de conteo de extremos de Tukey…"),
                SEP,
                command("tolerance-parallelogram", "Realistic tolerance parallelogram…", "Paralelogramo de tolerancia realista…"),
                command("measurement-agreement", "Measurement agreement plot…", "Gráfica de concordancia de mediciones…"),
                command("pre-control", "Pre-Control…", "Precontrol…"),
            ],
        ),
        SEP,
        submenu(
            "reliability",
            "Reliability/Survival",
            "Confiabilidad/Supervivencia",
            &[
                command("distribution", "Distribution analysis…", "Análisis de distribución…"),
                command("cox", "Cox regression…", "Regresión de Cox…"),
                command("accelerated-life", "Accelerated life testing…", "Pruebas de vida acelerada…"),
                command("life-regression", "Regression with life data…", "Regresión con datos de vida…"),
                command("probit", "Probit analysis…", "Análisis probit…"),
                SEP,
                command("repairable", "Repairable systems…", "Sistemas reparables…"),
                command("test-plans", "Test plans…", "Planes de prueba…"),
                command("warranty", "Warranty analysis…", "Análisis de garantía…"),
                command("stability", "Stability study…", "Estudio de estabilidad…"),
                command("stability-worksheet", "Create stability study worksheet…", "Crear hoja de estudio de estabilidad…"),
            ],
        ),
        submenu(
            "multivariate",
            "Multivariate",
            "Multivariado",
            &[
                command("principal-components", "Principal components…", "Componentes principales…"),
                command("factor", "Factor analysis…", "Análisis factorial…"),
                command("discriminant", "Discriminant analysis…", "Análisis discriminante…"),
                command("cluster-observations", "Cluster observations…", "Conglomerado de observaciones…"),
                command("cluster-variables", "Cluster variables…", "Conglomerado de variables…"),
                command("correspondence", "Correspondence analysis…", "Análisis de correspondencia…"),
                command("item", "Item analysis…", "Análisis de ítems…"),
            ],
        ),
        submenu(
            "time-series",
            "Time Series",
            "Series de tiempo",
            &[
                command("trend", "Trend analysis…", "Análisis de tendencia…"),
                command("decomposition", "Decomposition…", "Descomposición…"),
                command("moving-average", "Moving average…", "Promedio móvil…"),
                command("single-exponential", "Single exponential smoothing…", "Suavización exponencial simple…"),
                command("double-exponential", "Double exponential smoothing…", "Suavización exponencial doble…"),
                command("winters", "Winters' method…", "Método de Winters…"),
                SEP,
                command("autocorrelation", "Autocorrelation…", "Autocorrelación…"),
                command("partial-autocorrelation", "Partial autocorrelation…", "Autocorrelación parcial…"),
                command("cross-correlation", "Cross correlation…", "Correlación cruzada…"),
                SEP,
                command("arima", "ARIMA…", "ARIMA…"),
                command("best-arima", "Forecast with best ARIMA…", "Pronóstico con el mejor ARIMA…"),
                command("dickey-fuller", "Augmented Dickey-Fuller test…", "Prueba de Dickey-Fuller aumentada…"),
            ],
        ),
        submenu(
            "tables",
            "Tables",
            "Tablas",
            &[
                command("tally", "Tally individual variables…", "Recuento de variables individuales…"),
                command("cross-tabulation", "Cross tabulation and chi-square…", "Tabulación cruzada y chi-cuadrada…"),
                command("chi-square-fit", "Chi-square goodness-of-fit test…", "Prueba de bondad de ajuste de chi-cuadrada…"),
                command("tabulated", "Tabulated statistics…", "Estadísticas tabuladas…"),
            ],
        ),
        SEP,
        submenu(
            "nonparametrics",
            "Nonparametrics",
            "No paramétricas",
            &[
                command("sign", "1-sample sign test…", "Prueba de los signos de 1 muestra…"),
                command("wilcoxon", "1-sample Wilcoxon…", "Wilcoxon de 1 muestra…"),
                command("mann-whitney", "Mann-Whitney…", "Mann-Whitney…"),
                command("kruskal-wallis", "Kruskal-Wallis…", "Kruskal-Wallis…"),
                command("mood-median", "Mood's median test…", "Prueba de la mediana de Mood…"),
                command("friedman", "Friedman test…", "Prueba de Friedman…"),
                command("runs", "Runs test…", "Prueba de corridas…"),
            ],
        ),
        submenu(
            "equivalence",
            "Equivalence Tests",
            "Pruebas de equivalencia",
            &[
                command("one-sample", "1-sample…", "1 muestra…"),
                command("two-sample", "2-sample…", "2 muestras…"),
                command("paired", "Paired…", "Pareada…"),
                command("crossover", "2×2 crossover design…", "Diseño cruzado 2×2…"),
            ],
        ),
        submenu(
            "power",
            "Power and Sample Size",
            "Potencia y tamaño de muestra",
            &[
                command("one-z", "1-sample Z…", "Z de 1 muestra…"),
                command("one-t", "1-sample t…", "t de 1 muestra…"),
                command("two-t", "2-sample t…", "t de 2 muestras…"),
                command("paired-t", "Paired t…", "t pareada…"),
                command("one-proportion", "1 proportion…", "1 proporción…"),
                command("two-proportions", "2 proportions…", "2 proporciones…"),
                command("one-variance", "1 variance…", "1 varianza…"),
                command("two-variances", "2 variances…", "2 varianzas…"),
                command("one-way", "One-way ANOVA…", "ANOVA de un factor…"),
                SEP,
                command("estimation", "Sample size for estimation…", "Tamaño de muestra para estimación…"),
                command("tolerance-intervals", "Sample size for tolerance intervals…", "Tamaño de muestra para intervalos de tolerancia…"),
                SEP,
                command("factorial", "2-level factorial design…", "Diseño factorial de 2 niveles…"),
                command("plackett-burman", "Plackett-Burman design…", "Diseño de Plackett-Burman…"),
            ],
        ),
        submenu(
            "resampling",
            "Resampling",
            "Remuestreo",
            &[
                command("bootstrap-one", "1-sample bootstrap…", "Bootstrap de 1 muestra…"),
                command("bootstrap-two", "2-sample bootstrap…", "Bootstrap de 2 muestras…"),
                command("randomization", "Randomization test…", "Prueba de aleatorización…"),
            ],
        ),
        SEP,
        submenu(
            "predictive",
            "Predictive Analytics",
            "Análisis predictivo",
            &[
                command("decision-tree", "Decision tree…", "Árbol de decisión…"),
                command("random-forest", "Random forest…", "Bosque aleatorio…"),
                command("gradient-boosting", "Gradient boosting…", "Potenciación del gradiente…"),
                command("model-comparison", "Automated model comparison…", "Comparación automática de modelos…"),
            ],
        ),
    ],
);

const GRAPH: MenuEntry = submenu(
    "graph",
    "Graph",
    "Gráfica",
    &[
        command("histogram", "Histogram…", "Histograma…"),
        command("dotplot", "Dotplot…", "Gráfica de puntos…"),
        command("boxplot", "Boxplot…", "Gráfica de caja…"),
        command("individual-value", "Individual value plot…", "Gráfica de valores individuales…"),
        command("interval", "Interval plot…", "Gráfica de intervalos…"),
        SEP,
        command("scatterplot", "Scatterplot…", "Gráfica de dispersión…"),
        command("matrix", "Matrix plot…", "Gráfica de matriz…"),
        command("bubble", "Bubble plot…", "Gráfica de burbujas…"),
        SEP,
        command("bar", "Bar chart…", "Gráfica de barras…"),
        command("pie", "Pie chart…", "Gráfica circular…"),
        command("time-series", "Time series plot…", "Gráfica de series de tiempo…"),
        SEP,
        command("probability", "Probability plot…", "Gráfica de probabilidad…"),
        command("distribution", "Distribution plot…", "Gráfica de distribución…"),
        SEP,
        submenu(
            "3d",
            "3D plots",
            "Gráficas 3D",
            &[
                command("contour", "Contour plot…", "Gráfica de contorno…"),
                command("surface", "3D surface plot…", "Gráfica de superficie 3D…"),
                command("wireframe", "3D wireframe plot…", "Gráfica de malla 3D…"),
            ],
        ),
        submenu(
            "advanced",
            "Advanced plots",
            "Gráficas avanzadas",
            &[
                command("heatmap", "Heatmap…", "Mapa de calor…"),
                command("parallel", "Parallel coordinates plot…", "Gráfica de coordenadas paralelas…"),
                command("correlogram", "Correlogram…", "Correlograma…"),
                command("binned-scatterplot", "Binned scatterplot…", "Gráfica de dispersión agrupada…"),
                command("wafer", "Wafer plot…", "Gráfica de oblea…"),
            ],
        ),
        SEP,
        command("builder", "Graph builder…", "Generador de gráficas…"),
    ],
);

const ASSISTANT: MenuEntry = submenu(
    "assistant",
    "Assistant",
    "Asistente",
    &[
        command("start", "Don’t know where to start?", "¿No sabes por dónde empezar?"),
        SEP,
        command("msa", "Check a measurement system…", "Comprobar un sistema de medición…"),
        command("capability", "Check whether a process meets its limits…", "Comprobar si un proceso cumple sus límites…"),
        SEP,
        command("graphs", "Choose a graph…", "Elegir una gráfica…"),
        command("tests", "Compare with a target, two groups or more…", "Comparar con un objetivo, dos grupos o más…"),
        command("regression", "Relate one thing to another…", "Relacionar una cosa con otra…"),
        command("doe", "Plan and analyze an experiment…", "Planear y analizar un experimento…"),
        SEP,
        command("control-charts", "Choose a control chart…", "Elegir una gráfica de control…"),
    ],
);

const PROJECT: MenuEntry = submenu(
    "project",
    "Project",
    "Proyecto",
    &[
        command("new", "New workspace…", "Nuevo espacio de trabajo…"),
        command("workspace", "Show workspace", "Mostrar espacio de trabajo"),
        command("tollgate", "Tollgate review…", "Revisión de fase…"),
        command("storyboard", "Storyboard report…", "Reporte storyboard…"),
        SEP,
        submenu(
            "define",
            "Define and Plan",
            "Definir y planear",
            &[
                command("charter", "Project charter…", "Acta del proyecto…"),
                command("sipoc", "SIPOC…", "SIPOC…"),
                command("voc", "Voice of the customer…", "Voz del cliente…"),
                command("ctq-tree", "CTQ tree…", "Árbol CTQ…"),
                command("stakeholders", "Stakeholder analysis…", "Análisis de partes interesadas…"),
                command("raci", "RACI chart…", "Matriz RACI…"),
                command("benefits", "Financial benefits…", "Beneficios financieros…"),
                command("plan", "Project plan (Gantt)…", "Plan del proyecto (Gantt)…"),
                command("action-plan", "Action plan…", "Plan de acción…"),
            ],
        ),
        submenu(
            "maps",
            "Maps",
            "Mapas",
            &[
                command("process-map", "Process map…", "Mapa de proceso…"),
                command("vsm", "Value stream map…", "Mapa de flujo de valor…"),
                command("data-collection", "Data collection plan…", "Plan de recolección de datos…"),
            ],
        ),
        submenu(
            "ideas",
            "Ideas and Causes",
            "Ideas y causas",
            &[
                command("fishbone", "Fishbone…", "Espina de pescado…"),
                command("mind-map", "Mind map…", "Mapa mental…"),
                command("ct-tree", "CT tree…", "Árbol CT…"),
                command("five-whys", "5 Whys…", "5 porqués…"),
                command("ce-matrix", "Cause-and-effect matrix…", "Matriz causa-efecto…"),
            ],
        ),
        submenu(
            "risk",
            "Risk and Control",
            "Riesgo y control",
            &[
                command("dfmea", "Design FMEA…", "AMEF de diseño…"),
                command("pfmea", "Process FMEA…", "AMEF de proceso…"),
                command("control-plan", "Control plan…", "Plan de control…"),
                command("key-settings-lock", "Key-settings lock plan…", "Plan de bloqueo de ajustes clave…"),
                command("process-certification", "Process certification…", "Certificación del proceso…"),
                command("monte-carlo", "Monte Carlo simulation…", "Simulación Monte Carlo…"),
            ],
        ),
        submenu(
            "decisions",
            "Decisions",
            "Decisiones",
            &[
                command("pugh", "Pugh matrix…", "Matriz de Pugh…"),
                command("desirability", "Solution desirability matrix…", "Matriz de deseabilidad de soluciones…"),
                command("impact-effort", "Impact vs. effort…", "Impacto vs. esfuerzo…"),
                command("kano", "Kano model…", "Modelo de Kano…"),
                command("house-of-quality", "House of quality…", "Casa de la calidad…"),
                command("swot", "SWOT…", "FODA…"),
            ],
        ),
        submenu(
            "lean",
            "Lean",
            "Lean",
            &[
                command("line-balancing", "Line balancing…", "Balanceo de línea…"),
                command("smed", "Quick changeover (SMED)…", "Cambio rápido (SMED)…"),
                command("kanban", "Kanban and supermarket sizing…", "Dimensionamiento de kanban y supermercado…"),
                command("five-s", "5S audit…", "Auditoría 5S…"),
                command("standard-work", "Standard work…", "Trabajo estandarizado…"),
                command("work-combination", "Standard work combination chart…", "Hoja de combinación de trabajo estandarizado…"),
            ],
        ),
        submenu(
            "improve",
            "Improve and Hand Off",
            "Mejorar y entregar",
            &[
                command("containment", "Containment actions…", "Acciones de contención…"),
                command("pilot-plan", "Pilot plan…", "Plan piloto…"),
                command("handoff", "Handoff checklist…", "Lista de entrega…"),
                command("lessons", "Lessons learned…", "Lecciones aprendidas…"),
            ],
        ),
    ],
);

const HELP: MenuEntry = submenu(
    "help",
    "Help",
    "Ayuda",
    &[
        command("guide", "How to use StatLab", "Cómo usar StatLab"),
        command("examples", "Examples…", "Ejemplos…"),
        command("simulators", "Simulators…", "Simuladores…"),
        command("shortcuts", "Keyboard shortcuts", "Atajos de teclado"),
        command("learn", "Learn statistics (articles)", "Aprende estadística (artículos)"),
        command("paths", "Learning paths", "Rutas de aprendizaje"),
        SEP,
        command("report", "Report a problem…", "Reportar un problema…"),
        command("about", "About StatLab", "Acerca de StatLab"),
    ],
);
/// The menu bar, left to right, in the conventional order for statistics software.
pub const MENUS: &[MenuEntry] = &[FILE, DATA, CALC, STAT, GRAPH, ASSISTANT, PROJECT, HELP];

/// `allLeaves`: every leaf with its dotted id (file.save, stat.basic.descriptive...).
pub fn all_leaves() -> Vec<(String, MenuLeaf)> {
    fn walk(entries: &[MenuEntry], prefix: &str, out: &mut Vec<(String, MenuLeaf)>) {
        for entry in entries {
            match entry {
                MenuEntry::Separator => {}
                MenuEntry::Leaf(leaf) => out.push((dotted(prefix, leaf.id), *leaf)),
                MenuEntry::Submenu(submenu) => walk(submenu.children, &dotted(prefix, submenu.id), out),
            }
        }
    }
    let mut out = Vec::new();
    walk(MENUS, "", &mut out);
    out
}

fn dotted(prefix: &str, id: &str) -> String {
    if prefix.is_empty() { id.to_owned() } else { format!("{prefix}.{id}") }
}

/// `text.replace(/…$/, '')`: a menu label without its closing "…".
pub fn without_ellipsis(text: &str) -> String {
    text.strip_suffix('…').unwrap_or(text).to_owned()
}

/// A command title in both languages, owned: the menu label without its "…".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title {
    pub en: String,
    pub es: String,
}

/// `commandTitle`: a command's name as its dialog, its results and the log give it: the menu label
/// without its "…". Titles for commands whose menu label only makes sense inside its submenu come
/// from `TITLES`.
pub fn command_title(id: &str) -> Title {
    let (en, es) = command_label(id).map_or((id, id), |label| (label.en, label.es));
    Title { en: en.to_owned(), es: es.to_owned() }
}

/// What a command's result is called where results and steps are listed: its title, or "Report
/// card" for the Assistant's cards, whose menu entries name what the person set out to do.
pub fn result_title(id: &str) -> Title {
    if id.starts_with("assistant.") {
        return Title { en: "Report card".to_owned(), es: "Boleta de revisión".to_owned() };
    }
    command_title(id)
}

/// The same as a text of both languages, or none for a command the menus do not have.
pub fn command_label(id: &str) -> Option<Localized> {
    let titled = match id {
        "stat.quality.capability.normal" => Some(ui::capNormalTitle),
        "stat.quality.capability.nonnormal" => Some(ui::capNonnormalTitle),
        "stat.quality.capability.automated" => Some(ui::capAutomatedTitle),
        "stat.quality.capability.nonparametric" => Some(ui::capNonparametricTitle),
        "stat.quality.capability.between-within" => Some(ui::capBetweenWithinTitle),
        "stat.quality.capability.batch" => Some(ui::capBatchTitle),
        "stat.quality.capability.binomial" => Some(ui::capBinomialTitle),
        "stat.quality.capability.poisson" => Some(ui::capPoissonTitle),
        _ => None,
    };
    let label = titled.or_else(|| all_leaves().into_iter().find(|(known, _)| known == id).map(|(_, leaf)| leaf.label))?;
    let bare = |text: &'static str| text.strip_suffix('…').unwrap_or(text);
    Some(Localized { en: bare(label.en), es: bare(label.es) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v1's `PHASES`: the phases of the roadmap that deliver a command still to build.
    const PHASES: [&str; 11] = ["P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12"];

    /// Every menu node with its dotted id, depth first (v1's `walk` in `menus.test.ts`).
    fn all_nodes() -> Vec<(String, MenuNode)> {
        fn walk(entries: &[MenuEntry], prefix: &str, out: &mut Vec<(String, MenuNode)>) {
            for entry in entries {
                match entry {
                    MenuEntry::Separator => {}
                    MenuEntry::Leaf(leaf) => out.push((dotted(prefix, leaf.id), MenuNode::Leaf(*leaf))),
                    MenuEntry::Submenu(submenu) => {
                        let id = dotted(prefix, submenu.id);
                        out.push((id.clone(), MenuNode::Submenu(*submenu)));
                        walk(submenu.children, &id, out);
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(MENUS, "", &mut out);
        out
    }

    /// The menu bar and every submenu, with their entries.
    fn all_menus() -> Vec<(String, &'static [MenuEntry])> {
        let mut menus = vec![("menu bar".to_owned(), MENUS)];
        for (id, node) in all_nodes() {
            if let MenuNode::Submenu(submenu) = node {
                menus.push((id, submenu.children));
            }
        }
        menus
    }

    // v1's src/app/menus.test.ts.
    #[test]
    fn has_file_data_calc_stat_graph_assistant_project_and_help_in_the_menu_bar() {
        let ids: Vec<&str> = MENUS.iter().map(|menu| if let MenuEntry::Submenu(menu) = menu { menu.id } else { "" }).collect();
        assert_eq!(ids, ["file", "data", "calc", "stat", "graph", "assistant", "project", "help"]);
    }

    #[test]
    fn labels_every_entry_in_every_language() {
        for (id, node) in all_nodes() {
            let label = node.label();
            for (lang, text) in [("en", label.en), ("es", label.es)] {
                assert!(!text.trim().is_empty(), "{id} ({lang})");
                assert_eq!(text, text.trim(), "{id} ({lang}) has stray spaces");
            }
        }
    }

    #[test]
    fn uses_unique_kebab_case_ids_so_dotted_ids_identify_each_tool() {
        let nodes = all_nodes();
        let mut ids: Vec<&str> = nodes.iter().map(|(id, _)| id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), nodes.len());
        for (id, node) in &nodes {
            let ok =
                node.id().split('-').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
            assert!(ok, "{id}");
        }
    }

    #[test]
    fn gives_every_entry_either_a_phase_from_the_roadmap_or_a_working_command() {
        let mut working = Vec::new();
        for (id, leaf) in all_leaves() {
            match leaf.phase {
                Some(phase) => assert!(PHASES.contains(&phase), "{id}: {phase}"),
                None => working.push(id),
            }
        }
        // The working commands are those the interface runs (statlab-web's `ui`) and the recipes know:
        // every Stat and Graph command that works has its settings' shape, and no planned one does (but
        // the control charts, whose shape statlab-data gives every chart under their menu), except
        // the Stat tools that write columns into the worksheet, as the Calc tools do, rather than
        // give a result.
        const WORKSHEET_TOOLS: [&str; 11] = [
            "stat.quality.gage.worksheet",
            "stat.doe.factorial.create",
            "stat.doe.factorial.general",
            "stat.doe.response-surface.create",
            "stat.doe.mixture.create",
            "stat.doe.taguchi.create",
            "stat.doe.screening.plackett-burman",
            "stat.doe.optimal",
            "stat.doe.screening.definitive",
            "stat.doe.factorial.split-plot",
            "stat.reliability.stability-worksheet",
        ];
        for (id, leaf) in all_leaves() {
            let shape = statlab_data::settings::shape_of(&id).is_some();
            match leaf.phase {
                None if WORKSHEET_TOOLS.contains(&id.as_str()) => assert!(!shape, "{id}"),
                None if id.starts_with("stat.") || id.starts_with("graph.") => assert!(shape, "{id}"),
                Some(_) if !id.starts_with("stat.control-charts.") => assert!(!shape, "{id}"),
                _ => {}
            }
        }
        assert_eq!(working.len(), statlab_data::menu_leaves::MENU_LEAVES.iter().filter(|(_, phase)| phase.is_none()).count());
    }

    #[test]
    fn gives_every_submenu_items_with_separators_only_between_items() {
        for (name, entries) in all_menus() {
            assert!(!entries.is_empty(), "{name}");
            assert!(!matches!(entries[0], MenuEntry::Separator), "{name} starts with a separator");
            assert!(!matches!(entries[entries.len() - 1], MenuEntry::Separator), "{name} ends with a separator");
            for pair in entries.windows(2) {
                assert!(!matches!(pair, [MenuEntry::Separator, MenuEntry::Separator]), "{name} has two separators in a row");
            }
        }
    }

    #[test]
    fn keeps_menus_to_at_most_three_levels_so_they_fit_on_screen() {
        for (id, _) in all_nodes() {
            assert!(id.split('.').count() <= 4, "{id}");
        }
    }

    /// Whether `text` names a trademark (CLAUDE.md, "Naming and legal"); v1's regular expression
    /// `/<the leading package>|sixpack|red ?x|green ?y|shainin|isoplot|positrol|rolling top 5|gemba ?kaizen|blitz qfd|global 8d|\bcart\b|treenet|\bmars\b|random forests/i`.
    pub(crate) fn names_a_trademark(text: &str) -> bool {
        let text = text.to_lowercase();
        let plain =
            [concat!("mini", "tab"), "sixpack", "redx", "red x", "greeny", "green y", "shainin", "isoplot", "positrol", "rolling top 5"];
        let more = ["gemba kaizen", "gembakaizen", "blitz qfd", "global 8d", "treenet", "random forests"];
        let word = |name: &str| {
            text.match_indices(name).any(|(at, _)| {
                let before = text[..at].chars().next_back();
                let after = text[at + name.len()..].chars().next();
                let boundary = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                boundary(before) && boundary(after)
            })
        };
        plain.iter().chain(&more).any(|name| text.contains(name)) || word("cart") || word("mars")
    }

    #[test]
    fn keeps_trademarked_names_out_of_labels() {
        for (id, node) in all_nodes() {
            let label = node.label();
            for (lang, text) in [("en", label.en), ("es", label.es)] {
                assert!(!names_a_trademark(text), "{id} ({lang}): {text}");
            }
        }
        for name in
            [concat!("Mini", "tab"), "Process Capability Sixpack", "Red X", "RedX", "Green Y", "CART", "MARS model", "Random Forests"]
        {
            assert!(names_a_trademark(name), "{name}");
        }
        for name in ["Cartesian", "marshal", "Capability summary", "Random forest"] {
            assert!(!names_a_trademark(name), "{name}");
        }
    }

    /// The shortcuts the shell shows and listens for: v1's, each on one working command.
    #[test]
    fn gives_each_shortcut_to_one_working_command() {
        let shortcuts: Vec<(String, &str, bool)> = all_leaves()
            .into_iter()
            .filter_map(|(id, leaf)| {
                leaf.shortcut.map(|shortcut| {
                    assert!(leaf.phase.is_none(), "{id} has a shortcut but is not built");
                    (id, shortcut.key, shortcut.shift)
                })
            })
            .collect();
        let expected = [("file.open", "o", false), ("file.save", "s", false), ("file.save-as", "s", true), ("calc.super", "k", false)];
        assert_eq!(shortcuts, expected.map(|(id, key, shift)| (id.to_owned(), key, shift)));
        let mut keys: Vec<_> = shortcuts.iter().map(|(_, key, shift)| (*key, *shift)).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), shortcuts.len());
    }
}
