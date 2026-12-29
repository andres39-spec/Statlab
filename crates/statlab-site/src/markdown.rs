//! Turns an article's Markdown into HTML: learn: and app: links, ```formula, ```chart, ```demo,
//! ```constants and ```glossary blocks, heading anchors, scrollable tables, and the FAQ that search
//! engines read as structured data. A translation of v1's `src/site/markdown.ts`, on pulldown-cmark
//! instead of marked: the HTML is written here, element by element, as marked's renderer writes it
//! (its escapes, its `<br>` and `<hr>`), so the anchors made from a heading's HTML are v1's.
//!
//! Where it differs from v1: pulldown-cmark follows CommonMark where marked has its own rules (a
//! tight list item's line break, an entity it does not know), which changes white space between
//! elements but not what the page shows, and an entity in the text is written as its character.

use std::collections::HashMap;
use std::ops::Range;

use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};
use statlab_data::js;
use statlab_report::writers::normalize::nfd;

use crate::charts::{ChartError, render_chart};
use crate::demos::{DemoError, render_demo};
use crate::reference::{ReferenceBlockError, render_constants, render_glossary};
use crate::{Lang, escape_html};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Faq {
    pub question: String,
    pub answer: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedArticle {
    pub html: String,
    pub faq: Vec<Faq>,
    /// Article ids linked with learn:, in order of first use.
    pub links: Vec<String>,
    /// Broken links and charts, one line each; the page still renders without them.
    pub problems: Vec<String>,
    /// How many interactive demos the page has (the page loads their script only when it has one).
    pub demos: usize,
}

pub struct RenderOptions<'a> {
    pub lang: Lang,
    /// The page address of an article id in this language, or None if there is none.
    pub resolve: &'a dyn Fn(&str) -> Option<String>,
    /// An article's short title in this language, for links that name it.
    pub title_of: &'a dyn Fn(&str) -> Option<String>,
}

/// `/^(frequently asked questions|preguntas frecuentes)$/i`.
fn is_faq_heading(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower == "frequently asked questions" || lower == "preguntas frecuentes"
}

/// marked's `escape` of text: &, <, >, " and '.
fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// "Cómo funciona" → "como-funciona".
pub fn anchor_for(text: &str) -> String {
    let lower: String = nfd(text).chars().filter(|c| !('\u{300}'..='\u{36F}').contains(c)).collect::<String>().to_lowercase();
    // Tags: /<[^>]*>/g
    let mut untagged = String::with_capacity(lower.len());
    let mut rest = lower.as_str();
    while let Some(at) = rest.find('<') {
        untagged.push_str(&rest[..at]);
        match rest[at..].find('>') {
            Some(close) => rest = &rest[at + close + 1..],
            None => {
                untagged.push_str(&rest[at..]);
                rest = "";
            }
        }
    }
    untagged.push_str(rest);
    // Entities: /&[a-z]+;|&#\d+;/g
    let chars: Vec<char> = untagged.chars().collect();
    let mut plain = String::with_capacity(untagged.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            let numeric = chars.get(i + 1) == Some(&'#');
            let start = if numeric { i + 2 } else { i + 1 };
            let end = start
                + chars[start.min(chars.len())..]
                    .iter()
                    .take_while(|c| if numeric { c.is_ascii_digit() } else { c.is_ascii_lowercase() })
                    .count();
            if end > start && chars.get(end) == Some(&';') {
                i = end + 1;
                continue;
            }
        }
        plain.push(chars[i]);
        i += 1;
    }
    // /[^a-z0-9]+/g → "-", then the dashes at either end go.
    let mut slug = String::with_capacity(plain.len());
    let mut dash = false;
    for c in plain.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
            dash = false;
        } else if !dash {
            slug.push('-');
            dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() { "section".to_owned() } else { slug.to_owned() }
}

const BLOCK_TAGS: [&str; 16] =
    ["p", "li", "ul", "ol", "br", "div", "tr", "td", "th", "table", "thead", "tbody", "blockquote", "pre", "figure", "figcaption"];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The text of some HTML, for the FAQ's structured data.
