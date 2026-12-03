import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { App } from '../app/App'
import { projectToJson } from '../files/project'
import { I18nProvider } from '../i18n/I18nProvider'
import { DEFAULT_REPORT } from '../report/settings'

function setup() {
  const user = userEvent.setup()
  render(
    <I18nProvider>
      <App />
    </I18nProvider>,
  )
  return { user }
}

async function openExamples(user: ReturnType<typeof userEvent.setup>) {
  await user.click(screen.getByRole('menuitem', { name: 'Help' }))
  await user.click(screen.getByRole('menuitem', { name: 'Examples…' }))
  return screen.findByRole('dialog', { name: 'Examples' })
}

const project = projectToJson(
  {
    worksheet: { columns: [{ name: 'Diameter', type: 'numeric', values: [25.002, 24.998, 25.011] }] },
    info: { title: 'Shaft diameters on a CNC lathe', description: '' },
    output: [{ id: 'e-1', createdAt: '2026-12-03T12:00:00.000Z', author: 'StatLab', kind: 'note', text: 'A CNC lathe turns the bearing seat.' }],
    report: DEFAULT_REPORT,
  },
  { now: new Date('2026-12-03T12:00:00Z'), savedBy: 'StatLab', app: 'test' },
)

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('Help › Examples', () => {
  it('lists the finished projects with their reports', async () => {
    const { user } = setup()
    const dialog = await openExamples(user)
    const items = within(dialog).getAllByRole('listitem')
    expect(items.map((item) => within(item).getByRole('heading', { level: 3 }).textContent)).toEqual([
      'Shaft diameters on a CNC lathe',
      'Defects in an injection-molding cell',
      'Choosing a resin supplier in the lab',
    ])
    const first = within(items[0])
    expect(first.getByRole('link', { name: 'Report (PDF)' }).getAttribute('href')).toBe('/examples/en/shaft-diameters.pdf')
    expect(first.getByRole('link', { name: 'Report (PDF)' }).getAttribute('download')).toBe('shaft-diameters.pdf')
    expect(first.getByRole('link', { name: 'Report (web page)' }).getAttribute('href')).toBe('/examples/en/shaft-diameters.html')
    expect(first.getByText(/^The \d+ tools it uses$/)).toBeTruthy()
    expect(items[0].textContent).toContain('Capability summary (normal)')
  })

  it('opens an example as a project', async () => {
    const fetch = vi.fn(async () => new Response(project, { status: 200 }))
    vi.stubGlobal('fetch', fetch)
    const { user } = setup()
    const dialog = await openExamples(user)
    await user.click(within(within(dialog).getAllByRole('listitem')[0]).getByRole('button', { name: 'Open in StatLab' }))

    expect(fetch).toHaveBeenCalledWith('/examples/en/shaft-diameters.statlab')
    expect(screen.queryByRole('dialog', { name: 'Examples' })).toBeNull()
    const log = screen.getByRole('log', { name: 'Output' })
    expect(await within(log).findByText('A CNC lathe turns the bearing seat.')).toBeTruthy()
    expect(log.textContent).toContain('shaft-diameters.statlab')
  })

  it('says so when an example can’t be downloaded', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => new Response('', { status: 404 })))
    const { user } = setup()
    const dialog = await openExamples(user)
    await user.click(within(within(dialog).getAllByRole('listitem')[2]).getByRole('button', { name: 'Open in StatLab' }))
    expect((await within(dialog).findByRole('alert')).textContent).toContain('couldn’t download this example (HTTP 404)')
    expect(within(dialog).getAllByRole('button', { name: 'Open in StatLab' }).every((button) => !button.hasAttribute('disabled'))).toBe(true)
  })

  it('offers the Spanish files in Spanish', async () => {
    localStorage.setItem('statlab.lang', 'es')
    const { user } = setup()
    await user.click(screen.getByRole('menuitem', { name: 'Ayuda' }))
    await user.click(screen.getByRole('menuitem', { name: 'Ejemplos…' }))
    const dialog = await screen.findByRole('dialog', { name: 'Ejemplos' })
    expect(within(dialog).getAllByRole('link', { name: 'Reporte (PDF)' }).map((link) => link.getAttribute('href'))).toEqual([
      '/examples/es/diametros-de-ejes.pdf',
      '/examples/es/defectos-de-moldeo.pdf',
      '/examples/es/resistencia-de-resina.pdf',
    ])
  })
})
