import type { Localized } from '../i18n/i18n'
import type { Shortcut } from './shortcuts'

/**
 * The new-feature phases from "Roadmap and effort" in CLAUDE.md (P2 to P11; R0 to R11 bring what
 * already works into Rust and add nothing). Each menu leaf names the phase that delivers it,
 * following the plan's feature table; Later is the predictive analytics module, after P11.
 */
export const PHASES = ['P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9', 'P10', 'P11', 'Later'] as const
export type Phase = (typeof PHASES)[number]

/** A menu command: one analysis, graph or tool. */
export interface MenuLeaf {
  kind: 'leaf'
  /** Unique among its siblings; the dotted path of ids identifies it app-wide. */
  id: string
  label: Localized
  /** The build phase that delivers it. Absent once the command works (see COMMANDS). */
  phase?: Phase
  /** Keyboard shortcut of a working command. */
  shortcut?: Shortcut
}

/** An entry that opens a further menu. Top-level menus are submenus too. */
export interface Submenu {
  kind: 'submenu'
  id: string
  label: Localized
  children: readonly MenuEntry[]
}

export interface Separator {
  kind: 'separator'
}

export type MenuNode = MenuLeaf | Submenu
export type MenuEntry = MenuNode | Separator

export const leaf = (id: string, en: string, es: string, phase: Phase): MenuLeaf => ({
  kind: 'leaf',
  id,
  label: { en, es },
  phase,
})

/** A working command. Its dotted id must be listed in COMMANDS, where the app finds its handler. */
export const command = (id: string, en: string, es: string, shortcut?: Shortcut): MenuLeaf => ({
  kind: 'leaf',
  id,
  label: { en, es },
  ...(shortcut ? { shortcut } : {}),
})

export const submenu = (id: string, en: string, es: string, children: readonly MenuEntry[]): Submenu => ({
  kind: 'submenu',
  id,
  label: { en, es },
  children,
})

export const SEP: Separator = { kind: 'separator' }

/** Dotted ids of the commands that work. Every one needs a handler in App. */
export const COMMANDS = [
  'file.new',
  'file.open',
  'file.save',
  'file.save-as',
  'file.share',
  'file.details',
  'file.report',
  'file.run-recipe',
  'file.save-recipe',
  'file.import',
  'file.export.csv',
  'file.export.xlsx',
  'data.sort',
  'data.subset',
  'data.stack',
  'data.unstack',
  'data.recode',
  'data.change-type',
  'data.extract-date',
  'data.insert-rows',
  'data.delete-rows',
  'data.insert-columns',
  'data.delete-columns',
  'calc.calculator',
  'calc.super',
  'calc.patterned',
  'calc.random',
  'calc.distributions',
  'stat.basic.descriptive',
  'stat.basic.graphical-summary',
  'stat.basic.normality',
  'stat.control-charts.subgroups.xbar-r',
  'stat.control-charts.subgroups.xbar-s',
  'stat.control-charts.subgroups.xbar',
  'stat.control-charts.subgroups.r',
  'stat.control-charts.subgroups.s',
  'stat.control-charts.individuals.i-mr',
  'stat.control-charts.individuals.i',
  'stat.control-charts.individuals.mr',
  'stat.control-charts.attributes.p',
  'stat.control-charts.attributes.np',
  'stat.control-charts.attributes.c',
  'stat.control-charts.attributes.u',
  'stat.quality.run-chart',
  'stat.quality.pareto',
  'stat.quality.cause-effect',
  'stat.quality.chunky-data',
  'stat.quality.capability.normal',
  'stat.quality.capability.summary',
  'graph.histogram',
  'graph.boxplot',
  'graph.individual-value',
  'graph.time-series',
  'graph.probability',
  'graph.distribution',
  'graph.dotplot',
  'graph.interval',
  'graph.scatterplot',
  'graph.matrix',
  'graph.bubble',
  'graph.bar',
  'graph.pie',
  'help.guide',
  'help.examples',
  'help.shortcuts',
  'help.learn',
  'help.ai-assistants',
  'help.about',
] as const
export type CommandId = (typeof COMMANDS)[number]
export const isCommandId = (id: string): id is CommandId => (COMMANDS as readonly string[]).includes(id)

