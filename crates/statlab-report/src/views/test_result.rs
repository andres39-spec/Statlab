//! The view of P2's tests (`kind: "test"`): one view for every test whose result is tables of
//! typed cells and readings in words, so each new test brings only its engine, its Show-code
//! Python, its reader and its dialog. A saved result keeps numbers and message keys, never words,
//! so it reads in either language; this view writes the words.
//!
//! A message is `{ key, values }`: `key` names a text in `WORDS` (or the means tests' and the
//! results' texts), and each value is a plain text (a column's name), a nested message, or a
//! number with its format, `{ f, v }`. A table's columns each have a format, which says how its
//! cells are written:
//!
//! - `text`: a text, or a message;
//! - `count`: a whole number as it is;
//! - `number`: a number in its shortest form;
//! - `typed`: a number as the person typed it, with the region's decimal mark;
//! - `stat`: to one decimal more than the data have, as the descriptive statistics;
//! - `data`: to the data's own decimals;
//! - `fixed0` to `fixed9`: to that many decimals;
//! - `sig1` to `sig9`: to that many significant digits;
//! - `p`: a p-value, to three decimals;
//! - `df`: degrees of freedom, whole as they are, else to two decimals;
//! - `percent`: a level, 0.95, as 95%;
//! - `interval:<format>`: two ends, `[lower, upper]`, each in `<format>`, written (lower, upper),
//!   or the one end a one-sided alternative gives when the other is null.
//!
//! A missing number (null) is written `*`.
#![allow(non_upper_case_globals)]

use serde_json::{Map, Value};

use super::descriptive::statistic as stat_text;
use super::results::FitPanels;
use super::results::StressPlot;
use super::results::{
    BinnedPlot, BuilderPlot, CategoryMap, CorrelogramChart, CurveName, CurvePlot, DendrogramPlot, EffectsPlot, HeatmapPlot, MeansPlot,
    Outline, ParallelPlot, PointMap, SurfacePlot, TestBars, TestChart, TestHistogram, TestMessage, TestResult, TestTable, WaferPlot,
    ZonesChart,
};
use super::results::{LifePlot, VariationLine, VariationPanel, VariationPlot};
use super::{
    GlossaryEntry, ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, comma, entry, list_separator, numeric_column,
    text_column, tick,
};
use crate::charts::bar_chart::{BarChartInput, BarSeries as BarSeriesInput, bar_chart_drawing};
use crate::charts::category_map::{CategoryMapInput, MapCell, category_map_drawing};
use crate::charts::control_chart::{ControlChartInput, ControlPanel, LineLabels, control_chart_panels};
use crate::charts::correlation_map::{CorrelationMapInput, correlation_map_drawing};
use crate::charts::correlogram::{CorrelogramInput, correlogram_drawing};
use crate::charts::effects_plot::{EffectsInput, EffectsKind, effects_drawing};
use crate::charts::histogram::{Bins, HistogramInput, histogram_panel};
use crate::charts::life_plot::{LifeLine, LifePanel, LifePlotInput, LifeScale, LifeSeries, life_plot_drawing};
use crate::charts::means_plot::{MeansLineInput, MeansPanelInput, MeansPlotInput, means_plot_panels};
use crate::charts::power_curve::{CurveLineInput, PowerCurveInput, power_curve_drawing};
use crate::charts::pre_control::{PreControlInput, ZoneKind, pre_control_drawing};
use crate::charts::shapes::CATEGORY_FILLS;
use crate::charts::shapes::stack_drawings;
use crate::charts::shapes::{ColorRole, Drawing, Shape};
use crate::charts::stress_plot::{StressMark, StressPlotInput, StressScale, StressSeries, stress_plot_drawing};
use crate::charts::surface_plot::{SurfaceChartInput, SurfaceKind, surface_drawing};
use crate::charts::variation_plot::{
    LevelRowInput, SpanInput, VariationLineInput, VariationPanelInput, VariationPlotInput, variation_plot_panels,
};
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

macro_rules! words {
    ($($name:ident: $en:expr, $es:expr;)*) => {
        $(pub const $name: Localized = Localized { en: $en, es: $es };)*
        /// Every text of the tests' view, by its key.
        pub const WORDS: &[(&str, Localized)] = &[$((stringify!($name), $name)),*];
    };
}

