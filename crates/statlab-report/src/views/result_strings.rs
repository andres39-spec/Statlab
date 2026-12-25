//! The words of analysis results: readings, glossaries, graph titles, keys and tooltips. v1's
//! `results` (`src/i18n/resultStrings.ts`), key for key, with its names;
//! `src/i18n/resultStrings.differential.test.ts` held it to the TypeScript (in git history until R11).
#![allow(non_upper_case_globals)]

use crate::i18n::Localized;

pub const analysisTable: Localized = Localized { en: "Statistics", es: "Estadísticas" };
pub const analysisVariable: Localized = Localized { en: "Variable", es: "Variable" };
pub const statN: Localized = Localized { en: "N", es: "N" };
pub const statNTitle: Localized = Localized { en: "Number of values present", es: "Número de valores presentes" };
pub const statNMissing: Localized = Localized { en: "N*", es: "N*" };
pub const statNMissingTitle: Localized = Localized { en: "Number of missing values", es: "Número de valores faltantes" };
pub const statMean: Localized = Localized { en: "Mean", es: "Media" };
pub const statSEMean: Localized = Localized { en: "SE Mean", es: "EE de la media" };
pub const statSEMeanTitle: Localized = Localized { en: "Standard error of the mean", es: "Error estándar de la media" };
pub const statStDev: Localized = Localized { en: "StDev", es: "Desv. est." };
pub const statStDevTitle: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const statMinimum: Localized = Localized { en: "Minimum", es: "Mínimo" };
pub const statQ1: Localized = Localized { en: "Q1", es: "Q1" };
pub const statQ1Title: Localized = Localized { en: "First quartile", es: "Primer cuartil" };
pub const statMedian: Localized = Localized { en: "Median", es: "Mediana" };
pub const statQ3: Localized = Localized { en: "Q3", es: "Q3" };
pub const statQ3Title: Localized = Localized { en: "Third quartile", es: "Tercer cuartil" };
pub const statMaximum: Localized = Localized { en: "Maximum", es: "Máximo" };
pub const explainEmpty: Localized = Localized { en: "{name} has no values to describe.", es: "{name} no tiene valores que describir." };
pub const explainCountOne: Localized = Localized { en: "{name} has 1 value.", es: "{name} tiene 1 valor." };
pub const explainCount: Localized = Localized { en: "{name} has {n} values.", es: "{name} tiene {n} valores." };
pub const explainMissingOne: Localized = Localized { en: "1 empty cell was left out.", es: "Se omitió 1 celda vacía." };
pub const explainMissing: Localized =
    Localized { en: "{missing} empty cells were left out.", es: "Se omitieron {missing} celdas vacías." };
pub const explainCenter: Localized = Localized {
    en: "The mean (average) is {mean} and the median (middle value) is {median}.",
    es: "La media (promedio) es {mean} y la mediana (valor central) es {median}.",
};
pub const explainBalanced: Localized = Localized {
    en: "They are close, so the values spread about evenly on both sides of the middle.",
    es: "Están cerca, así que los valores se reparten de forma pareja a ambos lados del centro.",
};
pub const explainRight: Localized = Localized {
    en: "The mean is well above the median: a few high values pull it up, so the data lean to the right (right-skewed). Here the median describes a typical value better than the mean.",
    es: "La media está bastante arriba de la mediana: unos cuantos valores altos la jalan hacia arriba, así que los datos se cargan a la derecha (sesgo a la derecha). Aquí la mediana describe un valor típico mejor que la media.",
};
pub const explainLeft: Localized = Localized {
    en: "The mean is well below the median: a few low values pull it down, so the data lean to the left (left-skewed). Here the median describes a typical value better than the mean.",
    es: "La media está bastante abajo de la mediana: unos cuantos valores bajos la jalan hacia abajo, así que los datos se cargan a la izquierda (sesgo a la izquierda). Aquí la mediana describe un valor típico mejor que la media.",
};
pub const explainFewForShape: Localized = Localized {
    en: "With fewer than 10 values, the shape of the data is hard to judge.",
    es: "Con menos de 10 valores, es difícil juzgar la forma de los datos.",
};
pub const explainSingle: Localized = Localized {
    en: "With a single value there is no spread to measure, so the standard deviation shows *.",
    es: "Con un solo valor no hay dispersión que medir, así que la desviación estándar aparece como *.",
};
pub const explainSame: Localized =
    Localized { en: "All the values are the same: there is no spread.", es: "Todos los valores son iguales: no hay dispersión." };
pub const explainSpread: Localized = Localized {
    en: "A typical value lies about {stdev} from the mean (the standard deviation). The middle half of the values lies between {q1} and {q3} (Q1 and Q3), and all of them between {min} and {max}.",
    es: "Un valor típico está a unos {stdev} de la media (la desviación estándar). La mitad central de los valores está entre {q1} y {q3} (Q1 y Q3), y todos entre {min} y {max}.",
};
pub const explainRange: Localized = Localized {
    en: "A typical value lies about {stdev} from the mean (the standard deviation), and all of them lie between {min} and {max}.",
    es: "Un valor típico está a unos {stdev} de la media (la desviación estándar), y todos están entre {min} y {max}.",
};
pub const explainHigh: Localized = Localized {
    en: "At least one value is unusually high: the maximum, {max}, is beyond Q3 + 1.5 × IQR = {fence}. Check it (a typing error, a different part, a real event?) before relying on the mean and standard deviation.",
    es: "Al menos un valor es inusualmente alto: el máximo, {max}, pasa de Q3 + 1.5 × RIC = {fence}. Revísalo (¿un error al capturar, otra pieza, un evento real?) antes de confiar en la media y la desviación estándar.",
};
pub const explainLow: Localized = Localized {
    en: "At least one value is unusually low: the minimum, {min}, is below Q1 − 1.5 × IQR = {fence}. Check it (a typing error, a different part, a real event?) before relying on the mean and standard deviation.",
    es: "Al menos un valor es inusualmente bajo: el mínimo, {min}, está debajo de Q1 − 1.5 × RIC = {fence}. Revísalo (¿un error al capturar, otra pieza, un evento real?) antes de confiar en la media y la desviación estándar.",
};
pub const explainInterval: Localized = Localized {
    en: "If these values are a random sample from a stable process, the process mean is between {low} and {high} with 95% confidence: the mean ± {t} × SE Mean, where {t} is the t value for {df} degrees of freedom.",
    es: "Si estos valores son una muestra aleatoria de un proceso estable, la media del proceso está entre {low} y {high} con 95% de confianza: la media ± {t} × EE de la media, donde {t} es el valor t para {df} grados de libertad.",
};
pub const glossaryTitle: Localized = Localized { en: "What each statistic means", es: "Qué significa cada estadística" };
pub const glossaryN: Localized = Localized { en: "the number of values used.", es: "el número de valores usados." };
pub const glossaryNMissing: Localized = Localized {
    en: "the number of empty (missing) cells, left out of every calculation.",
    es: "el número de celdas vacías (faltantes), que se dejan fuera de todo cálculo.",
};
pub const glossaryMean: Localized =
    Localized { en: "the average: the sum of the values divided by N.", es: "el promedio: la suma de los valores dividida entre N." };
pub const glossarySEMean: Localized = Localized {
    en: "standard error of the mean, StDev ÷ √N: how much the mean itself would change from one sample to the next.",
    es: "error estándar de la media, Desv. est. ÷ √N: cuánto cambiaría la media misma de una muestra a otra.",
};
pub const glossaryStDev: Localized = Localized {
    en: "standard deviation: the typical distance of a value from the mean (sample formula, with N − 1).",
    es: "desviación estándar: la distancia típica de un valor a la media (fórmula de muestra, con N − 1).",
};
pub const glossaryQuartiles: Localized = Localized {
    en: "the values a quarter, half and three quarters of the way through the sorted data. The middle half of the values lies between Q1 and Q3; IQR = Q3 − Q1.",
    es: "los valores a un cuarto, la mitad y tres cuartos del camino en los datos ordenados. La mitad central de los valores está entre Q1 y Q3; RIC = Q3 − Q1.",
};
pub const glossaryExtremes: Localized = Localized { en: "the smallest and largest values.", es: "el valor más chico y el más grande." };
pub const summaryPlotTitle: Localized = Localized { en: "Summary plot", es: "Gráfica de resumen" };
pub const summaryPlotKey: Localized = Localized {
    en: "Box from Q1 to Q3 with a line at the median; a diamond at the mean; whiskers to the minimum and maximum.",
    es: "Caja de Q1 a Q3 con una línea en la mediana; un rombo en la media; bigotes hasta el mínimo y el máximo.",
};
pub const summaryPlotLabel: Localized = Localized {
    en: "Summary plot of {name}: minimum {min}, Q1 {q1}, median {median}, Q3 {q3}, maximum {max}, mean {mean}.",
    es: "Gráfica de resumen de {name}: mínimo {min}, Q1 {q1}, mediana {median}, Q3 {q3}, máximo {max}, media {mean}.",
};
pub const pLessThan: Localized = Localized { en: "less than {p}", es: "menor que {p}" };
pub const pMoreThan: Localized = Localized { en: "more than {p}", es: "mayor que {p}" };
pub const normalityAd: Localized = Localized { en: "Anderson-Darling", es: "Anderson-Darling" };
pub const normalityRj: Localized = Localized { en: "Ryan-Joiner (like Shapiro-Wilk)", es: "Ryan-Joiner (similar a Shapiro-Wilk)" };
pub const normalityKs: Localized = Localized { en: "Kolmogorov-Smirnov", es: "Kolmogorov-Smirnov" };
pub const normalityPValue: Localized = Localized { en: "P-value", es: "Valor p" };
pub const normalityPlotTitle: Localized = Localized { en: "Probability plot of {name}", es: "Gráfica de probabilidad de {name}" };
pub const normalityPlotSubtitle: Localized =
    Localized { en: "Normal · mean {mean} · StDev {stdev} · N {n}", es: "Normal · media {mean} · desv. est. {stdev} · N {n}" };
pub const normalityPercent: Localized = Localized { en: "Percent", es: "Porcentaje" };
pub const normalityPointTip: Localized = Localized { en: "{value}: {percent}%", es: "{value}: {percent} %" };
pub const normalityPlotLabel: Localized = Localized {
    en: "Normal probability plot of {name}: {n} values against a normal with mean {mean} and standard deviation {stdev}. {test} {statistic}, P-value {p}.",
    es: "Gráfica de probabilidad normal de {name}: {n} valores frente a una normal con media {mean} y desviación estándar {stdev}. {test} {statistic}, valor p {p}.",
};
pub const normalityPlotKey: Localized = Localized {
    en: "Each point is a value, placed at the percent of a normal distribution it would sit at. If the data are normal, the points follow the straight line, the normal with the data’s mean and standard deviation.",
    es: "Cada punto es un valor, ubicado en el porcentaje de una distribución normal en que estaría. Si los datos son normales, los puntos siguen la línea recta, la normal con la media y la desviación estándar de los datos.",
};
pub const normalityExplainTooFew: Localized = Localized {
    en: "A normality test needs at least 3 values; {name} has {n}.",
    es: "Una prueba de normalidad necesita al menos 3 valores; {name} tiene {n}.",
};
pub const normalityExplainSame: Localized = Localized {
    en: "All the values of {name} are the same, so there is no spread to compare with a normal distribution.",
    es: "Todos los valores de {name} son iguales, así que no hay dispersión que comparar con una distribución normal.",
};
pub const normalityExplainWhat: Localized = Localized {
    en: "The {test} test compares the {n} values of {name} with a normal distribution that has their mean ({mean}) and standard deviation ({stdev}).",
    es: "La prueba de {test} compara los {n} valores de {name} con una distribución normal que tiene su media ({mean}) y su desviación estándar ({stdev}).",
};
pub const normalityExplainFits: Localized = Localized {
    en: "The p-value is {p}. That is above 0.05, so the data give no evidence against a normal distribution: a normal model is reasonable for them.",
    es: "El valor p es {p}. Eso es mayor que 0,05, así que los datos no dan evidencia en contra de una distribución normal: un modelo normal es razonable para ellos.",
};
pub const normalityExplainFew: Localized = Localized {
    en: "This does not prove the data are normal: with fewer than 20 values the test can miss real departures, so also look at the plot.",
    es: "Esto no prueba que los datos sean normales: con menos de 20 valores la prueba puede pasar por alto desviaciones reales, así que mira también la gráfica.",
};
pub const normalityExplainNot: Localized = Localized {
    en: "The p-value is {p}. That is below 0.05, so the data are unlikely to come from a normal distribution. The plot shows how they depart: points bending away from the line at both ends mean heavier or lighter tails than normal; a curve across the whole plot means the data are skewed.",
    es: "El valor p es {p}. Eso es menor que 0,05, así que es poco probable que los datos vengan de una distribución normal. La gráfica muestra cómo se apartan: puntos que se alejan de la línea en ambos extremos indican colas más pesadas o más ligeras que la normal; una curva a lo largo de toda la gráfica indica datos sesgados.",
};
pub const normalityExplainLarge: Localized = Localized {
    en: "With this many values the test notices even small departures that may not matter in practice; judge from the plot whether the departure is large.",
    es: "Con tantos valores la prueba detecta incluso desviaciones pequeñas que quizá no importen en la práctica; juzga con la gráfica si la desviación es grande.",
};
pub const normalityExplainCapability: Localized = Localized {
    en: "Capability indices such as Cpk assume normal data, so check this before trusting them.",
    es: "Los índices de capacidad como Cpk suponen datos normales, así que revisa esto antes de confiar en ellos.",
};
pub const glossaryAd: Localized = Localized {
    en: "the Anderson-Darling statistic: how far the data’s cumulative distribution is from the fitted normal, weighting the tails. Larger means less normal.",
    es: "el estadístico de Anderson-Darling: qué tan lejos está la distribución acumulada de los datos de la normal ajustada, dando peso a las colas. Más grande significa menos normal.",
};
pub const glossaryRj: Localized = Localized {
    en: "the Ryan-Joiner statistic: the correlation between the data and their normal scores, the values a normal sample would have. Close to 1 means the points follow the line.",
    es: "el estadístico de Ryan-Joiner: la correlación entre los datos y sus puntajes normales, los valores que tendría una muestra normal. Cerca de 1 significa que los puntos siguen la línea.",
};
pub const glossaryKs: Localized = Localized {
    en: "the Kolmogorov-Smirnov statistic: the largest vertical gap between the data’s cumulative distribution and the fitted normal. Larger means less normal.",
    es: "el estadístico de Kolmogorov-Smirnov: la mayor distancia vertical entre la distribución acumulada de los datos y la normal ajustada. Más grande significa menos normal.",
};
pub const glossaryPValue: Localized = Localized {
    en: "the chance of a statistic this far from normal if the data really came from a normal distribution. Below 0.05 is the usual sign that they do not. “<0.005” and “>0.100” are bounds, where the method cannot be more exact.",
    es: "la probabilidad de un estadístico tan lejos de la normal si los datos de verdad vinieran de una distribución normal. Menos de 0,05 es la señal habitual de que no es así. “<0,005” y “>0,100” son límites, donde el método no puede ser más exacto.",
};
pub const summaryStatistic: Localized = Localized { en: "Statistic", es: "Estadística" };
pub const summaryA2: Localized = Localized { en: "A² (Anderson-Darling)", es: "A² (Anderson-Darling)" };
pub const summaryVariance: Localized = Localized { en: "Variance", es: "Varianza" };
pub const summarySkewness: Localized = Localized { en: "Skewness", es: "Asimetría" };
pub const summaryKurtosis: Localized = Localized { en: "Kurtosis", es: "Curtosis" };
pub const summaryCiMean: Localized = Localized { en: "{level}% CI for the mean", es: "IC de {level} % para la media" };
pub const summaryCiMedian: Localized = Localized { en: "{level}% CI for the median", es: "IC de {level} % para la mediana" };
pub const summaryCiStdev: Localized = Localized { en: "{level}% CI for the StDev", es: "IC de {level} % para la desv. est." };
pub const summaryLower: Localized = Localized { en: "{name}, lower", es: "{name}, inferior" };
pub const summaryUpper: Localized = Localized { en: "{name}, upper", es: "{name}, superior" };
pub const summaryRange: Localized = Localized { en: "{low} to {high}", es: "{low} a {high}" };
pub const summaryTitle: Localized = Localized { en: "Summary for {name}", es: "Resumen de {name}" };
pub const summarySubtitle: Localized = Localized {
    en: "Anderson-Darling normality test: A² {a2}, P-value {p}",
    es: "Prueba de normalidad de Anderson-Darling: A² {a2}, valor p {p}",
};
pub const summaryIntervals: Localized = Localized { en: "{level}% confidence intervals", es: "Intervalos de confianza de {level} %" };
pub const summaryLabel: Localized = Localized {
    en: "Graphical summary of {name}: histogram with a normal curve, boxplot, and {level}% confidence intervals for the mean ({meanLow} to {meanHigh}) and the median ({medianLow} to {medianHigh}).",
    es: "Resumen gráfico de {name}: histograma con una curva normal, gráfica de caja e intervalos de confianza de {level} % para la media ({meanLow} a {meanHigh}) y la mediana ({medianLow} a {medianHigh}).",
};
pub const graphDrawn: Localized =
    Localized { en: "{values} values, {drawn} drawn.", es: "{values} valores, {drawn} dibujados." };
pub const graphDrawnKey: Localized = Localized {
    en: "Points hidden under others are left out of the picture; every statistic uses them all.",
    es: "Los puntos tapados por otros se dejan fuera del dibujo; todas las estadísticas los usan todos.",
};
pub const summaryKey: Localized = Localized {
    en: "Bars count the values in each range; the curve is the normal with the data’s mean and standard deviation. Under it, the boxplot: box from Q1 to Q3, a line at the median, whiskers to the last values within 1.5 × IQR of the box, circles for values beyond. At the bottom, the ranges likely to hold the process mean and median.",
    es: "Las barras cuentan los valores en cada rango; la curva es la normal con la media y la desviación estándar de los datos. Debajo, la gráfica de caja: caja de Q1 a Q3, una línea en la mediana, bigotes hasta los últimos valores dentro de 1.5 × RIC de la caja y círculos para los valores más allá. Abajo, los rangos que probablemente contienen la media y la mediana del proceso.",
};
pub const summaryMean: Localized = Localized { en: "Mean", es: "Media" };
pub const summaryMedian: Localized = Localized { en: "Median", es: "Mediana" };
pub const frequency: Localized = Localized { en: "Frequency", es: "Frecuencia" };
pub const barTip: Localized = Localized { en: "{low} to {high}: {count}", es: "{low} a {high}: {count}" };
pub const outlierTip: Localized = Localized { en: "Outlier: {value}", es: "Valor atípico: {value}" };
pub const intervalTip: Localized =
    Localized { en: "{name} {center}, {level}% CI {low} to {high}", es: "{name} {center}, IC de {level} % de {low} a {high}" };
pub const summaryExplainNormal: Localized = Localized {
    en: "The Anderson-Darling p-value is {p}. That is above 0.05: no evidence against a normal distribution, so the bars should roughly follow the curve.",
    es: "El valor p de Anderson-Darling es {p}. Eso es mayor que 0,05: no hay evidencia en contra de una distribución normal, así que las barras deberían seguir más o menos la curva.",
};
pub const summaryExplainNotNormal: Localized = Localized {
    en: "The Anderson-Darling p-value is {p}. That is below 0.05: the data are unlikely to be normal. Compare the bars with the curve to see where they differ.",
    es: "El valor p de Anderson-Darling es {p}. Eso es menor que 0,05: es poco probable que los datos sean normales. Compara las barras con la curva para ver en qué difieren.",
};
pub const summaryExplainSkewRight: Localized = Localized {
    en: "The skewness is {skew}: the values stretch further to the right (a longer tail of high values).",
    es: "La asimetría es {skew}: los valores se extienden más a la derecha (una cola más larga de valores altos).",
};
pub const summaryExplainSkewLeft: Localized = Localized {
    en: "The skewness is {skew}: the values stretch further to the left (a longer tail of low values).",
    es: "La asimetría es {skew}: los valores se extienden más a la izquierda (una cola más larga de valores bajos).",
};
pub const summaryExplainHeavy: Localized = Localized {
    en: "The kurtosis is {kurtosis}: more values lie far from the mean than a normal distribution would have.",
    es: "La curtosis es {kurtosis}: hay más valores lejos de la media de los que tendría una distribución normal.",
};
pub const summaryExplainLight: Localized = Localized {
    en: "The kurtosis is {kurtosis}: fewer values lie far from the mean than a normal distribution would have, as in flat or cut-off data.",
    es: "La curtosis es {kurtosis}: hay menos valores lejos de la media de los que tendría una distribución normal, como en datos planos o recortados.",
};
pub const summaryExplainIntervals: Localized = Localized {
    en: "If the values are a random sample from a stable process, with {level}% confidence its mean is between {meanLow} and {meanHigh} and its standard deviation between {sdLow} and {sdHigh}.",
    es: "Si los valores son una muestra aleatoria de un proceso estable, con {level} % de confianza su media está entre {meanLow} y {meanHigh} y su desviación estándar entre {sdLow} y {sdHigh}.",
};
pub const summaryExplainMedian: Localized =
    Localized { en: "Its median is between {low} and {high}.", es: "Su mediana está entre {low} y {high}." };
