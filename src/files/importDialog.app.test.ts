import { screen, within } from '@testing-library/dom'
import userEvent from '@testing-library/user-event'
import writeExcelFile from 'write-excel-file/universal'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { renderApp } from '../test/renderApp'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }

afterEach(() => {
  vi.restoreAllMocks()
})

/** The next file input the app opens returns this file (jsdom has no file picker). */
function chooseFile(file: File) {
  vi.spyOn(HTMLInputElement.prototype, 'click').mockImplementation(function (this: HTMLInputElement) {
    if (this.type !== 'file') return
    Object.defineProperty(this, 'files', { value: [file], configurable: true })
    this.dispatchEvent(new Event('change'))
  })
}

/** Opens File › Import data on this file and gives back its dialog. */
async function setup(file: File, worksheet?: Worksheet) {
  const user = userEvent.setup()
  renderApp({ regional: MX, worksheet })
  chooseFile(file)
  for (const name of ['File', 'Import data…']) await user.click(screen.getByRole('menuitem', { name }))
  const dialog = await screen.findByRole('dialog', { name: `Import data: ${file.name}` })
  return { user, dialog }
}

const csv = (name: string, text: string) => new File([text], name, { type: 'text/csv' })

const previewNames = (dialog: HTMLElement) =>
  within(dialog)
    .getAllByRole('columnheader')
    .filter((th) => th.classList.contains('preview__name'))
    .map((th) => th.textContent)

const cell = (row: number, col: number) =>
  screen.getByRole('grid', { name: 'Worksheet' }).querySelector(`[data-row="${row}"][data-col="${col}"]`)?.textContent

describe('the Import data dialog', () => {
  it('turns the header row into data when unchecked', async () => {
    const { user, dialog } = await setup(csv('a.csv', 'Lot,Size\nA,1\nB,2\n'))
    expect(previewNames(dialog)).toEqual(['Lot', 'Size'])
    await user.click(within(dialog).getByRole('checkbox', { name: 'First row has column names' }))
    expect(await within(dialog).findByText('3 rows × 2 columns')).toBeTruthy()
    expect(previewNames(dialog)).toEqual(['', ''])
    await user.click(within(dialog).getByRole('button', { name: 'Import' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect([cell(-1, 0), cell(0, 0), cell(0, 1), cell(2, 1)]).toEqual(['', 'Lot', 'Size', '2'])
  })

  it('re-reads the file with another decimal separator', async () => {
    const { user, dialog } = await setup(csv('a.csv', 'x;y\n1,234;a\n5;b\n'))
    expect(within(dialog).getByRole('cell', { name: '1234' })).toBeTruthy()
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Decimal separator' }), ',')
    expect(await within(dialog).findByRole('cell', { name: '1.234' })).toBeTruthy()
  })

  it('offers the sheets of a workbook, and no text options', async () => {
    const blob = await writeExcelFile([
      { sheet: 'Line 1', data: [[{ value: 'Width', type: String }], [{ value: 4.2, type: Number }]] },
      { sheet: 'Line 2', data: [[{ value: 'Height', type: String }], [{ value: 7.5, type: Number }]] },
    ]).toBlob()
    const { user, dialog } = await setup(new File([blob], 'lines.xlsx'))
    expect(within(dialog).queryByRole('combobox', { name: 'Delimiter' })).toBeNull()
    expect(previewNames(dialog)).toEqual(['Width'])
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Sheet' }), 'Line 2')
    await vi.waitFor(() => expect(previewNames(dialog)).toEqual(['Height']))
  })

  it('asks where to put the data only when the worksheet already has some', async () => {
    const { dialog } = await setup(csv('a.csv', 'a\n1\n'), { columns: [{ name: 'Old', type: 'numeric', values: [1] }] })
    expect(within(dialog).getByRole('radio', { name: 'Replace the worksheet' })).toHaveProperty('checked', true)
    expect(within(dialog).getByRole('radio', { name: 'Add after the current columns' })).toBeTruthy()
  })

  it('has nothing to import from a blank file', async () => {
    const { dialog } = await setup(csv('blank.csv', '\n\n'))
    expect(within(dialog).getByText('This file has no data to import.')).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Import' })).toHaveProperty('disabled', true)
    expect(within(dialog).queryByRole('radio', { name: 'Replace the worksheet' })).toBeNull()
  })
})
