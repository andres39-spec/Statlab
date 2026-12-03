// The worked example in the file for AI assistants: a whole project as an assistant should write
// one, with its data, notes and analyses. Its data are made up for the example. Tests check that
// it reads, that its data are sound and that every step is ready to run.
import type { Lang } from '../i18n/i18n'
import type { Recipe } from './recipe'

const DIAMETERS = [25.012, 24.998, 25.004, 25.021, 24.99, 25.007, 25.015, 24.996, 25.003, 25.018, 25.009, 24.993, 25.011, 25.002, 25.024, 24.997, 25.006, 25.014, 25, 25.008]
const TIMES = DIAMETERS.map((_, index) => {
  const minutes = 7 * 60 + 30 * index
  return `2026-12-01 ${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`
})

const WORDS = {
  en: {
    name: 'Lathe 3 shaft diameters',
    description: 'Does lathe 3 turn shafts within 25.00 ± 0.05 mm? Twenty shafts measured in the order made on 1 December 2026, by two operators.',
    diameter: 'Diameter (mm)',
    operator: 'Operator',
    time: 'Measured at',
    notes: [
      'Question: can lathe 3 hold the shaft diameter within 25.00 ± 0.05 mm? The data are 20 shafts measured with a bench micrometer, one every 30 minutes during the day shift, in the order they were made.',
      'First, stability. The I-MR chart shows whether the diameter stays steady from shaft to shaft; points beyond the limits, or long runs on one side of the center line, would mean something changed during the shift.',
      'If the process is stable, the capability summary compares its spread with the specification, 24.95 to 25.05 mm. Compare Cpk with the customer’s minimum of 1.33, and see whether the mean sits near the 25.00 target.',
      'Ana ran the lathe in the morning and Luis in the afternoon. The boxplot shows whether their diameters differ.',
      'What to decide: if Cpk is below 1.33, find out whether centering the process or reducing its spread gains more; if the operators’ boxes differ, compare how each one sets up the lathe.',
    ],
  },
  es: {
    name: 'Diámetros de ejes del torno 3',
    description: '¿El torno 3 hace ejes dentro de 25.00 ± 0.05 mm? Veinte ejes medidos en el orden en que se hicieron el 1 de diciembre de 2026, por dos operadores.',
    diameter: 'Diámetro (mm)',
    operator: 'Operador',
    time: 'Medido a las',
    notes: [
      'Pregunta: ¿puede el torno 3 mantener el diámetro de los ejes dentro de 25.00 ± 0.05 mm? Los datos son 20 ejes medidos con un micrómetro de banco, uno cada 30 minutos durante el turno de día, en el orden en que se hicieron.',
      'Primero, la estabilidad. La gráfica I-MR muestra si el diámetro se mantiene estable de un eje a otro; puntos fuera de los límites, o rachas largas de un lado de la línea central, indicarían que algo cambió durante el turno.',
      'Si el proceso es estable, el resumen de capacidad compara su dispersión con la especificación, de 24.95 a 25.05 mm. Compara el Cpk con el mínimo del cliente, 1.33, y mira si la media queda cerca del objetivo de 25.00.',
      'Ana operó el torno en la mañana y Luis en la tarde. La gráfica de caja muestra si sus diámetros son distintos.',
      'Qué decidir: si el Cpk es menor que 1.33, averigua si gana más centrar el proceso o reducir su dispersión; si las cajas de los operadores difieren, compara cómo prepara cada uno el torno.',
    ],
  },
} satisfies Record<Lang, unknown>

/** The example project, in a language. */
export function aiExample(lang: Lang): Recipe {
  const words = WORDS[lang]
  const [question, stability, capability, operators, decide] = words.notes
  return {
    name: words.name,
    description: words.description,
    data: {
      columns: [
        { name: words.diameter, type: 'numeric', values: DIAMETERS },
        { name: words.operator, type: 'text', values: DIAMETERS.map((_, index) => (index < 10 ? 'Ana' : 'Luis')) },
        { name: words.time, type: 'date', values: TIMES },
      ],
    },
    steps: [
      { note: question },
      { note: stability },
      { command: 'stat.control-charts.individuals.i-mr', settings: { columns: [words.diameter] } },
      { note: capability },
      {
        command: 'stat.quality.capability.summary',
        settings: { columns: [words.diameter], subgroup: { kind: 'number', value: 1 }, lsl: 24.95, usl: 25.05, target: 25 },
      },
      { note: operators },
      { command: 'graph.boxplot', settings: { columns: [words.diameter], group: words.operator } },
      { note: decide },
    ],
  }
}
