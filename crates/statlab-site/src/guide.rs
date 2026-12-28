//! The how-to-use guide, from Markdown to HTML: a translation of v1's src/guide/render.ts, which
//! rendered it in the browser with marked; `cargo xtask wasm` now renders it as it builds the app
//! (src/app/rust/guide.en.json and guide.es.json).
//!
//! Headings take the explicit id written after them ("## Keyboard shortcuts {#shortcuts}"), so
//! links and the Help menu reach the same section in every language, and level-2 headings make up
//! the table of contents. The Markdown is the guide bundled with the app, not user input, so the
//! HTML can be inserted as is. Where it differs from v1: a section's title in the table of contents
//! is its text, where marked gave the heading's Markdown (the same for every heading in the guide).

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

/// Every id in the guide gets this prefix, so it cannot clash with the rest of the page.
const PREFIX: &str = "guide-";

/// A level-2 section, for the table of contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub id: String,
    pub title: String,
}

/// The guide as HTML, and its sections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guide {
    pub html: String,
    pub sections: Vec<Section>,
}

fn escape_attribute(text: &str) -> String {
    text.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

/// A heading's id without one written: its text in lowercase, every run of other characters a dash,
/// as v1's.
fn slug(text: &str) -> String {
    let mut slug = String::new();
    let mut dash = false;
    for c in text.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
            dash = false;
        } else if !dash {
            slug.push('-');
            dash = true;
        }
    }
    slug
}

fn level(level: HeadingLevel) -> usize {
    level as usize
}

