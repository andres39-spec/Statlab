// Modules that Vite plugins make up at build time.

declare module 'virtual:learn-links' {
  /** For each menu tool id, the Learn article about it in each language (scripts/vite/learn.ts). */
  const links: Record<string, { en?: { path: string; title: string }; es?: { path: string; title: string } }>
  export default links
}

declare module 'virtual:learn-formulas' {
  /** For each menu tool with formulas of its own, the address of their section on the Learn formulas page in each language (src/site/formulaSections.ts). */
  const links: Record<string, { en?: string; es?: string }>
  export default links
}

declare module 'virtual:learn-summaries' {
  /** For each menu tool, the Learn article about it in each language with its description, for the file for AI assistants (scripts/vite/learn.ts). */
  const summaries: Record<string, { en?: { path: string; title: string; description: string }; es?: { path: string; title: string; description: string } }>
  export default summaries
}
