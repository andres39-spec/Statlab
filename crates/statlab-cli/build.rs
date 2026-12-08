//! Writes what the command line takes from the site at build time, as v1's bundle takes it from
//! Vite (scripts/vite/learn.ts): for each menu tool, the Learn article that covers it most closely
//! in each language (`virtual:learn-links` and `virtual:learn-summaries`), read from the articles'
//! front matter in content/learn/; and the commit it was built from (`__APP_COMMIT__`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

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

fn main() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/learn");
    println!("cargo:rerun-if-changed={}", content.display());
    println!("cargo:rerun-if-env-changed=WORKERS_CI_COMMIT_SHA");
    println!("cargo:rerun-if-env-changed=STATLAB_COMMIT");
    let mut articles = Vec::new();
    for lang in ["en", "es"] {
        let dir = content.join(lang);
        println!("cargo:rerun-if-changed={}", dir.display());
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut names: Vec<String> =
            entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).filter(|name| name.ends_with(".md")).collect();
        names.sort();
        for name in names {
            let text = std::fs::read_to_string(dir.join(&name)).unwrap_or_else(|error| panic!("content/learn/{lang}/{name}: {error}"));
            let fields = front_matter(&text).unwrap_or_else(|| panic!("content/learn/{lang}/{name}: no front matter"));
            let field = |key: &str| fields.get(key).cloned().unwrap_or_else(|| panic!("content/learn/{lang}/{name}: no \"{key}\""));
            let tools = field("tools").split(',').map(str::trim).filter(|tool| !tool.is_empty()).map(str::to_owned).collect();
            articles.push(Article {
                id: name.trim_end_matches(".md").to_owned(),
                lang,
                title: field("title"),
                description: field("description"),
                slug: field("slug"),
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
        "/// For each menu tool and language: the article's path, title and description.\npub static LEARN: &[(&str, &str, &str, &str, &str)] = &[\n",
    );
    for ((tool, lang), article) in &chosen {
        let hub = if *lang == "en" { "/learn/" } else { "/es/aprende/" };
        let path = format!("{hub}{}/", article.slug);
        writeln!(out, "    ({tool:?}, {lang:?}, {path:?}, {:?}, {:?}),", article.title, article.description).unwrap();
    }
    out.push_str("];\n");
    let commit = std::env::var("STATLAB_COMMIT").or_else(|_| std::env::var("WORKERS_CI_COMMIT_SHA")).unwrap_or_default();
    let commit: String = commit.chars().take(7).collect();
    let commit = if commit.is_empty() { "dev".to_owned() } else { commit };
    writeln!(out, "/// The commit the command line was built from (v1's `__APP_COMMIT__`).\npub const BUILD: &str = {commit:?};").unwrap();
    let path = Path::new(&std::env::var("OUT_DIR").unwrap()).join("site.rs");
    std::fs::write(path, out).unwrap();
}