words! {
    // The analysis of means' decision charts.
    anomUpper: "UDL", "LSD";
    anomCenter: "Center", "Centro";
    anomLower: "LDL", "LID";
    anomKey: "Each point is a level's mean (or a sample's proportion or rate); the decision limits are where a point would be beyond chance at the level of significance. Red squares are outside them.", "Cada punto es la media de un nivel (o la proporción o la tasa de una muestra); los límites de decisión marcan dónde un punto ya no se explica por el azar al nivel de significancia. Los cuadrados rojos quedan fuera de ellos.";
    anomName: "{name}", "{name}";
    // The main effects and interaction plots.
    fpMainTitle: "Main effects plot for {response}", "Gráfica de efectos principales de {response}";
    fpInteractionTitle: "Interaction plot for {response}", "Gráfica de interacción de {response}";
    fpMeanAxis: "Mean of {response}", "Media de {response}";
    fpPairPanel: "{first} × {second}: a line for each level of {second}", "{first} × {second}: una línea por cada nivel de {second}";
    fpReference: "Overall mean", "Media general";
    fpMeansCaption: "Means of {response} at each level", "Medias de {response} en cada nivel";
    fpSpreadCaption: "How far each factor moves the mean of {response}", "Cuánto mueve cada factor la media de {response}";
    fpCellsCaption: "Means of {response} by {first} (rows) and {second} (columns)", "Medias de {response} por {first} (filas) y {second} (columnas)";
    fpMean: "Mean", "Media";
    fpLevels: "Levels", "Niveles";
    fpSmallest: "Smallest mean", "Media menor";
    fpLargest: "Largest mean", "Media mayor";
    fpSpread: "Spread", "Amplitud";
    fpOverall: "{response}: the overall mean, the dashed line, is {mean}, from {n} rows.", "{response}: la media general, la línea punteada, es {mean}, de {n} filas.";
    fpMissingOne: "1 row with a missing value is left out.", "Se deja fuera 1 fila con un valor faltante.";
    fpMissing: "{count} rows with a missing value are left out.", "Se dejan fuera {count} filas con un valor faltante.";
    fpNoRows: "{response}: no row has a value in the response and in every factor, so there are no means to plot.", "{response}: ninguna fila tiene un valor en la respuesta y en todos los factores, así que no hay medias que graficar.";
    fpMoves: "{factor} moves {response} the most: its level means span {spread}.", "{factor} es el factor que más mueve {response}: sus medias por nivel abarcan {spread}.";
    fpMovesOne: "The level means of {factor} span {spread}.", "Las medias por nivel de {factor} abarcan {spread}.";
    fpEffect: "{first} × {second}: the interaction effect is {effect}, half the change in the effect of {first} between the two levels of {second}; parallel lines would give 0.", "{first} × {second}: el efecto de interacción es {effect}, la mitad del cambio en el efecto de {first} entre los dos niveles de {second}; con líneas paralelas sería 0.";
    fpDeparture: "{first} × {second}: the cell means depart from parallel lines by up to {departure}.", "{first} × {second}: las medias de las celdas se apartan de líneas paralelas hasta en {departure}.";
    fpEmptyOne: "{first} × {second}: 1 combination has no rows, so its lines break there.", "{first} × {second}: 1 combinación no tiene filas, así que sus líneas se cortan ahí.";
    fpEmpty: "{first} × {second}: {count} combinations have no rows, so their lines break there.", "{first} × {second}: {count} combinaciones no tienen filas, así que sus líneas se cortan ahí.";
    fpUnbalanced: "The rows are not balanced across the combinations of the factors' levels, so a level's mean also carries part of the other factors' effects; a general linear model's fitted means would separate them.", "Las filas no están balanceadas entre las combinaciones de niveles de los factores, así que la media de un nivel también lleva parte de los efectos de los otros factores; las medias ajustadas de un modelo lineal general los separarían.";
    fpNoTest: "The plot has no test: an ANOVA tells whether a difference is larger than the noise.", "La gráfica no tiene prueba: un ANOVA dice si una diferencia es mayor que el ruido.";
    fpMainTerm: "Main effect", "Efecto principal";
    fpInteractionTerm: "Interaction", "Interacción";
    fpDepartureTerm: "Departure from parallel lines", "Desviación de líneas paralelas";
    fpOverallTerm: "Overall mean", "Media general";
    glossaryFpMain: "how far the mean response moves between a factor's levels, averaged over the other factors.", "cuánto se mueve la respuesta media entre los niveles de un factor, promediando sobre los otros factores.";
    glossaryFpSpread: "a factor's largest level mean less its smallest: the factors with the widest spread move the response the most.", "la media mayor de un factor menos la menor: los factores con mayor amplitud son los que más mueven la respuesta.";
    glossaryFpInteraction: "the effect of one factor depends on the level of another; on the plot, lines that are not parallel.", "el efecto de un factor depende del nivel de otro; en la gráfica, líneas que no son paralelas.";
    glossaryFpDeparture: "how far a cell's mean is from what the two factors' level means alone would give; 0 when the lines are parallel.", "qué tan lejos está la media de una celda de lo que darían solo las medias por nivel de los dos factores; 0 cuando las líneas son paralelas.";
    glossaryFpOverall: "the mean of every row used, drawn as the dashed reference line.", "la media de todas las filas usadas, dibujada como la línea de referencia punteada.";
    anomChartLevels: "Analysis of means for {response}", "Análisis de medias de {response}";
    anomChartFactor: "Main effect of {factor} on {response}", "Efecto principal de {factor} en {response}";
    anomChartInteraction: "Interaction of {first} and {second} on {response}", "Interacción de {first} y {second} en {response}";
    anomChartBinomial: "Analysis of means for the proportions of {response}", "Análisis de medias de las proporciones de {response}";
    anomChartPoisson: "Analysis of means for the counts of {response}", "Análisis de medias de los conteos de {response}";
    anomCombination: "{first} × {second}", "{first} × {second}";
    anomSample: "Sample", "Muestra";
    anomYMean: "Mean of {response}", "Media de {response}";
    anomYEffect: "Interaction effect", "Efecto de interacción";
    anomYProportion: "Proportion", "Proporción";
    anomYCount: "Count", "Conteo";
    anomLowerLimit: "Lower decision limit", "Límite de decisión inferior";
    anomUpperLimit: "Upper decision limit", "Límite de decisión superior";
    anomOutside: "Outside", "Fuera";
    anomOutsideYes: "Yes", "Sí";
    anomSummary: "Decision limits", "Límites de decisión";
    anomChart: "Chart", "Gráfica";
    anomH: "h (critical value)", "h (valor crítico)";
    anomMethod: "Method", "Método";
    anomMethodExact: "Exact", "Exacto";
    anomMethodSidak: "Šidák's bound", "Cota de Šidák";
    anomHypotheses: "Each point is compared with the overall mean: a point outside its decision limits differs from it at α = {alpha}, a risk taken for the chart as a whole.",
        "Cada punto se compara con la media general: un punto fuera de sus límites de decisión difiere de ella a α = {alpha}, un riesgo que vale para la gráfica completa.";
    anomInteractionEffects: "On the interaction chart each point is a cell’s effect, its mean less the overall mean and both factors’ effects, and is compared with 0: a point outside says the two factors do not simply add there.",
        "En la gráfica de interacción cada punto es el efecto de una celda, su media menos la media general y los efectos de ambos factores, y se compara con 0: un punto fuera dice que ahí los dos factores no simplemente se suman.";
    anomNoneOutside: "{chart}: every point is inside the decision limits, so none differs significantly at α = {alpha}.",
        "{chart}: todos los puntos quedan dentro de los límites de decisión, así que ninguno difiere significativamente a α = {alpha}.";
    anomOneOutside: "{chart}: 1 of the {points} points is outside the decision limits ({names}), so it differs significantly at α = {alpha}.",
        "{chart}: 1 de los {points} puntos queda fuera de los límites de decisión ({names}), así que difiere significativamente a α = {alpha}.";
    anomSomeOutside: "{chart}: {count} of the {points} points are outside the decision limits ({names}), so they differ significantly at α = {alpha}.",
        "{chart}: {count} de los {points} puntos quedan fuera de los límites de decisión ({names}), así que difieren significativamente a α = {alpha}.";
    anomSidakUnequal: "{chart}: with unequal sizes the critical value h = {h} is Šidák's bound, a little wider than the exact one.",
        "{chart}: con tamaños desiguales el valor crítico h = {h} es la cota de Šidák, un poco más amplia que el valor exacto.";
    anomSidakInteraction: "{chart}: the critical value h = {h} is Šidák's bound over the interaction effects, a little wider than an exact one.",
        "{chart}: el valor crítico h = {h} es la cota de Šidák sobre los efectos de interacción, un poco más amplia que un valor exacto.";
    anomPooled: "S = {s}, the pooled standard deviation on {df} degrees of freedom, sets the width of the limits.",
        "S = {s}, la desviación estándar combinada con {df} grados de libertad, fija el ancho de los límites.";
    anomKnownSigma: "The limits use the normal approximation, with the spread the binomial or Poisson distribution gives at the overall mean and the exact critical value for a known σ.",
        "Los límites usan la aproximación normal, con la dispersión que da la distribución binomial o de Poisson en la media general y el valor crítico exacto para una σ conocida.";
    anomApproximationBinomial: "The normal approximation needs n·p̄ and n·(1 − p̄) above 5, and they are not here: read the limits with care.",
        "La aproximación normal necesita n·p̄ y n·(1 − p̄) mayores que 5, y aquí no lo son: lee los límites con cuidado.";
    anomApproximationPoisson: "The normal approximation needs a mean count of at least 5, and it is below that here: read the limits with care.",
        "La aproximación normal necesita un conteo medio de al menos 5, y aquí es menor: lee los límites con cuidado.";
    glossaryAnomLimits: "the overall mean ± h times each point's standard error: a point outside them differs from the overall mean at the significance level, with the risk α for the whole chart.",
        "la media general ± h veces el error estándar de cada punto: un punto fuera de ellos difiere de la media general al nivel de significancia, con el riesgo α para toda la gráfica.";
    glossaryAnomH: "the critical value: the upper α point of the largest standardized distance of a point from the overall mean (Nelson, 1983), exact for equal sizes.",
        "el valor crítico: el punto α superior de la mayor distancia estandarizada de un punto a la media general (Nelson, 1983), exacto para tamaños iguales.";
    glossaryAnomSidak: "a critical value that keeps the whole chart's risk at most α where no exact one applies, slightly wider than exact.",
        "un valor crítico que mantiene el riesgo de toda la gráfica en α como máximo donde no hay uno exacto, un poco más amplio que el exacto.";
    // Test for equal variances.
    evIntervalsCaption: "Standard deviations with {level} Bonferroni confidence intervals", "Desviaciones estándar con intervalos de confianza de Bonferroni de {level}";
    evIntervalsCaptionBy: "Standard deviations of {response} by {factor}, with {level} Bonferroni confidence intervals", "Desviaciones estándar de {response} por {factor}, con intervalos de confianza de Bonferroni de {level}";
    evBonferroniHead: "{level} Bonferroni CI for σ", "IC de Bonferroni de {level} para σ";
    evMcHead: "Multiple comparison interval", "Intervalo de comparación múltiple";
    evTestsCaption: "Tests", "Pruebas";
    evMultipleComparisons: "Multiple comparisons", "Comparaciones múltiples";
    evBartlett: "Bartlett", "Bartlett";
    evBonferroniTerm: "Bonferroni CI", "IC de Bonferroni";
    evMcTerm: "Multiple comparison interval", "Intervalo de comparación múltiple";
    evHypotheses: "Null hypothesis H₀: all the standard deviations are equal; alternative hypothesis H₁: at least one differs. Significance level α = {alpha}.",
        "Hipótesis nula H₀: todas las desviaciones estándar son iguales; hipótesis alternativa H₁: al menos una es diferente. Nivel de significancia α = {alpha}.";
    evBonferroniNote: "Each standard deviation's interval is at {individual} confidence, so the {k} intervals hold together with at least {level} confidence (Bonferroni).",
        "El intervalo de cada desviación estándar es de {individual} de confianza, así que los {k} intervalos se cumplen juntos con al menos {level} de confianza (Bonferroni).";
    evMcNote: "The multiple comparisons test does not assume normal distributions. Two levels whose multiple comparison intervals do not overlap have standard deviations that differ significantly; these intervals are for comparing levels, not confidence intervals for each σ.",
        "La prueba de comparaciones múltiples no supone distribuciones normales. Dos niveles cuyos intervalos de comparación múltiple no se traslapan tienen desviaciones estándar que difieren significativamente; estos intervalos sirven para comparar niveles, no son intervalos de confianza para cada σ.";
    evBartlettNote: "Bartlett's test assumes normal distributions; it is sensitive to departures from them.",
        "La prueba de Bartlett supone distribuciones normales; es sensible a las desviaciones de ellas.";
    evConstant: "A level's values do not vary, so only Levene's test can be worked out.",
        "Los valores de un nivel no varían, así que solo se puede calcular la prueba de Levene.";
    evEvidence: "{method}: the p-value, {p}, is below α = {alpha}, so the data give evidence that at least one standard deviation differs.",
        "{method}: el valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que al menos una desviación estándar es diferente.";
    evNoEvidence: "{method}: the p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level that the standard deviations differ. That does not show they are equal: a small sample can miss a difference.",
        "{method}: el valor p, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que las desviaciones estándar difieran. Eso no demuestra que sean iguales: una muestra pequeña puede no detectar una diferencia.";
    evNoP: "{method}: no p-value can be worked out from these data.", "{method}: no se puede calcular un valor p con estos datos.";
    evApart: "The multiple comparison intervals do not overlap for {pairs}: those levels' standard deviations differ significantly.",
        "Los intervalos de comparación múltiple no se traslapan para {pairs}: las desviaciones estándar de esos niveles difieren significativamente.";
    glossaryEvBonferroni: "a confidence interval for one level's standard deviation, each at 1 − α/k, so that all k hold together with at least the confidence chosen: Bonett's, which does not assume normal data, or the chi-square interval for normal data.",
        "un intervalo de confianza para la desviación estándar de un nivel, cada uno a 1 − α/k, para que los k se cumplan juntos con al menos la confianza elegida: el de Bonett, que no supone datos normales, o el de chi-cuadrada para datos normales.";
    glossaryEvMc: "an interval drawn for each level so that two levels whose intervals do not overlap differ significantly, with the risk α for all the comparisons together (Banga and Fox's method, from Bonett's test of two standard deviations).",
        "un intervalo trazado para cada nivel de modo que dos niveles cuyos intervalos no se traslapan difieren significativamente, con el riesgo α para todas las comparaciones juntas (el método de Banga y Fox, a partir de la prueba de Bonett de dos desviaciones estándar).";
    glossaryEvLevene: "the one-way ANOVA of the absolute distances of the values from their level's median (Brown and Forsythe's form of Levene's test): a level that spreads more has larger distances.",
        "el ANOVA de un factor de las distancias absolutas de los valores a la mediana de su nivel (la forma de Brown y Forsythe de la prueba de Levene): un nivel con más dispersión tiene distancias mayores.";
    glossaryEvBartlett: "a test that compares the levels' variances with their pooled variance on a log scale; powerful for normal data, but misled by heavy tails or outliers.",
        "una prueba que compara las varianzas de los niveles con su varianza combinada en escala logarítmica; potente con datos normales, pero la engañan las colas pesadas o los valores atípicos.";
    // Shared by the tests.
    testStatistics: "Descriptive statistics", "Estadísticas descriptivas";
    testEstimation: "Estimation", "Estimación";
    testTest: "Test", "Prueba";
    testSample: "Sample", "Muestra";
    testEstimate: "Estimate", "Estimación";
    testDifference: "Difference", "Diferencia";
    testRatio: "Ratio", "Razón";
    testMethod: "Method", "Método";
    testCi: "{level} CI for {symbol}", "IC de {level} para {symbol}";
    testUpperBound: "{level} upper bound for {symbol}", "Límite superior de {level} para {symbol}";
    testLowerBound: "{level} lower bound for {symbol}", "Límite inferior de {level} para {symbol}";
    testPValue: "P-Value", "Valor p";
    testZValue: "Z-Value", "Valor Z";
    testChiSquare: "Chi-Square", "Chi-cuadrada";
    testFValue: "F-Value", "Valor F";
    testDf: "DF", "GL";
    testDf1: "DF1", "GL1";
    testDf2: "DF2", "GL2";
    testDfTitle: "Degrees of freedom", "Grados de libertad";
    testN: "N", "N";
    testSampleNumber: "Sample {k}", "Muestra {k}";
    testCiTerm: "CI", "IC";
    testCiUsing: "{level} CI for {symbol}, {method}", "IC de {level} para {symbol}, {method}";
    testUpperUsing: "{level} upper bound for {symbol}, {method}", "Límite superior de {level} para {symbol}, {method}";
    testLowerUsing: "{level} lower bound for {symbol}, {method}", "Límite inferior de {level} para {symbol}, {method}";
    testNameMethod: "{name}, {method}", "{name}, {method}";
    testStatisticHead: "Test statistic", "Estadístico de prueba";
    testHypotheses: "Null hypothesis H₀: {symbol} = {h}; alternative hypothesis H₁: {symbol} {op} {h}.",
        "Hipótesis nula H₀: {symbol} = {h}; hipótesis alternativa H₁: {symbol} {op} {h}.";
    testInterval: "{name}: with {level} confidence, {symbol} is between {lower} and {upper}.",
        "{name}: con una confianza de {level}, {symbol} está entre {lower} y {upper}.";
    testAtMost: "{name}: with {level} confidence, {symbol} is at most {upper}.",
        "{name}: con una confianza de {level}, {symbol} es como máximo {upper}.";
    testAtLeast: "{name}: with {level} confidence, {symbol} is at least {lower}.",
        "{name}: con una confianza de {level}, {symbol} es como mínimo {lower}.";
    testEvidence: "The p-value, {p}, is below {alpha}, so the data give evidence that {symbol} {op} {h}.",
        "El valor p, {p}, es menor que {alpha}, así que los datos dan evidencia de que {symbol} {op} {h}.";
    testNoEvidence: "The p-value, {p}, is not below {alpha}, so the data do not give enough evidence at that level that {symbol} {op} {h}. That does not show that {symbol} = {h}: the interval holds every value the data allow.",
        "El valor p, {p}, no es menor que {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que {symbol} {op} {h}. Eso no demuestra que {symbol} = {h}: el intervalo contiene todos los valores que los datos permiten.";
    testMethodEvidence: "{method}: the p-value, {p}, is below α = {alpha}, so the data give evidence that {symbol} {op} {h}.",
        "{method}: el valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que {symbol} {op} {h}.";
    testMethodNoEvidence: "{method}: the p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level that {symbol} {op} {h}.",
        "{method}: el valor p, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que {symbol} {op} {h}.";
    testNotEqualShown: "That does not show that {symbol} = {h}: the interval holds every value the data allow.",
        "Eso no demuestra que {symbol} = {h}: el intervalo contiene todos los valores que los datos permiten.";
    testNoP: "No p-value can be worked out from these data.", "No se puede calcular un valor p con estos datos.";
    testNoInterval: "{name}: the data give no interval.", "{name}: los datos no dan un intervalo.";
    glossaryTestCi: "the confidence interval: the range of values the data allow for the population's value, at the confidence level chosen. A one-sided alternative gives one bound instead.",
        "el intervalo de confianza: el rango de valores que los datos permiten para el valor de la población, al nivel de confianza elegido. Una alternativa de un solo lado da un límite en su lugar.";
    glossaryTestP: "the chance of a result at least this far from the hypothesized value, in the direction of H₁, if H₀ were true. Below α, 1 minus the confidence level, is the usual sign against H₀.",
        "la probabilidad de un resultado al menos tan lejos del valor hipotético, en la dirección de H₁, si H₀ fuera cierta. Menos de α, 1 menos el nivel de confianza, es la señal habitual en contra de H₀.";
    glossaryTestZ: "how many standard errors the estimate is from the hypothesized value, on the normal approximation.",
        "a cuántos errores estándar está la estimación del valor hipotético, con la aproximación normal.";
    glossaryTestDf: "the degrees of freedom of the distribution the statistic is compared with.",
        "los grados de libertad de la distribución con la que se compara el estadístico.";

    // Proportions.
    testEvents: "Events", "Eventos";
    testTrials: "Trials", "Ensayos";
    testSampleP: "Sample p", "p de la muestra";
    testProportionSymbol: "p", "p";
    testProportionsSymbol: "p₁ − p₂", "p₁ − p₂";
    testExact: "Exact", "Exacto";
    testNormal: "Normal approximation", "Aproximación normal";
    testFisher: "Fisher's exact", "Exacta de Fisher";
    testExactBlaker: "The interval and the test are exact, from the binomial distribution: the adjusted Blaker interval, which is never wider than Clopper-Pearson's, and Blaker's test, whose p-value is below α only for values outside the interval.",
        "El intervalo y la prueba son exactos, de la distribución binomial: el intervalo de Blaker ajustado, que nunca es más ancho que el de Clopper-Pearson, y la prueba de Blaker, cuyo valor p es menor que α solo para valores fuera del intervalo.";
    testExactClopper: "The bound and the test are exact, from the binomial distribution (Clopper-Pearson's bound).",
        "El límite y la prueba son exactos, de la distribución binomial (el límite de Clopper-Pearson).";
    testWilsonMethod: "The interval is Wilson's score interval, and the test the score test on the normal approximation.",
        "El intervalo es el intervalo de puntuación de Wilson, y la prueba la prueba de puntuación con la aproximación normal.";
    testAgrestiMethod: "The interval is Agresti and Coull's, the normal approximation with z²/2 events and z²/2 non-events added (about two of each at 95%); the p-value is the level at which the interval reaches the hypothesized value.",
        "El intervalo es el de Agresti y Coull, la aproximación normal con z²/2 eventos y z²/2 no eventos añadidos (unos dos de cada uno al 95%); el valor p es el nivel en que el intervalo alcanza el valor hipotético.";
    testEventIs: "The event is {event}; every other value is a non-event.", "El evento es {event}; cualquier otro valor es un no evento.";
    testNormalMethod: "The interval and the test use the normal approximation to the binomial.",
        "El intervalo y la prueba usan la aproximación normal a la binomial.";
    testNormalSmall: "The normal approximation may be poor: it is usually trusted when both the events and the non-events are at least 5 in each sample.",
        "La aproximación normal puede ser mala: se suele confiar en ella cuando tanto los eventos como los no eventos son al menos 5 en cada muestra.";
    testPooledProportion: "The Z test uses the pooled estimate of the proportion, since H₀ says both proportions are equal.",
        "La prueba Z usa la estimación combinada de la proporción, ya que H₀ dice que ambas proporciones son iguales.";
    testFisherNote: "Fisher's exact test takes the total number of events as given and needs no approximation.",
        "La prueba exacta de Fisher toma como dado el número total de eventos y no necesita aproximación.";
    testSeparateProportions: "The Z test uses each sample's own proportion in the standard error.",
        "La prueba Z usa la proporción de cada muestra en el error estándar.";
    glossaryTestSampleP: "the share of trials that are events: Events/Trials.",
        "la parte de los ensayos que son eventos: Eventos/Ensayos.";

    // Poisson rates.
    testTotal: "Total occurrences", "Ocurrencias totales";
    testLength: "Sample length", "Longitud de la muestra";
    testRate: "Rate of occurrence", "Tasa de ocurrencia";
    testMeanOccurrences: "Mean occurrences", "Ocurrencias medias";
    testRateSymbol: "λ", "λ";
    testRatesSymbol: "λ₁ − λ₂", "λ₁ − λ₂";
    testRateExactMethod: "The interval and the test are exact, from the Poisson distribution.",
        "El intervalo y la prueba son exactos, de la distribución de Poisson.";
    testRateNormalMethod: "The interval and the test use the normal approximation to the Poisson distribution.",
        "El intervalo y la prueba usan la aproximación normal a la distribución de Poisson.";
    testPerLength: "Rates are per unit of length; each count covers a length of {length}.",
        "Las tasas son por unidad de longitud; cada conteo cubre una longitud de {length}.";
    testPooledRate: "The Z test uses the pooled rate, since H₀ says both rates are equal.",
        "La prueba Z usa la tasa combinada, ya que H₀ dice que ambas tasas son iguales.";
    testSeparateRates: "The Z test uses each sample's own rate in the standard error.",
        "La prueba Z usa la tasa de cada muestra en el error estándar.";
    testRateExactTwo: "The exact test compares the first sample's occurrences with the binomial distribution their total would follow if the rates were as H₀ says.",
        "La prueba exacta compara las ocurrencias de la primera muestra con la distribución binomial que seguiría su total si las tasas fueran como dice H₀.";
    glossaryTestRate: "the occurrences per unit of length (time, area, items): Total occurrences/Sample length.",
        "las ocurrencias por unidad de longitud (tiempo, área, piezas): Ocurrencias totales/Longitud de la muestra.";

    // Variances.
    testStDev: "StDev", "Desv.Est.";
    testVariance: "Variance", "Varianza";
    testSigmaSymbol: "σ", "σ";
    testVarianceSymbol: "σ²", "σ²";
    testSigmaRatioSymbol: "σ₁/σ₂", "σ₁/σ₂";
    testVarianceRatioSymbol: "σ₁²/σ₂²", "σ₁²/σ₂²";
    testChiSquareMethod: "Chi-square", "Chi-cuadrada";
    testBonett: "Bonett", "Bonett";
    testFTest: "F", "F";
    testLevene: "Levene", "Levene";
    testChiSquareNote: "The chi-square method assumes the data come from a normal distribution; it is sensitive to departures from it.",
        "El método de chi-cuadrada supone que los datos vienen de una distribución normal; es sensible a las desviaciones de ella.";
    testBonettNote: "Bonett's method does not assume a normal distribution, only one whose shape is not extreme.",
        "El método de Bonett no supone una distribución normal, solo una cuya forma no sea extrema.";
    testFNote: "The F test assumes both samples come from normal distributions; it is sensitive to departures from them.",
        "La prueba F supone que ambas muestras vienen de distribuciones normales; es sensible a las desviaciones de ellas.";
    testLeveneNote: "Levene's test compares the samples' spread around their medians, and does not assume normal distributions.",
        "La prueba de Levene compara la dispersión de las muestras alrededor de sus medianas, y no supone distribuciones normales.";
    glossaryTestVariance: "the square of the standard deviation.", "el cuadrado de la desviación estándar.";

    // Correlation and covariance.
    testText: "{text}", "{text}";
    testPairwisePearson: "Pairwise Pearson correlations", "Correlaciones de Pearson por pares";
    testPairwiseSpearman: "Pairwise Spearman correlations", "Correlaciones de Spearman por pares";
    testCorrelation: "Correlation", "Correlación";
    testPairName: "{first} and {second}", "{first} y {second}";
    testCorrelationValue: "{name}: the correlation is {r}.", "{name}: la correlación es {r}.";
    testNoCorrelation: "{name}: the data give no correlation, since a column has fewer than two values in common with the other or no spread.",
        "{name}: los datos no dan una correlación, ya que una columna tiene menos de dos valores en común con la otra o no tiene dispersión.";
    testPearsonNote: "Pearson's correlation measures how closely the points follow a straight line, from −1 to 1. It does not show that one variable causes the other, and a curve or an outlier can hide or create it: look at a scatterplot too.",
        "La correlación de Pearson mide qué tan cerca siguen los puntos una línea recta, de −1 a 1. No demuestra que una variable cause la otra, y una curva o un valor atípico pueden ocultarla o crearla: vea también una gráfica de dispersión.";
    testSpearmanNote: "Spearman's correlation is Pearson's on the ranks of the values: it measures how closely one variable rises or falls with the other, along a straight line or not, from −1 to 1, and resists outliers. It does not show that one causes the other.",
        "La correlación de Spearman es la de Pearson sobre los rangos de los valores: mide qué tan de cerca sube o baja una variable con la otra, en línea recta o no, de −1 a 1, y resiste los valores atípicos. No demuestra que una cause la otra.";
    testFisherZ: "Each pair uses the rows where both columns have a value. The intervals use Fisher's z transformation, which assumes the pairs come from a bivariate normal distribution; the p-value tests ρ = 0 with Student's t.",
        "Cada par usa las filas donde ambas columnas tienen un valor. Los intervalos usan la transformación z de Fisher, que supone que los pares vienen de una distribución normal bivariada; el valor p prueba ρ = 0 con la t de Student.";
    testFisherZSpearman: "Each pair uses the rows where both columns have a value; tied values share their average rank. The intervals use Fisher's z transformation with Bonett and Wright's standard error for Spearman's correlation; the p-value tests ρ = 0 with Student's t.",
        "Cada par usa las filas donde ambas columnas tienen un valor; los valores empatados comparten su rango promedio. Los intervalos usan la transformación z de Fisher con el error estándar de Bonett y Wright para la correlación de Spearman; el valor p prueba ρ = 0 con la t de Student.";
    testCovariances: "Covariances", "Covarianzas";
    testCovariance: "Covariance", "Covarianza";
    testCovarianceNote: "Each cell is the covariance of its row's and its column's variables over the rows where both have a value, Σ(x − x̄)(y − ȳ)/(n − 1); the diagonal holds each variable's variance. A covariance carries the units of both variables, so its size alone says little: a correlation puts the same relationship on a scale from −1 to 1.",
        "Cada celda es la covarianza de las variables de su fila y su columna en las filas donde ambas tienen un valor, Σ(x − x̄)(y − ȳ)/(n − 1); la diagonal tiene la varianza de cada variable. Una covarianza lleva las unidades de ambas variables, así que su tamaño solo dice poco: una correlación pone la misma relación en una escala de −1 a 1.";
    glossaryTestCorrelation: "a number from −1 to 1 for how closely two variables move together: near 1, one rises with the other; near −1, one falls as the other rises; near 0, they show no such relationship.",
        "un número de −1 a 1 que dice qué tan juntas se mueven dos variables: cerca de 1, una sube con la otra; cerca de −1, una baja cuando la otra sube; cerca de 0, no muestran esa relación.";
    glossaryTestCovariance: "how two variables vary together, in the product of their units: positive when they tend to rise together, negative when one tends to fall as the other rises.",
        "cómo varían juntas dos variables, en el producto de sus unidades: positiva cuando tienden a subir juntas, negativa cuando una tiende a bajar cuando la otra sube.";

    // Outlier test.
    testGrubbsTable: "Grubbs' test", "Prueba de Grubbs";
    testOutliers: "Outliers", "Valores atípicos";
    testRow: "Row", "Fila";
    testOutlier: "Outlier", "Valor atípico";
    testG: "G", "G";
    testSideEither: "the smallest or the largest value", "el valor menor o el mayor";
    testSideSmallest: "the smallest value", "el valor menor";
    testSideLargest: "the largest value", "el valor mayor";
    testSmallestWord: "smallest", "menor";
    testLargestWord: "largest", "mayor";
    testOutlierHypotheses: "Null hypothesis H₀: all the values come from the same normal distribution; alternative hypothesis H₁: {side} is an outlier.",
        "Hipótesis nula H₀: todos los valores vienen de la misma distribución normal; hipótesis alternativa H₁: {side} es un valor atípico.";
    testOutlierFound: "{name}: the p-value, {p}, is below α = {alpha}, so the data give evidence that {value}, the {side} value (row {row}), is an outlier. Look for its cause before setting it aside.",
        "{name}: el valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que {value}, el valor {side} (fila {row}), es un valor atípico. Busca su causa antes de dejarlo fuera.";
    testOutlierNotFound: "{name}: the p-value, {p}, is not below α = {alpha}, so the data do not show {value}, the {side} value (row {row}), to be an outlier.",
        "{name}: el valor p, {p}, no es menor que α = {alpha}, así que los datos no muestran que {value}, el valor {side} (fila {row}), sea un valor atípico.";
    testOutlierNoTest: "{name}: the test needs at least three values that are not all the same.",
        "{name}: la prueba necesita al menos tres valores que no sean todos iguales.";
    testGrubbsNote: "Grubbs' test assumes the values other than the one tested come from a normal distribution, and it tests one value at a time: an outlier can hide another, so look into the one found, then test again without it. Never drop a value only because a test flags it; find out why it differs.",
        "La prueba de Grubbs supone que los valores distintos del probado vienen de una distribución normal, y prueba un valor a la vez: un valor atípico puede ocultar otro, así que investiga el encontrado y prueba de nuevo sin él. Nunca quites un valor solo porque una prueba lo señala; averigua por qué es distinto.";
    glossaryTestG: "Grubbs' statistic: how many standard deviations the tested value is from the mean.",
        "el estadístico de Grubbs: a cuántas desviaciones estándar está de la media el valor probado.";
    testDixonTable: "Dixon's test", "Prueba de Dixon";
    testDixonRatio: "Ratio", "Cociente";
    testDixonNoTest: "{name}: Dixon's {ratio} needs at least {count} values, and its range must not be 0.",
        "{name}: el {ratio} de Dixon necesita al menos {count} valores, y su rango no debe ser 0.";
    testDixonNote: "Dixon's ratio {ratio} divides the gap between the tested value and its nearest neighbor (the one after it, for r₂₀ to r₂₂) by the range of the values, leaving out {left} at the other end so that a second outlier there cannot hide the first. The test assumes the values other than the one tested come from a normal distribution, and it suits small samples (r₁₀ up to about 7 values, r₁₁ 8 to 10, r₂₁ 11 to 13, r₂₂ 14 to 25). The p-value is the chance of a ratio this large from normal data, worked out exactly rather than read from a table, and doubled when either end is tested, which puts it a little above the exact chance for the larger of two ratios, on the safe side. Never drop a value only because a test flags it; find out why it differs.",
        "El cociente de Dixon {ratio} divide el hueco entre el valor probado y su vecino más cercano (el siguiente, para r₂₀ a r₂₂) entre el rango de los valores, dejando fuera {left} en el otro extremo para que un segundo valor atípico allí no oculte al primero. La prueba supone que los valores distintos del probado vienen de una distribución normal, y se presta para muestras pequeñas (r₁₀ hasta unos 7 valores, r₁₁ de 8 a 10, r₂₁ de 11 a 13, r₂₂ de 14 a 25). El valor p es la probabilidad de un cociente así de grande con datos normales, calculada exactamente en vez de leída de una tabla, y se duplica cuando se prueba cualquiera de los extremos, lo que lo deja un poco por encima de la probabilidad exacta para el mayor de dos cocientes, del lado seguro. Nunca quites un valor solo porque una prueba lo señala; averigua por qué es distinto.";
    testDixonNoneLeft: "no value", "ningún valor";
    testDixonOneLeft: "one value", "un valor";
    testDixonTwoLeft: "two values", "dos valores";
    glossaryTestDixonRatio: "Dixon's ratio: the gap between the tested value and its nearest neighbor (the one after it, for r₂₀ to r₂₂) as a share of the range of the values, from 0 to 1.",
        "el cociente de Dixon: el hueco entre el valor probado y su vecino más cercano (el siguiente, para r₂₀ a r₂₂) como fracción del rango de los valores, de 0 a 1.";

    // Goodness-of-fit test for Poisson.
    testPoissonCounts: "Observed and expected counts", "Conteos observados y esperados";
    testCategory: "Category", "Categoría";
    testAtMostK: "≤ {k}", "≤ {k}";
    testAtLeastK: "≥ {k}", "≥ {k}";
    testRangeK: "{low} to {high}", "{low} a {high}";
    testPoissonProbability: "Poisson probability", "Probabilidad de Poisson";
    testObserved: "Observed", "Observados";
    testExpected: "Expected", "Esperados";
    testContribution: "Contribution to chi-square", "Contribución a chi-cuadrada";
    testChiSquareTest: "Chi-square test", "Prueba de chi-cuadrada";
    testPoissonMean: "The Poisson mean is {lambda}, the mean of the data.", "La media de Poisson es {lambda}, la media de los datos.";
    testPoissonHistorical: "The Poisson mean is {lambda}, the historical value given; the data's own mean is {mean}.",
        "La media de Poisson es {lambda}, el valor histórico dado; la media de los propios datos es {mean}.";
    testPoissonGrouping: "The counts are grouped into categories that each expect about 2 or more, as the chi-square approximation needs: the first holds every count up to its value, the last every count from its value on.",
        "Los conteos se agrupan en categorías que esperan cada una unos 2 o más, como necesita la aproximación de chi-cuadrada: la primera contiene todos los conteos hasta su valor, la última todos desde su valor en adelante.";
    testPoissonHypotheses: "Null hypothesis H₀: the data follow a Poisson distribution; alternative hypothesis H₁: they do not.",
        "Hipótesis nula H₀: los datos siguen una distribución de Poisson; hipótesis alternativa H₁: no la siguen.";
    testPoissonEvidence: "The p-value, {p}, is below α = {alpha}, so the data give evidence that they do not follow a Poisson distribution with this mean.",
        "El valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que no siguen una distribución de Poisson con esta media.";
    testPoissonNoEvidence: "The p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level against a Poisson distribution with this mean. That does not show they follow one: a small sample can miss a difference.",
        "El valor p, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel en contra de una distribución de Poisson con esta media. Eso no demuestra que la sigan: una muestra pequeña puede no detectar una diferencia.";
    testPoissonNoTest: "There are too few categories for a test: the counts need more spread or more data.",
        "Hay muy pocas categorías para una prueba: los conteos necesitan más dispersión o más datos.";
    testPoissonImpossible: "A category has counts where this Poisson distribution expects none (its probability is below the smallest number the computer holds), so the chi-square statistic is infinite: the counts cannot come from a Poisson distribution with this mean.",
        "Una categoría tiene conteos donde esta distribución de Poisson no espera ninguno (su probabilidad es menor que el número más pequeño que la computadora guarda), así que el estadístico de chi-cuadrada es infinito: los conteos no pueden venir de una distribución de Poisson con esta media.";
    testPoissonSmall: "{k} of the {n} categories expect fewer than 5 counts; the chi-square test may not be valid when more than 20% of them do.",
        "{k} de las {n} categorías esperan menos de 5 conteos; la prueba de chi-cuadrada puede no ser válida cuando más del 20% de ellas lo hacen.";
    glossaryTestExpected: "N times the category's Poisson probability: the counts the category would hold, on average, if the data followed the Poisson distribution.",
        "N por la probabilidad de Poisson de la categoría: los conteos que la categoría tendría, en promedio, si los datos siguieran la distribución de Poisson.";
    glossaryTestContribution: "(Observed − Expected)²/Expected: how much the category adds to the chi-square statistic, so the largest show where the data and the distribution differ most.",
        "(Observados − Esperados)²/Esperados: cuánto añade la categoría al estadístico de chi-cuadrada, así que las mayores muestran dónde difieren más los datos y la distribución.";
    // One-way ANOVA.
    anovaTableCaption: "Analysis of variance", "Análisis de varianza";
    anovaSource: "Source", "Fuente";
    anovaFactor: "Factor", "Factor";
    anovaError: "Error", "Error";
    anovaTotal: "Total", "Total";
    anovaSS: "Adj SS", "SC ajust.";
    anovaMS: "Adj MS", "MC ajust.";
    anovaModelSummary: "Model summary", "Resumen del modelo";
    anovaS: "S", "S";
    anovaR2: "R-sq (%)", "R-cuad. (%)";
    anovaR2Adj: "R-sq(adj) (%)", "R-cuad.(ajust.) (%)";
    anovaR2Pred: "R-sq(pred) (%)", "R-cuad.(pred.) (%)";
    anovaWelchCaption: "Welch's test", "Prueba de Welch";
    anovaMeans: "Means", "Medias";
    anovaLevel: "Level", "Nivel";
    anovaCiHead: "{level} CI", "IC de {level}";
    anovaHypotheses: "Null hypothesis H₀: all the means are equal; alternative hypothesis H₁: at least one mean differs. Significance level α = {alpha}.",
        "Hipótesis nula H₀: todas las medias son iguales; hipótesis alternativa H₁: al menos una media es diferente. Nivel de significancia α = {alpha}.";
    anovaPooledNote: "The variances are assumed equal: the intervals of the means use the pooled standard deviation, S = {s}.",
        "Se suponen varianzas iguales: los intervalos de las medias usan la desviación estándar combinada, S = {s}.";
    anovaWelchNote: "The variances are not assumed equal: Welch's test replaces the F test, and each mean's interval uses its own level's standard deviation.",
        "No se suponen varianzas iguales: la prueba de Welch reemplaza a la prueba F, y el intervalo de cada media usa la desviación estándar de su propio nivel.";
    anovaEvidence: "The p-value, {p}, is below α = {alpha}, so the data give evidence that at least one mean differs from the others.",
        "El valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que al menos una media difiere de las demás.";
    anovaNoEvidence: "The p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level that the means differ. That does not show they are equal: a small sample can miss a difference.",
        "El valor p, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que las medias difieran. Eso no demuestra que sean iguales: una muestra pequeña puede no detectar una diferencia.";
    anovaNoTest: "There is no test: the levels need more values, or some spread within them.",
        "No hay prueba: los niveles necesitan más valores, o alguna dispersión dentro de ellos.";
    anovaTukey: "Tukey", "Tukey";
    anovaFisher: "Fisher", "Fisher";
    anovaGamesHowell: "Games-Howell", "Games-Howell";
    anovaGroupingCaption: "Grouping information using the {method} method and {level} confidence", "Información de agrupación con el método de {method} y {level} de confianza";
    anovaGrouping: "Grouping", "Agrupación";
    anovaPairs: "Difference of levels", "Diferencia de niveles";
    anovaPairName: "{first} − {second}", "{first} − {second}";
    anovaDifference: "Difference of means", "Diferencia de medias";
    anovaSeDifference: "SE of difference", "EE de la diferencia";
    anovaTValue: "T-Value", "Valor T";
    anovaAdjustedP: "Adjusted P-Value", "Valor p ajustado";
    anovaSimultaneousCaption: "{method} simultaneous tests for differences of means", "Pruebas simultáneas de {method} para diferencias de medias";
    anovaFisherCaption: "{method} individual tests for differences of means", "Pruebas individuales de {method} para diferencias de medias";
    anovaTukeyNote: "Tukey's intervals hold all together with {level} confidence; each alone has {individual}.",
        "Los intervalos de Tukey se cumplen todos juntos con {level} de confianza; cada uno por separado tiene {individual}.";
    anovaFisherNote: "Fisher's intervals and p-values are each at α = {alpha}, one pair at a time; all together they hold with only {simultaneous} confidence.",
        "Los intervalos y valores p de Fisher son cada uno con α = {alpha}, un par a la vez; todos juntos se cumplen solo con {simultaneous} de confianza.";
    anovaGamesHowellNote: "The Games-Howell intervals hold all together with about {level} confidence, without assuming equal variances.",
        "Los intervalos de Games-Howell se cumplen todos juntos con alrededor de {level} de confianza, sin suponer varianzas iguales.";
    anovaNoComparison: "The {method} comparisons need at least two levels with a spread to compare.",
        "Las comparaciones de {method} necesitan al menos dos niveles con dispersión para comparar.";
    anovaNoPairsDiffer: "By the {method} method, no pair of means differs at α = {alpha}.",
        "Según el método de {method}, ningún par de medias difiere con α = {alpha}.";
    anovaPairsDiffer: "By the {method} method, {count} of the {pairs} pairs of means differ at α = {alpha}: their intervals leave out 0.",
        "Según el método de {method}, {count} de los {pairs} pares de medias difieren con α = {alpha}: sus intervalos no incluyen el 0.";
    anovaGroupingNote: "Means that do not share a letter differ significantly.",
        "Las medias que no comparten una letra son significativamente diferentes.";
    anovaDunnett: "Dunnett", "Dunnett";
    anovaDunnettCaption: "Dunnett comparisons with the control, {control}", "Comparaciones de Dunnett con el control, {control}";
    anovaLowerBoundHead: "{level} lower bound", "Límite inferior de {level}";
    anovaUpperBoundHead: "{level} upper bound", "Límite superior de {level}";
    anovaDunnettNote: "Dunnett's intervals hold all together with {level} confidence, on the critical value {d}; each alone has {individual}.",
        "Los intervalos de Dunnett se cumplen todos juntos con {level} de confianza, con el valor crítico {d}; cada uno por separado tiene {individual}.";
    anovaDunnettBoundNote: "Dunnett's one-sided bounds hold all together with {level} confidence, on the critical value {d}; each alone has {individual}.",
        "Los límites unilaterales de Dunnett se cumplen todos juntos con {level} de confianza, con el valor crítico {d}; cada uno por separado tiene {individual}.";
    anovaDunnettDiffer: "By Dunnett's method, these levels differ from {control} at α = {alpha}: {names}.",
        "Según el método de Dunnett, estos niveles difieren de {control} con α = {alpha}: {names}.";
    anovaDunnettNoneDiffer: "By Dunnett's method, no level is shown to differ from {control} at α = {alpha}.",
        "Según el método de Dunnett, no se muestra que algún nivel difiera de {control} con α = {alpha}.";
    anovaDunnettAbove: "By Dunnett's method, these levels have a mean above that of {control} at α = {alpha}: {names}.",
        "Según el método de Dunnett, estos niveles tienen una media mayor que la de {control} con α = {alpha}: {names}.";
    anovaDunnettNoneAbove: "By Dunnett's method, no level's mean is shown to be above that of {control} at α = {alpha}.",
        "Según el método de Dunnett, no se muestra que la media de algún nivel sea mayor que la de {control} con α = {alpha}.";
    anovaDunnettBelow: "By Dunnett's method, these levels have a mean below that of {control} at α = {alpha}: {names}.",
        "Según el método de Dunnett, estos niveles tienen una media menor que la de {control} con α = {alpha}: {names}.";
    anovaDunnettNoneBelow: "By Dunnett's method, no level's mean is shown to be below that of {control} at α = {alpha}.",
        "Según el método de Dunnett, no se muestra que la media de algún nivel sea menor que la de {control} con α = {alpha}.";
    anovaHsu: "Hsu", "Hsu";
    anovaHsuCaptionLargest: "Hsu comparisons with the best, the largest mean", "Comparaciones de Hsu con el mejor, la media más grande";
    anovaHsuCaptionSmallest: "Hsu comparisons with the best, the smallest mean", "Comparaciones de Hsu con el mejor, la media más pequeña";
    anovaHsuLargest: "Mean − largest of the others", "Media − la mayor de las demás";
    anovaHsuSmallest: "Mean − smallest of the others", "Media − la menor de las demás";
    anovaHsuCritical: "Critical value", "Valor crítico";
    anovaHsuNoteOne: "Hsu's intervals hold all together with {level} confidence, on the critical value {d}. They stop at 0: one that ends there on the side of the best shows that the level is not the best.",
        "Los intervalos de Hsu se cumplen todos juntos con {level} de confianza, con el valor crítico {d}. Se detienen en 0: el que termina ahí del lado del mejor muestra que ese nivel no es el mejor.";
    anovaHsuNote: "Hsu's intervals hold all together with {level} confidence, each level on its own critical value, since their sizes differ. They stop at 0: one that ends there on the side of the best shows that the level is not the best.",
        "Los intervalos de Hsu se cumplen todos juntos con {level} de confianza, cada nivel con su propio valor crítico, porque sus tamaños son distintos. Se detienen en 0: el que termina ahí del lado del mejor muestra que ese nivel no es el mejor.";
    anovaHsuMayLargest: "The largest mean may be that of any of these levels: {names}.", "La media más grande puede ser la de cualquiera de estos niveles: {names}.";
    anovaHsuMaySmallest: "The smallest mean may be that of any of these levels: {names}.", "La media más pequeña puede ser la de cualquiera de estos niveles: {names}.";
    anovaHsuOnlyLargest: "{names} is shown to have the largest mean: every other level is shown not to be the best.",
        "Se muestra que {names} tiene la media más grande: se muestra que ningún otro nivel es el mejor.";
    anovaHsuOnlySmallest: "{names} is shown to have the smallest mean: every other level is shown not to be the best.",
        "Se muestra que {names} tiene la media más pequeña: se muestra que ningún otro nivel es el mejor.";
    glossaryAnovaDunnett: "comparisons of every level with one control level, such as the current supplier, with one confidence for all of them together: narrower than comparing every pair, since fewer comparisons are made.",
        "comparaciones de cada nivel con un nivel de control, como el proveedor actual, con una sola confianza para todas juntas: más estrechas que comparar todos los pares, porque se hacen menos comparaciones.";
    glossaryAnovaHsu: "comparisons of each level with the best of the others (multiple comparisons with the best, MCB), which show the levels that may be the best and rule out the rest.",
        "comparaciones de cada nivel con el mejor de los demás (comparaciones múltiples con el mejor, MCB), que muestran los niveles que pueden ser el mejor y descartan el resto.";
    glossaryAnovaSS: "the sum of squared deviations: between the level means and the overall mean for the factor, within the levels for the error, and about the overall mean for the total, which is their sum.",
        "la suma de las desviaciones al cuadrado: entre las medias de los niveles y la media general para el factor, dentro de los niveles para el error, y respecto a la media general para el total, que es su suma.";
    glossaryAnovaF: "the factor's mean square over the error's: near 1 when the means are equal, larger the more they differ compared with the spread within the levels.",
        "el cuadrado medio del factor entre el del error: cerca de 1 cuando las medias son iguales, mayor cuanto más difieren comparadas con la dispersión dentro de los niveles.";
    glossaryAnovaS: "the pooled standard deviation, the square root of the error's mean square: the spread of the values about their own level's mean.",
        "la desviación estándar combinada, la raíz cuadrada del cuadrado medio del error: la dispersión de los valores respecto a la media de su propio nivel.";
    glossaryAnovaR2: "the share of the total variation the factor explains; adjusted for the number of levels, and predicted, as it would explain values left out one at a time.",
        "la proporción de la variación total que explica el factor; ajustada por el número de niveles, y predicha, como explicaría valores dejados fuera uno a la vez.";
    glossaryAnovaGrouping: "letters that sum up the comparisons: levels that share a letter do not differ significantly, and levels with no letter in common do.",
        "letras que resumen las comparaciones: los niveles que comparten una letra no difieren significativamente, y los que no tienen ninguna letra en común sí.";
    // Tables.
    tablesTallyCaption: "Tally of {name}", "Conteo de {name}";
    tablesCount: "Count", "Conteo";
    tablesPercent: "Percent", "Porcentaje";
    tablesCumulativeCount: "Cumulative count", "Conteo acumulado";
    tablesCumulativePercent: "Cumulative percent", "Porcentaje acumulado";
    tablesTallyRead: "{name}: {n} values in {k} levels; the most frequent, {level}, appears {count} times ({percent}%).",
        "{name}: {n} valores en {k} niveles; el más frecuente, {level}, aparece {count} veces ({percent}%).";
    tablesTallyEmpty: "{name} has no values to count.", "{name} no tiene valores que contar.";
    tablesMissing: "{name}: {k} rows have no value and are left out.", "{name}: {k} filas no tienen valor y quedan fuera.";
    tablesCountsCaption: "Counts", "Conteos";
    tablesRowsByColumns: "{rows} (rows) by {columns} (columns)", "{rows} (filas) por {columns} (columnas)";
    tablesAll: "All", "Todos";
    tablesRowPercents: "Percents of each row", "Porcentajes de cada fila";
    tablesColumnPercents: "Percents of each column", "Porcentajes de cada columna";
    tablesTotalPercents: "Percents of the total", "Porcentajes del total";
    tablesExpectedCaption: "Expected counts", "Conteos esperados";
    tablesContributionsCaption: "Contributions to chi-square", "Contribuciones a chi-cuadrada";
    tablesStandardizedCaption: "Standardized residuals", "Residuos estandarizados";
    tablesAdjustedCaption: "Adjusted residuals", "Residuos ajustados";
    tablesStandardized: "Standardized residual", "Residuo estandarizado";
    tablesAdjusted: "Adjusted residual", "Residuo ajustado";
    tablesChiSquareCaption: "Chi-square tests", "Pruebas de chi-cuadrada";
    tablesTest: "Test", "Prueba";
    tablesPearson: "Pearson", "Pearson";
    tablesLikelihood: "Likelihood ratio", "Razón de verosimilitud";
    tablesFisherCaption: "Fisher's exact test", "Prueba exacta de Fisher";
    tablesFisher: "Fisher's exact test", "Prueba exacta de Fisher";
    tablesHypotheses: "Null hypothesis H₀: {rows} and {columns} are independent; alternative hypothesis H₁: they are associated.",
        "Hipótesis nula H₀: {rows} y {columns} son independientes; hipótesis alternativa H₁: están asociadas.";
    tablesEvidence: "The Pearson chi-square test's p-value, {p}, is below α = {alpha}, so the data give evidence that {rows} and {columns} are associated: the share of each column's level changes from one row's level to another.",
        "El valor p de la prueba de chi-cuadrada de Pearson, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que {rows} y {columns} están asociadas: la proporción de cada nivel de las columnas cambia de un nivel de las filas a otro.";
    tablesNoEvidence: "The Pearson chi-square test's p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level that {rows} and {columns} are associated. That does not show they are independent: a small sample can miss an association.",
        "El valor p de la prueba de chi-cuadrada de Pearson, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que {rows} y {columns} estén asociadas. Eso no demuestra que sean independientes: una muestra pequeña puede no detectar una asociación.";
    tablesNoTest: "There is no chi-square test: the table needs at least two rows and two columns with counts.",
        "No hay prueba de chi-cuadrada: la tabla necesita al menos dos filas y dos columnas con conteos.";
    tablesFisherNote: "Fisher's exact test, for a 2 × 2 table, does not rely on large counts: given the table's totals, its two-sided p-value is {p}.",
        "La prueba exacta de Fisher, para una tabla de 2 × 2, no depende de conteos grandes: dados los totales de la tabla, su valor p bilateral es {p}.";
    tablesSmall: "{k} of the {n} cells expect fewer than 5 counts; the chi-square tests may not be valid when more than 20% of them do.",
        "{k} de las {n} celdas esperan menos de 5 conteos; las pruebas de chi-cuadrada pueden no ser válidas cuando más del 20% de ellas lo hacen.";
    tablesBelowOne: "The smallest expected count is {least}, below 1, so the chi-square approximation is poor; combine levels, gather more data or, for a 2 × 2 table, use Fisher's exact test.",
        "El menor conteo esperado es {least}, menor que 1, así que la aproximación de chi-cuadrada es pobre; combina niveles, reúne más datos o, para una tabla de 2 × 2, usa la prueba exacta de Fisher.";
    tablesMissingRows: "{k} rows have a missing value and are left out.", "{k} filas tienen un valor faltante y quedan fuera.";
    tablesDropped: "Levels with no counts are left out of the table.", "Los niveles sin conteos quedan fuera de la tabla.";
    tablesRowK: "Row {k}", "Fila {k}";
    tablesTestProportion: "Test proportion", "Proporción de prueba";
    tablesFitEqual: "The test proportions are equal: each of the {k} categories is expected to hold the same share of the counts.",
        "Las proporciones de prueba son iguales: se espera que cada una de las {k} categorías tenga la misma parte de los conteos.";
    tablesFitSpecific: "The test proportions are the ones given, divided by their total so that the expected counts add up to N.",
        "Las proporciones de prueba son las dadas, divididas entre su total para que los conteos esperados sumen N.";
    tablesFitHistorical: "The test proportions are the historical counts given, each divided by their total.",
        "Las proporciones de prueba son los conteos históricos dados, cada uno dividido entre su total.";
    tablesFitHypotheses: "Null hypothesis H₀: the categories occur in the test proportions; alternative hypothesis H₁: they do not.",
        "Hipótesis nula H₀: las categorías ocurren en las proporciones de prueba; hipótesis alternativa H₁: no ocurren así.";
    tablesFitEvidence: "The p-value, {p}, is below α = {alpha}, so the data give evidence that the categories do not occur in the test proportions.",
        "El valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que las categorías no ocurren en las proporciones de prueba.";
    tablesFitNoEvidence: "The p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level against the test proportions. That does not show they are right: a small sample can miss a difference.",
        "El valor p, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel en contra de las proporciones de prueba. Eso no demuestra que sean correctas: una muestra pequeña puede no detectar una diferencia.";
    tablesFitNoTest: "There is no test with a single category.", "No hay prueba con una sola categoría.";
    glossaryTablesCount: "how many rows hold the level.", "cuántas filas tienen el nivel.";
    glossaryTablesPercent: "the count as a percent of N, the rows with a value; the cumulative ones add the levels before it.",
        "el conteo como porcentaje de N, las filas con valor; los acumulados suman los niveles anteriores.";
    glossaryTablesAll: "the totals of each row and column, and N, the total of the table.",
        "los totales de cada fila y columna, y N, el total de la tabla.";
    glossaryTablesExpected: "the row's total times the column's total over N: the count the cell would hold, on average, if the two variables were independent.",
        "el total de la fila por el total de la columna entre N: el conteo que la celda tendría, en promedio, si las dos variables fueran independientes.";
    glossaryTablesContribution: "(Observed − Expected)²/Expected: how much the cell adds to Pearson's chi-square, so the largest show where the table departs most from independence.",
        "(Observados − Esperados)²/Esperados: cuánto añade la celda a la chi-cuadrada de Pearson, así que las mayores muestran dónde se aleja más la tabla de la independencia.";
    glossaryTablesStandardized: "(Observed − Expected)/√Expected, whose square is the cell's contribution.",
        "(Observados − Esperados)/√Esperados, cuyo cuadrado es la contribución de la celda.";
    glossaryTablesAdjusted: "the standardized residual over √((1 − row total/N)(1 − column total/N)): close to a standard normal value when the variables are independent, so cells beyond ±2 stand out.",
        "el residuo estandarizado entre √((1 − total de la fila/N)(1 − total de la columna/N)): cercano a un valor normal estándar cuando las variables son independientes, así que las celdas más allá de ±2 destacan.";
    glossaryTablesLikelihood: "2·Σ Observed·ln(Observed/Expected): a second chi-square statistic of the same hypothesis, close to Pearson's when the counts are large.",
        "2·Σ Observados·ln(Observados/Esperados): un segundo estadístico de chi-cuadrada de la misma hipótesis, cercano al de Pearson cuando los conteos son grandes.";
    glossaryTablesFisher: "a test of a 2 × 2 table from the hypergeometric distribution of its first cell given its totals, exact at any size; its p-value adds the tables no more likely than the one observed.",
        "una prueba de una tabla de 2 × 2 a partir de la distribución hipergeométrica de su primera celda dados sus totales, exacta a cualquier tamaño; su valor p suma las tablas no más probables que la observada.";
    glossaryTablesTestProportion: "the share of the counts the category should hold under the null hypothesis.",
        "la parte de los conteos que la categoría debería tener según la hipótesis nula.";
    glossaryTablesFitExpected: "N times the category's test proportion: the count it would hold, on average, if the null hypothesis were true.",
        "N por la proporción de prueba de la categoría: el conteo que tendría, en promedio, si la hipótesis nula fuera cierta.";
    // The nonparametric tests.
    npMissing: "N*", "N*";
    npEstimation: "Estimation", "Estimación";
    npCiHead: "CI for {symbol}", "IC para {symbol}";
    npSignCiCaption: "Sign confidence intervals for the median at {level}", "Intervalos de confianza de signo para la mediana a {level}";
    npAchieved: "Achieved confidence (%)", "Confianza lograda (%)";
    npPosition: "Position", "Posición";
    npLowerAchieved: "Lower achieved", "Lograda inferior";
    npInterpolation: "Interpolation", "Interpolación";
    npUpperAchieved: "Upper achieved", "Lograda superior";
    npEstimatedMedian: "Estimated median", "Mediana estimada";
    npEstimate: "Estimate", "Estimación";
    npBelow: "Below η₀", "Debajo de η₀";
    npEqual: "Equal to η₀", "Igual a η₀";
    npAbove: "Above η₀", "Arriba de η₀";
    npExactP: "Exact P-Value", "Valor p exacto";
    npNormalP: "Normal approx. P-Value", "Valor p aprox. normal";
    npNTest: "N for test", "N para la prueba";
    npWilcoxonStatistic: "Wilcoxon statistic", "Estadístico de Wilcoxon";
    npExact: "Exact", "Exacta";
    npNormalApprox: "Normal approximation", "Aproximación normal";
    npAdjustedTies: "Adjusted for ties", "Ajustada por empates";
    npNotAdjusted: "Not adjusted for ties", "No ajustada por empates";
    npWStatistic: "W", "W";
    npMeanRank: "Mean rank", "Rango medio";
    npHValue: "H-Value", "Valor H";
    npSValue: "S-Value", "Valor S";
    npRankSum: "Sum of ranks", "Suma de rangos";
    npAtOrBelow: "N ≤ overall median", "N ≤ mediana global";
    npAboveOverall: "N > overall median", "N > mediana global";
    npIqr: "Q3 − Q1", "Q3 − Q1";
    npMoodCi: "95% CI for the median", "IC de 95% para la mediana";
    npMoodCaption: "Medians by level; overall median {overall}", "Medianas por nivel; mediana global {overall}";
    npFriedmanCaption: "Medians by treatment; grand median {grand}", "Medianas por tratamiento; mediana general {grand}";
    npK: "K", "K";
    npRuns: "Runs", "Corridas";
    npExpectedRuns: "Expected runs", "Corridas esperadas";
    npAboveK: "Above K", "Arriba de K";
    npAtOrBelowK: "At or below K", "En K o debajo";
    npWalshInterval: "{name}: the interval of the Walsh averages holds the median with {confidence}% confidence, from {lower} to {upper}.",
        "{name}: el intervalo de los promedios de Walsh contiene la mediana con {confidence}% de confianza, de {lower} a {upper}.";
    npWilcoxonLarge: "{name}: with more than 400 values other than η₀, the p-value is the normal approximation's.",
        "{name}: con más de 400 valores distintos de η₀, el valor p es el de la aproximación normal.";
    npSignNote: "The sign test counts the values above and below η₀, leaving out those equal to it; its exact p-value is the binomial distribution's tail, and needs no assumption about the shape of the data. The interpolated interval reaches the confidence level asked for; the exact ones on either side of it are what the order statistics alone achieve.",
        "La prueba de signo cuenta los valores arriba y debajo de η₀, dejando fuera los iguales a él; su valor p exacto es la cola de la distribución binomial y no supone nada sobre la forma de los datos. El intervalo interpolado alcanza el nivel de confianza pedido; los exactos a cada lado son los que logran solo los estadísticos de orden.";
    npSignIntervalNote: "The interpolated interval reaches the confidence level asked for; the exact ones on either side of it are what the order statistics alone achieve. Give a hypothesized median to test it.",
        "El intervalo interpolado alcanza el nivel de confianza pedido; los exactos a cada lado son los que logran solo los estadísticos de orden. Da una mediana hipotética para probarla.";
    npWilcoxonNote: "The Wilcoxon test ranks the distances of the values from η₀ and sums the ranks of those above it; it assumes the data are symmetric about their median. Its exact p-value counts every way the ranks' signs could fall, ties included; the normal approximation is the large-sample one with a continuity correction.",
        "La prueba de Wilcoxon ordena por rango las distancias de los valores a η₀ y suma los rangos de los que están arriba; supone que los datos son simétricos alrededor de su mediana. Su valor p exacto cuenta todas las maneras en que pueden caer los signos de los rangos, con empates; la aproximación normal es la de muestras grandes con corrección por continuidad.";
    npWilcoxonIntervalNote: "The estimate is the median of the Walsh averages, the averages of every pair of values; the interval is two of them, chosen for the confidence they achieve. Give a hypothesized median to test it.",
        "La estimación es la mediana de los promedios de Walsh, los promedios de cada par de valores; el intervalo son dos de ellos, elegidos por la confianza que logran. Da una mediana hipotética para probarla.";
    npDifferenceInterval: "The difference of the medians is estimated at {estimate}; with {confidence}% confidence it is between {lower} and {upper}.",
        "La diferencia de las medianas se estima en {estimate}; con {confidence}% de confianza está entre {lower} y {upper}.";
    npMannWhitneyNote: "The Mann-Whitney test ranks both samples together and sums the first sample's ranks, W; it assumes the two distributions have the same shape. The exact p-value counts every way the ranks could split between the samples, ties included (up to 100 values in all); the normal approximations are the large-sample ones, the last with the variance adjusted for ties.",
        "La prueba de Mann-Whitney ordena por rango las dos muestras juntas y suma los rangos de la primera, W; supone que las dos distribuciones tienen la misma forma. El valor p exacto cuenta todas las maneras en que los rangos pueden repartirse entre las muestras, con empates (hasta 100 valores en total); las aproximaciones normales son las de muestras grandes, la última con la varianza ajustada por empates.";
    npMediansHypotheses: "Null hypothesis H₀: the medians of every level of {factor} are equal; alternative hypothesis H₁: at least one differs.",
        "Hipótesis nula H₀: las medianas de todos los niveles de {factor} son iguales; hipótesis alternativa H₁: al menos una es diferente.";
    npFriedmanHypotheses: "Null hypothesis H₀: every treatment of {factor} has the same effect, the blocks of {block} aside; alternative hypothesis H₁: at least one differs.",
        "Hipótesis nula H₀: todos los tratamientos de {factor} tienen el mismo efecto, aparte de los bloques de {block}; hipótesis alternativa H₁: al menos uno es diferente.";
    npMediansEvidence: "The p-value, {p}, is below α = {alpha}, so the data give evidence that at least one median differs from the others.",
        "El valor p, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que al menos una mediana difiere de las demás.";
    npMediansNoEvidence: "The p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level that the medians differ. That does not show they are equal: a small sample can miss a difference.",
        "El valor p, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que las medianas difieran. Eso no demuestra que sean iguales: una muestra pequeña puede no detectar una diferencia.";
    npKruskalNote: "The Kruskal-Wallis test ranks every value together and compares each level's mean rank with the overall one; it assumes the levels' distributions have the same shape. Its p-value is the chi-square approximation's, adjusted for ties when there are some; a Z-value beyond ±2 marks a level whose ranks stand out.",
        "La prueba de Kruskal-Wallis ordena por rango todos los valores juntos y compara el rango medio de cada nivel con el global; supone que las distribuciones de los niveles tienen la misma forma. Su valor p es el de la aproximación de chi-cuadrada, ajustado por empates cuando los hay; un valor Z más allá de ±2 señala un nivel cuyos rangos destacan.";
    npMoodNote: "Mood's median test counts each level's values at or below the overall median and above it, and tests those counts with a chi-square test. It is less powerful than Kruskal-Wallis on most data, but less moved by outliers.",
        "La prueba de la mediana de Mood cuenta los valores de cada nivel en la mediana global o debajo de ella y arriba de ella, y prueba esos conteos con una prueba de chi-cuadrada. Es menos potente que Kruskal-Wallis con la mayoría de los datos, pero le afectan menos los valores atípicos.";
    npFriedmanNote: "The Friedman test ranks the treatments within each block and compares their sums of ranks, so differences between blocks do not count. Its p-value is the chi-square approximation's, adjusted for ties when there are some. Each treatment's median is Doksum's estimate: the grand median plus the treatment's effect.",
        "La prueba de Friedman ordena por rango los tratamientos dentro de cada bloque y compara sus sumas de rangos, así que las diferencias entre bloques no cuentan. Su valor p es el de la aproximación de chi-cuadrada, ajustado por empates cuando los hay. La mediana de cada tratamiento es la estimación de Doksum: la mediana general más el efecto del tratamiento.";
    npFriedmanDropped: "{k} blocks lack a value for some treatment and are left out.", "{k} bloques no tienen valor para algún tratamiento y quedan fuera.";
    npRunsHypothesesMean: "Null hypothesis H₀: the order of the values above and at or below K, each column's mean, is random; alternative hypothesis H₁: it is not.",
        "Hipótesis nula H₀: el orden de los valores arriba de K, la media de cada columna, y en K o debajo es aleatorio; hipótesis alternativa H₁: no lo es.";
    npRunsHypothesesValue: "Null hypothesis H₀: the order of the values above and at or below K is random; alternative hypothesis H₁: it is not.",
        "Hipótesis nula H₀: el orden de los valores arriba de K y en K o debajo es aleatorio; hipótesis alternativa H₁: no lo es.";
    npRunsEvidence: "{name}: {runs} runs where {expected} are expected; the exact p-value, {p}, is below α = {alpha}, so the data give evidence that the order is not random.",
        "{name}: {runs} corridas donde se esperan {expected}; el valor p exacto, {p}, es menor que α = {alpha}, así que los datos dan evidencia de que el orden no es aleatorio.";
    npRunsNoEvidence: "{name}: {runs} runs where {expected} are expected; the exact p-value, {p}, is not below α = {alpha}, so the data do not give enough evidence at that level that the order is not random.",
        "{name}: {runs} corridas donde se esperan {expected}; el valor p exacto, {p}, no es menor que α = {alpha}, así que los datos no dan suficiente evidencia a ese nivel de que el orden no sea aleatorio.";
    npRunsNoTest: "{name}: every value is on one side of K, so there is no test.", "{name}: todos los valores están de un lado de K, así que no hay prueba.";
    npRunsNote: "A run is a stretch of values on the same side of K. Too few runs suggest clusters or a trend; too many, values that alternate. The exact p-value adds the probabilities of every number of runs at least as far from the expected one; the normal approximation is the large-sample one, without a continuity correction.",
        "Una corrida es un tramo de valores del mismo lado de K. Muy pocas corridas sugieren grupos o una tendencia; demasiadas, valores que se alternan. El valor p exacto suma las probabilidades de cada número de corridas al menos tan lejos del esperado; la aproximación normal es la de muestras grandes, sin corrección por continuidad.";
    glossaryNpAchieved: "the confidence an interval of two order statistics reaches exactly; ranks allow only certain levels, so it is the nearest one at or above the level asked for.",
        "la confianza que alcanza exactamente un intervalo de dos estadísticos de orden; los rangos solo permiten ciertos niveles, así que es el más cercano en el nivel pedido o arriba de él.";
    glossaryNpExactP: "the p-value from the statistic's exact distribution if H₀ were true, with no large-sample approximation.",
        "el valor p de la distribución exacta del estadístico si H₀ fuera cierta, sin aproximación de muestras grandes.";
    glossaryNpNormalP: "the p-value from the normal approximation to the statistic's distribution, as large samples allow.",
        "el valor p de la aproximación normal a la distribución del estadístico, como lo permiten las muestras grandes.";
    glossaryNpW: "the sum of the first sample's ranks among both samples together.", "la suma de los rangos de la primera muestra entre las dos muestras juntas.";
    glossaryNpAdjusted: "the statistic with its variance reduced for the tied values, which make it vary less.",
        "el estadístico con su varianza reducida por los valores empatados, que lo hacen variar menos.";
    glossaryNpMeanRank: "the average rank of the level's values among all the values; near (N + 1)/2 for every level when H₀ is true.",
        "el rango promedio de los valores del nivel entre todos los valores; cercano a (N + 1)/2 en cada nivel cuando H₀ es cierta.";
    glossaryNpZ: "how far the level's mean rank is from the overall one, in standard errors.", "a qué distancia está el rango medio del nivel del global, en errores estándar.";
    glossaryNpH: "12/(N(N + 1)) times the sum over the levels of nⱼ(mean rankⱼ − (N + 1)/2)², compared with a chi-square distribution.",
        "12/(N(N + 1)) por la suma sobre los niveles de nⱼ(rango medioⱼ − (N + 1)/2)², comparada con una distribución de chi-cuadrada.";
    glossaryNpAtOrBelow: "how many of the level's values are at or below the median of all the values.", "cuántos valores del nivel están en la mediana de todos los valores o debajo de ella.";
    glossaryNpIqr: "the interquartile range, the spread of the middle half of the level's values.", "el rango intercuartílico, la dispersión de la mitad central de los valores del nivel.";
    glossaryNpMoodCi: "the sign test's interval for the level's median, interpolated to 95% where the order statistics allow.",
        "el intervalo de la prueba de signo para la mediana del nivel, interpolado a 95% donde los estadísticos de orden lo permiten.";
    glossaryNpDoksum: "Doksum's estimate of the treatment's median: the grand median plus the mean of the treatment's median differences from every treatment.",
        "la estimación de Doksum de la mediana del tratamiento: la mediana general más la media de las diferencias medianas del tratamiento con cada tratamiento.";
    glossaryNpRankSum: "the sum of the treatment's ranks within each block; b(k + 1)/2 for every treatment on average when H₀ is true.",
        "la suma de los rangos del tratamiento dentro de cada bloque; b(k + 1)/2 en promedio en cada tratamiento cuando H₀ es cierta.";
    glossaryNpS: "Friedman's statistic, 12/(bk(k + 1)) times the sum of the squared departures of the rank sums from b(k + 1)/2, compared with a chi-square distribution.",
        "el estadístico de Friedman, 12/(bk(k + 1)) por la suma de las desviaciones al cuadrado de las sumas de rangos respecto de b(k + 1)/2, comparada con una distribución de chi-cuadrada.";
    glossaryNpK: "the value runs are counted about: the column's mean, or the value given.", "el valor respecto al que se cuentan las corridas: la media de la columna, o el valor dado.";
    glossaryNpExpectedRuns: "the number of runs expected if the order were random, 1 + 2·(above)(at or below)/N.",
        "el número de corridas esperado si el orden fuera aleatorio, 1 + 2·(arriba)(en K o debajo)/N.";
    // The equivalence tests.
    eqSymbolOne: "μ − {target}", "μ − {target}";
    eqSymbolDifference: "μ(test) − μ(reference)", "μ(prueba) − μ(referencia)";
    eqSymbolRatio: "μ(test) / μ(reference)", "μ(prueba) / μ(referencia)";
    eqTest: "Test", "Prueba";
    eqReference: "Reference", "Referencia";
    eqLogDifference: "ln(test) − ln(reference)", "ln(prueba) − ln(referencia)";
    eqHalfDifferences: "Half the differences between periods", "Mitad de las diferencias entre periodos";
    eqSequenceHead: "Sequence", "Secuencia";
    eqSequence: "{first}, then {second}", "{first}, luego {second}";
    eqQuantity: "Quantity", "Cantidad";
    eqSe: "SE", "EE";
    eqSeLog: "SE (ln)", "EE (ln)";
    eqCiHead: "{level} CI for equivalence", "IC de {level} para equivalencia";
    eqCi2Head: "{level} CI", "IC de {level}";
    eqLowerHead: "{level} lower bound", "Límite inferior de {level}";
    eqUpperHead: "{level} upper bound", "Límite superior de {level}";
    eqNullHead: "Null hypothesis", "Hipótesis nula";
    eqNullLower: "{symbol} ≤ {limit}", "{symbol} ≤ {limit}";
    eqNullUpper: "{symbol} ≥ {limit}", "{symbol} ≥ {limit}";
    eqTValue: "T-Value", "Valor T";
    eqEffects: "Period effect and carryover", "Efecto del periodo y arrastre";
    eqEffectHead: "Effect", "Efecto";
    eqPeriodEffect: "Period effect", "Efecto del periodo";
    eqCarryover: "Carryover ({reference} first − {test} first)", "Arrastre ({reference} primero − {test} primero)";
    eqHypothesesBetween: "Null hypothesis H₀: {symbol} ≤ {lower} or {symbol} ≥ {upper}; alternative hypothesis H₁: {lower} < {symbol} < {upper} (equivalence).",
        "Hipótesis nula H₀: {symbol} ≤ {lower} o {symbol} ≥ {upper}; hipótesis alternativa H₁: {lower} < {symbol} < {upper} (equivalencia).";
    eqHypothesesGreater: "Null hypothesis H₀: {symbol} ≤ {lower}; alternative hypothesis H₁: {symbol} > {lower}.",
        "Hipótesis nula H₀: {symbol} ≤ {lower}; hipótesis alternativa H₁: {symbol} > {lower}.";
    eqHypothesesLess: "Null hypothesis H₀: {symbol} ≥ {upper}; alternative hypothesis H₁: {symbol} < {upper}.",
        "Hipótesis nula H₀: {symbol} ≥ {upper}; hipótesis alternativa H₁: {symbol} < {upper}.";
    eqShownBetween: "The p-value ({p}) is below α = {alpha}: the data show equivalence, {symbol} between {lower} and {upper}. The {level} interval for equivalence, from {ciLower} to {ciUpper}, lies within the limits.",
        "El valor p ({p}) está por debajo de α = {alpha}: los datos muestran equivalencia, {symbol} entre {lower} y {upper}. El intervalo de {level} para equivalencia, de {ciLower} a {ciUpper}, queda dentro de los límites.";
    eqNotShownBetween: "The p-value ({p}) is not below α = {alpha}: at this level the data do not show equivalence. The {level} interval for equivalence, from {ciLower} to {ciUpper}, reaches past a limit ({lower} or {upper}); that is not evidence of a difference, and more data may settle it.",
        "El valor p ({p}) no está por debajo de α = {alpha}: a este nivel los datos no muestran equivalencia. El intervalo de {level} para equivalencia, de {ciLower} a {ciUpper}, pasa de un límite ({lower} o {upper}); eso no es evidencia de una diferencia, y más datos pueden resolverlo.";
    eqShownGreater: "The p-value ({p}) is below α = {alpha}: the data show {symbol} above {lower}; with {level} confidence it is at least {ciLower}.",
        "El valor p ({p}) está por debajo de α = {alpha}: los datos muestran {symbol} arriba de {lower}; con una confianza de {level} es al menos {ciLower}.";
    eqBeyondLimit: "The p-value ({p}) is not below α = {alpha}, and the test at {limit} gives p = {pl}, above 1 − α: the data give evidence that {symbol} lies past {limit}, so more data will not show equivalence.",
        "El valor p ({p}) no está por debajo de α = {alpha}, y la prueba en {limit} da p = {pl}, arriba de 1 − α: los datos dan evidencia de que {symbol} está más allá de {limit}, así que más datos no mostrarán equivalencia.";
    eqNotShownGreater: "The p-value ({p}) is not below α = {alpha}: at this level the data do not show {symbol} above {lower}; with {level} confidence it is at least {ciLower}.",
        "El valor p ({p}) no está por debajo de α = {alpha}: a este nivel los datos no muestran {symbol} arriba de {lower}; con una confianza de {level} es al menos {ciLower}.";
    eqShownLess: "The p-value ({p}) is below α = {alpha}: the data show {symbol} below {upper}; with {level} confidence it is at most {ciUpper}.",
        "El valor p ({p}) está por debajo de α = {alpha}: los datos muestran {symbol} debajo de {upper}; con una confianza de {level} es a lo más {ciUpper}.";
    eqNotShownLess: "The p-value ({p}) is not below α = {alpha}: at this level the data do not show {symbol} below {upper}; with {level} confidence it is at most {ciUpper}.",
        "El valor p ({p}) no está por debajo de α = {alpha}: a este nivel los datos no muestran {symbol} debajo de {upper}; con una confianza de {level} es a lo más {ciUpper}.";
    eqPeriodShown: "The period effect ({estimate}, p-value {p}) is significant: the second period's values differ from the first's. The test of the treatments allows for it.",
        "El efecto del periodo ({estimate}, valor p {p}) es significativo: los valores del segundo periodo difieren de los del primero. La prueba de los tratamientos lo toma en cuenta.";
    eqPeriodNotShown: "The period effect ({estimate}, p-value {p}) is not significant.", "El efecto del periodo ({estimate}, valor p {p}) no es significativo.";
    eqCarryoverShown: "The carryover (p-value {p}) is significant: the first treatment may still act in the second period, which the test of the treatments assumes it does not.",
        "El arrastre (valor p {p}) es significativo: el primer tratamiento puede seguir actuando en el segundo periodo, lo que la prueba de los tratamientos supone que no ocurre.";
    eqCarryoverNotShown: "The carryover (p-value {p}) is not significant.", "El arrastre (valor p {p}) no es significativo.";
    eqDropped: "{k} subjects with a value in only one period were left out.", "Se dejaron fuera {k} sujetos con valor en un solo periodo.";
    eqTostNote: "Equivalence is tested by two one-sided t tests (TOST), each at α; the p-value is the larger of the two. The interval for equivalence is the {level2} interval widened to include the null value when the limits hold it, and it lies within the limits exactly when the test shows equivalence at the {level} level.",
        "La equivalencia se prueba con dos pruebas t unilaterales (TOST), cada una a α; el valor p es el mayor de los dos. El intervalo para equivalencia es el intervalo de {level2} ampliado hasta incluir el valor nulo cuando los límites lo contienen, y queda dentro de los límites justo cuando la prueba muestra equivalencia al nivel de {level}.";
    eqOneSidedNote: "A one-sided test of noninferiority or nonsuperiority is a single one-sided t test at the limit given.",
        "Una prueba unilateral de no inferioridad o no superioridad es una sola prueba t unilateral en el límite dado.";
    eqMultiplied: "The limits were given as multiples of the target, {target}.", "Los límites se dieron como múltiplos del objetivo, {target}.";
    eqPooledNote: "The variances are assumed equal: the pooled standard deviation is {sp}.", "Se suponen varianzas iguales: la desviación estándar combinada es {sp}.";
    eqWelchNote: "The variances are not assumed equal (Welch's degrees of freedom).", "No se suponen varianzas iguales (grados de libertad de Welch).";
    eqRatioNote: "The ratio of the means is tested by Fieller's method: each limit r is tested as μ(test) − r·μ(reference) = 0, and the interval's bounds are the ratios where those tests just reject.",
        "El cociente de las medias se prueba con el método de Fieller: cada límite r se prueba como μ(prueba) − r·μ(referencia) = 0, y los extremos del intervalo son los cocientes donde esas pruebas apenas rechazan.";
    eqLogNote: "The ratio is tested on the natural logarithms of the data: their difference is the logarithm of the ratio of the geometric means, which the estimate and the interval give back as a ratio.",
        "El cociente se prueba sobre los logaritmos naturales de los datos: su diferencia es el logaritmo del cociente de las medias geométricas, que la estimación y el intervalo devuelven como cociente.";
    eqCrossoverNote: "In a 2×2 crossover each subject receives both treatments, one per period. Half of each subject's difference between periods, compared between the two sequences, gives the treatments' difference free of the period effect.",
        "En un diseño cruzado 2×2 cada sujeto recibe ambos tratamientos, uno por periodo. La mitad de la diferencia de cada sujeto entre periodos, comparada entre las dos secuencias, da la diferencia de los tratamientos libre del efecto del periodo.";
    eqTost: "TOST", "TOST";
    eqLimitsTerm: "Equivalence limits", "Límites de equivalencia";
    eqCiTerm: "Interval for equivalence", "Intervalo para equivalencia";
    eqFieller: "Fieller's method", "Método de Fieller";
    eqCarryoverTerm: "Carryover", "Arrastre";
    glossaryEqTost: "two one-sided tests: equivalence is shown when both the test against the lower limit and the test against the upper limit reject.",
        "dos pruebas unilaterales: se muestra equivalencia cuando rechazan tanto la prueba contra el límite inferior como la prueba contra el límite superior.";
    glossaryEqLimits: "the largest difference (or ratio) from the reference that still counts as practically the same; they are chosen before the data, from what matters in practice.",
        "la mayor diferencia (o cociente) respecto a la referencia que aún cuenta como prácticamente igual; se eligen antes de los datos, por lo que importa en la práctica.";
    glossaryEqCi: "the 100(1 − 2α)% interval widened to include the null value (0, or 1 for a ratio) when it lies between the limits; it falls within the limits exactly when the test shows equivalence.",
        "el intervalo de 100(1 − 2α)% ampliado hasta incluir el valor nulo (0, o 1 para un cociente) cuando está entre los límites; queda dentro de los límites justo cuando la prueba muestra equivalencia.";
    glossaryEqFieller: "a test of a ratio of means r through the difference μ(test) − r·μ(reference), which is normal where the ratio is not.",
        "una prueba de un cociente de medias r mediante la diferencia μ(prueba) − r·μ(referencia), que es normal donde el cociente no lo es.";
    glossaryEqPeriod: "how much the second period's values differ from the first's, whatever the treatment.", "cuánto difieren los valores del segundo periodo de los del primero, sea cual sea el tratamiento.";
    glossaryEqCarryover: "an effect of the first period's treatment that lasts into the second; it is tested by comparing each subject's total between the sequences.",
        "un efecto del tratamiento del primer periodo que dura hasta el segundo; se prueba comparando el total de cada sujeto entre las secuencias.";
    // Power and sample size.
    pwCaption: "Power and sample size", "Potencia y tamaño de muestra";
    pwSize: "Sample size", "Tamaño de muestra";
    pwSizeEach: "Sample size (each sample)", "Tamaño de muestra (cada muestra)";
    pwSizeLevel: "Sample size (each level)", "Tamaño de muestra (cada nivel)";
    pwPower: "Power", "Potencia";
    pwTarget: "Target power", "Potencia objetivo";
    pwActual: "Actual power", "Potencia real";
    pwDifference: "Difference", "Diferencia";
    pwComparison: "Comparison p", "p de comparación";
    pwComparison1: "Comparison p₁", "p₁ de comparación";
    pwSdRatio: "Ratio of standard deviations", "Cociente de desviaciones estándar";
    pwVarRatio: "Ratio of variances", "Cociente de varianzas";
    pwLargest: "Largest difference", "Diferencia máxima";
    pwCurveTitle: "Power curve", "Curva de potencia";
    pwCurveName: "n = {n}", "n = {n}";
    pwCurveKey: "Each line is the power across effects for one sample size; the dots are the table's rows.",
        "Cada línea es la potencia según el efecto para un tamaño de muestra; los puntos son las filas de la tabla.";
    pwOneZ: "1-sample Z test", "Prueba Z de 1 muestra";
    pwOneT: "1-sample t test", "Prueba t de 1 muestra";
    pwFTest: "F test of 2 variances", "Prueba F de 2 varianzas";
    pwLevene: "Levene's test of 2 variances", "Prueba de Levene de 2 varianzas";
    pwSdRatioOne: "σ/σ₀", "σ/σ₀";
    pwVarRatioOne: "σ²/σ₀²", "σ²/σ₀²";
    pwSdRatioTwo: "σ₁/σ₂", "σ₁/σ₂";
    pwVarRatioTwo: "σ₁²/σ₂²", "σ₁²/σ₂²";
    pwAboutMean: "{test}, α = {alpha}, assumed σ = {sigma}: H₀: μ = μ₀ against H₁: μ {op} μ₀; the difference is μ − μ₀.",
        "{test}, α = {alpha}, σ supuesta = {sigma}: H₀: μ = μ₀ contra H₁: μ {op} μ₀; la diferencia es μ − μ₀.";
    pwAboutPaired: "Paired t test, α = {alpha}, assumed σ of the differences = {sigma}: H₀: μ_d = 0 against H₁: μ_d {op} 0; the difference is μ_d, the mean of the paired differences.",
        "Prueba t pareada, α = {alpha}, σ supuesta de las diferencias = {sigma}: H₀: μ_d = 0 contra H₁: μ_d {op} 0; la diferencia es μ_d, la media de las diferencias pareadas.";
    pwAboutTwoT: "2-sample t test, α = {alpha}, assumed σ of both samples = {sigma}: H₀: μ₁ − μ₂ = 0 against H₁: μ₁ − μ₂ {op} 0; the difference is μ₁ − μ₂, and the sample size is each sample's.",
        "Prueba t de 2 muestras, α = {alpha}, σ supuesta de ambas muestras = {sigma}: H₀: μ₁ − μ₂ = 0 contra H₁: μ₁ − μ₂ {op} 0; la diferencia es μ₁ − μ₂, y el tamaño de muestra es el de cada muestra.";
    pwAboutOneP: "Test of 1 proportion, α = {alpha}: H₀: p = {p0} against H₁: p {op} {p0}; the comparison p is the true proportion the test should detect.",
        "Prueba de 1 proporción, α = {alpha}: H₀: p = {p0} contra H₁: p {op} {p0}; la p de comparación es la proporción real que la prueba debe detectar.";
    pwAboutTwoP: "Test of 2 proportions, α = {alpha}: H₀: p₁ = p₂ against H₁: p₁ {op} p₂, with the baseline p₂ = {p2}; the sample size is each sample's.",
        "Prueba de 2 proporciones, α = {alpha}: H₀: p₁ = p₂ contra H₁: p₁ {op} p₂, con la proporción de referencia p₂ = {p2}; el tamaño de muestra es el de cada muestra.";
    pwAboutOneV: "Test of 1 variance (chi-square), α = {alpha}: H₀: {ratio} = 1 against H₁: {ratio} {op} 1.",
        "Prueba de 1 varianza (chi-cuadrada), α = {alpha}: H₀: {ratio} = 1 contra H₁: {ratio} {op} 1.";
    pwAboutTwoV: "{test}, α = {alpha}: H₀: {ratio} = 1 against H₁: {ratio} {op} 1; the sample size is each sample's.",
        "{test}, α = {alpha}: H₀: {ratio} = 1 contra H₁: {ratio} {op} 1; el tamaño de muestra es el de cada muestra.";
    pwAboutAnova: "One-way ANOVA with {k} levels, α = {alpha}, assumed σ = {sigma}: H₀: the means are all equal; the largest difference is between the largest and the smallest mean, and the sample size is each level's.",
        "ANOVA de un factor con {k} niveles, α = {alpha}, σ supuesta = {sigma}: H₀: todas las medias son iguales; la diferencia máxima es entre la media mayor y la menor, y el tamaño de muestra es el de cada nivel.";
    pwSolvePower: "Each power is the chance that the test rejects H₀ at that sample size when the true effect is the one given; 1 − power is the chance of missing it.",
        "Cada potencia es la probabilidad de que la prueba rechace H₀ con ese tamaño de muestra cuando el efecto real es el dado; 1 − potencia es la probabilidad de no detectarlo.";
    pwSolveSize: "Each sample size is the smallest whose power reaches the target; its actual power is at or just above the target.",
        "Cada tamaño de muestra es el menor cuya potencia alcanza el objetivo; su potencia real está en el objetivo o apenas arriba.";
    pwSolveEffect: "Each effect is the one the test detects with exactly that power at that sample size; larger effects are detected more often.",
        "Cada efecto es el que la prueba detecta con esa potencia exacta con ese tamaño de muestra; los efectos mayores se detectan más a menudo.";
    pwSolveEffectBoth: "Each effect is one the test detects with exactly that power at that sample size, on either side of the null value; effects farther from it are detected more often.",
        "Cada efecto es uno que la prueba detecta con esa potencia exacta con ese tamaño de muestra, a cada lado del valor nulo; los efectos más alejados de él se detectan más a menudo.";
    pwMethodZ: "The power is from the normal distribution, with σ known.", "La potencia viene de la distribución normal, con σ conocida.";
    pwMethodT: "The power is from the noncentral t distribution.", "La potencia viene de la distribución t no central.";
    pwMethodP: "The power is from the normal approximation to the test; for small samples the exact test's own power can differ.",
        "La potencia viene de la aproximación normal de la prueba; con muestras pequeñas la potencia de la prueba exacta puede diferir.";
    pwMethodChi: "The power is from the chi-square distribution and assumes normal data.", "La potencia viene de la distribución chi-cuadrada y supone datos normales.";
    pwMethodF: "The power is from the F distribution and assumes normal data.", "La potencia viene de la distribución F y supone datos normales.";
    pwMethodLevene: "The power is a normal approximation to Levene's test, which suits any continuous distribution.",
        "La potencia es una aproximación normal de la prueba de Levene, que sirve para cualquier distribución continua.";
    pwMethodAnova: "The power is from the noncentral F distribution with λ = n·D²/(2σ²): two means D apart and the rest midway between them, the means least favourable to the test with that largest difference; any others give at least this power.",
        "La potencia viene de la distribución F no central con λ = n·D²/(2σ²): dos medias separadas por D y las demás a la mitad entre ellas, las medias menos favorables para la prueba con esa diferencia máxima; cualquier otras dan al menos esta potencia.";
    pwNoSize: "In the rows marked *, no sample size up to 1,000,000,000 reaches the target power: the effect is too small, or on the side the test does not look at.",
        "En las filas marcadas con *, ningún tamaño de muestra hasta 1,000,000,000 alcanza la potencia objetivo: el efecto es demasiado pequeño, o está del lado que la prueba no examina.";
    pwNoEffect: "In the rows marked *, no effect reaches the target power at that sample size.", "En las filas marcadas con *, ningún efecto alcanza la potencia objetivo con ese tamaño de muestra.";
    pwPowerTerm: "Power", "Potencia";
    pwAlphaTerm: "Significance level (α)", "Nivel de significancia (α)";
    pwEffectTerm: "Effect", "Efecto";
    pwNoncentralT: "Noncentral t distribution", "Distribución t no central";
    pwNoncentralF: "Noncentral F distribution", "Distribución F no central";
    glossaryPwPower: "the chance that the test rejects H₀ when the true effect is the one given; 1 − power (β) is the chance of missing it.",
        "la probabilidad de que la prueba rechace H₀ cuando el efecto real es el dado; 1 − potencia (β) es la probabilidad de no detectarlo.";
    glossaryPwAlpha: "the chance that the test rejects H₀ when H₀ is true: the power when there is no effect.",
        "la probabilidad de que la prueba rechace H₀ cuando H₀ es cierta: la potencia cuando no hay efecto.";
    glossaryPwEffect: "how far from H₀ the truth is (a difference, a proportion or a ratio); choose the smallest that matters in practice.",
        "qué tan lejos de H₀ está la realidad (una diferencia, una proporción o un cociente); elige el menor que importe en la práctica.";
    glossaryPwNoncentralT: "the distribution of the t statistic when the mean is not the hypothesized one; its noncentrality is the difference over its standard error.",
        "la distribución del estadístico t cuando la media no es la hipotética; su parámetro de no centralidad es la diferencia entre su error estándar.";
    glossaryPwNoncentralF: "the distribution of ANOVA's F statistic when the means differ; its noncentrality grows with the sample size and the spread of the means.",
        "la distribución del estadístico F del ANOVA cuando las medias difieren; su parámetro de no centralidad crece con el tamaño de muestra y la dispersión de las medias.";
    // Power and sample size for 2-level designs.
    dpReplicates: "Replicates", "Réplicas";
    dpRuns: "Total runs", "Corridas totales";
    dpErrorDf: "Error DF", "GL del error";
    dpEffect: "Effect", "Efecto";
    dpAboutFactorial: "2-level factorial design of {k} factors in {corners} corner points a replicate, its model every effect up to order {order} that the design estimates ({terms} terms), α = {alpha}, assumed σ = {sigma}: each effect is a factor's mean at its high level less its mean at its low level, tested two-sided.",
        "Diseño factorial de 2 niveles de {k} factores en {corners} puntos de esquina por réplica, su modelo cada efecto hasta el orden {order} que el diseño estima ({terms} términos), α = {alpha}, σ supuesta = {sigma}: cada efecto es la media de un factor en su nivel alto menos su media en su nivel bajo, probado de dos lados.";
    dpAboutPb: "Plackett-Burman design of {k} factors in {corners} runs a replicate, its model their main effects, α = {alpha}, assumed σ = {sigma}: each effect is a factor's mean at its high level less its mean at its low level, tested two-sided.",
        "Diseño de Plackett-Burman de {k} factores en {corners} corridas por réplica, su modelo sus efectos principales, α = {alpha}, σ supuesta = {sigma}: cada efecto es la media de un factor en su nivel alto menos su media en su nivel bajo, probado de dos lados.";
    dpCenters: "{centers} center points in the design: they add degrees of freedom for the error but nothing to the effects' precision.",
        "{centers} puntos centrales en el diseño: suman grados de libertad al error pero nada a la precisión de los efectos.";
    dpBlocks: "Each replicate is a block, with {centers} center points in each; each block past the first takes a degree of freedom from the error.",
        "Cada réplica es un bloque, con {centers} puntos centrales en cada uno; cada bloque después del primero quita un grado de libertad al error.";
    dpCurvature: "The center points' term (curvature) is in the model and takes one degree of freedom.", "El término de los puntos centrales (curvatura) está en el modelo y toma un grado de libertad.";
    dpNoCurvature: "The center points' term is left out of the model, so every center point adds to the error's degrees of freedom.",
        "El término de los puntos centrales queda fuera del modelo, así que cada punto central suma a los grados de libertad del error.";
    dpMethod: "The power is from the noncentral t distribution with δ = (Δ/σ)·√N/2, N the corner runs, on the error's degrees of freedom: the runs less the model's terms, the blocks past the first, the center points' term and the constant.",
        "La potencia viene de la distribución t no central con δ = (Δ/σ)·√N/2, N las corridas de esquina, con los grados de libertad del error: las corridas menos los términos del modelo, los bloques después del primero, el término de los puntos centrales y la constante.";
    dpSolveReplicates: "Each number of replicates is the fewest whose power reaches the target; its actual power is at or just above the target.",
        "Cada número de réplicas es el menor cuya potencia alcanza la meta; su potencia real está en la meta o apenas arriba.";
    dpNoTest: "In the rows marked *, no degrees of freedom are left for the error, so there is no test: add replicates or center points, take terms out of the model, or judge the effects on a normal or half-normal plot.",
        "En las filas marcadas con *, no quedan grados de libertad para el error, así que no hay prueba: agrega réplicas o puntos centrales, quita términos del modelo, o juzga los efectos en una gráfica normal o seminormal.";
    dpNoReplicates: "In the rows marked *, no number of replicates up to 1,000,000 reaches the target power.", "En las filas marcadas con *, ningún número de réplicas hasta 1,000,000 alcanza la potencia objetivo.";
    dpNoEffect: "In the rows marked *, no effect reaches the target power with those replicates: the target is at or below α.",
        "En las filas marcadas con *, ningún efecto alcanza la potencia objetivo con esas réplicas: la meta está en α o abajo.";
    dpEffectTerm: "Effect", "Efecto";
    dpReplicateTerm: "Replicate", "Réplica";
    dpCenterTerm: "Center point", "Punto central";
    glossaryDpEffect: "a factor's mean response at its high level less its mean at its low level; choose the smallest that matters in practice.",
        "la respuesta media de un factor en su nivel alto menos su media en su nivel bajo; elige el menor que importe en la práctica.";
    glossaryDpReplicate: "one run of every corner point of the design; each replicate adds corner runs, which make every effect more precise.",
        "una corrida de cada punto de esquina del diseño; cada réplica agrega corridas de esquina, que hacen más preciso cada efecto.";
    glossaryDpCenter: "a run with every factor midway between its levels; center points add degrees of freedom for the error and test for curvature, but make no effect more precise.",
        "una corrida con cada factor a la mitad entre sus niveles; los puntos centrales suman grados de libertad al error y prueban la curvatura, pero no hacen más preciso ningún efecto.";
    ssEstimationCaption: "Sample size for estimation", "Tamaño de muestra para estimación";
    ssMargin: "Margin of error", "Margen de error";
    ssUnits: "Units observed", "Unidades observadas";
    ssBelow: "Margin below", "Margen inferior";
    ssAbove: "Margin above", "Margen superior";
    ssTwoSided: "a two-sided interval", "un intervalo bilateral";
    ssLowerBound: "a lower bound", "un límite inferior";
    ssUpperBound: "an upper bound", "un límite superior";
    ssAboutMean: "Estimating a mean with {bounds} at {level}% confidence, with a planning standard deviation of {sigma}.",
        "Estimación de una media con {bounds} al {level}% de confianza, con una desviación estándar de planeación de {sigma}.";
    ssAboutProportion: "Estimating a proportion with {bounds} at {level}% confidence, with a planning proportion of {p}.",
        "Estimación de una proporción con {bounds} al {level}% de confianza, con una proporción de planeación de {p}.";
    ssAboutRate: "Estimating a Poisson rate with {bounds} at {level}% confidence, with a planning rate of {rate} per unit, each unit observed for a length of {length}; the sample size is the number of units.",
        "Estimación de una tasa de Poisson con {bounds} al {level}% de confianza, con una tasa de planeación de {rate} por unidad, cada unidad observada durante una longitud de {length}; el tamaño de muestra es el número de unidades.";
    ssAboutStdev: "Estimating a standard deviation with {bounds} at {level}% confidence, with a planning standard deviation of {sigma}.",
        "Estimación de una desviación estándar con {bounds} al {level}% de confianza, con una desviación estándar de planeación de {sigma}.";
    ssAboutVariance: "Estimating a variance with {bounds} at {level}% confidence, with a planning variance of {variance}.",
        "Estimación de una varianza con {bounds} al {level}% de confianza, con una varianza de planeación de {variance}.";
    ssMethodZ: "The interval is x̄ ± z·σ/√n, with σ known.", "El intervalo es x̄ ± z·σ/√n, con σ conocida.";
    ssMethodT: "The interval is x̄ ± t·s/√n with n − 1 degrees of freedom, taking the planning σ as the sample's s; the data's own s makes the actual margin a little larger or smaller.",
        "El intervalo es x̄ ± t·s/√n con n − 1 grados de libertad, tomando la σ de planeación como la s de la muestra; la s de los datos hace el margen real un poco mayor o menor.";
    ssMethodProportion: "The interval is the exact (Clopper-Pearson) one, from the binomial distribution.",
        "El intervalo es el exacto (Clopper-Pearson), de la distribución binomial.";
    ssMethodRate: "The interval is the exact one, from the Poisson distribution's chi-square limits.",
        "El intervalo es el exacto, de los límites chi-cuadrada de la distribución de Poisson.";
    ssMethodChi: "The interval is from the chi-square distribution and assumes normal data.",
        "El intervalo viene de la distribución chi-cuadrada y supone datos normales.";
    ssSolveSize: "Each sample size is the smallest whose interval, at the planning value, reaches no farther than the margin of error; the margins it gives are shown.",
        "Cada tamaño de muestra es el menor cuyo intervalo, en el valor de planeación, no llega más lejos que el margen de error; se muestran los márgenes que da.";
    ssSolveMargin: "Each margin is how far from the planning value the interval from that sample size reaches.",
        "Cada margen es qué tan lejos del valor de planeación llega el intervalo con ese tamaño de muestra.";
    ssUnequal: "This interval is not symmetric, so its margins below and above differ; the sample size keeps both within the margin of error.",
        "Este intervalo no es simétrico, así que sus márgenes inferior y superior difieren; el tamaño de muestra mantiene ambos dentro del margen de error.";
    ssNoSize: "In the rows marked *, no sample size up to 1,000,000,000 reaches the margin of error.",
        "En las filas marcadas con *, ningún tamaño de muestra hasta 1,000,000,000 alcanza el margen de error.";
    ssMarginTerm: "Margin of error", "Margen de error";
    ssPlanningTerm: "Planning value", "Valor de planeación";
    ssConfidenceTerm: "Confidence level", "Nivel de confianza";
    glossarySsMargin: "how far from the estimate the confidence interval reaches: half the width of a symmetric two-sided interval.",
        "qué tan lejos de la estimación llega el intervalo de confianza: la mitad del ancho de un intervalo bilateral simétrico.";
    glossarySsPlanning: "a guess of the parameter (of σ, for a mean) from past data or a pilot study; the sample size depends on it, so a cautious guess is safer.",
        "una estimación previa del parámetro (de σ, para una media) a partir de datos anteriores o de un estudio piloto; el tamaño de muestra depende de ella, así que una estimación prudente es más segura.";
    glossarySsConfidence: "the share of intervals, over many samples, that contain the true value.",
        "la proporción de intervalos, en muchas muestras, que contienen el valor real.";
    tiCaption: "Sample size for tolerance intervals", "Tamaño de muestra para intervalos de tolerancia";
    tiTarget: "Maximum % (P*)", "% máximo (P*)";
    tiNormalSize: "n, normal method", "n, método normal";
    tiNonparametricSize: "n, nonparametric method", "n, método no paramétrico";
    tiAchieved: "Nonparametric confidence (%)", "Confianza no paramétrica (%)";
    tiError: "Nonparametric chance of covering more than P*", "Probabilidad no paramétrica de cubrir más que P*";
    tiNormalTarget: "P* (%), normal method", "P* (%), método normal";
    tiNonparametricTarget: "P* (%), nonparametric method", "P* (%), método no paramétrico";
    tiAboutTwo: "A two-sided tolerance interval that covers at least {coverage}% of the population with {level}% confidence, and more than P* with a chance of at most {chance}.",
        "Un intervalo de tolerancia bilateral que cubre al menos el {coverage}% de la población con {level}% de confianza, y más que P* con una probabilidad de a lo más {chance}.";
    tiAboutOne: "A one-sided tolerance bound that covers at least {coverage}% of the population with {level}% confidence, and more than P* with a chance of at most {chance}.",
        "Un límite de tolerancia unilateral que cubre al menos el {coverage}% de la población con {level}% de confianza, y más que P* con una probabilidad de a lo más {chance}.";
    tiMethodNormalTwo: "The normal method's interval is x̄ ± k·s with the exact factor k (Odeh, Chou and Owen), and assumes normal data.",
        "El intervalo del método normal es x̄ ± k·s con el factor exacto k (Odeh, Chou y Owen), y supone datos normales.";
    tiMethodNormalOne: "The normal method's bound is x̄ + k·s (or x̄ − k·s) with k from the noncentral t distribution, and assumes normal data.",
        "El límite del método normal es x̄ + k·s (o x̄ − k·s) con k de la distribución t no central, y supone datos normales.";
    tiMethodNonparametric: "The nonparametric method's interval runs between values of the sorted sample and suits any continuous distribution; it needs more data, and its achieved confidence is at least the level.",
        "El intervalo del método no paramétrico va entre valores de la muestra ordenada y sirve para cualquier distribución continua; necesita más datos, y su confianza lograda es al menos el nivel.";
    tiSolveSize: "Each sample size is the smallest whose interval covers at least the minimum with that confidence, and more than P* with at most that chance.",
        "Cada tamaño de muestra es el menor cuyo intervalo cubre al menos el mínimo con esa confianza, y más que P* con a lo más esa probabilidad.";
    tiSolveTarget: "Each P* is the percentage the interval from that sample size covers more than with exactly that chance; the larger the sample, the closer P* comes to the minimum.",
        "Cada P* es el porcentaje que el intervalo con ese tamaño de muestra supera con exactamente esa probabilidad; cuanto mayor la muestra, más se acerca P* al mínimo.";
    tiNoSize: "In the cells marked *, no sample size up to 10,000,000 meets the conditions.",
        "En las celdas marcadas con *, ningún tamaño de muestra hasta 10,000,000 cumple las condiciones.";
    tiNoTarget: "In the cells marked *, no percentage meets the conditions at that sample size.",
        "En las celdas marcadas con *, ningún porcentaje cumple las condiciones con ese tamaño de muestra.";
    tiToleranceTerm: "Tolerance interval", "Intervalo de tolerancia";
    tiNonparametricTerm: "Nonparametric tolerance interval", "Intervalo de tolerancia no paramétrico";
    glossaryTiTolerance: "an interval that covers at least a given share of the population's values (not just its mean) with a given confidence.",
        "un intervalo que cubre al menos una proporción dada de los valores de la población (no solo su media) con una confianza dada.";
    glossaryTiNonparametric: "an interval between two values of the sorted sample; its coverage does not depend on the shape of the distribution.",
        "un intervalo entre dos valores de la muestra ordenada; su cobertura no depende de la forma de la distribución.";
    // Resampling: the bootstraps and the randomization test.
    rsMean: "mean", "media";
    rsMedian: "median", "mediana";
    rsStdev: "standard deviation", "desviación estándar";
    rsVariance: "variance", "varianza";
    rsSum: "sum", "suma";
    rsMinimum: "minimum", "mínimo";
    rsMaximum: "maximum", "máximo";
    rsObservedCaption: "The samples as observed", "Las muestras observadas";
    rsN: "N", "N";
    rsMissing: "N*", "N*";
    rsMeanHead: "Mean", "Media";
    rsStdevHead: "StDev", "Desv.Est.";
    rsVarianceHead: "Variance", "Varianza";
    rsSumHead: "Sum", "Suma";
    rsMinimumHead: "Minimum", "Mínimo";
    rsMedianHead: "Median", "Mediana";
    rsMaximumHead: "Maximum", "Máximo";
    rsObservedHead: "Observed {statistic}", "Observado: {statistic}";
    rsResamples: "Resamples", "Remuestras";
    rsBootMean: "Mean of resamples", "Media de las remuestras";
    rsBootSe: "Bootstrap SE", "EE bootstrap";
    rsInterval: "{level} percentile CI", "IC percentil de {level}";
    rsLowerBound: "{level} lower bound", "Límite inferior de {level}";
    rsUpperBound: "{level} upper bound", "Límite superior de {level}";
    rsBootstrapCaption: "Bootstrap distribution of the {statistic}", "Distribución bootstrap del estadístico: {statistic}";
    rsBootstrapTwoCaption: "Bootstrap distribution of the difference in {statistic}s", "Distribución bootstrap de la diferencia de {statistic}s";
    rsDifferenceName: "{first} − {second}", "{first} − {second}";
    rsHistogramTitle: "Bootstrap {statistic}s of {name}", "Bootstrap de {name}: {statistic}";
    rsHistogramAxis: "The {statistic} of each resample", "El estadístico de cada remuestra: {statistic}";
    rsHistogramTwoTitle: "Bootstrap differences in {statistic}s, {first} − {second}", "Diferencias bootstrap de {statistic}s, {first} − {second}";
    rsHistogramTwoAxis: "The difference in {statistic}s of each resample", "La diferencia de {statistic}s de cada remuestra";
    rsSplitsTitle: "Differences in {statistic}s over every split", "Diferencias de {statistic}s en cada división";
    rsShufflesTitle: "Differences in {statistic}s over the shuffles", "Diferencias de {statistic}s en las mezclas";
    rsFrequency: "Frequency", "Frecuencia";
    rsLineObserved: "Observed: {value}", "Observada: {value}";
    rsLineMirror: "As far on the other side: {value}", "Igual de lejos del otro lado: {value}";
    rsLineLower: "Lower end: {value}", "Extremo inferior: {value}";
    rsLineUpper: "Upper end: {value}", "Extremo superior: {value}";
    dfSignificant: "significant", "significativo";
    rsHistogramKey: "Each bar counts the resamples whose statistic falls in it.", "Cada barra cuenta las remuestras cuyo estadístico cae en ella.";
    rsLinesKey: "Dashed lines: {lines}.", "Líneas punteadas: {lines}.";
    rsBarTip: "{low} to {high}: {count}", "{low} a {high}: {count}";
    rsReadInterval: "{name}: the sample's {statistic} is {value}. Across {resamples} resamples its bootstrap standard error is {se}, and the {level} percentile interval runs from {lower} to {upper}.",
        "{name}: el estadístico de la muestra ({statistic}) es {value}. En {resamples} remuestras su error estándar bootstrap es {se}, y el intervalo percentil de {level} va de {lower} a {upper}.";
    rsReadLower: "{name}: the sample's {statistic} is {value}. Across {resamples} resamples its bootstrap standard error is {se}, and the {level} lower bound is {bound}.",
        "{name}: el estadístico de la muestra ({statistic}) es {value}. En {resamples} remuestras su error estándar bootstrap es {se}, y el límite inferior de {level} es {bound}.";
    rsReadUpper: "{name}: the sample's {statistic} is {value}. Across {resamples} resamples its bootstrap standard error is {se}, and the {level} upper bound is {bound}.",
        "{name}: el estadístico de la muestra ({statistic}) es {value}. En {resamples} remuestras su error estándar bootstrap es {se}, y el límite superior de {level} es {bound}.";
    rsReadNoInterval: "{name}: the sample's {statistic} is {value}, with a bootstrap standard error of {se} across {resamples} resamples; that is too few for the interval, which needs at least {least}.",
        "{name}: el estadístico de la muestra ({statistic}) es {value}, con un error estándar bootstrap de {se} en {resamples} remuestras; son muy pocas para el intervalo, que necesita al menos {least}.";
    rsZeroOutside: "The interval leaves out 0, so the resamples show a difference between the samples.",
        "El intervalo deja fuera el 0, así que las remuestras muestran una diferencia entre las muestras.";
    rsZeroInside: "The interval includes 0, so the resamples do not rule out that the samples are alike.",
        "El intervalo incluye el 0, así que las remuestras no descartan que las muestras sean iguales.";
    rsMethodBootstrap: "Each resample draws as many values as the column has, with replacement, from NumPy's default generator with seed {seed}; the same seed always draws the same {resamples} resamples.",
        "Cada remuestra toma tantos valores como tiene la columna, con reemplazo, del generador predeterminado de NumPy con semilla {seed}; la misma semilla siempre toma las mismas {resamples} remuestras.";
    rsMethodBootstrapTwo: "Each resample draws as many values as each sample has, with replacement, from NumPy's default generator with seed {seed}: the first sample's {resamples} resamples, then the second's.",
        "Cada remuestra toma tantos valores como tiene cada muestra, con reemplazo, del generador predeterminado de NumPy con semilla {seed}: primero las {resamples} remuestras de la primera muestra, luego las de la segunda.";
    rsMethodPercentile: "The interval is the percentile interval: the resampled statistics in order, taken at the places that leave α/2 of them below and α/2 above (α for a bound), interpolated between neighbors.",
        "El intervalo es el intervalo percentil: los estadísticos de las remuestras en orden, tomados en los lugares que dejan α/2 de ellos abajo y α/2 arriba (α para un límite), interpolando entre vecinos.";
    rsExact: "Every split", "Cada división";
    rsSampled: "Shuffles", "Mezclas";
    rsSplits: "Splits", "Divisiones";
    rsExtreme: "As extreme", "Igual de extremas";
    rsPError: "SE of p", "EE de p";
    rsRandomizationCaption: "Randomization test of the difference in {statistic}s", "Prueba de aleatorización de la diferencia de {statistic}s";
    rsNotEqual: "as far from 0 as", "tan lejos de 0 como";
    rsGreater: "as large as", "tan grande como";
    rsLess: "as small as", "tan pequeña como";
    rsReadExact: "The {n1} values of {first} and the {n2} of {second} can be split into groups of those sizes in {splits} ways; in {extreme} of them the difference in {statistic}s is {alternative} the observed {value}, so p = {p}.",
        "Los {n1} valores de {first} y los {n2} de {second} se pueden dividir en grupos de esos tamaños de {splits} maneras; en {extreme} de ellas la diferencia de {statistic}s es {alternative} la observada, {value}, así que p = {p}.";
    rsReadSampled: "The {n1} values of {first} and the {n2} of {second} were shuffled into groups of those sizes {splits} times; in {extreme} of them the difference in {statistic}s was {alternative} the observed {value}, so p = {p}.",
        "Los {n1} valores de {first} y los {n2} de {second} se mezclaron en grupos de esos tamaños {splits} veces; en {extreme} de ellas la diferencia de {statistic}s fue {alternative} la observada, {value}, así que p = {p}.";
    rsReadError: "Being drawn at random (seed {seed}), the p-value itself carries a standard error of about {error}; more shuffles make it smaller.",
        "Al tomarse al azar (semilla {seed}), el valor p tiene su propio error estándar de alrededor de {error}; más mezclas lo reducen.";
    rsReadNull: "If which group each value belongs to made no difference, every split would be as likely as the one observed; a small p-value says the observed split is unusual among them.",
        "Si el grupo al que pertenece cada valor no importara, cada división sería tan probable como la observada; un valor p pequeño dice que la división observada es inusual entre ellas.";
    rsBootstrapTerm: "Bootstrap", "Bootstrap";
    rsPercentileTerm: "Percentile interval", "Intervalo percentil";
    rsSeedTerm: "Seed", "Semilla";
    rsRandomizationTerm: "Randomization test", "Prueba de aleatorización";
    glossaryRsBootstrap: "resampling the data with replacement many times to see how much a statistic would vary from sample to sample, without assuming a distribution.",
        "remuestrear los datos con reemplazo muchas veces para ver cuánto variaría un estadístico de una muestra a otra, sin suponer una distribución.";
    glossaryRsPercentile: "an interval read straight off the sorted bootstrap statistics, between the values that leave α/2 of them on each side.",
        "un intervalo que se lee directamente de los estadísticos bootstrap ordenados, entre los valores que dejan α/2 de ellos a cada lado.";
    glossaryRsSeed: "the number the random generator starts from; the same seed gives the same resamples, so a result can be reproduced exactly.",
        "el número del que parte el generador aleatorio; la misma semilla da las mismas remuestras, así que un resultado se puede reproducir con exactitud.";
    glossaryRsRandomization: "a test that compares the observed difference between two groups with the differences of every other way (or many random ways) of splitting the same values into groups of the same sizes.",
        "una prueba que compara la diferencia observada entre dos grupos con las diferencias de todas las demás maneras (o muchas maneras al azar) de dividir los mismos valores en grupos del mismo tamaño.";
    glossaryRsP: "the share of splits whose difference is at least as extreme as the observed one.",
        "la proporción de divisiones cuya diferencia es al menos tan extrema como la observada.";
}

