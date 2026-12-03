// What each command's settings mean, in words: a short note per setting and the rules a command's
// settings must keep together (the checks commands.ts makes beyond their shapes). The file for AI
// assistants lists them beside each setting's type and default; Run recipe shows a command's rules
// when a step breaks them. Notes give values as they are written in a recipe, so they stay in JSON.
import type { SettingsOf } from '../analyses/commands'
import type { AnalysisId } from '../analyses/types'
import type { Localized } from '../i18n/i18n'

export type Notes<S> = { readonly [K in keyof S]-?: Localized }

const n = (en: string, es: string): Localized => ({ en, es })

// ---- Notes shared by several commands ----

const group = n('A column of group labels, for one set per group; null for none.', 'Una columna con etiquetas de grupo, para un conjunto por grupo; null para ninguno.')
const numericColumns = (en: string, es: string) => n(`Numeric columns, ${en}.`, `Columnas numéricas, ${es}.`)
const showMean = n('Mark each mean with a symbol.', 'Marca cada media con un símbolo.')
const tests = n('The tests for special causes to run, by number (see “Tests for special causes”).', 'Las pruebas de causas especiales que se aplican, por número (ver “Pruebas de causas especiales”).')
const stage = n(
  'A column whose value changes where a new stage starts (before and after a change, say), each stage with its own limits; null for one stage.',
  'Una columna cuyo valor cambia donde empieza una nueva etapa (antes y después de un cambio, por ejemplo), cada etapa con sus propios límites; null para una sola etapa.',
)
const columnLayout = n('Always "column": one value per row.', 'Siempre "column": un valor por fila.')
const ignoredSubgroup = n('Ignored: one value per row.', 'No se usa: un valor por fila.')
const ignoredSigma = n('Ignored by this chart.', 'Esta gráfica no lo usa.')
const historical = (mean: Localized, sigma: boolean): Localized => ({
  en: `Known values to use instead of estimates from the data: "mean", ${mean.en}${sigma ? ', and "sigma", the standard deviation' : ' ("sigma" is not used)'}; one value for all stages or one per stage (null to estimate that stage’s). [] estimates them all.`,
  es: `Valores conocidos en lugar de estimarlos con los datos: "mean", ${mean.es}${sigma ? ', y "sigma", la desviación estándar' : ' ("sigma" no se usa)'}; un valor para todas las etapas o uno por etapa (null estima el de esa etapa). [] los estima todos.`,
})
const subgroupLayout = n(
  '"column": the subgroups follow each other down each column; "rows": one subgroup per row, across the columns.',
  '"column": los subgrupos se siguen hacia abajo en cada columna; "rows": un subgrupo por fila, a lo largo de las columnas.',
)
const subgroupSize = n(
  '{ "kind": "number", "value": n } for subgroups of n consecutive rows; { "kind": "column", "column": name } to start a new subgroup wherever that column’s value changes. Ignored with "rows".',
  '{ "kind": "number", "value": n } para subgrupos de n filas seguidas; { "kind": "column", "column": nombre } para empezar un subgrupo nuevo donde cambia el valor de esa columna. No se usa con "rows".',
)
const sampleSizes = n(
  'The subgroup (sample) sizes: { "kind": "number", "value": n } when every subgroup has n items, or { "kind": "column", "column": name } for a column with each subgroup’s size.',
  'Los tamaños de subgrupo (muestra): { "kind": "number", "value": n } si cada subgrupo tiene n piezas, o { "kind": "column", "column": nombre } para una columna con el tamaño de cada subgrupo.',
)
const subgroupSigma = n(
  'How σ within subgroups is estimated: "rbar" from the average range, "sbar" from the average standard deviation, "pooled" from the pooled standard deviation.',
  'Cómo se estima σ dentro de los subgrupos: "rbar" con el rango promedio, "sbar" con la desviación estándar promedio, "pooled" con la desviación estándar combinada.',
)
const order = n(
  'The order of the categories: "alphabetical", "worksheet" (as they first appear), "increasing" or "decreasing" (by value).',
  'El orden de las categorías: "alphabetical" (alfabético), "worksheet" (como aparecen en la hoja), "increasing" o "decreasing" (por valor).',
)

type ChartNotes = Notes<SettingsOf['stat.control-charts.subgroups.xbar-r']>