fn text_of(html: &str) -> String {
    // Block tags become spaces and other tags go.
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let tag = &rest[at..];
        let Some(close) = tag.find('>') else {
            out.push_str(tag);
            rest = "";
            break;
        };
        let name_start = if tag[1..].starts_with('/') { 2 } else { 1 };
        let name: String = tag[name_start..].chars().take_while(|c| is_word(*c)).collect();
        let heading = name.len() == 2 && name.starts_with('h') && name.as_bytes()[1].is_ascii_digit();
        if heading || BLOCK_TAGS.contains(&name.as_str()) {
            out.push(' ');
        }
        rest = &tag[close + 1..];
    }
    out.push_str(rest);
    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    let mut spaced = String::with_capacity(decoded.len());
    let mut space = false;
    for c in decoded.chars() {
        if js::is_space(c) {
            if !space {
                spaced.push(' ');
            }
            space = true;
        } else {
            spaced.push(c);
            space = false;
        }
    }
    js::trim(&spaced).to_owned()
}

fn align(alignment: Option<&Alignment>) -> &'static str {
    match alignment {
        Some(Alignment::Left) => " style=\"text-align:left\"",
        Some(Alignment::Center) => " style=\"text-align:center\"",
        Some(Alignment::Right) => " style=\"text-align:right\"",
        _ => "",
    }
}

/// Where the Start at `start` ends: the index of its matching End.
fn end_of(events: &[Event], start: usize) -> usize {
    let mut depth = 0usize;
    for (i, event) in events.iter().enumerate().skip(start) {
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    events.len() - 1
}

/// The text of a range of inline events.
fn plain_text(events: &[Event]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Text(text) | Event::Code(text) => Some(text.as_ref()),
            _ => None,
        })
        .collect()
}

/// What an orange point on a control chart means, below the chart.
fn pattern_key(lang: Lang) -> String {
    format!(
        "<ul class=\"demo__key\"><li><span class=\"demo__dot demo__dot--pattern\" aria-hidden=\"true\"></span>{}</li></ul>",
        lang.pick(
            "Orange: inside the limits, but the point where an unlikely pattern shows. The number is the special-cause test that finds it. Only a point past a limit is red.",
            "Naranja: dentro de los límites, pero es el punto donde se nota un patrón poco probable. El número es la prueba de causas especiales que lo detecta. Solo un punto fuera de un límite es rojo.",
        )
    )
}

struct Renderer<'a> {
    options: &'a RenderOptions<'a>,
    problems: Vec<String>,
    links: Vec<String>,
    anchors: HashMap<String, usize>,
    charts: usize,
    /// Whether the article has said what an orange point means.
    pattern_key: bool,
    demo_blocks: usize,
    demos: usize,
}

