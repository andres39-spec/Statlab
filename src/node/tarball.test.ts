// @vitest-environment node
import { gunzipSync } from 'node:zlib'
import { describe, expect, it } from 'vitest'
import { tarGz } from './tarball'

interface Entry {
  name: string
  mode: number
  size: number
  mtime: number
  type: string
  magic: string
  data: string
}

/** A tar archive read back by the format's rules, checking every header's checksum. */
function untar(archive: Uint8Array): { entries: Entry[]; trailer: number } {
  const text = (from: number, length: number) => new TextDecoder().decode(archive.subarray(from, from + length)).replace(/\0.*$/s, '')
  const octal = (from: number, length: number) => parseInt(text(from, length).trim(), 8)
  const entries: Entry[] = []
  let at = 0
  while (archive.subarray(at, at + 512).some((byte) => byte !== 0)) {
    const header = archive.slice(at, at + 512)
    const stored = octal(at + 148, 8)
    header.fill(0x20, 148, 156)
    expect(header.reduce((sum, byte) => sum + byte, 0)).toBe(stored)
    const size = octal(at + 124, 12)
    entries.push({
      name: text(at, 100),
      mode: octal(at + 100, 8),
      size,
      mtime: octal(at + 136, 12),
      type: text(at + 156, 1),
      magic: new TextDecoder().decode(archive.subarray(at + 257, at + 265)),
      data: new TextDecoder().decode(archive.subarray(at + 512, at + 512 + size)),
    })
    at += 512 + Math.ceil(size / 512) * 512
  }
  return { entries, trailer: archive.length - at }
}

const when = new Date(Date.UTC(1985, 9, 26, 8, 15))

describe('tarGz', () => {
  it('writes a gzipped ustar archive that tar and npm can read', () => {
    const archive = tarGz(
      [
        { name: 'package/package.json', data: '{"name":"statlab"}' },
        { name: 'package/statlab.mjs', data: new TextEncoder().encode('#!/usr/bin/env node\n'.repeat(40)), executable: true },
        { name: 'package/README.md', data: 'Año: “ñ”' },
      ],
      when,
    )
    expect([archive[0], archive[1]]).toEqual([0x1f, 0x8b])
    const { entries, trailer } = untar(gunzipSync(archive))
    expect(trailer).toBeGreaterThanOrEqual(1024)
    expect(entries.map(({ name, mode, size, type, magic }) => ({ name, mode, size, type, magic }))).toEqual([
      { name: 'package/package.json', mode: 0o644, size: 18, type: '0', magic: 'ustar\u000000' },
      { name: 'package/statlab.mjs', mode: 0o755, size: 800, type: '0', magic: 'ustar\u000000' },
      { name: 'package/README.md', mode: 0o644, size: new TextEncoder().encode('Año: “ñ”').length, type: '0', magic: 'ustar\u000000' },
    ])
    expect(entries.every((entry) => entry.mtime === when.getTime() / 1000)).toBe(true)
    expect(entries[2].data).toBe('Año: “ñ”')
  })

  it('makes the same bytes from the same files', () => {
    const files = [{ name: 'package/a.txt', data: 'a' }]
    expect(tarGz(files, when)).toEqual(tarGz(files, when))
  })

  it('refuses names the plain format can’t hold', () => {
    expect(() => tarGz([{ name: `package/${'x'.repeat(100)}`, data: '' }], when)).toThrow(/too long/)
  })
})