const subgroupChart: ChartNotes = {
  columns: numericColumns(
    'one chart each; with "rows", the columns that together hold one subgroup per row',
    'una gráfica por columna; con "rows", las columnas que juntas tienen un subgrupo por fila',
  ),
  layout: subgroupLayout,
  subgroup: subgroupSize,
  stage,
  tests,
  sigma: subgroupSigma,
  historical: historical(n('the center line', 'la línea central'), true),
}

const individualsChart: ChartNotes = {
  columns: numericColumns('one chart each, values in time order', 'una gráfica por columna, valores en orden de tiempo'),
  layout: columnLayout,
  subgroup: ignoredSubgroup,
  stage,
  tests,
  sigma: ignoredSigma,
  historical: historical(n('the center line', 'la línea central'), true),
}

const attributesChart = (counts: Localized, sizes: boolean, mean: Localized): ChartNotes => ({
  columns: counts,
  layout: columnLayout,
  subgroup: sizes ? sampleSizes : ignoredSubgroup,
  stage,
  tests,
  sigma: ignoredSigma,
  historical: historical(mean, false),
})
const defectives = n('Columns of counts of defective items in each subgroup, one chart each.', 'Columnas con la cantidad de piezas defectuosas de cada subgrupo, una gráfica por columna.')
const defects = n('Columns of counts of defects in each subgroup, one chart each.', 'Columnas con la cantidad de defectos de cada subgrupo, una gráfica por columna.')
const proportion = n('the proportion defective, between 0 and 1', 'la proporción de defectuosas, entre 0 y 1')

const capability: Notes<SettingsOf['stat.quality.capability.normal']> = {
  layout: n(
    '"column": one column holds the data, in subgroups; "rows": one subgroup per row, across 2 or more columns.',
    '"column": una columna tiene los datos, en subgrupos; "rows": un subgrupo por fila, a lo largo de 2 o más columnas.',
  ),
  columns: n('One numeric column (with "rows", the columns of each subgroup).', 'Una columna numérica (con "rows", las columnas de cada subgrupo).'),
  subgroup: n(
    '{ "kind": "number", "value": n } for subgroups of n consecutive values (1 for single values); { "kind": "column", "column": name } for a column of subgroup IDs. Ignored with "rows".',
    '{ "kind": "number", "value": n } para subgrupos de n valores seguidos (1 para valores individuales); { "kind": "column", "column": nombre } para una columna de identificadores de subgrupo. No se usa con "rows".',
  ),
  lsl: n('The lower specification limit; null for none.', 'El límite inferior de especificación; null si no hay.'),
  usl: n('The upper specification limit; null for none.', 'El límite superior de especificación; null si no hay.'),
  target: n('The target, for Cpm; null for none.', 'El valor objetivo, para Cpm; null si no hay.'),
  subgroupMethod: n(
    'How σ within is estimated from subgroups: "pooled" standard deviation, "rbar" average range or "sbar" average standard deviation.',
    'Cómo se estima σ dentro con subgrupos: "pooled" desviación estándar combinada, "rbar" rango promedio o "sbar" desviación estándar promedio.',
  ),
  individualMethod: n(
    'How σ within is estimated from single values: "average-mr" average moving range, "median-mr" median moving range, "mssd" square root of half the mean squared successive difference.',
    'Cómo se estima σ dentro con valores individuales: "average-mr" rango móvil promedio, "median-mr" rango móvil mediano, "mssd" raíz cuadrada de la mitad de la media de las diferencias sucesivas al cuadrado.',
  ),
  unbiased: n('Use the unbiasing constants (c4, d2) in the estimates of σ.', 'Usa las constantes de corrección de sesgo (c4, d2) en las estimaciones de σ.'),
  historical: n(
    'A known "mean" and "sigma" to use instead of estimates from the data; null to estimate each.',
    'Una media ("mean") y una σ ("sigma") conocidas en lugar de estimarlas con los datos; null estima cada una.',
  ),
  tolerance: n('The process spread in standard deviations for Cp and Pp (6 for ±3σ).', 'La dispersión del proceso en desviaciones estándar para Cp y Pp (6 para ±3σ).'),
  confidence: n(
    'Confidence intervals: { "level": percent, "sides": "two" for intervals or "lower" for lower bounds }; null for none.',
    'Intervalos de confianza: { "level": porcentaje, "sides": "two" para intervalos o "lower" para límites inferiores }; null para ninguno.',
  ),
  zValues: n('Also give the benchmark Z values.', 'Da también los valores Z de referencia.'),
  tests: n(
    'Tests for special causes on the capability summary’s control chart (see “Tests for special causes”); the normal capability analysis has no chart.',
    'Pruebas de causas especiales en la gráfica de control del resumen de capacidad (ver “Pruebas de causas especiales”); el análisis de capacidad normal no tiene gráfica.',
  ),
}

