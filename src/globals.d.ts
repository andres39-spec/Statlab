declare global {
  /** Short commit hash of this build, or "dev" outside Cloudflare Pages. Set in vite.config.ts. */
  const __APP_COMMIT__: string
}

export {}
