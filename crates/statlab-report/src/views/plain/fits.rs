//! In plain words and The details for individual distribution identification, the Johnson
//! transformation and automated capability (P11), with the words of their tables, plots and readings.

use serde_json::{Value, json};

use super::{chance, cutoff, join, list, m, num, p};
use crate::scripts::distribution_id::{johnson_function, name_of, p_cell, parameter};

words! {
    // The distributions.
    diDist_normal: "Normal", "Normal";
    diDist_lognormal: "Lognormal", "Lognormal";
    diDist_lognormal3: "3-parameter lognormal", "Lognormal de 3 parámetros";
    diDist_exponential: "Exponential", "Exponencial";
    diDist_exponential2: "2-parameter exponential", "Exponencial de 2 parámetros";
    diDist_weibull: "Weibull", "Weibull";
    diDist_weibull3: "3-parameter Weibull", "Weibull de 3 parámetros";
    diDist_smallest_extreme: "Smallest extreme value", "Valor extremo mínimo";
    diDist_largest_extreme: "Largest extreme value", "Valor extremo máximo";
    diDist_gamma: "Gamma", "Gamma";
    diDist_gamma3: "3-parameter gamma", "Gamma de 3 parámetros";
    diDist_logistic: "Logistic", "Logística";
    diDist_loglogistic: "Loglogistic", "Loglogística";
    diDist_loglogistic3: "3-parameter loglogistic", "Loglogística de 3 parámetros";
    diDist_box_cox: "Box-Cox transformation", "Transformación de Box-Cox";
    diDist_johnson: "Johnson transformation", "Transformación de Johnson";
    diDist_nonparametric: "The data's own percentiles", "Los percentiles de los datos";
    // Tables.
    diDataTable: "{name}", "{name}";
    diMissing: "Missing", "Faltantes";
    diMedian: "Median", "Mediana";
    diMinimum: "Minimum", "Mínimo";
    diMaximum: "Maximum", "Máximo";
    diSkewness: "Skewness", "Asimetría";
    diKurtosis: "Kurtosis", "Curtosis";
    diFitTable: "Goodness of fit", "Bondad de ajuste";
    diAd: "Anderson-Darling A²", "A² de Anderson-Darling";
    diP: "P-value", "Valor p";
    diLrt: "P-value of the threshold", "Valor p del umbral";
    diRemark: "Remark", "Nota";
    diDash: "–", "–";
    diPIs: "{p}", "{p}";
    diPBelow: "< {p}", "< {p}";
    diPAbove: "> {p}", "> {p}";
    diPEqual: "= {p}", "= {p}";
    diHeld: "threshold held by a rule (see The details)", "umbral fijado por una regla (ver Los detalles)";
    diLeft_positive: "not fitted: needs every value above 0", "sin ajustar: necesita todos los valores mayores que 0";
    diLeft_runs_off: "not fitted: the likelihood keeps rising as the threshold runs off", "sin ajustar: la verosimilitud sigue subiendo mientras el umbral se aleja";
    diLeft_no_fit: "not fitted: the search did not settle", "sin ajustar: la búsqueda no convergió";
    diLeft_like_normal: "not fitted: so far above 0 that it is the normal", "sin ajustar: tan lejos de 0 que es la normal";
    diLeft_no_curve: "no curve makes these data normal", "ninguna curva hace normales estos datos";
    diParameterTable: "Estimates (maximum likelihood)", "Estimaciones (máxima verosimilitud)";
    diThreshold: "Threshold", "Umbral";
    diFunctionTable: "The transformations", "Las transformaciones";
    diTransformation: "Transformation", "Transformación";
    diFunction: "Function", "Función";
    diBoxCoxLog: "ln(x)", "ln(x)";
    diBoxCoxPower: "x^{lambda}", "x^{lambda}";
    diPercentileTable: "Percentiles, with {level} intervals", "Percentiles, con intervalos de {level}";
    diPercent: "Percent", "Porcentaje";
    diPercentile: "Percentile", "Percentil";
    diSe: "SE", "Error est.";
    diLower: "Lower", "Inferior";
    diUpper: "Upper", "Superior";
    // Plots.
    diPlotTitle: "Probability plots of {name} ({part} of {parts})", "Gráficas de probabilidad de {name} ({part} de {parts})";
    diPlotKey: "Points along the line, inside the {level} band, follow the distribution.", "Los puntos a lo largo de la línea, dentro de la banda de {level}, siguen la distribución.";
    diPastAxis: "{name} − threshold", "{name} − umbral";
    diTransformedAxis: "{name}, transformed", "{name}, transformado";
    diNote: "A² {ad}, P {p}", "A² {ad}, P {p}";
    diNoteAd: "A² {ad}", "A² {ad}";
    diPointTip: "{name}: {value} at {percent}%", "{name}: {value} en {percent}%";
    // Glossary.
    glossaryDiAd: "how far the data's cumulative curve lies from the fitted one, with more weight in the tails; smaller is closer.", "qué tan lejos queda la curva acumulada de los datos de la ajustada, con más peso en las colas; más chica es más cerca.";
    glossaryDiP: "the chance of an A² this large or larger if the data came from that distribution; a small one speaks against it.", "la probabilidad de una A² así de grande o mayor si los datos vinieran de esa distribución; una chica habla en su contra.";
    glossaryDiLrt: "the likelihood-ratio test of whether the distribution fits better with a threshold than starting at 0; a small one says it does.", "la prueba de razón de verosimilitudes de si la distribución ajusta mejor con un umbral que empezando en 0; uno chico dice que sí.";
    glossaryDiThreshold: "the value a distribution starts at; nothing falls below it.", "el valor en el que empieza una distribución; nada queda por debajo.";
    glossaryDiPercentile: "the value that a given percent of the distribution falls below.", "el valor debajo del cual queda un porcentaje dado de la distribución.";
    // Readings.
    diReadBest: "Highest p-value the tables give: {name}, A² = {ad}, P {p}.", "Valor p más alto que dan las tablas: {name}, A² = {ad}, P {p}.";
    diReadNormal: "Normal: A² = {ad}, P {p}.", "Normal: A² = {ad}, P {p}.";
    diReadKept: "Not rejected at α = 0.05: {names}.", "Sin rechazar con α = 0.05: {names}.";
    diReadKeptNone: "Every distribution tested is rejected at α = 0.05.", "Todas las distribuciones probadas se rechazan con α = 0.05.";
    diReadThreshold: "A threshold improves the fit at α = 0.05: {names}.", "Un umbral mejora el ajuste con α = 0.05: {names}.";
    diReadClosest: "Smallest A²: {name}, {ad}; no p-value is published for it.", "A² más chica: {name}, {ad}; no hay un valor p publicado para ella.";
    diReadForm: "{name}: A² = {ad}, P {p}.", "{name}: A² = {ad}, P {p}.";
    diReadNothing: "None of the distributions asked for can be fitted to these data.", "Ninguna de las distribuciones pedidas se puede ajustar a estos datos.";
    // In plain words: identification.
    plainDiQuestion: "What shape do these values take? This tool drew {count} well-known curves through the {n} values of {name} and measured how closely the values keep to each one.", "¿Qué forma tienen estos valores? Esta herramienta trazó {count} curvas conocidas por los {n} valores de {name} y midió qué tan cerca se quedan los valores de cada una.";
    plainDiQuestionOne: "Do these values take this shape? This tool drew one curve, {curve}, through the {n} values of {name} and measured how closely the values keep to it.", "¿Tienen estos valores esta forma? Esta herramienta trazó una curva, {curve}, por los {n} valores de {name} y midió qué tan cerca se quedan los valores de ella.";
    plainDiQuestionBell: "Can the {n} values of {name} be changed by a formula so that they look like a bell, with most values near the middle and the rest spread evenly to both sides? This tool tried this: {names}.", "¿Se pueden cambiar los {n} valores de {name} con una fórmula para que se vean como una campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados? Esta herramienta probó esto: {names}.";
    plainDiBellYes: "Yes: {name} does it. Values drawn from a true bell would lie this far from it or farther {chance}.", "Sí: {name} lo logra. Valores sacados de una campana de verdad quedarían así de lejos de ella o más {chance}.";
    plainDiBellNo: "Not well enough. After the change, values drawn from a true bell would lie this far from it {chance}.", "No lo suficiente. Después del cambio, valores sacados de una campana de verdad quedarían así de lejos de ella {chance}.";
    plainDiNothing: "None of the curves asked for can be drawn through the {n} values of {name}; the table gives the reason for each.", "Ninguna de las curvas pedidas se puede trazar por los {n} valores de {name}; la tabla da la razón de cada una.";
    plainDiNextNothing: "Next: run this again with more curves ticked. The bell-shaped one, with most values near the middle, can be drawn through any values.", "Siguiente paso: corre esto otra vez con más curvas marcadas. La que tiene forma de campana, con la mayoría de los valores cerca del centro, se puede trazar por cualquier conjunto de valores.";
    plainDiNormalFits: "The bell-shaped curve, with most values near the middle and the rest spread evenly to both sides, describes them well enough: values drawn from such a curve would lie this far from it or farther {chance}.", "La curva en forma de campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados, los describe lo bastante bien: valores sacados de una curva así quedarían así de lejos de ella o más {chance}.";
    plainDiNormalNot: "The bell-shaped curve, with most values near the middle and the rest spread evenly to both sides, does not describe them: values drawn from such a curve would lie this far from it {chance}.", "La curva en forma de campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados, no los describe: valores sacados de una curva así quedarían así de lejos de ella {chance}.";
    plainDiBest: "A curve that agrees well is {curve}, {shape}: values drawn from it would lie this far from it or farther {chance}, so nothing in the data speaks against it.", "Una curva que concuerda bien es {curve}, {shape}: valores sacados de ella quedarían así de lejos de ella o más {chance}, así que nada en los datos habla en su contra.";
    plainDiBestToo: "Other curves pass too, {curve} among them, but a bell needs no reason beyond the data, so prefer it unless you know the values must lean to one side.", "Otras curvas también pasan, entre ellas {curve}, pero una campana no necesita más razón que los datos, así que prefiérela a menos que sepas que los valores tienen que cargarse a un lado.";
    plainDiAlso: "These would do as well: {names}.", "Estas también servirían: {names}.";
    plainDiOneFits: "Nothing in the data speaks against it. It is a curve {shape}, and values drawn from it would lie this far from it or farther {chance}.", "Nada en los datos habla en su contra. Es una curva {shape}, y valores sacados de ella quedarían así de lejos de ella o más {chance}.";
    plainDiOneNot: "It does not describe them: values drawn from it would lie this far from it {chance}.", "No los describe: valores sacados de ella quedarían así de lejos de ella {chance}.";
    plainDiNone: "None of the curves describes the values: for every one, values drawn from it would lie this far from it less often than {cutoff}.", "Ninguna de las curvas describe los valores: para todas, valores sacados de la curva quedarían así de lejos de ella con menos frecuencia que {cutoff}.";
    plainDiNoCheck: "The curves tried have no published check of how well they fit, so judge them by the picture: the points should keep to the line.", "Las curvas probadas no tienen una revisión publicada de qué tan bien ajustan, así que júzgalas por la gráfica: los puntos deben quedarse sobre la línea.";
    plainDiBell: "Changing the values by a formula can also make them bell-shaped, with most values near the middle: {names} would do.", "Cambiar los valores con una fórmula también puede dejarlos en forma de campana, con la mayoría de los valores cerca del centro. Lo logra esto: {names}.";
    plainDiMany: "The best of {count} curves always looks a little better than it is, and with {n} values several usually pass. So let what you know decide between them: sizes of flaws and waiting times start at zero and trail off upward, while a dimension set by a machine usually makes a bell.", "La mejor de {count} curvas siempre se ve un poco mejor de lo que es, y con {n} valores suelen pasar varias. Así que deja que lo que sabes decida entre ellas: los tamaños de defectos y los tiempos de espera empiezan en cero y se alargan hacia arriba, mientras que una dimensión que ajusta una máquina suele formar una campana.";
    plainDiLeft: "Left out for needing every value above zero: {names}.", "Fuera por pedir todos los valores mayores que cero: {names}.";
    plainDiNextNormal: "Next: go on with the checks made for bell-shaped values, where most values lie near the middle, such as the ordinary score of a process against its limits.", "Siguiente paso: sigue con las revisiones hechas para valores en forma de campana, donde la mayoría de los valores queda cerca del centro, como la calificación ordinaria de un proceso contra sus límites.";
    plainDiNextCurve: "Next: look at its picture, where the points should keep to the line out to both ends; if they do, choose this curve when you score the process against its limits.", "Siguiente paso: mira su gráfica, donde los puntos deben quedarse sobre la línea hasta los dos extremos; si es así, elige esta curva cuando califiques el proceso contra sus límites.";
    plainDiNextPictures: "Next: look at the pictures, where the points should keep to the line out to both ends, and choose a curve that does so and makes sense for what you measure.", "Siguiente paso: mira las gráficas, donde los puntos deben quedarse sobre la línea hasta los dos extremos, y elige una curva que lo haga y que tenga sentido para lo que mides.";
    plainDiNextNone: "Next: look for a reason, such as values from two machines or two batches mixed together, a few odd values, or a gauge that rounds too coarsely, before looking for a fancier curve.", "Siguiente paso: busca una razón, como valores de dos máquinas o dos lotes revueltos, unos cuantos valores raros o un instrumento que redondea demasiado, antes de buscar una curva más rebuscada.";
    plainDiFew: "With only {n} values many curves pass and few can be told apart; about 100 would say much more.", "Con solo {n} valores pasan muchas curvas y pocas se pueden distinguir; unos 100 dirían mucho más.";
    plainDiStart: "A curve with a starting point of its own begins where the values suggest rather than at zero; in the tables its name carries a 2 or a 3.", "Una curva con punto de partida propio empieza donde los valores lo sugieren y no en cero; en las tablas su nombre lleva un 2 o un 3.";
    plainDiName_lognormal3: "Lognormal with a starting point of its own", "Lognormal con punto de partida propio";
    plainDiName_exponential2: "Exponential with a starting point of its own", "Exponencial con punto de partida propio";
    plainDiName_weibull3: "Weibull with a starting point of its own", "Weibull con punto de partida propio";
    plainDiName_gamma3: "Gamma with a starting point of its own", "Gamma con punto de partida propio";
    plainDiName_loglogistic3: "Loglogistic with a starting point of its own", "Loglogística con punto de partida propio";
    plainDiShape_normal: "even on both sides", "pareja a los dos lados";
    plainDiShape_lognormal: "which leans low with a long tail toward high values", "que se carga hacia lo bajo con una cola larga hacia los valores altos";
    plainDiShape_exponential: "which is highest at its start and falls off steadily", "que es más alta en su inicio y baja de manera constante";
    plainDiShape_weibull: "which bends to many shapes and is much used for strengths and lifetimes", "que se adapta a muchas formas y se usa mucho para resistencias y duraciones";
    plainDiShape_smallest_extreme: "which has a long tail toward low values", "que tiene una cola larga hacia los valores bajos";
    plainDiShape_largest_extreme: "which has a long tail toward high values", "que tiene una cola larga hacia los valores altos";
    plainDiShape_gamma: "which leans low with a tail toward high values", "que se carga hacia lo bajo con una cola hacia los valores altos";
    plainDiShape_logistic: "which is even on both sides, with longer tails than a bell", "que es pareja a los dos lados, con colas más largas que una campana";
    plainDiShape_loglogistic: "which has a very long tail toward high values", "que tiene una cola muy larga hacia los valores altos";
    plainDiMoreThan: "more often than {cutoff}", "con más frecuencia que {cutoff}";
    plainDiLessThan: "less often than {cutoff}", "con menos frecuencia que {cutoff}";
    // The details: identification.
    detailsDiFits: "Each distribution is fitted to the {n} values by maximum likelihood, except the normal's and lognormal's standard deviation, which divides by n − 1. A² = −n − (1/n) Σ (2i − 1)[ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))] from each fit.", "Cada distribución se ajusta a los {n} valores por máxima verosimilitud, salvo la desviación estándar de la normal y la lognormal, que divide entre n − 1. A² = −n − (1/n) Σ (2i − 1)[ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎))] con cada ajuste.";
    detailsDiP: "P-values allow for the estimated parameters: D'Agostino and Stephens (1986, chapter 4) for the normal (also after Box-Cox and Johnson and for the lognormal's ln x), and their tables' percentage points, interpolated linearly in A², for the exponential (A²(1 + 0.6/n)), the Weibull and extreme values (A²(1 + 0.2/√n)), the logistic and loglogistic (A²(1 + 0.25/n)), the gamma by its shape, the 2-parameter exponential and the 3-parameter Weibull by its shape. Past a table's ends only a bound is known.", "Los valores p toman en cuenta los parámetros estimados: D'Agostino y Stephens (1986, capítulo 4) para la normal (también después de Box-Cox y Johnson y para ln x de la lognormal), y los puntos porcentuales de sus tablas, interpolados linealmente en A², para la exponencial (A²(1 + 0.6/n)), la Weibull y los valores extremos (A²(1 + 0.2/√n)), la logística y la loglogística (A²(1 + 0.25/n)), la gamma según su forma, la exponencial de 2 parámetros y la Weibull de 3 parámetros según su forma. Más allá de los extremos de una tabla solo se conoce una cota.";
    detailsDiThree: "The 3-parameter lognormal, gamma and loglogistic have no published p-value for A²; compare their A² and plots, and read the threshold's test.", "La lognormal, la gamma y la loglogística de 3 parámetros no tienen un valor p publicado para A²; compara su A² y sus gráficas, y lee la prueba del umbral.";
    detailsDiThreshold: "The threshold's test compares the fit with a threshold to the one starting at 0: 2(ln L₁ − ln L₀) on chi-square with 1 degree of freedom; for the 2-parameter exponential it is exact, P = ((x̄ − x₍₁₎)/x̄)ⁿ⁻¹.", "La prueba del umbral compara el ajuste con umbral con el que empieza en 0: 2(ln L₁ − ln L₀) con chi-cuadrada de 1 grado de libertad; para la exponencial de 2 parámetros es exacta, P = ((x̄ − x₍₁₎)/x̄)ⁿ⁻¹.";
    detailsDiThresholdRow: "{name}: threshold {threshold}, statistic {stat}, P {p}.", "{name}: umbral {threshold}, estadístico {stat}, P {p}.";
    detailsDiRule: "With a threshold the likelihood can grow without bound as it nears the smallest value, so the estimate is the highest interior maximum; where there is none the threshold is held just below the smallest value and the rest estimated from there: {names}. Its test is then left out.", "Con un umbral la verosimilitud puede crecer sin límite al acercarse al valor más chico, así que la estimación es el máximo interior más alto; donde no hay ninguno el umbral se fija apenas debajo del valor más chico y el resto se estima desde ahí: {names}. Entonces se omite su prueba.";
    detailsDiShifted: "The 2-parameter exponential's likelihood always rises up to the smallest value, so its threshold takes the usual correction, x₍₁₎ − (x̄ − x₍₁₎)/(n − 1), and its scale the rest of the mean.", "La verosimilitud de la exponencial de 2 parámetros siempre sube hasta el valor más chico, así que su umbral lleva la corrección usual, x₍₁₎ − (x̄ − x₍₁₎)/(n − 1), y su escala el resto de la media.";
    detailsDiPercentiles: "The percentiles' standard errors come from the observed information by the delta method, and their {level} intervals from ln x (x itself for the normal, extreme value and logistic); the transformations' percentiles are carried back to the data's units.", "Los errores estándar de los percentiles vienen de la información observada por el método delta, y sus intervalos de {level} de ln x (x misma para la normal, los valores extremos y la logística); los percentiles de las transformaciones se regresan a las unidades de los datos.";
    detailsDiNothing: "No fit to describe: the table of goodness of fit gives the reason each distribution was left out.", "No hay ajuste que describir: la tabla de bondad de ajuste da la razón por la que se dejó fuera cada distribución.";
    detailsDiChoice: "With {count} candidates the highest p-value favors flexible curves by chance; prefer the family the process suggests, a 2-parameter one unless the threshold's test calls for a third, and check the tails on the plot.", "Con {count} candidatas el valor p más alto favorece por azar a las curvas flexibles; prefiere la familia que el proceso sugiere, una de 2 parámetros a menos que la prueba del umbral pida el tercero, y revisa las colas en la gráfica.";
    // The Johnson transformation: tables and plots.
    joOriginal: "Original data", "Datos originales";
    joTransformed: "Transformed data", "Datos transformados";
    joBestTried: "Best transformation tried", "Mejor transformación probada";
    joCompareTable: "{name} before and after", "{name} antes y después";
    joData: "Data", "Datos";
    joFunctionTable: "The transformation", "La transformación";
    joTriedTable: "The best transformation tried (not used)", "La mejor transformación probada (sin usar)";
    joConstantTable: "Its constants and the quantiles they come from", "Sus constantes y los cuantiles de los que salen";
    joCurve: "Curve", "Curva";
    joCurve_SB: "SB (bounded)", "SB (acotada)";
    joCurve_SL: "SL (lognormal)", "SL (lognormal)";
    joCurve_SU: "SU (unbounded)", "SU (no acotada)";
    joFunctionSb: "{gamma} + {eta}·ln((x − {low})/({high} − x))", "{gamma} + {eta}·ln((x − {low})/({high} − x))";
    joFunctionSl: "{gamma} + {eta}·ln(x − {low})", "{gamma} + {eta}·ln(x − {low})";
    joFunctionSu: "{gamma} + {eta}·asinh((x − {low})/{lambda})", "{gamma} + {eta}·asinh((x − {low})/{lambda})";
    joFunctionSbBelow: "{gamma} + {eta}·ln((x + {low})/({high} − x))", "{gamma} + {eta}·ln((x + {low})/({high} − x))";
    joFunctionSlBelow: "{gamma} + {eta}·ln(x + {low})", "{gamma} + {eta}·ln(x + {low})";
    joFunctionSuBelow: "{gamma} + {eta}·asinh((x + {low})/{lambda})", "{gamma} + {eta}·asinh((x + {low})/{lambda})";
    joZ: "z", "z";
    joNumber: "{value}", "{value}";
    joGamma: "γ", "γ";
    joEta: "η", "η";
    joEpsilon: "ε", "ε";
    joLambda: "λ", "λ";
    joFarLow: "Quantile at −3z", "Cuantil en −3z";
    joLow: "Quantile at −z", "Cuantil en −z";
    joHigh: "Quantile at z", "Cuantil en z";
    joFarHigh: "Quantile at 3z", "Cuantil en 3z";
    joRatio: "Quantile ratio mn/p²", "Razón de cuantiles mn/p²";
    joPlotTitle: "Normal probability plots of {name}", "Gráficas de probabilidad normal de {name}";
    joPlotKey: "The straighter the points, the closer to normal.", "Entre más rectos los puntos, más cerca de la normal.";
    joSearchTitle: "The search over z for {name}", "La búsqueda sobre z para {name}";
    joZAxis: "z", "z";
    joPAxis: "P-value of the Anderson-Darling test", "Valor p de la prueba de Anderson-Darling";
    joCriterionLine: "the p-value to pass", "el valor p que hay que pasar";
    joSearchKey: "The z chosen is marked; a gap is a z that gives no curve covering the data.", "La z elegida está marcada; un hueco es una z que no da una curva que cubra los datos.";
    glossaryJoP: "the chance of an A² this large or larger if the values were normal; a small one speaks against normality.", "la probabilidad de una A² así de grande o mayor si los valores fueran normales; una chica habla en contra de la normalidad.";
    glossaryJoZ: "the spacing of the four quantiles, at −3z, −z, z and 3z standard deviations of a normal, that the curve is made to pass through.", "la separación de los cuatro cuantiles, en −3z, −z, z y 3z desviaciones estándar de una normal, por los que se hace pasar la curva.";
    glossaryJoCurve: "Johnson's three families: SB for data between two ends, SL for data with one end and SU for data with none.", "las tres familias de Johnson: SB para datos entre dos extremos, SL para datos con un extremo y SU para datos sin ninguno.";
    joReadFound: "Transformation: {function}. A² falls from {before} (P {p0}) to {after} (P {p1}).", "Transformación: {function}. A² baja de {before} (P {p0}) a {after} (P {p1}).";
    joReadStored: "The transformed values of the first run went to the worksheet as {names}; those columns do not follow later changes in the data.", "Los valores transformados de la primera ejecución pasaron a la hoja como {names}; esas columnas no siguen los cambios posteriores de los datos.";
    joReadNotNeeded: "No transformation: the data pass the normality test as they are, A² = {before}, P {p0}.", "Sin transformación: los datos pasan la prueba de normalidad como están, A² = {before}, P {p0}.";
    joReadNone: "No transformation passes: the best gives P {p1}, and it must be above {criterion}.", "Ninguna transformación pasa: la mejor da P {p1}, y debe ser mayor que {criterion}.";
    joReadNoCurve: "No transformation: no z gives a curve that covers the data.", "Sin transformación: ninguna z da una curva que cubra los datos.";
    // In plain words: Johnson.
    plainJoQuestion: "Can the {n} values of {name} be changed by a formula so that they come out bell-shaped, with most values near the middle and the rest spread evenly to both sides? Many checks of a process expect that shape.", "¿Se pueden cambiar los {n} valores de {name} con una fórmula para que queden en forma de campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados? Muchas revisiones de un proceso esperan esa forma.";
    plainJoFound: "Yes. As they are, they do not make a bell: values from a true bell would lie this far from it {before}. After the formula they do: values from a true bell would lie that far from it or farther {after}.", "Sí. Como están, no forman una campana: valores de una campana de verdad quedarían así de lejos de ella {before}. Después de la fórmula sí: valores de una campana de verdad quedarían así de lejos de ella o más {after}.";
    plainJoFoundBorder: "Yes. As they are, it is doubtful that they make a bell: values from a true bell would lie this far from it {before}. After the formula they do: values from a true bell would lie that far from it or farther {after}.", "Sí. Como están, es dudoso que formen una campana: valores de una campana de verdad quedarían así de lejos de ella {before}. Después de la fórmula sí: valores de una campana de verdad quedarían así de lejos de ella o más {after}.";
    plainJoNotNeeded: "They need no change: they already look close enough to a bell. Values from a true bell would lie this far from it or farther {before}.", "No necesitan ningún cambio: ya se parecen lo suficiente a una campana. Valores de una campana de verdad quedarían así de lejos de ella o más {before}.";
    plainJoNone: "No formula of this kind does it. As they are, values from a true bell would lie this far from it {before}, and after the best formula {after}, still short of the {cutoff} asked for.", "Ninguna fórmula de este tipo lo logra. Como están, valores de una campana de verdad quedarían así de lejos de ella {before}, y después de la mejor fórmula {after}, todavía menos de lo que se pide, {cutoff}.";
    plainJoNoCurve: "No formula of this kind covers these values. As they are, values from a true bell would lie this far from it {before}.", "Ninguna fórmula de este tipo cubre estos valores. Como están, valores de una campana de verdad quedarían así de lejos de ella {before}.";
    plainJoBounded: "The formula takes the values to lie between {low} and {high}. A value outside those ends cannot be changed, so use it only for values like these.", "La fórmula toma los valores como si quedaran entre {low} y {high}. Un valor fuera de esos extremos no se puede cambiar, así que úsala solo para valores como estos.";
    plainJoBelow: "The formula takes the values to start at {low}. A value below it cannot be changed, so use it only for values like these.", "La fórmula toma los valores como si empezaran en {low}. Un valor menor no se puede cambiar, así que úsala solo para valores como estos.";
    plainJoFree: "The formula takes any value, however low or high.", "La fórmula acepta cualquier valor, por bajo o alto que sea.";
    plainJoCare: "It has four numbers chosen to suit this very sample, so it always flatters these {n} values a little; with new values from the same process, check again.", "Tiene cuatro números elegidos justo para esta muestra, así que siempre favorece un poco a estos {n} valores; con valores nuevos del mismo proceso, revisa otra vez.";
    plainJoNextFound: "Next: change the specification limits with the same formula before comparing, and explain results in the original units.", "Siguiente paso: cambia los límites de especificación con la misma fórmula antes de comparar, y explica los resultados en las unidades originales.";
    plainJoNextNotNeeded: "Next: use the values as they are; a change nobody needs only makes the result harder to explain.", "Siguiente paso: usa los valores como están; un cambio que nadie necesita solo hace el resultado más difícil de explicar.";
    plainJoNextNone: "Next: look for values from two sources mixed together, a few odd values or a gauge that rounds too coarsely; if there is no such reason, use a check that reads the spread from the data alone.", "Siguiente paso: busca valores de dos fuentes revueltos, unos cuantos valores raros o un instrumento que redondea demasiado; si no hay una razón así, usa una revisión que lea la variación solo de los datos.";
    // The details: Johnson.
    detailsJoMethod: "Johnson's (1949) translation systems fitted by Slifker and Shapiro's (1980) four quantiles, x at Φ(±z) and Φ(±3z), for z from 0.25 to 1.25 by 0.01; a quantile at probability P is interpolated at rank nP + ½. With m, n the outer distances and p the inner one, mn/p² < 1 gives SB, > 1 SU, and 1 (within 1e-9) SL.", "Los sistemas de traslación de Johnson (1949) ajustados con los cuatro cuantiles de Slifker y Shapiro (1980), x en Φ(±z) y Φ(±3z), para z de 0.25 a 1.25 de 0.01 en 0.01; un cuantil de probabilidad P se interpola en el rango nP + ½. Con m, n las distancias exteriores y p la interior, mn/p² < 1 da SB, > 1 SU, y 1 (a menos de 1e-9) SL.";
    detailsJoChoice: "Following Chou, Polansky and Mason (1998), the curve whose values have the smallest Anderson-Darling A² is taken, and used only if its p-value is above {criterion}: here z = {z}, mn/p² = {ratio}, A² = {ad}, P {p}.", "Siguiendo a Chou, Polansky y Mason (1998), se toma la curva cuyos valores tienen la menor A² de Anderson-Darling, y se usa solo si su valor p es mayor que {criterion}: aquí z = {z}, mn/p² = {ratio}, A² = {ad}, P {p}.";
    detailsJoFunction: "y = {function}, with mean {mean} and standard deviation {sd}.", "y = {function}, con media {mean} y desviación estándar {sd}.";
    detailsJoRefit: "The p-value treats the transformed values as a sample of their own, estimating only their mean and standard deviation; since that very statistic chose the curve (of {count}), it is optimistic.", "El valor p trata los valores transformados como una muestra propia, estimando solo su media y su desviación estándar; como ese mismo estadístico eligió la curva (de {count}), es optimista.";
    detailsJoTries: "Curves that cover every value: {count}, from the 101 values of z.", "Curvas que cubren todos los valores: {count}, de los 101 valores de z.";
}