pub const summaryExplainOutliersOne: Localized = Localized {
    en: "1 value lies beyond the whiskers ({values}); check whether it is a real result or a recording error.",
    es: "1 valor queda más allá de los bigotes ({values}); revisa si es un resultado real o un error de registro.",
};
pub const summaryExplainOutliers: Localized = Localized {
    en: "{count} values lie beyond the whiskers ({values}); check whether they are real results or recording errors.",
    es: "{count} valores quedan más allá de los bigotes ({values}); revisa si son resultados reales o errores de registro.",
};
pub const glossaryVariance: Localized = Localized {
    en: "the standard deviation squared, in the data’s units squared.",
    es: "la desviación estándar al cuadrado, en las unidades de los datos al cuadrado.",
};
pub const glossarySkewness: Localized = Localized {
    en: "how lopsided the data are: 0 for symmetric data, positive for a longer right tail, negative for a longer left tail. Beyond ±1 the lean is strong.",
    es: "qué tan cargados a un lado están los datos: 0 para datos simétricos, positivo para una cola derecha más larga, negativo para una cola izquierda más larga. Más allá de ±1 la carga es fuerte.",
};
pub const glossaryKurtosis: Localized = Localized {
    en: "how heavy the tails are compared with a normal distribution, which has 0. Positive means more extreme values than normal; negative, fewer.",
    es: "qué tan pesadas son las colas comparadas con una distribución normal, que tiene 0. Positivo significa más valores extremos que la normal; negativo, menos.",
};
pub const glossaryCiTerm: Localized = Localized { en: "CI", es: "IC" };
pub const glossaryCi: Localized = Localized {
    en: "a confidence interval: a range that, for a random sample from a stable process, holds the process value with the stated confidence. More data make it narrower.",
    es: "un intervalo de confianza: un rango que, para una muestra aleatoria de un proceso estable, contiene el valor del proceso con la confianza indicada. Más datos lo hacen más angosto.",
};
pub const graphVariable: Localized = Localized { en: "Variable", es: "Variable" };
pub const graphIqr: Localized = Localized { en: "IQR", es: "RIC" };
pub const graphIqrTitle: Localized = Localized { en: "Interquartile range, Q3 − Q1", es: "Rango intercuartílico, Q3 − Q1" };
pub const graphOutliers: Localized = Localized { en: "Outliers", es: "Atípicos" };
pub const graphData: Localized = Localized { en: "Data", es: "Datos" };
pub const graphIndex: Localized = Localized { en: "Index", es: "Índice" };
pub const graphPoint: Localized = Localized { en: "point {i}", es: "punto {i}" };
pub const histogramTitle: Localized = Localized { en: "Histogram of {name}", es: "Histograma de {name}" };
pub const histogramLabel: Localized = Localized {
    en: "Histogram of {name}: {n} values in {bars} bars from {low} to {high}; the tallest bar, {barLow} to {barHigh}, holds {count}.",
    es: "Histograma de {name}: {n} valores en {bars} barras de {low} a {high}; la barra más alta, de {barLow} a {barHigh}, tiene {count}.",
};
pub const histogramKey: Localized = Localized {
    en: "Bars count the values in each range; a value on the edge between two bars counts in the right one.",
    es: "Las barras cuentan los valores en cada rango; un valor justo en el borde entre dos barras cuenta en la de la derecha.",
};
pub const histogramKeyFit: Localized = Localized {
    en: "The curve is the normal distribution with the data’s mean and standard deviation.",
    es: "La curva es la distribución normal con la media y la desviación estándar de los datos.",
};
pub const histogramExplain: Localized = Localized {
    en: "The histogram sorts the {n} values of {name} into {bars} bars {width} wide, from {low} to {high}. The tallest bar, from {barLow} to {barHigh}, holds {count} of them.",
    es: "El histograma reparte los {n} valores de {name} en {bars} barras de {width} de ancho, de {low} a {high}. La barra más alta, de {barLow} a {barHigh}, tiene {count} de ellos.",
};
pub const histogramExplainSame: Localized = Localized {
    en: "All {n} values of {name} are {value}, so the histogram is a single bar.",
    es: "Los {n} valores de {name} son {value}, así que el histograma es una sola barra.",
};
pub const histogramExplainFit: Localized = Localized {
    en: "The curve is the normal distribution with their mean ({mean}) and standard deviation ({stdev}). Bars well above or below it show where the data depart from a normal shape; Stat › Basic Statistics › Normality test checks it.",
    es: "La curva es la distribución normal con su media ({mean}) y su desviación estándar ({stdev}). Las barras muy por encima o por debajo de ella muestran dónde se alejan los datos de una forma normal; Estadísticas › Estadística básica › Prueba de normalidad lo revisa.",
};
pub const histogramExplainFew: Localized = Localized {
    en: "With fewer than 20 values, the shape of a histogram changes a lot with where the bars fall; read it with care.",
    es: "Con menos de 20 valores, la forma de un histograma cambia mucho según dónde caen las barras; léelo con cuidado.",
};
pub const graphExplainEmpty: Localized = Localized { en: "{name} has no values to draw.", es: "{name} no tiene valores que graficar." };
pub const boxplotTitle: Localized = Localized { en: "Boxplot of {name}", es: "Gráfica de caja de {name}" };
pub const boxplotTitleBy: Localized = Localized { en: "Boxplot of {name} by {group}", es: "Gráfica de caja de {name} por {group}" };
pub const boxplotKey: Localized = Localized {
    en: "Box from Q1 to Q3 with a line at the median; whiskers to the last values within 1.5 × IQR of the box; circles for values beyond them.",
    es: "Caja de Q1 a Q3 con una línea en la mediana; bigotes hasta los últimos valores dentro de 1.5 × RIC de la caja; círculos para los valores más allá.",
};
pub const graphMeanKey: Localized = Localized { en: "Diamonds mark the means.", es: "Los rombos marcan las medias." };
pub const boxTip: Localized =
    Localized { en: "{name}: N {n}, Q1 {q1}, median {median}, Q3 {q3}", es: "{name}: N {n}, Q1 {q1}, mediana {median}, Q3 {q3}" };
pub const meanTip: Localized = Localized { en: "Mean of {name}: {mean}", es: "Media de {name}: {mean}" };
pub const boxLabelPart: Localized = Localized {
    en: "{name}: median {median}, Q1 {q1}, Q3 {q3}, whiskers {low} to {high}, {outliers} outliers",
    es: "{name}: mediana {median}, Q1 {q1}, Q3 {q3}, bigotes de {low} a {high}, {outliers} atípicos",
};
pub const boxExplain: Localized = Localized {
    en: "{name}: the median is {median}; the middle half of the values lies between {q1} and {q3}, and the whiskers reach from {low} to {high}.",
    es: "{name}: la mediana es {median}; la mitad central de los valores está entre {q1} y {q3}, y los bigotes van de {low} a {high}.",
};
pub const boxExplainFew: Localized = Localized {
    en: "{name} has only {n} values, too few for a box to say much; the individual value plot shows each one.",
    es: "{name} tiene solo {n} valores, muy pocos para que una caja diga mucho; la gráfica de valores individuales muestra cada uno.",
};
pub const boxExplainCompare: Localized = Localized {
    en: "The medians run from {low} ({lowName}) to {high} ({highName}). Compare the lines in the boxes for location and the heights of the boxes for spread; whether a difference is real takes a hypothesis test.",
    es: "Las medianas van de {low} ({lowName}) a {high} ({highName}). Compara las líneas dentro de las cajas para la ubicación y la altura de las cajas para la dispersión; saber si una diferencia es real requiere una prueba de hipótesis.",
};
pub const ivpTitle: Localized = Localized { en: "Individual value plot of {name}", es: "Gráfica de valores individuales de {name}" };
pub const ivpTitleBy: Localized =
    Localized { en: "Individual value plot of {name} by {group}", es: "Gráfica de valores individuales de {name} por {group}" };
pub const ivpKey: Localized = Localized {
    en: "One point per value; equal or nearly equal values sit side by side so none is hidden.",
    es: "Un punto por valor; los valores iguales o casi iguales se ponen lado a lado para que ninguno quede oculto.",
};
pub const ivpLabelPart: Localized =
    Localized { en: "{name}: {n} values from {min} to {max}, mean {mean}", es: "{name}: {n} valores de {min} a {max}, media {mean}" };
pub const ivpExplain: Localized = Localized {
    en: "{name}: {n} values, from {min} to {max}, with mean {mean}.",
    es: "{name}: {n} valores, de {min} a {max}, con media {mean}.",
};
pub const ivpExplainOne: Localized = Localized { en: "{name}: 1 value, {value}.", es: "{name}: 1 valor, {value}." };
pub const ivpExplainCompare: Localized = Localized {
    en: "The means run from {low} ({lowName}) to {high} ({highName}). Look for groups whose points sit apart, spread differently or include unusual values; whether a difference is real takes a hypothesis test.",
    es: "Las medias van de {low} ({lowName}) a {high} ({highName}). Busca grupos cuyos puntos estén apartados, se dispersen distinto o incluyan valores raros; saber si una diferencia es real requiere una prueba de hipótesis.",
};
pub const valueTip: Localized = Localized { en: "{name}: {value}", es: "{name}: {value}" };
pub const tsTitle: Localized = Localized { en: "Time series plot of {name}", es: "Gráfica de series de tiempo de {name}" };
pub const tsKey: Localized = Localized {
    en: "Values in worksheet order, joined by lines; a gap is a missing value.",
    es: "Valores en el orden de la hoja de trabajo, unidos por líneas; un hueco es un valor faltante.",
};
pub const tsTip: Localized = Localized { en: "{name}, {at}: {value}", es: "{name}, {at}: {value}" };
pub const tsLabelPart: Localized = Localized { en: "{name}: {n} values from {min} to {max}", es: "{name}: {n} valores de {min} a {max}" };
pub const tsExplain: Localized = Localized {
    en: "{name}: {n} values, from {min} (at {minAt}) to {max} (at {maxAt}), with mean {mean}.",
    es: "{name}: {n} valores, de {min} (en {minAt}) a {max} (en {maxAt}), con media {mean}.",
};
pub const tsExplainGapOne: Localized =
    Localized { en: "1 missing value leaves a gap in the line.", es: "1 valor faltante deja un hueco en la línea." };
pub const tsExplainGaps: Localized =
    Localized { en: "{missing} missing values leave gaps in the line.", es: "{missing} valores faltantes dejan huecos en la línea." };
pub const tsExplainRead: Localized = Localized {
    en: "Look for trends, shifts, cycles and single points far from the rest. A control chart adds limits that tell real changes from routine variation.",
    es: "Busca tendencias, cambios de nivel, ciclos y puntos sueltos lejos del resto. Una gráfica de control agrega límites que distinguen los cambios reales de la variación de rutina.",
};
pub const glossaryBarTerm: Localized = Localized { en: "Bar", es: "Barra" };
pub const glossaryNormalCurveTerm: Localized = Localized { en: "Normal curve", es: "Curva normal" };
pub const glossaryBoxTerm: Localized = Localized { en: "Box", es: "Caja" };
pub const glossaryWhiskerTerm: Localized = Localized { en: "Whisker", es: "Bigote" };
pub const glossaryOutlierTerm: Localized = Localized { en: "Outlier", es: "Valor atípico" };
pub const glossaryIndividualValueTerm: Localized = Localized { en: "Individual value plot", es: "Gráfica de valores individuales" };
pub const glossaryTimeSeriesTerm: Localized = Localized { en: "Time series plot", es: "Gráfica de series de tiempo" };
pub const graphStampTerm: Localized = Localized { en: "Time stamp", es: "Marca de tiempo" };
pub const glossaryBar: Localized = Localized {
    en: "a range of values, all bars the same width; its height is how many values fall in it (the frequency).",
    es: "un rango de valores, todas las barras del mismo ancho; su altura es cuántos valores caen en él (la frecuencia).",
};
pub const glossaryNormalCurve: Localized = Localized {
    en: "the bell-shaped normal distribution with the data’s mean and standard deviation, scaled so its area matches the bars’.",
    es: "la distribución normal, en forma de campana, con la media y la desviación estándar de los datos, escalada para que su área coincida con la de las barras.",
};
pub const glossaryBox: Localized = Localized {
    en: "from Q1 to Q3, the middle half of the values; its height is the IQR (Q3 − Q1). The line inside is the median.",
    es: "de Q1 a Q3, la mitad central de los valores; su altura es el RIC (Q3 − Q1). La línea de adentro es la mediana.",
};
pub const glossaryWhisker: Localized = Localized {
    en: "a line from the box to the most extreme value within 1.5 × IQR of it (Tukey’s rule).",
    es: "una línea de la caja al valor más extremo dentro de 1.5 × RIC de ella (la regla de Tukey).",
};
pub const glossaryOutlier: Localized = Localized {
    en: "a value beyond the whiskers: unusual for these data, worth checking, but not necessarily wrong.",
    es: "un valor más allá de los bigotes: inusual para estos datos, vale la pena revisarlo, pero no necesariamente está mal.",
};
pub const glossaryIndividualValue: Localized = Localized {
    en: "a graph with every value as a point, by group, so small samples, gaps and unusual values all show.",
    es: "una gráfica con cada valor como un punto, por grupo, para que se vean las muestras chicas, los huecos y los valores raros.",
};
pub const glossaryTimeSeries: Localized = Localized {
    en: "values plotted in the order they were collected, to show how a process changes over time.",
    es: "valores graficados en el orden en que se tomaron, para ver cómo cambia un proceso con el tiempo.",
};
pub const glossaryStamp: Localized = Localized {
    en: "the label of each point on the time axis: its position (1, 2, 3…) or a time stamp column, such as dates.",
    es: "la etiqueta de cada punto en el eje del tiempo: su posición (1, 2, 3…) o una columna de marcas de tiempo, como fechas.",
};
pub const ccTitle: Localized = Localized { en: "{chart} of {name}", es: "{chart} de {name}" };
pub const ccChartXbarR: Localized = Localized { en: "Xbar-R chart", es: "Gráfica Xbarra-R" };
pub const ccChartXbarS: Localized = Localized { en: "Xbar-S chart", es: "Gráfica Xbarra-S" };
pub const ccChartXbar: Localized = Localized { en: "Xbar chart", es: "Gráfica Xbarra" };
pub const ccChartR: Localized = Localized { en: "R chart", es: "Gráfica R" };
pub const ccChartS: Localized = Localized { en: "S chart", es: "Gráfica S" };
pub const ccChartIMR: Localized = Localized { en: "I-MR chart", es: "Gráfica I-MR" };
pub const ccChartI: Localized = Localized { en: "Individuals chart", es: "Gráfica de individuos" };
pub const ccChartMR: Localized = Localized { en: "Moving range chart", es: "Gráfica de rango móvil" };
pub const ccChartP: Localized = Localized { en: "P chart", es: "Gráfica P" };
pub const ccChartNP: Localized = Localized { en: "NP chart", es: "Gráfica NP" };
pub const ccChartC: Localized = Localized { en: "C chart", es: "Gráfica C" };
pub const ccChartU: Localized = Localized { en: "U chart", es: "Gráfica U" };
pub const ccPanelXbar: Localized = Localized { en: "Xbar chart", es: "gráfica Xbarra" };
pub const ccPanelR: Localized = Localized { en: "R chart", es: "gráfica R" };
pub const ccPanelS: Localized = Localized { en: "S chart", es: "gráfica S" };
pub const ccPanelI: Localized = Localized { en: "I chart", es: "gráfica I" };
pub const ccPanelMR: Localized = Localized { en: "MR chart", es: "gráfica MR" };
pub const ccPanelP: Localized = Localized { en: "P chart", es: "gráfica P" };
pub const ccPanelNP: Localized = Localized { en: "NP chart", es: "gráfica NP" };
pub const ccPanelC: Localized = Localized { en: "C chart", es: "gráfica C" };
pub const ccPanelU: Localized = Localized { en: "U chart", es: "gráfica U" };
pub const ccYXbar: Localized = Localized { en: "Sample mean", es: "Media de la muestra" };
pub const ccYR: Localized = Localized { en: "Sample range", es: "Rango de la muestra" };
pub const ccYS: Localized = Localized { en: "Sample StDev", es: "Desv.Est. de la muestra" };
pub const ccYI: Localized = Localized { en: "Individual value", es: "Valor individual" };
pub const ccYMR: Localized = Localized { en: "Moving range", es: "Rango móvil" };
pub const ccYP: Localized = Localized { en: "Proportion", es: "Proporción" };
pub const ccYNP: Localized = Localized { en: "Sample count", es: "Conteo de la muestra" };
pub const ccYC: Localized = Localized { en: "Sample count", es: "Conteo de la muestra" };
pub const ccYU: Localized = Localized { en: "Sample count per unit", es: "Conteo de la muestra por unidad" };
pub const ccSample: Localized = Localized { en: "Sample", es: "Muestra" };
pub const ccObservation: Localized = Localized { en: "Observation", es: "Observación" };
pub const ccUcl: Localized = Localized { en: "UCL", es: "LCS" };
pub const ccCl: Localized = Localized { en: "CL", es: "LC" };
pub const ccLcl: Localized = Localized { en: "LCL", es: "LCI" };
pub const ccLineLabel: Localized = Localized { en: "{line}={value}", es: "{line}={value}" };
pub const ccPointSample: Localized = Localized { en: "sample {i}", es: "muestra {i}" };
pub const ccPointObservation: Localized = Localized { en: "observation {i}", es: "observación {i}" };
pub const ccRows: Localized = Localized { en: "rows {first}–{last}", es: "filas {first}–{last}" };
pub const ccRow: Localized = Localized { en: "row {first}", es: "fila {first}" };
pub const ccTip: Localized = Localized { en: "{At} ({rows}): {value}", es: "{At} ({rows}): {value}" };
pub const ccTipSize: Localized = Localized { en: "{tip}, n = {n}", es: "{tip}, n = {n}" };
pub const ccTipFails: Localized = Localized { en: "{tip}. Fails {tests}", es: "{tip}. Falla {tests}" };
pub const ccTestOne: Localized = Localized { en: "test {test}", es: "la prueba {test}" };
pub const ccTestMany: Localized = Localized { en: "tests {tests}", es: "las pruebas {tests}" };
pub const ccAnd: Localized = Localized { en: " and ", es: " y " };
pub const ccLabel: Localized = Localized {
    en: "{title}: {n} points; center line {center}, limits {lcl} to {ucl}; {fails} fail tests for special causes.",
    es: "{title}: {n} puntos; línea central {center}, límites de {lcl} a {ucl}; {fails} fallan pruebas de causas especiales.",
};
pub const ccKey: Localized = Localized {
    en: "Points in time order. The green line is the center line and the red lines are the control limits; a red square fails a test for special causes, numbered above it.",
    es: "Puntos en orden de tiempo. La línea verde es la línea central y las rojas son los límites de control; un cuadro rojo falla una prueba de causas especiales, con su número arriba.",
};
pub const ccKeyStages: Localized = Localized { en: "Dashed lines separate the stages.", es: "Las líneas punteadas separan las etapas." };
pub const ccEstimates: Localized = Localized { en: "Estimates", es: "Estimaciones" };
pub const ccLimits: Localized = Localized { en: "Control limits", es: "Límites de control" };
pub const ccTests: Localized = Localized { en: "Tests for special causes", es: "Pruebas de causas especiales" };
pub const ccChart: Localized = Localized { en: "Chart", es: "Gráfica" };
pub const ccStage: Localized = Localized { en: "Stage", es: "Etapa" };
pub const ccAll: Localized = Localized { en: "All", es: "Todo" };
pub const ccPoints: Localized = Localized { en: "Points", es: "Puntos" };
pub const ccSigmaWithin: Localized = Localized { en: "StDev (within)", es: "Desv.Est. (dentro)" };
pub const ccSigmaWithinTitle: Localized = Localized {
    en: "Short-term standard deviation, from the variation within subgroups or between neighbouring values",
    es: "Desviación estándar de corto plazo, de la variación dentro de los subgrupos o entre valores vecinos",
};
pub const ccProportion: Localized = Localized { en: "Proportion", es: "Proporción" };
pub const ccMeanCount: Localized = Localized { en: "Mean count", es: "Conteo medio" };
pub const ccMeanPerUnit: Localized = Localized { en: "Mean per unit", es: "Media por unidad" };
pub const ccHistorical: Localized = Localized { en: "{value} (known)", es: "{value} (conocido)" };
pub const ccLclHead: Localized = Localized { en: "LCL", es: "LCI" };
pub const ccCenterHead: Localized = Localized { en: "Center line", es: "Línea central" };
pub const ccUclHead: Localized = Localized { en: "UCL", es: "LCS" };
pub const ccRange: Localized = Localized { en: "{low} to {high}", es: "{low} a {high}" };
pub const ccTest: Localized = Localized { en: "Test", es: "Prueba" };
pub const ccLooksFor: Localized = Localized { en: "What it looks for", es: "Qué busca" };
pub const ccFailedAt: Localized = Localized { en: "Points that fail", es: "Puntos que fallan" };
pub const ccNone: Localized = Localized { en: "none", es: "ninguno" };
pub const ccExplainStable: Localized = Localized {
    en: "No point of the {panel} of {name} fails {tests}: over these {n} points the variation looks like common causes only, which is what \"in statistical control\" means.",
    es: "Ningún punto de la {panel} de {name} falla {tests}: en estos {n} puntos la variación parece solo de causas comunes, que es lo que significa \"en control estadístico\".",
};
pub const ccExplainFailsOne: Localized = Localized {
    en: "On the {panel} of {name}, 1 point fails a test for special causes: {list}. It is a sign that something was different at that time; find out what.",
    es: "En la {panel} de {name}, 1 punto falla una prueba de causas especiales: {list}. Es señal de que algo fue distinto en ese momento; averigua qué.",
};
pub const ccExplainFails: Localized = Localized {
    en: "On the {panel} of {name}, {count} points fail tests for special causes: {list}. Each is a sign that something was different at that time; find out what.",
    es: "En la {panel} de {name}, {count} puntos fallan pruebas de causas especiales: {list}. Cada uno es señal de que algo fue distinto en ese momento; averigua qué.",
};
pub const ccFailPoint: Localized = Localized { en: "{at} ({tests})", es: "{at} ({tests})" };
pub const ccMore: Localized = Localized { en: "{list} and {count} more", es: "{list} y {count} más" };
pub const ccExplainVariables: Localized = Localized {
    en: "The center line is {mean}, and the limits are built on a standard deviation within subgroups of {sigma}, from {method}.",
    es: "La línea central es {mean} y los límites se basan en una desviación estándar dentro de los subgrupos de {sigma}, a partir de {method}.",
};
pub const ccExplainIndividuals: Localized = Localized {
    en: "The center line is the mean, {mean}, and the limits are built on a standard deviation of {sigma}, from the average moving range divided by d2 = 1.128.",
    es: "La línea central es la media, {mean}, y los límites se basan en una desviación estándar de {sigma}, del rango móvil promedio dividido entre d2 = 1,128.",
};
pub const ccMethodRbar: Localized =
    Localized { en: "the average subgroup range (Rbar)", es: "el rango promedio de los subgrupos (Rbarra)" };
pub const ccMethodSbar: Localized =
    Localized { en: "the average subgroup standard deviation (Sbar)", es: "la desviación estándar promedio de los subgrupos (Sbarra)" };
pub const ccMethodPooled: Localized = Localized { en: "the pooled standard deviation", es: "la desviación estándar combinada" };
pub const ccExplainP: Localized = Localized {
    en: "The center line is the overall proportion defective, {rate}.",
    es: "La línea central es la proporción defectuosa total, {rate}.",
};
pub const ccExplainNP: Localized = Localized {
    en: "The center line is the expected number defective: the subgroup size times the overall proportion defective, {rate}.",
    es: "La línea central es el número esperado de defectuosos: el tamaño del subgrupo por la proporción defectuosa total, {rate}.",
};
pub const ccExplainC: Localized =
    Localized { en: "The center line is the mean count, {rate}.", es: "La línea central es el conteo medio, {rate}." };
pub const ccExplainU: Localized =
    Localized { en: "The center line is the mean count per unit, {rate}.", es: "La línea central es el conteo medio por unidad, {rate}." };
pub const ccExplainKnown: Localized = Localized {
    en: "Where you gave known values, the chart uses them instead of estimates from the data.",
    es: "Donde diste valores conocidos, la gráfica los usa en lugar de estimarlos con los datos.",
};
pub const ccExplainStages: Localized = Localized {
    en: "Each of the {count} stages ({names}) has its own center line and limits, and the tests start again at each stage.",
    es: "Cada una de las {count} etapas ({names}) tiene su propia línea central y sus límites, y las pruebas empiezan de nuevo en cada etapa.",
};
pub const ccExplainUnequal: Localized = Localized {
    en: "The subgroups differ in size, so the limits step in and out: a smaller subgroup gets wider limits.",
    es: "Los subgrupos son de distinto tamaño, así que los límites se abren y se cierran: un subgrupo más chico tiene límites más amplios.",
};
pub const ccExplainNoData: Localized =
    Localized { en: "There is nothing to chart for {name}.", es: "No hay nada que graficar para {name}." };
