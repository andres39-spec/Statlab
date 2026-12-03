// A .tgz file, as npm installs packages from: a tar archive in the POSIX ustar format, gzipped.
// The site publishes the command line this way (scripts/vite/cli.ts), so `npx` and `npm install`
// take it straight from statlab.cc. Every entry gets the same time, so the same files always make
// the same bytes.
import { gzipSync } from 'node:zlib'

export interface TarFile {
  /** Its path in the archive, at most 99 bytes: npm expects package/... */
  name: string
  data: string | Uint8Array
  executable?: boolean
}

const BLOCK = 512
const encoder = new TextEncoder()

/** A number as the format writes it: octal digits, zero-padded, then a NUL. */
const octal = (value: number, width: number) => `${value.toString(8).padStart(width - 1, '0')}\0`

function header(name: string, size: number, mode: number, mtime: number): Uint8Array {
  const block = new Uint8Array(BLOCK)
  const put = (text: string, at: number) => block.set(encoder.encode(text), at)
  const nameBytes = encoder.encode(name)
  if (nameBytes.length >= 100) throw new Error(`The name ${name} is too long for a tar archive.`)
  block.set(nameBytes, 0)
  put(octal(mode, 8), 100)
  put(octal(0, 8), 108) // owner
  put(octal(0, 8), 116) // group
  put(octal(size, 12), 124)
  put(octal(mtime, 12), 136)
  put('        ', 148) // the checksum counts its own field as spaces
  put('0', 156) // a regular file
  put('ustar\u000000', 257)
  const sum = block.reduce((total, byte) => total + byte, 0)
  put(`${sum.toString(8).padStart(6, '0')}\0 `, 148)
  return block
}

export function tarGz(files: readonly TarFile[], when: Date): Uint8Array {
  const mtime = Math.floor(when.getTime() / 1000)
  const parts: Uint8Array[] = []
  for (const file of files) {
    const data = typeof file.data === 'string' ? encoder.encode(file.data) : file.data
    parts.push(header(file.name, data.length, file.executable ? 0o755 : 0o644, mtime), data)
    const pad = (BLOCK - (data.length % BLOCK)) % BLOCK
    if (pad > 0) parts.push(new Uint8Array(pad))
  }
  parts.push(new Uint8Array(BLOCK * 2)) // the end of the archive
  const archive = new Uint8Array(parts.reduce((length, part) => length + part.length, 0))
  let at = 0
  for (const part of parts) {
    archive.set(part, at)
    at += part.length
  }
  return new Uint8Array(gzipSync(archive, { level: 9 }))
}