const FILE = submenu('file', 'File', 'Archivo', [
  command('new', 'New project', 'Proyecto nuevo'),
  SEP,
  command('open', 'Open project…', 'Abrir proyecto…', { key: 'o' }),
  command('save', 'Save project', 'Guardar proyecto', { key: 's' }),
  command('save-as', 'Save project as…', 'Guardar proyecto como…', { key: 's', shift: true }),
  command('share', 'Download a copy to share', 'Descargar una copia para compartir'),
  command('details', 'Project details…', 'Datos del proyecto…'),
  command('report', 'Report…', 'Reporte…'),
  SEP,
  command('run-recipe', 'Run recipe…', 'Ejecutar receta…'),
  command('save-recipe', 'Save recipe…', 'Guardar receta…'),
  SEP,
  command('import', 'Import data…', 'Importar datos…'),
  submenu('export', 'Export data', 'Exportar datos', [
    command('csv', 'CSV file…', 'Archivo CSV…'),
    command('xlsx', 'Excel workbook (.xlsx)…', 'Libro de Excel (.xlsx)…'),
  ]),
])

const DATA = submenu('data', 'Data', 'Datos', [
  command('sort', 'Sort…', 'Ordenar…'),
  command('subset', 'Subset worksheet…', 'Subconjunto de la hoja…'),
  SEP,
  command('stack', 'Stack columns…', 'Apilar columnas…'),
  command('unstack', 'Unstack column…', 'Desapilar columna…'),
  SEP,
  command('recode', 'Recode values…', 'Recodificar valores…'),
  command('change-type', 'Change data type…', 'Cambiar tipo de datos…'),
  command('extract-date', 'Extract from date/time…', 'Extraer de fecha/hora…'),
  SEP,
  command('insert-rows', 'Insert rows', 'Insertar filas'),
  command('delete-rows', 'Delete rows', 'Eliminar filas'),
  command('insert-columns', 'Insert columns', 'Insertar columnas'),
  command('delete-columns', 'Delete columns', 'Eliminar columnas'),
])

const CALC = submenu('calc', 'Calc', 'Calc', [
  command('calculator', 'Calculator…', 'Calculadora…'),
  command('super', 'Super calculator', 'Supercalculadora', { key: 'k' }),
  command('patterned', 'Make patterned data…', 'Crear datos con patrón…'),
  SEP,
  command('random', 'Random data…', 'Datos aleatorios…'),
  command('distributions', 'Probability distributions…', 'Distribuciones de probabilidad…'),
])