pub(super) fn f(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or(f64::NAN)
}

pub(super) fn sig(x: f64) -> Value {
    num("sig6", x)
}

pub(super) fn three(x: f64) -> Value {
    num("fixed3", x)
}

/// Whether a fit's p-value keeps it at 5%: above it, or beyond a table's end above it.
fn kept(fit: &Value) -> bool {
    let pv = f(&fit["p"], "value");
    pv > 0.05 || (pv == 0.05 && fit["p"]["bound"].as_str() == Some(">"))
}

/// How often, from a p-value and its bound.
pub(super) fn often(pv: &Value) -> Value {
    let v = f(pv, "value");
    match pv["bound"].as_str() {
        Some("<") => m("plainDiLessThan", &[("cutoff", cutoff(v))]),
        Some(_) => m("plainDiMoreThan", &[("cutoff", cutoff(v))]),
        None => chance(v),
    }
}

fn is_transformation(fit: &Value) -> bool {
    matches!(fit["id"].as_str(), Some("box-cox" | "johnson"))
}

fn id_of(fit: &Value) -> &str {
    fit["id"].as_str().unwrap_or("normal")
}

/// Fits by p-value, the highest first; those past a table's end by their A² against the rest.
fn by_p(fits: &[Value]) -> Vec<&Value> {
    let mut ranked: Vec<&Value> = fits.iter().filter(|fit| fit["p"]["value"].is_number() && !is_transformation(fit)).collect();
    ranked.sort_by(|a, b| f(&b["p"], "value").total_cmp(&f(&a["p"], "value")).then(f(a, "ad").total_cmp(&f(b, "ad"))));
    ranked
}

