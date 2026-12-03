// Example 1: is a CNC lathe stable and capable? Descriptive statistics, normality, graphs over
// time, variables control charts, a run chart, the chunky-data check and capability analysis.
import { SHAFT_CALIPER, SHAFT_COOLANT, SHAFT_DIAMETER } from './data'
import { step, type Example } from './example'
import { SHAFT_NOTES as N } from './notes'

const SUBGROUPS = 25
const SIZE = 5
const HOUR = 3_600_000
/** 30 November 2026, 06:00, when the first shift starts. */
const START = Date.UTC(2026, 10, 30, 6)
const shiftOf = (subgroup: number) => (subgroup <= 8 ? 'A' : subgroup <= 16 ? 'B' : 'C')

const LIMITS = { lsl: 24.95, usl: 25.05, target: 25 }
const subgroups = { kind: 'number', value: SIZE }

export const SHAFT_DIAMETERS: Example = {
  id: 'shaft-diameters',
  file: { en: 'shaft-diameters', es: 'diametros-de-ejes' },
  title: { en: 'Shaft diameters on a CNC lathe', es: 'Diámetros de ejes en un torno CNC' },
  summary: {
    en: 'Is a lathe stable and capable? 125 pump shafts in 25 hourly subgroups: descriptive statistics, normality, control charts that catch a chipped insert, a caliper too coarse for the job, and Cp and Cpk against 25.000 ± 0.050 mm.',
    es: '¿El torno es estable y capaz? 125 ejes de bomba en 25 subgrupos por hora: estadística descriptiva, normalidad, gráficas de control que detectan un inserto despostillado, un calibrador demasiado burdo para el trabajo y Cp y Cpk contra 25.000 ± 0.050 mm.',
  },
  columns: [
    { key: 'subgroup', name: { en: 'Subgroup', es: 'Subgrupo' }, type: 'numeric', values: Array.from({ length: SUBGROUPS * SIZE }, (_, i) => Math.floor(i / SIZE) + 1) },
    { key: 'shift', name: { en: 'Shift', es: 'Turno' }, type: 'text', values: Array.from({ length: SUBGROUPS * SIZE }, (_, i) => shiftOf(Math.floor(i / SIZE) + 1)) },
    { key: 'diameter', name: { en: 'Diameter', es: 'Diámetro' }, type: 'numeric', values: SHAFT_DIAMETER },
    { key: 'caliper', name: { en: 'Caliper', es: 'Calibrador' }, type: 'numeric', values: SHAFT_CALIPER },
    { key: 'hour', name: { en: 'Hour', es: 'Hora' }, type: 'date', values: Array.from({ length: SUBGROUPS }, (_, i) => START + i * HOUR) },
    { key: 'coolant', name: { en: 'Coolant', es: 'Refrigerante' }, type: 'numeric', values: SHAFT_COOLANT },
  ],
  givens: ['25.000', '0.050', '0.003'],
  items: [
    N.intro,
    step('stat.basic.descriptive', (c) => ({ columns: [c('diameter')] })),
    N.descriptive,
    step('graph.histogram', (c) => ({ columns: [c('diameter')], fit: true })),
    N.histogram,
    step('stat.basic.normality', (c) => ({ column: c('diameter'), test: 'ad' })),
    N.normality,
    step('stat.basic.graphical-summary', (c) => ({ columns: [c('diameter')] })),
    N.graphicalSummary,
    step('graph.probability', (c) => ({ columns: [c('diameter')], distribution: 'normal' })),
    N.probability,
    step('graph.time-series', (c) => ({ columns: [c('coolant')], stamp: c('hour') })),
    N.timeSeries,
    step('stat.control-charts.individuals.i-mr', (c) => ({ columns: [c('coolant')] })),
    N.coolantChart,
    step('stat.control-charts.subgroups.xbar-r', (c) => ({ columns: [c('diameter')], subgroup: { kind: 'column', column: c('subgroup') } })),
    N.xbarR,
    step('stat.control-charts.subgroups.xbar', (c) => ({ columns: [c('diameter')], subgroup: subgroups, sigma: 'pooled', tests: [1, 2, 3, 4, 5, 6, 7, 8] })),
    step('stat.control-charts.subgroups.r', (c) => ({ columns: [c('diameter')], subgroup: subgroups })),
    N.xbarAndR,
    step('stat.quality.run-chart', (c) => ({ columns: [c('diameter')], subgroup: subgroups, plot: 'mean' })),
    N.runChart,
    step('graph.boxplot', (c) => ({ columns: [c('diameter')], group: c('shift'), showMean: true })),
    step('graph.individual-value', (c) => ({ columns: [c('diameter')], group: c('shift'), showMean: true })),
    N.shifts,
    step('stat.quality.chunky-data', (c) => ({ columns: [c('caliper')], subgroup: subgroups })),
    step('stat.quality.chunky-data', (c) => ({ columns: [c('diameter')], subgroup: subgroups })),
    N.chunky,
    step('stat.quality.capability.normal', (c) => ({ columns: [c('diameter')], subgroup: subgroups, ...LIMITS, confidence: { level: 95, sides: 'two' } })),
    N.capability,
    step('stat.quality.capability.summary', (c) => ({ columns: [c('diameter')], subgroup: subgroups, ...LIMITS })),
    N.capabilitySummary,
    N.conclusion,
  ],
}