const STAT = submenu('stat', 'Stat', 'Estadísticas', [
  submenu('basic', 'Basic Statistics', 'Estadística básica', [
    command('descriptive', 'Descriptive statistics…', 'Estadísticas descriptivas…'),
    command('graphical-summary', 'Graphical summary…', 'Resumen gráfico…'),
    command('normality', 'Normality test…', 'Prueba de normalidad…'),
    SEP,
    leaf('one-z', '1-sample Z', 'Z de 1 muestra', 'P2'),
    leaf('one-t', '1-sample t', 't de 1 muestra', 'P2'),
    leaf('two-t', '2-sample t', 't de 2 muestras', 'P2'),
    leaf('paired-t', 'Paired t', 't pareada', 'P2'),
    SEP,
    leaf('one-proportion', '1 proportion', '1 proporción', 'P2'),
    leaf('two-proportions', '2 proportions', '2 proporciones', 'P2'),
    leaf('one-poisson', '1-sample Poisson rate', 'Tasa de Poisson de 1 muestra', 'P2'),
    leaf('two-poisson', '2-sample Poisson rate', 'Tasa de Poisson de 2 muestras', 'P2'),
    SEP,
    leaf('one-variance', '1 variance', '1 varianza', 'P2'),
    leaf('two-variances', '2 variances', '2 varianzas', 'P2'),
    SEP,
    leaf('correlation', 'Correlation', 'Correlación', 'P2'),
    leaf('covariance', 'Covariance', 'Covarianza', 'P2'),
    SEP,
    leaf('outlier', 'Outlier test', 'Prueba de valores atípicos', 'P2'),
    leaf('poisson-fit', 'Goodness-of-fit test for Poisson', 'Prueba de bondad de ajuste para Poisson', 'P2'),
  ]),
  submenu('regression', 'Regression', 'Regresión', [
    leaf('fit', 'Fit regression model', 'Ajustar modelo de regresión', 'P6'),
    leaf('best-subsets', 'Best subsets', 'Mejores subconjuntos', 'P6'),
    leaf('fitted-line', 'Fitted line plot', 'Gráfica de línea ajustada', 'P6'),
    leaf('optimizer', 'Response optimizer', 'Optimizador de respuesta', 'P6'),
    SEP,
    leaf('nonlinear', 'Nonlinear regression', 'Regresión no lineal', 'P11'),
    leaf('orthogonal', 'Orthogonal regression', 'Regresión ortogonal', 'P11'),
    leaf('pls', 'Partial least squares', 'Mínimos cuadrados parciales', 'P11'),
    SEP,
    leaf('binary-logistic', 'Binary logistic regression', 'Regresión logística binaria', 'P6'),
    leaf('ordinal-logistic', 'Ordinal logistic regression', 'Regresión logística ordinal', 'P11'),
    leaf('nominal-logistic', 'Nominal logistic regression', 'Regresión logística nominal', 'P11'),
    leaf('poisson', 'Poisson regression', 'Regresión de Poisson', 'P6'),
  ]),
  submenu('anova', 'ANOVA', 'ANOVA', [
    leaf('one-way', 'One-way ANOVA', 'ANOVA de un factor', 'P2'),
    leaf('means', 'Analysis of means', 'Análisis de medias', 'P2'),
    leaf('equal-variances', 'Test for equal variances', 'Prueba de varianzas iguales', 'P2'),
    SEP,
    leaf('main-effects', 'Main effects plot', 'Gráfica de efectos principales', 'P2'),
    leaf('interaction', 'Interaction plot', 'Gráfica de interacción', 'P2'),
    SEP,
    leaf('glm', 'General linear model', 'Modelo lineal general', 'P6'),
    leaf('mixed', 'Mixed effects model', 'Modelo de efectos mixtos', 'P11'),
    leaf('manova', 'MANOVA', 'MANOVA', 'P11'),
  ]),
  submenu('doe', 'DOE', 'DOE', [
    leaf('factorial', 'Factorial design', 'Diseño factorial', 'P7'),
    leaf('screening', 'Screening design', 'Diseño de cribado', 'P7'),
    leaf('response-surface', 'Response surface design', 'Diseño de superficie de respuesta', 'P7'),
    leaf('mixture', 'Mixture design', 'Diseño de mezclas', 'P7'),
    leaf('taguchi', 'Taguchi design', 'Diseño de Taguchi', 'P7'),
    leaf('optimal', 'Optimal design', 'Diseño óptimo', 'P11'),
    SEP,
    leaf('effects-plots', 'Effects plots', 'Gráficas de efectos', 'P7'),
  ]),
  SEP,
  submenu('control-charts', 'Control Charts', 'Gráficas de control', [
    submenu('subgroups', 'Variables charts for subgroups', 'Gráficas de variables para subgrupos', [
      command('xbar-r', 'Xbar-R chart…', 'Gráfica Xbarra-R…'),
      command('xbar-s', 'Xbar-S chart…', 'Gráfica Xbarra-S…'),
      command('xbar', 'Xbar chart…', 'Gráfica Xbarra…'),
      command('r', 'R chart…', 'Gráfica R…'),
      command('s', 'S chart…', 'Gráfica S…'),
      SEP,
      leaf('i-mr-r-s', 'I-MR-R/S chart (between/within)', 'Gráfica I-MR-R/S (entre/dentro)', 'P8'),
      leaf('zone', 'Zone chart', 'Gráfica de zonas', 'P8'),
    ]),
    submenu('individuals', 'Variables charts for individuals', 'Gráficas de variables para individuos', [
      command('i-mr', 'I-MR chart…', 'Gráfica I-MR…'),
      command('i', 'Individuals chart…', 'Gráfica de individuos…'),
      command('mr', 'Moving range chart…', 'Gráfica de rango móvil…'),
      SEP,
      leaf('z-mr', 'Z-MR chart', 'Gráfica Z-MR', 'P8'),
    ]),
    submenu('attributes', 'Attributes charts', 'Gráficas de atributos', [
      command('p', 'P chart…', 'Gráfica P…'),
      command('np', 'NP chart…', 'Gráfica NP…'),
      command('c', 'C chart…', 'Gráfica C…'),
      command('u', 'U chart…', 'Gráfica U…'),
      SEP,
      leaf('laney-p', 'Laney P′ chart', 'Gráfica P′ de Laney', 'P8'),
      leaf('laney-u', 'Laney U′ chart', 'Gráfica U′ de Laney', 'P8'),
    ]),
    submenu('time-weighted', 'Time-weighted charts', 'Gráficas ponderadas en el tiempo', [
      leaf('moving-average', 'Moving average chart', 'Gráfica de promedio móvil', 'P8'),
      leaf('ewma', 'EWMA chart', 'Gráfica EWMA', 'P8'),
      leaf('cusum', 'CUSUM chart', 'Gráfica CUSUM', 'P8'),
    ]),
    submenu('multivariate', 'Multivariate charts', 'Gráficas multivariadas', [
      leaf('t-squared', 'T² chart', 'Gráfica T²', 'P8'),
      leaf('generalized-variance', 'Generalized variance chart', 'Gráfica de varianza generalizada', 'P8'),
      leaf('mewma', 'MEWMA chart', 'Gráfica MEWMA', 'P8'),
    ]),
    submenu('rare-events', 'Rare event charts', 'Gráficas de eventos poco frecuentes', [
      leaf('g', 'G chart', 'Gráfica G', 'P8'),
      leaf('t', 'T chart', 'Gráfica T', 'P8'),
    ]),
    SEP,
    leaf('acceptance', 'Acceptance control chart', 'Gráfica de control de aceptación', 'P8'),
  ]),
  submenu('quality', 'Quality Tools', 'Herramientas de calidad', [
    command('run-chart', 'Run chart…', 'Gráfica de corridas…'),
    command('pareto', 'Pareto chart…', 'Diagrama de Pareto…'),
    command('cause-effect', 'Cause-and-effect diagram…', 'Diagrama de causa y efecto…'),
    command('chunky-data', 'Chunky-data check…', 'Revisión de resolución de datos…'),
    SEP,
    submenu('capability', 'Capability analysis', 'Análisis de capacidad', [
      command('normal', 'Normal…', 'Normal…'),
      command('summary', 'Capability summary (normal)…', 'Resumen de capacidad (normal)…'),
      SEP,
      leaf('nonnormal', 'Nonnormal', 'No normal', 'P8'),
      leaf('nonparametric', 'Nonparametric', 'No paramétrica', 'P8'),
      leaf('between-within', 'Between/within', 'Entre/dentro', 'P8'),
      leaf('batch', 'Batch', 'Por lotes', 'P8'),
      leaf('binomial', 'Binomial', 'Binomial', 'P8'),
      leaf('poisson', 'Poisson', 'Poisson', 'P8'),
      leaf('automated', 'Automated', 'Automatizada', 'P11'),
    ]),
    leaf('distribution-id', 'Individual distribution identification', 'Identificación de distribución individual', 'P11'),
    leaf('box-cox', 'Box-Cox transformation', 'Transformación de Box-Cox', 'P8'),
    leaf('johnson', 'Johnson transformation', 'Transformación de Johnson', 'P11'),
    SEP,
    submenu('gage', 'Gage study', 'Estudio del sistema de medición', [
      leaf('worksheet', 'Create gage R&R study worksheet', 'Crear hoja de trabajo para estudio R&R', 'P3'),
      leaf('crossed', 'Gage R&R (crossed)', 'R&R del sistema de medición (cruzado)', 'P3'),
      leaf('nested', 'Gage R&R (nested)', 'R&R del sistema de medición (anidado)', 'P3'),
      leaf('expanded', 'Expanded gage R&R', 'R&R del sistema de medición ampliado', 'P11'),
      leaf('run-chart', 'Gage run chart', 'Gráfica de corridas del sistema de medición', 'P3'),
      leaf('linearity-bias', 'Gage linearity and bias', 'Linealidad y sesgo del sistema de medición', 'P3'),
      leaf('type-1', 'Type 1 gage study', 'Estudio tipo 1 del sistema de medición', 'P3'),
      leaf('attribute', 'Attribute gage study', 'Estudio del sistema de medición por atributos', 'P3'),
      leaf('emp', 'EMP crossed', 'EMP cruzado', 'P3'),
      SEP,
      leaf('vda-5', 'VDA 5 study', 'Estudio VDA 5', 'P8'),
    ]),
    leaf('attribute-agreement', 'Attribute agreement analysis', 'Análisis de concordancia de atributos', 'P3'),
    SEP,
    leaf('multi-vari', 'Multi-vari chart', 'Gráfica multi-vari', 'P5'),
    leaf('variability', 'Variability chart', 'Gráfica de variabilidad', 'P5'),
    SEP,
    leaf('tolerance-intervals', 'Tolerance intervals', 'Intervalos de tolerancia', 'P8'),
    leaf('acceptance-sampling', 'Acceptance sampling', 'Muestreo de aceptación', 'P8'),
    SEP,
    leaf('oee', 'OEE calculator', 'Calculadora de OEE', 'P5'),
  ]),
  submenu('dominant-cause', 'Dominant-Cause Tools', 'Herramientas de causa dominante', [
    leaf('concentration', 'Concentration chart', 'Gráfica de concentración', 'P5'),
    leaf('components-search', 'Components search', 'Búsqueda de componentes', 'P5'),
    leaf('paired-comparisons', 'Paired comparisons', 'Comparaciones pareadas', 'P5'),
    leaf('product-process-search', 'Product/process search', 'Búsqueda de producto/proceso', 'P5'),
    leaf('variables-search', 'Variables search', 'Búsqueda de variables', 'P5'),
    SEP,
    leaf('b-vs-c', 'B vs C test', 'Prueba B vs C', 'P5'),
    leaf('end-count', 'Tukey end-count test', 'Prueba de conteo de extremos de Tukey', 'P5'),
    SEP,
    leaf('tolerance-parallelogram', 'Realistic tolerance parallelogram', 'Paralelogramo de tolerancia realista', 'P5'),
    leaf('measurement-agreement', 'Measurement agreement plot', 'Gráfica de concordancia de mediciones', 'P5'),
    leaf('pre-control', 'Pre-Control', 'Precontrol', 'P5'),
  ]),
  SEP,
  submenu('reliability', 'Reliability/Survival', 'Confiabilidad/Supervivencia', [
    leaf('distribution', 'Distribution analysis', 'Análisis de distribución', 'P11'),
    leaf('accelerated-life', 'Accelerated life testing', 'Pruebas de vida acelerada', 'P11'),
    leaf('life-regression', 'Regression with life data', 'Regresión con datos de vida', 'P11'),
    leaf('cox', 'Cox regression', 'Regresión de Cox', 'P11'),
    leaf('probit', 'Probit analysis', 'Análisis probit', 'P11'),
    SEP,
    leaf('test-plans', 'Test plans', 'Planes de prueba', 'P11'),
    leaf('repairable', 'Repairable systems', 'Sistemas reparables', 'P11'),
    leaf('warranty', 'Warranty analysis', 'Análisis de garantía', 'P11'),
    leaf('stability', 'Stability study', 'Estudio de estabilidad', 'P11'),
  ]),
  submenu('multivariate', 'Multivariate', 'Multivariado', [
    leaf('principal-components', 'Principal components', 'Componentes principales', 'P9'),
    leaf('factor', 'Factor analysis', 'Análisis factorial', 'P11'),
    leaf('discriminant', 'Discriminant analysis', 'Análisis discriminante', 'P11'),
    leaf('cluster-observations', 'Cluster observations', 'Conglomerado de observaciones', 'P9'),
    leaf('cluster-variables', 'Cluster variables', 'Conglomerado de variables', 'P9'),
    leaf('correspondence', 'Correspondence analysis', 'Análisis de correspondencia', 'P11'),
    leaf('item', 'Item analysis', 'Análisis de ítems', 'P9'),
  ]),
  submenu('time-series', 'Time Series', 'Series de tiempo', [
    leaf('trend', 'Trend analysis', 'Análisis de tendencia', 'P9'),
    leaf('decomposition', 'Decomposition', 'Descomposición', 'P9'),
    leaf('moving-average', 'Moving average', 'Promedio móvil', 'P9'),
    leaf('single-exponential', 'Single exponential smoothing', 'Suavización exponencial simple', 'P9'),
    leaf('double-exponential', 'Double exponential smoothing', 'Suavización exponencial doble', 'P9'),
    leaf('winters', "Winters' method", 'Método de Winters', 'P9'),
    SEP,
    leaf('autocorrelation', 'Autocorrelation', 'Autocorrelación', 'P9'),
    leaf('partial-autocorrelation', 'Partial autocorrelation', 'Autocorrelación parcial', 'P9'),
    leaf('cross-correlation', 'Cross correlation', 'Correlación cruzada', 'P9'),
    SEP,
    leaf('arima', 'ARIMA', 'ARIMA', 'P11'),
    leaf('best-arima', 'Forecast with best ARIMA', 'Pronóstico con el mejor ARIMA', 'P11'),
    leaf('dickey-fuller', 'Augmented Dickey-Fuller test', 'Prueba de Dickey-Fuller aumentada', 'P11'),
  ]),
  submenu('tables', 'Tables', 'Tablas', [
    leaf('tally', 'Tally individual variables', 'Recuento de variables individuales', 'P2'),
    leaf('cross-tabulation', 'Cross tabulation and chi-square', 'Tabulación cruzada y chi-cuadrada', 'P2'),
    leaf('chi-square-fit', 'Chi-square goodness-of-fit test', 'Prueba de bondad de ajuste de chi-cuadrada', 'P2'),
  ]),
  SEP,
  submenu('nonparametrics', 'Nonparametrics', 'No paramétricas', [
    leaf('sign', '1-sample sign test', 'Prueba de los signos de 1 muestra', 'P2'),
    leaf('wilcoxon', '1-sample Wilcoxon', 'Wilcoxon de 1 muestra', 'P2'),
    leaf('mann-whitney', 'Mann-Whitney', 'Mann-Whitney', 'P2'),
    leaf('kruskal-wallis', 'Kruskal-Wallis', 'Kruskal-Wallis', 'P2'),
    leaf('mood-median', "Mood's median test", 'Prueba de la mediana de Mood', 'P2'),
    leaf('friedman', 'Friedman test', 'Prueba de Friedman', 'P2'),
    leaf('runs', 'Runs test', 'Prueba de corridas', 'P2'),
  ]),
  submenu('equivalence', 'Equivalence Tests', 'Pruebas de equivalencia', [
    leaf('one-sample', '1-sample', '1 muestra', 'P2'),
    leaf('two-sample', '2-sample', '2 muestras', 'P2'),
    leaf('paired', 'Paired', 'Pareada', 'P2'),
    leaf('crossover', '2×2 crossover design', 'Diseño cruzado 2×2', 'P2'),
  ]),
  submenu('power', 'Power and Sample Size', 'Potencia y tamaño de muestra', [
    leaf('one-z', '1-sample Z', 'Z de 1 muestra', 'P2'),
    leaf('one-t', '1-sample t', 't de 1 muestra', 'P2'),
    leaf('two-t', '2-sample t', 't de 2 muestras', 'P2'),
    leaf('paired-t', 'Paired t', 't pareada', 'P2'),
    leaf('one-proportion', '1 proportion', '1 proporción', 'P2'),
    leaf('two-proportions', '2 proportions', '2 proporciones', 'P2'),
    leaf('one-variance', '1 variance', '1 varianza', 'P2'),
    leaf('two-variances', '2 variances', '2 varianzas', 'P2'),
    leaf('one-way', 'One-way ANOVA', 'ANOVA de un factor', 'P2'),
    SEP,
    leaf('estimation', 'Sample size for estimation', 'Tamaño de muestra para estimación', 'P2'),
    leaf('tolerance-intervals', 'Sample size for tolerance intervals', 'Tamaño de muestra para intervalos de tolerancia', 'P2'),
    SEP,
    leaf('factorial', '2-level factorial design', 'Diseño factorial de 2 niveles', 'P7'),
    leaf('plackett-burman', 'Plackett-Burman design', 'Diseño de Plackett-Burman', 'P7'),
  ]),
  submenu('resampling', 'Resampling', 'Remuestreo', [
    leaf('bootstrap-one', '1-sample bootstrap', 'Bootstrap de 1 muestra', 'P2'),
    leaf('bootstrap-two', '2-sample bootstrap', 'Bootstrap de 2 muestras', 'P2'),
    leaf('randomization', 'Randomization test', 'Prueba de aleatorización', 'P2'),
  ]),
  SEP,
  submenu('predictive', 'Predictive Analytics', 'Análisis predictivo', [
    leaf('decision-tree', 'Decision tree', 'Árbol de decisión', 'Later'),
    leaf('random-forest', 'Random forest', 'Bosque aleatorio', 'Later'),
    leaf('gradient-boosting', 'Gradient boosting', 'Potenciación del gradiente', 'Later'),
    leaf('model-comparison', 'Automated model comparison', 'Comparación automática de modelos', 'Later'),
  ]),
])