/// A text by its key, from this view's, the means tests' or the results' texts.
pub fn word(key: &str) -> Option<Localized> {
    // A command by its menu label: `menu:stat.basic.one-t` (the report cards name the command they check).
    if let Some(id) = key.strip_prefix("menu:") {
        return crate::examples::menus::command_label(id);
    }
    WORDS
        .iter()
        .chain(super::means_test::ALL)
        .chain(super::result_strings::RESULTS)
        .chain(super::plain::all())
        .find(|(name, _)| *name == key)
        .map(|(_, text)| *text)
}

/// Messages (`{ key, values }`) written in one language, a paragraph each; a message whose key is
/// unknown, or that is not a message, writes nothing. `decimals` are the data's, for `stat` and `data`.
pub fn render(messages: &[Value], decimals: f64, regional: Regional, lang: Lang) -> Vec<String> {
    let writer = Writer { say: Say(lang), regional, decimals };
    messages
        .iter()
        .filter_map(|message| serde_json::from_value::<TestMessage>(message.clone()).ok())
        .map(|message| writer.message(&message))
        .filter(|text| !text.is_empty())
        .collect()
}

/// Whether every message of a result names a text there is, so the view can write it.
pub fn known(result: &TestResult) -> bool {
    fn message_known(message: &TestMessage) -> bool {
        word(&message.key).is_some()
            && message.values.values().all(|value| match value {
                Value::Object(object) if object.contains_key("key") => {
                    serde_json::from_value::<TestMessage>(value.clone()).is_ok_and(|nested| message_known(&nested))
                }
                _ => true,
            })
    }
    let cells_known = |table: &TestTable| {
        table.rows.iter().all(|row| {
            row.iter().all(|cell| match cell {
                Value::Object(_) => serde_json::from_value::<TestMessage>(cell.clone()).is_ok_and(|message| message_known(&message)),
                _ => true,
            })
        })
    };
    result.tables.iter().all(|table| {
        message_known(&table.caption)
            && table.head.iter().all(message_known)
            && table.titles.iter().flatten().all(message_known)
            && cells_known(table)
    }) && result.charts.iter().all(|chart| {
        message_known(&chart.title)
            && message_known(&chart.x_title)
            && message_known(&chart.y_title)
            && chart.key.iter().all(message_known)
            && chart.lines.iter().flatten().all(message_known)
    }) && result.plots.iter().all(|plot| {
        message_known(&plot.title)
            && message_known(&plot.y_title)
            && plot.panels.iter().all(|panel| message_known(&panel.title) && message_known(&panel.x_title))
    }) && result.curves.iter().all(|curve| {
        message_known(&curve.title)
            && message_known(&curve.x_title)
            && message_known(&curve.y_title)
            && curve.key.iter().chain(&curve.reference_name).all(message_known)
            && curve.series.iter().all(|line| match &line.name {
                CurveName::Message(name) => message_known(name),
                CurveName::Text(_) => true,
            })
    }) && result.histograms.iter().all(|histogram| {
        message_known(&histogram.title)
            && message_known(&histogram.x_title)
            && message_known(&histogram.y_title)
            && histogram.lines.iter().all(|line| message_known(&line.name))
    }) && result.bars.iter().all(|bars| {
        message_known(&bars.title)
            && message_known(&bars.y_title)
            && bars.categories.iter().all(message_known)
            && bars.series.iter().all(|line| message_known(&line.name))
    }) && result.variation.iter().all(|plot| {
        let lines_known = |lines: &[VariationLine]| lines.iter().flat_map(|line| &line.name).all(message_known);
        message_known(&plot.title)
            && message_known(&plot.y_title)
            && lines_known(&plot.lines)
            && plot.lower.iter().all(|lower| message_known(&lower.y_title) && lines_known(&lower.lines))
    }) && result.dendrograms.iter().all(|plot| message_known(&plot.title) && message_known(&plot.y_title) && message_known(&plot.key))
        && result.fits.iter().all(|graph| {
            [&graph.title, &graph.y_title, &graph.key].into_iter().all(message_known)
                && graph.plots.iter().all(|plot| [&plot.title, &plot.note, &plot.x_title].into_iter().all(message_known))
        })
        && result.parallels.iter().all(|plot| message_known(&plot.title) && message_known(&plot.key))
        && result
            .binned
            .iter()
            .all(|plot| [&plot.title, &plot.x_title, &plot.y_title, &plot.key_title, &plot.key].into_iter().all(message_known))
        && result.wafers.iter().all(|plot| [&plot.title, &plot.key_title, &plot.key].into_iter().all(message_known))
        && result.point_maps.iter().all(|map| {
            [&map.title, &map.x_title, &map.y_title, &map.key].into_iter().all(message_known)
                && map.sets.iter().all(|set| match &set.name {
                    CurveName::Message(name) => message_known(name),
                    CurveName::Text(_) => true,
                })
        })
        // P12: decision trees.
        && result.outlines.iter().all(|outline| {
            message_known(&outline.title)
                && message_known(&outline.key)
                && outline.nodes.iter().all(|node| {
                    message_known(&node.test) && message_known(&node.says) && node.note.as_ref().is_none_or(message_known)
                })
        })
        && result.zones.iter().all(|chart| {
            message_known(&chart.title)
                && message_known(&chart.x_title)
                && message_known(&chart.y_title)
                && message_known(&chart.key)
                && chart.names.iter().chain(&chart.lines).all(message_known)
        })
        && result
            .correlograms
            .iter()
            .all(|chart| [&chart.title, &chart.x_title, &chart.y_title, &chart.key, &chart.limit_line].into_iter().all(message_known))
        && result.lives.iter().all(|plot| {
            [&plot.title, &plot.key].into_iter().all(message_known)
                && plot.panels.iter().all(|panel| {
                    [&panel.x_title, &panel.y_title].into_iter().chain(&panel.title).all(message_known)
                        && panel.series.iter().all(|series| message_known(&series.name))
                })
        })
        && result
            .maps
            .iter()
            .all(|map| [&map.title, &map.row_title, &map.column_title, &map.key_title, &map.key].into_iter().all(message_known))
        && result.panels.iter().all(|plot| {
            [&plot.title, &plot.key].into_iter().all(message_known)
                && [&plot.x_title, &plot.color_title, &plot.size_title].into_iter().flatten().all(message_known)
                && plot.label_names.iter().all(message_known)
                && plot.panels.iter().all(|panel| message_known(&panel.y_title) && panel.title.as_ref().is_none_or(message_known))
        })
        && result.stress_plots.iter().all(|plot| {
            [&plot.title, &plot.x_title, &plot.y_title, &plot.key].into_iter().all(message_known)
                && plot.guides.iter().all(|guide| message_known(&guide.name))
                && plot.series.iter().all(|line| match &line.name {
                    CurveName::Message(name) => message_known(name),
                    CurveName::Text(_) => true,
                })
        })
        && result.readings.iter().all(message_known)
        && result.plain.iter().all(message_known)
        && result.details.iter().all(message_known)
        && result.glossary.iter().all(|(term, text)| message_known(term) && message_known(text))
}