fn names(fits: &[&Value]) -> Value {
    list(fits.iter().map(|fit| name_of(id_of(fit))).collect())
}

/// Whether a family is fitted with a threshold, which its name tells by a 2 or a 3.
pub(super) fn starts(id: &str) -> bool {
    id.ends_with(['2', '3'])
}

/// A distribution's name In plain words: "3-parameter Weibull" is a Weibull with a starting point
/// of its own, which `plainDiStart` explains.
pub(super) fn plain_name(id: &str) -> Value {
    if starts(id) { p(&format!("plainDiName_{id}")) } else { name_of(id) }
}

/// The shape of a family, the same with a threshold.
pub(super) fn shape(id: &str) -> Value {
    p(&format!("plainDiShape_{}", id.trim_end_matches(['2', '3']).replace('-', "_")))
}

/// The story when only transformations were asked for or fitted, or nothing could be.
fn without_curves(name: Value, n: Value, forms: &[&Value], fits: &[Value], value: &Value) -> (Vec<Value>, Vec<Value>) {
    let left: Vec<&Value> = fits.iter().filter(|fit| fit["left"].as_str() == Some("positive")).collect();
    let mut first = Vec::new();
    let next = if forms.is_empty() {
        first.push(m("plainDiNothing", &[("n", n.clone()), ("name", name)]));
        "plainDiNextNothing"
    } else {
        first.push(m("plainDiQuestionBell", &[("n", n.clone()), ("name", name), ("names", names(forms))]));
        let best = forms.iter().max_by(|a, b| f(&a["p"], "value").total_cmp(&f(&b["p"], "value")).then(f(b, "ad").total_cmp(&f(a, "ad"))));
        let best = best.copied().unwrap_or(&Value::Null);
        let chance = ("chance", often(&best["p"]));
        first.push(if kept(best) { m("plainDiBellYes", &[("name", name_of(id_of(best))), chance]) } else { m("plainDiBellNo", &[chance]) });
        if kept(best) { "plainJoNextFound" } else { "plainJoNextNone" }
    };
    if !left.is_empty() {
        first.push(m("plainDiLeft", &[("names", names(&left))]));
    }
    let details = if forms.is_empty() {
        vec![p("detailsDiNothing")]
    } else {
        let mut details = vec![m("detailsDiFits", &[("n", n)]), p("detailsDiP")];
        if value["percents"].as_array().is_some_and(|percents| !percents.is_empty()) {
            details.push(m("detailsDiPercentiles", &[("level", num("percent", f(value, "confidence")))]));
        }
        details
    };
    (vec![join(first), p(next)], details)
}

