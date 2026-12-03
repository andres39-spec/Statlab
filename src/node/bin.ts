#!/usr/bin/env node
// The `statlab` command, as the site publishes it (scripts/vite/cli.ts bundles this file with the
// app's code into the tarball at statlab.cc/cli/statlab.tgz). See src/node/cli.ts.
import { spawnSync } from 'node:child_process'
import { runCli } from './cli'
import { systemIo } from './cliIo'

// Node's fetch ignores HTTPS_PROXY unless NODE_USE_ENV_PROXY is set (Node 22.21 and later), and the
// first run downloads Python's packages. Run again with it set, so a proxy works as for npm.
if ((process.env.HTTPS_PROXY || process.env.https_proxy) && !process.env.NODE_USE_ENV_PROXY) {
  const again = spawnSync(process.execPath, [...process.execArgv, '--disable-warning=UNDICI-EHPA', ...process.argv.slice(1)], {
    stdio: 'inherit',
    env: { ...process.env, NODE_USE_ENV_PROXY: '1' },
  })
  process.exit(again.status ?? 1)
}

// Exit as soon as the work is done: Python's runtime would otherwise keep Node waiting.
process.exit(await runCli(process.argv.slice(2), systemIo()))
