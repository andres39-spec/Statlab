import type { Regional } from '../data/regional'
import { clearRange, pasteBlock, renameColumn, writeBlock, type EditResult, type Range, type Worksheet } from '../data/worksheet'

/**
 * An edit the Rust grid (crates/statlab-web/src/ui/grid.rs) asks for. Until R10 brings the
 * worksheet's state into Rust, the page carries it out with v1's own operations, so undo, autosave
 * and everything that reads the worksheet stay as they were.
 */
export type GridEdit =
  | { kind: 'write'; row: number; col: number; value: string }
  | { kind: 'rename'; col: number; name: string }
  | { kind: 'clear'; range: Range }
  | {
      kind: 'paste'
      top: number
      left: number
      block: string[][]
      formats: Regional
      fill: { rows: number; cols: number }
    }

/** v1's edit for a request from the grid: what v1's WorksheetGrid passed to `onEdit`. */
export function applyGridEdit(worksheet: Worksheet, edit: GridEdit, regional: Regional): EditResult {
  switch (edit.kind) {
    case 'write':
      return writeBlock(worksheet, edit.row, edit.col, [[edit.value]], regional)
    case 'rename':
      return renameColumn(worksheet, edit.col, edit.name)
    case 'clear':
      return { worksheet: clearRange(worksheet, edit.range), conversions: [] }
    case 'paste':
      return pasteBlock(worksheet, edit.top, edit.left, edit.block, edit.formats, edit.fill)
  }
}
