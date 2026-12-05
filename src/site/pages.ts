// The static pages around the Learn articles: each article page, the hubs (/learn/ and
// /es/aprende/), the 404 page, sitemap.xml and robots.txt. Plain strings of HTML and XML,
// built at build time by scripts/vite/learn.ts.
import { MENUS, type MenuEntry, type MenuLeaf } from '../app/menus.ts'
import type { Lang, Localized } from '../i18n/i18n'
import { articlePath, CATEGORIES, hubPath, SITE, type Article, type Category, type Library } from './articles.ts'
import { escapeHtml as esc, renderArticle, type Faq } from './markdown.ts'

const T = {
  learn: { en: 'Learn', es: 'Aprende' },
  openApp: { en: 'Open StatLab', es: 'Abrir StatLab' },
  otherLang: { en: 'Español', es: 'English' },
  skip: { en: 'Skip to content', es: 'Saltar al contenido' },
  site: { en: 'Site', es: 'Sitio' },
  breadcrumb: { en: 'Breadcrumb', es: 'Ruta de navegación' },
  updated: { en: 'Updated', es: 'Actualizado' },
  inStatLab: { en: 'In StatLab', es: 'En StatLab' },
  available: { en: 'Available now', es: 'Disponible' },
  coming: { en: 'Coming in phase {phase}', es: 'Llega en la fase {phase}' },
  later: { en: 'Planned for a later release', es: 'Planeado para una versión posterior' },
  boxReady: {
    en: 'StatLab is free and runs in your browser, with nothing to install. Your data never leaves your computer.',
    es: 'StatLab es gratuito y corre en tu navegador, sin instalar nada. Tus datos nunca salen de tu computadora.',
  },
  boxPlanned: {
    en: 'This tool is on StatLab’s public build plan. StatLab is free, runs in your browser and keeps your data on your computer.',
    es: 'Esta herramienta está en el plan de construcción público de StatLab. StatLab es gratuito, corre en tu navegador y mantiene tus datos en tu computadora.',
  },
  related: { en: 'Related articles', es: 'Artículos relacionados' },
  ctaTitle: { en: 'Try it with your own data', es: 'Pruébalo con tus propios datos' },
  ctaText: {
    en: 'StatLab SPC is free, open-source statistics for engineers. It runs in your browser, works offline, and never uploads your data.',
    es: 'StatLab SPC es estadística gratuita y de código abierto para ingenieros. Corre en tu navegador, funciona sin conexión y nunca sube tus datos.',
  },
  footer: {
    en: 'StatLab SPC: free, open-source statistics for engineers, in your browser, becoming a fully Rust app.',
    es: 'StatLab SPC: estadística gratuita y de código abierto para ingenieros, en tu navegador, en camino a ser una aplicación totalmente en Rust.',
  },
  source: { en: 'Source code', es: 'Código fuente' },
  licenses: { en: 'Open-source licenses', es: 'Licencias de código abierto' },
  disclaimer: {
    en: 'These articles are general education, not professional advice. Examples use invented data. StatLab is provided as is, without warranty, and is not affiliated with any software company or standards body; product names are trademarks of their owners.',
    es: 'Estos artículos son material educativo general, no asesoría profesional. Los ejemplos usan datos inventados. StatLab se ofrece tal cual, sin garantía, y no está afiliado a ninguna empresa de software ni organismo de normalización; los nombres de productos son marcas de sus titulares.',
  },
  hubTitle: { en: 'Learn statistics for engineers: SPC, capability, DOE and more', es: 'Aprende estadística para ingenieros: CEP, capacidad, DOE y más' },
  hubHeading: { en: 'Learn statistics for engineering', es: 'Aprende estadística para ingeniería' },
  hubDescription: {
    en: 'Plain-language guides to statistical process control, control charts, capability, measurement systems, hypothesis tests, regression and design of experiments, with worked examples.',
    es: 'Guías en lenguaje claro de control estadístico de procesos, gráficas de control, capacidad, sistemas de medición, pruebas de hipótesis, regresión y diseño de experimentos, con ejemplos resueltos.',
  },
  hubIntro: {
    en: 'Every guide explains when to use a method, how it works, a worked example from a plant or lab, how to read the results and the mistakes to avoid. Each one links to the StatLab tool that does the math for you.',
    es: 'Cada guía explica cuándo usar un método, cómo funciona, un ejemplo resuelto de una planta o un laboratorio, cómo interpretar los resultados y los errores que hay que evitar. Cada una enlaza a la herramienta de StatLab que hace las cuentas por ti.',
  },
  topics: { en: 'Topics', es: 'Temas' },
  articles: { en: '{count} articles', es: '{count} artículos' },
  notFoundTitle: { en: 'Page not found', es: 'Página no encontrada' },
  notFoundText: {
    en: 'There is no page at this address. It may have moved, or the link may have a typo.',
    es: 'No hay ninguna página en esta dirección. Puede haberse movido, o el enlace puede tener un error.',
  },
} satisfies Record<string, Localized>

