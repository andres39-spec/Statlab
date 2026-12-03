// The command line's real surroundings: the files on disk, the terminal, the system's locale, and
// Python with its packages downloaded into the cache folder the first time they are needed.
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { dirname } from 'node:path'
import { createInterface } from 'node:readline'
import type { CliIo } from './cli'
import { downloadPackages, missingPackages, startEngine } from './engine'

export function systemIo(): CliIo {
  return {
    cwd: process.cwd(),
    env: process.env,
    locale: Intl.DateTimeFormat().resolvedOptions().locale,
    build: __APP_COMMIT__,
    now: () => new Date(),
    readFile: async (path) => new Uint8Array(await readFile(path)),
    writeFile: async (path, data) => {
      await mkdir(dirname(path), { recursive: true })
      await writeFile(path, data)
    },
    out: (line) => process.stdout.write(`${line}\n`),
    err: (line) => process.stderr.write(`${line}\n`),
    input: () => createInterface({ input: process.stdin, crlfDelay: Infinity }),
    python: {
      missing: missingPackages,
      download: (dir, entries, onFile) => downloadPackages(dir, entries, { onFile }),
      start: startEngine,
    },
  }
}
