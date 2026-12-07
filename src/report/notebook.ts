// Results' Python as a Jupyter notebook (.ipynb, nbformat 4.5): a Markdown cell naming each result,
// its script exactly as Show code shows it, and a cell that shows `result`, the values StatLab reads
// from the script. Opens in Jupyter, VS Code, Google Colab and other notebook tools.
import type { Lang, Localized } from '../i18n/i18n'

export interface NotebookResult {
  title: string
  /** Who ran it, if they gave a name. */
  author?: string
  /** When it ran (or last ran again), as an ISO date and time. */
  when: string
  code: string
}

type Cell = { cell_type: 'markdown' | 'code'; id: string; metadata: Record<string, never>; source: string[] } & (
  | { cell_type: 'markdown' }
  | { cell_type: 'code'; execution_count: null; outputs: [] }
)

const MADE_WITH: Localized = {
  en: 'Made with StatLab (https://statlab.cc). Each result’s first cell is the Python behind it, with its data written in; the next shows `result`, the values StatLab reads from it. The cells run with Python 3, NumPy and SciPy.',
  es: 'Hecho con StatLab (https://statlab.cc). La primera celda de cada resultado es el código de Python detrás de él, con sus datos incluidos; la siguiente muestra `result`, los valores que StatLab lee de él. Las celdas corren con Python 3, NumPy y SciPy.',
}
const BY: Localized = { en: 'by {name}', es: 'por {name}' }
const UNTITLED: Localized = { en: 'StatLab results', es: 'Resultados de StatLab' }

/** Text as a notebook stores it: lines, each but the last ending in a newline. */
const lines = (text: string): string[] => text.split('\n').map((line, i, all) => (i < all.length - 1 ? `${line}\n` : line)).filter((line, i, all) => line !== '' || i < all.length - 1)

/** The notebook, as the text of an .ipynb file. With one result, its title heads the notebook. */
export function notebook(results: readonly NotebookResult[], lang: Lang, title?: string): string {
  const cells: Cell[] = []
  let count = 0
  const markdown = (text: string) => cells.push({ cell_type: 'markdown', id: `cell-${++count}`, metadata: {}, source: lines(text) })
  const code = (text: string) => cells.push({ cell_type: 'code', id: `cell-${++count}`, metadata: {}, execution_count: null, outputs: [], source: lines(text) })
  const date = (iso: string) => {
    const value = new Date(iso)
    return Number.isNaN(value.getTime()) ? '' : new Intl.DateTimeFormat(lang, { dateStyle: 'long', timeStyle: 'short' }).format(value)
  }
  const meta = (result: NotebookResult) => [result.author ? BY[lang].replace('{name}', () => result.author ?? '') : '', date(result.when)].filter(Boolean).join(' · ')

  const single = results.length === 1
  markdown(`# ${title || (single ? results[0].title : UNTITLED[lang])}\n\n${single && meta(results[0]) ? `${meta(results[0])}\n\n` : ''}${MADE_WITH[lang]}`)
  for (const result of results) {
    if (!single) markdown(`## ${result.title}${meta(result) ? `\n\n${meta(result)}` : ''}`)
    code(result.code)
    code('result')
  }
  const file = {
    cells,
    metadata: {
      kernelspec: { name: 'python3', display_name: 'Python 3', language: 'python' },
      language_info: { name: 'python', file_extension: '.py', mimetype: 'text/x-python' },
    },
    nbformat: 4,
    nbformat_minor: 5,
  }
  return `${JSON.stringify(file, null, 1)}\n`
}

/** "histogram.py" → "histogram.ipynb". */
export const notebookName = (fileName: string) => `${fileName.replace(/\.py$/i, '')}.ipynb`