impl Renderer<'_> {
    fn render(&mut self, events: &[Event], range: Range<usize>) -> String {
        let mut out = String::new();
        let mut i = range.start;
        while i < range.end {
            match &events[i] {
                Event::Start(Tag::Heading { level, .. }) => {
                    let end = end_of(events, i);
                    out.push_str(&self.heading(*level, events, i + 1..end));
                    i = end;
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    let end = end_of(events, i);
                    let mut text = plain_text(&events[i + 1..end]);
                    let lang = match kind {
                        CodeBlockKind::Fenced(info) => {
                            // marked drops the last line break, unless the block ends in a blank line.
                            if text.ends_with('\n') && !text.ends_with("\n\n") && text != "\n" {
                                text.pop();
                            }
                            Some(js::trim(info).to_owned())
                        }
                        CodeBlockKind::Indented => {
                            while text.ends_with('\n') {
                                text.pop();
                            }
                            None
                        }
                    };
                    out.push_str(&self.code(&text, lang.as_deref()));
                    i = end;
                }
                Event::Start(Tag::Link { link_type, dest_url, title, .. }) => {
                    let end = end_of(events, i);
                    let inner = self.render(events, i + 1..end);
                    let href = if *link_type == LinkType::Email { format!("mailto:{dest_url}") } else { dest_url.to_string() };
                    out.push_str(&self.link(&href, title, &inner));
                    i = end;
                }
                Event::Start(Tag::Image { dest_url, title, .. }) => {
                    let end = end_of(events, i);
                    let alt = escape_text(&plain_text(&events[i + 1..end]));
                    let title = if title.is_empty() { String::new() } else { format!(" title=\"{}\"", escape_text(title)) };
                    out.push_str(&format!("<img src=\"{}\" alt=\"{alt}\"{title}>", escape_text(dest_url)));
                    i = end;
                }
                Event::Start(Tag::Table(alignments)) => {
                    let end = end_of(events, i);
                    out.push_str(&self.table(alignments, events, i + 1..end));
                    i = end;
                }
                Event::Start(Tag::Paragraph) => out.push_str("<p>"),
                Event::End(TagEnd::Paragraph) => out.push_str("</p>\n"),
                Event::Start(Tag::BlockQuote(_)) => out.push_str("<blockquote>\n"),
                Event::End(TagEnd::BlockQuote(_)) => out.push_str("</blockquote>\n"),
                Event::Start(Tag::List(Some(1))) => out.push_str("<ol>\n"),
                Event::Start(Tag::List(Some(start))) => out.push_str(&format!("<ol start=\"{start}\">\n")),
                Event::Start(Tag::List(None)) => out.push_str("<ul>\n"),
                Event::End(TagEnd::List(true)) => out.push_str("</ol>\n"),
                Event::End(TagEnd::List(false)) => out.push_str("</ul>\n"),
                Event::Start(Tag::Item) => out.push_str("<li>"),
                Event::End(TagEnd::Item) => out.push_str("</li>\n"),
                Event::Start(Tag::Emphasis) => out.push_str("<em>"),
                Event::End(TagEnd::Emphasis) => out.push_str("</em>"),
                Event::Start(Tag::Strong) => out.push_str("<strong>"),
                Event::End(TagEnd::Strong) => out.push_str("</strong>"),
                Event::Start(Tag::Strikethrough) => out.push_str("<del>"),
                Event::End(TagEnd::Strikethrough) => out.push_str("</del>"),
                Event::Text(text) => out.push_str(&escape_text(text)),
                Event::Code(text) => {
                    out.push_str("<code>");
                    out.push_str(&escape_text(text));
                    out.push_str("</code>");
                }
                Event::Html(html) | Event::InlineHtml(html) => out.push_str(html),
                Event::SoftBreak => out.push('\n'),
                Event::HardBreak => out.push_str("<br>"),
                Event::Rule => out.push_str("<hr>\n"),
                Event::TaskListMarker(checked) => out.push_str(if *checked {
                    "<input checked=\"\" disabled=\"\" type=\"checkbox\"> "
                } else {
                    "<input disabled=\"\" type=\"checkbox\"> "
                }),
                _ => {}
            }
            i += 1;
        }
        out
    }

    fn code(&mut self, text: &str, lang: Option<&str>) -> String {
        let lang_ = self.options.lang;
        match lang {
            Some("formula") => format!("<div class=\"formula\"><code>{}</code></div>\n", escape_html(text)),
            Some("chart") => {
                self.charts += 1;
                match render_chart(text, lang_, &format!("chart-{}", self.charts)) {
                    Ok((svg, title)) => {
                        // The first chart with a point flagged inside its limits says what the color means.
                        let key = if svg.contains("class=\"c-pattern\"") && !self.pattern_key {
                            self.pattern_key = true;
                            pattern_key(lang_)
                        } else {
                            String::new()
                        };
                        format!("<figure class=\"chart\">{svg}{key}<figcaption>{}</figcaption></figure>\n", escape_html(&title))
                    }
                    Err(ChartError(message)) => {
                        self.problems.push(format!("chart {}: {message}", self.charts));
                        String::new()
                    }
                }
            }
            Some("demo") => {
                self.demo_blocks += 1;
                match render_demo(text, lang_, &format!("demo-{}", self.demo_blocks)) {
                    Ok((html, _)) => {
                        self.demos += 1;
                        html
                    }
                    Err(DemoError(message)) => {
                        self.problems.push(format!("demo {}: {message}", self.demo_blocks));
                        String::new()
                    }
                }
            }
            Some(kind @ ("constants" | "glossary")) => {
                let rendered = if kind == "constants" {
                    render_constants(text, lang_)
                } else {
                    render_glossary(lang_, self.options.resolve, self.options.title_of)
                };
                rendered.unwrap_or_else(|ReferenceBlockError(message)| {
                    self.problems.push(message);
                    String::new()
                })
            }
            _ => format!("<pre><code>{}</code></pre>\n", escape_html(text)),
        }
    }

    fn link(&mut self, href: &str, title: &str, inner: &str) -> String {
        let mut target = href.to_owned();
        if let Some(rest) = href.strip_prefix("learn:") {
            let mut parts = rest.split('#');
            let id = parts.next().unwrap_or("");
            let hash = parts.next().unwrap_or("");
            let path = (self.options.resolve)(id);
            match &path {
                None => self.problems.push(format!("link to unknown article \"{id}\"")),
                Some(_) => {
                    if !self.links.iter().any(|l| l == id) {
                        self.links.push(id.to_owned());
                    }
                }
            }
            target = format!("{}{}", path.as_deref().unwrap_or("#"), if hash.is_empty() { String::new() } else { format!("#{hash}") });
        } else if href.starts_with("app:") {
            target = "/".to_owned();
        } else if !(href.starts_with("http:") || href.starts_with("https:") || href.starts_with("mailto:") || href.starts_with('#')) {
            self.problems.push(format!("link \"{href}\" must be learn:<id>, app:, https:// or #anchor"));
        }
        let external = target.starts_with("http:") || target.starts_with("https:");
        format!(
            "<a href=\"{}\"{}{}>{inner}</a>",
            escape_html(&target),
            if title.is_empty() { String::new() } else { format!(" title=\"{}\"", escape_html(title)) },
            if external { " rel=\"noopener\"" } else { "" }
        )
    }

    fn heading(&mut self, level: HeadingLevel, events: &[Event], inner: Range<usize>) -> String {
        let inner = self.render(events, inner);
        let depth = level as usize;
        if depth == 1 {
            self.problems.push("use ## and ### headings; the title is the page's only #".to_owned());
        }
        let base = anchor_for(&inner);
        let seen = self.anchors.get(&base).copied().unwrap_or(0);
        self.anchors.insert(base.clone(), seen + 1);
        let id = if seen > 0 { format!("{base}-{}", seen + 1) } else { base };
        format!("<h{depth} id=\"{id}\">{inner}</h{depth}>\n")
    }

    fn table(&mut self, alignments: &[Alignment], events: &[Event], range: Range<usize>) -> String {
        let mut head = String::new();
        let mut rows: Vec<String> = Vec::new();
        let mut in_head = false;
        let mut row = String::new();
        let mut column = 0;
        let mut i = range.start;
        while i < range.end {
            match &events[i] {
                Event::Start(Tag::TableHead) => {
                    in_head = true;
                    column = 0;
                }
                Event::End(TagEnd::TableHead) => in_head = false,
                Event::Start(Tag::TableRow) => {
                    row.clear();
                    column = 0;
                }
                Event::End(TagEnd::TableRow) => rows.push(format!("<tr>{row}</tr>")),
                Event::Start(Tag::TableCell) => {
                    let end = end_of(events, i);
                    let inner = self.render(events, i + 1..end);
                    let style = align(alignments.get(column));
                    if in_head {
                        head.push_str(&format!("<th{style}>{inner}</th>"));
                    } else {
                        row.push_str(&format!("<td{style}>{inner}</td>"));
                    }
                    column += 1;
                    i = end;
                }
                _ => {}
            }
            i += 1;
        }
        format!(
            "<div class=\"table-wrap\"><table>\n<thead><tr>{head}</tr></thead>\n<tbody>\n{}\n</tbody>\n</table></div>\n",
            rows.join("\n")
        )
    }
}

