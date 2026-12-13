// @vitest-environment node
// The native command line has no JavaScript, so it carries its own stand-ins for what v1's command
// line takes from `Intl` (crates/statlab-cli/src/locale.rs, with tables made from Node's ICU in
// locale_data.rs): whether a locale tag is valid, how a locale writes decimals and dates, and the
// order the analyses sort groups in. The npx package asks Node's `Intl` itself; these tests hold the
// stand-ins to it, through the command line's WebAssembly (`cargo xtask wasm` builds it into
// src/node/rust/), on seeded random tags and texts. The tables come from here too: with
// STATLAB_LOCALE_TABLES=1 the last test writes locale_data.rs again from this Node's ICU (about two
// minutes); then run `cargo xtask wasm` and these tests.
import { writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { describe, expect, it } from 'vitest'
import { regionalFor } from '../data/regional'
import { createRandom } from '../data/random'

interface CliModule {
  run(command: string, input: string): string
  commands(): string[]
}
const cli = createRequire(import.meta.url)('./rust/statlab_cli.js') as CliModule

const SEED = Number(process.env.SEED ?? 20261208)
const seeded = (seed: number): (() => number) => {
  const random = createRandom(seed)
  return () => random.next()
}
const pick = <T>(random: () => number, list: readonly T[] | string): T => (typeof list === 'string' ? [...list] : list)[Math.floor(random() * list.length)] as T

const validInIntl = (tag: string): boolean => {
  try {
    Intl.getCanonicalLocales(tag)
    return true
  } catch {
    return false
  }
}

const LETTERS = 'abcdefghijklmnopqrstuvwxyz'
const randomPart = (random: () => number): string => {
  const kind = random()
  const length = 1 + Math.floor(random() * 9)
  const alphabet = kind < 0.6 ? LETTERS : kind < 0.8 ? '0123456789' : `${LETTERS}0123456789`
  let part = ''
  for (let i = 0; i < length; i++) part += pick(random, alphabet)
  return random() < 0.2 ? part.toUpperCase() : part
}
const randomTag = (random: () => number): string => {
  const parts = Array.from({ length: 1 + Math.floor(random() * 6) }, () => randomPart(random))
  // Shapes that are often valid: a language, a script, a region, extensions.
  if (random() < 0.5) parts[0] = pick(random, ['en', 'es', 'de', 'fr', 'ja', 'zh', 'sr', 'ar', 'pt', 'und', 'x', 'i', 'root'])
  if (random() < 0.3) parts.splice(1, 0, pick(random, ['Latn', 'Cyrl', 'Hans', 'Arab', 'latn']))
  if (random() < 0.4) parts.splice(Math.min(parts.length, 2), 0, pick(random, ['US', 'MX', 'GB', '419', 'es', '001', 'DE']))
  if (random() < 0.3) parts.push(pick(random, ['u', 't', 'x', 'a']), randomPart(random))
  const separator = random() < 0.9 ? '-' : pick(random, ['_', '--', ' ', ''])
  return parts.join(separator)
}

describe("the native command line's stand-ins for Intl", () => {
  it('runs only the commands these tests cover', () => {
    expect(cli.commands()).toEqual(['locale.valid', 'locale.regional', 'locale.compare'])
  })

  it('finds a locale tag valid exactly when Intl.getCanonicalLocales takes it', () => {
    const random = seeded(SEED)
    const tags = ['', 'en', 'en-US', 'es-419', 'zh-Hant-TW', 'de-DE-u-co-phonebk', 'en-US-x-twain', 'x-private', 'en_US', 'e', 'english', 'en-u', 'en-a-b']
    for (let i = 0; i < 20_000; i++) tags.push(randomTag(random))
    const differ = tags.filter((tag) => (cli.run('locale.valid', tag) === 'true') !== validInIntl(tag))
    expect(differ.slice(0, 20)).toEqual([])
  })

  it('writes decimals and dates as Intl does, in every language Node has data for', { timeout: 60_000 }, () => {
    const random = seeded(SEED + 1)
    const languages: string[] = []
    for (const a of LETTERS) for (const b of LETTERS) languages.push(a + b)
    for (let i = 0; i < 3000; i++) languages.push(pick<string>(random, LETTERS) + pick<string>(random, LETTERS) + pick<string>(random, LETTERS))
    const known = Intl.NumberFormat.supportedLocalesOf(languages)
    const regions = ['US', 'GB', 'MX', 'ES', 'DE', 'CH', 'IN', 'CA', 'BE', 'AT', 'BR', 'PT', '419', '001', '150', 'ZZ']
    for (let n = 0; n < 26 * 26; n++) regions.push(LETTERS[Math.floor(n / 26)].toUpperCase() + LETTERS[n % 26].toUpperCase())
    const scripts = ['Latn', 'Cyrl', 'Arab', 'Hans', 'Hant', 'Deva', 'Beng', 'Adlm']
    const tags = [...known]
    for (let i = 0; i < 20_000; i++) {
      const parts = [pick(random, known)]
      if (random() < 0.2) parts.push(pick(random, scripts))
      if (random() < 0.9) parts.push(pick(random, regions))
      tags.push(parts.join('-'))
    }
    const differ = tags
      .map((tag) => {
        const intl = regionalFor(tag)
        return { tag, intl: intl.decimal + intl.dateOrder, rust: cli.run('locale.regional', tag) }
      })
      .filter(({ intl, rust }) => intl !== rust)
    expect(differ.slice(0, 20)).toEqual([])
  })

  it('reads a tag without its extensions, which Intl does not', () => {
    // A numbering system changes the decimal mark: Pashto writes 1٫5, and 1,5 in Latin digits.
    expect(regionalFor('ps-u-nu-latn')).toEqual({ decimal: ',', dateOrder: 'ymd' })
    expect(cli.run('locale.regional', 'ps-u-nu-latn')).toBe(cli.run('locale.regional', 'ps'))
    // Where the extension changes neither, both agree.
    for (const tag of ['en-US-u-nu-latn', 'es-MX-u-ca-gregory', 'de-DE-u-co-phonebk']) {
      const intl = regionalFor(tag)
      expect(cli.run('locale.regional', tag)).toBe(intl.decimal + intl.dateOrder)
    }
  })

  it("sorts texts as the analyses' Intl.Collator does, with numbers in numeric order", { timeout: 60_000 }, () => {
    const collator = new Intl.Collator('en', { numeric: true, sensitivity: 'base' })
    const random = seeded(SEED + 2)
    const alphabet = [
      ...'aAbBcCzZéÉèñÑøØæÆåßüÜçÇœŒıİłŁđĐþÞ',
      ...'αΑβΒωΩάϊΰ',
      ...'аАбБяЯёЁїЇ',
      ...'0123456789',
      ...' -_.,;:!?\'"()[]{}@*/\\&#%`^+<=>|~$€£¥°§¶',
      '́',
      '̈',
      '­',
      '\t',
    ]
    const texts = ['', 'Line 2', 'Line 10', 'line 2', 'a1', 'a01', 'a001b', 'Machine B', 'machine b', 'Straße', 'strasse', 'Ålesund', 'Zürich']
    for (let i = 0; i < 6000; i++) {
      let text = ''
      const length = Math.floor(random() * 7)
      for (let j = 0; j < length; j++) text += random() < 0.15 ? String(Math.floor(random() * 1200)) : pick(random, alphabet)
      texts.push(text)
    }
    const pairs: [string, string][] = []
    for (let i = 0; i < texts.length; i++) {
      pairs.push([texts[i], texts[(i * 7 + 3) % texts.length]])
      // Near neighbours: one character changed, so ties and near ties are tested too.
      const near = [...texts[i]]
      if (near.length > 0) near[Math.floor(random() * near.length)] = pick(random, alphabet)
      pairs.push([texts[i], near.join('')])
    }
    const signs = JSON.parse(cli.run('locale.compare', JSON.stringify(pairs))) as number[]
    const differ = pairs
      .map(([a, b], index) => ({ a, b, intl: Math.sign(collator.compare(a, b)), rust: signs[index] }))
      .filter(({ intl, rust }) => intl !== rust)
    expect(differ.slice(0, 20)).toEqual([])
  })
})

// The tables in crates/statlab-cli/src/locale_data.rs, from this Node's Intl.

const LOWER = 'abcdefghijklmnopqrstuvwxyz'
const UPPER = LOWER.toUpperCase()

/** Every language Node has number or date data for, by the code written (aliases such as iw too),
 * how each writes decimals and dates, and each region and script that writes them otherwise. A
 * script counts where ICU has data for it; otherwise Intl falls back to the language, region and all. */
function regionalTable() {
  const code = (tag: string) => {
    const regional = regionalFor(tag)
    return regional.decimal + regional.dateOrder
  }
  const supported = (tag: string) => {
    try {
      return Intl.NumberFormat.supportedLocalesOf([tag]).length > 0 || Intl.DateTimeFormat.supportedLocalesOf([tag]).length > 0
    } catch {
      return false
    }
  }
  const candidates: string[] = []
  for (const a of LOWER) for (const b of LOWER) candidates.push(a + b)
  for (const a of LOWER) for (const b of LOWER) for (const c of LOWER) candidates.push(a + b + c)
  // In byte order, which `regional_for` searches by halves.
  const languages = candidates.filter(supported).sort()
  const regions: string[] = []
  for (const a of UPPER) for (const b of UPPER) regions.push(a + b)
  for (let n = 0; n < 1000; n++) regions.push(String(n).padStart(3, '0'))
  regions.sort()
  const names = new Intl.DisplayNames(['en'], { type: 'script', fallback: 'none' })
  const scripts: string[] = []
  for (const a of UPPER) for (const b of LOWER) for (const c of LOWER) for (const d of LOWER) if (names.of(a + b + c + d) !== undefined) scripts.push(a + b + c + d)
  const hasScript = (tag: string, script: string) =>
    [(): string => new Intl.NumberFormat(tag).resolvedOptions().locale, (): string => new Intl.DateTimeFormat(tag).resolvedOptions().locale].some((resolved) => {
      try {
        return resolved().split('-').includes(script)
      } catch {
        return false
      }
    })
  const otherwise = (prefix: string, base: string) => regions.flatMap((region) => {
    const value = code(`${prefix}-${region}`)
    return value === base ? [] : [[region, value] as const]
  })
  return languages.map((language) => {
    const base = code(language)
    const own = scripts.filter((script) => hasScript(`${language}-${script}`, script)).map((script) => {
      const scriptBase = code(`${language}-${script}`)
      return { script, base: scriptBase, regions: otherwise(`${language}-${script}`, scriptBase) }
    })
    return { language, base, regions: otherwise(language, base), scripts: own }
  })
}

/** The primary weights the analyses' Intl.Collator gives the characters of the scripts the table
 * covers: the ones it ignores, the ones that weigh as several letters (ß as ss), and each other's
 * rank, equal weights equal ranks. */
function collationTable() {
  const collator = new Intl.Collator('en-US', { sensitivity: 'base' })
  const ranges = [
    [0x0, 0x24f], [0x250, 0x2ff], [0x300, 0x36f], [0x370, 0x3ff], [0x400, 0x52f], [0x1ab0, 0x1aff], [0x1dc0, 0x1dff], [0x1e00, 0x1eff],
    [0x2000, 0x206f], [0x20a0, 0x20c0], [0x20d0, 0x20ff], [0x2100, 0x214f], [0x2190, 0x21ff], [0x2200, 0x22ff], [0x2500, 0x257f],
    [0x25a0, 0x25ff], [0xfe20, 0xfe2f], [0xfeff, 0xfeff],
  ]
  const chars: string[] = []
  for (const [first, last] of ranges) for (let point = first; point <= last; point++) chars.push(String.fromCodePoint(point))
  const ignorable = chars.filter((char) => collator.compare(char, '') === 0)
  const expansions: [number, string][] = []
  const kept: string[] = []
  for (const char of chars.filter((char) => collator.compare(char, '') !== 0)) {
    let found: string | null = null
    if (![...LOWER].some((letter) => collator.compare(char, letter) === 0)) {
      outer: for (const a of LOWER) {
        if (collator.compare(char, a) <= 0) continue
        for (const b of `${LOWER}'`) {
          if (collator.compare(char, a + b) === 0) {
            found = a + b
            break outer
          }
        }
      }
      if (!found) for (const a of LOWER) for (const b of LOWER) for (const c of LOWER) if (!found && collator.compare(char, a + b + c) === 0) found = a + b + c
    }
    if (found) expansions.push([char.codePointAt(0)!, found])
    else kept.push(char)
  }
  kept.sort((a, b) => collator.compare(a, b) || a.codePointAt(0)! - b.codePointAt(0)!)
  const ranks: [number, number][] = []
  let rank = 0
  kept.forEach((char, i) => {
    if (i > 0 && collator.compare(kept[i - 1], char) !== 0) rank++
    ranks.push([char.codePointAt(0)!, rank + 1])
  })
  return { ignorable: ignorable.map((char) => char.codePointAt(0)!), expansions, ranks: ranks.sort((a, b) => a[0] - b[0]), count: rank + 2 }
}

function localeData(): string {
  const rows = (items: string[], per: number) => {
    const out: string[] = []
    for (let i = 0; i < items.length; i += per) out.push(`    ${items.slice(i, i + per).join(', ')},`)
    return out
  }
  const regional = regionalTable()
  const regions: (readonly [string, string])[] = []
  const languages: string[] = []
  const scripts: string[] = []
  for (const entry of regional) {
    languages.push(`    (${JSON.stringify(entry.language)}, ${JSON.stringify(entry.base)}, ${regions.length}, ${entry.regions.length}),`)
    regions.push(...entry.regions)
    for (const script of entry.scripts) {
      scripts.push(`    (${JSON.stringify(entry.language)}, ${JSON.stringify(script.script)}, ${JSON.stringify(script.base)}, ${regions.length}, ${script.regions.length}),`)
      regions.push(...script.regions)
    }
  }
  return [
    `//! Tables for \`crate::locale\`, made from Node ${process.versions.node.split('.')[0]}'s \`Intl\` (ICU ${process.versions.icu}) and held to it by`,
    '//! `src/node/cliLocale.differential.test.ts`, which writes them again with STATLAB_LOCALE_TABLES=1.',
    '//! Generated: change them by regenerating, not by hand.',
    '',
    '/// How a locale ICU has no data for writes numbers and dates: a decimal mark, then the date order.',
    `pub const FALLBACK: &str = ${JSON.stringify(regionalFor('zz').decimal + regionalFor('zz').dateOrder)};`,
    '',
    '/// Each language ICU has data for: how it writes numbers and dates, and where its regions that',
    '/// write them otherwise start in `REGIONS`, and how many there are.',
    'pub static LANGUAGES: &[(&str, &str, usize, usize)] = &[',
    ...languages,
    '];',
    '',
    '/// A language written in a script ICU has data for: how it writes numbers and dates, and where',
    '/// its regions that write them otherwise start in `REGIONS`, and how many there are.',
    'pub static SCRIPTS: &[(&str, &str, &str, usize, usize)] = &[',
    ...scripts,
    '];',
    '',
    '/// Regions, each list in order, and how they write numbers and dates.',
    'pub static REGIONS: &[(&str, &str)] = &[',
    ...rows(regions.map(([region, value]) => `(${JSON.stringify(region)}, ${JSON.stringify(value)})`), 8),
    '];',
    '',
  ].join('\n')
}

/** The collation tables, for crates/statlab-data/src/collate_data.rs. */
function collateData(): string {
  const hex = (point: number) => `0x${point.toString(16).toUpperCase()}`
  const rows = (items: string[], per: number) => {
    const out: string[] = []
    for (let i = 0; i < items.length; i += per) out.push(`    ${items.slice(i, i + per).join(', ')},`)
    return out
  }
  const collation = collationTable()
  return [
    `//! Tables for \`crate::collate\`, made from Node ${process.versions.node.split('.')[0]}'s \`Intl\` (ICU ${process.versions.icu}) and held to it by`,
    '//! `src/node/cliLocale.differential.test.ts`, which writes them again with STATLAB_LOCALE_TABLES=1.',
    '//! Generated: change them by regenerating, not by hand.',
    '',
    '/// Characters `Intl.Collator` ignores at base sensitivity, by code point.',
    'pub static IGNORABLE: &[u32] = &[',
    ...rows(collation.ignorable.map(hex), 16),
    '];',
    '',
    '/// Characters that weigh as several letters, such as ß as ss.',
    'pub static EXPANSIONS: &[(u32, &str)] = &[',
    ...collation.expansions.map(([point, text]) => `    (${hex(point)}, ${JSON.stringify(text)}),`),
    '];',
    '',
    "/// Each character's primary weight, in order of code point: equal weights compare equal.",
    'pub static RANKS: &[(u32, u16)] = &[',
    ...rows(collation.ranks.map(([point, rank]) => `(${hex(point)}, ${rank})`), 8),
    '];',
    '',
    '/// One more than the largest weight in `RANKS`.',
    `pub const RANK_COUNT: u16 = ${collation.count};`,
    '',
  ].join('\n')
}

describe.runIf(process.env.STATLAB_LOCALE_TABLES)('the tables', () => {
  it('are written again from this Node', { timeout: 600_000 }, () => {
    writeFileSync(new URL('../../crates/statlab-cli/src/locale_data.rs', import.meta.url), localeData())
    writeFileSync(new URL('../../crates/statlab-data/src/collate_data.rs', import.meta.url), collateData())
  })
})
