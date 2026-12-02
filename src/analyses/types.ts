import type { Range, Worksheet } from '../data/worksheet'
import type { Regional } from '../data/regional'
import type { PythonScript } from '../engine/protocol'
import type { DescriptiveResult } from './descriptive'

/** What an analysis gives back, ready to show. */
export type AnalysisResult = DescriptiveResult

/** An analysis to run: its Python, and how to read what the Python returns. */
export interface AnalysisRun {
  script: PythonScript
  /** File name for "Download .py". */
  fileName: string
  /** The result, or null if the value is not what the script returns. */
  read: (value: unknown) => AnalysisResult | null
}

export type AnalysisStatus =
  | { state: 'running' }
  | { state: 'done'; result: AnalysisResult }
  | { state: 'failed'; reason: 'start' | 'python' | 'result'; message: string }

/** What every analysis dialog receives. */
export interface AnalysisProps {
  title: string
  worksheet: Worksheet
  regional: Regional
  /** The worksheet selection when the dialog was opened, to start from. */
  selection: Range
  onRun: (run: AnalysisRun) => void
  onClose: () => void
}
