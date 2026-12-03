// Example 2: where do an injection-molding cell's defects come from? Attributes control charts,
// Pareto charts by count and by cost, bar and pie charts, a cause-and-effect diagram, and
// Xbar-S charts and a dotplot of cap weights by mold cavity.
import type { Lang } from '../i18n/i18n'
import { MOLD_AUDIT, MOLD_BLEMISHES, MOLD_CAPS_EXAMINED, MOLD_DEFECTIVE, MOLD_INSPECTED, MOLD_SURFACE, MOLD_WEIGHT } from './data'
import { step, type Example } from './example'
import { MOLDING_NOTES as N } from './notes'

const DAY = 86_400_000
/** Monday 2 November 2026: the first of 25 production days. */
const START = Date.UTC(2026, 10, 2)

/** The defects found in the 25 days, most frequent first, with the scrap or rework cost of each. */
const DEFECTS: { en: string; es: string; shifts: [number, number, number]; unitCost: number }[] = [
  { en: 'Short shot', es: 'Pieza incompleta', shifts: [40, 49, 76], unitCost: 0.42 },
  { en: 'Flash', es: 'Rebaba', shifts: [27, 44, 30], unitCost: 1.1 },
  { en: 'Sink mark', es: 'Rechupe', shifts: [25, 24, 20], unitCost: 0.42 },
  { en: 'Black specks', es: 'Puntos negros', shifts: [15, 10, 21], unitCost: 0.42 },
  { en: 'Warp', es: 'Deformación', shifts: [14, 7, 11], unitCost: 0.42 },
  { en: 'Color streaks', es: 'Vetas de color', shifts: [8, 10, 9], unitCost: 0.42 },
  { en: 'Bubbles', es: 'Burbujas', shifts: [7, 8, 3], unitCost: 0.42 },
]
const total = (shifts: readonly number[]) => shifts.reduce((sum, count) => sum + count, 0)

/** The possible causes of short shots the team brainstormed, by branch. */
const CAUSES: Record<'machine' | 'material' | 'method' | 'people' | 'measurement' | 'environment', { en: string; es: string }[]> = {
  machine: [
    { en: 'Worn check ring', es: 'Anillo de retención gastado' },
    { en: 'Partly blocked vents', es: 'Venteos parcialmente tapados' },
    { en: 'Heater band failing', es: 'Resistencia de calefacción fallando' },
  ],
  material: [
    { en: 'Resin not dried', es: 'Resina sin secar' },
    { en: 'Regrind above 20%', es: 'Molido arriba de 20%' },
  ],
  method: [
    { en: 'Injection pressure set low', es: 'Presión de inyección baja' },
    { en: 'Hold time shortened', es: 'Tiempo de sostenimiento recortado' },
  ],
  people: [
    { en: 'Night shift new to the press', es: 'Turno de noche nuevo en la prensa' },
    { en: 'Purge skipped at start-up', es: 'Purga omitida al arrancar' },
  ],
  measurement: [{ en: 'Visual check only, no gauge', es: 'Solo revisión visual, sin calibrador' }],
  environment: [
    { en: 'Cold plant at night', es: 'Planta fría de noche' },
    { en: 'Humid days', es: 'Días húmedos' },
  ],
}
const causes = (branch: keyof typeof CAUSES) => (lang: Lang) => CAUSES[branch].map((cause) => cause[lang])

const BRANCHES = [
  ['machine', 'Machine', 'Máquina'],
  ['material', 'Material', 'Material'],
  ['method', 'Method', 'Método'],
  ['people', 'People', 'Personal'],
  ['measurement', 'Measurement', 'Medición'],
  ['environment', 'Environment', 'Entorno'],
] as const