pub fn identification_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let none = Vec::new();
    let fits = value["fits"].as_array().unwrap_or(&none);
    let there: Vec<&Value> = fits.iter().filter(|fit| fit["left"].is_null()).collect();
    let curves: Vec<&Value> = there.iter().copied().filter(|fit| !is_transformation(fit)).collect();
    let n = f(value, "n");
    let (count, size) = (num("count", curves.len() as f64), num("count", n));
    let name = meta["name"].clone();
    let ranked = by_p(fits);
    let passing: Vec<&Value> = ranked.iter().copied().filter(|fit| kept(fit)).collect();
    let normal = curves.iter().copied().find(|fit| id_of(fit) == "normal");
    let normal_fits = normal.is_some_and(kept);
    if curves.is_empty() {
        return without_curves(name, size, &there, fits, value);
    }
    let mut plain = vec![if let [only] = curves[..] {
        m("plainDiQuestionOne", &[("curve", plain_name(id_of(only))), ("n", size.clone()), ("name", name)])
    } else {
        m("plainDiQuestion", &[("count", count.clone()), ("n", size.clone()), ("name", name)])
    }];
    let mut answer = Vec::new();
    if let Some(normal) = normal {
        answer.push(m(if normal_fits { "plainDiNormalFits" } else { "plainDiNormalNot" }, &[("chance", often(&normal["p"]))]));
    }
    let others: Vec<&Value> = passing.iter().copied().filter(|fit| id_of(fit) != "normal").collect();
    match others.first() {
        Some(best) if curves.len() == 1 => {
            answer.push(m("plainDiOneFits", &[("shape", shape(id_of(best))), ("chance", often(&best["p"]))]));
        }
        Some(best) if normal_fits => answer.push(m("plainDiBestToo", &[("curve", plain_name(id_of(best)))])),
        Some(best) => {
            answer.push(m(
                "plainDiBest",
                &[("curve", plain_name(id_of(best))), ("shape", shape(id_of(best))), ("chance", often(&best["p"]))],
            ));
            if others.len() > 1 {
                answer.push(m("plainDiAlso", &[("names", list(others[1..].iter().map(|fit| plain_name(id_of(fit))).collect()))]));
            }
        }
        None if normal_fits => {}
        None if ranked.is_empty() => answer.push(p("plainDiNoCheck")),
        None if curves.len() == 1 && normal.is_none() => answer.push(m("plainDiOneNot", &[("chance", often(&ranked[0]["p"]))])),
        None if ranked.len() > usize::from(normal.is_some()) => answer.push(m("plainDiNone", &[("cutoff", cutoff(0.05))])),
        None => {}
    }
    let named = if normal_fits { &others[..others.len().min(1)] } else { &others[..] };
    if named.iter().any(|fit| starts(id_of(fit))) || (curves.len() == 1 && starts(id_of(curves[0]))) {
        answer.push(p("plainDiStart"));
    }
    let bell: Vec<&Value> = there.iter().copied().filter(|fit| is_transformation(fit) && kept(fit)).collect();
    if !normal_fits && !bell.is_empty() {
        answer.push(m("plainDiBell", &[("names", list(bell.iter().map(|fit| name_of(id_of(fit))).collect()))]));
    }
    if !answer.is_empty() {
        plain.push(join(answer));
    }
    let mut sure = Vec::new();
    if curves.len() > 3 {
        sure.push(m("plainDiMany", &[("count", count.clone()), ("n", size.clone())]));
    }
    if n < 50.0 {
        sure.push(m("plainDiFew", &[("n", size.clone())]));
    }
    let left: Vec<&Value> = fits.iter().filter(|fit| fit["left"].as_str() == Some("positive")).collect();
    if !left.is_empty() {
        sure.push(m("plainDiLeft", &[("names", names(&left))]));
    }
    if !sure.is_empty() {
        plain.push(join(sure));
    }
    plain.push(p(if normal_fits {
        "plainDiNextNormal"
    } else if ranked.is_empty() {
        "plainDiNextPictures"
    } else if passing.is_empty() {
        "plainDiNextNone"
    } else {
        "plainDiNextCurve"
    }));

    let mut details = vec![m("detailsDiFits", &[("n", size)])];
    if there.iter().any(|fit| fit["p"]["value"].is_number()) {
        details.push(p("detailsDiP"));
    }
    if there.iter().any(|fit| matches!(id_of(fit), "lognormal3" | "gamma3" | "loglogistic3")) {
        details.push(p("detailsDiThree"));
    }
    let tested: Vec<&Value> = there.iter().copied().filter(|fit| fit["test"][1].is_number()).collect();
    if !tested.is_empty() {
        let mut rows = vec![p("detailsDiThreshold")];
        rows.extend(tested.iter().map(|fit| {
            m(
                "detailsDiThresholdRow",
                &[
                    ("name", name_of(id_of(fit))),
                    ("threshold", sig(parameter(fit, "threshold").unwrap_or(f64::NAN))),
                    ("stat", sig(fit["test"][0].as_f64().unwrap_or(f64::NAN))),
                    ("p", super::p_shown(fit["test"][1].as_f64().unwrap_or(f64::NAN))),
                ],
            )
        }));
        details.push(join(rows));
    }
    if there.iter().any(|fit| id_of(fit) == "exponential2") {
        details.push(p("detailsDiShifted"));
    }
    let held: Vec<&Value> = there.iter().copied().filter(|fit| fit["held"] == json!(true) && id_of(fit) != "exponential2").collect();
    if !held.is_empty() {
        details.push(m("detailsDiRule", &[("names", names(&held))]));
    }
    if value["percents"].as_array().is_some_and(|percents| !percents.is_empty()) {
        details.push(m("detailsDiPercentiles", &[("level", num("percent", f(value, "confidence")))]));
    }
    if curves.len() > 1 {
        details.push(m("detailsDiChoice", &[("count", count)]));
    }
    (plain, details)
}

