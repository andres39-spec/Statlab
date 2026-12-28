//! The static pages around the Learn articles: each article page, the hubs (/learn/ and
//! /es/aprende/), the 404 page, sitemap.xml and robots.txt. Plain strings of HTML and XML, built
//! at build time. A translation of v1's `src/site/pages.ts`.

use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_report::examples::menus::{MENUS, MenuEntry, MenuLeaf};
use statlab_report::i18n::Localized;
use statlab_report::writers::intl::{DateStyle, format_date};

use crate::articles::{Article, Library, SITE, article_path, category_name, hub_path};
use crate::learning::Lessons;
use crate::learning::pages::{after_article, exercise_page_path, hub_links, path_page_path, paths_path, practice_path};
use crate::markdown::{Faq, RenderOptions, render_article};
use crate::{Lang, escape_html as esc};

/// The pages' words, by v1's key.
fn words(key: &str) -> Localized {
    let (en, es) = match key {
        "learn" => ("Learn", "Aprende"),
        "openApp" => ("Open StatLab", "Abrir StatLab"),
        "otherLang" => ("Español", "English"),
        "skip" => ("Skip to content", "Saltar al contenido"),
        "site" => ("Site", "Sitio"),
        "breadcrumb" => ("Breadcrumb", "Ruta de navegación"),
        "updated" => ("Updated", "Actualizado"),
        "inStatLab" => ("In StatLab", "En StatLab"),
        "available" => ("Available now", "Disponible"),
        "coming" => ("Coming in phase {phase}", "Llega en la fase {phase}"),
        "later" => ("Planned for a later release", "Planeado para una versión posterior"),
        "boxReady" => (
            "StatLab is free and runs in your browser, with nothing to install. Your data never leaves your computer.",
            "StatLab es gratuito y corre en tu navegador, sin instalar nada. Tus datos nunca salen de tu computadora.",
        ),
        "boxPlanned" => (
            "This tool is on StatLab’s public build plan. StatLab is free, runs in your browser and keeps your data on your computer.",
            "Esta herramienta está en el plan de construcción público de StatLab. StatLab es gratuito, corre en tu navegador y mantiene tus datos en tu computadora.",
        ),
        "related" => ("Related articles", "Artículos relacionados"),
        "ctaTitle" => ("Try it with your own data", "Pruébalo con tus propios datos"),
        "ctaText" => (
            "StatLab SPC is free, open-source statistics for engineers. It runs in your browser, works offline, and never uploads your data.",
            "StatLab SPC es estadística gratuita y de código abierto para ingenieros. Corre en tu navegador, funciona sin conexión y nunca sube tus datos.",
        ),
        "footer" => (
            "StatLab SPC: free, open-source statistics for engineers, in your browser, written in Rust.",
            "StatLab SPC: estadística gratuita y de código abierto para ingenieros, en tu navegador, escrita en Rust.",
        ),
        "source" => ("Source code", "Código fuente"),
        "licenses" => ("Open-source licenses", "Licencias de código abierto"),
        "disclaimer" => (
            "These articles are general education, not professional advice. Examples use invented data. StatLab is provided as is, without warranty, and is not affiliated with any software company or standards body; product names are trademarks of their owners.",
            "Estos artículos son material educativo general, no asesoría profesional. Los ejemplos usan datos inventados. StatLab se ofrece tal cual, sin garantía, y no está afiliado a ninguna empresa de software ni organismo de normalización; los nombres de productos son marcas de sus titulares.",
        ),
        "hubTitle" => (
            "Learn statistics for engineers: SPC, capability, DOE and more",
            "Aprende estadística para ingenieros: CEP, capacidad, DOE y más",
        ),
        "hubHeading" => ("Learn statistics for engineering", "Aprende estadística para ingeniería"),
        "hubDescription" => (
            "Plain-language guides to statistical process control, control charts, capability, measurement systems, hypothesis tests, regression and design of experiments, with worked examples.",
            "Guías en lenguaje claro de control estadístico de procesos, gráficas de control, capacidad, sistemas de medición, pruebas de hipótesis, regresión y diseño de experimentos, con ejemplos resueltos.",
        ),
        "hubIntro" => (
            "Every guide explains when to use a method, how it works, a worked example from a plant or lab, how to read the results and the mistakes to avoid. Each one links to the StatLab tool that does the math for you.",
            "Cada guía explica cuándo usar un método, cómo funciona, un ejemplo resuelto de una planta o un laboratorio, cómo interpretar los resultados y los errores que hay que evitar. Cada una enlaza a la herramienta de StatLab que hace las cuentas por ti.",
        ),
        "topics" => ("Topics", "Temas"),
        "articles" => ("{count} articles", "{count} artículos"),
        "notFoundTitle" => ("Page not found", "Página no encontrada"),
        "notFoundText" => (
            "There is no page at this address. It may have moved, or the link may have a typo.",
            "No hay ninguna página en esta dirección. Puede haberse movido, o el enlace puede tener un error.",
        ),
        _ => unreachable!("no word {key}"),
    };
    Localized { en, es }
}

