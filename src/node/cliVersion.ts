// The command line's version: in the package.json of the tarball the site publishes
// (scripts/vite/cli.ts) and in `statlab --version`. Raise it whenever the command line changes:
// npx keeps the copy it first downloaded from an address, so the address of each version carries
// its number, and the commands in the guide, the Learn article and the Claude Code plugin point at
// the current one (cliAddress.test.ts keeps them in step).
export const CLI_VERSION = '2.0.0'

/** This version's package, which `npx -y <address>` runs; the site keeps only the current one. */
export const CLI_TARBALL = `https://statlab.cc/cli/statlab-${CLI_VERSION}.tgz`

/** Always the newest version: `npm install -g` fetches it again each time it is run. */
export const CLI_LATEST = 'https://statlab.cc/cli/statlab.tgz'