/// The writer of a result's cells and messages, in one language and region.
struct Writer {
    say: Say,
    regional: Regional,
    decimals: f64,
}

impl Writer {
    /// A number in a format; `*` where there is none.
    fn number(&self, format: &str, value: Option<f64>) -> String {
        let Some(value) = value else { return "*".to_owned() };
        let regional = self.regional;
        let marked = |text: String| if comma(regional) { text.replace('.', ",") } else { text };
        match format {
            "count" | "number" | "typed" => marked(js::number_to_string(value)),
            "stat" => stat_text(Some(value), self.decimals + 1.0, regional),
            "data" => stat_text(Some(value), self.decimals, regional),
            "p" => tick(value, 3.0, regional),
            "df" if value.fract() == 0.0 => js::number_to_string(value),
            "df" => tick(value, 2.0, regional),
            "percent" => {
                let shown = marked(js::number_to_string(js::number(&js::to_precision(value * 100.0, 12))));
                format!("{shown}{}", if comma(regional) { " %" } else { "%" })
            }
            sig if sig.starts_with("sig") => {
                marked(js::number_to_string(js::number(&js::to_precision(value, sig[3..].parse().unwrap_or(6)))))
            }
            fixed if fixed.starts_with("fixed") => tick(value, fixed["fixed".len()..].parse().unwrap_or(2.0), regional),
            _ => marked(js::number_to_string(value)),
        }
    }

