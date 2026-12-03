// The words of analysis results: readings, glossaries, graph titles, keys and tooltips. Only the
// result views use them, so they load with the first result instead of with the app. Every other
// visible string is in strings.ts.
import type { Localized } from './i18n'

export const results = {
  analysisTable: { en: 'Statistics', es: 'Estadísticas' },
  analysisVariable: { en: 'Variable', es: 'Variable' },
  statN: { en: 'N', es: 'N' },
  statNTitle: { en: 'Number of values present', es: 'Número de valores presentes' },
  statNMissing: { en: 'N*', es: 'N*' },
  statNMissingTitle: { en: 'Number of missing values', es: 'Número de valores faltantes' },
  statMean: { en: 'Mean', es: 'Media' },
  statSEMean: { en: 'SE Mean', es: 'EE de la media' },
  statSEMeanTitle: { en: 'Standard error of the mean', es: 'Error estándar de la media' },
  statStDev: { en: 'StDev', es: 'Desv. est.' },
  statStDevTitle: { en: 'Standard deviation', es: 'Desviación estándar' },
  statMinimum: { en: 'Minimum', es: 'Mínimo' },
  statQ1: { en: 'Q1', es: 'Q1' },
  statQ1Title: { en: 'First quartile', es: 'Primer cuartil' },
  statMedian: { en: 'Median', es: 'Mediana' },
  statQ3: { en: 'Q3', es: 'Q3' },
  statQ3Title: { en: 'Third quartile', es: 'Tercer cuartil' },
  statMaximum: { en: 'Maximum', es: 'Máximo' },
  explainEmpty: { en: '{name} has no values to describe.', es: '{name} no tiene valores que describir.' },
  explainCountOne: { en: '{name} has 1 value.', es: '{name} tiene 1 valor.' },
  explainCount: { en: '{name} has {n} values.', es: '{name} tiene {n} valores.' },
  explainMissingOne: { en: '1 empty cell was left out.', es: 'Se omitió 1 celda vacía.' },
  explainMissing: { en: '{missing} empty cells were left out.', es: 'Se omitieron {missing} celdas vacías.' },
  explainCenter: {
    en: 'The mean (average) is {mean} and the median (middle value) is {median}.',
    es: 'La media (promedio) es {mean} y la mediana (valor central) es {median}.',
  },
  explainBalanced: {
    en: 'They are close, so the values spread about evenly on both sides of the middle.',
    es: 'Están cerca, así que los valores se reparten de forma pareja a ambos lados del centro.',
  },
  explainRight: {
    en: 'The mean is well above the median: a few high values pull it up, so the data lean to the right (right-skewed). Here the median describes a typical value better than the mean.',
    es: 'La media está bastante arriba de la mediana: unos cuantos valores altos la jalan hacia arriba, así que los datos se cargan a la derecha (sesgo a la derecha). Aquí la mediana describe un valor típico mejor que la media.',
  },
  explainLeft: {
    en: 'The mean is well below the median: a few low values pull it down, so the data lean to the left (left-skewed). Here the median describes a typical value better than the mean.',
    es: 'La media está bastante abajo de la mediana: unos cuantos valores bajos la jalan hacia abajo, así que los datos se cargan a la izquierda (sesgo a la izquierda). Aquí la mediana describe un valor típico mejor que la media.',
  },
  explainFewForShape: {
    en: 'With fewer than 10 values, the shape of the data is hard to judge.',
    es: 'Con menos de 10 valores, es difícil juzgar la forma de los datos.',
  },
  explainSingle: {
    en: 'With a single value there is no spread to measure, so the standard deviation shows *.',
    es: 'Con un solo valor no hay dispersión que medir, así que la desviación estándar aparece como *.',
  },
  explainSame: { en: 'All the values are the same: there is no spread.', es: 'Todos los valores son iguales: no hay dispersión.' },
  explainSpread: {
    en: 'A typical value lies about {stdev} from the mean (the standard deviation). The middle half of the values lies between {q1} and {q3} (Q1 and Q3), and all of them between {min} and {max}.',
    es: 'Un valor típico está a unos {stdev} de la media (la desviación estándar). La mitad central de los valores está entre {q1} y {q3} (Q1 y Q3), y todos entre {min} y {max}.',
  },
  explainRange: {
    en: 'A typical value lies about {stdev} from the mean (the standard deviation), and all of them lie between {min} and {max}.',
    es: 'Un valor típico está a unos {stdev} de la media (la desviación estándar), y todos están entre {min} y {max}.',
  },
  explainHigh: {
    en: 'At least one value is unusually high: the maximum, {max}, is beyond Q3 + 1.5 × IQR = {fence}. Check it (a typing error, a different part, a real event?) before relying on the mean and standard deviation.',
    es: 'Al menos un valor es inusualmente alto: el máximo, {max}, pasa de Q3 + 1.5 × RIC = {fence}. Revísalo (¿un error al capturar, otra pieza, un evento real?) antes de confiar en la media y la desviación estándar.',
  },
  explainLow: {
    en: 'At least one value is unusually low: the minimum, {min}, is below Q1 − 1.5 × IQR = {fence}. Check it (a typing error, a different part, a real event?) before relying on the mean and standard deviation.',
    es: 'Al menos un valor es inusualmente bajo: el mínimo, {min}, está debajo de Q1 − 1.5 × RIC = {fence}. Revísalo (¿un error al capturar, otra pieza, un evento real?) antes de confiar en la media y la desviación estándar.',
  },
  explainInterval: {
    en: 'If these values are a random sample from a stable process, the process mean is between {low} and {high} with 95% confidence: the mean ± {t} × SE Mean, where {t} is the t value for {df} degrees of freedom.',
    es: 'Si estos valores son una muestra aleatoria de un proceso estable, la media del proceso está entre {low} y {high} con 95% de confianza: la media ± {t} × EE de la media, donde {t} es el valor t para {df} grados de libertad.',
  },
  glossaryTitle: { en: 'What each statistic means', es: 'Qué significa cada estadística' },
  glossaryN: { en: 'the number of values used.', es: 'el número de valores usados.' },
  glossaryNMissing: {
    en: 'the number of empty (missing) cells, left out of every calculation.',
    es: 'el número de celdas vacías (faltantes), que se dejan fuera de todo cálculo.',
  },
  glossaryMean: { en: 'the average: the sum of the values divided by N.', es: 'el promedio: la suma de los valores dividida entre N.' },
  glossarySEMean: {
    en: 'standard error of the mean, StDev ÷ √N: how much the mean itself would change from one sample to the next.',
    es: 'error estándar de la media, Desv. est. ÷ √N: cuánto cambiaría la media misma de una muestra a otra.',
  },
  glossaryStDev: {
    en: 'standard deviation: the typical distance of a value from the mean (sample formula, with N − 1).',
    es: 'desviación estándar: la distancia típica de un valor a la media (fórmula de muestra, con N − 1).',
  },
  glossaryQuartiles: {
    en: 'the values a quarter, half and three quarters of the way through the sorted data. The middle half of the values lies between Q1 and Q3; IQR = Q3 − Q1.',
    es: 'los valores a un cuarto, la mitad y tres cuartos del camino en los datos ordenados. La mitad central de los valores está entre Q1 y Q3; RIC = Q3 − Q1.',
  },
  glossaryExtremes: { en: 'the smallest and largest values.', es: 'el valor más chico y el más grande.' },
  summaryPlotTitle: { en: 'Summary plot', es: 'Gráfica de resumen' },
  summaryPlotKey: {
    en: 'Box from Q1 to Q3 with a line at the median; a diamond at the mean; whiskers to the minimum and maximum.',
    es: 'Caja de Q1 a Q3 con una línea en la mediana; un rombo en la media; bigotes hasta el mínimo y el máximo.',
  },
  summaryPlotLabel: {
    en: 'Summary plot of {name}: minimum {min}, Q1 {q1}, median {median}, Q3 {q3}, maximum {max}, mean {mean}.',
    es: 'Gráfica de resumen de {name}: mínimo {min}, Q1 {q1}, mediana {median}, Q3 {q3}, máximo {max}, media {mean}.',
  },
  pLessThan: { en: 'less than {p}', es: 'menor que {p}' },
  pMoreThan: { en: 'more than {p}', es: 'mayor que {p}' },
  normalityAd: { en: 'Anderson-Darling', es: 'Anderson-Darling' },
  normalityRj: { en: 'Ryan-Joiner (like Shapiro-Wilk)', es: 'Ryan-Joiner (similar a Shapiro-Wilk)' },
  normalityKs: { en: 'Kolmogorov-Smirnov', es: 'Kolmogorov-Smirnov' },
  normalityPValue: { en: 'P-value', es: 'Valor p' },
  normalityPlotTitle: { en: 'Probability plot of {name}', es: 'Gráfica de probabilidad de {name}' },
  normalityPlotSubtitle: { en: 'Normal · mean {mean} · StDev {stdev} · N {n}', es: 'Normal · media {mean} · desv. est. {stdev} · N {n}' },
  normalityPercent: { en: 'Percent', es: 'Porcentaje' },
  normalityPointTip: { en: '{value}: {percent}%', es: '{value}: {percent} %' },
  normalityPlotLabel: {
    en: 'Normal probability plot of {name}: {n} values against a normal with mean {mean} and standard deviation {stdev}. {test} {statistic}, P-value {p}.',
    es: 'Gráfica de probabilidad normal de {name}: {n} valores frente a una normal con media {mean} y desviación estándar {stdev}. {test} {statistic}, valor p {p}.',
  },
  normalityPlotKey: {
    en: 'Each point is a value, placed at the percent of a normal distribution it would sit at. If the data are normal, the points follow the straight line, the normal with the data’s mean and standard deviation.',
    es: 'Cada punto es un valor, ubicado en el porcentaje de una distribución normal en que estaría. Si los datos son normales, los puntos siguen la línea recta, la normal con la media y la desviación estándar de los datos.',
  },
  normalityExplainTooFew: {
    en: 'A normality test needs at least 3 values; {name} has {n}.',
    es: 'Una prueba de normalidad necesita al menos 3 valores; {name} tiene {n}.',
  },
  normalityExplainSame: {
    en: 'All the values of {name} are the same, so there is no spread to compare with a normal distribution.',
    es: 'Todos los valores de {name} son iguales, así que no hay dispersión que comparar con una distribución normal.',
  },
  normalityExplainWhat: {
    en: 'The {test} test compares the {n} values of {name} with a normal distribution that has their mean ({mean}) and standard deviation ({stdev}).',
    es: 'La prueba de {test} compara los {n} valores de {name} con una distribución normal que tiene su media ({mean}) y su desviación estándar ({stdev}).',
  },
  normalityExplainFits: {
    en: 'The p-value is {p}. That is above 0.05, so the data give no evidence against a normal distribution: a normal model is reasonable for them.',
    es: 'El valor p es {p}. Eso es mayor que 0,05, así que los datos no dan evidencia en contra de una distribución normal: un modelo normal es razonable para ellos.',
  },
  normalityExplainFew: {
    en: 'This does not prove the data are normal: with fewer than 20 values the test can miss real departures, so also look at the plot.',
    es: 'Esto no prueba que los datos sean normales: con menos de 20 valores la prueba puede pasar por alto desviaciones reales, así que mira también la gráfica.',
  },
  normalityExplainNot: {
    en: 'The p-value is {p}. That is below 0.05, so the data are unlikely to come from a normal distribution. The plot shows how they depart: points bending away from the line at both ends mean heavier or lighter tails than normal; a curve across the whole plot means the data are skewed.',
    es: 'El valor p es {p}. Eso es menor que 0,05, así que es poco probable que los datos vengan de una distribución normal. La gráfica muestra cómo se apartan: puntos que se alejan de la línea en ambos extremos indican colas más pesadas o más ligeras que la normal; una curva a lo largo de toda la gráfica indica datos sesgados.',
  },
  normalityExplainLarge: {
    en: 'With this many values the test notices even small departures that may not matter in practice; judge from the plot whether the departure is large.',
    es: 'Con tantos valores la prueba detecta incluso desviaciones pequeñas que quizá no importen en la práctica; juzga con la gráfica si la desviación es grande.',
  },
  normalityExplainCapability: {
    en: 'Capability indices such as Cpk assume normal data, so check this before trusting them.',
    es: 'Los índices de capacidad como Cpk suponen datos normales, así que revisa esto antes de confiar en ellos.',
  },
  glossaryAd: {
    en: 'the Anderson-Darling statistic: how far the data’s cumulative distribution is from the fitted normal, weighting the tails. Larger means less normal.',
    es: 'el estadístico de Anderson-Darling: qué tan lejos está la distribución acumulada de los datos de la normal ajustada, dando peso a las colas. Más grande significa menos normal.',
  },
  glossaryRj: {
    en: 'the Ryan-Joiner statistic: the correlation between the data and their normal scores, the values a normal sample would have. Close to 1 means the points follow the line.',
    es: 'el estadístico de Ryan-Joiner: la correlación entre los datos y sus puntajes normales, los valores que tendría una muestra normal. Cerca de 1 significa que los puntos siguen la línea.',
  },
  glossaryKs: {
    en: 'the Kolmogorov-Smirnov statistic: the largest vertical gap between the data’s cumulative distribution and the fitted normal. Larger means less normal.',
    es: 'el estadístico de Kolmogorov-Smirnov: la mayor distancia vertical entre la distribución acumulada de los datos y la normal ajustada. Más grande significa menos normal.',
  },
  glossaryPValue: {
    en: 'the chance of a statistic this far from normal if the data really came from a normal distribution. Below 0.05 is the usual sign that they do not. “<0.005” and “>0.100” are bounds, where the method cannot be more exact.',
    es: 'la probabilidad de un estadístico tan lejos de la normal si los datos de verdad vinieran de una distribución normal. Menos de 0,05 es la señal habitual de que no es así. “<0,005” y “>0,100” son límites, donde el método no puede ser más exacto.',
  },
  summaryStatistic: { en: 'Statistic', es: 'Estadística' },
  summaryA2: { en: 'A² (Anderson-Darling)', es: 'A² (Anderson-Darling)' },
  summaryVariance: { en: 'Variance', es: 'Varianza' },
  summarySkewness: { en: 'Skewness', es: 'Asimetría' },
  summaryKurtosis: { en: 'Kurtosis', es: 'Curtosis' },
  summaryCiMean: { en: '{level}% CI for the mean', es: 'IC de {level} % para la media' },
  summaryCiMedian: { en: '{level}% CI for the median', es: 'IC de {level} % para la mediana' },
  summaryCiStdev: { en: '{level}% CI for the StDev', es: 'IC de {level} % para la desv. est.' },
  summaryLower: { en: '{name}, lower', es: '{name}, inferior' },
  summaryUpper: { en: '{name}, upper', es: '{name}, superior' },
  summaryRange: { en: '{low} to {high}', es: '{low} a {high}' },
  summaryTitle: { en: 'Summary for {name}', es: 'Resumen de {name}' },
  summarySubtitle: { en: 'Anderson-Darling normality test: A² {a2}, P-value {p}', es: 'Prueba de normalidad de Anderson-Darling: A² {a2}, valor p {p}' },
  summaryIntervals: { en: '{level}% confidence intervals', es: 'Intervalos de confianza de {level} %' },
  summaryLabel: {
    en: 'Graphical summary of {name}: histogram with a normal curve, boxplot, and {level}% confidence intervals for the mean ({meanLow} to {meanHigh}) and the median ({medianLow} to {medianHigh}).',
    es: 'Resumen gráfico de {name}: histograma con una curva normal, gráfica de caja e intervalos de confianza de {level} % para la media ({meanLow} a {meanHigh}) y la mediana ({medianLow} a {medianHigh}).',
  },
  summaryKey: {
    en: 'Bars count the values in each range; the curve is the normal with the data’s mean and standard deviation. Under it, the boxplot: box from Q1 to Q3, a line at the median, whiskers to the last values within 1.5 × IQR of the box, circles for values beyond. At the bottom, the ranges likely to hold the process mean and median.',
    es: 'Las barras cuentan los valores en cada rango; la curva es la normal con la media y la desviación estándar de los datos. Debajo, la gráfica de caja: caja de Q1 a Q3, una línea en la mediana, bigotes hasta los últimos valores dentro de 1,5 × RIC de la caja y círculos para los valores más allá. Abajo, los rangos que probablemente contienen la media y la mediana del proceso.',
  },
  summaryMean: { en: 'Mean', es: 'Media' },
  summaryMedian: { en: 'Median', es: 'Mediana' },
  frequency: { en: 'Frequency', es: 'Frecuencia' },
  barTip: { en: '{low} to {high}: {count}', es: '{low} a {high}: {count}' },
  outlierTip: { en: 'Outlier: {value}', es: 'Valor atípico: {value}' },
  intervalTip: { en: '{name} {center}, {level}% CI {low} to {high}', es: '{name} {center}, IC de {level} % de {low} a {high}' },
  summaryExplainNormal: {
    en: 'The Anderson-Darling p-value is {p}. That is above 0.05: no evidence against a normal distribution, so the bars should roughly follow the curve.',
    es: 'El valor p de Anderson-Darling es {p}. Eso es mayor que 0,05: no hay evidencia en contra de una distribución normal, así que las barras deberían seguir más o menos la curva.',
  },
  summaryExplainNotNormal: {
    en: 'The Anderson-Darling p-value is {p}. That is below 0.05: the data are unlikely to be normal. Compare the bars with the curve to see where they differ.',
    es: 'El valor p de Anderson-Darling es {p}. Eso es menor que 0,05: es poco probable que los datos sean normales. Compara las barras con la curva para ver en qué difieren.',
  },
  summaryExplainSkewRight: {
    en: 'The skewness is {skew}: the values stretch further to the right (a longer tail of high values).',
    es: 'La asimetría es {skew}: los valores se extienden más a la derecha (una cola más larga de valores altos).',
  },
  summaryExplainSkewLeft: {
    en: 'The skewness is {skew}: the values stretch further to the left (a longer tail of low values).',
    es: 'La asimetría es {skew}: los valores se extienden más a la izquierda (una cola más larga de valores bajos).',
  },
  summaryExplainHeavy: {
    en: 'The kurtosis is {kurtosis}: more values lie far from the mean than a normal distribution would have.',
    es: 'La curtosis es {kurtosis}: hay más valores lejos de la media de los que tendría una distribución normal.',
  },
  summaryExplainLight: {
    en: 'The kurtosis is {kurtosis}: fewer values lie far from the mean than a normal distribution would have, as in flat or cut-off data.',
    es: 'La curtosis es {kurtosis}: hay menos valores lejos de la media de los que tendría una distribución normal, como en datos planos o recortados.',
  },
  summaryExplainIntervals: {
    en: 'If the values are a random sample from a stable process, with {level}% confidence its mean is between {meanLow} and {meanHigh} and its standard deviation between {sdLow} and {sdHigh}.',
    es: 'Si los valores son una muestra aleatoria de un proceso estable, con {level} % de confianza su media está entre {meanLow} y {meanHigh} y su desviación estándar entre {sdLow} y {sdHigh}.',
  },
  summaryExplainMedian: {
    en: 'Its median is between {low} and {high}.',
    es: 'Su mediana está entre {low} y {high}.',
  },
  summaryExplainOutliersOne: {
    en: '1 value lies beyond the whiskers ({values}); check whether it is a real result or a recording error.',
    es: '1 valor queda más allá de los bigotes ({values}); revisa si es un resultado real o un error de registro.',
  },
  summaryExplainOutliers: {
    en: '{count} values lie beyond the whiskers ({values}); check whether they are real results or recording errors.',
    es: '{count} valores quedan más allá de los bigotes ({values}); revisa si son resultados reales o errores de registro.',
  },
  glossaryVariance: {
    en: 'the standard deviation squared, in the data’s units squared.',
    es: 'la desviación estándar al cuadrado, en las unidades de los datos al cuadrado.',
  },
  glossarySkewness: {
    en: 'how lopsided the data are: 0 for symmetric data, positive for a longer right tail, negative for a longer left tail. Beyond ±1 the lean is strong.',
    es: 'qué tan cargados a un lado están los datos: 0 para datos simétricos, positivo para una cola derecha más larga, negativo para una cola izquierda más larga. Más allá de ±1 la carga es fuerte.',
  },
  glossaryKurtosis: {
    en: 'how heavy the tails are compared with a normal distribution, which has 0. Positive means more extreme values than normal; negative, fewer.',
    es: 'qué tan pesadas son las colas comparadas con una distribución normal, que tiene 0. Positivo significa más valores extremos que la normal; negativo, menos.',
  },
  glossaryCiTerm: { en: 'CI', es: 'IC' },
  glossaryCi: {
    en: 'a confidence interval: a range that, for a random sample from a stable process, holds the process value with the stated confidence. More data make it narrower.',
    es: 'un intervalo de confianza: un rango que, para una muestra aleatoria de un proceso estable, contiene el valor del proceso con la confianza indicada. Más datos lo hacen más angosto.',
  },
  graphVariable: { en: 'Variable', es: 'Variable' },
  graphIqr: { en: 'IQR', es: 'RIC' },
  graphIqrTitle: { en: 'Interquartile range, Q3 − Q1', es: 'Rango intercuartílico, Q3 − Q1' },
  graphOutliers: { en: 'Outliers', es: 'Atípicos' },
  graphData: { en: 'Data', es: 'Datos' },
  graphIndex: { en: 'Index', es: 'Índice' },
  graphPoint: { en: 'point {i}', es: 'punto {i}' },
  histogramTitle: { en: 'Histogram of {name}', es: 'Histograma de {name}' },
  histogramLabel: {
    en: 'Histogram of {name}: {n} values in {bars} bars from {low} to {high}; the tallest bar, {barLow} to {barHigh}, holds {count}.',
    es: 'Histograma de {name}: {n} valores en {bars} barras de {low} a {high}; la barra más alta, de {barLow} a {barHigh}, tiene {count}.',
  },
  histogramKey: {
    en: 'Bars count the values in each range; a value on the edge between two bars counts in the right one.',
    es: 'Las barras cuentan los valores en cada rango; un valor justo en el borde entre dos barras cuenta en la de la derecha.',
  },
  histogramKeyFit: {
    en: 'The curve is the normal distribution with the data’s mean and standard deviation.',
    es: 'La curva es la distribución normal con la media y la desviación estándar de los datos.',
  },
  histogramExplain: {
    en: 'The histogram sorts the {n} values of {name} into {bars} bars {width} wide, from {low} to {high}. The tallest bar, from {barLow} to {barHigh}, holds {count} of them.',
    es: 'El histograma reparte los {n} valores de {name} en {bars} barras de {width} de ancho, de {low} a {high}. La barra más alta, de {barLow} a {barHigh}, tiene {count} de ellos.',
  },
  histogramExplainSame: {
    en: 'All {n} values of {name} are {value}, so the histogram is a single bar.',
    es: 'Los {n} valores de {name} son {value}, así que el histograma es una sola barra.',
  },
  histogramExplainFit: {
    en: 'The curve is the normal distribution with their mean ({mean}) and standard deviation ({stdev}). Bars well above or below it show where the data depart from a normal shape; Stat › Basic Statistics › Normality test checks it.',
    es: 'La curva es la distribución normal con su media ({mean}) y su desviación estándar ({stdev}). Las barras muy por encima o por debajo de ella muestran dónde se alejan los datos de una forma normal; Estadísticas › Estadística básica › Prueba de normalidad lo revisa.',
  },
  histogramExplainFew: {
    en: 'With fewer than 20 values, the shape of a histogram changes a lot with where the bars fall; read it with care.',
    es: 'Con menos de 20 valores, la forma de un histograma cambia mucho según dónde caen las barras; léelo con cuidado.',
  },
  graphExplainEmpty: { en: '{name} has no values to draw.', es: '{name} no tiene valores que graficar.' },
  boxplotTitle: { en: 'Boxplot of {name}', es: 'Gráfica de caja de {name}' },
  boxplotTitleBy: { en: 'Boxplot of {name} by {group}', es: 'Gráfica de caja de {name} por {group}' },
  boxplotKey: {
    en: 'Box from Q1 to Q3 with a line at the median; whiskers to the last values within 1.5 × IQR of the box; circles for values beyond them.',
    es: 'Caja de Q1 a Q3 con una línea en la mediana; bigotes hasta los últimos valores dentro de 1,5 × RIC de la caja; círculos para los valores más allá.',
  },
  graphMeanKey: { en: 'Diamonds mark the means.', es: 'Los rombos marcan las medias.' },
  boxTip: { en: '{name}: N {n}, Q1 {q1}, median {median}, Q3 {q3}', es: '{name}: N {n}, Q1 {q1}, mediana {median}, Q3 {q3}' },
  meanTip: { en: 'Mean of {name}: {mean}', es: 'Media de {name}: {mean}' },
  boxLabelPart: {
    en: '{name}: median {median}, Q1 {q1}, Q3 {q3}, whiskers {low} to {high}, {outliers} outliers',
    es: '{name}: mediana {median}, Q1 {q1}, Q3 {q3}, bigotes de {low} a {high}, {outliers} atípicos',
  },
  boxExplain: {
    en: '{name}: the median is {median}; the middle half of the values lies between {q1} and {q3}, and the whiskers reach from {low} to {high}.',
    es: '{name}: la mediana es {median}; la mitad central de los valores está entre {q1} y {q3}, y los bigotes van de {low} a {high}.',
  },
  boxExplainFew: {
    en: '{name} has only {n} values, too few for a box to say much; the individual value plot shows each one.',
    es: '{name} tiene solo {n} valores, muy pocos para que una caja diga mucho; la gráfica de valores individuales muestra cada uno.',
  },
  boxExplainCompare: {
    en: 'The medians run from {low} ({lowName}) to {high} ({highName}). Compare the lines in the boxes for location and the heights of the boxes for spread; whether a difference is real takes a hypothesis test.',
    es: 'Las medianas van de {low} ({lowName}) a {high} ({highName}). Compara las líneas dentro de las cajas para la ubicación y la altura de las cajas para la dispersión; saber si una diferencia es real requiere una prueba de hipótesis.',
  },
  ivpTitle: { en: 'Individual value plot of {name}', es: 'Gráfica de valores individuales de {name}' },
  ivpTitleBy: { en: 'Individual value plot of {name} by {group}', es: 'Gráfica de valores individuales de {name} por {group}' },
  ivpKey: {
    en: 'One point per value; equal or nearly equal values sit side by side so none is hidden.',
    es: 'Un punto por valor; los valores iguales o casi iguales se ponen lado a lado para que ninguno quede oculto.',
  },
  ivpLabelPart: { en: '{name}: {n} values from {min} to {max}, mean {mean}', es: '{name}: {n} valores de {min} a {max}, media {mean}' },
  ivpExplain: {
    en: '{name}: {n} values, from {min} to {max}, with mean {mean}.',
    es: '{name}: {n} valores, de {min} a {max}, con media {mean}.',
  },
  ivpExplainOne: { en: '{name}: 1 value, {value}.', es: '{name}: 1 valor, {value}.' },
  ivpExplainCompare: {
    en: 'The means run from {low} ({lowName}) to {high} ({highName}). Look for groups whose points sit apart, spread differently or include unusual values; whether a difference is real takes a hypothesis test.',
    es: 'Las medias van de {low} ({lowName}) a {high} ({highName}). Busca grupos cuyos puntos estén apartados, se dispersen distinto o incluyan valores raros; saber si una diferencia es real requiere una prueba de hipótesis.',
  },
  valueTip: { en: '{name}: {value}', es: '{name}: {value}' },
  tsTitle: { en: 'Time series plot of {name}', es: 'Gráfica de series de tiempo de {name}' },
  tsKey: {
    en: 'Values in worksheet order, joined by lines; a gap is a missing value.',
    es: 'Valores en el orden de la hoja de trabajo, unidos por líneas; un hueco es un valor faltante.',
  },
  tsTip: { en: '{name}, {at}: {value}', es: '{name}, {at}: {value}' },
  tsLabelPart: { en: '{name}: {n} values from {min} to {max}', es: '{name}: {n} valores de {min} a {max}' },
  tsExplain: {
    en: '{name}: {n} values, from {min} (at {minAt}) to {max} (at {maxAt}), with mean {mean}.',
    es: '{name}: {n} valores, de {min} (en {minAt}) a {max} (en {maxAt}), con media {mean}.',
  },
  tsExplainGapOne: { en: '1 missing value leaves a gap in the line.', es: '1 valor faltante deja un hueco en la línea.' },
  tsExplainGaps: { en: '{missing} missing values leave gaps in the line.', es: '{missing} valores faltantes dejan huecos en la línea.' },
  tsExplainRead: {
    en: 'Look for trends, shifts, cycles and single points far from the rest. A control chart adds limits that tell real changes from routine variation.',
    es: 'Busca tendencias, cambios de nivel, ciclos y puntos sueltos lejos del resto. Una gráfica de control agrega límites que distinguen los cambios reales de la variación de rutina.',
  },
  glossaryBarTerm: { en: 'Bar', es: 'Barra' },
  glossaryNormalCurveTerm: { en: 'Normal curve', es: 'Curva normal' },
  glossaryBoxTerm: { en: 'Box', es: 'Caja' },
  glossaryWhiskerTerm: { en: 'Whisker', es: 'Bigote' },
  glossaryOutlierTerm: { en: 'Outlier', es: 'Valor atípico' },
  glossaryIndividualValueTerm: { en: 'Individual value plot', es: 'Gráfica de valores individuales' },
  glossaryTimeSeriesTerm: { en: 'Time series plot', es: 'Gráfica de series de tiempo' },
  graphStampTerm: { en: 'Time stamp', es: 'Marca de tiempo' },
  glossaryBar: {
    en: 'a range of values, all bars the same width; its height is how many values fall in it (the frequency).',
    es: 'un rango de valores, todas las barras del mismo ancho; su altura es cuántos valores caen en él (la frecuencia).',
  },
  glossaryNormalCurve: {
    en: 'the bell-shaped normal distribution with the data’s mean and standard deviation, scaled so its area matches the bars’.',
    es: 'la distribución normal, en forma de campana, con la media y la desviación estándar de los datos, escalada para que su área coincida con la de las barras.',
  },
  glossaryBox: {
    en: 'from Q1 to Q3, the middle half of the values; its height is the IQR (Q3 − Q1). The line inside is the median.',
    es: 'de Q1 a Q3, la mitad central de los valores; su altura es el RIC (Q3 − Q1). La línea de adentro es la mediana.',
  },
  glossaryWhisker: {
    en: 'a line from the box to the most extreme value within 1.5 × IQR of it (Tukey’s rule).',
    es: 'una línea de la caja al valor más extremo dentro de 1,5 × RIC de ella (la regla de Tukey).',
  },
  glossaryOutlier: {
    en: 'a value beyond the whiskers: unusual for these data, worth checking, but not necessarily wrong.',
    es: 'un valor más allá de los bigotes: inusual para estos datos, vale la pena revisarlo, pero no necesariamente está mal.',
  },
  glossaryIndividualValue: {
    en: 'a graph with every value as a point, by group, so small samples, gaps and unusual values all show.',
    es: 'una gráfica con cada valor como un punto, por grupo, para que se vean las muestras chicas, los huecos y los valores raros.',
  },
  glossaryTimeSeries: {
    en: 'values plotted in the order they were collected, to show how a process changes over time.',
    es: 'valores graficados en el orden en que se tomaron, para ver cómo cambia un proceso con el tiempo.',
  },
  glossaryStamp: {
    en: 'the label of each point on the time axis: its position (1, 2, 3…) or a time stamp column, such as dates.',
    es: 'la etiqueta de cada punto en el eje del tiempo: su posición (1, 2, 3…) o una columna de marcas de tiempo, como fechas.',
  },
} satisfies Record<string, Localized>
