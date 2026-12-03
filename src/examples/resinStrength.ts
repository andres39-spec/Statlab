// Example 3: which resin supplier should a lab approve? A calculated column, interval plots,
// scatterplots, a matrix plot and a bubble plot, a distribution plot of the risk below the minimum
// strength, a Weibull probability plot of fatigue life, and I and MR charts of incoming lots.
import { RESIN_AREA, RESIN_CYCLES, RESIN_ELONGATION, RESIN_LOAD, RESIN_MOISTURE, RESIN_TEMPERATURE, RESIN_VISCOSITY } from './data'
import { calculation, step, type Example } from './example'
import { RESIN_NOTES as N } from './notes'

/** The lowest tensile strength the part's drawing accepts, MPa. */
export const MINIMUM_STRENGTH = 45
/** Supplier B's strength as the distribution plot draws it: the mean and standard deviation, rounded. */
export const SUPPLIER_B = { mean: 48.33, sd: 1.44 }

export const RESIN_STRENGTH: Example = {
  id: 'resin-strength',
  file: { en: 'resin-strength', es: 'resistencia-de-resina' },
  title: { en: 'Choosing a resin supplier in the lab', es: 'Elegir proveedor de resina en el laboratorio' },
  summary: {
    en: 'Which supplier’s resin is strong enough? 45 test bars from three suppliers: a column made with the calculator, interval, scatter, matrix and bubble plots, the risk below the minimum strength on a distribution plot, fatigue life on a Weibull plot, and I and MR charts of incoming lots.',
    es: '¿La resina de qué proveedor es suficientemente resistente? 45 probetas de tres proveedores: una columna hecha con la calculadora, gráficas de intervalos, de dispersión, de matriz y de burbujas, el riesgo bajo la resistencia mínima en una gráfica de distribución, la vida a fatiga en una gráfica de Weibull y gráficas I y MR de los lotes que llegan.',
  },
  columns: [
    { key: 'supplier', name: { en: 'Supplier', es: 'Proveedor' }, type: 'text', values: RESIN_LOAD.map((_, i) => 'ABC'[Math.floor(i / 15)]) },
    { key: 'temperature', name: { en: 'Mold temp', es: 'Temp molde' }, type: 'numeric', values: RESIN_TEMPERATURE },
    { key: 'moisture', name: { en: 'Moisture', es: 'Humedad' }, type: 'numeric', values: RESIN_MOISTURE },
    { key: 'area', name: { en: 'Area', es: 'Área' }, type: 'numeric', values: RESIN_AREA },
    { key: 'load', name: { en: 'Load', es: 'Carga' }, type: 'numeric', values: RESIN_LOAD },
    { key: 'strength', name: { en: 'Strength', es: 'Resistencia' }, type: 'numeric', formula: (c) => `round('${c('load')}' / '${c('area')}', 2)` },
    { key: 'elongation', name: { en: 'Elongation', es: 'Elongación' }, type: 'numeric', values: RESIN_ELONGATION },
    { key: 'viscosity', name: { en: 'Viscosity', es: 'Viscosidad' }, type: 'numeric', values: RESIN_VISCOSITY },
    { key: 'cycles', name: { en: 'Cycles', es: 'Ciclos' }, type: 'numeric', values: RESIN_CYCLES },
  ],
  givens: ['0.01', '10,000', '446'],
  items: [
    N.intro,
    calculation('strength'),
    N.calculation,
    step('stat.basic.descriptive', (c) => ({ columns: [c('strength'), c('elongation')] })),
    N.descriptive,
    step('graph.interval', (c) => ({ columns: [c('strength')], group: c('supplier'), bars: 'ci', level: 95, showData: true })),
    N.interval,
    step('graph.scatterplot', (c) => ({ ys: [c('strength')], x: c('temperature'), group: c('supplier'), line: 'linear' })),
    N.scatterplot,
    step('graph.matrix', (c) => ({ columns: [c('strength'), c('elongation'), c('temperature'), c('moisture')], layout: 'lower', line: true })),
    N.matrix,
    step('graph.bubble', (c) => ({ y: c('strength'), x: c('temperature'), size: c('moisture'), group: c('supplier') })),
    N.bubble,
    step('graph.distribution', () => ({
      distributions: [{ id: 'normal', values: [SUPPLIER_B.mean, SUPPLIER_B.sd] }],
      shade: { by: 'x', area: 'left', values: [MINIMUM_STRENGTH] },
    })),
    N.distribution,
    step('graph.probability', (c) => ({ columns: [c('cycles')], distribution: 'weibull' })),
    N.weibull,
    step('stat.control-charts.individuals.i', (c) => ({ columns: [c('viscosity')] })),
    step('stat.control-charts.individuals.mr', (c) => ({ columns: [c('viscosity')] })),
    N.lots,
    N.conclusion,
  ],
}