const subgroupedValues = {
  layout: n('"column": subgroups down one column; "rows": one subgroup per row, across 2 or more columns.', '"column": subgrupos hacia abajo en una columna; "rows": un subgrupo por fila, a lo largo de 2 o más columnas.'),
  subgroup: n(
    '{ "kind": "number", "value": n } for subgroups of n consecutive rows (1 for single values); { "kind": "column", "column": name } to start a subgroup wherever that column’s value changes.',
    '{ "kind": "number", "value": n } para subgrupos de n filas seguidas (1 para valores individuales); { "kind": "column", "column": nombre } para empezar un subgrupo donde cambia el valor de esa columna.',
  ),
}

/** A note for every setting of every command. */
export const NOTES: { readonly [I in AnalysisId]: Notes<SettingsOf[I]> } = {
  'stat.basic.descriptive': { columns: numericColumns('each summarized on its own', 'cada una resumida por separado') },
  'stat.basic.graphical-summary': {
    columns: numericColumns('one summary each', 'un resumen por columna'),
    confidence: n('The confidence level of the intervals for the mean, median and standard deviation, in percent.', 'El nivel de confianza de los intervalos de la media, la mediana y la desviación estándar, en porcentaje.'),
  },
  'stat.basic.normality': {
    column: n('The numeric column to test.', 'La columna numérica que se prueba.'),
    test: n('"ad" Anderson-Darling, "rj" Ryan-Joiner (similar to Shapiro-Wilk), "ks" Kolmogorov-Smirnov.', '"ad" Anderson-Darling, "rj" Ryan-Joiner (parecida a Shapiro-Wilk), "ks" Kolmogorov-Smirnov.'),
  },
  'graph.histogram': {
    columns: numericColumns('one histogram each', 'un histograma por columna'),
    fit: n('Draw the normal curve with the data’s mean and standard deviation.', 'Dibuja la curva normal con la media y la desviación estándar de los datos.'),
  },
  'graph.boxplot': { columns: numericColumns('one box each (one per group with "group")', 'una caja por columna (una por grupo con "group")'), group, showMean },
  'graph.individual-value': { columns: numericColumns('one plot each (one per group with "group")', 'una gráfica por columna (una por grupo con "group")'), group, showMean },
  'graph.time-series': {
    columns: numericColumns('values in time order', 'valores en orden de tiempo'),
    stamp: n('A date or time column for the x axis; null to number the points 1, 2, 3…', 'Una columna de fecha u hora para el eje x; null para numerar los puntos 1, 2, 3…'),
    overlay: n('Draw every column on one graph (true) or each on its own (false).', 'Dibuja todas las columnas en una gráfica (true) o cada una aparte (false).'),
  },
  'graph.probability': {
    columns: numericColumns('one plot each', 'una gráfica por columna'),
    distribution: n('The distribution fitted, by maximum likelihood.', 'La distribución que se ajusta, por máxima verosimilitud.'),
    level: n('The confidence level of the band around the fitted line, in percent; null for no band.', 'El nivel de confianza de la banda alrededor de la línea ajustada, en porcentaje; null para no dibujarla.'),
  },
  'graph.distribution': {
    distributions: n(
      'One to four distributions drawn together, each { "id": a distribution id, "values": its parameters in order } (see “Distributions”).',
      'De una a cuatro distribuciones dibujadas juntas, cada una { "id": el identificador de la distribución, "values": sus parámetros en orden } (ver “Distribuciones”).',
    ),
    shade: n(
      'A shaded area under a single distribution: { "by": "x" or "probability", "area": "right", "left", "both" (both tails) or "middle", "values": the cut value, or two values, lower first, for "both" or "middle" by x }; null for none.',
      'Un área sombreada bajo una sola distribución: { "by": "x" o "probability", "area": "right", "left", "both" (las dos colas) o "middle", "values": el valor de corte, o dos valores, el menor primero, para "both" o "middle" por x }; null para ninguna.',
    ),
  },
  'graph.dotplot': { columns: numericColumns('one row of dots each (one per group with "group")', 'una fila de puntos por columna (una por grupo con "group")'), group },
  'graph.interval': {
    columns: numericColumns('one interval each (one per group with "group")', 'un intervalo por columna (uno por grupo con "group")'),
    group,
    bars: n('"ci" confidence intervals for the mean, "se" the mean ±1 standard error.', '"ci" intervalos de confianza de la media, "se" la media ±1 error estándar.'),
    level: n('The confidence level in percent, for "ci".', 'El nivel de confianza en porcentaje, para "ci".'),
    pooled: n('Use the pooled standard deviation of all groups, as one-way ANOVA does.', 'Usa la desviación estándar combinada de todos los grupos, como el ANOVA de un factor.'),
    showData: n('Show the values beside each interval.', 'Muestra los valores junto a cada intervalo.'),
  },
  'graph.scatterplot': {
    ys: n('Columns for the vertical axis, one graph each.', 'Columnas para el eje vertical, una gráfica por columna.'),
    x: n('The column for the horizontal axis.', 'La columna del eje horizontal.'),
    group: n('A column of group labels, each group in its own color and symbol; null for none.', 'Una columna con etiquetas de grupo, cada grupo con su color y símbolo; null para ninguno.'),
    line: n('"none", "linear" (a least-squares line, with r and R-sq) or "connect" (join the points in worksheet order).', '"none", "linear" (una recta de mínimos cuadrados, con r y R-cuad.) o "connect" (une los puntos en el orden de la hoja).'),
  },
  'graph.matrix': {
    columns: numericColumns('2 to 10, plotted pair by pair', 'de 2 a 10, graficadas por pares'),
    group: n('A column of group labels, each group in its own color and symbol; null for none.', 'Una columna con etiquetas de grupo, cada grupo con su color y símbolo; null para ninguno.'),
    layout: n('"full" grid or "lower" triangle.', '"full" la cuadrícula completa o "lower" el triángulo inferior.'),
    line: n('Add a least-squares line to each plot.', 'Agrega una recta de mínimos cuadrados a cada gráfica.'),
  },
  'graph.bubble': {
    y: n('The column for the vertical axis.', 'La columna del eje vertical.'),
    x: n('The column for the horizontal axis.', 'La columna del eje horizontal.'),
    size: n('A numeric column whose values set each bubble’s area.', 'Una columna numérica cuyos valores fijan el área de cada burbuja.'),
    group: n('A column of group labels, each group in its own color; null for none.', 'Una columna con etiquetas de grupo, cada grupo con su color; null para ninguno.'),
    label: n('A column whose values label the bubbles; null for none.', 'Una columna cuyos valores rotulan las burbujas; null para ninguna.'),
  },
  'graph.bar': {
    bars: n(
      '"counts": count the rows in each category; "function": a statistic of each variable in each category; "table": values already summarized, one row per category.',
      '"counts": cuenta las filas de cada categoría; "function": una estadística de cada variable en cada categoría; "table": valores ya resumidos, una fila por categoría.',
    ),
    ys: n('The variables, up to 7, for "function" or "table" bars; [] for "counts".', 'Las variables, hasta 7, para barras "function" o "table"; [] para "counts".'),
    stat: n('The statistic of "function" bars.', 'La estadística de las barras "function".'),
    categories: n(
      'One or two category columns; a second one splits each bar of the first. For "table", the column naming each row’s category.',
      'Una o dos columnas de categorías; la segunda divide cada barra de la primera. Para "table", la columna que nombra la categoría de cada fila.',
    ),
    layout: n('"cluster" bars side by side or "stack" them.', '"cluster" barras lado a lado o "stack" apiladas.'),
    percent: n('"none", "total" (percent of all bars) or "category" (percent within each category).', '"none", "total" (porcentaje de todas las barras) o "category" (porcentaje dentro de cada categoría).'),
    order,
    labels: n('Write each bar’s value on it.', 'Escribe el valor de cada barra sobre ella.'),
  },
  'graph.pie': {
    pies: n('"counts": count the rows in each category; "table": values already summarized, with a column naming the categories.', '"counts": cuenta las filas de cada categoría; "table": valores ya resumidos, con una columna que nombra las categorías.'),
    columns: n('For "counts", category columns; for "table", numeric columns of values. One pie each, up to 10.', 'Para "counts", columnas de categorías; para "table", columnas numéricas de valores. Un pastel por columna, hasta 10.'),
    categories: n('For "table", the column naming each row’s category; null for "counts".', 'Para "table", la columna que nombra la categoría de cada fila; null para "counts".'),
    by: n('A column to draw one pie per value; null for none.', 'Una columna para dibujar un pastel por valor; null para ninguna.'),
    order,
    combine: n('Put slices smaller than this percent into Other; null to keep them.', 'Junta en Otros las rebanadas menores que este porcentaje; null para conservarlas.'),
    labels: n('What each slice’s label shows besides its name: "percent", "count" or "both".', 'Qué muestra la etiqueta de cada rebanada además del nombre: "percent", "count" o "both".'),
  },
  'stat.control-charts.subgroups.xbar-r': subgroupChart,
  'stat.control-charts.subgroups.xbar-s': subgroupChart,
  'stat.control-charts.subgroups.xbar': subgroupChart,
  'stat.control-charts.subgroups.r': subgroupChart,
  'stat.control-charts.subgroups.s': subgroupChart,
  'stat.control-charts.individuals.i-mr': individualsChart,
  'stat.control-charts.individuals.i': individualsChart,
  'stat.control-charts.individuals.mr': individualsChart,
  'stat.control-charts.attributes.p': attributesChart(defectives, true, proportion),
  'stat.control-charts.attributes.np': attributesChart(defectives, true, proportion),
  'stat.control-charts.attributes.c': attributesChart(defects, false, n('the average count of defects per subgroup', 'el promedio de defectos por subgrupo')),
  'stat.control-charts.attributes.u': attributesChart(defects, true, n('the average count of defects per unit', 'el promedio de defectos por unidad')),
  'stat.quality.run-chart': {
    ...subgroupedValues,
    columns: numericColumns('one chart each, in time order', 'una gráfica por columna, en orden de tiempo'),
    plot: n('Plot each subgroup’s "mean" or "median".', 'Grafica la media ("mean") o la mediana ("median") de cada subgrupo.'),
  },
  'stat.quality.pareto': {
    defects: n('The column naming the defect (or cause) of each row.', 'La columna que nombra el defecto (o la causa) de cada fila.'),
    frequencies: n('A column of counts or weights (such as cost) for each row; null to count rows.', 'Una columna de conteos o pesos (como el costo) de cada fila; null para contar filas.'),
    by: n('A column to draw one chart per value; null for none.', 'Una columna para dibujar una gráfica por valor; null para ninguna.'),
    combine: n('Put the defects beyond this cumulative percent into Other; null to keep them all.', 'Junta en Otros los defectos después de este porcentaje acumulado; null para conservarlos todos.'),
  },
  'stat.quality.cause-effect': {
    effect: n('The effect (the problem), written at the head of the diagram.', 'El efecto (el problema), escrito en la cabeza del diagrama.'),
    branches: n(
      'Up to 20 branches, each { "label": its name, "column": a column whose values are the causes on it, or null }.',
      'Hasta 20 ramas, cada una { "label": su nombre, "column": una columna cuyos valores son sus causas, o null }.',
    ),
    dropEmpty: n('Leave out branches that have no causes.', 'Omite las ramas sin causas.'),
  },
  'stat.quality.chunky-data': {
    ...subgroupedValues,
    columns: numericColumns('one check each', 'una revisión por columna'),
    increment: n('The measurement increment, such as 0.01; null to find it from the data.', 'El incremento de medición, como 0.01; null para encontrarlo en los datos.'),
  },
  'stat.quality.capability.normal': capability,
  'stat.quality.capability.summary': capability,
}