pub const ccExplainSpec: Localized = Localized {
    en: "Control limits come from the process's own variation, not from the specification: a stable process can still make parts out of spec, which a capability analysis checks.",
    es: "Los límites de control salen de la propia variación del proceso, no de la especificación: un proceso estable aún puede hacer piezas fuera de especificación, y eso lo revisa un análisis de capacidad.",
};
pub const ccGlossaryCenterTerm: Localized = Localized { en: "Center line", es: "Línea central" };
pub const ccGlossaryCenter: Localized = Localized {
    en: "the average the chart compares each point with: from the data, or a known value you gave.",
    es: "el promedio con el que la gráfica compara cada punto: de los datos o un valor conocido que diste.",
};
pub const ccGlossaryLimitsTerm: Localized = Localized { en: "Control limits", es: "Límites de control" };
pub const ccGlossaryLimits: Localized = Localized {
    en: "the lines 3 standard deviations of the plotted statistic above (UCL) and below (LCL) the center line; nearly every point of a stable process falls between them.",
    es: "las líneas a 3 desviaciones estándar de la estadística graficada arriba (LCS) y abajo (LCI) de la línea central; casi todos los puntos de un proceso estable caen entre ellas.",
};
pub const ccGlossarySpecialTerm: Localized = Localized { en: "Special cause", es: "Causa especial" };
pub const ccGlossarySpecial: Localized = Localized {
    en: "something that is not always there, such as a new batch of material or a worn tool, that shifts or spreads the process. The everyday variation that is always there comes from common causes.",
    es: "algo que no siempre está, como un lote nuevo de material o una herramienta gastada, que mueve o dispersa el proceso. La variación de todos los días, siempre presente, viene de causas comunes.",
};
pub const ccGlossaryTestsTerm: Localized = Localized { en: "Tests for special causes", es: "Pruebas de causas especiales" };
pub const ccGlossaryTests: Localized = Localized {
    en: "patterns that are unlikely when only common causes act, such as a point beyond the limits or 9 points in a row on one side of the center line.",
    es: "patrones poco probables cuando solo actúan causas comunes, como un punto fuera de los límites o 9 puntos seguidos de un lado de la línea central.",
};
pub const ccGlossarySigma: Localized = Localized {
    en: "the short-term standard deviation, from the variation within subgroups (or between neighbouring values for individuals). Building the limits on it makes shifts between subgroups stand out.",
    es: "la desviación estándar de corto plazo, de la variación dentro de los subgrupos (o entre valores vecinos para individuos). Basar los límites en ella hace que resalten los cambios entre subgrupos.",
};
pub const ccGlossarySubgroupTerm: Localized = Localized { en: "Subgroup", es: "Subgrupo" };
pub const ccGlossarySubgroup: Localized = Localized {
    en: "units made at nearly the same time and measured together; each point is one subgroup.",
    es: "unidades hechas casi al mismo tiempo y medidas juntas; cada punto es un subgrupo.",
};
pub const ccGlossaryMovingRange: Localized = Localized {
    en: "the difference, without sign, between each value and the one before it.",
    es: "la diferencia, sin signo, entre cada valor y el anterior.",
};
pub const ccGlossaryStage: Localized = Localized {
    en: "a period with its own center line and limits, such as before and after a process change.",
    es: "un periodo con su propia línea central y sus límites, como antes y después de un cambio en el proceso.",
};
pub const capTitleNormal: Localized = Localized { en: "Capability analysis of {name}", es: "Análisis de capacidad de {name}" };
pub const capTitleSummary: Localized = Localized { en: "Capability summary of {name}", es: "Resumen de capacidad de {name}" };
pub const capHistogramTitle: Localized = Localized { en: "Capability histogram of {name}", es: "Histograma de capacidad de {name}" };
pub const capPlotTitle: Localized = Localized { en: "Capability plot", es: "Gráfica de capacidad" };
pub const capLastSubgroups: Localized = Localized { en: "Last {count} subgroups", es: "Últimos {count} subgrupos" };
pub const capLastObservations: Localized = Localized { en: "Last {count} observations", es: "Últimas {count} observaciones" };
pub const capValues: Localized = Localized { en: "Values", es: "Valores" };
pub const capLsl: Localized = Localized { en: "LSL", es: "LIE" };
pub const capUsl: Localized = Localized { en: "USL", es: "LSE" };
pub const capTarget: Localized = Localized { en: "Target", es: "Objetivo" };
pub const capWithin: Localized = Localized { en: "Within", es: "Dentro" };
pub const capOverall: Localized = Localized { en: "Overall", es: "General" };
pub const capSpecs: Localized = Localized { en: "Specs", es: "Especificación" };
pub const capProcessData: Localized = Localized { en: "Process data", es: "Datos del proceso" };
pub const capItem: Localized = Localized { en: "Item", es: "Concepto" };
pub const capValue: Localized = Localized { en: "Value", es: "Valor" };
pub const capSampleMean: Localized = Localized { en: "Sample mean", es: "Media de la muestra" };
pub const capHistoricalMean: Localized = Localized { en: "Historical mean", es: "Media histórica" };
pub const capSampleN: Localized = Localized { en: "Sample N", es: "N de la muestra" };
pub const capSubgroups: Localized = Localized { en: "Subgroups", es: "Subgrupos" };
pub const capStDevOverall: Localized = Localized { en: "StDev (overall)", es: "Desv.Est. (general)" };
pub const capStDevWithin: Localized = Localized { en: "StDev (within)", es: "Desv.Est. (dentro)" };
pub const capHistorical: Localized = Localized { en: "{value} (historical)", es: "{value} (histórico)" };
pub const capPotential: Localized = Localized { en: "Potential (within) capability", es: "Capacidad potencial (dentro)" };
pub const capOverallCapability: Localized = Localized { en: "Overall capability", es: "Capacidad general" };
pub const capIndex: Localized = Localized { en: "Index", es: "Índice" };
pub const capLower: Localized = Localized { en: "{level}% CI lower", es: "IC de {level} %, inferior" };
pub const capUpper: Localized = Localized { en: "{level}% CI upper", es: "IC de {level} %, superior" };
pub const capLowerBound: Localized = Localized { en: "{level}% lower bound", es: "Cota inferior de {level} %" };
pub const capPerformance: Localized = Localized { en: "Performance (parts per million)", es: "Desempeño (partes por millón)" };
pub const capObserved: Localized = Localized { en: "Observed", es: "Observado" };
pub const capExpectedOverall: Localized = Localized { en: "Expected overall", es: "Esperado general" };
pub const capExpectedWithin: Localized = Localized { en: "Expected within", es: "Esperado dentro" };
pub const capPpmBelow: Localized = Localized { en: "PPM < LSL", es: "PPM < LIE" };
pub const capPpmAbove: Localized = Localized { en: "PPM > USL", es: "PPM > LSE" };
pub const capPpmTotal: Localized = Localized { en: "PPM total", es: "PPM total" };
pub const capZTable: Localized = Localized { en: "Benchmark Z (sigma level)", es: "Z de referencia (nivel sigma)" };
pub const capZBench: Localized = Localized { en: "Z.Bench", es: "Z.Bench" };
pub const capZLsl: Localized = Localized { en: "Z.LSL", es: "Z.LIE" };
pub const capZUsl: Localized = Localized { en: "Z.USL", es: "Z.LSE" };
pub const capNormality: Localized = Localized { en: "Normality test (Anderson-Darling)", es: "Prueba de normalidad (Anderson-Darling)" };
pub const capA2: Localized = Localized { en: "A²", es: "A²" };
pub const capHistogramLabel: Localized = Localized {
    en: "Capability histogram of {name}: {n} values; specification {spec}; mean {mean}; StDev within {within} and overall {overall}; Cpk {cpk}, Ppk {ppk}.",
    es: "Histograma de capacidad de {name}: {n} valores; especificación {spec}; media {mean}; desv. est. dentro {within} y general {overall}; Cpk {cpk}, Ppk {ppk}.",
};
pub const capSpecBoth: Localized = Localized { en: "{lsl} to {usl}", es: "{lsl} a {usl}" };
pub const capSpecLower: Localized = Localized { en: "at least {lsl}", es: "al menos {lsl}" };
pub const capSpecUpper: Localized = Localized { en: "at most {usl}", es: "como máximo {usl}" };
pub const capHistogramKey: Localized = Localized {
    en: "Bars count the values in each range. The solid curve is the normal distribution with the overall standard deviation, the dashed one with the standard deviation within subgroups, both centered on the mean. Dashed vertical lines mark the specification limits (red) and the target (green).",
    es: "Las barras cuentan los valores en cada rango. La curva continua es la distribución normal con la desviación estándar general; la punteada, con la desviación estándar dentro de los subgrupos; ambas centradas en la media. Las líneas verticales punteadas marcan los límites de especificación (rojo) y el objetivo (verde).",
};
pub const capSummaryKey: Localized = Localized {
    en: "From the top: the control charts, to check that the process is stable; the latest subgroups, to spot a recent change; the capability histogram; the normal probability plot, to check the normal shape; and the capability plot, where the process spread (the mean ± {half} standard deviations, within and overall) sits over the specification.",
    es: "De arriba abajo: las gráficas de control, para revisar que el proceso sea estable; los últimos subgrupos, para ver un cambio reciente; el histograma de capacidad; la gráfica de probabilidad normal, para revisar la forma normal; y la gráfica de capacidad, donde la dispersión del proceso (la media ± {half} desviaciones estándar, dentro y general) se compara con la especificación.",
};
pub const capSummaryLabel: Localized = Localized {
    en: "Capability summary of {name}: control charts, the last {count} subgroups, capability histogram, normal probability plot (AD {a2}, P-value {p}) and capability plot; Cpk {cpk}, Ppk {ppk}.",
    es: "Resumen de capacidad de {name}: gráficas de control, los últimos {count} subgrupos, histograma de capacidad, gráfica de probabilidad normal (AD {a2}, valor p {p}) y gráfica de capacidad; Cpk {cpk}, Ppk {ppk}.",
};
pub const capPlotLabel: Localized = Localized {
    en: "Capability plot: within {within}, overall {overall}, specification {spec}.",
    es: "Gráfica de capacidad: dentro {within}, general {overall}, especificación {spec}.",
};
pub const capIntervalTip: Localized = Localized { en: "{name}: {low} to {high}", es: "{name}: {low} a {high}" };
pub const capLastLabel: Localized = Localized {
    en: "{title}: the values of each, against the mean {mean}.",
    es: "{title}: los valores de cada uno, frente a la media {mean}.",
};
pub const capLastTip: Localized = Localized { en: "{At}: {value}", es: "{At}: {value}" };
pub const capExplainNoData: Localized = Localized {
    en: "{name} has too few values to estimate the process spread: a capability analysis needs at least 2.",
    es: "{name} tiene muy pocos valores para estimar la dispersión del proceso: un análisis de capacidad necesita al menos 2.",
};
pub const capExplainNoSpread: Localized = Localized {
    en: "The values of {name} do not vary, so the process spread is 0 and the indices cannot be worked out. Check that the measurements are recorded finely enough.",
    es: "Los valores de {name} no varían, así que la dispersión del proceso es 0 y los índices no se pueden calcular. Revisa que las mediciones se registren con suficiente resolución.",
};
pub const capExplainNoWithin: Localized = Localized {
    en: "There is not enough data to estimate the standard deviation within subgroups (it needs subgroups with 2 or more values, or 2 neighbouring single values), so the within indices are missing.",
    es: "No hay datos suficientes para estimar la desviación estándar dentro de los subgrupos (se necesitan subgrupos con 2 o más valores, o 2 valores individuales vecinos), así que faltan los índices dentro.",
};
pub const capExplainCpk: Localized = Localized {
    en: "Cpk is {cpk}: the nearer limit ({limit}) is {z} standard deviations within subgroups from the mean. Ppk, the same with the overall standard deviation, is {ppk}.",
    es: "Cpk es {cpk}: el límite más cercano ({limit}) está a {z} desviaciones estándar dentro de los subgrupos de la media. Ppk, lo mismo con la desviación estándar general, es {ppk}.",
};
pub const capExplainCentered: Localized = Localized {
    en: "Cp ({cp}) and Cpk are close: the process sits near the middle of the tolerance.",
    es: "Cp ({cp}) y Cpk están cerca: el proceso está cerca del centro de la tolerancia.",
};
pub const capExplainOffCenter: Localized = Localized {
    en: "Cp is {cp}, higher than Cpk: the spread would fit better if the process were centered. The mean is {offset} from the middle of the tolerance, toward the {side}; centering it would raise Cpk toward Cp.",
    es: "Cp es {cp}, más alto que Cpk: la dispersión cabría mejor si el proceso estuviera centrado. La media está a {offset} del centro de la tolerancia, hacia el {side}; centrarla subiría Cpk hacia Cp.",
};
pub const capExplainOneSided: Localized = Localized {
    en: "With one specification limit there is no tolerance width, so Cp and Pp are missing; Cpk and Ppk measure the distance to that limit.",
    es: "Con un solo límite de especificación no hay ancho de tolerancia, así que faltan Cp y Pp; Cpk y Ppk miden la distancia a ese límite.",
};
pub const capExplainShifts: Localized = Localized {
    en: "Ppk ({ppk}) is clearly below Cpk ({cpk}): the process moves between subgroups or over time more than its short-term variation shows. A control chart shows when; removing the cause would bring Ppk up toward Cpk.",
    es: "Ppk ({ppk}) está claramente por debajo de Cpk ({cpk}): el proceso se mueve entre subgrupos o con el tiempo más de lo que muestra su variación de corto plazo. Una gráfica de control muestra cuándo; quitar la causa subiría Ppk hacia Cpk.",
};
pub const capExplainStable: Localized = Localized {
    en: "Ppk ({ppk}) is close to Cpk ({cpk}): the long-term spread is about the same as the short-term spread, as in a stable process.",
    es: "Ppk ({ppk}) está cerca de Cpk ({cpk}): la dispersión de largo plazo es más o menos igual a la de corto plazo, como en un proceso estable.",
};
pub const capExplainGood: Localized = Localized {
    en: "Ppk is at least {minimum}, a common minimum (customers often ask for {critical} on new or critical characteristics).",
    es: "Ppk es al menos {minimum}, un mínimo común (los clientes suelen pedir {critical} en características nuevas o críticas).",
};
pub const capExplainBelow: Localized = Localized {
    en: "Ppk is below {minimum}, a common minimum (customers often ask for {critical} on new or critical characteristics).",
    es: "Ppk está por debajo de {minimum}, un mínimo común (los clientes suelen pedir {critical} en características nuevas o críticas).",
};
pub const capExplainPpm: Localized = Localized {
    en: "From the tails of the normal curve, about {overall} parts per million would fall outside the specification with the overall standard deviation, and {within} with the standard deviation within subgroups.",
    es: "Por las colas de la curva normal, alrededor de {overall} partes por millón caerían fuera de la especificación con la desviación estándar general, y {within} con la desviación estándar dentro de los subgrupos.",
};
pub const capExplainObservedNone: Localized = Localized {
    en: "None of the {n} values is outside the specification (a value equal to a limit counts as inside).",
    es: "Ninguno de los {n} valores está fuera de la especificación (un valor igual a un límite cuenta como dentro).",
};
pub const capExplainObservedOne: Localized = Localized {
    en: "1 of the {n} values is outside the specification ({ppm} PPM).",
    es: "1 de los {n} valores está fuera de la especificación ({ppm} PPM).",
};
pub const capExplainObserved: Localized = Localized {
    en: "{count} of the {n} values are outside the specification ({ppm} PPM).",
    es: "{count} de los {n} valores están fuera de la especificación ({ppm} PPM).",
};
pub const capExplainInterval: Localized = Localized {
    en: "With {level}% confidence, the process’s Ppk is between {low} and {high}; the interval narrows as the data grow.",
    es: "Con {level} % de confianza, el Ppk del proceso está entre {low} y {high}; el intervalo se angosta con más datos.",
};
pub const capExplainBound: Localized = Localized {
    en: "With {level}% confidence, the process’s Ppk is at least {low}.",
    es: "Con {level} % de confianza, el Ppk del proceso es al menos {low}.",
};
pub const capExplainMethod: Localized = Localized {
    en: "The standard deviation within subgroups ({sigma}) comes from {method}.",
    es: "La desviación estándar dentro de los subgrupos ({sigma}) se calcula con {method}.",
};
pub const capMethodPooled: Localized =
    Localized { en: "the pooled standard deviation divided by c4", es: "la desviación estándar combinada dividida entre c4" };
pub const capMethodPooledBiased: Localized = Localized { en: "the pooled standard deviation", es: "la desviación estándar combinada" };
pub const capMethodRbar: Localized = Localized {
    en: "the average subgroup range (Rbar) divided by d2",
    es: "el rango promedio de los subgrupos (Rbarra) dividido entre d2",
};
pub const capMethodSbar: Localized = Localized {
    en: "the average subgroup standard deviation (Sbar) divided by c4",
    es: "la desviación estándar promedio de los subgrupos (Sbarra) dividida entre c4",
};
pub const capMethodSbarBiased: Localized =
    Localized { en: "the average subgroup standard deviation (Sbar)", es: "la desviación estándar promedio de los subgrupos (Sbarra)" };
pub const capMethodAverageMr: Localized =
    Localized { en: "the average moving range divided by d2 = {d2}", es: "el rango móvil promedio dividido entre d2 = {d2}" };
pub const capMethodMedianMr: Localized =
    Localized { en: "the median moving range divided by d4 = {d4}", es: "el rango móvil mediano dividido entre d4 = {d4}" };
pub const capMethodMssd: Localized = Localized {
    en: "the square root of half the mean squared successive difference, divided by c4′",
    es: "la raíz cuadrada de la mitad de la media de las diferencias sucesivas al cuadrado, dividida entre c4′",
};
pub const capMethodMssdBiased: Localized = Localized {
    en: "the square root of half the mean squared successive difference",
    es: "la raíz cuadrada de la mitad de la media de las diferencias sucesivas al cuadrado",
};
pub const capExplainHistorical: Localized = Localized {
    en: "Where you gave a historical mean or standard deviation, the indices (and the summary’s control charts) use it instead of the estimate.",
    es: "Donde diste una media o una desviación estándar histórica, los índices (y las gráficas de control del resumen) la usan en lugar de la estimación.",
};
pub const capExplainTolerance: Localized = Localized {
    en: "The indices compare the tolerance with a process spread of {k} standard deviations instead of the usual 6.",
    es: "Los índices comparan la tolerancia con una dispersión del proceso de {k} desviaciones estándar en lugar de las 6 usuales.",
};
pub const capExplainAssumptions: Localized = Localized {
    en: "These numbers assume a stable process and normal data. Check both with a control chart and a normality test, or run the capability summary, which shows them together.",
    es: "Estos números suponen un proceso estable y datos normales. Revisa ambas cosas con una gráfica de control y una prueba de normalidad, o usa el resumen de capacidad, que las muestra juntas.",
};
pub const capExplainNormal: Localized = Localized {
    en: "The Anderson-Darling p-value is {p}: no evidence against a normal distribution, so the expected parts per million are reasonable.",
    es: "El valor p de Anderson-Darling es {p}: no hay evidencia en contra de una distribución normal, así que las partes por millón esperadas son razonables.",
};
pub const capExplainNotNormal: Localized = Localized {
    en: "The Anderson-Darling p-value is {p}: the data do not look normal, so the expected parts per million, which come from the normal curve’s tails, may be far off. Look for the reason (a mixture, a boundary) before trusting them.",
    es: "El valor p de Anderson-Darling es {p}: los datos no parecen normales, así que las partes por millón esperadas, que salen de las colas de la curva normal, pueden estar muy lejos de la realidad. Busca la razón (una mezcla, un límite físico) antes de confiar en ellas.",
};
pub const capExplainChartsFirst: Localized = Localized {
    en: "Read the control charts first: the indices only predict future output if the process is stable.",
    es: "Lee primero las gráficas de control: los índices solo predicen la producción futura si el proceso es estable.",
};
pub const capSideUsl: Localized = Localized { en: "upper limit", es: "límite superior" };
pub const capSideLsl: Localized = Localized { en: "lower limit", es: "límite inferior" };
pub const capGlossaryCp: Localized = Localized {
    en: "the tolerance (USL − LSL) divided by 6 standard deviations within subgroups: how well the spread would fit if the process were centered.",
    es: "la tolerancia (LSE − LIE) dividida entre 6 desviaciones estándar dentro de los subgrupos: qué tan bien cabría la dispersión si el proceso estuviera centrado.",
};
pub const capGlossaryCpk: Localized = Localized {
    en: "the distance from the mean to the nearer limit divided by 3 standard deviations within subgroups; it drops as the mean moves off center. CPL and CPU are the same for each limit.",
    es: "la distancia de la media al límite más cercano dividida entre 3 desviaciones estándar dentro de los subgrupos; baja cuando la media se aleja del centro. CPL y CPU son lo mismo para cada límite.",
};
pub const capGlossaryPp: Localized = Localized {
    en: "Cp and Cpk with the overall standard deviation: what the process actually delivered over the period of the data, shifts between subgroups included.",
    es: "Cp y Cpk con la desviación estándar general: lo que el proceso realmente entregó en el periodo de los datos, incluidos los cambios entre subgrupos.",
};
pub const capGlossaryCpm: Localized = Localized {
    en: "like Pp, but the spread is measured around the target, √(Σ(x − T)²/N), so it also drops when the mean is off target.",
    es: "como Pp, pero la dispersión se mide alrededor del objetivo, √(Σ(x − T)²/N), así que también baja cuando la media se aleja del objetivo.",
};
pub const capGlossaryPpm: Localized = Localized {
    en: "parts per million outside the specification: observed in the data, or expected from the normal curve with each standard deviation.",
    es: "partes por millón fuera de la especificación: observadas en los datos o esperadas según la curva normal con cada desviación estándar.",
};
pub const capGlossaryWithin: Localized = Localized {
    en: "the short-term standard deviation, from the variation inside subgroups (or between neighbouring single values).",
    es: "la desviación estándar de corto plazo, de la variación dentro de los subgrupos (o entre valores individuales vecinos).",
};
pub const capGlossaryOverall: Localized = Localized {
    en: "the ordinary sample standard deviation of all the values, which also includes shifts between subgroups.",
    es: "la desviación estándar muestral de todos los valores, que también incluye los cambios entre subgrupos.",
};
pub const capGlossaryZ: Localized = Localized {
    en: "the expected total proportion out of specification written as a distance on the standard normal scale (the \"sigma level\", without the 1.5 shift some tables add). Z.LSL and Z.USL are each limit’s distance from the mean in standard deviations.",
    es: "la proporción total esperada fuera de especificación escrita como una distancia en la escala normal estándar (el \"nivel sigma\", sin el corrimiento de 1.5 que agregan algunas tablas). Z.LIE y Z.LSE son la distancia de cada límite a la media en desviaciones estándar.",
};
pub const capGlossaryCi: Localized = Localized {
    en: "the range likely to hold the process’s true index; the indices are estimates from a sample, and small samples give wide intervals.",
    es: "el rango que probablemente contiene el índice verdadero del proceso; los índices son estimaciones de una muestra, y las muestras pequeñas dan intervalos amplios.",
};
pub const rcTitle: Localized = Localized { en: "Run chart of {name}", es: "Gráfica de corridas de {name}" };
pub const rcMedianLabel: Localized = Localized { en: "Median={value}", es: "Mediana={value}" };
pub const rcSubgroup: Localized = Localized { en: "Subgroup", es: "Subgrupo" };
pub const rcPointSubgroup: Localized = Localized { en: "subgroup {i}", es: "subgrupo {i}" };
pub const rcYMean: Localized = Localized { en: "Subgroup mean", es: "Media del subgrupo" };
pub const rcYMedian: Localized = Localized { en: "Subgroup median", es: "Mediana del subgrupo" };
pub const rcLabel: Localized = Localized {
    en: "{title}: {n} points in time order around a median of {median}; {runs} runs about the median and {updown} runs up or down.",
    es: "{title}: {n} puntos en orden de tiempo alrededor de una mediana de {median}; {runs} corridas alrededor de la mediana y {updown} corridas hacia arriba o hacia abajo.",
};
pub const rcKey: Localized = Localized {
    en: "Points in time order, joined by a line; the green line is the median of the points.",
    es: "Puntos en orden de tiempo, unidos por una línea; la línea verde es la mediana de los puntos.",
};
pub const rcKeyObservations: Localized = Localized {
    en: "Small grey dots are the values in each subgroup.",
    es: "Los puntos grises pequeños son los valores de cada subgrupo.",
};
pub const rcAboutCaption: Localized = Localized { en: "Runs about the median", es: "Corridas alrededor de la mediana" };
pub const rcUpDownCaption: Localized = Localized { en: "Runs up or down", es: "Corridas hacia arriba o hacia abajo" };
pub const rcPoints: Localized = Localized { en: "Points", es: "Puntos" };
pub const rcRuns: Localized = Localized { en: "Runs", es: "Corridas" };
pub const rcExpected: Localized = Localized { en: "Expected runs", es: "Corridas esperadas" };
pub const rcLongest: Localized = Localized { en: "Longest run", es: "Corrida más larga" };
pub const rcLongestTitle: Localized = Localized { en: "Points in the longest run", es: "Puntos de la corrida más larga" };
pub const rcPClustering: Localized = Localized { en: "P clustering", es: "P agrupamiento" };
pub const rcPMixtures: Localized = Localized { en: "P mixtures", es: "P mezclas" };
pub const rcPTrends: Localized = Localized { en: "P trends", es: "P tendencias" };
pub const rcPOscillation: Localized = Localized { en: "P oscillation", es: "P oscilación" };
pub const rcPTitle: Localized =
    Localized { en: "Approximate p-value, from the normal approximation", es: "Valor p aproximado, por la aproximación normal" };
