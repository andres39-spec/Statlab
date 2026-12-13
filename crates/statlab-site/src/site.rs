//! Builds every page of the Learn site from the article sources. Pure: the build reads the files
//! and writes the output; the tests call it directly. A translation of v1's `src/site/build.ts`.

use crate::Lang;
use crate::articles::{Article, Library, ToolLink, article_path, check_articles, hub_path, parse_article, tool_links};
use crate::formula_sections::{FormulaLinks, formula_links};
use crate::pages::{article_page, hub_page, not_found_page, robots, sitemap};

pub struct ArticleSource {
    pub lang: Lang,
    /// The file name without .md.
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteFile {
    /// Path in the output folder, such as learn/what-is-spc/index.html.
    pub file_name: String,
    pub source: String,
}

pub struct Site {
    pub files: Vec<SiteFile>,
    pub library: Library,
    /// Everything that stops the site from building, one line each.
    pub problems: Vec<String>,
}

/// The articles that parse; the build reports the others.
fn parsed_articles(sources: &[ArticleSource]) -> Vec<Article> {
    sources.iter().filter_map(|source| parse_article(&source.id, source.lang, &source.text).ok()).collect()
}

/// The app's links to the articles about its tools, and, with their descriptions, what the file for
/// AI assistants says about each tool.
pub fn read_tool_links(sources: &[ArticleSource]) -> Vec<(String, Vec<(Lang, ToolLink)>)> {
    tool_links(&parsed_articles(sources))
}

/// The app's links to the formulas behind its tools.
pub fn read_formula_links(sources: &[ArticleSource]) -> FormulaLinks {
    formula_links(&parsed_articles(sources)).0
}

fn index_file(path: &str) -> String {
    format!("{}index.html", &path[1..])
}

/// `css` is the stylesheet's URL; `today` (YYYY-MM-DD) dates the home page in the sitemap;
/// `demo_script` is the URL of the script behind the interactive demos.
pub fn build_site(sources: &[ArticleSource], css: &str, today: &str, demo_script: Option<&str>) -> Site {
    let mut problems = Vec::new();
    let mut articles = Vec::new();
    for source in sources {
        match parse_article(&source.id, source.lang, &source.text) {
            Ok(article) => articles.push(article),
            Err(error) => problems.push(error.0),
        }
    }
    problems.extend(check_articles(&articles));
    problems.extend(formula_links(&articles).1);
    let library = Library::new(articles);

    let mut files = Vec::new();
    for article in &library.articles {
        let (html, page_problems) = article_page(article, &library, css, demo_script);
        files.push(SiteFile { file_name: index_file(&article_path(article)), source: html });
        problems.extend(page_problems);
    }
    for lang in [Lang::En, Lang::Es] {
        files.push(SiteFile { file_name: index_file(hub_path(lang)), source: hub_page(lang, &library, css) });
    }
    files.push(SiteFile { file_name: "404.html".to_owned(), source: not_found_page(css) });
    files.push(SiteFile { file_name: "sitemap.xml".to_owned(), source: sitemap(&library, today) });
    files.push(SiteFile { file_name: "robots.txt".to_owned(), source: robots() });
    Site { files, library, problems }
}

/// The article sources under `content/learn` (each language's folder), in file-name order.
pub fn read_sources(root: &std::path::Path) -> std::io::Result<Vec<ArticleSource>> {
    let mut sources = Vec::new();
    for lang in [Lang::En, Lang::Es] {
        if !root.join(lang.code()).exists() {
            continue;
        }
        let mut names: Vec<String> = std::fs::read_dir(root.join(lang.code()))?
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".md"))
            .collect();
        names.sort();
        for name in names {
            let text = std::fs::read_to_string(root.join(lang.code()).join(&name))?;
            sources.push(ArticleSource { lang, id: name.trim_end_matches(".md").to_owned(), text });
        }
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_learn_site_without_problems() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/learn");
        let sources = read_sources(&root).unwrap();
        assert!(sources.len() > 400);
        let site = build_site(&sources, "/assets/learn.css", "2026-12-13", Some("/assets/demos.js"));
        assert_eq!(site.problems, Vec::<String>::new());
        assert_eq!(site.files.len(), sources.len() + 5);
        let demos = site.files.iter().filter(|f| f.source.contains("<figure class=\"demo ")).count();
        assert!(demos >= 8, "{demos} pages with demos");
    }
}
