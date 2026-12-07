// @vitest-environment node
//
// The differential check for Excel workbooks in Rust (crates/statlab-data, R5). Writing: v1's
// worksheetToXlsx (write-excel-file) and the Rust's, on seeded random worksheets, must give the
// same files with the same XML, byte for byte, once unzipped. Reading: v1's readWorkbook
// (read-excel-file) and the Rust's, on those workbooks and on seeded random ones built XML first
// (shared and inline strings, rich text, styles with date and other formats, every cell type,
// rows and cells out of place, entities, namespaces, comments and CDATA), must give the same
// sheets, or both refuse the file. Left out, as the Rust's notes say: ISO dates in forms V8 guesses
// at, and times without an offset (local time in v1).
import { strFromU8, strToU8, unzipSync, zipSync, type Zippable } from 'fflate'
import { describe, expect, it } from 'vitest'
import { anyNumber, anyTimestamp, int, pick, randomWorksheet, typedText } from '../data/differentialInputs'
import { createRandom, type Random } from '../data/random'
import type { Worksheet } from '../data/worksheet'
import { differences } from '../node/rustData'
import { rustReadWorkbook, rustWorksheetToXlsx } from '../node/rustExcel'
import { readWorkbook, worksheetToXlsx } from './xlsx'

const SEED = Number(process.env.SEED ?? 20261207)

const unzipped = (bytes: Uint8Array) => Object.entries(unzipSync(bytes)).map(([name, data]) => [name, strFromU8(data)])

/** v1's worksheets, with text XML cannot hold and dates past JavaScript's among them. */
function worksheet(random: Random): Worksheet {
  const sheet = randomWorksheet(random)
  for (const column of sheet.columns) {
    column.values = column.values.map((value) => {
      const kind = random.next()
      if (kind < 0.1) return pick(random, [' lead', 'trail\t', 'a\u0001b', '\u007f\u0085x', 'ok�', 'x﷐', 'y\u{10FFFF}z', 'w\u{10FFFE}\n', '&<>"\'', ' nb', '', 'Ab😀'])
      if (kind < 0.15) return column.type === 'date' ? anyTimestamp(random) : anyNumber(random)
      return value
    })
  }
  return sheet
}

const esc = (text: string) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;')

/** Text inside an element: escaped, or with entities, escapes and markup read-excel-file meets. */
function xmlText(random: Random): string {
  const text = esc(random.next() < 0.7 ? typedText(random) : pick(random, ['', ' ', 'Línea', 'Ab😀', 'tab\there', 'two\nlines']))
  const kind = random.next()
  if (kind < 0.75) return text
  return text + pick(random, ['&#65;', '&#x42;', '&#X43;', '&AMP;', '&Amp;', '&nbsp;', '&#128512;', '&#55357;&#56832;', '_x000D_', '_x0041__x0042_', '_xZZZZ_', '<!-- c -->after', '<![CDATA[gone]]>', '&#;', '&#12a;'])
}

const DATE_TEMPLATES = ['yyyy-mm-dd', 'd/m/yy', '[$-409]mmmm d, yyyy;@', 'h:mm AM/PM', '[h]:mm:ss.000', 'mm:ss.0', 'dd"th" mmm', 'yyyy\\-mm\\-dd', 'DD.MM.YYYY HH:MM', '[Red]d-mmm', 'e"年"m"月"d"日"', 'ss.00;@', 'yy;"neg";d']
const OTHER_TEMPLATES = ['0.00', 'General', '#,##0;[Red]-#,##0', '0%', '"Date"', '@', '[Blue]0', '0.0E+00', '#\\ ?/?', '[h', 'mm"', ';@', '']

function template(random: Random): string {
  if (random.next() < 0.7) return pick(random, random.next() < 0.5 ? DATE_TEMPLATES : OTHER_TEMPLATES)
  const parts = 'ymdhsaepm0#?%.,:/-;"[]\\ @E+'
  return Array.from({ length: int(random, 1, 10) }, () => parts[int(random, 0, parts.length - 1)]).join('')
}