    /// A cell in its column's format.
    fn cell(&self, format: &str, cell: &Value) -> String {
        if let Some(inner) = format.strip_prefix("interval:") {
            let ends = cell.as_array().map(|ends| (ends.first().and_then(Value::as_f64), ends.get(1).and_then(Value::as_f64)));
            let present = |index: usize| cell.as_array().and_then(|ends| ends.get(index)).is_some_and(|end| !end.is_null());
            return match (ends, present(0), present(1)) {
                (Some((lower, upper)), true, true) => {
                    format!("({}{}{})", self.number(inner, lower), list_separator(self.regional), self.number(inner, upper))
                }
                (Some((lower, _)), true, false) => self.number(inner, lower),
                (Some((_, upper)), false, true) => self.number(inner, upper),
                _ => "*".to_owned(),
            };
        }
        match cell {
            Value::String(text) => text.clone(),
            Value::Object(_) => {
                serde_json::from_value::<TestMessage>(cell.clone()).map(|message| self.message(&message)).unwrap_or_default()
            }
            _ => self.number(format, cell.as_f64()),
        }
    }

    /// A message with its values filled in.
    fn message(&self, message: &TestMessage) -> String {
        let Some(text) = word(&message.key) else { return String::new() };
        let values: Vec<(String, String)> = message.values.iter().map(|(name, value)| (name.clone(), self.value(value))).collect();
        let vars: Vec<(&str, &str)> = values.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        self.say.v(text, &vars)
    }

