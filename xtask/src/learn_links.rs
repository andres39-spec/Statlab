//! The command line's Learn links (`crates/statlab-cli/src/learn_links.rs`): for each menu tool, the
//! Learn article that covers it most closely in each language, read from the articles' front matter
//! in content/learn/, as v1's bundle took them from Vite (`virtual:learn-links` and
//! `virtual:learn-summaries`). Until the crates were made publishable the command line's build
//! script read content/learn/ itself; a published crate has no content/learn/, so the links are
//! written into the crate and a test holds them to the articles.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::{Result, root};

/// Where the links are written.
pub const LEARN_LINKS: &str = "crates/statlab-cli/src/learn_links.rs";

/// One article's front matter, as v1's `parseArticle` reads what the links need.
struct Article {
    id: String,
    lang: &'static str,
    title: String,
    description: String,
    slug: String,
    tools: Vec<String>,
}

fn front_matter(text: &str) -> Option<BTreeMap<String, String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n").replace('\r', "\n");
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let mut fields = BTreeMap::new();
    for line in rest[..end].split('\n') {
        if line.trim().is_empty() {
            continue;
        }
        let (key, value) = line.split_once(':')?;
        fields.insert(key.to_owned(), value.trim().to_owned());
    }
    Some(fields)
}

/// The links' Rust source, from content/learn/.
pub fn learn_links() -> Result<String> {
    let content = root().join("content/learn");
    let mut articles = Vec::new();
    for lang in ["en", "es"] {
        let dir = content.join(lang);
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut names: Vec<String> =
            entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).filter(|name| name.ends_with(".md")).collect();
        names.sort();
        for name in names {
            let text = std::fs::read_to_string(dir.join(&name)).map_err(|error| format!("content/learn/{lang}/{name}: {error}"))?;
            let fields = front_matter(&text).ok_or_else(|| format!("content/learn/{lang}/{name}: no front matter"))?;
            let field = |key: &str| fields.get(key).cloned().ok_or_else(|| format!("content/learn/{lang}/{name}: no \"{key}\""));
            let tools = field("tools")?.split(',').map(str::trim).filter(|tool| !tool.is_empty()).map(str::to_owned).collect();
            articles.push(Article {
                id: name.trim_end_matches(".md").to_owned(),
                lang,
                title: field("title")?,
                description: field("description")?,
                slug: field("slug")?,
                tools,
            });
        }
    }
    // `byTool`: the article listing the fewest tools covers a tool most closely; ties go by id
    // (lowercase letters, digits and hyphens, which `localeCompare` orders as bytes do).
    articles.sort_by(|p, q| p.tools.len().cmp(&q.tools.len()).then_with(|| p.id.cmp(&q.id)));
    let mut chosen: BTreeMap<(String, &str), &Article> = BTreeMap::new();
    for article in &articles {
        for tool in &article.tools {
            chosen.entry((tool.clone(), article.lang)).or_insert(article);
        }
    }
    let mut out = String::from(
        "// Written by `cargo xtask learn-links` from content/learn/: change the articles, then run it.\n\n/// For each menu tool and language: the article's path, title and description.\npub static LEARN: &[(&str, &str, &str, &str, &str)] = &[\n",
    );
    for ((tool, lang), article) in &chosen {
        let hub = if *lang == "en" { "/learn/" } else { "/es/aprende/" };
        let path = format!("{hub}{}/", article.slug);
        writeln!(out, "    ({tool:?}, {lang:?}, {path:?}, {:?}, {:?}),", article.title, article.description).unwrap();
    }
    out.push_str("];\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    /// The command line's Learn links match content/learn/: run `cargo xtask learn-links`.
    #[test]
    fn writes_the_command_lines_learn_links_from_the_articles() {
        let written = std::fs::read_to_string(crate::root().join(super::LEARN_LINKS)).unwrap_or_default();
        assert!(written == super::learn_links().unwrap(), "{} is out of date: run cargo xtask learn-links", super::LEARN_LINKS);
        assert!(written.contains("\"stat.basic.descriptive\""));
    }
}