const NUMBERS = ['1.5', '1e3', ' 2 ', '-0', '0x1F', '0b11', 'Infinity', '-Infinity', 'abc', '1_000', '', '45293', '45293.5', '1e400', '.5', '7.', '1.0', '-3']
/** Whether this workbook keeps to cells v1 reads, so that most workbooks read and their cells are compared. */
let clean = false

const SAFE_ISO_DATES = ['2024-01-02', '2024', '2024-06', '2024-01-01T10:00Z', '2024-01-01T10:00:00.123456Z', '2024-01-01T10:00+05:30', '+002024-01-01']
const ISO_DATES = ['2024-01-02', '2024-02-30', '2024', '2024-06', '2024-01-01T10:00Z', '2024-01-01T10:00:00.123456Z', '2024-01-01T10:00+05:30', '2024-01-01T10:00-0130', '+002024-01-01', '2024-13-01', '2024-01-01T24:00Z', '2024-01-01T24:00:01Z', '2024-01-01T10', 'abc', '20240102', '-271821-04-20', '+275760-09-13T00:00:00.001Z']

/** A cell's value for its type, now and then not what the type needs. */
function cellValue(random: Random, type: string, strings: number): string | undefined {
  if (random.next() < 0.06) return undefined
  if (random.next() < 0.04) return ''
  switch (type) {
    case 's':
      if (clean) return String(int(random, 0, strings - 1))
      return pick(random, [String(int(random, 0, strings - 1)), String(int(random, 0, strings - 1)), String(strings), '-1', '1.5', 'x', ' 0 ', '0x0'])
    case 'b':
      if (clean) return pick(random, ['1', '0'])
      return pick(random, ['1', '0', '1', '0', 'true', '2'])
    case 'e':
      return pick(random, ['#N/A', '#DIV/0!', '#VALUE!'])
    case 'd':
      return pick(random, clean ? SAFE_ISO_DATES : ISO_DATES)
    case 'str':
      return xmlText(random)
    default: {
      const value = random.next() < 0.6 ? String(anyNumber(random)) : pick(random, NUMBERS)
      return clean && Number.isNaN(Number(value)) ? '1' : value
    }
  }
}

interface Shape {
  prefix: string
  bom: boolean
}

