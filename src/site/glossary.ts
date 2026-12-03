// The bilingual glossary at /learn/glossary/ and /es/aprende/glosario/: each term with its name in
// English and Spanish, its meaning and the article that explains it. Most definitions are the
// ones the app's results show (src/i18n/resultStrings.ts), so the glossary and the app always say
// the same thing.
import type { Localized } from '../i18n/i18n'
import { results } from '../i18n/resultStrings.ts'

export interface GlossaryEntry {
  term: Localized
  text: Localized
  /** The Learn article that explains the term, by id. */
  article: string
  /** Values for the definition's placeholders. */
  vars?: Record<string, string>
}

const same = (term: string): Localized => ({ en: term, es: term })

export const GLOSSARY: readonly GlossaryEntry[] = [
  // Basic statistics
  { term: same('N'), text: results.glossaryN, article: 'descriptive-statistics' },
  { term: same('N*'), text: results.glossaryNMissing, article: 'descriptive-statistics' },
  { term: results.statMean, text: results.glossaryMean, article: 'descriptive-statistics' },
  { term: results.statSEMean, text: results.glossarySEMean, article: 'descriptive-statistics' },
  { term: { en: 'Standard deviation (StDev)', es: 'Desviación estándar (Desv. est.)' }, text: results.glossaryStDev, article: 'descriptive-statistics' },
  { term: { en: 'Quartiles (Q1, median, Q3)', es: 'Cuartiles (Q1, mediana, Q3)' }, text: results.glossaryQuartiles, article: 'descriptive-statistics' },
  { term: { en: 'Minimum and maximum', es: 'Mínimo y máximo' }, text: results.glossaryExtremes, article: 'descriptive-statistics' },
  { term: results.summaryVariance, text: results.glossaryVariance, article: 'graphical-summary' },
  { term: results.summarySkewness, text: results.glossarySkewness, article: 'graphical-summary' },
  { term: results.summaryKurtosis, text: results.glossaryKurtosis, article: 'graphical-summary' },
  { term: { en: 'Confidence interval (CI)', es: 'Intervalo de confianza (IC)' }, text: results.glossaryCi, article: 'confidence-intervals-explained' },
  { term: results.normalityPValue, text: results.glossaryPValue, article: 'normality-test' },
  { term: same('Anderson-Darling'), text: results.glossaryAd, article: 'normality-test' },
  { term: same('Ryan-Joiner'), text: results.glossaryRj, article: 'normality-test' },
  { term: same('Kolmogorov-Smirnov'), text: results.glossaryKs, article: 'normality-test' },
  { term: results.relR, text: results.relGlossaryR, article: 'correlation' },
  { term: results.relRsq, text: results.relGlossaryRsq, article: 'scatterplot' },
  { term: same('S'), text: results.relGlossaryS, article: 'scatterplot' },
  { term: results.relGlossaryLineTerm, text: results.relGlossaryLine, article: 'scatterplot' },
  // Graphs
  { term: { en: 'Histogram bar', es: 'Barra del histograma' }, text: results.glossaryBar, article: 'histogram' },
  { term: results.glossaryNormalCurveTerm, text: results.glossaryNormalCurve, article: 'histogram' },
  { term: results.glossaryBoxTerm, text: results.glossaryBox, article: 'boxplot' },
  { term: results.glossaryWhiskerTerm, text: results.glossaryWhisker, article: 'boxplot' },
  { term: results.glossaryOutlierTerm, text: results.glossaryOutlier, article: 'boxplot' },
  { term: results.glossaryIndividualValueTerm, text: results.glossaryIndividualValue, article: 'individual-value-plot' },
  { term: results.glossaryTimeSeriesTerm, text: results.glossaryTimeSeries, article: 'time-series-plot' },
  { term: results.dotGlossaryTerm, text: results.dotGlossary, article: 'dotplot' },
  { term: results.dotGlossaryWidthTerm, text: results.dotGlossaryWidth, article: 'dotplot' },
  { term: results.ipGlossarySeTerm, text: results.ipGlossarySe, article: 'interval-plot' },
  { term: results.ipPooledStDev, text: results.ipGlossaryPooled, article: 'interval-plot' },
  { term: { en: 'Panel (matrix plot)', es: 'Panel (gráfica de matriz)' }, text: results.matrixGlossary, article: 'matrix-plot' },
  { term: results.bubbleGlossaryTerm, text: results.bubbleGlossary, article: 'bubble-plot' },
  { term: results.bcGlossaryTerm, text: results.bcGlossary, article: 'bar-chart' },
  { term: results.bcGlossaryClusterTerm, text: results.bcGlossaryCluster, article: 'bar-chart' },
  { term: results.bcGlossaryStackTerm, text: results.bcGlossaryStack, article: 'bar-chart' },
  { term: results.bcGlossaryWithinTerm, text: results.bcGlossaryWithin, article: 'bar-chart' },
  { term: results.pcGlossaryTerm, text: results.pcGlossary, article: 'pie-chart' },
  { term: { en: 'Other (slice or bar)', es: 'Otros (rebanada o barra)' }, text: results.pcGlossaryOther, article: 'pie-chart', vars: { max: '7' } },
  { term: results.dpDensity, text: results.dpGlossaryDensity, article: 'distribution-plot' },
  { term: results.dpProbability, text: results.dpGlossaryProbability, article: 'distribution-plot' },
  { term: results.dpTail, text: results.dpGlossaryTail, article: 'distribution-plot' },
  { term: results.ppPercentile, text: results.ppGlossaryPercentile, article: 'probability-plot' },
  { term: results.ppPlottingPosition, text: results.ppGlossaryPosition, article: 'probability-plot' },
  // Control charts
  { term: results.ccGlossaryCenterTerm, text: results.ccGlossaryCenter, article: 'control-charts-explained' },
  { term: results.ccGlossaryLimitsTerm, text: results.ccGlossaryLimits, article: 'control-charts-explained' },
  { term: results.ccGlossarySpecialTerm, text: results.ccGlossarySpecial, article: 'common-vs-special-cause-variation' },
  { term: results.ccGlossaryTestsTerm, text: results.ccGlossaryTests, article: 'special-cause-tests' },
  { term: results.ccGlossarySubgroupTerm, text: results.ccGlossarySubgroup, article: 'control-charts-explained' },
  { term: results.ccSigmaWithin, text: results.ccGlossarySigma, article: 'control-charts-explained' },
  { term: results.ccStage, text: results.ccGlossaryStage, article: 'control-charts-explained' },
  { term: results.ccYMR, text: results.ccGlossaryMovingRange, article: 'i-mr-chart' },
  // Capability
  { term: same('Cp'), text: results.capGlossaryCp, article: 'cp-cpk-pp-ppk' },
  { term: same('Cpk'), text: results.capGlossaryCpk, article: 'cp-cpk-pp-ppk' },
  { term: { en: 'Pp and Ppk', es: 'Pp y Ppk' }, text: results.capGlossaryPp, article: 'cp-cpk-pp-ppk' },
  { term: same('Cpm'), text: results.capGlossaryCpm, article: 'cp-cpk-pp-ppk' },
  { term: same('PPM'), text: results.capGlossaryPpm, article: 'capability-analysis-normal' },
  { term: results.capStDevOverall, text: results.capGlossaryOverall, article: 'cp-cpk-pp-ppk' },
  { term: results.capZBench, text: results.capGlossaryZ, article: 'capability-analysis-normal' },
  // Quality tools
  { term: results.rcGlossaryAboutTerm, text: results.rcGlossaryAbout, article: 'run-chart' },
  { term: results.rcGlossaryUpDownTerm, text: results.rcGlossaryUpDown, article: 'run-chart' },
  { term: results.rcGlossaryClusteringTerm, text: results.rcGlossaryClustering, article: 'run-chart' },
  { term: results.rcGlossaryTrendsTerm, text: results.rcGlossaryTrends, article: 'run-chart' },
  { term: results.paGlossaryParetoTerm, text: results.paGlossaryPareto, article: 'pareto-chart' },
  { term: results.paCumulativeTitle, text: results.paGlossaryCumulative, article: 'pareto-chart' },
  { term: { en: 'Effect (cause-and-effect diagram)', es: 'Efecto (diagrama de causa y efecto)' }, text: results.ceGlossaryEffect, article: 'cause-and-effect-diagram' },
  { term: { en: 'Branch (cause-and-effect diagram)', es: 'Rama (diagrama de causa y efecto)' }, text: results.ceGlossaryBranch, article: 'cause-and-effect-diagram' },
  { term: results.ckGlossaryChunkyTerm, text: results.ckGlossaryChunky, article: 'chunky-data-check' },
  { term: results.ckGlossaryIncrementTerm, text: results.ckGlossaryIncrement, article: 'chunky-data-check' },
  { term: results.ckGlossaryValuesTerm, text: results.ckGlossaryValues, article: 'chunky-data-check' },
]