pub fn identification_readings(value: &Value) -> Vec<Value> {
    let none = Vec::new();
    let fits = value["fits"].as_array().unwrap_or(&none);
    let ranked = by_p(fits);
    let mut readings = Vec::new();
    if let Some(normal) = ranked.iter().find(|fit| id_of(fit) == "normal") {
        readings.push(m("diReadNormal", &[("ad", three(f(normal, "ad"))), ("p", equal(&normal["p"]))]));
    }
    if let Some(best) = ranked.first().filter(|best| id_of(best) != "normal") {
        readings.push(m("diReadBest", &[("name", name_of(id_of(best))), ("ad", three(f(best, "ad"))), ("p", equal(&best["p"]))]));
    }
    if !ranked.is_empty() {
        let passing: Vec<&Value> = ranked.iter().copied().filter(|fit| kept(fit)).collect();
        readings.push(if passing.is_empty() { p("diReadKeptNone") } else { m("diReadKept", &[("names", names(&passing))]) });
    } else {
        // Only families with no published p-value, only transformations, or nothing that could be fitted.
        let there = || fits.iter().filter(|fit| fit["left"].is_null());
        match there().filter(|fit| !is_transformation(fit)).min_by(|a, b| f(a, "ad").total_cmp(&f(b, "ad"))) {
            Some(closest) => readings.push(m("diReadClosest", &[("name", name_of(id_of(closest))), ("ad", three(f(closest, "ad")))])),
            None => readings.extend(
                there().map(|fit| m("diReadForm", &[("name", name_of(id_of(fit))), ("ad", three(f(fit, "ad"))), ("p", equal(&fit["p"]))])),
            ),
        }
        if readings.is_empty() {
            readings.push(p("diReadNothing"));
        }
    }
    let better: Vec<&Value> = fits.iter().filter(|fit| fit["test"][1].as_f64().is_some_and(|pv| pv < 0.05)).collect();
    if !better.is_empty() {
        readings.push(m("diReadThreshold", &[("names", names(&better))]));
    }
    readings
}