    /// A message's value: a text, a nested message, or a number with its format.
    fn value(&self, value: &Value) -> String {
        match value {
            Value::String(text) => text.clone(),
            Value::Object(object) if object.contains_key("key") => {
                serde_json::from_value::<TestMessage>(value.clone()).map(|message| self.message(&message)).unwrap_or_default()
            }
            Value::Object(object) => {
                let format = object.get("f").and_then(Value::as_str).unwrap_or("number");
                self.cell(format, object.get("v").unwrap_or(&Value::Null))
            }
            _ => self.number("number", value.as_f64()),
        }
    }
}

/// A decision chart: its points against the center line and the decision limits, with the points
/// outside the limits drawn as alarms.
fn chart_view(writer: &Writer, chart: &TestChart) -> Option<ViewGraph> {
    let title = writer.message(&chart.title);
    let outside = |i: usize| match (chart.points[i], chart.lower[i], chart.upper[i]) {
        (Some(point), lower, upper) => lower.is_some_and(|lower| point < lower) || upper.is_some_and(|upper| point > upper),
        _ => false,
    };
    let say = |word: Localized| writer.say.t(word);
    let line = |word: Localized, values: &[Option<f64>]| {
        values.iter().rev().find_map(|value| *value).map(|value| format!("{}={}", say(word), writer.number("stat", Some(value))))
    };
    let tip = |i: usize, value: f64| format!("{}: {}", chart.labels[i], writer.number("stat", Some(value)));
    let width = chart.labels.len();
    let panel = ControlPanel {
        y_title: writer.message(&chart.y_title),
        values: chart.points.clone(),
        center: vec![Some(chart.center); width],
        ucl: chart.upper.clone(),
        lcl: chart.lower.clone(),
        failures: (0..width).map(|i| if outside(i) { vec![0.0] } else { Vec::new() }).collect(),
        labels: match &chart.lines {
            Some([upper, center, lower]) => {
                let named = |name: &TestMessage, values: &[Option<f64>]| {
                    values
                        .iter()
                        .rev()
                        .find_map(|value| *value)
                        .map(|value| format!("{}={}", writer.message(name), writer.number("stat", Some(value))))
                };
                LineLabels {
                    ucl: named(upper, &chart.upper),
                    center: named(center, &[Some(chart.center)]),
                    lcl: named(lower, &chart.lower),
                }
            }
            None => LineLabels {
                ucl: line(anomUpper, &chart.upper),
                center: line(anomCenter, &[Some(chart.center)]),
                lcl: line(anomLower, &chart.lower),
            },
        },
        tip: &tip,
        observations: None,
        levels: None,
    };
    let drawings = control_chart_panels(&ControlChartInput {
        title: title.clone(),
        subtitle: None,
        label: title.clone(),
        x_title: writer.message(&chart.x_title),
        panels: vec![panel],
        stages: Vec::new(),
        x_labels: Some(chart.labels.clone()),
        decimal: chart_decimal(writer.regional),
    });
    let drawing = stack_drawings(&drawings, &title)?;
    let key = chart.key.as_ref().map_or_else(|| say(anomKey).to_owned(), |key| writer.message(key));
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) })
}

/// A Pre-Control chart: the readings over their zones.
fn zones_view(writer: &Writer, chart: &ZonesChart) -> Option<ViewGraph> {
    let width = chart.values.len();
    if width == 0 || chart.zones.len() != width || chart.names.len() != 3 || chart.lines.len() != 4 {
        return None;
    }
    let title = writer.message(&chart.title);
    let y_title = writer.message(&chart.y_title);
    let names: Vec<String> = chart.names.iter().map(|name| writer.message(name)).collect();
    let line =
        |at: Option<f64>, k: usize| at.map(|at| (at, format!("{}={}", writer.message(&chart.lines[k]), writer.number("stat", Some(at)))));
    let zones: Vec<Option<ZoneKind>> = chart.zones.iter().map(|zone| zone.as_deref().and_then(ZoneKind::of)).collect();
    let tip = |i: usize| {
        let zone = match zones[i] {
            Some(ZoneKind::Green) => &names[0],
            Some(ZoneKind::Yellow) => &names[1],
            Some(ZoneKind::Red) => &names[2],
            None => "",
        };
        format!("{}: {} = {} ({zone})", i + 1, y_title, writer.number("stat", chart.values[i]))
    };
    let drawing = pre_control_drawing(&PreControlInput {
        title: title.clone(),
        x_title: writer.message(&chart.x_title),
        y_title: y_title.clone(),
        label: title.clone(),
        values: chart.values.clone(),
        zones: zones.clone(),
        lsl: line(chart.lsl, 0),
        lower_line: line(chart.lower_line, 1),
        upper_line: line(chart.upper_line, 2),
        usl: line(chart.usl, 3),
        zone_names: [names[0].clone(), names[1].clone(), names[2].clone()],
        qualified: chart.qualified.clone(),
        signals: chart.signals.clone(),
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&chart.key)) })
}

/// A correlogram: a spike at each lag with its limits.
fn correlogram_view(writer: &Writer, chart: &CorrelogramChart) -> Option<ViewGraph> {
    let width = chart.lags.len();
    if width == 0 || chart.values.len() != width || chart.limits.len() != width {
        return None;
    }
    let title = writer.message(&chart.title);
    let tip = |i: usize| {
        let number = |format: &str, value: Option<f64>| serde_json::json!({ "f": format, "v": value.filter(|v| v.is_finite()) });
        let values: Map<String, Value> = [
            ("lag".to_owned(), number("number", Some(chart.lags[i]))),
            ("value".to_owned(), number("fixed4", chart.values[i])),
            ("limit".to_owned(), number("fixed4", Some(chart.limits[i]))),
        ]
        .into_iter()
        .collect();
        writer.message(&TestMessage { key: "cgTip".to_owned(), values })
    };
    let drawing = correlogram_drawing(&CorrelogramInput {
        title: title.clone(),
        x_title: writer.message(&chart.x_title),
        y_title: writer.message(&chart.y_title),
        label: title.clone(),
        lags: chart.lags.clone(),
        values: chart.values.clone(),
        upper: chart.limits.clone(),
        lower: chart.limits.iter().map(|limit| -limit).collect(),
        limit_label: writer.message(&chart.limit_line),
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&chart.key)) })
}

/// A chart of clustered bars: a group of bars per category, a color per series, with a legend.
fn bars_view(writer: &Writer, bars: &TestBars) -> Option<ViewGraph> {
    let width = bars.categories.len();
    if width == 0 || bars.series.is_empty() || bars.series.iter().any(|line| line.values.len() != width) {
        return None;
    }
    let title = writer.message(&bars.title);
    let categories: Vec<String> = bars.categories.iter().map(|category| writer.message(category)).collect();
    let names: Vec<String> = bars.series.iter().map(|line| writer.message(&line.name)).collect();
    let values: Vec<Vec<Option<f64>>> = (0..width).map(|i| bars.series.iter().map(|line| line.values[i]).collect()).collect();
    let tips = (0..width)
        .map(|i| {
            names
                .iter()
                .zip(&bars.series)
                .map(|(name, line)| format!("{}, {name}: {}", categories[i], writer.number("sig6", line.values[i])))
                .collect()
        })
        .collect();
    let drawing = bar_chart_drawing(&BarChartInput {
        title: title.clone(),
        subtitle: None,
        label: title.clone(),
        x_title: None,
        y_title: writer.message(&bars.y_title),
        categories,
        series: Some(
            names
                .iter()
                .enumerate()
                .map(|(i, name)| BarSeriesInput { name: name.clone(), color: CATEGORY_FILLS[i % CATEGORY_FILLS.len()] })
                .collect(),
        ),
        legend_title: None,
        stacked: false,
        values,
        tips,
        texts: None,
        integer: false,
        decimal: chart_decimal(writer.regional),
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: None })
}