pub const rcExplainPoints: Localized =
    Localized { en: "{name}: {n} points around a median of {median}.", es: "{name}: {n} puntos alrededor de una mediana de {median}." };
pub const rcExplainGroupedMean: Localized =
    Localized { en: "Each point is the mean of a subgroup.", es: "Cada punto es la media de un subgrupo." };
pub const rcExplainGroupedMedian: Localized =
    Localized { en: "Each point is the median of a subgroup.", es: "Cada punto es la mediana de un subgrupo." };
pub const rcExplainClustering: Localized = Localized {
    en: "There are fewer runs about the median than chance would give ({runs}, where about {expected} are expected; p = {p} for clustering): the points tend to stay on one side for a while, as when the process shifts, drifts or moves in cycles.",
    es: "Hay menos corridas alrededor de la mediana de las que daría el azar ({runs}, cuando se esperan unas {expected}; p = {p} para agrupamiento): los puntos tienden a quedarse de un lado por un tiempo, como cuando el proceso se desplaza, se desvía o va en ciclos.",
};
pub const rcExplainMixtures: Localized = Localized {
    en: "There are more runs about the median than chance would give ({runs}, where about {expected} are expected; p = {p} for mixtures): the points cross the median too often, as when the data mix two sources taken in turn, such as two machines or two operators.",
    es: "Hay más corridas alrededor de la mediana de las que daría el azar ({runs}, cuando se esperan unas {expected}; p = {p} para mezclas): los puntos cruzan la mediana demasiado seguido, como cuando los datos mezclan dos fuentes tomadas por turnos, como dos máquinas o dos operadores.",
};
pub const rcExplainAboutRandom: Localized = Localized {
    en: "The {runs} runs about the median are close to the {expected} that chance would give (p = {p1} for clustering and {p2} for mixtures): no sign of clustering or mixtures.",
    es: "Las {runs} corridas alrededor de la mediana están cerca de las {expected} que daría el azar (p = {p1} para agrupamiento y {p2} para mezclas): no hay señal de agrupamiento ni de mezclas.",
};
pub const rcExplainTrends: Localized = Localized {
    en: "There are fewer runs up or down than chance would give ({runs}, where about {expected} are expected; p = {p} for trends): the points keep rising or falling for a while, a sign of a trend.",
    es: "Hay menos corridas hacia arriba o hacia abajo de las que daría el azar ({runs}, cuando se esperan unas {expected}; p = {p} para tendencias): los puntos siguen subiendo o bajando por un tiempo, señal de una tendencia.",
};
pub const rcExplainOscillation: Localized = Localized {
    en: "There are more runs up or down than chance would give ({runs}, where about {expected} are expected; p = {p} for oscillation): the points zigzag up and down, as when a process is adjusted after every reading.",
    es: "Hay más corridas hacia arriba o hacia abajo de las que daría el azar ({runs}, cuando se esperan unas {expected}; p = {p} para oscilación): los puntos suben y bajan en zigzag, como cuando el proceso se ajusta después de cada lectura.",
};
pub const rcExplainUpDownRandom: Localized = Localized {
    en: "The {runs} runs up or down are close to the {expected} that chance would give (p = {p1} for trends and {p2} for oscillation): no sign of trends or oscillation.",
    es: "Las {runs} corridas hacia arriba o hacia abajo están cerca de las {expected} que daría el azar (p = {p1} para tendencias y {p2} para oscilación): no hay señal de tendencias ni de oscilación.",
};
pub const rcExplainLongest: Localized = Localized {
    en: "The longest run about the median has {k} points, from {from} to {to}.",
    es: "La corrida más larga alrededor de la mediana tiene {k} puntos, de {from} a {to}.",
};
pub const rcExplainNoAbout: Localized = Localized {
    en: "No point lies above the median, so the runs about it cannot be tested.",
    es: "Ningún punto queda por encima de la mediana, así que las corridas alrededor de ella no se pueden probar.",
};
pub const rcExplainOnMedianOne: Localized = Localized {
    en: "1 point lies on the median; it counts as below it.",
    es: "1 punto queda sobre la mediana; cuenta como debajo de ella.",
};
pub const rcExplainOnMedian: Localized = Localized {
    en: "{k} points lie on the median; they count as below it.",
    es: "{k} puntos quedan sobre la mediana; cuentan como debajo de ella.",
};
pub const rcExplainFlatOne: Localized = Localized {
    en: "Two points in a row are equal once; that step neither rises nor falls, so it is left out of the runs up or down.",
    es: "Dos puntos seguidos son iguales una vez; ese paso ni sube ni baja, así que se deja fuera de las corridas hacia arriba o abajo.",
};
pub const rcExplainUpDownNone: Localized = Localized {
    en: "Every point repeats the one before, so there is no rise or fall to test for trends or oscillation.",
    es: "Cada punto repite al anterior, así que no hay subidas ni bajadas que probar para tendencias u oscilación.",
};
pub const rcExplainFlat: Localized = Localized {
    en: "Two points in a row are equal {k} times; those steps neither rise nor fall, so they are left out of the runs up or down.",
    es: "Dos puntos seguidos son iguales {k} veces; esos pasos ni suben ni bajan, así que se dejan fuera de las corridas hacia arriba o abajo.",
};
pub const rcExplainFew: Localized = Localized {
    en: "With fewer than 10 points the p-values, from a normal approximation, are rough.",
    es: "Con menos de 10 puntos los valores p, que vienen de una aproximación normal, son burdos.",
};
pub const rcExplainNoData: Localized = Localized { en: "{name} has no values to plot.", es: "{name} no tiene valores que graficar." };
pub const rcExplainSignal: Localized = Localized {
    en: "A p-value below 0.05 suggests a pattern that chance alone rarely gives; look at the chart for where it happens.",
    es: "Un valor p menor que 0,05 sugiere un patrón que el azar rara vez da; busca en la gráfica dónde ocurre.",
};
pub const rcGlossaryAboutTerm: Localized = Localized { en: "run about the median", es: "corrida alrededor de la mediana" };
pub const rcGlossaryAbout: Localized = Localized {
    en: "one or more points in a row on the same side of the median; a point on the median counts as below it.",
    es: "uno o más puntos seguidos del mismo lado de la mediana; un punto sobre la mediana cuenta como debajo de ella.",
};
pub const rcGlossaryUpDownTerm: Localized = Localized { en: "run up or down", es: "corrida hacia arriba o hacia abajo" };
pub const rcGlossaryUpDown: Localized = Localized {
    en: "points in a row that keep rising, or keep falling; a step to an equal value belongs to a run down. Its length counts its points.",
    es: "puntos seguidos que siguen subiendo, o siguen bajando; un paso a un valor igual pertenece a una corrida hacia abajo. Su longitud cuenta sus puntos.",
};
pub const rcGlossaryClusteringTerm: Localized = Localized { en: "clustering and mixtures", es: "agrupamiento y mezclas" };
pub const rcGlossaryClustering: Localized = Localized {
    en: "too few runs about the median (points bunched on one side) and too many (points that keep crossing the median), compared with random data.",
    es: "muy pocas corridas alrededor de la mediana (puntos amontonados de un lado) y demasiadas (puntos que cruzan la mediana una y otra vez), comparado con datos aleatorios.",
};
pub const rcGlossaryTrendsTerm: Localized = Localized { en: "trends and oscillation", es: "tendencias y oscilación" };
pub const rcGlossaryTrends: Localized = Localized {
    en: "too few runs up or down (long climbs or falls) and too many (a zigzag), compared with random data.",
    es: "muy pocas corridas hacia arriba o hacia abajo (subidas o bajadas largas) y demasiadas (un zigzag), comparado con datos aleatorios.",
};
pub const paTitle: Localized = Localized { en: "Pareto chart of {name}", es: "Diagrama de Pareto de {name}" };
pub const paTitleBy: Localized =
    Localized { en: "Pareto chart of {name}, {by} = {group}", es: "Diagrama de Pareto de {name}, {by} = {group}" };
pub const paCount: Localized = Localized { en: "Count", es: "Conteo" };
pub const paPercent: Localized = Localized { en: "Percent", es: "Porcentaje" };
pub const paCumulative: Localized = Localized { en: "Cum %", es: "% acum." };
pub const paCumulativeTitle: Localized = Localized { en: "Cumulative percent", es: "Porcentaje acumulado" };
pub const paCategory: Localized = Localized { en: "Category", es: "Categoría" };
pub const paOther: Localized = Localized { en: "Other", es: "Otros" };
pub const paOtherTip: Localized = Localized { en: "Other ({count} categories)", es: "Otros ({count} categorías)" };
pub const paTip: Localized = Localized { en: "{label}: {count} ({percent})", es: "{label}: {count} ({percent})" };
pub const paCumulativeTip: Localized = Localized { en: "Cumulative through {label}: {percent}", es: "Acumulado hasta {label}: {percent}" };
pub const paLabel: Localized = Localized {
    en: "{title}: {k} bars from the largest down, totalling {total}; the largest is {top} with {percent}.",
    es: "{title}: {k} barras de la mayor a la menor, con un total de {total}; la mayor es {top} con {percent}.",
};
pub const paKey: Localized = Localized {
    en: "Bars from the largest category down; the red line is the cumulative percent, read on the right axis.",
    es: "Barras de la categoría mayor a la menor; la línea roja es el porcentaje acumulado, que se lee en el eje derecho.",
};
pub const paKeyOther: Localized = Localized {
    en: "The grey bar, Other, combines the smallest categories.",
    es: "La barra gris, Otros, junta las categorías más pequeñas.",
};
pub const paExplainTotal: Localized = Localized {
    en: "{categories}, {total} in all. The largest, {top}, accounts for {percent} of the total.",
    es: "{categories}, {total} en total. La mayor, {top}, representa el {percent} del total.",
};
pub const paExplainTotalBy: Localized = Localized {
    en: "{group}: {categories}, {total} in all. The largest, {top}, accounts for {percent} of the total.",
    es: "{group}: {categories}, {total} en total. La mayor, {top}, representa el {percent} del total.",
};
pub const paCategoriesOne: Localized = Localized { en: "1 category", es: "1 categoría" };
pub const paCategoriesMany: Localized = Localized { en: "{k} categories", es: "{k} categorías" };
pub const paExplainVital: Localized = Localized {
    en: "The first {m} of the {k} categories ({names}) account for {percent} of the total: those are the vital few to work on first.",
    es: "Las primeras {m} de las {k} categorías ({names}) representan el {percent} del total: son los pocos vitales con los que conviene empezar.",
};
pub const paExplainFlat: Localized = Localized {
    en: "It takes {m} of the {k} categories to reach 80% of the total, so the problem is spread more evenly than the usual pattern of a few large categories and many small ones. Look for another way to group the problems, or weigh them by a measure such as cost.",
    es: "Se necesitan {m} de las {k} categorías para llegar al 80% del total: el problema está más repartido que en el patrón habitual de pocas categorías grandes y muchas pequeñas. Busca otra forma de agrupar los problemas, o pondéralos con una medida como el costo.",
};
pub const paExplainOther: Localized = Localized {
    en: "Other combines the {count} smallest categories ({percent} of the total), after the cumulative percent passed {combine}%.",
    es: "Otros junta las {count} categorías más pequeñas ({percent} del total), después de que el porcentaje acumulado pasó del {combine}%.",
};
pub const paExplainMissingOne: Localized = Localized {
    en: "1 row without a category, or with a missing or negative count, was left out.",
    es: "Se omitió 1 fila sin categoría, o con un conteo faltante o negativo.",
};
pub const paExplainMissing: Localized = Localized {
    en: "{n} rows without a category, or with a missing or negative count, were left out.",
    es: "Se omitieron {n} filas sin categoría, o con un conteo faltante o negativo.",
};
pub const paExplainMissingBy: Localized =
    Localized { en: "{n} rows without a value of {by} were left out.", es: "Se omitieron {n} filas sin valor de {by}." };
pub const paExplainEmpty: Localized = Localized {
    en: "There is nothing to count: no row has a category and a valid count.",
    es: "No hay nada que contar: ninguna fila tiene categoría y un conteo válido.",
};
pub const paExplainZero: Localized =
    Localized { en: "Every count is zero, so there are no percents.", es: "Todos los conteos son cero, así que no hay porcentajes." };
pub const paGlossaryParetoTerm: Localized = Localized { en: "Pareto principle", es: "principio de Pareto" };
pub const paGlossaryPareto: Localized = Localized {
    en: "most of a problem usually comes from a few of its causes (the vital few), and the rest from many small ones; the chart shows which is which.",
    es: "la mayor parte de un problema suele venir de unas pocas de sus causas (los pocos vitales), y el resto de muchas pequeñas; la gráfica muestra cuáles son cuáles.",
};
pub const paGlossaryCumulative: Localized = Localized {
    en: "the share of the total held by a bar and all the bars before it.",
    es: "la parte del total que suman una barra y todas las anteriores.",
};
pub const paGlossaryOther: Localized = Localized {
    en: "one bar for the smallest categories, once the bars before it pass the chosen cumulative percent; it is always last, whatever its size.",
    es: "una barra para las categorías más pequeñas, una vez que las barras anteriores pasan el porcentaje acumulado elegido; siempre va al final, sea cual sea su tamaño.",
};
pub const ckTitle: Localized = Localized { en: "Chunky-data check of {name}", es: "Revisión de resolución de datos de {name}" };
pub const ckChartTitle: Localized =
    Localized { en: "Range chart of {name} with the possible ranges", es: "Gráfica de rangos de {name} con los rangos posibles" };
pub const ckChartTitleMR: Localized = Localized {
    en: "Moving range chart of {name} with the possible ranges",
    es: "Gráfica de rangos móviles de {name} con los rangos posibles",
};
pub const ckLabel: Localized = Localized {
    en: "{title}: {n} ranges; {count} possible values of the range lie within the limits, up to {ucl}.",
    es: "{title}: {n} rangos; {count} valores posibles del rango quedan dentro de los límites, hasta {ucl}.",
};
pub const ckKey: Localized = Localized {
    en: "The dashed lines mark the values the range can take, multiples of the increment ({increment}); the red lines are the limits of the range chart.",
    es: "Las líneas punteadas marcan los valores que puede tomar el rango, múltiplos del incremento ({increment}); las líneas rojas son los límites de la gráfica de rangos.",
};
pub const ckKeyMany: Localized = Localized {
    en: "The red lines are the limits of the range chart; the possible values are too many to draw.",
    es: "Las líneas rojas son los límites de la gráfica de rangos; los valores posibles son demasiados para dibujarlos.",
};
pub const ckDataCaption: Localized = Localized { en: "Data", es: "Datos" };
pub const ckLimitsCaption: Localized = Localized { en: "Possible values within the limits", es: "Valores posibles dentro de los límites" };
pub const ckIncrement: Localized = Localized { en: "Increment", es: "Incremento" };
pub const ckIncrementTitle: Localized = Localized { en: "The step between recorded values", es: "El paso entre los valores registrados" };
pub const ckDistinct: Localized = Localized { en: "Distinct values", es: "Valores distintos" };
pub const ckRangesOf: Localized = Localized { en: "Ranges of", es: "Rangos de" };
pub const ckMoving: Localized = Localized { en: "moving ranges", es: "rangos móviles" };
pub const ckSubgroupsOf: Localized = Localized { en: "subgroups of {n}", es: "subgrupos de {n}" };
pub const ckRanges: Localized = Localized { en: "Ranges", es: "Rangos" };
pub const ckZeros: Localized = Localized { en: "Zero ranges", es: "Rangos cero" };
pub const ckValues: Localized = Localized { en: "Possible values", es: "Valores posibles" };
pub const ckValuesTitle: Localized = Localized {
    en: "Multiples of the increment, zero among them, that lie within the limits",
    es: "Múltiplos del incremento, el cero entre ellos, que quedan dentro de los límites",
};
pub const ckVerdict: Localized = Localized { en: "Verdict", es: "Resolución" };
pub const ckAdequate: Localized = Localized { en: "adequate", es: "adecuada" };
pub const ckBorderline: Localized = Localized { en: "borderline", es: "en el límite" };
pub const ckChunky: Localized = Localized { en: "chunky", es: "poca" };
pub const ckSevere: Localized = Localized { en: "severely chunky", es: "muy poca" };
pub const ckGiven: Localized = Localized { en: "{value} (given)", es: "{value} (dado)" };
pub const ckExplainIncrement: Localized = Localized {
    en: "{name} was recorded in steps of {increment}: {distinct} different values among {n}.",
    es: "{name} se registró en pasos de {increment}: {distinct} valores distintos entre {n}.",
};
pub const ckExplainGiven: Localized = Localized {
    en: "With the increment you gave, {increment}, the range of {name} can only take multiples of it ({distinct} different values among the {n} recorded).",
    es: "Con el incremento que diste, {increment}, el rango de {name} solo puede tomar múltiplos de él ({distinct} valores distintos entre los {n} registrados).",
};
pub const ckExplainConstant: Localized = Localized {
    en: "All {n} values of {name} are equal: the data show no variation at all, so the measurements cannot tell one part from another. Use a finer gage.",
    es: "Los {n} valores de {name} son iguales: los datos no muestran ninguna variación, así que las mediciones no distinguen una pieza de otra. Usa un instrumento más fino.",
};
pub const ckExplainAdequate: Localized = Localized {
    en: "Within the limits of the chart for {kind} (up to {ucl}), the range can take {count} values, more than {borderline}: the data are fine enough to show the process’s variation.",
    es: "Dentro de los límites de la gráfica para {kind} (hasta {ucl}), el rango puede tomar {count} valores, más de {borderline}: los datos tienen resolución suficiente para mostrar la variación del proceso.",
};
pub const ckExplainBorderline: Localized = Localized {
    en: "Within the limits of the chart for {kind} (up to {ucl}), the range can take {count} values: right at the borderline. The chart may give a few false alarms; one more decimal in the data would help.",
    es: "Dentro de los límites de la gráfica para {kind} (hasta {ucl}), el rango puede tomar {count} valores: justo en el límite. La gráfica puede dar algunas falsas alarmas; un decimal más en los datos ayudaría.",
};
pub const ckExplainChunky: Localized = Localized {
    en: "Within the limits of the chart for {kind} (up to {ucl}), the range can take only {count} values: the data are chunky. The limits come out too tight and the chart will show signals that are not real. Record one more decimal, or measure with a finer gage.",
    es: "Dentro de los límites de la gráfica para {kind} (hasta {ucl}), el rango solo puede tomar {count} valores: los datos tienen poca resolución. Los límites salen demasiado estrechos y la gráfica mostrará señales que no son reales. Registra un decimal más, o mide con un instrumento más fino.",
};
pub const ckExplainSevere: Localized = Localized {
    en: "Within the limits of the chart for {kind} (up to {ucl}), the range can take only {count}: the data are severely chunky, and the measurements hide the process’s variation. Record at least one more decimal, or measure with a finer gage, before using control charts or capability on these data.",
    es: "Dentro de los límites de la gráfica para {kind} (hasta {ucl}), el rango solo puede tomar {count}: los datos tienen muy poca resolución y las mediciones ocultan la variación del proceso. Registra al menos un decimal más, o mide con un instrumento más fino, antes de usar gráficas de control o capacidad con estos datos.",
};
pub const ckValuesOne: Localized = Localized { en: "1 value", es: "1 valor" };
pub const ckValuesMany: Localized = Localized { en: "{count} values", es: "{count} valores" };
pub const ckExplainZeros: Localized =
    Localized { en: "{zeros} of the {ranges} ranges are zero.", es: "{zeros} de los {ranges} rangos son cero." };
pub const ckExplainNoRanges: Localized = Localized {
    en: "{name} has no ranges to check: it needs two values in a row, or subgroups of 2 or more.",
    es: "{name} no tiene rangos que revisar: necesita dos valores seguidos, o subgrupos de 2 o más.",
};
pub const ckExplainRule: Localized = Localized {
    en: "The rule (Wheeler): with moving ranges and subgroups of 2, three or fewer possible values within the limits mean chunky data and four is the borderline; with subgroups of 3 or more, four or fewer mean chunky data and five is the borderline.",
    es: "La regla (Wheeler): con rangos móviles y subgrupos de 2, tres o menos valores posibles dentro de los límites indican poca resolución y cuatro es el límite; con subgrupos de 3 o más, cuatro o menos indican poca resolución y cinco es el límite.",
};
pub const ckGlossaryIncrementTerm: Localized = Localized { en: "measurement increment", es: "incremento de medición" };
pub const ckGlossaryIncrement: Localized = Localized {
    en: "the smallest step between recorded values, such as 0.01 mm; found as the greatest common divisor of the differences between the values.",
    es: "el paso más pequeño entre los valores registrados, como 0,01 mm; se encuentra como el máximo común divisor de las diferencias entre los valores.",
};
pub const ckGlossaryChunkyTerm: Localized = Localized { en: "chunky data", es: "datos con poca resolución" };
pub const ckGlossaryChunky: Localized = Localized {
    en: "data recorded so coarsely that the variation between readings is lost in the rounding: many ranges come out zero and the control limits come out too tight.",
    es: "datos registrados de forma tan burda que la variación entre lecturas se pierde en el redondeo: muchos rangos salen cero y los límites de control salen demasiado estrechos.",
};
pub const ckGlossaryValuesTerm: Localized = Localized { en: "possible values of the range", es: "valores posibles del rango" };
pub const ckGlossaryValues: Localized = Localized {
    en: "a range is a difference of recorded values, so it can only be 0, 1, 2… times the increment; the check counts how many of these fall within the range chart’s limits.",
    es: "un rango es una diferencia de valores registrados, así que solo puede ser 0, 1, 2… veces el incremento; la revisión cuenta cuántos de ellos caen dentro de los límites de la gráfica de rangos.",
};
pub const ceTitle: Localized = Localized { en: "Cause-and-effect diagram", es: "Diagrama de causa y efecto" };
pub const ceTitleFor: Localized = Localized { en: "Cause-and-effect diagram for {effect}", es: "Diagrama de causa y efecto de {effect}" };
pub const ceEffect: Localized = Localized { en: "Effect", es: "Efecto" };
pub const ceMore: Localized = Localized { en: "+{count} more", es: "+{count} más" };
pub const ceLabel: Localized =
    Localized { en: "{title}: {k} branches with {n} possible causes. {list}", es: "{title}: {k} ramas con {n} causas posibles. {list}" };