const t = (key: keyof typeof T, lang: Lang, values: Record<string, string | number> = {}) =>
  T[key][lang].replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? `{${name}}`))

const LOCALE = { en: 'en_US', es: 'es_MX' } satisfies Record<Lang, string>
const REPO = 'https://github.com/andres39-spec/Statlab'

/** JSON for a <script> element: `</` cannot end the script early. */
const jsonLd = (data: unknown) => `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`

const formatDate = (date: string, lang: Lang) =>
  new Intl.DateTimeFormat(lang === 'en' ? 'en-US' : 'es-MX', { dateStyle: 'long', timeZone: 'UTC' }).format(Date.parse(`${date}T00:00:00Z`))

// ---- Menu paths for the "In StatLab" box ---------------------------------------------------------

interface ToolInfo {
  path: Localized[]
  leaf: MenuLeaf
}

function toolIndex(): Map<string, ToolInfo> {
  const index = new Map<string, ToolInfo>()
  const walk = (entries: readonly MenuEntry[], prefix: string, path: Localized[]) => {
    for (const entry of entries) {
      if (entry.kind === 'separator') continue
      const id = prefix ? `${prefix}.${entry.id}` : entry.id
      const here = [...path, entry.label]
      if (entry.kind === 'leaf') index.set(id, { path: here, leaf: entry })
      else walk(entry.children, id, here)
    }
  }
  walk(MENUS, '', [])
  return index
}

const TOOLS = toolIndex()

function toolBox(article: Article): string {
  if (article.tools.length === 0) return ''
  const lang = article.lang
  const infos = article.tools.flatMap((id) => TOOLS.get(id) ?? [])
  const items = infos
    .map(({ path, leaf }) => {
      const label = path.map((part) => part[lang].replace(/…$/, '')).join(' › ')
      const status = leaf.phase
        ? `<span class="badge">${esc(leaf.phase === 'Later' ? t('later', lang) : t('coming', lang, { phase: leaf.phase }))}</span>`
        : `<span class="badge badge--ready">${esc(t('available', lang))}</span>`
      return `<li><span class="menu-path">${esc(label)}</span> ${status}</li>`
    })
    .join('')
  const ready = infos.some(({ leaf }) => !leaf.phase)
  return `<aside class="toolbox" aria-labelledby="toolbox-title">
<h2 id="toolbox-title">${esc(t('inStatLab', lang))}</h2>
<ul>${items}</ul>
<p>${esc(t(ready ? 'boxReady' : 'boxPlanned', lang))}</p>
<a class="button" href="/">${esc(t('openApp', lang))}</a>
</aside>`
}

// ---- Shared page parts --------------------------------------------------------------------------

interface Head {
  lang: Lang
  title: string
  description: string
  path: string
  /** The same page in each language, for hreflang. */
  alternates?: Partial<Record<Lang, string>>
  type?: 'website' | 'article'
  css: string
  structured: unknown[]
  noindex?: boolean
  /** A module script the page loads, such as the interactive demos'. */
  script?: string
}