function sheetXml(random: Random, strings: number, styles: number, { prefix }: Shape): string {
  const p = prefix
  let xml = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<${p}worksheet xmlns${p ? ':' + p.slice(0, -1) : ''}="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">`
  if (random.next() < 0.5) xml += `<${p}dimension ref="${pick(random, ['A1', 'A1:C5', 'B2:D9', 'A1:XFD1048576'])}"/>`
  xml += `<${p}sheetData>`
  let rowNumber = 0
  const rows = int(random, 0, 8)
  for (let r = 0; r < rows; r++) {
    rowNumber += clean || random.next() < 0.97 ? int(random, 1, 3) : int(random, -1, 0)
    const numbered = random.next() < 0.85
    xml += numbered ? `<${p}row r="${rowNumber}" spans="1:5">` : `<${p}row>`
    let column = 0
    const cells = int(random, 0, 6)
    for (let c = 0; c < cells; c++) {
      column += clean || random.next() < 0.97 ? int(random, 1, 3) : 0
      const letters = column <= 26 ? String.fromCharCode(64 + column) : 'A' + String.fromCharCode(64 + column - 26)
      const row = clean || random.next() < 0.97 ? rowNumber : rowNumber + 1
      const type = pick(random, ['', '', 'n', 's', 's', 'str', 'inlineStr', 'b', 'e', 'd', clean ? 'n' : 'x'])
      const style = random.next() < 0.5 ? ` s="${clean || random.next() < 0.95 ? int(random, 0, styles - 1) : pick(random, [styles, -1, 'x'])}"` : ''
      const t = type ? ` t="${type}"` : ''
      if (type === 'inlineStr') {
        const rich = random.next() < 0.4
        const inner = rich ? `<${p}r><${p}rPr><${p}b/></${p}rPr><${p}t>${xmlText(random)}</${p}t></${p}r><${p}r><${p}t xml:space="preserve">${xmlText(random)}</${p}t></${p}r>` : `<${p}t>${xmlText(random)}</${p}t>`
        const phonetic = random.next() < 0.2 ? `<${p}rPh sb="0" eb="1"><${p}t>カナ</${p}t></${p}rPh>` : ''
        xml += random.next() < 0.1 ? `<${p}c r="${letters}${row}"${t}/>` : `<${p}c r="${letters}${row}"${t}${style}><${p}is>${inner}${phonetic}</${p}is></${p}c>`
        continue
      }
      const value = cellValue(random, type, strings)
      const formula = random.next() < 0.1 ? `<${p}f>SUM(A1:A2)</${p}f>` : ''
      if (value === undefined) xml += random.next() < 0.5 ? `<${p}c r="${letters}${row}"${t}${style}/>` : `<${p}c r="${letters}${row}"${t}${style}>${formula}</${p}c>`
      else xml += `<${p}c r="${letters}${row}"${t}${style}>${formula}<${p}v>${type === 'str' ? value : esc(value)}</${p}v></${p}c>`
    }
    xml += `</${p}row>`
  }
  xml += `</${p}sheetData>`
  if (random.next() < 0.3) xml += `<${p}mergeCells count="1"><${p}mergeCell ref="A1:B1"/></${p}mergeCells>`
  return xml + `</${p}worksheet>`
}

const MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
const REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'

/** A random workbook, built from its XML. */
function workbook(random: Random): Uint8Array {
  const shape: Shape = { prefix: random.next() < 0.15 ? 'x:' : '', bom: random.next() < 0.1 }
  clean = random.next() < 0.7
  const p = shape.prefix
  const files: Record<string, string> = {}
  const strings = int(random, 1, 8)
  files['xl/sharedStrings.xml'] =
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><sst xmlns="${MAIN}" count="${strings}">` +
    Array.from({ length: strings }, () => {
      const kind = random.next()
      if (kind < 0.6) return `<si><t>${xmlText(random)}</t></si>`
      if (kind < 0.9) return `<si><r><rPr><b/></rPr><t>${xmlText(random)}</t></r><r><t xml:space="preserve">${xmlText(random)}</t></r>${random.next() < 0.3 ? '<rPh sb="0" eb="1"><t>ふりがな</t></rPh>' : ''}</si>`
      return `<si><t>${xmlText(random)}</t><t>${xmlText(random)}</t></si>`
    }).join('') +
    '</sst>'
  const formats = Array.from({ length: int(random, 0, 4) }, (_, i) => [164 + i, template(random)] as const)
  const formatId = () => (random.next() < 0.5 && formats.length ? pick(random, formats)[0] : pick(random, [0, 1, 2, 9, 14, 15, 22, 27, 45, 47, 49, 58, 59, 71, 81, 82]))
  const bases = int(random, 1, 3)
  const styles = int(random, 1, 6)
  files['xl/styles.xml'] =
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="${MAIN}">` +
    (formats.length ? `<numFmts count="${formats.length}">${formats.map(([id, code]) => `<numFmt numFmtId="${id}" formatCode="${esc(code)}"/>`).join('')}</numFmts>` : '') +
    `<cellStyleXfs count="${bases}">${Array.from({ length: bases }, () => `<xf numFmtId="${formatId()}" fontId="0"/>`).join('')}</cellStyleXfs>` +
    `<cellXfs count="${styles}">${Array.from({ length: styles }, () => {
      const id = random.next() < 0.8 ? ` numFmtId="${formatId()}"` : ''
      const xf = random.next() < 0.5 ? ` xfId="${int(random, 0, bases)}"` : ''
      return `<xf${id} fontId="0"${xf} applyNumberFormat="1"/>`
    }).join('')}</cellXfs></styleSheet>`
  const sheets = int(random, 1, 3)
  const names = Array.from({ length: sheets }, (_, i) => pick(random, [`Sheet${i + 1}`, `Data ${i}`, `Hoja_x0031_${i}`, `A&amp;B${i}`, `${i}`]))
  files['xl/workbook.xml'] =
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><${p}workbook xmlns${p ? ':x' : ''}="${MAIN}" xmlns:r="${REL}">` +
    (random.next() < 0.7 ? `<${p}workbookPr${random.next() < 0.3 ? ' date1904="1"' : random.next() < 0.5 ? ' date1904="false"' : ''}/>` : '') +
    `<${p}sheets>${names.map((name, i) => `<${p}sheet name="${name}" sheetId="${i + 1}" r:id="rId${i + 1}"/>`).join('')}</${p}sheets></${p}workbook>`
  const missing = random.next() < 0.03
  files['xl/_rels/workbook.xml.rels'] =
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">` +
    names.map((_, i) => `<Relationship Id="rId${i + 1}" Type="${REL}/worksheet" Target="${i === 1 ? '/xl/' : ''}worksheets/sheet${i + 1}.xml"/>`).join('') +
    `<Relationship Id="rId9" Type="${REL}/styles" Target="styles.xml"/><Relationship Id="rId8" Type="${REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>`
  for (let i = 0; i < sheets; i++) {
    if (missing && i === sheets - 1) continue
    // The second sheet's target is absolute, "/xl/worksheets/…", which is the same path.
    files[`xl/worksheets/sheet${i + 1}.xml`] = sheetXml(random, strings, styles, shape)
  }
  if (random.next() < 0.05) delete files['xl/styles.xml']
  if (random.next() < 0.05) delete files['xl/sharedStrings.xml']
  files['[Content_Types].xml'] = '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>'
  const zippable: Zippable = {}
  for (const [name, text] of Object.entries(files)) zippable[name] = strToU8((shape.bom ? '﻿' : '') + text)
  return zipSync(zippable, { level: random.next() < 0.2 ? 0 : 6 })
}