pub const ceBranch: Localized = Localized { en: "Branch", es: "Rama" };
pub const ceCauses: Localized = Localized { en: "Causes", es: "Causas" };
pub const ceCount: Localized = Localized { en: "N", es: "N" };
pub const ceCountTitle: Localized = Localized { en: "Number of causes on the branch", es: "Número de causas en la rama" };
pub const ceNoCauses: Localized = Localized { en: "(none yet)", es: "(ninguna aún)" };
pub const ceExplainCount: Localized = Localized {
    en: "The diagram lists {causes} of {effect} on {branches}. The branch with the most is {top} ({count}).",
    es: "El diagrama lista {causes} de {effect} en {branches}. La rama con más es {top} ({count}).",
};
pub const ceCausesOne: Localized = Localized { en: "1 possible cause", es: "1 causa posible" };
pub const ceCausesMany: Localized = Localized { en: "{n} possible causes", es: "{n} causas posibles" };
pub const ceBranchesOne: Localized = Localized { en: "1 branch", es: "1 rama" };
pub const ceBranchesMany: Localized = Localized { en: "{k} branches", es: "{k} ramas" };
pub const ceTheEffect: Localized = Localized { en: "the effect", es: "el efecto" };
pub const ceExplainNone: Localized = Localized {
    en: "No causes are listed yet. Type them in a column per branch, one cause per row, and run the diagram again.",
    es: "Aún no hay causas. Escríbelas en una columna por rama, una causa por fila, y vuelve a generar el diagrama.",
};
pub const ceExplainEmpty: Localized = Localized { en: "No causes yet under: {labels}.", es: "Aún no hay causas en: {labels}." };
pub const ceExplainCrowded: Localized = Localized {
    en: "The diagram writes up to 12 causes per branch; the table lists them all.",
    es: "El diagrama escribe hasta 12 causas por rama; la tabla las lista todas.",
};
pub const ceExplainNext: Localized = Localized {
    en: "A cause on the diagram is a suspect, not a finding: check the likeliest ones with data, for example with a run chart, a Pareto chart or a designed experiment.",
    es: "Una causa en el diagrama es una sospecha, no un hallazgo: comprueba las más probables con datos, por ejemplo con una gráfica de corridas, un diagrama de Pareto o un experimento diseñado.",
};
pub const ceGlossaryEffectTerm: Localized = Localized { en: "effect", es: "efecto" };
pub const ceGlossaryEffect: Localized = Localized {
    en: "the problem being studied, stated as a measurable result, such as \"shaft diameter too large\", at the head of the diagram.",
    es: "el problema que se estudia, dicho como un resultado medible, como \"diámetro del eje demasiado grande\", en la cabeza del diagrama.",
};
pub const ceGlossaryBranchTerm: Localized = Localized { en: "branch", es: "rama" };
pub const ceGlossaryBranch: Localized = Localized {
    en: "a family of causes, such as personnel, machines, materials, methods, measurements and environment (the usual six).",
    es: "una familia de causas, como personal, máquinas, materiales, métodos, mediciones y medio ambiente (las seis habituales).",
};
pub const dpDistribution: Localized = Localized { en: "Distribution", es: "Distribución" };
pub const dpArea: Localized = Localized { en: "Area", es: "Área" };
pub const dpBothTails: Localized = Localized { en: "Both tails", es: "Ambas colas" };
pub const dpProbability: Localized = Localized { en: "Probability", es: "Probabilidad" };
pub const dpDensity: Localized = Localized { en: "Density", es: "Densidad" };
pub const dpDensityOrProbability: Localized = Localized { en: "Density or probability", es: "Densidad o probabilidad" };
pub const dpShadedCaption: Localized = Localized { en: "Shaded area", es: "Área sombreada" };
pub const dpPlotTitle: Localized = Localized { en: "Distribution plot", es: "Gráfica de distribución" };
pub const dpPlotLabel: Localized = Localized { en: "Distribution plot of {names}", es: "Gráfica de distribución de {names}" };
pub const dpExplainMany: Localized = Localized {
    en: "The graph overlays {n} distributions, so you can compare where each one centers and how widely it spreads.",
    es: "La gráfica superpone {n} distribuciones, para que compares dónde se centra cada una y qué tanto se dispersa.",
};
pub const dpExplainMoments: Localized = Localized {
    en: "{name}: its mean is {mean} and its standard deviation {sd}.",
    es: "{name}: su media es {mean} y su desviación estándar {sd}.",
};
pub const dpExplainNoMoments: Localized = Localized {
    en: "A mean or standard deviation shown as * does not exist: the tails are so heavy that it is infinite or undefined, as for the t distribution with 2 or fewer degrees of freedom.",
    es: "Una media o desviación estándar que aparece como * no existe: las colas son tan pesadas que es infinita o no está definida, como en la distribución t con 2 grados de libertad o menos.",
};
pub const dpExplainCurve: Localized = Localized {
    en: "Values are most likely where the curve is high. The area under the curve between two values is the probability of a value between them, and the whole area is 1.",
    es: "Los valores son más probables donde la curva es alta. El área bajo la curva entre dos valores es la probabilidad de un valor entre ellos, y el área completa es 1.",
};
pub const dpExplainBars: Localized = Localized {
    en: "Each bar is the probability of one value, and all the bars add up to 1.",
    es: "Cada barra es la probabilidad de un valor, y todas las barras suman 1.",
};
pub const dpShadeRight: Localized = Localized {
    en: "The shaded area is the probability of a value of {a} or more: P(X ≥ {a}) = {p}.",
    es: "El área sombreada es la probabilidad de un valor de {a} o más: P(X ≥ {a}) = {p}.",
};
pub const dpShadeLeft: Localized = Localized {
    en: "The shaded area is the probability of a value of {a} or less: P(X ≤ {a}) = {p}.",
    es: "El área sombreada es la probabilidad de un valor de {a} o menos: P(X ≤ {a}) = {p}.",
};
pub const dpShadeBoth: Localized = Localized {
    en: "The shaded area is the probability of a value of {a} or less, or of {b} or more: {p} in all, {p1} in the left tail and {p2} in the right.",
    es: "El área sombreada es la probabilidad de un valor de {a} o menos, o de {b} o más: {p} en total, {p1} en la cola izquierda y {p2} en la derecha.",
};
pub const dpShadeMiddle: Localized = Localized {
    en: "The shaded area is the probability of a value from {a} to {b}: P({a} ≤ X ≤ {b}) = {p}.",
    es: "El área sombreada es la probabilidad de un valor de {a} a {b}: P({a} ≤ X ≤ {b}) = {p}.",
};
pub const dpCutRight: Localized = Localized {
    en: "The right tail with probability {target} starts at {a}: P(X ≥ {a}) = {p}.",
    es: "La cola derecha con probabilidad {target} empieza en {a}: P(X ≥ {a}) = {p}.",
};
pub const dpCutLeft: Localized = Localized {
    en: "The left tail with probability {target} ends at {a}: P(X ≤ {a}) = {p}.",
    es: "La cola izquierda con probabilidad {target} termina en {a}: P(X ≤ {a}) = {p}.",
};
pub const dpCutBoth: Localized = Localized {
    en: "With {target} split evenly between the tails, the left one ends at {a} and the right one starts at {b}: P(X ≤ {a}) = {p1} and P(X ≥ {b}) = {p2}.",
    es: "Con {target} repartido por igual entre las colas, la izquierda termina en {a} y la derecha empieza en {b}: P(X ≤ {a}) = {p1} y P(X ≥ {b}) = {p2}.",
};
pub const dpCutMiddle: Localized = Localized {
    en: "The middle area with probability {target} runs from {a} to {b}: P({a} ≤ X ≤ {b}) = {p}.",
    es: "El área central con probabilidad {target} va de {a} a {b}: P({a} ≤ X ≤ {b}) = {p}.",
};
pub const dpCutDiscrete: Localized = Localized {
    en: "Counts go in whole steps, so a tail rarely holds exactly the probability asked for: each tail is the largest one that does not exceed its share.",
    es: "Los conteos van en pasos enteros, así que una cola rara vez tiene exactamente la probabilidad pedida: cada cola es la más grande que no pasa de su parte.",
};
pub const dpKeyCurve: Localized = Localized {
    en: "The curve shows the density: the area under it between two values is the probability of a value between them.",
    es: "La curva muestra la densidad: el área bajo ella entre dos valores es la probabilidad de un valor entre ellos.",
};
pub const dpKeyBars: Localized =
    Localized { en: "Each bar shows the probability of that value.", es: "Cada barra muestra la probabilidad de ese valor." };
pub const dpKeyMixed: Localized = Localized {
    en: "Curves show densities (the area under a curve between two values is the probability of a value between them); bars show the probability of each count.",
    es: "Las curvas muestran densidades (el área bajo una curva entre dos valores es la probabilidad de un valor entre ellos); las barras muestran la probabilidad de cada conteo.",
};
pub const dpKeyShade: Localized = Localized {
    en: "The shaded area’s probability is written over it, and dashed lines mark where it starts and ends.",
    es: "La probabilidad del área sombreada está escrita sobre ella, y líneas punteadas marcan dónde empieza y termina.",
};
pub const dpTail: Localized = Localized { en: "Tail", es: "Cola" };
pub const dpGlossaryProbability: Localized = Localized {
    en: "for a distribution of counts, the chance of each value, P(X = x); together they add up to 1.",
    es: "en una distribución de conteos, la probabilidad de cada valor, P(X = x); juntas suman 1.",
};
pub const dpGlossaryDensity: Localized = Localized {
    en: "for a continuous distribution, how closely the probability packs around each value. A density is not a probability (it can be above 1); areas under it are.",
    es: "en una distribución continua, qué tan concentrada está la probabilidad alrededor de cada valor. Una densidad no es una probabilidad (puede pasar de 1); las áreas bajo ella sí lo son.",
};
pub const dpGlossaryTail: Localized = Localized {
    en: "the values at one end of a distribution, beyond a cut. Tail areas give p-values, critical values and the fraction out of specification.",
    es: "los valores en un extremo de una distribución, más allá de un corte. Las áreas de las colas dan valores p, valores críticos y la fracción fuera de especificación.",
};
pub const ppNameNormal: Localized = Localized { en: "normal", es: "normal" };
pub const ppNameLognormal: Localized = Localized { en: "lognormal", es: "lognormal" };
pub const ppNameExponential: Localized = Localized { en: "exponential", es: "exponencial" };
pub const ppNameWeibull: Localized = Localized { en: "Weibull", es: "de Weibull" };
pub const ppFitsCaption: Localized = Localized { en: "Fitted {distribution} distribution", es: "Distribución {distribution} ajustada" };
pub const ppAdTitle: Localized = Localized {
    en: "Anderson-Darling statistic: smaller means a closer fit",
    es: "Estadístico de Anderson-Darling: más pequeño significa mejor ajuste",
};
pub const ppPercent: Localized = Localized { en: "Percent", es: "Porcentaje" };
pub const ppPercentile: Localized = Localized { en: "Percentile", es: "Percentil" };
pub const ppLower: Localized = Localized { en: "Lower", es: "Inferior" };
pub const ppUpper: Localized = Localized { en: "Upper", es: "Superior" };
pub const ppPercentilesCaption: Localized = Localized { en: "Fitted percentiles of {name}", es: "Percentiles ajustados de {name}" };
pub const ppPercentilesLevelCaption: Localized = Localized {
    en: "Fitted percentiles of {name}, with {level}% confidence intervals",
    es: "Percentiles ajustados de {name}, con intervalos de confianza del {level} %",
};
pub const ppPercentTitle: Localized = Localized {
    en: "The percent of values expected below the percentile",
    es: "El porcentaje de valores que se espera por debajo del percentil",
};
pub const ppPercentileTitle: Localized = Localized {
    en: "The value with that percent of the fitted distribution below it",
    es: "El valor con ese porcentaje de la distribución ajustada por debajo",
};
pub const ppPlotLabel: Localized = Localized {
    en: "Probability plot of {name}: {n} values against a fitted {distribution} distribution ({parameters}). AD {ad}.",
    es: "Gráfica de probabilidad de {name}: {n} valores frente a una distribución {distribution} ajustada ({parameters}). AD {ad}.",
};
pub const ppPlotLabelP: Localized = Localized {
    en: "Probability plot of {name}: {n} values against a fitted {distribution} distribution ({parameters}). AD {ad}, P-value {p}.",
    es: "Gráfica de probabilidad de {name}: {n} valores frente a una distribución {distribution} ajustada ({parameters}). AD {ad}, valor p {p}.",
};
pub const ppKey: Localized = Localized {
    en: "Each point is a value, placed at the percent of values expected at or below it. The line is the fitted {distribution} distribution: if it fits, the points follow the line.",
    es: "Cada punto es un valor, ubicado en el porcentaje de valores que se espera en él o por debajo. La línea es la distribución {distribution} ajustada: si ajusta, los puntos siguen la línea.",
};
pub const ppKeyBand: Localized = Localized {
    en: "Each point is a value, placed at the percent of values expected at or below it. The solid line is the fitted {distribution} distribution and the dashed lines are {level}% confidence limits for its percentiles: if it fits, the points follow the line and stay between the limits.",
    es: "Cada punto es un valor, ubicado en el porcentaje de valores que se espera en él o por debajo. La línea continua es la distribución {distribution} ajustada y las líneas punteadas son límites de confianza del {level} % para sus percentiles: si ajusta, los puntos siguen la línea y quedan entre los límites.",
};
pub const ppExplainNonpositive: Localized = Localized {
    en: "{name} has values at or below 0, which a {distribution} distribution cannot produce, so it was not fitted. Try the normal distribution, or shift the values above 0 with Calc › Calculator.",
    es: "{name} tiene valores menores o iguales a 0, que una distribución {distribution} no puede producir, así que no se ajustó. Prueba la distribución normal, o desplaza los valores por encima de 0 con Calc › Calculadora.",
};
pub const ppExplainFew: Localized = Localized {
    en: "A distribution needs at least two different values to fit, and {name} does not have them.",
    es: "Una distribución necesita al menos dos valores distintos para ajustarse, y {name} no los tiene.",
};
pub const ppExplainFit: Localized = Localized {
    en: "For the {n} values of {name}, the fitted {distribution} distribution has {parameters}.",
    es: "Para los {n} valores de {name}, la distribución {distribution} ajustada tiene {parameters}.",
};
pub const ppExplainFits: Localized = Localized {
    en: "The Anderson-Darling p-value is {p}, above 0.05: the points follow the line about as closely as a sample from a {distribution} distribution would, so nothing argues against it.",
    es: "El valor p de Anderson-Darling es {p}, mayor que 0,05: los puntos siguen la línea tan de cerca como lo haría una muestra de una distribución {distribution}, así que nada indica lo contrario.",
};
pub const ppExplainNot: Localized = Localized {
    en: "The Anderson-Darling p-value is {p}, below 0.05: the points stray from the line more than chance explains, so a {distribution} distribution does not describe {name} well. Try another distribution.",
    es: "El valor p de Anderson-Darling es {p}, menor que 0,05: los puntos se apartan de la línea más de lo que explica el azar, así que una distribución {distribution} no describe bien {name}. Prueba otra distribución.",
};
pub const ppExplainFewValues: Localized = Localized {
    en: "With fewer than 20 values the test can miss real departures, so look at the plot too.",
    es: "Con menos de 20 valores la prueba puede pasar por alto desviaciones reales, así que mira también la gráfica.",
};
pub const ppExplainNoP: Localized = Localized {
    en: "StatLab gives the Anderson-Darling statistic ({ad}) without a p-value for this distribution: judge the fit by how closely the points follow the line.",
    es: "StatLab da el estadístico de Anderson-Darling ({ad}) sin valor p para esta distribución: juzga el ajuste por qué tan de cerca siguen los puntos la línea.",
};
pub const ppExplainPercentiles: Localized = Localized {
    en: "By the fit, 10% of values fall below {p10} and half below {p50}; the table lists more percentiles.",
    es: "Según el ajuste, el 10% de los valores queda por debajo de {p10} y la mitad por debajo de {p50}; la tabla da más percentiles.",
};
pub const ppExplainCompare: Localized = Localized {
    en: "To choose a distribution, plot the same data with each candidate: the one whose points follow the line most closely, with the smallest AD, fits best.",
    es: "Para elegir una distribución, grafica los mismos datos con cada candidata: la que tenga los puntos más cerca de la línea, con el AD más pequeño, ajusta mejor.",
};
pub const ppGlossaryNormal: Localized = Localized {
    en: "fitted with the mean and the standard deviation of the data.",
    es: "ajustada con la media y la desviación estándar de los datos.",
};
pub const ppGlossaryLognormal: Localized = Localized {
    en: "a distribution whose logarithms are normal. Its location and scale are the mean and standard deviation of the natural logarithms of the data. It suits positive, right-skewed data such as times and concentrations.",
    es: "una distribución cuyos logaritmos son normales. Su ubicación y su escala son la media y la desviación estándar de los logaritmos naturales de los datos. Sirve para datos positivos y sesgados a la derecha, como tiempos y concentraciones.",
};
pub const ppGlossaryExponential: Localized = Localized {
    en: "the distribution of times between events that happen at a steady rate. Its scale is the mean, fitted by maximum likelihood.",
    es: "la distribución de los tiempos entre eventos que ocurren a un ritmo constante. Su escala es la media, ajustada por máxima verosimilitud.",
};
pub const ppGlossaryWeibull: Localized = Localized {
    en: "the usual model for lifetimes, fitted by maximum likelihood. A shape below 1 means failures become rarer with age (early failures), about 1 a steady rate, and above 1 wear-out; 63.2% of items fail before the scale.",
    es: "el modelo habitual para tiempos de vida, ajustado por máxima verosimilitud. Una forma menor que 1 indica fallas que se vuelven más raras con la edad (fallas tempranas), cerca de 1 un ritmo constante y mayor que 1 desgaste; el 63,2% de las piezas falla antes de la escala.",
};
pub const ppGlossaryAd: Localized = Localized {
    en: "the Anderson-Darling statistic: how far the data’s cumulative distribution is from the fitted one, weighting the tails. Smaller means a closer fit; compare it only between fits to the same data.",
    es: "el estadístico de Anderson-Darling: qué tan lejos está la distribución acumulada de los datos de la ajustada, dando peso a las colas. Más pequeño significa mejor ajuste; compáralo solo entre ajustes a los mismos datos.",
};
pub const ppGlossaryP: Localized = Localized {
    en: "the chance of an AD this large if the data really came from a {distribution} distribution. Below 0.05 is the usual sign that they do not. “<0.005” is a bound, where the method cannot be more exact.",
    es: "la probabilidad de un AD así de grande si los datos de verdad vinieran de una distribución {distribution}. Menos de 0,05 es la señal habitual de que no es así. “<0,005” es un límite, donde el método no puede ser más exacto.",
};
pub const ppGlossaryPercentile: Localized = Localized {
    en: "the value with a given percent of the fitted distribution below it: the 10th percentile is the value 10% of items fall below (the B10 life, for lifetimes).",
    es: "el valor con un porcentaje dado de la distribución ajustada por debajo: el percentil 10 es el valor por debajo del cual queda el 10% de las piezas (la vida B10, para tiempos de vida).",
};
pub const ppConfidence: Localized = Localized { en: "Confidence interval", es: "Intervalo de confianza" };
pub const ppGlossaryConfidence: Localized = Localized {
    en: "the range that holds the true percentile with {level}% confidence, given the sample. It widens toward the ends and with fewer values.",
    es: "el rango que contiene el percentil verdadero con {level} % de confianza, según la muestra. Se ensancha hacia los extremos y con menos valores.",
};
pub const ppPlottingPosition: Localized = Localized { en: "Plotting position", es: "Posición de graficación" };
pub const ppGlossaryPosition: Localized = Localized {
    en: "the percent each value is plotted at: (i − 0.3)/(n + 0.4) for the i-th smallest of n values (median ranks, by Benard’s approximation).",
    es: "el porcentaje en que se grafica cada valor: (i − 0,3)/(n + 0,4) para el i-ésimo menor de n valores (rangos medianos, por la aproximación de Benard).",
};
pub const dotTitle: Localized = Localized { en: "Dotplot of {name}", es: "Gráfica de puntos de {name}" };
pub const dotTitleBy: Localized = Localized { en: "Dotplot of {name} by {group}", es: "Gráfica de puntos de {name} por {group}" };
pub const dotLabelPart: Localized = Localized { en: "{name}: {n} values from {min} to {max}", es: "{name}: {n} valores de {min} a {max}" };
pub const dotTip: Localized = Localized { en: "{name}: {count} values at {at}", es: "{name}: {count} valores en {at}" };
pub const dotTipOne: Localized = Localized { en: "{name}: 1 value at {at}", es: "{name}: 1 valor en {at}" };
pub const dotKey: Localized = Localized {
    en: "Each dot is one value; values in the same interval, {width} wide, stack up.",
    es: "Cada punto es un valor; los valores en el mismo intervalo, de ancho {width}, se apilan.",
};
pub const dotKeyMany: Localized = Localized {
    en: "Each dot stands for up to {n} values; values in the same interval, {width} wide, stack up.",
    es: "Cada punto representa hasta {n} valores; los valores en el mismo intervalo, de ancho {width}, se apilan.",
};
pub const dotExplain: Localized = Localized {
    en: "{name}: {n} values from {min} to {max}, with median {median}; the tallest stack holds {count} values at {at}.",
    es: "{name}: {n} valores de {min} a {max}, con mediana {median}; la pila más alta tiene {count} valores en {at}.",
};
pub const dotExplainApart: Localized = Localized {
    en: "{name}: {n} values from {min} to {max}, with median {median}; no two share an interval.",
    es: "{name}: {n} valores de {min} a {max}, con mediana {median}; no hay dos en el mismo intervalo.",
};
pub const dotExplainCompare: Localized = Localized {
    en: "The medians run from {low} ({lowName}) to {high} ({highName}).",
    es: "Las medianas van de {low} ({lowName}) a {high} ({highName}).",
};
pub const dotExplainResolution: Localized = Localized {
    en: "Dots stack in intervals of {width}, the finest step the data are recorded to, so each possible value has its own column. Regular columns with empty ones between them come from rounding or a coarse gage, not from the process.",
    es: "Los puntos se apilan en intervalos de {width}, el paso más fino con que se registraron los datos, así que cada valor posible tiene su propia columna. Columnas regulares con huecos entre ellas vienen del redondeo o de un instrumento burdo, no del proceso.",
};
pub const dotExplainWidth: Localized = Localized {
    en: "Dots stack in intervals of {width}, so values closer together than that can share a column.",
    es: "Los puntos se apilan en intervalos de {width}, así que valores más cercanos que eso pueden compartir columna.",
};
pub const dotGlossaryTerm: Localized = Localized { en: "Dotplot", es: "Gráfica de puntos" };
pub const dotGlossary: Localized = Localized {
    en: "one dot per value along a number line; values that fall in the same narrow interval stack up, so the height of a stack shows how many share it.",
    es: "un punto por valor a lo largo de una recta numérica; los valores que caen en el mismo intervalo angosto se apilan, así que la altura de una pila muestra cuántos lo comparten.",
};
pub const dotGlossaryWidthTerm: Localized = Localized { en: "Interval width", es: "Ancho del intervalo" };
pub const dotGlossaryWidth: Localized = Localized {
    en: "the width of the intervals in which dots stack: the data’s resolution when the range allows it, otherwise a round number that keeps the plot to about 60 columns.",
    es: "el ancho de los intervalos en que se apilan los puntos: la resolución de los datos cuando el rango lo permite; si no, un número redondo que deja la gráfica en unas 60 columnas.",
};
pub const dotGlossaryMedian: Localized = Localized {
    en: "the middle value: half the values are at or below it.",
    es: "el valor de en medio: la mitad de los valores están en él o por debajo.",
};
pub const ipLower: Localized = Localized { en: "Lower", es: "Inferior" };
pub const ipUpper: Localized = Localized { en: "Upper", es: "Superior" };
pub const ipCaptionCi: Localized =
    Localized { en: "{level}% confidence intervals for the mean", es: "Intervalos de confianza de {level} % para la media" };