function head(h: Head): string {
  const url = `${SITE}${h.path}`
  const alternates = h.alternates
    ? [
        ...Object.entries(h.alternates).map(([lang, path]) => `<link rel="alternate" hreflang="${lang}" href="${SITE}${path}">`),
        h.alternates.en ? `<link rel="alternate" hreflang="x-default" href="${SITE}${h.alternates.en}">` : '',
      ].join('\n')
    : ''
  const other: Lang = h.lang === 'en' ? 'es' : 'en'
  return `<!doctype html>
<html lang="${h.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(h.title)}</title>
<meta name="description" content="${esc(h.description)}">
${h.noindex ? '<meta name="robots" content="noindex">' : `<link rel="canonical" href="${url}">`}
${alternates}
<meta name="theme-color" content="#f7f8fa" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#14161a" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" type="image/svg+xml" href="/favicon.svg">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<meta property="og:type" content="${h.type ?? 'website'}">
<meta property="og:site_name" content="StatLab SPC">
<meta property="og:url" content="${url}">
<meta property="og:title" content="${esc(h.title)}">
<meta property="og:description" content="${esc(h.description)}">
<meta property="og:image" content="${SITE}/og-image.jpg">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="StatLab SPC: free, open-source statistics for engineers">
<meta property="og:locale" content="${LOCALE[h.lang]}">
<meta property="og:locale:alternate" content="${LOCALE[other]}">
<meta name="twitter:card" content="summary_large_image">
<link rel="stylesheet" href="${h.css}">${h.script ? `\n<script type="module" src="${esc(h.script)}"></script>` : ''}
${h.structured.map(jsonLd).join('\n')}
</head>`
}

function siteHeader(lang: Lang, otherLangPath: string): string {
  const other: Lang = lang === 'en' ? 'es' : 'en'
  return `<a class="skip" href="#main">${esc(t('skip', lang))}</a>
<header class="site-header">
<a class="brand" href="/"><img src="/favicon.svg" alt="" width="28" height="28"><span class="brand__name">StatLab</span><span class="brand__edition">SPC</span></a>
<nav class="site-nav" aria-label="${esc(t('site', lang))}">
<a href="${hubPath(lang)}">${esc(t('learn', lang))}</a>
<a href="${otherLangPath}" hreflang="${other}" lang="${other}">${esc(t('otherLang', lang))}</a>
<a class="button" href="/">${esc(t('openApp', lang))}</a>
</nav>
</header>`
}

function siteFooter(lang: Lang): string {
  return `<footer class="site-footer">
<p>${esc(t('footer', lang))}</p>
<p><a href="/">${esc(t('openApp', lang))}</a> · <a href="${hubPath(lang)}">${esc(t('learn', lang))}</a> · <a href="${REPO}" rel="noopener">${esc(t('source', lang))}</a> · <a href="/licenses/">${esc(t('licenses', lang))}</a></p>
<p class="site-footer__note">${esc(t('disclaimer', lang))}</p>
</footer>
</body>
</html>
`
}

const organization = { '@type': 'Organization', name: 'StatLab', url: `${SITE}/`, logo: `${SITE}/icon-512.png` }

// ---- Article pages ------------------------------------------------------------------------------

function faqData(faq: Faq[]) {
  return {
    '@context': 'https://schema.org',
    '@type': 'FAQPage',
    mainEntity: faq.map((item) => ({ '@type': 'Question', name: item.question, acceptedAnswer: { '@type': 'Answer', text: item.answer } })),
  }
}

/**
 * Renders one article, with its broken links and charts in `problems`. `demoScript` is the URL of
 * the script behind the interactive demos, loaded only by pages that have one.
 */
