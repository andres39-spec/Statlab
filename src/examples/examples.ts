// The examples under Help › Examples, in the order the dialog lists them. Together they use every
// working Stat and Graph command (examples.test.ts checks), so each new phase extends them.
import type { Example } from './example'
import { MOLDING_DEFECTS } from './moldingDefects'
import { RESIN_STRENGTH } from './resinStrength'
import { SHAFT_DIAMETERS } from './shaftDiameters'

export const EXAMPLES: readonly Example[] = [SHAFT_DIAMETERS, MOLDING_DEFECTS, RESIN_STRENGTH]

/** When the examples' notes and results were last brought up to date: the date their projects and reports carry. */
export const EXAMPLES_DATE = new Date(Date.UTC(2026, 11, 3, 12))
