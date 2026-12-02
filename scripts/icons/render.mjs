// Renders StatLab's icons and share image into public/ from one drawing of the mark.
//
//   node scripts/icons/render.mjs
//
// Needs Playwright with Chromium (not a project dependency; `npx playwright install chromium`
// if it is missing). The PNG and ICO files it writes are committed, so the build does not run it.
import { readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const require = createRequire(import.meta.url)
const { chromium } = require('playwright')

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const out = (name) => join(root, 'public', name)

const BLUE = '#1f4fbf'
const GOLD = '#ffc94d'

/** The mark on a 32-unit grid: a flask holding a bell-shaped histogram (as public/favicon.svg). */
const MARK = `
  <rect x="9.05" y="22.6" width="2.3" height="2.8" rx="0.4" fill="${GOLD}"/>
  <rect x="11.95" y="19.4" width="2.3" height="6" rx="0.4" fill="${GOLD}"/>
  <rect x="14.85" y="15.6" width="2.3" height="9.8" rx="0.4" fill="${GOLD}"/>
  <rect x="17.75" y="19.4" width="2.3" height="6" rx="0.4" fill="${GOLD}"/>
  <rect x="20.65" y="22.6" width="2.3" height="2.8" rx="0.4" fill="${GOLD}"/>
  <path d="M13.5 5.5V12L6 26H26L18.5 12V5.5" fill="none" stroke="#fff" stroke-width="2.2" stroke-linejoin="round"/>
  <path d="M11 5.5H21" stroke="#fff" stroke-width="2.2" stroke-linecap="round"/>`

/** The mark scaled about the centre of the 32-unit square. */
const scaled = (scale) => `<g transform="translate(16 16) scale(${scale}) translate(-16 -16)">${MARK}</g>`

const SHAPES = {
  // Rounded tile, as the favicon.
  rounded: `<rect width="32" height="32" rx="7" fill="${BLUE}"/>${MARK}`,
  // Full-bleed square: iOS and Android cut their own corners. Scaled so the mark stays inside the
  // maskable-icon safe zone (a circle of 40% of the size).
  full: `<rect width="32" height="32" fill="${BLUE}"/>${scaled(0.8)}`,
  // macOS-style tile: a rounded square on the icon grid (824 of 1024, centred) with a transparent margin.
  mac: `<g transform="translate(16 16) scale(${824 / 1024}) translate(-16 -16)"><rect width="32" height="32" rx="7.2" fill="${BLUE}"/>${scaled(0.92)}</g>`,
}

const svg = (shape) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">${SHAPES[shape]}</svg>`

const sora = readFileSync(join(root, 'node_modules/@fontsource-variable/sora/files/sora-latin-wght-normal.woff2')).toString('base64')

/** The share image shown when a link to statlab.cc is posted in a chat or social network. */
const SHARE = `<!doctype html>
<html><head><style>
  @font-face { font-family: Sora; src: url(data:font/woff2;base64,${sora}) format('woff2'); font-weight: 100 800; }
  * { box-sizing: border-box; }
  html, body { margin: 0; width: 1200px; height: 630px; }
  body {
    position: relative; overflow: hidden; display: flex; flex-direction: column; justify-content: center;
    padding: 0 96px 64px; background: linear-gradient(135deg, #1a43a6 0%, ${BLUE} 55%, #2a62dc 100%);
    color: #fff; font-family: system-ui, 'Segoe UI', Roboto, Arial, sans-serif;
  }
  .brand { display: flex; align-items: center; gap: 28px; }
  .brand svg { width: 132px; height: 132px; filter: drop-shadow(0 6px 18px rgb(0 0 0 / 0.25)); }
  .name { font-family: Sora; font-size: 104px; font-weight: 700; letter-spacing: -2px; line-height: 1; }
  .edition { margin-left: 18px; padding: 4px 14px 6px; border: 4px solid ${GOLD}; border-radius: 14px; color: ${GOLD}; font-size: 48px; font-weight: 700; vertical-align: 14px; }
  .tagline { margin: 40px 0 0; font-size: 48px; font-weight: 600; line-height: 1.2; }
  .detail { margin: 18px 0 0; color: rgb(255 255 255 / 0.85); font-size: 30px; line-height: 1.35; }
  .chart { position: absolute; left: 0; bottom: 18px; opacity: 0.2; }
</style></head><body>
  <svg class="chart" width="1200" height="84" viewBox="0 0 1200 84" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
    <path d="M0 8H1200M0 76H1200" stroke-dasharray="14 12"/>
    <path d="M0 42H1200" stroke-width="2.5"/>
    <path d="M96 46L156 30L216 52L276 36L336 44L396 20L456 56L516 34L576 62L636 28L696 46L756 38L816 54L876 26L936 48L996 40L1056 58L1116 32L1176 44"/>
  </svg>
  <div class="brand">${svg('rounded')}<div class="name">StatLab<span class="edition">SPC</span></div></div>
  <p class="tagline">Free, open-source statistics<br>for quality engineers</p>
  <p class="detail">SPC, capability and measurement studies in your browser.<br>No install, no account. Your data never leaves your computer.</p>
</body></html>`

/** An .ico holding PNG images (supported by every browser since Windows Vista-era icons). */
function ico(pngs) {
  const header = Buffer.alloc(6 + 16 * pngs.length)
  header.writeUInt16LE(0, 0)
  header.writeUInt16LE(1, 2)
  header.writeUInt16LE(pngs.length, 4)
  let offset = header.length
  pngs.forEach(({ size, data }, i) => {
    const entry = 6 + 16 * i
    header.writeUInt8(size >= 256 ? 0 : size, entry)
    header.writeUInt8(size >= 256 ? 0 : size, entry + 1)
    header.writeUInt16LE(1, entry + 4)
    header.writeUInt16LE(32, entry + 6)
    header.writeUInt32LE(data.length, entry + 8)
    header.writeUInt32LE(offset, entry + 12)
    offset += data.length
  })
  return Buffer.concat([header, ...pngs.map((p) => p.data)])
}

const browser = await chromium.launch()
const page = await browser.newPage()

async function png(shape, size) {
  await page.setViewportSize({ width: size, height: size })
  await page.setContent(`<style>html,body{margin:0;background:transparent}svg{display:block;width:${size}px;height:${size}px}</style>${svg(shape)}`)
  return page.screenshot({ omitBackground: true })
}

writeFileSync(out('apple-touch-icon.png'), await png('full', 180))
writeFileSync(out('icon-192.png'), await png('mac', 192))
writeFileSync(out('icon-512.png'), await png('mac', 512))
writeFileSync(out('icon-maskable-512.png'), await png('full', 512))
const sizes = [16, 32, 48, 256]
const images = []
for (const size of sizes) images.push({ size, data: await png('rounded', size) })
writeFileSync(out('favicon.ico'), ico(images))

await page.setViewportSize({ width: 1200, height: 630 })
await page.setContent(SHARE)
await page.evaluate(() => document.fonts.ready)
// JPEG keeps the gradient small: some chat apps skip previews of images over about 300 kB.
writeFileSync(out('og-image.jpg'), await page.screenshot({ type: 'jpeg', quality: 88 }))

await browser.close()
console.log('Wrote the icons and og-image.jpg to public/')