/** Both read the bytes alike: the same sheets, or both refuse them. */
async function sameReading(bytes: Uint8Array, label: string) {
  let typescript: unknown
  let rust: unknown
  try {
    typescript = await readWorkbook(bytes.slice().buffer)
  } catch (error) {
    typescript = { error: (error as Error).message }
  }
  try {
    rust = rustReadWorkbook(bytes)
  } catch (error) {
    rust = { error: (error as Error).message }
  }
  if (typescript && typeof typescript === 'object' && 'error' in typescript) {
    expect(rust, label).toHaveProperty('error')
    // read-excel-file's own messages must be the same. Where a limit of the JavaScript engine stops
    // either side, both need only refuse: v1's TypeErrors; running out of memory for an entry that
    // declares gigabytes (fflate allocates its declared size up front, which Node may manage and a
    // tab or the Rust's 4 GB of WebAssembly memory may not); and V8's longest string, about 2^29
    // characters, which Rust's strings do not have, so the Rust reads on to a later refusal.
    const message = (typescript as { error: string }).error
    const engine = (text: string) => /^(Cannot read|Array buffer allocation failed|Cannot create a string longer than)/.test(text)
    if (!engine(message) && !engine((rust as { error: string }).error)) expect((rust as { error: string }).error, label).toBe(message)
    return 'refused'
  }
  // A lone surrogate (from a broken pair of character references) is U+FFFD in Rust's strings.
  const wellFormed = JSON.parse(JSON.stringify(typescript, (_, value: unknown) => (typeof value === 'string' ? value.replace(/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/g, '\uFFFD') : value)))
  expect(differences(wellFormed, rust), label).toEqual([])
  return 'read'
}