export const MOLDING_DEFECTS: Example = {
  id: 'molding-defects',
  file: { en: 'molding-defects', es: 'defectos-de-moldeo' },
  title: { en: 'Defects in an injection-molding cell', es: 'Defectos en una celda de moldeo por inyección' },
  summary: {
    en: 'Where do the defects come from? 25 days of inspection data from a cap-molding cell: P, NP, C and U charts that find one bad day, Pareto charts by count and by cost, bar and pie charts by shift, a cause-and-effect diagram, and cap weights by mold cavity.',
    es: '¿De dónde vienen los defectos? 25 días de inspección en una celda que moldea tapas: gráficas P, NP, C y U que encuentran un mal día, diagramas de Pareto por cantidad y por costo, gráficas de barras y circulares por turno, un diagrama de causa y efecto y el peso de las tapas por cavidad.',
  },
  columns: [
    { key: 'day', name: { en: 'Day', es: 'Día' }, type: 'date', values: Array.from({ length: MOLD_INSPECTED.length }, (_, i) => START + i * DAY) },
    { key: 'inspected', name: { en: 'Inspected', es: 'Inspeccionadas' }, type: 'numeric', values: MOLD_INSPECTED },
    { key: 'defective', name: { en: 'Defective', es: 'Defectuosas' }, type: 'numeric', values: MOLD_DEFECTIVE },
    { key: 'audit', name: { en: 'Audit defective', es: 'Defectuosas auditoría' }, type: 'numeric', values: MOLD_AUDIT },
    { key: 'blemishes', name: { en: 'Tray blemishes', es: 'Manchas charola' }, type: 'numeric', values: MOLD_BLEMISHES },
    { key: 'examined', name: { en: 'Caps examined', es: 'Tapas revisadas' }, type: 'numeric', values: MOLD_CAPS_EXAMINED },
    { key: 'surface', name: { en: 'Surface defects', es: 'Defectos superficie' }, type: 'numeric', values: MOLD_SURFACE },
    { key: 'defect', name: { en: 'Defect', es: 'Defecto' }, type: 'text', values: (lang) => DEFECTS.map((defect) => defect[lang]) },
    { key: 'count', name: { en: 'Count', es: 'Cantidad' }, type: 'numeric', values: DEFECTS.map((defect) => total(defect.shifts)) },
    { key: 'cost', name: { en: 'Cost', es: 'Costo' }, type: 'numeric', values: DEFECTS.map((defect) => Math.round(total(defect.shifts) * defect.unitCost * 100) / 100) },
    ...(['A', 'B', 'C'] as const).map((shift, i) => ({
      key: `shift${shift}`,
      name: { en: `Shift ${shift}`, es: `Turno ${shift}` },
      type: 'numeric' as const,
      values: DEFECTS.map((defect) => defect.shifts[i]),
    })),
    ...BRANCHES.map(([key, en, es]) => ({ key, name: { en, es }, type: 'text' as const, values: causes(key) })),
    { key: 'weight', name: { en: 'Weight', es: 'Peso' }, type: 'numeric', values: MOLD_WEIGHT },
    { key: 'cavity', name: { en: 'Cavity', es: 'Cavidad' }, type: 'numeric', values: MOLD_WEIGHT.map((_, i) => (i % 4) + 1) },
  ],
  givens: ['4.2', '500', '610', '200', '1.10', '0.42'],
  items: [
    N.intro,
    step('stat.control-charts.attributes.p', (c) => ({ columns: [c('defective')], subgroup: { kind: 'column', column: c('inspected') } })),
    N.pChart,
    step('stat.control-charts.attributes.np', (c) => ({ columns: [c('audit')], subgroup: { kind: 'number', value: 200 } })),
    N.npChart,
    step('stat.control-charts.attributes.c', (c) => ({ columns: [c('blemishes')] })),
    N.cChart,
    step('stat.control-charts.attributes.u', (c) => ({ columns: [c('surface')], subgroup: { kind: 'column', column: c('examined') } })),
    N.uChart,
    step('stat.quality.pareto', (c) => ({ defects: c('defect'), frequencies: c('count') })),
    N.paretoCount,
    step('stat.quality.pareto', (c) => ({ defects: c('defect'), frequencies: c('cost') })),
    N.paretoCost,
    step('graph.bar', (c) => ({ bars: 'table', ys: [c('shiftA'), c('shiftB'), c('shiftC')], categories: [c('defect')], layout: 'cluster', order: 'worksheet' })),
    N.barChart,
    step('graph.pie', (c) => ({ pies: 'table', columns: [c('shiftA'), c('shiftB'), c('shiftC')], categories: c('defect'), order: 'worksheet' })),
    N.pieChart,
    step('stat.quality.cause-effect', (c, lang) => ({
      effect: N.effect[lang],
      branches: BRANCHES.map(([key]) => ({ label: c(key), column: c(key) })),
    })),
    N.causeEffect,
    step('stat.control-charts.subgroups.xbar-s', (c) => ({ columns: [c('weight')], subgroup: { kind: 'number', value: 10 } })),
    step('stat.control-charts.subgroups.s', (c) => ({ columns: [c('weight')], subgroup: { kind: 'number', value: 10 } })),
    N.weightCharts,
    step('graph.dotplot', (c) => ({ columns: [c('weight')], group: c('cavity') })),
    N.dotplot,
    N.conclusion,
  ],
}