const GRAPH = submenu('graph', 'Graph', 'Gráfica', [
  command('histogram', 'Histogram…', 'Histograma…'),
  command('dotplot', 'Dotplot…', 'Gráfica de puntos…'),
  command('boxplot', 'Boxplot…', 'Gráfica de caja…'),
  command('individual-value', 'Individual value plot…', 'Gráfica de valores individuales…'),
  command('interval', 'Interval plot…', 'Gráfica de intervalos…'),
  SEP,
  command('scatterplot', 'Scatterplot…', 'Gráfica de dispersión…'),
  command('matrix', 'Matrix plot…', 'Gráfica de matriz…'),
  command('bubble', 'Bubble plot…', 'Gráfica de burbujas…'),
  SEP,
  command('bar', 'Bar chart…', 'Gráfica de barras…'),
  command('pie', 'Pie chart…', 'Gráfica circular…'),
  command('time-series', 'Time series plot…', 'Gráfica de series de tiempo…'),
  SEP,
  command('probability', 'Probability plot…', 'Gráfica de probabilidad…'),
  command('distribution', 'Distribution plot…', 'Gráfica de distribución…'),
  SEP,
  submenu('3d', '3D plots', 'Gráficas 3D', [
    leaf('contour', 'Contour plot', 'Gráfica de contorno', 'P7'),
    leaf('surface', '3D surface plot', 'Gráfica de superficie 3D', 'P7'),
    leaf('wireframe', '3D wireframe plot', 'Gráfica de malla 3D', 'P7'),
  ]),
  submenu('advanced', 'Advanced plots', 'Gráficas avanzadas', [
    leaf('heatmap', 'Heatmap', 'Mapa de calor', 'P10'),
    leaf('parallel', 'Parallel coordinates plot', 'Gráfica de coordenadas paralelas', 'P10'),
    leaf('correlogram', 'Correlogram', 'Correlograma', 'P10'),
    leaf('binned-scatterplot', 'Binned scatterplot', 'Gráfica de dispersión agrupada', 'P10'),
    leaf('wafer', 'Wafer plot', 'Gráfica de oblea', 'P10'),
  ]),
  SEP,
  leaf('builder', 'Graph builder', 'Generador de gráficas', 'P10'),
])

