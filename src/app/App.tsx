import { useCallback, useId, useRef, useState } from 'react'
import { useI18n } from '../i18n/context'
import { isLang, LANG_NAMES, LANGS } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { MenuBar } from './MenuBar'
import { MENUS, type MenuLeaf, type MenuNode } from './menus'
import { OutputPane, type OutputEntry } from './OutputPane'
import { WorksheetPane } from '../worksheet/WorksheetPane'

export function App() {
  const { t, lang, setLang } = useI18n()
  const langId = useId()
  const [entries, setEntries] = useState<OutputEntry[]>([])
  const nextId = useRef(1)

  const handleSelect = useCallback((leaf: MenuLeaf, trail: readonly MenuNode[]) => {
    const id = nextId.current++
    setEntries((previous) => [...previous, { id, leaf, trail }])
  }, [])

  const clearOutput = useCallback(() => setEntries([]), [])

  return (
    <div className="app">
      <header className="appbar">
        <h1 className="brand">
          <img className="brand__logo" src="/favicon.svg" alt="" width="24" height="24" />
          <span className="brand__name">{t(ui.appName)}</span>
          <span className="brand__edition">{t(ui.appEdition)}</span>
        </h1>
        <MenuBar menus={MENUS} label={t(ui.mainMenu)} onSelect={handleSelect} />
        <div className="appbar__tools">
          <label htmlFor={langId} className="sr-only">
            {t(ui.language)}
          </label>
          <select
            id={langId}
            className="lang-select"
            value={lang}
            onChange={(event) => {
              if (isLang(event.target.value)) setLang(event.target.value)
            }}
          >
            {LANGS.map((code) => (
              <option key={code} value={code} lang={code}>
                {LANG_NAMES[code]}
              </option>
            ))}
          </select>
        </div>
      </header>

      <main className="workspace">
        <OutputPane entries={entries} onClear={clearOutput} />
        <WorksheetPane />
      </main>

      <footer className="statusbar">
        <span>{t(ui.dataStaysLocal)}</span>
        <span className="statusbar__build">{t(ui.build, { commit: __APP_COMMIT__ })}</span>
      </footer>
    </div>
  )
}