// ---- Rules beyond the shapes ----

const subgroupRules = n(
  'Subgroups have at least 2 values each; "rows" needs 2 or more columns. A known sigma is positive.',
  'Los subgrupos tienen al menos 2 valores; "rows" necesita 2 o más columnas. Una sigma conocida es positiva.',
)
const individualsRules = n('The layout is "column". A known sigma is positive.', 'La disposición es "column". Una sigma conocida es positiva.')
const proportionRules = n(
  'The layout is "column"; subgroup sizes are whole numbers, 1 or more; a known mean is a proportion between 0 and 1.',
  'La disposición es "column"; los tamaños de subgrupo son enteros, 1 o más; una media conocida es una proporción entre 0 y 1.',
)
const subgroupedValuesRules = n('Subgroup sizes are whole numbers, 1 or more; "rows" needs 2 or more columns.', 'Los tamaños de subgrupo son enteros, 1 o más; "rows" necesita 2 o más columnas.')
const capabilityRules = n(
  'Give "lsl", "usl" or both, the lower one smaller. With "column", one column and a whole subgroup size, 1 or more; with "rows", 2 or more columns. A known sigma is positive.',
  'Da "lsl", "usl" o ambos, el inferior menor. Con "column", una columna y un tamaño de subgrupo entero, 1 o más; con "rows", 2 o más columnas. Una sigma conocida es positiva.',
)