describe('Excel workbooks in Rust and in v1', () => {
  it('write the same files, with the same XML', async () => {
    const random = createRandom(SEED)
    const sheets = [{ columns: [] }, ...Array.from({ length: 1500 }, () => worksheet(random))] as Worksheet[]
    for (const [i, sheet] of sheets.entries()) {
      const typescript = new Uint8Array(await (await worksheetToXlsx(sheet)).arrayBuffer())
      const rust = rustWorksheetToXlsx(sheet)
      expect(unzipped(rust), `worksheet ${i}: ${JSON.stringify(sheet)}`).toEqual(unzipped(typescript))
      // And each reads the other's.
      await sameReading(rust, `Rust's workbook ${i}`)
      await sameReading(typescript, `v1's workbook ${i}`)
    }
  }, 120_000)

  it('read random workbooks alike', async () => {
    const random = createRandom(SEED + 1)
    const outcomes = { read: 0, refused: 0 }
    for (let i = 0; i < 4000; i++) {
      const bytes = workbook(random)
      outcomes[await sameReading(bytes, `workbook ${i}`)]++
    }
    // Most must read, so the cells are compared, not just the refusals.
    expect(outcomes.read).toBeGreaterThan(1000)
  }, 240_000)

  it('refuse what is not a workbook alike', async () => {
    const random = createRandom(SEED + 2)
    const cases = [new Uint8Array(), strToU8('a,b\n1,2'), new Uint8Array([0xd0, 0xcf, 0x11, 0xe0, 1]), new Uint8Array([0xd0, 0xcf]), strToU8('P'), strToU8('PK'), strToU8('PK\x03\x04junk')]
    const good = workbook(random)
    for (let i = 0; i < 500; i++) {
      // A good workbook, cut short or with a byte changed.
      const bytes = good.slice(0, random.next() < 0.5 ? int(random, 0, good.length) : good.length)
      if (bytes.length && random.next() < 0.5) bytes[int(random, 0, bytes.length - 1)] ^= 1 << int(random, 0, 7)
      cases.push(bytes)
    }
    for (let i = 0; i < 300; i++) {
      // The gate review's damage: several bytes changed, or a run of them overwritten.
      const bytes = good.slice()
      if (random.next() < 0.5) {
        for (let k = int(random, 2, 8); k > 0; k--) bytes[int(random, 0, bytes.length - 1)] = int(random, 0, 255)
      } else {
        const at = int(random, 0, bytes.length - 1)
        bytes.fill(int(random, 0, 255), at, Math.min(bytes.length, at + int(random, 2, 64)))
      }
      cases.push(bytes)
    }
    for (const count of [1, 1000, 100_000]) cases.push(zip64Directory(count))
    for (const [i, bytes] of cases.entries()) await sameReading(bytes, `case ${i}`)
  }, 120_000)
})

/**
 * 102 bytes the gate review found: a ZIP64 end of directory claiming `count` entries, its
 * locator, and an ordinary end record claiming 1. Every entry past the data reads as an empty file
 * with no name, so both refuse the workbook for want of its relationships; at 0xFFFFFFFF entries the
 * Rust once ran out of memory (crates/statlab-data/tests/xlsx.rs checks it no longer does).
 */
function zip64Directory(count: number): Uint8Array<ArrayBuffer> {
  const bytes = new Uint8Array(102)
  const view = new DataView(bytes.buffer)
  bytes.set([0x50, 0x4b, 0x03, 0x04])
  view.setUint32(4, 0x06064b50, true)
  view.setUint32(4 + 32, count, true)
  view.setUint32(60, 0x07064b50, true)
  view.setUint32(60 + 8, 4, true)
  view.setUint32(80, 0x06054b50, true)
  view.setUint16(80 + 8, 1, true)
  return bytes
}
