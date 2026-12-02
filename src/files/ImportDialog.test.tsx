import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import type { Regional } from '../data/regional'
import { I18nProvider } from '../i18n/I18nProvider'
import { ImportDialog, type ImportSource } from './ImportDialog'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }

function setup(source: ImportSource, worksheetHasData = false) {
  const user = userEvent.setup()
  const onImport = vi.fn()
  render(
    <I18nProvider>
      <ImportDialog source={source} regional={MX} worksheetHasData={worksheetHasData} onImport={onImport} onCancel={() => {}} />
    </I18nProvider>,
  )
  return { user, onImport, dialog: screen.getByRole('dialog') }
}

const previewNames = (dialog: HTMLElement) =>
  within(dialog)
    .getAllByRole('columnheader')
    .filter((th) => th.classList.contains('preview__name'))
    .map((th) => th.textContent)

describe('ImportDialog', () => {
  it('turns the header row into data when unchecked', async () => {
    const { user, dialog, onImport } = setup({ kind: 'text', name: 'a.csv', text: 'Lot,Size\nA,1\nB,2\n' })
    expect(previewNames(dialog)).toEqual(['Lot', 'Size'])
    await user.click(within(dialog).getByRole('checkbox', { name: 'First row has column names' }))
    expect(previewNames(dialog)).toEqual(['', ''])
    expect(within(dialog).getByText('3 rows × 2 columns')).toBeTruthy()
    await user.click(within(dialog).getByRole('button', { name: 'Import' }))
    expect(onImport.mock.calls[0][1]).toMatchObject({ header: false, decimal: '.', mode: 'replace' })
  })

  it('re-reads the file with another decimal separator', async () => {
    const { user, dialog } = setup({ kind: 'text', name: 'a.csv', text: 'x;y\n1,234;a\n5;b\n' })
    expect(within(dialog).getByRole('cell', { name: '1234' })).toBeTruthy()
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Decimal separator' }), ',')
    expect(within(dialog).getByRole('cell', { name: '1.234' })).toBeTruthy()
  })

  it('offers the sheets of a workbook, and no text options', async () => {
    const { user, dialog } = setup({
      kind: 'workbook',
      name: 'lines.xlsx',
      sheets: [
        { name: 'Line 1', rows: [['Width'], ['4.2']], textColumns: [] },
        { name: 'Line 2', rows: [['Height'], ['7.5']], textColumns: [] },
      ],
    })
    expect(within(dialog).queryByRole('combobox', { name: 'Delimiter' })).toBeNull()
    expect(previewNames(dialog)).toEqual(['Width'])
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Sheet' }), 'Line 2')
    expect(previewNames(dialog)).toEqual(['Height'])
  })

  it('asks where to put the data only when the worksheet already has some', () => {
    const { dialog } = setup({ kind: 'text', name: 'a.csv', text: 'a\n1\n' }, true)
    expect(within(dialog).getByRole('radio', { name: 'Replace the worksheet' })).toHaveProperty('checked', true)
    expect(within(dialog).getByRole('radio', { name: 'Add after the current columns' })).toBeTruthy()
  })

  it('has nothing to import from a blank file', () => {
    const { dialog } = setup({ kind: 'text', name: 'blank.csv', text: '\n\n' })
    expect(within(dialog).getByText('This file has no data to import.')).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: 'Import' })).toHaveProperty('disabled', true)
  })
})