/// A plot of means: its panels stacked on one vertical axis, with the overall mean's line.
fn plot_view(writer: &Writer, plot: &MeansPlot) -> Option<ViewGraph> {
    let title = writer.message(&plot.title);
    let titles: Vec<String> = plot.panels.iter().map(|panel| writer.message(&panel.title)).collect();
    let tip = |_: usize, line: Option<&str>, level: &str, value: f64| match line {
        Some(line) => format!("{level}, {line}: {}", writer.number("stat", Some(value))),
        None => format!("{level}: {}", writer.number("stat", Some(value))),
    };
    let drawings = means_plot_panels(&MeansPlotInput {
        title: title.clone(),
        y_title: writer.message(&plot.y_title),
        label: title.clone(),
        reference: plot.reference.map(|at| (at, format!("{} = {}", writer.say.t(fpReference), writer.number("stat", Some(at))))),
        panels: plot
            .panels
            .iter()
            .zip(titles)
            .map(|(panel, title)| MeansPanelInput {
                title,
                x_title: writer.message(&panel.x_title),
                labels: panel.labels.clone(),
                lines: panel.series.iter().map(|line| MeansLineInput { name: line.name.clone(), values: line.values.clone() }).collect(),
            })
            .collect(),
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    let drawing = stack_drawings(&drawings, &title)?;
    let parts = if drawings.len() > 1 { drawings } else { Vec::new() };
    Some(ViewGraph { title, drawing, parts, key: None })
}

/// A chart of variation by nested or crossed factors (the multi-vari and variability charts): every
/// value in its slot, the lines of centers, the levels in rows under the axis, and the lower panel.
fn variation_view(writer: &Writer, plot: &VariationPlot) -> Option<ViewGraph> {
    if plot.slots == 0 || plot.rows.is_empty() {
        return None;
    }
    let title = writer.message(&plot.title);
    let reference = |at: Option<f64>, name: Option<&TestMessage>| {
        let name = name.map_or_else(|| writer.say.t(fpReference).to_string(), |name| writer.message(name));
        at.map(|at| (at, format!("{name} = {}", writer.number("stat", Some(at)))))
    };
    let lines = |lines: &[VariationLine]| -> Vec<VariationLineInput> {
        lines
            .iter()
            .map(|line| VariationLineInput {
                name: line.name.as_ref().map(|name| writer.message(name)).unwrap_or_default(),
                xs: line.xs.clone(),
                ys: line.ys.clone(),
                color: line.color,
                dashed: line.dashed,
                marks: line.marks,
            })
            .collect()
    };
    // A slot's tooltip: its labels from the outermost factor in, and the value.
    let names: Vec<String> = (0..plot.slots)
        .map(|slot| {
            let labels = plot.rows.iter().rev().filter_map(|row| row.labels.iter().find(|span| span.from <= slot && slot <= span.to));
            labels.map(|span| span.text.clone()).collect::<Vec<_>>().join(" · ")
        })
        .collect();
    let tip = |slot: usize, value: f64| format!("{}: {}", names.get(slot).map_or("", String::as_str), writer.number("stat", Some(value)));
    let panel = |y_title: &TestMessage, line_set: &[VariationLine], at: Option<f64>, name: Option<&TestMessage>| VariationPanelInput {
        y_title: writer.message(y_title),
        lines: lines(line_set),
        reference: reference(at, name),
    };
    let drawings = variation_plot_panels(&VariationPlotInput {
        title: title.clone(),
        label: title.clone(),
        slots: plot.slots,
        rows: plot
            .rows
            .iter()
            .map(|row| LevelRowInput {
                name: row.name.clone(),
                labels: row.labels.iter().map(|span| SpanInput { text: span.text.clone(), from: span.from, to: span.to }).collect(),
            })
            .collect(),
        points: plot.points.clone(),
        upper: panel(&plot.y_title, &plot.lines, plot.reference, plot.reference_name.as_ref()),
        lower: plot
            .lower
            .as_ref()
            .map(|lower: &VariationPanel| panel(&lower.y_title, &lower.lines, lower.reference, lower.reference_name.as_ref())),
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    let drawing = stack_drawings(&drawings, &title)?;
    let parts = if drawings.len() > 1 { drawings } else { Vec::new() };
    Some(ViewGraph { title, drawing, parts, key: None })
}

/// A plot of curves (power curves, a gage's bias against its references, a type 1 study's
/// readings), with the table's points marked.
fn curve_view(writer: &Writer, curve: &CurvePlot) -> Option<ViewGraph> {
    let title = writer.message(&curve.title);
    let (x_title, y_title) = (writer.message(&curve.x_title), writer.message(&curve.y_title));
    let y_format = if curve.fit_y { "sig6" } else { "fixed4" };
    let tip = |x: f64, y: f64| format!("{x_title} = {}, {y_title} = {}", writer.number("sig6", Some(x)), writer.number(y_format, Some(y)));
    let reference = curve.reference.map(|at| {
        let name = curve.reference_name.as_ref().map(|name| writer.message(name)).unwrap_or_default();
        let value = writer.number("sig6", Some(at));
        (at, if name.is_empty() { value } else { format!("{name} = {value}") })
    });
    let drawing = power_curve_drawing(&PowerCurveInput {
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: y_title.clone(),
        label: title.clone(),
        lines: curve
            .series
            .iter()
            .map(|line| CurveLineInput {
                name: match &line.name {
                    CurveName::Text(name) => name.clone(),
                    CurveName::Message(name) => writer.message(name),
                },
                xs: line.xs.clone(),
                ys: line.ys.clone(),
                dashed: line.dashed,
                color: line.color,
            })
            .collect(),
        marks: curve.marks.clone(),
        fit_y: curve.fit_y,
        reference,
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    let key = match &curve.key {
        Some(key) => writer.message(key),
        None => writer.say.t(pwCurveKey).to_owned(),
    };
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) })
}

/// A graph of life data: the share still running, the probability plot or the hazard, a panel or
/// several.
fn life_view(writer: &Writer, plot: &LifePlot) -> Option<ViewGraph> {
    let title = writer.message(&plot.title);
    let panels = plot
        .panels
        .iter()
        .map(|panel| {
            let series = panel.series.iter().map(|series| LifeSeries {
                name: writer.message(&series.name),
                color: series.color,
                points: series.points.clone(),
                steps: series.steps.clone(),
                running: series.running.clone(),
                line: series.line.as_ref().map(|line| LifeLine {
                    at: line.at.clone(),
                    value: line.value.clone(),
                    lower: line.lower.clone(),
                    upper: line.upper.clone(),
                }),
                dashed: false,
            });
            Some(LifePanel {
                title: panel.title.as_ref().map(|title| writer.message(title)),
                x_title: writer.message(&panel.x_title),
                y_title: writer.message(&panel.y_title),
                scale: LifeScale::from_id(&panel.scale)?,
                log: panel.log,
                series: series.collect(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let tip = |name: &str, time: f64, percent: f64| {
        let at = format!("{}: {}%", writer.number("sig6", Some(time)), writer.number("sig4", Some(percent)));
        if name.is_empty() { at } else { format!("{name}, {at}") }
    };
    let drawing = life_plot_drawing(&LifePlotInput {
        title: title.clone(),
        label: title.clone(),
        panels,
        tip: &tip,
        decimal: chart_decimal(writer.regional),
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) })
}

/// A stress plot (P11).
fn stress_view(writer: &Writer, plot: &StressPlot) -> Option<ViewGraph> {
    let title = writer.message(&plot.title);
    let (x_title, y_title) = (writer.message(&plot.x_title), writer.message(&plot.y_title));
    let tip = |x: f64, y: f64| format!("{x_title} = {}, {y_title} = {}", writer.number("sig6", Some(x)), writer.number("sig6", Some(y)));
    let series = plot
        .series
        .iter()
        .map(|line| {
            let limits = |limits: &Vec<Option<f64>>| if limits.len() == line.xs.len() { limits.clone() } else { Vec::new() };
            StressSeries {
                name: match &line.name {
                    CurveName::Text(name) => name.clone(),
                    CurveName::Message(name) => writer.message(name),
                },
                mark: match line.mark.as_str() {
                    "line" => StressMark::Line,
                    "dashed" => StressMark::Dashed,
                    "open" => StressMark::Open,
                    _ => StressMark::Points,
                },
                color: line.color,
                xs: line.xs.clone(),
                ys: line.ys.clone(),
                lower: limits(&line.lower),
                upper: limits(&line.upper),
            }
        })
        .collect();
    let drawing = stress_plot_drawing(&StressPlotInput {
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: y_title.clone(),
        label: title.clone(),
        x: StressScale::named(&plot.x)?,
        y: StressScale::named(&plot.y)?,
        series,
        guides: plot.guides.iter().map(|guide| (guide.at, writer.message(&guide.name))).collect(),
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) })
}

/// An effects plot: the Pareto chart, or the normal or half-normal plot, of a factorial design's effects.
fn effects_view(writer: &Writer, plot: &EffectsPlot) -> Option<ViewGraph> {
    let m = plot.labels.len();
    let kind = match plot.kind.as_str() {
        "pareto" => EffectsKind::Pareto,
        "normal" => EffectsKind::Normal,
        "halfNormal" => EffectsKind::HalfNormal,
        _ => return None,
    };
    if m == 0 || plot.values.len() != m || plot.significant.len() != m || (kind != EffectsKind::Pareto && plot.scores.len() != m) {
        return None;
    }
    let title = writer.message(&plot.title);
    let x_title = writer.message(&plot.x_title);
    let tip = |i: usize| {
        let mark = if plot.significant[i] { format!(" ({})", writer.say.t(dfSignificant)) } else { String::new() };
        format!("{}: {} = {}{mark}", plot.labels[i], x_title, writer.number("sig6", Some(plot.values[i])))
    };
    let reference = plot.reference.map(|at| {
        let name = plot.reference_name.as_ref().map(|name| writer.message(name)).unwrap_or_default();
        let value = writer.number("sig4", Some(at));
        (at, if name.is_empty() { value } else { format!("{name} = {value}") })
    });
    let drawing = effects_drawing(&EffectsInput {
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: writer.message(&plot.y_title),
        label: title.clone(),
        kind,
        labels: plot.labels.clone(),
        values: plot.values.clone(),
        scores: plot.scores.clone(),
        significant: plot.significant.clone(),
        reference,
        scale: plot.scale,
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) })
}

/// A contour plot, 3D surface plot or 3D wireframe plot of a grid of Z over X and Y.
fn surface_view(writer: &Writer, plot: &SurfacePlot) -> Option<ViewGraph> {
    let kind = match plot.kind.as_str() {
        "contour" => SurfaceKind::Contour,
        "surface" => SurfaceKind::Surface,
        "wireframe" => SurfaceKind::Wireframe,
        _ => return None,
    };
    let (nx, ny) = (plot.xs.len(), plot.ys.len());
    if nx < 2 || ny < 2 || plot.z.len() != ny || plot.z.iter().any(|row| row.len() != nx || row.iter().any(|v| !v.is_finite())) {
        return None;
    }
    let title = writer.message(&plot.title);
    let (x_title, y_title, z_title) = (writer.message(&plot.x_title), writer.message(&plot.y_title), writer.message(&plot.z_title));
    let tip = |k: usize| {
        let p = plot.points[k];
        let n = |v: f64| writer.number("sig6", Some(v));
        format!("{x_title} = {}, {y_title} = {}, {z_title} = {}", n(p[0]), n(p[1]), n(p[2]))
    };
    let drawing = surface_drawing(&SurfaceChartInput {
        kind,
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: y_title.clone(),
        z_title: z_title.clone(),
        label: title.clone(),
        xs: &plot.xs,
        ys: &plot.ys,
        z: &plot.z,
        levels: &plot.levels,
        points: &plot.points,
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) })
}

/// The concentration chart's map: the grid's cells shaded by their counts.
fn heatmap_view(writer: &Writer, plot: &HeatmapPlot) -> Option<ViewGraph> {
    let (nx, ny) = (plot.x_edges.len(), plot.y_edges.len());
    if nx < 2 || ny < 2 || plot.counts.len() + 1 != ny || plot.counts.iter().any(|row| row.len() + 1 != nx) {
        return None;
    }
    let title = writer.message(&plot.title);
    let (x_title, y_title, key_title) = (writer.message(&plot.x_title), writer.message(&plot.y_title), writer.message(&plot.key_title));
    let tip = |i: usize, j: usize| {
        let n = |v: f64| writer.number("sig6", Some(v));
        format!(
            "{x_title} {} – {}, {y_title} {} – {}: {key_title} {}",
            n(plot.x_edges[i]),
            n(plot.x_edges[i + 1]),
            n(plot.y_edges[j]),
            n(plot.y_edges[j + 1]),
            js::number_to_string(plot.counts[j][i])
        )
    };
    let drawing = crate::charts::heatmap::heatmap_drawing(&crate::charts::heatmap::HeatmapInput {
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: y_title.clone(),
        key_title: key_title.clone(),
        label: title.clone(),
        x_edges: &plot.x_edges,
        y_edges: &plot.y_edges,
        counts: &plot.counts,
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    });
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) })
}

/// A heatmap of categories or a correlogram: each cell in its band's color, with its value.
fn map_view(writer: &Writer, map: &CategoryMap) -> Option<ViewGraph> {
    let (nr, nc) = (map.rows.len(), map.columns.len());
    fn fits<T>(grid: &[Vec<T>], nr: usize, nc: usize) -> bool {
        grid.len() == nr && grid.iter().all(|row| row.len() == nc)
    }
    if !fits(&map.values, nr, nc)
        || !map.counts.as_ref().is_none_or(|grid| fits(grid, nr, nc))
        || !map.p.as_ref().is_none_or(|grid| fits(grid, nr, nc))
        || ![&map.bold, &map.dots].into_iter().flatten().all(|grid| fits(grid, nr, nc))
    {
        return None;
    }
    let title = writer.message(&map.title);
    let (row_title, column_title, key_title) =
        (writer.message(&map.row_title), writer.message(&map.column_title), writer.message(&map.key_title));
    let written = |value: f64| writer.number(&map.format, Some(value)).replace('-', "\u{2212}");
    let bands = band_names(writer, &map.breaks, || map.values.iter().flatten().flatten().next().map_or_else(String::new, |v| written(*v)));
    let marked = |grid: &Option<Vec<Vec<bool>>>, i: usize, j: usize| grid.as_ref().is_some_and(|grid| grid[i][j]);
    let said = |i: usize, j: usize| {
        let mut said = match map.values[i][j] {
            Some(value) => format!("{key_title} {}", written(value)),
            None => writer.say.t(crate::views::plain::heatmap::hmEmptyCell).to_owned(),
        };
        if let Some(counts) = &map.counts {
            said.push_str(&format!(", N = {}", js::number_to_string(counts[i][j])));
        }
        if let Some(p) = map.p.as_ref().and_then(|p| p[i][j]) {
            said.push_str(&format!(", p = {}", writer.number(if p > 0.0 && p < 0.001 { "sig2" } else { "p" }, Some(p))));
        }
        said
    };
    let drawing = if map.kind == "table" {
        let cells = (0..nr)
            .map(|i| {
                (0..nc)
                    .map(|j| MapCell {
                        value: map.values[i][j],
                        text: map.values[i][j].filter(|_| map.show).map(written).unwrap_or_default(),
                        bold: marked(&map.bold, i, j),
                        dotted: marked(&map.dots, i, j),
                        tip: Some(format!("{row_title} {}, {column_title} {}: {}", map.rows[i], map.columns[j], said(i, j))),
                        blank: false,
                    })
                    .collect()
            })
            .collect();
        category_map_drawing(&CategoryMapInput {
            title: title.clone(),
            label: title.clone(),
            row_title: row_title.clone(),
            column_title: column_title.clone(),
            key_title: key_title.clone(),
            rows: &map.rows,
            columns: &map.columns,
            cells,
            breaks: &map.breaks,
            diverging: map.diverging,
            bands,
        })?
    } else {
        correlation_map_drawing(&CorrelationMapInput {
            title: title.clone(),
            label: title.clone(),
            key_title: key_title.clone(),
            names: &map.rows,
            r: &map.values,
            triangle: map.kind == "triangle",
            bands,
            text: &|r| if map.show { written(r) } else { String::new() },
            bold: &|i, j| marked(&map.bold, i, j),
            dotted: &|i, j| marked(&map.dots, i, j),
            tip: &|i, j| format!("{} – {}: {}", map.rows[i], map.columns[j], said(i, j)),
        })?
    };
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&map.key)) })
}

/// A chart's own words with values already written.
fn say(writer: &Writer, key: &str, values: &[(&str, String)]) -> String {
    writer.message(&TestMessage {
        key: key.to_owned(),
        values: values.iter().map(|(name, value)| ((*name).to_owned(), Value::String(value.clone()))).collect(),
    })
}

/// A parallel coordinates plot (P10): each row a line across the axes.
fn parallel_view(writer: &Writer, plot: &ParallelPlot) -> ViewGraph {
    use crate::charts::parallel::{ParallelAxis, ParallelInput, ParallelLine, parallel_drawing};
    let title = writer.message(&plot.title);
    let end = |v: f64| writer.number("sig6", Some(v));
    let drawing = parallel_drawing(&ParallelInput {
        title: title.clone(),
        label: title.clone(),
        axes: plot.axes.iter().map(|axis| ParallelAxis { name: axis.name.clone(), top: end(axis.top), bottom: end(axis.bottom) }).collect(),
        lines: plot
            .lines
            .iter()
            .map(|line| {
                let row = ("row", js::number_to_string(line.row));
                let tip = match plot.groups.get(line.group) {
                    Some(group) => say(writer, "paxRowTipGroup", &[row, ("group", group.clone())]),
                    None => say(writer, "paxRowTip", &[row]),
                };
                ParallelLine { group: line.group, at: line.at.clone(), tip: Some(tip) }
            })
            .collect(),
        group_title: plot.group_title.clone(),
        groups: plot.groups.clone(),
        top: plot.top,
    });
    ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) }
}

/// A binned scatterplot (P10).
fn binned_view(writer: &Writer, plot: &BinnedPlot) -> ViewGraph {
    let title = writer.message(&plot.title);
    let (x_title, y_title) = (writer.message(&plot.x_title), writer.message(&plot.y_title));
    let n = |v: f64| writer.number("sig6", Some(v));
    let names = [("x", x_title.clone()), ("y", y_title.clone())];
    let tip = |k: usize| {
        let (x, y, count) = plot.cells[k];
        let mut values = names.to_vec();
        values.push(("count", js::number_to_string(count)));
        if plot.hexagons {
            values.extend([("cx", n(x)), ("cy", n(y))]);
            return say(writer, "bspHexTip", &values);
        }
        let (w, h) = (plot.x_width / 2.0, plot.y_width / 2.0);
        values.extend([("from", n(x - w)), ("to", n(x + w)), ("low", n(y - h)), ("high", n(y + h))]);
        say(writer, "bspBinTip", &values)
    };
    let mean_tip = |k: usize| {
        let mut values = names.to_vec();
        values.extend([("cx", n(plot.means[k].0)), ("mean", writer.number("sig4", Some(plot.means[k].1)))]);
        say(writer, "bspMeanTip", &values)
    };
    let drawing = crate::charts::binned::binned_drawing(&crate::charts::binned::BinnedInput {
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: y_title.clone(),
        key_title: writer.message(&plot.key_title),
        label: title.clone(),
        hexagons: plot.hexagons,
        log: plot.log,
        x_width: plot.x_width,
        y_width: plot.y_width,
        cells: &plot.cells,
        line: plot.line,
        means: &plot.means,
        decimal: chart_decimal(writer.regional),
        tip: &tip,
        mean_tip: &mean_tip,
    });
    ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) }
}

/// A wafer plot (P10): each wafer's sites or dies at their places.
fn wafer_view(writer: &Writer, plot: &WaferPlot) -> ViewGraph {
    use crate::charts::wafer::{WaferColors, WaferInput, WaferPanel, WaferSite, wafer_drawing};
    let title = writer.message(&plot.title);
    let colors = match (plot.kind.as_str(), plot.target) {
        ("codes", _) => WaferColors::Codes { names: plot.codes.clone(), passes: plot.passes.clone(), other: say(writer, "wfOther", &[]) },
        ("diverging", Some(target)) => WaferColors::Diverging { target, reach: (target - plot.low).abs().max((plot.high - target).abs()) },
        _ => WaferColors::Sequential { low: plot.low, high: plot.high },
    };
    // The key's steps are written to two digits of a step.
    let step = match &colors {
        WaferColors::Diverging { reach, .. } => 2.0 * reach / 7.0,
        _ => (plot.high - plot.low) / 7.0,
    };
    let digits = if step > 0.0 { 1.0 - step.log10().floor() } else { 0.0 };
    let number = |v: f64| {
        if (0.0..=9.0).contains(&digits.max(0.0)) && v.abs() < 1e9 {
            writer.number(&format!("fixed{}", digits.max(0.0)), Some(v))
        } else {
            writer.number("sig4", Some(v))
        }
    };
    let place = |v: f64| writer.number("sig4", Some(v));
    let panels = plot
        .maps
        .iter()
        .map(|map| WaferPanel {
            name: map.name.clone(),
            sites: map
                .sites
                .iter()
                .map(|&(x, y, value, code, excluded)| {
                    let shown = writer.number(&plot.format, Some(value));
                    let text = match code.and_then(|code| plot.codes.get(code)) {
                        Some(code) => code.clone(),
                        None if plot.kind == "codes" => format!("{shown}%"),
                        None => shown.clone(),
                    };
                    let told = match code {
                        None if plot.kind == "codes" => say(writer, "wfPercentPass", &[("value", shown)]),
                        _ => text.clone(),
                    };
                    let tip = say(
                        writer,
                        if excluded { "wfSiteTipOut" } else { "wfSiteTip" },
                        &[("x", place(x)), ("y", place(y)), ("value", told)],
                    );
                    WaferSite { x, y, value, text, code, excluded, tip }
                })
                .collect(),
            shading: &map.shading,
        })
        .collect();
    let drawing = wafer_drawing(&WaferInput {
        title: title.clone(),
        label: title.clone(),
        key_title: writer.message(&plot.key_title),
        diameter: plot.diameter,
        exclusion: plot.exclusion,
        notch: plot.notch.clone(),
        colors,
        panels,
        number: &number,
    });
    ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) }
}