export function articlePage(article: Article, library: Library, css: string, demoScript?: string): { html: string; problems: string[] } {
  const { lang } = article
  const other = library.get(article.id, lang === 'en' ? 'es' : 'en')
  const resolve = (id: string) => {
    const target = library.get(id, lang)
    return target ? articlePath(target) : undefined
  }
  const titleOf = (id: string) => library.get(id, lang)?.title.split(':')[0]
  const rendered = renderArticle(article.body, { lang, resolve, titleOf })
  const path = articlePath(article)
  const category = CATEGORIES[article.category][lang]
  const related = article.related.flatMap((id) => library.get(id, lang) ?? [])
  const structured: unknown[] = [
    {
      '@context': 'https://schema.org',
      '@type': 'Article',
      headline: article.title,
      description: article.description,
      inLanguage: lang,
      datePublished: article.updated,
      dateModified: article.updated,
      mainEntityOfPage: `${SITE}${path}`,
      image: `${SITE}/og-image.jpg`,
      author: organization,
      publisher: organization,
      articleSection: category,
    },
    {
      '@context': 'https://schema.org',
      '@type': 'BreadcrumbList',
      itemListElement: [
        { '@type': 'ListItem', position: 1, name: 'StatLab', item: `${SITE}/` },
        { '@type': 'ListItem', position: 2, name: t('learn', lang), item: `${SITE}${hubPath(lang)}` },
        { '@type': 'ListItem', position: 3, name: article.title, item: `${SITE}${path}` },
      ],
    },
  ]
  if (rendered.faq.length) structured.push(faqData(rendered.faq))

  const relatedList = related.length
    ? `<section class="related" aria-labelledby="related-title">
<h2 id="related-title">${esc(t('related', lang))}</h2>
<ul class="cards">${related.map((r) => `<li><a href="${articlePath(r)}">${esc(r.title)}</a><p>${esc(r.description)}</p></li>`).join('')}</ul>
</section>`
    : ''

  const html = `${head({
    lang,
    title: `${article.title} | StatLab`,
    description: article.description,
    path,
    alternates: other ? { en: articlePath(lang === 'en' ? article : other), es: articlePath(lang === 'es' ? article : other) } : undefined,
    type: 'article',
    css,
    structured,
    script: rendered.demos > 0 ? demoScript : undefined,
  })}
<body>
${siteHeader(lang, other ? articlePath(other) : hubPath(lang === 'en' ? 'es' : 'en'))}
<main id="main" class="page">
<nav class="crumbs" aria-label="${esc(t('breadcrumb', lang))}"><ol><li><a href="${hubPath(lang)}">${esc(t('learn', lang))}</a></li><li><a href="${hubPath(lang)}#${article.category}">${esc(category)}</a></li></ol></nav>
<article class="article">
<header class="article__header">
<h1>${esc(article.title)}</h1>
<p class="meta">${esc(t('updated', lang))} <time datetime="${article.updated}">${esc(formatDate(article.updated, lang))}</time></p>
</header>
${toolBox(article)}
<div class="prose">
${rendered.html}
</div>
</article>
${relatedList}
<section class="cta" aria-labelledby="cta-title">
<h2 id="cta-title">${esc(t('ctaTitle', lang))}</h2>
<p>${esc(t('ctaText', lang))}</p>
<a class="button button--large" href="/">${esc(t('openApp', lang))}</a>
</section>
</main>
${siteFooter(lang)}`
  return { html, problems: rendered.problems.map((problem) => `${lang}/${article.id}: ${problem}`) }
}

// ---- Hubs, 404, sitemap, robots -----------------------------------------------------------------