pub const ipCaptionCiPooled: Localized = Localized {
    en: "{level}% confidence intervals for the mean, with the pooled standard deviation",
    es: "Intervalos de confianza de {level} % para la media, con la desviación estándar combinada",
};
pub const ipCaptionSe: Localized = Localized { en: "Mean ± 1 standard error", es: "Media ± 1 error estándar" };
pub const ipCaptionSePooled: Localized = Localized {
    en: "Mean ± 1 standard error, with the pooled standard deviation",
    es: "Media ± 1 error estándar, con la desviación estándar combinada",
};
pub const ipPooledCaption: Localized = Localized { en: "Pooled standard deviation", es: "Desviación estándar combinada" };
pub const ipPooledStDev: Localized = Localized { en: "Pooled StDev", es: "Desv. est. combinada" };
pub const ipPooledStDevTitle: Localized = Localized {
    en: "√(Σ(n − 1)s² / Σ(n − 1)) over the variable’s groups",
    es: "√(Σ(n − 1)s² / Σ(n − 1)) sobre los grupos de la variable",
};
pub const ipDf: Localized = Localized { en: "DF", es: "GL" };
pub const ipDfTitle: Localized = Localized { en: "Degrees of freedom: Σ(n − 1)", es: "Grados de libertad: Σ(n − 1)" };
pub const ipTitle: Localized = Localized { en: "Interval plot of {name}", es: "Gráfica de intervalos de {name}" };
pub const ipTitleBy: Localized = Localized { en: "Interval plot of {name} by {group}", es: "Gráfica de intervalos de {name} por {group}" };
pub const ipSubtitleCi: Localized = Localized { en: "{level}% CI for the mean", es: "IC de {level} % para la media" };
pub const ipSubtitleSe: Localized = Localized { en: "Mean ± 1 SE", es: "Media ± 1 EE" };
pub const ipSubtitlePooled: Localized = Localized { en: "pooled StDev {sd}", es: "desv. est. combinada {sd}" };
pub const ipTip: Localized =
    Localized { en: "{name}: mean {mean}, interval {lower} to {upper}", es: "{name}: media {mean}, intervalo de {lower} a {upper}" };
pub const ipLabelPart: Localized =
    Localized { en: "{name}: mean {mean}, from {lower} to {upper}", es: "{name}: media {mean}, de {lower} a {upper}" };
pub const ipKeyCi: Localized = Localized {
    en: "Dots are the means; bars are {level}% confidence intervals for the mean.",
    es: "Los puntos son las medias; las barras son intervalos de confianza de {level} % para la media.",
};
pub const ipKeySe: Localized = Localized {
    en: "Dots are the means; bars reach one standard error above and below them.",
    es: "Los puntos son las medias; las barras llegan a un error estándar arriba y abajo de ellas.",
};
pub const ipKeyData: Localized =
    Localized { en: "Light points beside them are the values.", es: "Los puntos claros a su lado son los valores." };
pub const ipExplainOne: Localized = Localized {
    en: "{name} has a single value, {value}, so it has no interval.",
    es: "{name} tiene un solo valor, {value}, así que no tiene intervalo.",
};
pub const ipExplainCi: Localized = Localized {
    en: "{name}: mean {mean}, with a {level}% confidence interval from {lower} to {upper} (N = {n}).",
    es: "{name}: media {mean}, con un intervalo de confianza de {level} % de {lower} a {upper} (N = {n}).",
};
pub const ipExplainSe: Localized = Localized {
    en: "{name}: mean {mean} ± 1 standard error, from {lower} to {upper} (N = {n}).",
    es: "{name}: media {mean} ± 1 error estándar, de {lower} a {upper} (N = {n}).",
};
pub const ipExplainPooled: Localized = Localized {
    en: "The intervals use the groups’ pooled standard deviation, {sd}, on {df} degrees of freedom, which assumes the groups spread alike.",
    es: "Los intervalos usan la desviación estándar combinada de los grupos, {sd}, con {df} grados de libertad, lo que supone que los grupos se dispersan igual.",
};
pub const ipExplainApart: Localized = Localized {
    en: "The intervals of {low} and {high}, the lowest and highest means, do not overlap, which points to a real difference between those means.",
    es: "Los intervalos de {low} y {high}, la media más baja y la más alta, no se traslapan, lo que indica una diferencia real entre esas medias.",
};
pub const ipExplainOverlap: Localized = Localized {
    en: "The intervals of {low} and {high}, the lowest and highest means, overlap. That does not prove the means are equal: test the difference.",
    es: "Los intervalos de {low} y {high}, la media más baja y la más alta, se traslapan. Eso no prueba que las medias sean iguales: prueba la diferencia.",
};
pub const ipExplainCompareSe: Localized = Localized {
    en: "{low} has the lowest mean and {high} the highest. Standard error bars are not confidence intervals; judge a difference with a test.",
    es: "{low} tiene la media más baja y {high} la más alta. Las barras de error estándar no son intervalos de confianza; juzga una diferencia con una prueba.",
};
pub const ipExplainRead: Localized = Localized {
    en: "The bars show how precisely each mean is known, not how much individual values vary; for that, look at an individual value plot or a boxplot.",
    es: "Las barras muestran con qué precisión se conoce cada media, no cuánto varían los valores individuales; para eso, mira una gráfica de valores individuales o una gráfica de caja.",
};
pub const ipExplainSeRead: Localized = Localized {
    en: "A ±1 standard error bar is roughly a 68% interval for large samples, and less for small ones. The bars show how precisely each mean is known, not how much individual values vary.",
    es: "Una barra de ±1 error estándar es más o menos un intervalo de 68% en muestras grandes, y menos en las pequeñas. Las barras muestran con qué precisión se conoce cada media, no cuánto varían los valores individuales.",
};
pub const ipGlossaryCi: Localized = Localized {
    en: "a range of process means consistent with the data: x̄ ± t × s/√n, with t from Student’s t distribution for {level}% confidence.",
    es: "un rango de medias del proceso compatibles con los datos: x̄ ± t × s/√n, con t de la distribución t de Student para {level} % de confianza.",
};
pub const ipGlossarySeTerm: Localized = Localized { en: "Standard error bar", es: "Barra de error estándar" };
pub const ipGlossarySe: Localized = Localized { en: "the mean ± 1 standard error, s/√n.", es: "la media ± 1 error estándar, s/√n." };
pub const ipGlossaryPooled: Localized = Localized {
    en: "one standard deviation for all the groups of a variable, √(Σ(n − 1)s² / Σ(n − 1)), as one-way ANOVA uses; equal-sized groups then get intervals of equal width.",
    es: "una sola desviación estándar para todos los grupos de una variable, √(Σ(n − 1)s² / Σ(n − 1)), como la usa el ANOVA de un factor; los grupos del mismo tamaño obtienen intervalos del mismo ancho.",
};
pub const relVeryStrong: Localized = Localized { en: "very strong", es: "muy fuerte" };
pub const relStrong: Localized = Localized { en: "strong", es: "fuerte" };
pub const relModerate: Localized = Localized { en: "moderate", es: "moderada" };
pub const relWeak: Localized = Localized { en: "weak", es: "débil" };
pub const relSentencePositive: Localized = Localized {
    en: "r = {r}: a {strength} positive straight-line relationship.",
    es: "r = {r}: una relación lineal positiva {strength}.",
};
pub const relSentenceNegative: Localized = Localized {
    en: "r = {r}: a {strength} negative straight-line relationship.",
    es: "r = {r}: una relación lineal negativa {strength}.",
};
pub const relSentenceNone: Localized =
    Localized { en: "r = {r}: little or no straight-line relationship.", es: "r = {r}: poca o ninguna relación lineal." };
pub const relMissingOne: Localized =
    Localized { en: "1 row was left out for a missing value.", es: "Se omitió 1 fila por un valor faltante." };
pub const relMissing: Localized =
    Localized { en: "{missing} rows were left out for a missing value.", es: "Se omitieron {missing} filas por un valor faltante." };
pub const relY: Localized = Localized { en: "Y", es: "Y" };
pub const relX: Localized = Localized { en: "X", es: "X" };
pub const relR: Localized = Localized { en: "r", es: "r" };
pub const relIntercept: Localized = Localized { en: "Intercept", es: "Intersección" };
pub const relSlope: Localized = Localized { en: "Slope", es: "Pendiente" };
pub const relRsq: Localized = Localized { en: "R-sq", es: "R-cuad." };
pub const relFitsCaption: Localized =
    Localized { en: "Correlation and least-squares line", es: "Correlación y recta de mínimos cuadrados" };
pub const relCorrelationCaption: Localized = Localized { en: "Correlation", es: "Correlación" };
pub const relNTitle: Localized = Localized { en: "Rows with both values", es: "Filas con ambos valores" };
pub const relRTitle: Localized = Localized { en: "Pearson’s correlation, from −1 to 1", es: "Correlación de Pearson, de −1 a 1" };
pub const relSlopeTitle: Localized =
    Localized { en: "Change in Y for each unit increase in X", es: "Cambio de Y por cada unidad que aumenta X" };
pub const relSTitle: Localized = Localized {
    en: "Residual standard deviation: how far points typically fall from the line",
    es: "Desviación estándar residual: qué tan lejos de la recta caen los puntos por lo común",
};
pub const relRsqTitle: Localized =
    Localized { en: "Share of the variation in Y that the line accounts for", es: "Parte de la variación de Y que explica la recta" };
pub const scatterTitle: Localized = Localized { en: "Scatterplot of {y} vs {x}", es: "Gráfica de dispersión de {y} vs. {x}" };
pub const scatterTitleBy: Localized =
    Localized { en: "Scatterplot of {y} vs {x} by {group}", es: "Gráfica de dispersión de {y} vs. {x} por {group}" };
pub const scatterLabel: Localized = Localized { en: "{title}: {n} points, r = {r}.", es: "{title}: {n} puntos, r = {r}." };
pub const scatterLabelNoR: Localized = Localized { en: "{title}: {n} points.", es: "{title}: {n} puntos." };
pub const scatterTip: Localized = Localized { en: "{x}: {xv}, {y}: {yv}", es: "{x}: {xv}; {y}: {yv}" };
pub const scatterKey: Localized =
    Localized { en: "Each point is one row of the worksheet.", es: "Cada punto es una fila de la hoja de trabajo." };
pub const scatterKeyLine: Localized =
    Localized { en: "The line is the least-squares line.", es: "La línea es la recta de mínimos cuadrados." };
pub const scatterKeyConnect: Localized = Localized {
    en: "The line joins the points from the smallest x to the largest.",
    es: "La línea une los puntos desde la x más pequeña hasta la más grande.",
};
pub const scatterKeyGroups: Localized =
    Localized { en: "Colors and symbols mark the groups of {group}.", es: "Los colores y símbolos marcan los grupos de {group}." };
pub const relInGroup: Localized = Localized { en: " for {group}", es: " para {group}" };
pub const relExplainEmpty: Localized =
    Localized { en: "{y} and {x} have no rows with both values.", es: "{y} y {x} no tienen filas con ambos valores." };
pub const relExplainPoints: Localized =
    Localized { en: "{n} points of {y} against {x}{where}.", es: "{n} puntos de {y} contra {x}{where}." };
pub const relExplainNoR: Localized = Localized {
    en: "Their correlation is undefined, since one of the two never changes.",
    es: "Su correlación no está definida, porque uno de los dos nunca cambia.",
};
pub const relExplainLine: Localized = Localized {
    en: "The least-squares line is {equation}: on average, {y} changes by {slope} for each unit increase in {x}.",
    es: "La recta de mínimos cuadrados es {equation}: en promedio, {y} cambia {slope} por cada unidad que aumenta {x}.",
};
pub const relExplainFit: Localized = Localized {
    en: "It accounts for {rsq} of the variation in {y}, and the points scatter around it with a standard deviation of {s}.",
    es: "Explica {rsq} de la variación de {y}, y los puntos se dispersan a su alrededor con una desviación estándar de {s}.",
};
pub const relExplainRead: Localized = Localized {
    en: "A correlation and a straight line describe only straight-line patterns: look at the plot for curves, clusters and unusual points. In data collected as they came, a relationship does not by itself show cause.",
    es: "Una correlación y una recta describen solo patrones lineales: busca en la gráfica curvas, grupos y puntos inusuales. En datos reunidos tal como llegaron, una relación no demuestra por sí sola una causa.",
};
pub const relGlossaryR: Localized = Localized {
    en: "Pearson’s correlation, from −1 to +1: how closely the points follow a straight line, rising (+) or falling (−). Near 0 means no straight-line relationship, which does not rule out a curved one.",
    es: "la correlación de Pearson, de −1 a +1: qué tan de cerca siguen los puntos una recta, que sube (+) o baja (−). Cerca de 0 significa que no hay relación lineal, lo que no descarta una curva.",
};
pub const relGlossaryLineTerm: Localized = Localized { en: "Least-squares line", es: "Recta de mínimos cuadrados" };
pub const relGlossaryLine: Localized = Localized {
    en: "the straight line y = b₀ + b₁x that makes the sum of the squared vertical distances from the points to the line as small as possible.",
    es: "la recta y = b₀ + b₁x que hace lo más pequeña posible la suma de los cuadrados de las distancias verticales de los puntos a la recta.",
};
pub const relGlossaryRsq: Localized = Localized {
    en: "the share of the variation in Y that the line accounts for; for a straight line it equals r².",
    es: "la parte de la variación de Y que explica la recta; para una recta es igual a r².",
};
pub const relGlossaryS: Localized = Localized {
    en: "the residual standard deviation, √(SSE / (n − 2)): the typical vertical distance of a point from the line, in the units of Y.",
    es: "la desviación estándar residual, √(SCE / (n − 2)): la distancia vertical típica de un punto a la recta, en las unidades de Y.",
};
pub const matrixCorrelationCaption: Localized =
    Localized { en: "Pearson correlations (rows with both values)", es: "Correlaciones de Pearson (filas con ambos valores)" };
pub const matrixNCaption: Localized = Localized { en: "Rows with both values", es: "Filas con ambos valores" };
pub const matrixTitle: Localized = Localized { en: "Matrix plot of {names}", es: "Gráfica de matriz de {names}" };
pub const matrixTitleBy: Localized = Localized { en: "Matrix plot of {names} by {group}", es: "Gráfica de matriz de {names} por {group}" };
pub const matrixLabel: Localized =
    Localized { en: "{title}: {k} variables in {panels} panels.", es: "{title}: {k} variables en {panels} paneles." };
pub const matrixTip: Localized = Localized { en: "{y}: {yv}, {x}: {xv}", es: "{y}: {yv}; {x}: {xv}" };
pub const matrixKey: Localized = Localized {
    en: "Each panel plots the variable of its row, up the side, against the variable of its column, along the bottom; panels in a row share a vertical scale, and panels in a column a horizontal one.",
    es: "Cada panel grafica la variable de su fila, en el eje vertical, contra la variable de su columna, en el horizontal; los paneles de una fila comparten la escala vertical, y los de una columna la horizontal.",
};
pub const matrixKeyLine: Localized =
    Localized { en: "Lines are least-squares lines.", es: "Las líneas son rectas de mínimos cuadrados." };
pub const matrixExplainTop: Localized =
    Localized { en: "{a} and {b} are the most closely related pair. {words}", es: "{a} y {b} son el par más relacionado. {words}" };
pub const matrixExplainOthers: Localized =
    Localized { en: "Other pairs with |r| of {threshold} or more: {list}.", es: "Otros pares con |r| de {threshold} o más: {list}." };
pub const matrixExplainWeakOne: Localized = Localized {
    en: "1 pair shows little or no straight-line relationship (|r| below {threshold}).",
    es: "1 par muestra poca o ninguna relación lineal (|r| menor que {threshold}).",
};
pub const matrixExplainWeak: Localized = Localized {
    en: "{count} pairs show little or no straight-line relationship (|r| below {threshold}).",
    es: "{count} pares muestran poca o ninguna relación lineal (|r| menor que {threshold}).",
};
pub const matrixExplainNone: Localized =
    Localized { en: "No pair has enough values for a correlation.", es: "Ningún par tiene suficientes valores para una correlación." };
pub const matrixExplainRead: Localized = Localized {
    en: "Scan the row of the output first, then the panels between inputs: inputs that moved together make their separate effects hard to tell apart. Look for curves and clusters, which a correlation does not show.",
    es: "Revisa primero la fila de la respuesta y luego los paneles entre entradas: las entradas que se movieron juntas hacen difícil separar sus efectos. Busca curvas y grupos, que una correlación no muestra.",
};
pub const matrixGlossaryTerm: Localized = Localized { en: "Panel", es: "Panel" };
pub const matrixGlossary: Localized = Localized {
    en: "one small scatterplot of two variables. A panel above the diagonal shows the same pair as one below it, with the axes swapped.",
    es: "una pequeña gráfica de dispersión de dos variables. Un panel arriba de la diagonal muestra el mismo par que uno debajo, con los ejes intercambiados.",
};
pub const bubbleTitle: Localized = Localized { en: "Bubble plot of {y} vs {x}", es: "Gráfica de burbujas de {y} vs. {x}" };
pub const bubbleTitleBy: Localized =
    Localized { en: "Bubble plot of {y} vs {x} by {group}", es: "Gráfica de burbujas de {y} vs. {x} por {group}" };
pub const bubbleSubtitle: Localized =
    Localized { en: "Bubble area proportional to {size}", es: "Área de las burbujas proporcional a {size}" };
pub const bubbleLabel: Localized = Localized {
    en: "{title}: {n} bubbles, with areas proportional to {size}.",
    es: "{title}: {n} burbujas, con áreas proporcionales a {size}.",
};
pub const bubbleTip: Localized = Localized { en: "{x}: {xv}, {y}: {yv}, {size}: {sv}", es: "{x}: {xv}; {y}: {yv}; {size}: {sv}" };
pub const bubbleKey: Localized = Localized {
    en: "Each bubble is one row: its position gives {x} and {y}, and its area is proportional to {size}. The key on the right shows reference sizes.",
    es: "Cada burbuja es una fila: su posición da {x} y {y}, y su área es proporcional a {size}. La clave de la derecha muestra tamaños de referencia.",
};
pub const bubbleKeyGroups: Localized =
    Localized { en: "Colors mark the groups of {group}.", es: "Los colores marcan los grupos de {group}." };
pub const bubbleCaption: Localized = Localized { en: "The plotted bubbles", es: "Las burbujas graficadas" };
pub const bubbleExplainEmpty: Localized = Localized {
    en: "No row has all three values with a size of 0 or more, so there is nothing to draw.",
    es: "Ninguna fila tiene los tres valores con un tamaño de 0 o más, así que no hay nada que graficar.",
};
pub const bubbleExplainCount: Localized = Localized { en: "{n} bubbles.", es: "{n} burbujas." };
pub const bubbleExplainPosition: Localized = Localized { en: "For {x} and {y},", es: "Para {x} y {y}," };
pub const bubbleRow: Localized = Localized { en: "the bubble at ({x}, {y})", es: "la burbuja en ({x}; {y})" };
pub const bubbleExplainSizes: Localized = Localized {
    en: "The largest bubble is {big} ({size} {bigSize}) and the smallest {small} ({size} {smallSize}).",
    es: "La burbuja más grande es {big} ({size} {bigSize}) y la más pequeña {small} ({size} {smallSize}).",
};
pub const bubbleExplainNegativeOne: Localized = Localized {
    en: "1 row with a negative size was left out: an area cannot be negative.",
    es: "Se omitió 1 fila con tamaño negativo: un área no puede ser negativa.",
};
pub const bubbleExplainNegative: Localized = Localized {
    en: "{count} rows with a negative size were left out: an area cannot be negative.",
    es: "Se omitieron {count} filas con tamaño negativo: un área no puede ser negativa.",
};
pub const bubbleExplainRead: Localized = Localized {
    en: "Read the positions first. Use the sizes to rank, not to measure, and the table or the worksheet for exact values; a bubble with twice the area stands for twice the value.",
    es: "Lee primero las posiciones. Usa los tamaños para ordenar, no para medir, y la tabla o la hoja de trabajo para los valores exactos; una burbuja con el doble de área representa el doble del valor.",
};
pub const bubbleGlossaryTerm: Localized = Localized { en: "Bubble", es: "Burbuja" };
pub const bubbleGlossary: Localized = Localized {
    en: "a circle whose area, not its radius, is proportional to the size value, so its radius grows with the square root of the value.",
    es: "un círculo cuya área, no su radio, es proporcional al valor del tamaño, así que su radio crece con la raíz cuadrada del valor.",
};
pub const bcTitle: Localized = Localized { en: "Bar chart of {what}", es: "Gráfica de barras de {what}" };
pub const bcTitleBy: Localized = Localized { en: "Bar chart of {what} by {by}", es: "Gráfica de barras de {what} por {by}" };
pub const bcOf: Localized = Localized { en: "{stat} of {name}", es: "{stat} de {name}" };
pub const bcStatSum: Localized = Localized { en: "Sum", es: "Suma" };
pub const bcStatCount: Localized = Localized { en: "Count", es: "Conteo" };
pub const bcStatMissing: Localized = Localized { en: "Missing", es: "Faltantes" };
pub const bcValue: Localized = Localized { en: "Value", es: "Valor" };
pub const bcRow: Localized = Localized { en: "Row", es: "Fila" };
pub const bcPercentHead: Localized = Localized { en: "Percent", es: "Porcentaje" };
pub const bcPercentWithin: Localized = Localized { en: "Percent within {name}", es: "Porcentaje dentro de {name}" };
pub const bcNTitle: Localized = Localized { en: "Number of values behind the bar", es: "Número de valores detrás de la barra" };
pub const bcListAnd: Localized = Localized { en: "{list} and {last}", es: "{list} y {last}" };
pub const bcSubtitleTotal: Localized = Localized { en: "Percent of all bars", es: "Porcentaje de todas las barras" };
pub const bcSubtitleWithin: Localized = Localized { en: "Percent within each {name}", es: "Porcentaje dentro de cada {name}" };
pub const bcTipN: Localized = Localized { en: "from {n} values", es: "de {n} valores" };
pub const bcKeyCluster: Localized = Localized {
    en: "Bars side by side compare the values of {name} within each category.",
    es: "Las barras lado a lado comparan los valores de {name} dentro de cada categoría.",
};
pub const bcKeyStack: Localized = Localized {
    en: "Each stacked bar is a category’s total, split by {name}.",
    es: "Cada barra apilada es el total de una categoría, dividido por {name}.",
};
pub const bcExplainEmpty: Localized = Localized {
    en: "There are no bars to draw: no row has a value for every category variable.",
    es: "No hay barras que dibujar: ninguna fila tiene valor en todas las variables de categoría.",
};
pub const bcExplainCounts: Localized = Localized {
    en: "The chart counts {n} rows in {k} categories of {name}.",
    es: "La gráfica cuenta {n} filas en {k} categorías de {name}.",
};
pub const bcExplainRange: Localized = Localized {
    en: "The tallest bar is {top}, at {topValue}; the shortest is {bottom}, at {bottomValue}.",
    es: "La barra más alta es {top}, con {topValue}; la más baja es {bottom}, con {bottomValue}.",
};
pub const bcExplainStackRange: Localized = Localized {
    en: "The tallest stack is {top}, at {topValue}; the shortest is {bottom}, at {bottomValue}.",
    es: "La pila más alta es {top}, con {topValue}; la más baja es {bottom}, con {bottomValue}.",
};
pub const bcExplainShareRange: Localized = Localized {
    en: "The largest share is {top}, at {topValue}; the smallest is {bottom}, at {bottomValue}.",
    es: "La mayor proporción es {top}, con {topValue}; la menor es {bottom}, con {bottomValue}.",
};
pub const bcExplainEqual: Localized =
    Localized { en: "Every bar has the same value, {value}.", es: "Todas las barras tienen el mismo valor, {value}." };