/// A map of points (P11): each set in its color, a tip on every point.
fn point_map_view(writer: &Writer, map: &PointMap) -> ViewGraph {
    use crate::charts::point_map::{MapSet, PointMapInput, point_map_drawing};
    let title = writer.message(&map.title);
    let (x_title, y_title) = (writer.message(&map.x_title), writer.message(&map.y_title));
    let (x_title_in, y_title_in) = (&x_title, &y_title);
    let sets = map
        .sets
        .iter()
        .map(|set| {
            let name = match &set.name {
                CurveName::Text(name) => name.clone(),
                CurveName::Message(name) => writer.message(name),
            };
            let of = name.clone();
            let tip = move |i: usize| {
                let (x, y) = set.points[i];
                let point = match (&set.names, &set.rows) {
                    (Some(names), _) => format!("{of}, {}", names[i]),
                    (_, Some(rows)) => format!("{of}, {}", say(writer, "pmRow", &[("row", js::number_to_string(rows[i]))])),
                    _ => of.clone(),
                };
                format!("{point}: {x_title_in} = {}, {y_title_in} = {}", writer.number("sig4", Some(x)), writer.number("sig4", Some(y)))
            };
            MapSet { name, points: &set.points, names: set.names.as_deref(), tip: Box::new(tip) }
        })
        .collect();
    let drawing = point_map_drawing(&PointMapInput {
        title: title.clone(),
        x_title: x_title.clone(),
        y_title: y_title.clone(),
        sets,
        square: map.square,
        zero_lines: !map.diagonal,
        diagonal: map.diagonal,
        decimal: chart_decimal(writer.regional),
    });
    ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&map.key)) }
}

/// A decision tree's outline (P12).
fn outline_view(writer: &Writer, outline: &Outline) -> ViewGraph {
    use crate::charts::decision_tree::{NodeBar, OutlineInput, OutlineNode, outline_drawing};
    let title = writer.message(&outline.title);
    let nodes: Vec<OutlineNode> = outline
        .nodes
        .iter()
        .map(|node| {
            let (test, says) = (writer.message(&node.test), writer.message(&node.says));
            // The classes' shares in words, the largest first.
            let mut shares: Vec<(&String, f64)> =
                node.shares.iter().flat_map(|shares| outline.classes.iter().zip(shares.iter().copied())).collect();
            shares.sort_by(|a, b| b.1.total_cmp(&a.1));
            let shares: Vec<String> = shares
                .iter()
                .filter(|(_, share)| *share > 0.0)
                .map(|(class, share)| format!("{class} {}%", writer.number("fixed1", Some(100.0 * share))))
                .collect();
            let tip = if shares.is_empty() { format!("{test}. {says}") } else { format!("{test}. {says} ({})", shares.join(", ")) };
            let bar = match &node.shares {
                Some(shares) => NodeBar::Shares(shares.clone()),
                None => NodeBar::At(node.at.unwrap_or(0.5)),
            };
            let note = node.note.as_ref().map(|note| writer.message(note)).unwrap_or_default();
            OutlineNode { parent: node.parent, test, says, note, tip, leaf: node.leaf, bar }
        })
        .collect();
    let (drawing, parts) =
        outline_drawing(&OutlineInput { title: title.clone(), label: title.clone(), classes: &outline.classes, nodes: &nodes });
    ViewGraph { title, drawing, parts, key: Some(writer.message(&outline.key)) }
}

/// The Graph builder's picture alone, in its words: what the app draws while a graph is built.
pub fn builder_graph(plot: &BuilderPlot, regional: Regional, lang: Lang) -> Option<ViewGraph> {
    builder_view(&Writer { say: Say(lang), regional, decimals: 0.0 }, plot)
}

/// The Graph builder's picture: its panels, with a tip on every mark. A map in one panel is drawn as
/// the heatmap's, with its key beside it.
fn builder_view(writer: &Writer, plot: &BuilderPlot) -> Option<ViewGraph> {
    use crate::charts::panels::{Mark, PanelGroup, PanelInput, PanelsInput, panels_drawing};
    use crate::views::plain::graph_builder as words;
    // P12: model comparison. Labels given as messages are written in the reader's language.
    if !plot.label_names.is_empty() {
        let labels = plot.label_names.iter().map(|name| writer.message(name)).collect();
        return builder_view(writer, &BuilderPlot { labels, label_names: Vec::new(), ..plot.clone() });
    }
    let title = writer.message(&plot.title);
    let maybe = |message: &Option<TestMessage>| message.as_ref().map(|message| writer.message(message)).unwrap_or_default();
    let (mut x_title, color_title) = (maybe(&plot.x_title), maybe(&plot.color_title));
    if x_title.is_empty() && plot.labels.is_empty() && !matches!(plot.kind.as_str(), "histogram" | "scatter" | "series" | "dotplot") {
        x_title.clone_from(&color_title);
    }
    let titles: Vec<String> = plot.panels.iter().map(|panel| maybe(&panel.title)).collect();
    let y_titles: Vec<String> = plot.panels.iter().map(|panel| writer.message(&panel.y_title)).collect();
    // A group by its panel, X label and color.
    let name = |at: usize, group: &PanelGroup| {
        let x = group.x.and_then(|x| plot.labels.get(x)).map(String::as_str);
        let color = group.color.and_then(|color| plot.colors.get(color)).map(String::as_str);
        let parts: Vec<&str> = [Some(titles[at].as_str()), x, color].into_iter().flatten().filter(|part| !part.is_empty()).collect();
        if parts.is_empty() { y_titles[at].clone() } else { parts.join(", ") }
    };
    let data = |value: Option<f64>| writer.number("number", value);
    let tip = |at: usize, group: &PanelGroup, mark: Mark| {
        let panel = &plot.panels[at];
        let own = name(at, group);
        let shown = |value: Option<f64>| writer.number(&panel.format, value);
        let n = data(Some(group.n));
        match mark {
            Mark::Value(value) => format!("{own}: {}", data(Some(value))),
            Mark::Mean => writer.say.v(words::gbTipN, &[("group", &own), ("value", &shown(group.mean)), ("n", &n)]),
            Mark::Line => match group.line {
                Some(line) => writer.say.v(
                    words::gbTipLine,
                    &[
                        ("group", &own),
                        ("y", &y_titles[at]),
                        ("intercept", &writer.number("sig5", Some(line.intercept))),
                        ("sign", if line.slope < 0.0 { "\u{2212}" } else { "+" }),
                        ("slope", &writer.number("sig4", Some(line.slope.abs()))),
                        ("x", &x_title),
                    ],
                ),
                None => own,
            },
            Mark::Bar(i) => {
                let count = data(group.counts.get(i).copied());
                let (from, to) = if plot.kind == "histogram" {
                    (panel.edges.get(i).copied(), panel.edges.get(i + 1).copied())
                } else {
                    let center = group.centers.get(i).copied();
                    (center, None)
                };
                match to {
                    Some(_) => writer.say.v(
                        words::gbTipBar,
                        &[("group", &own), ("n", &count), ("from", &writer.number("sig6", from)), ("to", &writer.number("sig6", to))],
                    ),
                    None => format!("{own}: {} × {count}", writer.number("sig6", from)),
                }
            }
            Mark::Point(i) => {
                let point = group.points.get(i);
                let at_axis = |i: usize| point.and_then(|point| point.get(i)).copied().flatten();
                if plot.kind == "series" {
                    format!("{own}: {} ({})", data(at_axis(1)), data(at_axis(0)))
                } else {
                    let size = at_axis(2).map(|size| format!(", {} {}", maybe(&plot.size_title), data(Some(size)))).unwrap_or_default();
                    let own = if plot.colors.is_empty() && titles[at].is_empty() { String::new() } else { format!("{own}: ") };
                    format!("{own}{x_title} {}, {} {}{size}", data(at_axis(0)), y_titles[at], data(at_axis(1)))
                }
            }
            Mark::Group => match plot.kind.as_str() {
                "histogram" => writer.say.v(words::gbTipCount, &[("group", &own), ("n", &n)]),
                "boxplot" => writer.say.v(
                    words::gbTipBox,
                    &[("group", &own), ("q1", &shown(group.q1)), ("median", &shown(group.median)), ("q3", &shown(group.q3)), ("n", &n)],
                ),
                "interval" if group.low.is_some() => writer.say.v(
                    words::gbTipInterval,
                    &[("group", &own), ("mean", &shown(group.mean)), ("low", &shown(group.low)), ("high", &shown(group.high)), ("n", &n)],
                ),
                "interval" => writer.say.v(words::gbTipN, &[("group", &own), ("value", &shown(group.mean)), ("n", &n)]),
                "series" => own,
                _ => writer.say.v(words::gbTipN, &[("group", &own), ("value", &shown(group.value)), ("n", &n)]),
            },
        }
    };
    let text = |at: usize, value: f64| writer.number(&plot.panels[at].format, Some(value)).replace('-', "\u{2212}");
    let key = |per_dot: f64| {
        let mut said = vec![writer.message(&plot.key)];
        if plot.kind == "dotplot" && per_dot > 1.0 {
            let width = writer.number("sig6", plot.panels.first().map(|panel| panel.width));
            said = vec![writer.say.v(super::result_strings::dotKeyMany, &[("width", &width), ("n", &data(Some(per_dot)))])];
        }
        if plot.means && matches!(plot.kind.as_str(), "boxplot" | "individual" | "dotplot") {
            said.push(writer.say.t(words::gbMeanMark));
        }
        if plot.size_title.is_some() {
            said.push(writer.say.v(words::gbSizeKey, &[("name", &maybe(&plot.size_title))]));
        }
        said.join(" ")
    };
    if let ("map", [panel]) = (plot.kind.as_str(), plot.panels.as_slice()) {
        let mut cells = vec![vec![MapCell::default(); plot.labels.len()]; plot.colors.len()];
        for group in &panel.groups {
            if let (Some(x), Some(color)) = (group.x, group.color)
                && let Some(cell) = cells.get_mut(color).and_then(|row| row.get_mut(x))
            {
                *cell = MapCell {
                    value: group.value,
                    text: group.value.map(|value| text(0, value)).unwrap_or_default(),
                    tip: Some(tip(0, group, Mark::Group)),
                    ..MapCell::default()
                };
            }
        }
        let bands =
            band_names(writer, &panel.breaks, || panel.groups.iter().find_map(|group| group.value).map_or(String::new(), |v| text(0, v)));
        let drawing = category_map_drawing(&CategoryMapInput {
            title: title.clone(),
            label: title.clone(),
            row_title: color_title,
            column_title: x_title.clone(),
            key_title: y_titles[0].clone(),
            rows: &plot.colors,
            columns: &plot.labels,
            cells,
            breaks: &panel.breaks,
            diverging: false,
            bands,
        })?;
        return Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key(1.0)) });
    }
    let ticks = plot
        .ticks
        .as_ref()
        .map(|ticks| ticks.iter().map(|(at, label)| crate::charts::axes::Tick { at: *at, label: label.clone() }).collect::<Vec<_>>());
    let (drawing, per_dot) = panels_drawing(&PanelsInput {
        kind: &plot.kind,
        title: title.clone(),
        label: title.clone(),
        x_title: x_title.clone(),
        color_title,
        labels: &plot.labels,
        colors: &plot.colors,
        count_title: writer.say.t(words::gbValues),
        shared: plot.shared,
        connect: plot.connect,
        means: plot.means,
        fit: plot.fit,
        decimal: chart_decimal(writer.regional),
        length: plot.length,
        ticks,
        panels: plot
            .panels
            .iter()
            .zip(&y_titles)
            .zip(&titles)
            .map(|((panel, y_title), title)| PanelInput {
                title: Some(title.clone()).filter(|title| !title.is_empty()),
                y_title: y_title.clone(),
                y: panel.y,
                edges: &panel.edges,
                width: panel.width,
                breaks: &panel.breaks,
                groups: &panel.groups,
            })
            .collect(),
        text: &text,
        tip: &tip,
    })?;
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key(per_dot)) })
}

/// A map's bands by their ranges: below the first break, from each to the next and from the last up;
/// `one` writes the only value when there is no break.
fn band_names(writer: &Writer, breaks: &[f64], one: impl Fn() -> String) -> Vec<String> {
    let edge = |value: f64| writer.number("sig6", Some(value)).replace('-', "\u{2212}");
    let range = |from: String, to: String| writer.say.v(crate::views::plain::heatmap::hmBand, &[("from", &from), ("to", &to)]);
    match (breaks.first(), breaks.last()) {
        (Some(first), Some(last)) => std::iter::once(format!("< {}", edge(*first)))
            .chain(breaks.windows(2).map(|w| range(edge(w[0]), edge(w[1]))))
            .chain(std::iter::once(format!("≥ {}", edge(*last))))
            .collect(),
        _ => vec![one()],
    }
}

/// A dendrogram: each join a bracket at its distance, the final clusters in their colors.
fn dendrogram_view(writer: &Writer, plot: &DendrogramPlot) -> Option<ViewGraph> {
    let title = writer.message(&plot.title);
    let y_title = writer.message(&plot.y_title);
    let tip = |i: usize| {
        let (left, right, height) = plot.joins[i];
        let say = |key: &str, values: &[(&str, String)]| {
            writer.message(&TestMessage {
                key: key.to_owned(),
                values: values.iter().map(|(name, value)| ((*name).to_owned(), Value::String(value.clone()))).collect(),
            })
        };
        let name = |node: usize| {
            plot.labels.get(node).cloned().unwrap_or_else(|| say("clJoinNode", &[("step", (node - plot.labels.len() + 1).to_string())]))
        };
        say("clJoinTip", &[("left", name(left)), ("right", name(right)), ("height", writer.number("sig6", Some(height)))])
    };
    let groups = if plot.groups.len() == plot.labels.len() { plot.groups.as_slice() } else { &[] };
    let drawing = crate::charts::dendrogram::dendrogram_drawing(&crate::charts::dendrogram::DendrogramInput {
        title: title.clone(),
        y_title,
        label: title.clone(),
        labels: &plot.labels,
        joins: &plot.joins,
        groups,
        cut: plot.cut,
        decimal: chart_decimal(writer.regional),
        tip: &tip,
    })?;
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&plot.key)) })
}

/// Probability plots up to four to a graph, each on its distribution's own scale.
fn fits_view(writer: &Writer, graph: &FitPanels) -> ViewGraph {
    use crate::charts::fit_panels::{FitPanelsInput, FitPlotInput, fit_panels_drawing};
    let title = writer.message(&graph.title);
    let tip = |name: &str, value: f64, share: f64| {
        writer.message(&TestMessage {
            key: "diPointTip".to_owned(),
            values: [
                ("name", name.to_owned()),
                ("value", writer.number("sig6", Some(value))),
                ("percent", writer.number("fixed1", Some(share))),
            ]
            .into_iter()
            .map(|(key, text)| (key.to_owned(), Value::String(text)))
            .collect(),
        })
    };
    let drawing = fit_panels_drawing(&FitPanelsInput {
        title: title.clone(),
        label: title.clone(),
        y_title: writer.message(&graph.y_title),
        plots: graph
            .plots
            .iter()
            .map(|plot| FitPlotInput {
                title: writer.message(&plot.title),
                note: writer.message(&plot.note),
                x_title: writer.message(&plot.x_title),
                log_x: plot.log,
                xs: plot.xs.clone(),
                scores: plot.scores.clone(),
                heights: plot.heights.clone(),
                line: plot.line.clone(),
                lower: plot.lower.clone(),
                upper: plot.upper.clone(),
                ticks: plot.ticks.clone(),
            })
            .collect(),
        shares: &graph.shares,
        tip: &tip,
        decimal: chart_decimal(writer.regional),
    });
    ViewGraph { title, drawing, parts: Vec::new(), key: Some(writer.message(&graph.key)) }
}

/// A histogram of resampled statistics, with a dashed line at each named value.
fn histogram_view(writer: &Writer, histogram: &TestHistogram) -> Option<ViewGraph> {
    if histogram.edges.len() < 2 || histogram.counts.len() + 1 != histogram.edges.len() {
        return None;
    }
    let title = writer.message(&histogram.title);
    let tip = |low: f64, high: f64, count: f64| {
        writer.say.v(
            rsBarTip,
            &[
                ("low", &writer.number("sig6", Some(low))),
                ("high", &writer.number("sig6", Some(high))),
                ("count", &js::number_to_string(count)),
            ],
        )
    };
    let mut panel = histogram_panel(&HistogramInput {
        title: title.clone(),
        subtitle: None,
        x_title: Some(writer.message(&histogram.x_title)),
        y_title: writer.message(&histogram.y_title),
        label: title.clone(),
        bins: Bins { edges: &histogram.edges, counts: &histogram.counts },
        fit: None,
        curve: (!histogram.curve.is_empty()).then_some(histogram.curve.as_slice()),
        tip: &tip,
        decimal: chart_decimal(writer.regional),
        width: None,
        height: None,
    });
    let names: Vec<String> = histogram.lines.iter().map(|line| writer.message(&line.name)).collect();
    let (low, high) = (histogram.edges[0], histogram.edges[histogram.edges.len() - 1]);
    for (line, name) in histogram.lines.iter().zip(&names) {
        // A line outside the bars (an observed difference no split reached) is drawn at the edge it passed.
        let at = line.at.clamp(low, high);
        let x = panel.frame.x(at);
        panel
            .shapes
            .push(Shape::line(x, panel.frame.top, x, panel.frame.bottom, ColorRole::Limit, 1.5).dash(true).part("line").tip(name.clone()));
    }
    let drawing = Drawing { width: panel.width, height: panel.height, label: title.clone(), font_size: 12.0, shapes: panel.shapes };
    let bars = histogram.key.as_ref().map_or_else(|| writer.say.t(rsHistogramKey), |key| writer.message(key));
    let key = if names.is_empty() { bars } else { format!("{} {}", bars, writer.say.v(rsLinesKey, &[("lines", &names.join("; "))])) };
    Some(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) })
}

/// Whether a format writes numbers, right-aligned and kept as numbers in files.
fn numeric(format: &str) -> bool {
    format != "text" && !format.starts_with("interval:")
}

pub fn test_view(result: &TestResult, regional: Regional, lang: Lang) -> ResultView {
    let writer = Writer { say: Say(lang), regional, decimals: result.decimals };
    let tables = result
        .tables
        .iter()
        .map(|table| {
            let head: Vec<String> = table.head.iter().map(|message| writer.message(message)).collect();
            let rows: Vec<Vec<String>> = table
                .rows
                .iter()
                .map(|row| row.iter().zip(&table.formats).map(|(cell, format)| writer.cell(format, cell)).collect())
                .collect();
            let columns = table
                .formats
                .iter()
                .enumerate()
                .map(|(index, format)| {
                    if numeric(format) {
                        numeric_column(&head[index], table.rows.iter().map(|row| row.get(index).and_then(Value::as_f64)))
                    } else {
                        text_column(&head[index], rows.iter().map(|row| row[index].clone()))
                    }
                })
                .collect();
            ViewTable {
                table: TableData {
                    numeric: table.formats.iter().map(|format| numeric(format)).collect(),
                    rows,
                    sheet: Worksheet { columns },
                    head,
                },
                titles: Some(table.titles.iter().map(|title| title.as_ref().map(|message| writer.message(message))).collect()),
                caption: Some(writer.message(&table.caption)),
            }
        })
        .collect();
    let explain: Vec<String> = result.readings.iter().map(|message| writer.message(message)).filter(|text| !text.is_empty()).collect();
    let glossary: Vec<GlossaryEntry> =
        result.glossary.iter().map(|(term, text)| entry(writer.message(term), writer.message(text))).collect();
    use crate::brush::{CHARTS, CURVES, PARALLELS, POINT_MAPS, WAFERS, ZONES};
    let graphs = result
        .charts
        .iter()
        .enumerate()
        .filter_map(|(k, chart)| Some(chart_view(&writer, chart)?.as_plot(CHARTS + k)))
        // P12: decision trees.
        .chain(result.outlines.iter().map(|outline| outline_view(&writer, outline)))
        .chain(result.effects.iter().filter_map(|plot| effects_view(&writer, plot)))
        .chain(result.surfaces.iter().filter_map(|plot| surface_view(&writer, plot)))
        .chain(result.heatmaps.iter().filter_map(|plot| heatmap_view(&writer, plot)))
        .chain(result.maps.iter().filter_map(|map| map_view(&writer, map)))
        .chain(result.parallels.iter().enumerate().map(|(k, plot)| parallel_view(&writer, plot).as_plot(PARALLELS + k)))
        .chain(result.binned.iter().map(|plot| binned_view(&writer, plot)))
        .chain(result.wafers.iter().enumerate().map(|(k, plot)| wafer_view(&writer, plot).as_plot(WAFERS + k)))
        .chain(result.point_maps.iter().enumerate().map(|(k, map)| point_map_view(&writer, map).as_plot(POINT_MAPS + k)))
        .chain(result.panels.iter().filter_map(|plot| builder_view(&writer, plot)))
        .chain(result.dendrograms.iter().filter_map(|plot| dendrogram_view(&writer, plot)))
        .chain(result.fits.iter().map(|graph| fits_view(&writer, graph)))
        .chain(result.plots.iter().filter_map(|plot| plot_view(&writer, plot)))
        .chain(result.variation.iter().filter_map(|plot| variation_view(&writer, plot)))
        .chain(result.curves.iter().enumerate().filter_map(|(k, curve)| Some(curve_view(&writer, curve)?.as_plot(CURVES + k))))
        .chain(result.histograms.iter().filter_map(|histogram| histogram_view(&writer, histogram)))
        .chain(result.bars.iter().filter_map(|bars| bars_view(&writer, bars)))
        .chain(result.zones.iter().enumerate().filter_map(|(k, chart)| Some(zones_view(&writer, chart)?.as_plot(ZONES + k))))
        .chain(result.correlograms.iter().filter_map(|chart| correlogram_view(&writer, chart)))
        .chain(result.lives.iter().filter_map(|plot| life_view(&writer, plot)))
        // P11: the stress plots.
        .chain(result.stress_plots.iter().filter_map(|plot| stress_view(&writer, plot)))
        .collect();
    let paragraphs = |messages: &[TestMessage]| -> Vec<String> {
        messages.iter().map(|message| writer.message(message)).filter(|text| !text.is_empty()).collect()
    };
    ResultView {
        plain: paragraphs(&result.plain),
        details: paragraphs(&result.details),
        tables,
        graphs,
        explain: if explain.is_empty() { Vec::new() } else { vec![explain.join(" ")] },
        glossary,
    }
}

/// A message with no values, for readers building a result.
pub fn plain(key: &str) -> Value {
    serde_json::json!({ "key": key, "values": {} })
}

/// A message with its values, for readers building a result.
pub fn message(key: &str, values: Map<String, Value>) -> Value {
    serde_json::json!({ "key": key, "values": values })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name)).collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    #[test]
    fn says_the_same_placeholders_in_both_languages() {
        for (name, text) in WORDS {
            assert_eq!(placeholders(text.en), placeholders(text.es), "{name}");
        }
    }

    #[test]
    fn has_no_key_twice() {
        // `word` takes the first text with a key, so a key given twice hides the later text.
        let mut keys: Vec<&str> = WORDS
            .iter()
            .chain(crate::views::means_test::ALL)
            .chain(crate::views::result_strings::RESULTS)
            .chain(crate::views::plain::all())
            .map(|(key, _)| *key)
            .collect();
        keys.sort_unstable();
        let twice: Vec<&str> = keys.windows(2).filter(|pair| pair[0] == pair[1]).map(|pair| pair[0]).collect();
        assert!(twice.is_empty(), "keys given twice: {twice:?}");
    }
}
