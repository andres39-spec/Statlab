// Modules that Vite plugins make up at build time.

declare module 'virtual:learn-links' {
  /** For each menu tool id, the Learn article about it in each language (scripts/vite/learn.ts). */
  const links: Record<string, { en?: { path: string; title: string }; es?: { path: string; title: string } }>
  export default links
}