pub const bcExplainWithin: Localized = Localized {
    en: "The bars of each {name} add up to 100%, so they show the share of each value of {inner} within it, whatever the category’s size. Check the counts in the table before comparing small categories.",
    es: "Las barras de cada {name} suman 100%, así que muestran la proporción de cada valor de {inner} dentro de ella, sea cual sea su tamaño. Revisa los conteos de la tabla antes de comparar categorías pequeñas.",
};
pub const bcExplainTotal: Localized =
    Localized { en: "Each bar is a percent of the total of every bar.", es: "Cada barra es un porcentaje del total de todas las barras." };
pub const bcExplainSpread: Localized = Localized {
    en: "A bar of a mean, median or other summary hides how spread out the values are and how many there are. An interval plot or individual value plot shows both.",
    es: "Una barra de una media, mediana u otro resumen oculta cuánto se dispersan los valores y cuántos hay. Una gráfica de intervalos o de valores individuales muestra ambas cosas.",
};
pub const bcExplainStackedStat: Localized = Localized {
    en: "Stacking adds the bars of each category together; a total of means or medians rarely means anything, so side-by-side bars usually read better here.",
    es: "Apilar suma las barras de cada categoría; un total de medias o medianas rara vez significa algo, así que aquí las barras lado a lado suelen leerse mejor.",
};
pub const bcExplainFew: Localized = Localized {
    en: "Some bars rest on only one or two values (see N in the table).",
    es: "Algunas barras se basan en solo uno o dos valores (ve N en la tabla).",
};
pub const bcExplainMissingOne: Localized =
    Localized { en: "1 row without a category was left out.", es: "Se omitió 1 fila sin categoría." };
pub const bcExplainMissing: Localized =
    Localized { en: "{n} rows without a category were left out.", es: "Se omitieron {n} filas sin categoría." };
pub const bcExplainTooMany: Localized = Localized {
    en: "The chart is not drawn: {name} has {k} values, and a chart keeps at most {max} apart by color. Make {name} the first category variable, so its values run along the axis, or use a subset of the data. The table lists every bar.",
    es: "No se dibuja la gráfica: {name} tiene {k} valores, y una gráfica distingue por color a lo más {max}. Haz de {name} la primera variable de categoría, para que sus valores vayan a lo largo del eje, o usa un subconjunto de los datos. La tabla muestra todas las barras.",
};
pub const bcGlossaryTerm: Localized = Localized { en: "bar chart", es: "gráfica de barras" };
pub const bcGlossary: Localized = Localized {
    en: "a bar per category on a common baseline at zero, its length proportional to the value, so the eye compares lengths.",
    es: "una barra por categoría sobre una base común en cero, con su longitud proporcional al valor, para que el ojo compare longitudes.",
};
pub const bcGlossaryClusterTerm: Localized = Localized { en: "clustered bars", es: "barras agrupadas" };
pub const bcGlossaryCluster: Localized = Localized {
    en: "the bars of a second variable side by side within each category, so values within a category compare easily.",
    es: "las barras de una segunda variable lado a lado dentro de cada categoría, para comparar fácilmente los valores dentro de una categoría.",
};
pub const bcGlossaryStackTerm: Localized = Localized { en: "stacked bars", es: "barras apiladas" };
pub const bcGlossaryStack: Localized = Localized {
    en: "the bars of a second variable piled into one bar per category, whose height is the category’s total. Only the bottom segments share a baseline, so the others are harder to compare.",
    es: "las barras de una segunda variable apiladas en una barra por categoría, cuya altura es el total de la categoría. Solo los segmentos de abajo comparten base, así que los demás son más difíciles de comparar.",
};
pub const bcGlossaryWithinTerm: Localized = Localized { en: "percent within a category", es: "porcentaje dentro de una categoría" };
pub const bcGlossaryWithin: Localized = Localized {
    en: "each bar divided by its category’s total, so every category adds up to 100%. It compares make-up, not size.",
    es: "cada barra dividida entre el total de su categoría, así que cada categoría suma 100%. Compara la composición, no el tamaño.",
};
pub const pcTitle: Localized = Localized { en: "Pie chart of {name}", es: "Gráfica circular de {name}" };
pub const pcNameBy: Localized = Localized { en: "{name}, {by} = {group}", es: "{name}, {by} = {group}" };
pub const pcSubtitle: Localized = Localized { en: "Total {total}", es: "Total {total}" };
pub const pcKeyOther: Localized = Localized {
    en: "The grey slice, Other, combines the smallest categories.",
    es: "La rebanada gris, Otros, junta las categorías más pequeñas.",
};
pub const pcExplainEmpty: Localized = Localized {
    en: "There is nothing to draw: no row has a category and a value above zero.",
    es: "No hay nada que dibujar: ninguna fila tiene categoría y un valor mayor que cero.",
};
pub const pcExplainTop: Localized = Localized {
    en: "{top} is the largest slice, {percent} of the total of {total}.",
    es: "{top} es la rebanada más grande, {percent} del total de {total}.",
};
pub const pcExplainHalf: Localized = Localized {
    en: "{top} alone is more than half of the total of {total}: {percent}.",
    es: "{top} por sí sola es más de la mitad del total de {total}: {percent}.",
};
pub const pcExplainTwo: Localized = Localized { en: "Together, {a} and {b} make up {percent}.", es: "Juntas, {a} y {b} suman {percent}." };
pub const pcExplainOther: Localized =
    Localized { en: "Other combines {names}: {percent} together.", es: "Otros junta {names}: {percent} en total." };
pub const pcExplainOtherMany: Localized = Localized {
    en: "Other combines {k} small categories: {percent} together.",
    es: "Otros junta {k} categorías pequeñas: {percent} en total.",
};
pub const pcExplainMany: Localized = Localized {
    en: "With {k} slices, the small ones are hard to compare by angle; a bar chart or Pareto chart ranks them more clearly.",
    es: "Con {k} rebanadas, las pequeñas son difíciles de comparar por su ángulo; una gráfica de barras o un diagrama de Pareto las ordena con más claridad.",
};
pub const pcExplainMissingValues: Localized = Localized {
    en: "{n} rows without a category, or with a missing or negative value, were left out.",
    es: "Se omitieron {n} filas sin categoría, o con un valor faltante o negativo.",
};
pub const pcExplainCompare: Localized = Localized {
    en: "Each category keeps its color in every pie. Pies side by side are hard to compare; the tables, or a bar chart with percents within each group, show differences more clearly.",
    es: "Cada categoría conserva su color en todas las gráficas. Las gráficas circulares lado a lado son difíciles de comparar; las tablas, o una gráfica de barras con porcentajes dentro de cada grupo, muestran mejor las diferencias.",
};
pub const pcGlossaryTerm: Localized = Localized { en: "pie chart", es: "gráfica circular" };
pub const pcGlossary: Localized = Localized {
    en: "a circle split into slices whose angles are proportional to each category’s share of a total, starting at 12 o’clock and going clockwise.",
    es: "un círculo dividido en rebanadas cuyos ángulos son proporcionales a la parte de un total de cada categoría, empezando a las 12 y en el sentido del reloj.",
};
pub const pcGlossaryOther: Localized = Localized {
    en: "one slice for the categories under the chosen percent, and for the smallest when more than {max} would need a color of their own.",
    es: "una sola rebanada para las categorías por debajo del porcentaje elegido, y para las más pequeñas cuando más de {max} necesitarían un color propio.",
};