/// The top-level blocks of a document's events.
fn blocks(events: &[Event]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < events.len() {
        let end = if matches!(events[i], Event::Start(_)) { end_of(events, i) } else { i };
        out.push(i..end + 1);
        i = end + 1;
    }
    out
}

/// Renders an article, listing its broken links and charts in `problems`.
pub fn render_article(markdown: &str, options: &RenderOptions) -> RenderedArticle {
    let parser_options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let events: Vec<Event> = Parser::new_ext(markdown, parser_options).collect();
    let mut renderer = Renderer {
        options,
        problems: Vec::new(),
        links: Vec::new(),
        anchors: HashMap::new(),
        charts: 0,
        pattern_key: false,
        demo_blocks: 0,
        demos: 0,
    };
    let html = renderer.render(&events, 0..events.len());
    let faq = extract_faq(&events, &mut renderer);
    let mut problems: Vec<String> = Vec::new();
    for problem in renderer.problems {
        if !problems.contains(&problem) {
            problems.push(problem);
        }
    }
    RenderedArticle { html, faq, links: renderer.links, problems, demos: renderer.demos }
}

fn heading_level(events: &[Event], block: &Range<usize>) -> Option<usize> {
    match &events[block.start] {
        Event::Start(Tag::Heading { level, .. }) => Some(*level as usize),
        _ => None,
    }
}