const HELP = submenu('help', 'Help', 'Ayuda', [
  command('guide', 'How to use StatLab', 'Cómo usar StatLab'),
  command('examples', 'Examples…', 'Ejemplos…'),
  command('shortcuts', 'Keyboard shortcuts', 'Atajos de teclado'),
  command('learn', 'Learn statistics (articles)', 'Aprende estadística (artículos)'),
  command('ai-assistants', 'StatLab for AI assistants…', 'StatLab para asistentes de IA…'),
  SEP,
  command('about', 'About StatLab', 'Acerca de StatLab'),
])

/** The menu bar, left to right, in the conventional order for statistics software. The project workspace joins in P4. */
export const MENUS: readonly Submenu[] = [FILE, DATA, CALC, STAT, GRAPH, HELP]

/** Every leaf with its dotted id (file.save, stat.basic.descriptive...). */
export function* allLeaves(entries: readonly MenuEntry[] = MENUS, prefix = ''): Generator<[string, MenuLeaf]> {
  for (const entry of entries) {
    if (entry.kind === 'separator') continue
    const id = prefix ? `${prefix}.${entry.id}` : entry.id
    if (entry.kind === 'leaf') yield [id, entry]
    else yield* allLeaves(entry.children, id)
  }
}

/** The menus that lead to the leaf with this dotted id, top menu first, ending with the leaf; null if none has it. */
export function menuTrail(id: string, entries: readonly MenuEntry[] = MENUS): MenuNode[] | null {
  const [head, ...rest] = id.split('.')
  for (const entry of entries) {
    if (entry.kind === 'separator' || entry.id !== head) continue
    if (rest.length === 0) return entry.kind === 'leaf' ? [entry] : null
    if (entry.kind !== 'submenu') return null
    const below = menuTrail(rest.join('.'), entry.children)
    if (below) return [entry, ...below]
  }
  return null
}