export function hubPage(lang: Lang, library: Library, css: string): string {
  const articles = library.inLang(lang)
  const groups = new Map<Category, Article[]>()
  for (const a of articles) groups.set(a.category, [...(groups.get(a.category) ?? []), a])
  const toc = [...groups.keys()].map((c) => `<li><a href="#${c}">${esc(CATEGORIES[c][lang])}</a></li>`).join('')
  const sections = [...groups.entries()]
    .map(
      ([c, list]) => `<section class="hub-section" aria-labelledby="${c}">
<h2 id="${c}">${esc(CATEGORIES[c][lang])}</h2>
<ul class="cards">${list.map((a) => `<li><a href="${articlePath(a)}">${esc(a.title)}</a><p>${esc(a.description)}</p></li>`).join('')}</ul>
</section>`,
    )
    .join('\n')
  const path = hubPath(lang)
  const structured = [
    {
      '@context': 'https://schema.org',
      '@type': 'CollectionPage',
      name: t('hubHeading', lang),
      description: t('hubDescription', lang),
      url: `${SITE}${path}`,
      inLanguage: lang,
      publisher: organization,
    },
    {
      '@context': 'https://schema.org',
      '@type': 'BreadcrumbList',
      itemListElement: [
        { '@type': 'ListItem', position: 1, name: 'StatLab', item: `${SITE}/` },
        { '@type': 'ListItem', position: 2, name: t('learn', lang), item: `${SITE}${path}` },
      ],
    },
  ]
  return `${head({
    lang,
    title: `${t('hubTitle', lang)} | StatLab`,
    description: t('hubDescription', lang),
    path,
    alternates: { en: hubPath('en'), es: hubPath('es') },
    css,
    structured,
  })}
<body>
${siteHeader(lang, hubPath(lang === 'en' ? 'es' : 'en'))}
<main id="main" class="page page--wide">
<header class="hub-header">
<h1>${esc(t('hubHeading', lang))}</h1>
<p class="lede">${esc(t('hubIntro', lang))}</p>
<p class="meta">${esc(t('articles', lang, { count: articles.length }))}</p>
</header>
<nav class="hub-toc" aria-labelledby="toc-title"><h2 id="toc-title" class="sr-only">${esc(t('topics', lang))}</h2><ul>${toc}</ul></nav>
${sections}
</main>
${siteFooter(lang)}`
}

export function notFoundPage(css: string): string {
  return `${head({ lang: 'en', title: 'Page not found | StatLab', description: t('notFoundText', 'en'), path: '/404.html', css, structured: [], noindex: true })}
<body>
${siteHeader('en', hubPath('es'))}
<main id="main" class="page">
<h1>${esc(t('notFoundTitle', 'en'))}</h1>
<p>${esc(t('notFoundText', 'en'))}</p>
<p lang="es"><strong>${esc(t('notFoundTitle', 'es'))}.</strong> ${esc(t('notFoundText', 'es'))}</p>
<p><a class="button" href="/">${esc(t('openApp', 'en'))}</a></p>
<p><a href="${hubPath('en')}">${esc(t('hubHeading', 'en'))}</a> · <a href="${hubPath('es')}" lang="es">${esc(t('hubHeading', 'es'))}</a></p>
</main>
${siteFooter('en')}`
}

export function sitemap(library: Library, today: string): string {
  const entry = (loc: string, lastmod: string, alternates: Partial<Record<Lang, string>>) => {
    const links = Object.entries(alternates).map(([lang, path]) => `<xhtml:link rel="alternate" hreflang="${lang}" href="${SITE}${path}"/>`)
    if (alternates.en) links.push(`<xhtml:link rel="alternate" hreflang="x-default" href="${SITE}${alternates.en}"/>`)
    return `<url><loc>${SITE}${loc}</loc><lastmod>${lastmod}</lastmod>${links.join('')}</url>`
  }
  const latest = library.articles.reduce((max, a) => (a.updated > max ? a.updated : max), '0000-00-00')
  const urls = [
    `<url><loc>${SITE}/</loc><lastmod>${today}</lastmod></url>`,
    ...(['en', 'es'] as const).map((lang) => entry(hubPath(lang), latest, { en: hubPath('en'), es: hubPath('es') })),
    ...library.articles.map((a) => {
      const en = library.get(a.id, 'en')
      const es = library.get(a.id, 'es')
      return entry(articlePath(a), a.updated, { ...(en ? { en: articlePath(en) } : {}), ...(es ? { es: articlePath(es) } : {}) })
    }),
  ]
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${urls.join('\n')}
</urlset>
`
}

export const robots = () => `User-agent: *
Allow: /

Sitemap: ${SITE}/sitemap.xml
`