/// Every string, by its key, in v1's order.
pub const RESULTS: &[(&str, Localized)] = &[
    ("analysisTable", analysisTable),
    ("analysisVariable", analysisVariable),
    ("statN", statN),
    ("statNTitle", statNTitle),
    ("statNMissing", statNMissing),
    ("statNMissingTitle", statNMissingTitle),
    ("statMean", statMean),
    ("statSEMean", statSEMean),
    ("statSEMeanTitle", statSEMeanTitle),
    ("statStDev", statStDev),
    ("statStDevTitle", statStDevTitle),
    ("statMinimum", statMinimum),
    ("statQ1", statQ1),
    ("statQ1Title", statQ1Title),
    ("statMedian", statMedian),
    ("statQ3", statQ3),
    ("statQ3Title", statQ3Title),
    ("statMaximum", statMaximum),
    ("explainEmpty", explainEmpty),
    ("explainCountOne", explainCountOne),
    ("explainCount", explainCount),
    ("explainMissingOne", explainMissingOne),
    ("explainMissing", explainMissing),
    ("explainCenter", explainCenter),
    ("explainBalanced", explainBalanced),
    ("explainRight", explainRight),
    ("explainLeft", explainLeft),
    ("explainFewForShape", explainFewForShape),
    ("explainSingle", explainSingle),
    ("explainSame", explainSame),
    ("explainSpread", explainSpread),
    ("explainRange", explainRange),
    ("explainHigh", explainHigh),
    ("explainLow", explainLow),
    ("explainInterval", explainInterval),
    ("glossaryTitle", glossaryTitle),
    ("glossaryN", glossaryN),
    ("glossaryNMissing", glossaryNMissing),
    ("glossaryMean", glossaryMean),
    ("glossarySEMean", glossarySEMean),
    ("glossaryStDev", glossaryStDev),
    ("glossaryQuartiles", glossaryQuartiles),
    ("glossaryExtremes", glossaryExtremes),
    ("summaryPlotTitle", summaryPlotTitle),
    ("summaryPlotKey", summaryPlotKey),
    ("summaryPlotLabel", summaryPlotLabel),
    ("pLessThan", pLessThan),
    ("pMoreThan", pMoreThan),
    ("normalityAd", normalityAd),
    ("normalityRj", normalityRj),
    ("normalityKs", normalityKs),
    ("normalityPValue", normalityPValue),
    ("normalityPlotTitle", normalityPlotTitle),
    ("normalityPlotSubtitle", normalityPlotSubtitle),
    ("normalityPercent", normalityPercent),
    ("normalityPointTip", normalityPointTip),
    ("normalityPlotLabel", normalityPlotLabel),
    ("normalityPlotKey", normalityPlotKey),
    ("normalityExplainTooFew", normalityExplainTooFew),
    ("normalityExplainSame", normalityExplainSame),
    ("normalityExplainWhat", normalityExplainWhat),
    ("normalityExplainFits", normalityExplainFits),
    ("normalityExplainFew", normalityExplainFew),
    ("normalityExplainNot", normalityExplainNot),
    ("normalityExplainLarge", normalityExplainLarge),
    ("normalityExplainCapability", normalityExplainCapability),
    ("glossaryAd", glossaryAd),
    ("glossaryRj", glossaryRj),
    ("glossaryKs", glossaryKs),
    ("glossaryPValue", glossaryPValue),
    ("summaryStatistic", summaryStatistic),
    ("summaryA2", summaryA2),
    ("summaryVariance", summaryVariance),
    ("summarySkewness", summarySkewness),
    ("summaryKurtosis", summaryKurtosis),
    ("summaryCiMean", summaryCiMean),
    ("summaryCiMedian", summaryCiMedian),
    ("summaryCiStdev", summaryCiStdev),
    ("summaryLower", summaryLower),
    ("summaryUpper", summaryUpper),
    ("summaryRange", summaryRange),
    ("summaryTitle", summaryTitle),
    ("summarySubtitle", summarySubtitle),
    ("summaryIntervals", summaryIntervals),
    ("summaryLabel", summaryLabel),
    ("graphDrawn", graphDrawn),
    ("graphDrawnKey", graphDrawnKey),
    ("summaryKey", summaryKey),
    ("summaryMean", summaryMean),
    ("summaryMedian", summaryMedian),
    ("frequency", frequency),
    ("barTip", barTip),
    ("outlierTip", outlierTip),
    ("intervalTip", intervalTip),
    ("summaryExplainNormal", summaryExplainNormal),
    ("summaryExplainNotNormal", summaryExplainNotNormal),
    ("summaryExplainSkewRight", summaryExplainSkewRight),
    ("summaryExplainSkewLeft", summaryExplainSkewLeft),
    ("summaryExplainHeavy", summaryExplainHeavy),
    ("summaryExplainLight", summaryExplainLight),
    ("summaryExplainIntervals", summaryExplainIntervals),
    ("summaryExplainMedian", summaryExplainMedian),
    ("summaryExplainOutliersOne", summaryExplainOutliersOne),
    ("summaryExplainOutliers", summaryExplainOutliers),
    ("glossaryVariance", glossaryVariance),
    ("glossarySkewness", glossarySkewness),
    ("glossaryKurtosis", glossaryKurtosis),
    ("glossaryCiTerm", glossaryCiTerm),
    ("glossaryCi", glossaryCi),
    ("graphVariable", graphVariable),
    ("graphIqr", graphIqr),
    ("graphIqrTitle", graphIqrTitle),
    ("graphOutliers", graphOutliers),
    ("graphData", graphData),
    ("graphIndex", graphIndex),
    ("graphPoint", graphPoint),
    ("histogramTitle", histogramTitle),
    ("histogramLabel", histogramLabel),
    ("histogramKey", histogramKey),
    ("histogramKeyFit", histogramKeyFit),
    ("histogramExplain", histogramExplain),
    ("histogramExplainSame", histogramExplainSame),
    ("histogramExplainFit", histogramExplainFit),
    ("histogramExplainFew", histogramExplainFew),
    ("graphExplainEmpty", graphExplainEmpty),
    ("boxplotTitle", boxplotTitle),
    ("boxplotTitleBy", boxplotTitleBy),
    ("boxplotKey", boxplotKey),
    ("graphMeanKey", graphMeanKey),
    ("boxTip", boxTip),
    ("meanTip", meanTip),
    ("boxLabelPart", boxLabelPart),
    ("boxExplain", boxExplain),
    ("boxExplainFew", boxExplainFew),
    ("boxExplainCompare", boxExplainCompare),
    ("ivpTitle", ivpTitle),
    ("ivpTitleBy", ivpTitleBy),
    ("ivpKey", ivpKey),
    ("ivpLabelPart", ivpLabelPart),
    ("ivpExplain", ivpExplain),
    ("ivpExplainOne", ivpExplainOne),
    ("ivpExplainCompare", ivpExplainCompare),
    ("valueTip", valueTip),
    ("tsTitle", tsTitle),
    ("tsKey", tsKey),
    ("tsTip", tsTip),
    ("tsLabelPart", tsLabelPart),
    ("tsExplain", tsExplain),
    ("tsExplainGapOne", tsExplainGapOne),
    ("tsExplainGaps", tsExplainGaps),
    ("tsExplainRead", tsExplainRead),
    ("glossaryBarTerm", glossaryBarTerm),
    ("glossaryNormalCurveTerm", glossaryNormalCurveTerm),
    ("glossaryBoxTerm", glossaryBoxTerm),
    ("glossaryWhiskerTerm", glossaryWhiskerTerm),
    ("glossaryOutlierTerm", glossaryOutlierTerm),
    ("glossaryIndividualValueTerm", glossaryIndividualValueTerm),
    ("glossaryTimeSeriesTerm", glossaryTimeSeriesTerm),
    ("graphStampTerm", graphStampTerm),
    ("glossaryBar", glossaryBar),
    ("glossaryNormalCurve", glossaryNormalCurve),
    ("glossaryBox", glossaryBox),
    ("glossaryWhisker", glossaryWhisker),
    ("glossaryOutlier", glossaryOutlier),
    ("glossaryIndividualValue", glossaryIndividualValue),
    ("glossaryTimeSeries", glossaryTimeSeries),
    ("glossaryStamp", glossaryStamp),
    ("ccTitle", ccTitle),
    ("ccChartXbarR", ccChartXbarR),
    ("ccChartXbarS", ccChartXbarS),
    ("ccChartXbar", ccChartXbar),
    ("ccChartR", ccChartR),
    ("ccChartS", ccChartS),
    ("ccChartIMR", ccChartIMR),
    ("ccChartI", ccChartI),
    ("ccChartMR", ccChartMR),
    ("ccChartP", ccChartP),
    ("ccChartNP", ccChartNP),
    ("ccChartC", ccChartC),
    ("ccChartU", ccChartU),
    ("ccPanelXbar", ccPanelXbar),
    ("ccPanelR", ccPanelR),
    ("ccPanelS", ccPanelS),
    ("ccPanelI", ccPanelI),
    ("ccPanelMR", ccPanelMR),
    ("ccPanelP", ccPanelP),
    ("ccPanelNP", ccPanelNP),
    ("ccPanelC", ccPanelC),
    ("ccPanelU", ccPanelU),
    ("ccYXbar", ccYXbar),
    ("ccYR", ccYR),
    ("ccYS", ccYS),
    ("ccYI", ccYI),
    ("ccYMR", ccYMR),
    ("ccYP", ccYP),
    ("ccYNP", ccYNP),
    ("ccYC", ccYC),
    ("ccYU", ccYU),
    ("ccSample", ccSample),
    ("ccObservation", ccObservation),
    ("ccUcl", ccUcl),
    ("ccCl", ccCl),
    ("ccLcl", ccLcl),
    ("ccLineLabel", ccLineLabel),
    ("ccPointSample", ccPointSample),
    ("ccPointObservation", ccPointObservation),
    ("ccRows", ccRows),
    ("ccRow", ccRow),
    ("ccTip", ccTip),
    ("ccTipSize", ccTipSize),
    ("ccTipFails", ccTipFails),
    ("ccTestOne", ccTestOne),
    ("ccTestMany", ccTestMany),
    ("ccAnd", ccAnd),
    ("ccLabel", ccLabel),
    ("ccKey", ccKey),
    ("ccKeyStages", ccKeyStages),
    ("ccEstimates", ccEstimates),
    ("ccLimits", ccLimits),
    ("ccTests", ccTests),
    ("ccChart", ccChart),
    ("ccStage", ccStage),
    ("ccAll", ccAll),
    ("ccPoints", ccPoints),
    ("ccSigmaWithin", ccSigmaWithin),
    ("ccSigmaWithinTitle", ccSigmaWithinTitle),
    ("ccProportion", ccProportion),
    ("ccMeanCount", ccMeanCount),
    ("ccMeanPerUnit", ccMeanPerUnit),
    ("ccHistorical", ccHistorical),
    ("ccLclHead", ccLclHead),
    ("ccCenterHead", ccCenterHead),
    ("ccUclHead", ccUclHead),
    ("ccRange", ccRange),
    ("ccTest", ccTest),
    ("ccLooksFor", ccLooksFor),
    ("ccFailedAt", ccFailedAt),
    ("ccNone", ccNone),
    ("ccExplainStable", ccExplainStable),
    ("ccExplainFailsOne", ccExplainFailsOne),
    ("ccExplainFails", ccExplainFails),
    ("ccFailPoint", ccFailPoint),
    ("ccMore", ccMore),
    ("ccExplainVariables", ccExplainVariables),
    ("ccExplainIndividuals", ccExplainIndividuals),
    ("ccMethodRbar", ccMethodRbar),
    ("ccMethodSbar", ccMethodSbar),
    ("ccMethodPooled", ccMethodPooled),
    ("ccExplainP", ccExplainP),
    ("ccExplainNP", ccExplainNP),
    ("ccExplainC", ccExplainC),
    ("ccExplainU", ccExplainU),
    ("ccExplainKnown", ccExplainKnown),
    ("ccExplainStages", ccExplainStages),
    ("ccExplainUnequal", ccExplainUnequal),
    ("ccExplainNoData", ccExplainNoData),
    ("ccExplainSpec", ccExplainSpec),
    ("ccGlossaryCenterTerm", ccGlossaryCenterTerm),
    ("ccGlossaryCenter", ccGlossaryCenter),
    ("ccGlossaryLimitsTerm", ccGlossaryLimitsTerm),
    ("ccGlossaryLimits", ccGlossaryLimits),
    ("ccGlossarySpecialTerm", ccGlossarySpecialTerm),
    ("ccGlossarySpecial", ccGlossarySpecial),
    ("ccGlossaryTestsTerm", ccGlossaryTestsTerm),
    ("ccGlossaryTests", ccGlossaryTests),
    ("ccGlossarySigma", ccGlossarySigma),
    ("ccGlossarySubgroupTerm", ccGlossarySubgroupTerm),
    ("ccGlossarySubgroup", ccGlossarySubgroup),
    ("ccGlossaryMovingRange", ccGlossaryMovingRange),
    ("ccGlossaryStage", ccGlossaryStage),
    ("capTitleNormal", capTitleNormal),
    ("capTitleSummary", capTitleSummary),
    ("capHistogramTitle", capHistogramTitle),
    ("capPlotTitle", capPlotTitle),
    ("capLastSubgroups", capLastSubgroups),
    ("capLastObservations", capLastObservations),
    ("capValues", capValues),
    ("capLsl", capLsl),
    ("capUsl", capUsl),
    ("capTarget", capTarget),
    ("capWithin", capWithin),
    ("capOverall", capOverall),
    ("capSpecs", capSpecs),
    ("capProcessData", capProcessData),
    ("capItem", capItem),
    ("capValue", capValue),
    ("capSampleMean", capSampleMean),
    ("capHistoricalMean", capHistoricalMean),
    ("capSampleN", capSampleN),
    ("capSubgroups", capSubgroups),
    ("capStDevOverall", capStDevOverall),
    ("capStDevWithin", capStDevWithin),
    ("capHistorical", capHistorical),
    ("capPotential", capPotential),
    ("capOverallCapability", capOverallCapability),
    ("capIndex", capIndex),
    ("capLower", capLower),
    ("capUpper", capUpper),
    ("capLowerBound", capLowerBound),
    ("capPerformance", capPerformance),
    ("capObserved", capObserved),
    ("capExpectedOverall", capExpectedOverall),
    ("capExpectedWithin", capExpectedWithin),
    ("capPpmBelow", capPpmBelow),
    ("capPpmAbove", capPpmAbove),
    ("capPpmTotal", capPpmTotal),
    ("capZTable", capZTable),
    ("capZBench", capZBench),
    ("capZLsl", capZLsl),
    ("capZUsl", capZUsl),
    ("capNormality", capNormality),
    ("capA2", capA2),
    ("capHistogramLabel", capHistogramLabel),
    ("capSpecBoth", capSpecBoth),
    ("capSpecLower", capSpecLower),
    ("capSpecUpper", capSpecUpper),
    ("capHistogramKey", capHistogramKey),
    ("capSummaryKey", capSummaryKey),
    ("capSummaryLabel", capSummaryLabel),
    ("capPlotLabel", capPlotLabel),
    ("capIntervalTip", capIntervalTip),
    ("capLastLabel", capLastLabel),
    ("capLastTip", capLastTip),
    ("capExplainNoData", capExplainNoData),
    ("capExplainNoSpread", capExplainNoSpread),
    ("capExplainNoWithin", capExplainNoWithin),
    ("capExplainCpk", capExplainCpk),
    ("capExplainCentered", capExplainCentered),
    ("capExplainOffCenter", capExplainOffCenter),
    ("capExplainOneSided", capExplainOneSided),
    ("capExplainShifts", capExplainShifts),
    ("capExplainStable", capExplainStable),
    ("capExplainGood", capExplainGood),
    ("capExplainBelow", capExplainBelow),
    ("capExplainPpm", capExplainPpm),
    ("capExplainObservedNone", capExplainObservedNone),
    ("capExplainObservedOne", capExplainObservedOne),
    ("capExplainObserved", capExplainObserved),
    ("capExplainInterval", capExplainInterval),
    ("capExplainBound", capExplainBound),
    ("capExplainMethod", capExplainMethod),
    ("capMethodPooled", capMethodPooled),
    ("capMethodPooledBiased", capMethodPooledBiased),
    ("capMethodRbar", capMethodRbar),
    ("capMethodSbar", capMethodSbar),
    ("capMethodSbarBiased", capMethodSbarBiased),
    ("capMethodAverageMr", capMethodAverageMr),
    ("capMethodMedianMr", capMethodMedianMr),
    ("capMethodMssd", capMethodMssd),
    ("capMethodMssdBiased", capMethodMssdBiased),
    ("capExplainHistorical", capExplainHistorical),
    ("capExplainTolerance", capExplainTolerance),
    ("capExplainAssumptions", capExplainAssumptions),
    ("capExplainNormal", capExplainNormal),
    ("capExplainNotNormal", capExplainNotNormal),
    ("capExplainChartsFirst", capExplainChartsFirst),
    ("capSideUsl", capSideUsl),
    ("capSideLsl", capSideLsl),
    ("capGlossaryCp", capGlossaryCp),
    ("capGlossaryCpk", capGlossaryCpk),
    ("capGlossaryPp", capGlossaryPp),
    ("capGlossaryCpm", capGlossaryCpm),
    ("capGlossaryPpm", capGlossaryPpm),
    ("capGlossaryWithin", capGlossaryWithin),
    ("capGlossaryOverall", capGlossaryOverall),
    ("capGlossaryZ", capGlossaryZ),
    ("capGlossaryCi", capGlossaryCi),
    ("rcTitle", rcTitle),
    ("rcMedianLabel", rcMedianLabel),
    ("rcSubgroup", rcSubgroup),
    ("rcPointSubgroup", rcPointSubgroup),
    ("rcYMean", rcYMean),
    ("rcYMedian", rcYMedian),
    ("rcLabel", rcLabel),
    ("rcKey", rcKey),
    ("rcKeyObservations", rcKeyObservations),
    ("rcAboutCaption", rcAboutCaption),
    ("rcUpDownCaption", rcUpDownCaption),
    ("rcPoints", rcPoints),
    ("rcRuns", rcRuns),
    ("rcExpected", rcExpected),
    ("rcLongest", rcLongest),
    ("rcLongestTitle", rcLongestTitle),
    ("rcPClustering", rcPClustering),
    ("rcPMixtures", rcPMixtures),
    ("rcPTrends", rcPTrends),
    ("rcPOscillation", rcPOscillation),
    ("rcPTitle", rcPTitle),
    ("rcExplainPoints", rcExplainPoints),
    ("rcExplainGroupedMean", rcExplainGroupedMean),
    ("rcExplainGroupedMedian", rcExplainGroupedMedian),
    ("rcExplainClustering", rcExplainClustering),
    ("rcExplainMixtures", rcExplainMixtures),
    ("rcExplainAboutRandom", rcExplainAboutRandom),
    ("rcExplainTrends", rcExplainTrends),
    ("rcExplainOscillation", rcExplainOscillation),
    ("rcExplainUpDownRandom", rcExplainUpDownRandom),
    ("rcExplainLongest", rcExplainLongest),
    ("rcExplainNoAbout", rcExplainNoAbout),
    ("rcExplainOnMedianOne", rcExplainOnMedianOne),
    ("rcExplainOnMedian", rcExplainOnMedian),
    ("rcExplainFlatOne", rcExplainFlatOne),
    ("rcExplainFlat", rcExplainFlat),
    ("rcExplainUpDownNone", rcExplainUpDownNone),
    ("rcExplainFew", rcExplainFew),
    ("rcExplainNoData", rcExplainNoData),
    ("rcExplainSignal", rcExplainSignal),
    ("rcGlossaryAboutTerm", rcGlossaryAboutTerm),
    ("rcGlossaryAbout", rcGlossaryAbout),
    ("rcGlossaryUpDownTerm", rcGlossaryUpDownTerm),
    ("rcGlossaryUpDown", rcGlossaryUpDown),
    ("rcGlossaryClusteringTerm", rcGlossaryClusteringTerm),
    ("rcGlossaryClustering", rcGlossaryClustering),
    ("rcGlossaryTrendsTerm", rcGlossaryTrendsTerm),
    ("rcGlossaryTrends", rcGlossaryTrends),
    ("paTitle", paTitle),
    ("paTitleBy", paTitleBy),
    ("paCount", paCount),
    ("paPercent", paPercent),
    ("paCumulative", paCumulative),
    ("paCumulativeTitle", paCumulativeTitle),
    ("paCategory", paCategory),
    ("paOther", paOther),
    ("paOtherTip", paOtherTip),
    ("paTip", paTip),
    ("paCumulativeTip", paCumulativeTip),
    ("paLabel", paLabel),
    ("paKey", paKey),
    ("paKeyOther", paKeyOther),
    ("paExplainTotal", paExplainTotal),
    ("paExplainTotalBy", paExplainTotalBy),
    ("paCategoriesOne", paCategoriesOne),
    ("paCategoriesMany", paCategoriesMany),
    ("paExplainVital", paExplainVital),
    ("paExplainFlat", paExplainFlat),
    ("paExplainOther", paExplainOther),
    ("paExplainMissingOne", paExplainMissingOne),
    ("paExplainMissing", paExplainMissing),
    ("paExplainMissingBy", paExplainMissingBy),
    ("paExplainEmpty", paExplainEmpty),
    ("paExplainZero", paExplainZero),
    ("paGlossaryParetoTerm", paGlossaryParetoTerm),
    ("paGlossaryPareto", paGlossaryPareto),
    ("paGlossaryCumulative", paGlossaryCumulative),
    ("paGlossaryOther", paGlossaryOther),
    ("ckTitle", ckTitle),
    ("ckChartTitle", ckChartTitle),
    ("ckChartTitleMR", ckChartTitleMR),
    ("ckLabel", ckLabel),
    ("ckKey", ckKey),
    ("ckKeyMany", ckKeyMany),
    ("ckDataCaption", ckDataCaption),
    ("ckLimitsCaption", ckLimitsCaption),
    ("ckIncrement", ckIncrement),
    ("ckIncrementTitle", ckIncrementTitle),
    ("ckDistinct", ckDistinct),
    ("ckRangesOf", ckRangesOf),
    ("ckMoving", ckMoving),
    ("ckSubgroupsOf", ckSubgroupsOf),
    ("ckRanges", ckRanges),
    ("ckZeros", ckZeros),
    ("ckValues", ckValues),
    ("ckValuesTitle", ckValuesTitle),
    ("ckVerdict", ckVerdict),
    ("ckAdequate", ckAdequate),
    ("ckBorderline", ckBorderline),
    ("ckChunky", ckChunky),
    ("ckSevere", ckSevere),
    ("ckGiven", ckGiven),
    ("ckExplainIncrement", ckExplainIncrement),
    ("ckExplainGiven", ckExplainGiven),
    ("ckExplainConstant", ckExplainConstant),
    ("ckExplainAdequate", ckExplainAdequate),
    ("ckExplainBorderline", ckExplainBorderline),
    ("ckExplainChunky", ckExplainChunky),
    ("ckExplainSevere", ckExplainSevere),
    ("ckValuesOne", ckValuesOne),
    ("ckValuesMany", ckValuesMany),
    ("ckExplainZeros", ckExplainZeros),
    ("ckExplainNoRanges", ckExplainNoRanges),
    ("ckExplainRule", ckExplainRule),
    ("ckGlossaryIncrementTerm", ckGlossaryIncrementTerm),
    ("ckGlossaryIncrement", ckGlossaryIncrement),
    ("ckGlossaryChunkyTerm", ckGlossaryChunkyTerm),
    ("ckGlossaryChunky", ckGlossaryChunky),
    ("ckGlossaryValuesTerm", ckGlossaryValuesTerm),
    ("ckGlossaryValues", ckGlossaryValues),
    ("ceTitle", ceTitle),
    ("ceTitleFor", ceTitleFor),
    ("ceEffect", ceEffect),
    ("ceMore", ceMore),
    ("ceLabel", ceLabel),
    ("ceBranch", ceBranch),
    ("ceCauses", ceCauses),
    ("ceCount", ceCount),
    ("ceCountTitle", ceCountTitle),
    ("ceNoCauses", ceNoCauses),
    ("ceExplainCount", ceExplainCount),
    ("ceCausesOne", ceCausesOne),
    ("ceCausesMany", ceCausesMany),
    ("ceBranchesOne", ceBranchesOne),
    ("ceBranchesMany", ceBranchesMany),
    ("ceTheEffect", ceTheEffect),
    ("ceExplainNone", ceExplainNone),
    ("ceExplainEmpty", ceExplainEmpty),
    ("ceExplainCrowded", ceExplainCrowded),
    ("ceExplainNext", ceExplainNext),
    ("ceGlossaryEffectTerm", ceGlossaryEffectTerm),
    ("ceGlossaryEffect", ceGlossaryEffect),
    ("ceGlossaryBranchTerm", ceGlossaryBranchTerm),
    ("ceGlossaryBranch", ceGlossaryBranch),
    ("dpDistribution", dpDistribution),
    ("dpArea", dpArea),
    ("dpBothTails", dpBothTails),
    ("dpProbability", dpProbability),
    ("dpDensity", dpDensity),
    ("dpDensityOrProbability", dpDensityOrProbability),
    ("dpShadedCaption", dpShadedCaption),
    ("dpPlotTitle", dpPlotTitle),
    ("dpPlotLabel", dpPlotLabel),
    ("dpExplainMany", dpExplainMany),
    ("dpExplainMoments", dpExplainMoments),
    ("dpExplainNoMoments", dpExplainNoMoments),
    ("dpExplainCurve", dpExplainCurve),
    ("dpExplainBars", dpExplainBars),
    ("dpShadeRight", dpShadeRight),
    ("dpShadeLeft", dpShadeLeft),
    ("dpShadeBoth", dpShadeBoth),
    ("dpShadeMiddle", dpShadeMiddle),
    ("dpCutRight", dpCutRight),
    ("dpCutLeft", dpCutLeft),
    ("dpCutBoth", dpCutBoth),
    ("dpCutMiddle", dpCutMiddle),
    ("dpCutDiscrete", dpCutDiscrete),
    ("dpKeyCurve", dpKeyCurve),
    ("dpKeyBars", dpKeyBars),
    ("dpKeyMixed", dpKeyMixed),
    ("dpKeyShade", dpKeyShade),
    ("dpTail", dpTail),
    ("dpGlossaryProbability", dpGlossaryProbability),
    ("dpGlossaryDensity", dpGlossaryDensity),
    ("dpGlossaryTail", dpGlossaryTail),
    ("ppNameNormal", ppNameNormal),
    ("ppNameLognormal", ppNameLognormal),
    ("ppNameExponential", ppNameExponential),
    ("ppNameWeibull", ppNameWeibull),
    ("ppFitsCaption", ppFitsCaption),
    ("ppAdTitle", ppAdTitle),
    ("ppPercent", ppPercent),
    ("ppPercentile", ppPercentile),
    ("ppLower", ppLower),
    ("ppUpper", ppUpper),
    ("ppPercentilesCaption", ppPercentilesCaption),
    ("ppPercentilesLevelCaption", ppPercentilesLevelCaption),
    ("ppPercentTitle", ppPercentTitle),
    ("ppPercentileTitle", ppPercentileTitle),
    ("ppPlotLabel", ppPlotLabel),
    ("ppPlotLabelP", ppPlotLabelP),
    ("ppKey", ppKey),
    ("ppKeyBand", ppKeyBand),
    ("ppExplainNonpositive", ppExplainNonpositive),
    ("ppExplainFew", ppExplainFew),
    ("ppExplainFit", ppExplainFit),
    ("ppExplainFits", ppExplainFits),
    ("ppExplainNot", ppExplainNot),
    ("ppExplainFewValues", ppExplainFewValues),
    ("ppExplainNoP", ppExplainNoP),
    ("ppExplainPercentiles", ppExplainPercentiles),
    ("ppExplainCompare", ppExplainCompare),
    ("ppGlossaryNormal", ppGlossaryNormal),
    ("ppGlossaryLognormal", ppGlossaryLognormal),
    ("ppGlossaryExponential", ppGlossaryExponential),
    ("ppGlossaryWeibull", ppGlossaryWeibull),
    ("ppGlossaryAd", ppGlossaryAd),
    ("ppGlossaryP", ppGlossaryP),
    ("ppGlossaryPercentile", ppGlossaryPercentile),
    ("ppConfidence", ppConfidence),
    ("ppGlossaryConfidence", ppGlossaryConfidence),
    ("ppPlottingPosition", ppPlottingPosition),
    ("ppGlossaryPosition", ppGlossaryPosition),
    ("dotTitle", dotTitle),
    ("dotTitleBy", dotTitleBy),
    ("dotLabelPart", dotLabelPart),
    ("dotTip", dotTip),
    ("dotTipOne", dotTipOne),
    ("dotKey", dotKey),
    ("dotKeyMany", dotKeyMany),
    ("dotExplain", dotExplain),
    ("dotExplainApart", dotExplainApart),
    ("dotExplainCompare", dotExplainCompare),
    ("dotExplainResolution", dotExplainResolution),
    ("dotExplainWidth", dotExplainWidth),
    ("dotGlossaryTerm", dotGlossaryTerm),
    ("dotGlossary", dotGlossary),
    ("dotGlossaryWidthTerm", dotGlossaryWidthTerm),
    ("dotGlossaryWidth", dotGlossaryWidth),
    ("dotGlossaryMedian", dotGlossaryMedian),
    ("ipLower", ipLower),
    ("ipUpper", ipUpper),
    ("ipCaptionCi", ipCaptionCi),
    ("ipCaptionCiPooled", ipCaptionCiPooled),
    ("ipCaptionSe", ipCaptionSe),
    ("ipCaptionSePooled", ipCaptionSePooled),
    ("ipPooledCaption", ipPooledCaption),
    ("ipPooledStDev", ipPooledStDev),
    ("ipPooledStDevTitle", ipPooledStDevTitle),
    ("ipDf", ipDf),
    ("ipDfTitle", ipDfTitle),
    ("ipTitle", ipTitle),
    ("ipTitleBy", ipTitleBy),
    ("ipSubtitleCi", ipSubtitleCi),
    ("ipSubtitleSe", ipSubtitleSe),
    ("ipSubtitlePooled", ipSubtitlePooled),
    ("ipTip", ipTip),
    ("ipLabelPart", ipLabelPart),
    ("ipKeyCi", ipKeyCi),
    ("ipKeySe", ipKeySe),
    ("ipKeyData", ipKeyData),
    ("ipExplainOne", ipExplainOne),
    ("ipExplainCi", ipExplainCi),
    ("ipExplainSe", ipExplainSe),
    ("ipExplainPooled", ipExplainPooled),
    ("ipExplainApart", ipExplainApart),
    ("ipExplainOverlap", ipExplainOverlap),
    ("ipExplainCompareSe", ipExplainCompareSe),
    ("ipExplainRead", ipExplainRead),
    ("ipExplainSeRead", ipExplainSeRead),
    ("ipGlossaryCi", ipGlossaryCi),
    ("ipGlossarySeTerm", ipGlossarySeTerm),
    ("ipGlossarySe", ipGlossarySe),
    ("ipGlossaryPooled", ipGlossaryPooled),
    ("relVeryStrong", relVeryStrong),
    ("relStrong", relStrong),
    ("relModerate", relModerate),
    ("relWeak", relWeak),
    ("relSentencePositive", relSentencePositive),
    ("relSentenceNegative", relSentenceNegative),
    ("relSentenceNone", relSentenceNone),
    ("relMissingOne", relMissingOne),
    ("relMissing", relMissing),
    ("relY", relY),
    ("relX", relX),
    ("relR", relR),
    ("relIntercept", relIntercept),
    ("relSlope", relSlope),
    ("relRsq", relRsq),
    ("relFitsCaption", relFitsCaption),
    ("relCorrelationCaption", relCorrelationCaption),
    ("relNTitle", relNTitle),
    ("relRTitle", relRTitle),
    ("relSlopeTitle", relSlopeTitle),
    ("relSTitle", relSTitle),
    ("relRsqTitle", relRsqTitle),
    ("scatterTitle", scatterTitle),
    ("scatterTitleBy", scatterTitleBy),
    ("scatterLabel", scatterLabel),
    ("scatterLabelNoR", scatterLabelNoR),
    ("scatterTip", scatterTip),
    ("scatterKey", scatterKey),
    ("scatterKeyLine", scatterKeyLine),
    ("scatterKeyConnect", scatterKeyConnect),
    ("scatterKeyGroups", scatterKeyGroups),
    ("relInGroup", relInGroup),
    ("relExplainEmpty", relExplainEmpty),
    ("relExplainPoints", relExplainPoints),
    ("relExplainNoR", relExplainNoR),
    ("relExplainLine", relExplainLine),
    ("relExplainFit", relExplainFit),
    ("relExplainRead", relExplainRead),
    ("relGlossaryR", relGlossaryR),
    ("relGlossaryLineTerm", relGlossaryLineTerm),
    ("relGlossaryLine", relGlossaryLine),
    ("relGlossaryRsq", relGlossaryRsq),
    ("relGlossaryS", relGlossaryS),
    ("matrixCorrelationCaption", matrixCorrelationCaption),
    ("matrixNCaption", matrixNCaption),
    ("matrixTitle", matrixTitle),
    ("matrixTitleBy", matrixTitleBy),
    ("matrixLabel", matrixLabel),
    ("matrixTip", matrixTip),
    ("matrixKey", matrixKey),
    ("matrixKeyLine", matrixKeyLine),
    ("matrixExplainTop", matrixExplainTop),
    ("matrixExplainOthers", matrixExplainOthers),
    ("matrixExplainWeakOne", matrixExplainWeakOne),
    ("matrixExplainWeak", matrixExplainWeak),
    ("matrixExplainNone", matrixExplainNone),
    ("matrixExplainRead", matrixExplainRead),
    ("matrixGlossaryTerm", matrixGlossaryTerm),
    ("matrixGlossary", matrixGlossary),
    ("bubbleTitle", bubbleTitle),
    ("bubbleTitleBy", bubbleTitleBy),
    ("bubbleSubtitle", bubbleSubtitle),
    ("bubbleLabel", bubbleLabel),
    ("bubbleTip", bubbleTip),
    ("bubbleKey", bubbleKey),
    ("bubbleKeyGroups", bubbleKeyGroups),
    ("bubbleCaption", bubbleCaption),
    ("bubbleExplainEmpty", bubbleExplainEmpty),
    ("bubbleExplainCount", bubbleExplainCount),
    ("bubbleExplainPosition", bubbleExplainPosition),
    ("bubbleRow", bubbleRow),
    ("bubbleExplainSizes", bubbleExplainSizes),
    ("bubbleExplainNegativeOne", bubbleExplainNegativeOne),
    ("bubbleExplainNegative", bubbleExplainNegative),
    ("bubbleExplainRead", bubbleExplainRead),
    ("bubbleGlossaryTerm", bubbleGlossaryTerm),
    ("bubbleGlossary", bubbleGlossary),
    ("bcTitle", bcTitle),
    ("bcTitleBy", bcTitleBy),
    ("bcOf", bcOf),
    ("bcStatSum", bcStatSum),
    ("bcStatCount", bcStatCount),
    ("bcStatMissing", bcStatMissing),
    ("bcValue", bcValue),
    ("bcRow", bcRow),
    ("bcPercentHead", bcPercentHead),
    ("bcPercentWithin", bcPercentWithin),
    ("bcNTitle", bcNTitle),
    ("bcListAnd", bcListAnd),
    ("bcSubtitleTotal", bcSubtitleTotal),
    ("bcSubtitleWithin", bcSubtitleWithin),
    ("bcTipN", bcTipN),
    ("bcKeyCluster", bcKeyCluster),
    ("bcKeyStack", bcKeyStack),
    ("bcExplainEmpty", bcExplainEmpty),
    ("bcExplainCounts", bcExplainCounts),
    ("bcExplainRange", bcExplainRange),
    ("bcExplainStackRange", bcExplainStackRange),
    ("bcExplainShareRange", bcExplainShareRange),
    ("bcExplainEqual", bcExplainEqual),
    ("bcExplainWithin", bcExplainWithin),
    ("bcExplainTotal", bcExplainTotal),
    ("bcExplainSpread", bcExplainSpread),
    ("bcExplainStackedStat", bcExplainStackedStat),
    ("bcExplainFew", bcExplainFew),
    ("bcExplainMissingOne", bcExplainMissingOne),
    ("bcExplainMissing", bcExplainMissing),
    ("bcExplainTooMany", bcExplainTooMany),
    ("bcGlossaryTerm", bcGlossaryTerm),
    ("bcGlossary", bcGlossary),
    ("bcGlossaryClusterTerm", bcGlossaryClusterTerm),
    ("bcGlossaryCluster", bcGlossaryCluster),
    ("bcGlossaryStackTerm", bcGlossaryStackTerm),
    ("bcGlossaryStack", bcGlossaryStack),
    ("bcGlossaryWithinTerm", bcGlossaryWithinTerm),
    ("bcGlossaryWithin", bcGlossaryWithin),
    ("pcTitle", pcTitle),
    ("pcNameBy", pcNameBy),
    ("pcSubtitle", pcSubtitle),
    ("pcKeyOther", pcKeyOther),
    ("pcExplainEmpty", pcExplainEmpty),
    ("pcExplainTop", pcExplainTop),
    ("pcExplainHalf", pcExplainHalf),
    ("pcExplainTwo", pcExplainTwo),
    ("pcExplainOther", pcExplainOther),
    ("pcExplainOtherMany", pcExplainOtherMany),
    ("pcExplainMany", pcExplainMany),
    ("pcExplainMissingValues", pcExplainMissingValues),
    ("pcExplainCompare", pcExplainCompare),
    ("pcGlossaryTerm", pcGlossaryTerm),
    ("pcGlossary", pcGlossary),
    ("pcGlossaryOther", pcGlossaryOther),
];
