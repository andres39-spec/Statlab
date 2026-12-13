// The page's start: the app is Rust (crates/statlab-web/src/ui/, built by `cargo xtask wasm` into
// src/app/rust/), and this hands it what the build makes in JavaScript: the guide, the Learn
// links, the engine's worker and the service worker's updates.
import guideEn from './app/rust/guide.en.json'
import guideEs from './app/rust/guide.es.json'
import learnLinks from 'virtual:learn-links'
import formulaLinks from 'virtual:learn-formulas'
import learnSummaries from 'virtual:learn-summaries'
import { NO_UPDATE, registerServiceWorker } from './app/serviceWorker'
import { loadShell, savedLanguage, showStartFailure, startApp, type Mounted } from './app/shell'
// Wordmark font, bundled with the app (no request to a font CDN, works offline).
import '@fontsource-variable/sora'
import './styles.css'

const root = document.getElementById('root')
if (!root) throw new Error('Missing #root element in index.html')

/** The app, kept for the page's life: were it collected, the app would leave the page. */
export let app: Mounted | undefined

loadShell().then(
  () => {
    // The service worker that keeps StatLab working offline exists only in the production build.
    const updates = import.meta.env.PROD && 'serviceWorker' in navigator ? registerServiceWorker(navigator.serviceWorker) : NO_UPDATE
    app = startApp(root, {
      updates,
      makeWorker: () => new Worker(new URL('./engine/engine.worker.ts', import.meta.url), { type: 'module', name: 'StatLab engine' }),
      guides: { en: guideEn, es: guideEs },
      learnLinks,
      formulaLinks,
      learnSummaries,
      commit: __APP_COMMIT__,
    })
  },
  (error: unknown) => {
    console.error(error)
    showStartFailure(root, savedLanguage(), navigator.language)
  },
)
