import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './app/App'
import { NO_UPDATE, registerServiceWorker } from './app/serviceWorker'
import { loadShell, savedLanguage, showStartFailure } from './app/shell'
import { I18nProvider } from './i18n/I18nProvider'
// Wordmark font, bundled with the app (no request to a font CDN, works offline).
import '@fontsource-variable/sora'
import './styles.css'

const root = document.getElementById('root')
if (!root) throw new Error('Missing #root element in index.html')

// The interface shell (menus, app bar, status bar, shortcuts, updates) is Rust; its WebAssembly
// comes first.
loadShell().then(
  () => {
    // The service worker that keeps StatLab working offline exists only in the production build.
    const updates = import.meta.env.PROD && 'serviceWorker' in navigator ? registerServiceWorker(navigator.serviceWorker) : NO_UPDATE
    createRoot(root).render(
      <StrictMode>
        <I18nProvider>
          <App updates={updates} />
        </I18nProvider>
      </StrictMode>,
    )
  },
  (error: unknown) => {
    console.error(error)
    showStartFailure(root, savedLanguage(), navigator.language)
  },
)