/// Renders the guide's Markdown (GitHub's flavour: tables, strikethrough and task lists).
pub fn render_guide(markdown: &str) -> Guide {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_HEADING_ATTRIBUTES;
    let mut sections = Vec::new();
    let mut events: Vec<Event> = Vec::new();
    // The heading being read: its level, its explicit id, its text and the events inside it.
    let mut heading: Option<(HeadingLevel, Option<String>, String, Vec<Event>)> = None;
    for event in Parser::new_ext(markdown, options) {
        let event = match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                let html = match dest_url.strip_prefix('#') {
                    Some(target) => format!("<a href=\"#{PREFIX}{}\">", escape_attribute(target)),
                    None => format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">", escape_attribute(&dest_url)),
                };
                Event::InlineHtml(CowStr::from(html))
            }
            Event::End(TagEnd::Link) => Event::InlineHtml(CowStr::Borrowed("</a>")),
            event => event,
        };
        match (event, &mut heading) {
            (Event::Start(Tag::Heading { level, id, .. }), None) => {
                heading = Some((level, id.map(|id| id.to_string()), String::new(), Vec::new()));
            }
            (Event::End(TagEnd::Heading(_)), Some(_)) => {
                let (depth, id, text, inner) = heading.take().expect("a heading is open");
                let id = format!("{PREFIX}{}", id.unwrap_or_else(|| slug(&text)));
                let mut content = String::new();
                html::push_html(&mut content, inner.into_iter());
                if depth == HeadingLevel::H2 {
                    sections.push(Section { id: id.clone(), title: text });
                }
                let depth = level(depth);
                // tabindex lets the table of contents move keyboard focus to the section.
                events.push(Event::Html(CowStr::from(format!("<h{depth} id=\"{id}\" tabindex=\"-1\">{content}</h{depth}>\n"))));
            }
            (event, Some((_, _, text, inner))) => {
                if let Event::Text(part) | Event::Code(part) = &event {
                    text.push_str(part);
                }
                inner.push(event);
            }
            (event, None) => events.push(event),
        }
    }
    let mut html = String::new();
    html::push_html(&mut html, events.into_iter());
    Guide { html, sections }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v1's tests of renderGuide (src/guide/render.test.ts).
    fn sample() -> String {
        [
            "## Getting started {#start}",
            "See [shortcuts](#shortcuts) or [the code](https://github.com/andres39-spec/Statlab).",
            "### Typing {#typing}",
            "Press <kbd>Enter</kbd>.",
            "## Keyboard shortcuts {#shortcuts}",
            "| Action | Keys |\n| --- | --- |\n| Save | <kbd>Ctrl</kbd>+<kbd>S</kbd> |",
        ]
        .join("\n\n")
    }

    #[test]
    fn gives_headings_their_explicit_ids_prefixed_and_lists_the_top_level_sections() {
        let Guide { html, sections } = render_guide(&sample());
        let section = |id: &str, title: &str| Section { id: id.to_owned(), title: title.to_owned() };
        assert_eq!(sections, [section("guide-start", "Getting started"), section("guide-shortcuts", "Keyboard shortcuts")]);
        assert!(html.contains("<h2 id=\"guide-start\" tabindex=\"-1\">Getting started</h2>"), "{html}");
        assert!(html.contains("<h3 id=\"guide-typing\" tabindex=\"-1\">Typing</h3>"), "{html}");
        assert!(!html.contains("{#"));
    }

    #[test]
    fn points_internal_links_at_the_prefixed_ids_and_opens_external_links_in_a_new_tab() {
        let html = render_guide(&sample()).html;
        assert!(html.contains("<a href=\"#guide-shortcuts\">shortcuts</a>"), "{html}");
        assert!(
            html.contains(
                "<a href=\"https://github.com/andres39-spec/Statlab\" target=\"_blank\" rel=\"noopener noreferrer\">the code</a>"
            ),
            "{html}"
        );
    }

    #[test]
    fn renders_tables_and_keys() {
        let html = render_guide(&sample()).html;
        assert!(html.contains("<table>"), "{html}");
        assert!(html.contains("<kbd>Ctrl</kbd>+<kbd>S</kbd>"), "{html}");
    }

    #[test]
    fn makes_an_id_from_the_text_when_none_is_written_and_keeps_inline_markup() {
        let Guide { html, sections } = render_guide("## Save & *open* files\n\nText.");
        assert_eq!(sections, [Section { id: "guide-save-open-files".to_owned(), title: "Save & open files".to_owned() }]);
        assert!(html.contains("<h2 id=\"guide-save-open-files\" tabindex=\"-1\">Save &amp; <em>open</em> files</h2>"), "{html}");
    }

    fn guides() -> [(&'static str, String); 2] {
        ["guide.en.md", "guide.es.md"]
            .map(|file| (file, std::fs::read_to_string(format!("{}/../../src/guide/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap()))
    }

    /// A `##` or `###` heading's level and its explicit `{#id}` (lowercase letters, digits and hyphens), if it has one.
    fn explicit_id(line: &str) -> Option<(usize, &str)> {
        let level = line.bytes().take_while(|&b| b == b'#').count();
        if !(2..=3).contains(&level) || line.as_bytes().get(level) != Some(&b' ') {
            return None;
        }
        let rest = line.trim_end().strip_suffix('}')?;
        let id = &rest[rest.rfind("{#")? + 2..];
        (!id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')).then_some((level, id))
    }

    /// v1's `outline`: the heading ids, in order, with their level.
    fn outline(markdown: &str) -> Vec<String> {
        markdown.lines().filter_map(explicit_id).map(|(level, id)| format!("{level}:{id}")).collect()
    }

    // v1's src/guide/guide.test.ts.
    #[test]
    fn has_the_same_sections_in_the_same_order_in_english_and_spanish() {
        let [(_, en), (_, es)] = guides();
        assert_eq!(outline(&es), outline(&en));
        assert!(outline(&en).len() > 10);
    }

    #[test]
    fn gives_every_section_heading_an_explicit_id_so_links_work_in_both_languages() {
        for (file, guide) in guides() {
            for line in guide.lines() {
                let level = line.bytes().take_while(|&b| b == b'#').count();
                if (2..=3).contains(&level) && line.as_bytes().get(level) == Some(&b' ') {
                    assert!(explicit_id(line).is_some(), "{file}: {line}");
                }
            }
        }
    }

    #[test]
    fn has_the_sections_the_help_menu_opens() {
        let [(_, en), _] = guides();
        for id in ["shortcuts", "about"] {
            assert!(outline(&en).contains(&format!("2:{id}")), "{id}");
        }
    }

    #[test]
    fn only_links_to_sections_that_exist() {
        for (file, guide) in guides() {
            let ids: Vec<String> = outline(&guide).into_iter().map(|entry| entry[2..].to_owned()).collect();
            for (at, _) in guide.match_indices("](#") {
                let target: String =
                    guide[at + 3..].chars().take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-').collect();
                if guide[at + 3 + target.len()..].starts_with(')') && !target.is_empty() {
                    assert!(ids.contains(&target), "{file}: #{target}");
                }
            }
        }
    }

    #[test]
    fn renders_both_guides_with_every_heading_and_link_resolved() {
        for (file, markdown) in guides() {
            let Guide { html, sections } = render_guide(&markdown);
            assert!(sections.len() > 10, "{file}");
            assert!(!html.contains("{#"), "{file}");
            for start in html.match_indices("href=\"#").map(|(at, _)| at + 7) {
                let target = &html[start..start + html[start..].find('"').unwrap()];
                assert!(html.contains(&format!(" id=\"{target}\"")), "{file}: #{target}");
            }
            assert!(html.contains("<table>") && html.contains("<blockquote>") && html.contains("<pre><code"), "{file}");
        }
    }
}