/** The rules each command with checks beyond its shape keeps (commands.ts, `valid`). */
export const RULES: { readonly [I in AnalysisId]?: Localized } = {
  'graph.distribution': n(
    'Each distribution’s parameters are within their ranges (see “Distributions”). A shaded area goes with a single distribution: by "x", one value, or two in increasing order for "both" and "middle"; by "probability", one value between 0 and 1.',
    'Los parámetros de cada distribución están dentro de sus rangos (ver “Distribuciones”). Un área sombreada va con una sola distribución: por "x", un valor, o dos en orden creciente para "both" y "middle"; por "probability", un valor entre 0 y 1.',
  ),
  'graph.interval': n('With "ci" bars, the level is from 50 to 99.9.', 'Con barras "ci", el nivel va de 50 a 99.9.'),
  'graph.bar': n(
    '"counts" takes one or two category columns and no variables; "function" and "table" take variables, and several variables go with one category column at most. Percents only of values that add up (counts, tables, or the "sum", "count" or "missing" statistic); "category" percents need two levels: two category columns, or several variables.',
    '"counts" lleva una o dos columnas de categorías y ninguna variable; "function" y "table" llevan variables, y varias variables van con una columna de categorías como máximo. Porcentajes solo de valores que se suman (conteos, tablas o las estadísticas "sum", "count" o "missing"); los porcentajes "category" necesitan dos niveles: dos columnas de categorías o varias variables.',
  ),
  'graph.pie': n('"table" pies need the "categories" column, and "counts" pies take none. "combine" is between 0 and 100.', 'Los pasteles "table" necesitan la columna "categories" y los "counts" no llevan ninguna. "combine" está entre 0 y 100.'),
  'stat.control-charts.subgroups.xbar-r': subgroupRules,
  'stat.control-charts.subgroups.xbar-s': subgroupRules,
  'stat.control-charts.subgroups.xbar': subgroupRules,
  'stat.control-charts.subgroups.r': subgroupRules,
  'stat.control-charts.subgroups.s': subgroupRules,
  'stat.control-charts.individuals.i-mr': individualsRules,
  'stat.control-charts.individuals.i': individualsRules,
  'stat.control-charts.individuals.mr': individualsRules,
  'stat.control-charts.attributes.p': proportionRules,
  'stat.control-charts.attributes.np': proportionRules,
  'stat.control-charts.attributes.c': n('The layout is "column"; a known mean is positive.', 'La disposición es "column"; una media conocida es positiva.'),
  'stat.control-charts.attributes.u': n('The layout is "column"; subgroup sizes are positive; a known mean is positive.', 'La disposición es "column"; los tamaños de subgrupo son positivos; una media conocida es positiva.'),
  'stat.quality.run-chart': subgroupedValuesRules,
  'stat.quality.pareto': n('"combine" is between 0 and 100.', '"combine" está entre 0 y 100.'),
  'stat.quality.cause-effect': n('The effect, or at least one branch, has words or a column.', 'El efecto, o al menos una rama, tiene palabras o una columna.'),
  'stat.quality.chunky-data': subgroupedValuesRules,
  'stat.quality.capability.normal': capabilityRules,
  'stat.quality.capability.summary': capabilityRules,
}

/** A general description of what a command's settings must keep together, for one without rules of its own. */
export const NO_RULES = n('Check the settings against the command’s description.', 'Revisa las opciones con la descripción del comando.')
