/** Root files the app uses on every visit: its icons and web app manifest. */
const ROOT_FILES = /^(favicon\.(ico|svg)|apple-touch-icon\.png|icon-[\w-]+\.png|manifest\.webmanifest)$/

/**
 * The files the service worker caches when it installs, as site paths, from the built files
 * (paths relative to the output folder). That is the app's page, as "/", everything under
 * assets/ (scripts, styles, fonts, all with a content hash in their names) and the icons.
 *
 * The Python engine is cached separately when first used, being 16 MB; the articles, the
 * share image and the server's own files are not part of the app.
 */
export function precachePaths(files: readonly string[]): string[] {
  const paths = files
    .map((file) => file.replaceAll('\\', '/'))
    .flatMap((file) => {
      if (file === 'index.html') return ['/']
      if (file.startsWith('assets/') || ROOT_FILES.test(file)) return [`/${file}`]
      return []
    })
  return [...new Set(paths)].sort()
}

/** The built file behind a precached path. */
export const fileForPath = (path: string) => (path === '/' ? 'index.html' : path.slice(1))
