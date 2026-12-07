// Stat › Quality Tools › Cause-and-effect diagram: the problem at the head and the possible causes
// on branches, one worksheet column of causes per branch. The script has the causes written in
// (what Show code shows); Python tidies the lists, and the app draws the diagram
// (src/charts/fishbone.ts).
import { displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { isRecord } from './controlChartResult'
import { variableName } from './descriptive'
import { isCauseEffectResult, type CauseEffectBranch, type CauseEffectResult } from './qualityResult'

export { isCauseEffectResult, type CauseEffectBranch, type CauseEffectResult }

export interface CauseEffectBranchSetting {
  /** The branch's name; when blank, the column's name. */
  label: string
  /** The column that lists the branch's causes; -1 for a branch without causes yet. */
  column: number
}

export interface CauseEffectSettings {
  /** The problem at the head of the diagram. */
  effect: string
  branches: CauseEffectBranchSetting[]
  /** Leave out branches that have no causes. */
  dropEmpty: boolean
}

/** The usual six branches (the 6 Ms in plain words), in English and Spanish. */
export const DEFAULT_BRANCHES = {
  en: ['Personnel', 'Machines', 'Materials', 'Methods', 'Measurements', 'Environment'],
  es: ['Personal', 'Máquinas', 'Materiales', 'Métodos', 'Mediciones', 'Medio ambiente'],
} as const

/** Most causes a branch may hold; the diagram stays readable well below this. */
export const MAX_CAUSES = 200

const CODE = (effect: string, branches: string, dropEmpty: boolean) => `# Cause-and-effect diagram, as drawn by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the diagram.

# The problem at the head of the diagram.
effect = ${JSON.stringify(effect)}
# Each branch, with the cells of its column of causes (None for an empty cell).
branches = [
${branches}
]
# Leave out branches that have no causes.
drop_empty = ${dropEmpty ? 'True' : 'False'}


def causes_of(cells):
    """A branch's causes: blank cells and repeats left out, in the order they first appear."""
    causes = []
    for cell in cells:
        text = (cell or "").strip()
        if text and text not in causes:
            causes.append(text)
    return causes[:${MAX_CAUSES}]


result = {"effect": effect, "branches": [{"label": label, "causes": causes_of(cells)} for label, cells in branches]}
if drop_empty:
    result["branches"] = [branch for branch in result["branches"] if branch["causes"]]

print(f"Effect: {effect or '(not named)'}")
for branch in result["branches"]:
    print(f"{branch['label']}: {'; '.join(branch['causes']) or '(no causes listed)'}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots(figsize=(10, 5))
    ax.axis("off")
    ax.plot([0, 10], [0, 0], color="black")
    ax.text(10.1, 0, effect, va="center", bbox={"edgecolor": "black", "facecolor": "white"})
    half = (len(result["branches"]) + 1) // 2
    for k, branch in enumerate(result["branches"]):
        side = 1 if k % 2 == 0 else -1
        x = 1 + (k // 2) * 8 / max(1, half)
        ax.plot([x, x + 1.5], [side * 3, 0], color="black")
        ax.text(x, side * 3.3, branch["label"], ha="center", va="bottom" if side > 0 else "top", weight="bold")
        for j, cause in enumerate(branch["causes"][:8]):
            y = side * (2.6 - j * 0.32)
            ax.text(x + 1.5 * (1 - abs(y) / 3) - 0.1, y, cause, ha="right", va="center", fontsize=8)
    plt.show()
`

/** The diagram script's variables, as plain data: the Rust engine's input. */
export interface CauseEffectInput {
  effect: string
  branches: { label: string; cells: (string | null)[] }[]
  drop_empty: boolean
}

/** The Python behind a cause-and-effect diagram. */
export function causeEffectScript(worksheet: Worksheet, settings: CauseEffectSettings, regional: Regional): { script: PythonScript; input: CauseEffectInput } {
  const branches = settings.branches
    .filter((branch) => branch.label.trim() !== '' || branch.column >= 0)
    .map((branch) => {
      const column = branch.column >= 0 ? worksheet.columns[branch.column] : undefined
      const label = branch.label.trim() || (branch.column >= 0 ? variableName(worksheet, branch.column) : '')
      return { label, cells: (column?.values ?? []).map((value) => (value === null ? null : displayValue(value, column!.type, regional))) }
    })
  const literals = branches.map(({ label, cells }) => {
    const items = cells.map((cell) => (cell === null ? 'None' : JSON.stringify(cell)))
    const lines: string[] = []
    for (let i = 0; i < items.length; i += 6) lines.push(`        ${items.slice(i, i + 6).join(', ')},`)
    return `    (${JSON.stringify(label)}, [${lines.length ? `\n${lines.join('\n')}\n    ` : ''}]),`
  })
  const effect = settings.effect.trim()
  return {
    script: { code: CODE(effect, literals.join('\n'), settings.dropEmpty), packages: [] },
    input: { effect, branches, drop_empty: settings.dropEmpty },
  }
}

/** The engine's result; null if it is not what the script returns. */
export function readCauseEffect(value: unknown): CauseEffectResult | null {
  if (!isRecord(value)) return null
  const result = { kind: 'cause-effect', effect: value.effect, branches: value.branches }
  return isCauseEffectResult(result) ? result : null
}