/// A word with its `{name}` placeholders filled; one without a value stays as it is.
fn t(key: &str, lang: Lang, values: &[(&str, &str)]) -> String {
    let text = words(key).get(lang.into());
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let name_len = after.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
        if name_len > 0 && after[name_len..].starts_with('}') {
            let name = &after[..name_len];
            match values.iter().find(|(n, _)| *n == name) {
                Some((_, value)) => out.push_str(value),
                None => out.push_str(&format!("{{{name}}}")),
            }
            rest = &after[name_len + 1..];
        } else {
            out.push('{');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn tw(key: &str, lang: Lang) -> String {
    t(key, lang, &[])
}

fn locale(lang: Lang) -> &'static str {
    lang.pick("en_US", "es_MX")
}

const REPO: &str = "https://github.com/andres39-spec/Statlab";

/// JSON for a <script> element: `</` cannot end the script early.
fn json_ld(data: &Js) -> String {
    format!("<script type=\"application/ld+json\">{}</script>", json::stringify(data).replace('<', "\\u003c"))
}

pub(crate) fn obj(entries: Vec<(&str, Js)>) -> Js {
    Js::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

pub(crate) fn s(text: impl Into<String>) -> Js {
    Js::String(text.into())
}

/// A YYYY-MM-DD date as `Intl.DateTimeFormat` writes it in UTC with `dateStyle: 'long'`.
fn long_date(date: &str, lang: Lang) -> String {
    let part = |range: std::ops::Range<usize>| date.get(range).map_or(f64::NAN, js::number);
    let time = js::date_utc(part(0..4), part(5..7) - 1.0, part(8..10)).unwrap_or(f64::NAN);
    format_date(time, 0.0, lang.into(), DateStyle::Long)
}

// ---- Menu paths for the "In StatLab" box --------------------------------------------------------

/// The menus' path to a tool, by its dotted id, and the tool.
fn tool_info(id: &str) -> Option<(Vec<Localized>, MenuLeaf)> {
    fn walk(entries: &[MenuEntry], prefix: &str, path: &[Localized], id: &str) -> Option<(Vec<Localized>, MenuLeaf)> {
        for entry in entries {
            let (entry_id, label) = match entry {
                MenuEntry::Separator => continue,
                MenuEntry::Leaf(leaf) => (leaf.id, leaf.label),
                MenuEntry::Submenu(menu) => (menu.id, menu.label),
            };
            let full = if prefix.is_empty() { entry_id.to_owned() } else { format!("{prefix}.{entry_id}") };
            let mut here = path.to_vec();
            here.push(label);
            match entry {
                MenuEntry::Leaf(leaf) if full == id => return Some((here, *leaf)),
                MenuEntry::Submenu(menu) => {
                    if let Some(found) = walk(menu.children, &full, &here, id) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }
    walk(MENUS, "", &[], id)
}

/// A command's menu path in words, such as Stat › Quality Tools › Pareto chart.
pub(crate) fn menu_path(id: &str, lang: Lang) -> Option<String> {
    tool_info(id).map(|(path, _)| path_words(&path, lang))
}

fn path_words(path: &[Localized], lang: Lang) -> String {
    path.iter().map(|part| part.get(lang.into()).strip_suffix('…').unwrap_or(part.get(lang.into()))).collect::<Vec<_>>().join(" › ")
}

fn tool_box(article: &Article) -> String {
    if article.tools.is_empty() {
        return String::new();
    }
    let infos: Vec<(Vec<Localized>, MenuLeaf)> = article.tools.iter().filter_map(|id| tool_info(id)).collect();
    tool_box_of(&infos, article.lang)
}

/// Where each tool is in the menus, and the phase that brings one still to be built.
fn tool_box_of(infos: &[(Vec<Localized>, MenuLeaf)], lang: Lang) -> String {
    let items: String = infos
        .iter()
        .map(|(path, leaf)| {
            let label = path_words(path, lang);
            let status = match leaf.phase {
                Some(phase) => format!(
                    "<span class=\"badge\">{}</span>",
                    esc(&if phase == "Later" { tw("later", lang) } else { t("coming", lang, &[("phase", phase)]) })
                ),
                None => format!("<span class=\"badge badge--ready\">{}</span>", esc(&tw("available", lang))),
            };
            format!("<li><span class=\"menu-path\">{}</span> {status}</li>", esc(&label))
        })
        .collect();
    let ready = infos.iter().any(|(_, leaf)| leaf.phase.is_none());
    format!(
        "<aside class=\"toolbox\" aria-labelledby=\"toolbox-title\">\n<h2 id=\"toolbox-title\">{}</h2>\n<ul>{items}</ul>\n<p>{}</p>\n<a class=\"button\" href=\"/\">{}</a>\n</aside>",
        esc(&tw("inStatLab", lang)),
        esc(&tw(if ready { "boxReady" } else { "boxPlanned" }, lang)),
        esc(&tw("openApp", lang))
    )
}

// ---- Shared page parts --------------------------------------------------------------------------

pub(crate) struct Head<'a> {
    pub lang: Lang,
    pub title: String,
    pub description: String,
    pub path: String,
    /// The same page in each language, for hreflang.
    pub alternates: Option<(String, String)>,
    pub article: bool,
    pub css: &'a str,
    pub structured: Vec<Js>,
    pub noindex: bool,
    /// A module script the page loads, such as the interactive demos'.
    pub script: Option<&'a str>,
}

pub(crate) fn head(h: Head) -> String {
    let url = format!("{SITE}{}", h.path);
    let alternates = match &h.alternates {
        Some((en, es)) => [
            format!("<link rel=\"alternate\" hreflang=\"en\" href=\"{SITE}{en}\">"),
            format!("<link rel=\"alternate\" hreflang=\"es\" href=\"{SITE}{es}\">"),
            format!("<link rel=\"alternate\" hreflang=\"x-default\" href=\"{SITE}{en}\">"),
        ]
        .join("\n"),
        None => String::new(),
    };
    let other = h.lang.other();
    let robots = if h.noindex {
        "<meta name=\"robots\" content=\"noindex\">".to_owned()
    } else {
        format!("<link rel=\"canonical\" href=\"{url}\">")
    };
    let script = h.script.map_or(String::new(), |script| format!("\n<script type=\"module\" src=\"{}\"></script>", esc(script)));
    let structured = h.structured.iter().map(json_ld).collect::<Vec<_>>().join("\n");
    format!(
        "<!doctype html>
<html lang=\"{lang}\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{title}</title>
<meta name=\"description\" content=\"{description}\">
{robots}
{alternates}
<meta name=\"theme-color\" content=\"#f7f8fa\" media=\"(prefers-color-scheme: light)\">
<meta name=\"theme-color\" content=\"#14161a\" media=\"(prefers-color-scheme: dark)\">
<link rel=\"icon\" href=\"/favicon.ico\" sizes=\"any\">
<link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">
<meta property=\"og:type\" content=\"{og_type}\">
<meta property=\"og:site_name\" content=\"StatLab SPC\">
<meta property=\"og:url\" content=\"{url}\">
<meta property=\"og:title\" content=\"{title}\">
<meta property=\"og:description\" content=\"{description}\">
<meta property=\"og:image\" content=\"{SITE}/og-image.jpg\">
<meta property=\"og:image:width\" content=\"1200\">
<meta property=\"og:image:height\" content=\"630\">
<meta property=\"og:image:alt\" content=\"StatLab SPC: free, open-source statistics for engineers\">
<meta property=\"og:locale\" content=\"{locale}\">
<meta property=\"og:locale:alternate\" content=\"{other_locale}\">
<meta name=\"twitter:card\" content=\"summary_large_image\">
<link rel=\"stylesheet\" href=\"{css}\">{script}
{structured}
</head>",
        lang = h.lang.code(),
        title = esc(&h.title),
        description = esc(&h.description),
        og_type = if h.article { "article" } else { "website" },
        locale = locale(h.lang),
        other_locale = locale(other),
        css = h.css,
    )
}

pub(crate) fn site_header(lang: Lang, other_lang_path: &str) -> String {
    let other = lang.other();
    format!(
        "<a class=\"skip\" href=\"#main\">{}</a>
<header class=\"site-header\">
<a class=\"brand\" href=\"/\"><img src=\"/favicon.svg\" alt=\"\" width=\"28\" height=\"28\"><span class=\"brand__name\">StatLab</span><span class=\"brand__edition\">SPC</span></a>
<nav class=\"site-nav\" aria-label=\"{}\">
<a href=\"{}\">{}</a>
<a href=\"{other_lang_path}\" hreflang=\"{other}\" lang=\"{other}\">{}</a>
<a class=\"button\" href=\"/\">{}</a>
</nav>
</header>",
        esc(&tw("skip", lang)),
        esc(&tw("site", lang)),
        hub_path(lang),
        esc(&tw("learn", lang)),
        esc(&tw("otherLang", lang)),
        esc(&tw("openApp", lang)),
        other = other.code(),
    )
}

pub(crate) fn site_footer(lang: Lang) -> String {
    format!(
        "<footer class=\"site-footer\">
<p>{}</p>
<p><a href=\"/\">{}</a> · <a href=\"{}\">{}</a> · <a href=\"{REPO}\" rel=\"noopener\">{}</a> · <a href=\"/licenses/\">{}</a></p>
<p class=\"site-footer__note\">{}</p>
</footer>
</body>
</html>
",
        esc(&tw("footer", lang)),
        esc(&tw("openApp", lang)),
        hub_path(lang),
        esc(&tw("learn", lang)),
        esc(&tw("source", lang)),
        esc(&tw("licenses", lang)),
        esc(&tw("disclaimer", lang)),
    )
}

pub(crate) fn organization() -> Js {
    obj(vec![
        ("@type", s("Organization")),
        ("name", s("StatLab")),
        ("url", s(format!("{SITE}/"))),
        ("logo", s(format!("{SITE}/icon-512.png"))),
    ])
}

fn list_item(position: f64, name: &str, item: String) -> Js {
    obj(vec![("@type", s("ListItem")), ("position", Js::Number(position)), ("name", s(name)), ("item", s(item))])
}

/// A page's trail as schema.org's BreadcrumbList: names and paths after the site itself.
pub(crate) fn json_ld_breadcrumbs(trail: &[(String, String)]) -> Js {
    let mut items = vec![list_item(1.0, "StatLab", format!("{SITE}/"))];
    items.extend(trail.iter().enumerate().map(|(i, (name, path))| list_item(i as f64 + 2.0, name, format!("{SITE}{path}"))));
    obj(vec![("@context", s("https://schema.org")), ("@type", s("BreadcrumbList")), ("itemListElement", Js::Array(items))])
}

// ---- Article pages ------------------------------------------------------------------------------

fn faq_data(faq: &[Faq]) -> Js {
    obj(vec![
        ("@context", s("https://schema.org")),
        ("@type", s("FAQPage")),
        (
            "mainEntity",
            Js::Array(
                faq.iter()
                    .map(|item| {
                        obj(vec![
                            ("@type", s("Question")),
                            ("name", s(item.question.as_str())),
                            ("acceptedAnswer", obj(vec![("@type", s("Answer")), ("text", s(item.answer.as_str()))])),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

/// `title.split(':')[0]`.
pub(crate) fn short_title(title: &str) -> String {
    title.split(':').next().unwrap_or("").to_owned()
}

/// Renders one article, with its broken links and charts in the problems. `demo_script` is the URL
/// of the script behind the interactive demos and the quizzes, loaded only by pages that have one.
pub fn article_page(
    article: &Article,
    library: &Library,
    lessons: &Lessons,
    css: &str,
    demo_script: Option<&str>,
) -> (String, Vec<String>) {
    let lang = article.lang;
    let other = library.get(&article.id, lang.other());
    let resolve = |id: &str| library.get(id, lang).map(article_path);
    let title_of = |id: &str| library.get(id, lang).map(|a| short_title(&a.title));
    let rendered = render_article(&article.body, &RenderOptions { lang, resolve: &resolve, title_of: &title_of });
    let path = article_path(article);
    let after = after_article(article, lessons);
    let category = category_name(&article.category, lang);
    let related: Vec<&Article> = article.related.iter().filter_map(|id| library.get(id, lang)).collect();
    let mut structured = vec![
        obj(vec![
            ("@context", s("https://schema.org")),
            ("@type", s("Article")),
            ("headline", s(article.title.as_str())),
            ("description", s(article.description.as_str())),
            ("inLanguage", s(lang.code())),
            ("datePublished", s(article.updated.as_str())),
            ("dateModified", s(article.updated.as_str())),
            ("mainEntityOfPage", s(format!("{SITE}{path}"))),
            ("image", s(format!("{SITE}/og-image.jpg"))),
            ("author", organization()),
            ("publisher", organization()),
            ("articleSection", s(category)),
        ]),
        obj(vec![
            ("@context", s("https://schema.org")),
            ("@type", s("BreadcrumbList")),
            (
                "itemListElement",
                Js::Array(vec![
                    list_item(1.0, "StatLab", format!("{SITE}/")),
                    list_item(2.0, &tw("learn", lang), format!("{SITE}{}", hub_path(lang))),
                    list_item(3.0, &article.title, format!("{SITE}{path}")),
                ]),
            ),
        ]),
    ];
    if !rendered.faq.is_empty() {
        structured.push(faq_data(&rendered.faq));
    }

    let related_list = if related.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"related\" aria-labelledby=\"related-title\">\n<h2 id=\"related-title\">{}</h2>\n<ul class=\"cards\">{}</ul>\n</section>",
            esc(&tw("related", lang)),
            related
                .iter()
                .map(|r| format!("<li><a href=\"{}\">{}</a><p>{}</p></li>", article_path(r), esc(&r.title), esc(&r.description)))
                .collect::<String>()
        )
    };

    let alternates = other.map(|other| {
        let (en, es) = if lang == Lang::En { (article, other) } else { (other, article) };
        (article_path(en), article_path(es))
    });
    let page_head = head(Head {
        lang,
        title: format!("{} | StatLab", article.title),
        description: article.description.clone(),
        path: path.clone(),
        alternates,
        article: true,
        css,
        structured,
        noindex: false,
        script: if rendered.demos > 0 || after.contains("data-quiz=") || after.contains("data-score=") { demo_script } else { None },
    });
    let other_path = other.map_or_else(|| hub_path(lang.other()).to_owned(), article_path);
    let html = format!(
        "{page_head}
<body>
{header}
<main id=\"main\" class=\"page\">
<nav class=\"crumbs\" aria-label=\"{breadcrumb}\"><ol><li><a href=\"{hub}\">{learn}</a></li><li><a href=\"{hub}#{category_id}\">{category}</a></li></ol></nav>
<article class=\"article\">
<header class=\"article__header\">
<h1>{title}</h1>
<p class=\"meta\">{updated} <time datetime=\"{date}\">{long_date}</time></p>
</header>
{tool_box}
<div class=\"prose\">
{body}
</div>
</article>
{after}{related_list}
<section class=\"cta\" aria-labelledby=\"cta-title\">
<h2 id=\"cta-title\">{cta_title}</h2>
<p>{cta_text}</p>
<a class=\"button button--large\" href=\"/\">{open_app}</a>
</section>
</main>
{footer}",
        header = site_header(lang, &other_path),
        breadcrumb = esc(&tw("breadcrumb", lang)),
        hub = hub_path(lang),
        learn = esc(&tw("learn", lang)),
        category_id = article.category,
        category = esc(category),
        title = esc(&article.title),
        updated = esc(&tw("updated", lang)),
        date = article.updated,
        long_date = esc(&long_date(&article.updated, lang)),
        tool_box = tool_box(article),
        body = rendered.html,
        cta_title = esc(&tw("ctaTitle", lang)),
        cta_text = esc(&tw("ctaText", lang)),
        open_app = esc(&tw("openApp", lang)),
        footer = site_footer(lang),
    );
    let problems = rendered.problems.iter().map(|problem| format!("{}/{}: {problem}", lang.code(), article.id)).collect();
    (html, problems)
}

// ---- Hubs, 404, sitemap, robots -----------------------------------------------------------------

pub fn hub_page(lang: Lang, library: &Library, lessons: &Lessons, css: &str) -> String {
    let articles = library.in_lang(lang);
    let mut groups: Vec<(&str, Vec<&Article>)> = Vec::new();
    for a in &articles {
        match groups.iter_mut().find(|(c, _)| *c == a.category) {
            Some((_, list)) => list.push(a),
            None => groups.push((&a.category, vec![a])),
        }
    }
    let toc: String = groups.iter().map(|(c, _)| format!("<li><a href=\"#{c}\">{}</a></li>", esc(category_name(c, lang)))).collect();
    let sections = groups
        .iter()
        .map(|(c, list)| {
            format!(
                "<section class=\"hub-section\" aria-labelledby=\"{c}\">\n<h2 id=\"{c}\">{}</h2>\n<ul class=\"cards\">{}</ul>\n</section>",
                esc(category_name(c, lang)),
                list.iter()
                    .map(|a| format!("<li><a href=\"{}\">{}</a><p>{}</p></li>", article_path(a), esc(&a.title), esc(&a.description)))
                    .collect::<String>()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let path = hub_path(lang);
    let structured = vec![
        obj(vec![
            ("@context", s("https://schema.org")),
            ("@type", s("CollectionPage")),
            ("name", s(tw("hubHeading", lang))),
            ("description", s(tw("hubDescription", lang))),
            ("url", s(format!("{SITE}{path}"))),
            ("inLanguage", s(lang.code())),
            ("publisher", organization()),
        ]),
        obj(vec![
            ("@context", s("https://schema.org")),
            ("@type", s("BreadcrumbList")),
            (
                "itemListElement",
                Js::Array(vec![list_item(1.0, "StatLab", format!("{SITE}/")), list_item(2.0, &tw("learn", lang), format!("{SITE}{path}"))]),
            ),
        ]),
    ];
    let page_head = head(Head {
        lang,
        title: format!("{} | StatLab", tw("hubTitle", lang)),
        description: tw("hubDescription", lang),
        path: path.to_owned(),
        alternates: Some((hub_path(Lang::En).to_owned(), hub_path(Lang::Es).to_owned())),
        article: false,
        css,
        structured,
        noindex: false,
        script: None,
    });
    format!(
        "{page_head}
<body>
{header}
<main id=\"main\" class=\"page page--wide\">
<header class=\"hub-header\">
<h1>{heading}</h1>
<p class=\"lede\">{intro}</p>
<p class=\"meta\">{count}</p>
</header>
{follow}<nav class=\"hub-toc\" aria-labelledby=\"toc-title\"><h2 id=\"toc-title\" class=\"sr-only\">{topics}</h2><ul>{toc}</ul></nav>
{sections}
</main>
{footer}",
        header = site_header(lang, hub_path(lang.other())),
        heading = esc(&tw("hubHeading", lang)),
        intro = esc(&tw("hubIntro", lang)),
        follow = hub_links(lessons, lang),
        count = esc(&t("articles", lang, &[("count", &articles.len().to_string())])),
        topics = esc(&tw("topics", lang)),
        footer = site_footer(lang),
    )
}

pub fn not_found_page(css: &str) -> String {
    let en = Lang::En;
    let page_head = head(Head {
        lang: en,
        title: "Page not found | StatLab".to_owned(),
        description: tw("notFoundText", en),
        path: "/404.html".to_owned(),
        alternates: None,
        article: false,
        css,
        structured: Vec::new(),
        noindex: true,
        script: None,
    });
    format!(
        "{page_head}
<body>
{header}
<main id=\"main\" class=\"page\">
<h1>{title}</h1>
<p>{text}</p>
<p lang=\"es\"><strong>{title_es}.</strong> {text_es}</p>
<p><a class=\"button\" href=\"/\">{open_app}</a></p>
<p><a href=\"{hub_en}\">{heading}</a> · <a href=\"{hub_es}\" lang=\"es\">{heading_es}</a></p>
</main>
{footer}",
        header = site_header(en, hub_path(Lang::Es)),
        title = esc(&tw("notFoundTitle", en)),
        text = esc(&tw("notFoundText", en)),
        title_es = esc(&tw("notFoundTitle", Lang::Es)),
        text_es = esc(&tw("notFoundText", Lang::Es)),
        open_app = esc(&tw("openApp", en)),
        hub_en = hub_path(en),
        hub_es = hub_path(Lang::Es),
        heading = esc(&tw("hubHeading", en)),
        heading_es = esc(&tw("hubHeading", Lang::Es)),
        footer = site_footer(en),
    )
}

pub fn sitemap(library: &Library, lessons: &Lessons, today: &str) -> String {
    let entry = |loc: &str, lastmod: &str, en: Option<String>, es: Option<String>| {
        let mut links = Vec::new();
        if let Some(en) = &en {
            links.push(format!("<xhtml:link rel=\"alternate\" hreflang=\"en\" href=\"{SITE}{en}\"/>"));
        }
        if let Some(es) = &es {
            links.push(format!("<xhtml:link rel=\"alternate\" hreflang=\"es\" href=\"{SITE}{es}\"/>"));
        }
        if let Some(en) = &en {
            links.push(format!("<xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{SITE}{en}\"/>"));
        }
        let lastmod = if lastmod.is_empty() { String::new() } else { format!("<lastmod>{lastmod}</lastmod>") };
        format!("<url><loc>{SITE}{loc}</loc>{lastmod}{}</url>", links.concat())
    };
    let latest = library.articles.iter().fold("0000-00-00", |max, a| if a.updated.as_str() > max { a.updated.as_str() } else { max });
    let mut urls = vec![format!("<url><loc>{SITE}/</loc><lastmod>{today}</lastmod></url>")];
    for lang in [Lang::En, Lang::Es] {
        urls.push(entry(hub_path(lang), latest, Some(hub_path(Lang::En).to_owned()), Some(hub_path(Lang::Es).to_owned())));
    }
    for a in &library.articles {
        let en = library.get(&a.id, Lang::En).map(article_path);
        let es = library.get(&a.id, Lang::Es).map(article_path);
        urls.push(entry(&article_path(a), &a.updated, en, es));
    }
    // The paths and the exercises, which carry no date of their own.
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut pair = |of: &dyn Fn(Lang) -> String| pairs.push((of(Lang::En), of(Lang::Es)));
    if !lessons.paths.is_empty() {
        pair(&paths_path);
        lessons.paths.iter().for_each(|path| pair(&|lang| path_page_path(path, lang)));
    }
    if !lessons.exercises.is_empty() {
        pair(&practice_path);
        lessons.exercises.iter().for_each(|exercise| pair(&|lang| exercise_page_path(exercise, lang)));
    }
    for (en, es) in pairs {
        for own in [&en, &es] {
            urls.push(entry(own, "", Some(en.clone()), Some(es.clone())));
        }
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n{}\n</urlset>\n",
        urls.join("\n")
    )
}

pub fn robots() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_placeholders_as_v1() {
        assert_eq!(t("coming", Lang::En, &[("phase", "P2")]), "Coming in phase P2");
        assert_eq!(t("coming", Lang::Es, &[]), "Llega en la fase {phase}");
        assert_eq!(long_date("2026-12-01", Lang::En), "December 1, 2026");
        assert_eq!(long_date("2026-12-01", Lang::Es), "1 de diciembre de 2026");
    }

    /// Since P12 every command of the menus is built, so one still to come is made up here.
    #[test]
    fn a_tool_still_to_be_built_names_its_phase() {
        let label = |en, es| Localized { en, es };
        let made_up = |phase| MenuLeaf { id: "made-up", label: label("Made up", "Inventado"), phase, shortcut: None };
        let path = vec![label("Stat", "Estadísticas"), label("Made up…", "Inventado…")];
        let planned = [(path.clone(), made_up(Some("P99")))];
        let en = tool_box_of(&planned, Lang::En);
        assert!(en.contains("Stat › Made up</span> <span class=\"badge\">Coming in phase P99</span>"), "{en}");
        assert!(tool_box_of(&planned, Lang::Es).contains("Llega en la fase P99"));
        assert!(tool_box_of(&[(path, made_up(None))], Lang::En).contains("Available now"));
    }

    #[test]
    fn finds_a_tool_by_its_menu_path() {
        let (path, leaf) = tool_info("graph.histogram").unwrap();
        assert_eq!(path.iter().map(|p| p.en).collect::<Vec<_>>(), ["Graph", "Histogram…"]);
        assert_eq!(leaf.phase, None);
        assert!(tool_info("graph.nothing").is_none());
    }
}