/// The questions (### headings) under the FAQ heading, each with its answer as plain text. As in
/// v1, the answers are drawn again, so a chart or demo in one counts again.
fn extract_faq(events: &[Event], renderer: &mut Renderer) -> Vec<Faq> {
    let blocks = blocks(events);
    let Some(start) =
        blocks.iter().position(|b| heading_level(events, b) == Some(2) && is_faq_heading(js::trim(&plain_text(&events[b.clone()]))))
    else {
        return Vec::new();
    };
    let mut faq = Vec::new();
    let mut current: Option<(Range<usize>, Vec<Range<usize>>)> = None;
    let mut flush = |current: Option<(Range<usize>, Vec<Range<usize>>)>, renderer: &mut Renderer| {
        if let Some((question, body)) = current {
            let html: String = body.into_iter().map(|block| renderer.render(events, block)).collect();
            let answer = text_of(&html);
            if !answer.is_empty() {
                let question = text_of(&renderer.render(events, question.start + 1..question.end - 1));
                faq.push(Faq { question, answer });
            }
        }
    };
    for block in &blocks[start + 1..] {
        match heading_level(events, block) {
            Some(depth) if depth <= 2 => break,
            Some(3) => {
                flush(current.take(), renderer);
                current = Some((block.clone(), Vec::new()));
                continue;
            }
            _ => {}
        }
        if let Some((_, body)) = &mut current {
            body.push(block.clone());
        }
    }
    flush(current, renderer);
    faq
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(markdown: &str) -> RenderedArticle {
        let resolve = |id: &str| (id == "histogram").then(|| "/learn/histogram/".to_owned());
        let title_of = |_: &str| None;
        render_article(markdown, &RenderOptions { lang: Lang::En, resolve: &resolve, title_of: &title_of })
    }

    #[test]
    fn makes_anchors_as_v1() {
        assert_eq!(anchor_for("Cómo funciona"), "como-funciona");
        assert_eq!(anchor_for("Don&#39;t <em>panic</em>"), "dont-panic");
        assert_eq!(anchor_for("¿?"), "section");
        let html = render("## Steps\n\n## Steps\n\n## Don't panic").html;
        assert_eq!(html, "<h2 id=\"steps\">Steps</h2>\n<h2 id=\"steps-2\">Steps</h2>\n<h2 id=\"dont-panic\">Don&#39;t panic</h2>\n");
    }

    #[test]
    fn resolves_links_and_lists_problems() {
        let page = render("See [a](learn:histogram#bins), [b](learn:nowhere), [c](app:) and [d](https://x.org) [e](ftp://x).");
        assert_eq!(
            page.html,
            "<p>See <a href=\"/learn/histogram/#bins\">a</a>, <a href=\"#\">b</a>, <a href=\"/\">c</a> and <a href=\"https://x.org\" rel=\"noopener\">d</a> <a href=\"ftp://x\">e</a>.</p>\n"
        );
        assert_eq!(page.links, ["histogram"]);
        assert_eq!(
            page.problems,
            ["link to unknown article \"nowhere\"", "link \"ftp://x\" must be learn:<id>, app:, https:// or #anchor"]
        );
    }

    #[test]
    fn wraps_tables_and_reads_the_faq() {
        let page = render(
            "| A | B |\n|:-|-:|\n| 1 | 2 |\n\n## Frequently asked questions\n\n### Why *this*?\n\nBecause &amp; so.\n\n### Empty?\n\n## Next",
        );
        assert!(page.html.starts_with(
            "<div class=\"table-wrap\"><table>\n<thead><tr><th style=\"text-align:left\">A</th><th style=\"text-align:right\">B</th></tr></thead>\n<tbody>\n<tr><td style=\"text-align:left\">1</td><td style=\"text-align:right\">2</td></tr>\n</tbody>\n</table></div>\n"
        ));
        assert_eq!(page.faq, [Faq { question: "Why this?".to_owned(), answer: "Because & so.".to_owned() }]);
    }

    #[test]
    fn writes_code_and_formulas() {
        let page = render("```formula\na < b\n```\n\n```\nx\n```\n\n```chart\n{\n```");
        assert!(page.html.starts_with("<div class=\"formula\"><code>a &lt; b</code></div>\n<pre><code>x</code></pre>\n"), "{}", page.html);
        assert_eq!(page.problems.len(), 1);
        assert!(page.problems[0].starts_with("chart 1: "));
    }
}