/// A p-value after "P": "= 0.022", "< 0.005" or "> 0.25".
pub(super) fn equal(pv: &Value) -> Value {
    if pv["bound"].is_string() { p_cell(pv) } else { m("diPEqual", &[("p", super::p_shown(f(pv, "value")))]) }
}

pub fn johnson_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let n = num("count", f(value, "n"));
    let (before, best) = (&value["before"]["p"], &value["best"]);
    let status = value["status"].as_str().unwrap_or("none");
    let criterion = f(value, "criterion");
    let question = m("plainJoQuestion", &[("n", n.clone()), ("name", meta["name"].clone())]);
    let mut plain = Vec::new();
    match status {
        "found" => {
            let key = if f(before, "value") < 0.05 { "plainJoFound" } else { "plainJoFoundBorder" };
            plain.push(join(vec![question, m(key, &[("before", often(before)), ("after", often(&best["p"]))])]));
            plain.push(join(vec![
                match best["curve"].as_str() {
                    Some("SB") => m("plainJoBounded", &[("low", sig(f(best, "low"))), ("high", sig(f(best, "high")))]),
                    Some("SL") => m("plainJoBelow", &[("low", sig(f(best, "epsilon")))]),
                    _ => p("plainJoFree"),
                },
                m("plainJoCare", &[("n", n.clone())]),
            ]));
            plain.push(p("plainJoNextFound"));
        }
        "not-needed" => {
            plain.push(join(vec![question, m("plainJoNotNeeded", &[("before", often(before))])]));
            plain.push(p("plainJoNextNotNeeded"));
        }
        _ => {
            plain.push(join(vec![
                question,
                if best.is_null() {
                    m("plainJoNoCurve", &[("before", often(before))])
                } else {
                    m("plainJoNone", &[("before", often(before)), ("after", often(&best["p"])), ("cutoff", cutoff(criterion))])
                },
            ]));
            plain.push(p("plainJoNextNone"));
        }
    }
    let tried = value["points"].as_array().map_or(0, |points| points.iter().filter(|point| point["p"]["value"].is_number()).count());
    let mut details = vec![p("detailsJoMethod"), m("detailsJoTries", &[("count", num("count", tried as f64))])];
    if !best.is_null() {
        details.push(m(
            "detailsJoChoice",
            &[
                ("criterion", num("number", criterion)),
                ("z", num("number", f(best, "z"))),
                ("ratio", sig(f(best, "ratio"))),
                ("ad", sig(f(best, "ad"))),
                ("p", equal(&best["p"])),
            ],
        ));
        details.push(m(
            "detailsJoFunction",
            &[("function", johnson_function(best)), ("mean", sig(f(best, "mean"))), ("sd", sig(f(best, "sd")))],
        ));
        details.push(m("detailsJoRefit", &[("count", num("count", tried as f64))]));
    }
    (plain, details)
}

pub fn johnson_readings(value: &Value) -> Vec<Value> {
    let (before, best) = (&value["before"], &value["best"]);
    let (ad, p0) = (three(f(before, "ad")), equal(&before["p"]));
    vec![match value["status"].as_str() {
        Some("found") => m(
            "joReadFound",
            &[("function", johnson_function(best)), ("before", ad), ("p0", p0), ("after", three(f(best, "ad"))), ("p1", equal(&best["p"]))],
        ),
        Some("not-needed") => m("joReadNotNeeded", &[("before", ad), ("p0", p0)]),
        _ if best.is_null() => p("joReadNoCurve"),
        _ => m("joReadNone", &[("p1", equal(&best["p"])), ("criterion", num("number", f(value, "criterion")))]),
    }]
}
