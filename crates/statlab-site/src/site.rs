//! Builds every page of the Learn site from the article sources. Pure: the build reads the files
//! and writes the output; the tests call it directly. A translation of v1's `src/site/build.ts`.

use crate::Lang;
use crate::articles::{Article, Library, ToolLink, article_path, check_articles, hub_path, parse_article, tool_links};
use crate::formula_sections::{FormulaLinks, formula_links};
use crate::learning::pages::{
    exercise_page, exercise_page_path, path_page, path_page_path, paths_index, paths_path, practice_index, practice_path,
};
use crate::learning::{LessonSource, Lessons, check_lessons, parse_lessons};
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
    pub lessons: Lessons,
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
/// `demo_script` is the URL of the script behind the interactive demos, the quizzes and the learning
/// paths' progress.
pub fn build_site(sources: &[ArticleSource], lessons: &[LessonSource], css: &str, today: &str, demo_script: Option<&str>) -> Site {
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
    let (lessons, lesson_problems) = parse_lessons(lessons);
    problems.extend(lesson_problems);
    problems.extend(check_lessons(&lessons, &library));

    let mut files = Vec::new();
    for article in &library.articles {
        let (html, page_problems) = article_page(article, &library, &lessons, css, demo_script);
        files.push(SiteFile { file_name: index_file(&article_path(article)), source: html });
        problems.extend(page_problems);
    }
    for lang in [Lang::En, Lang::Es] {
        files.push(SiteFile { file_name: index_file(hub_path(lang)), source: hub_page(lang, &library, &lessons, css) });
        if !lessons.paths.is_empty() {
            files.push(SiteFile {
                file_name: index_file(&paths_path(lang)),
                source: paths_index(&lessons, &library, css, demo_script, lang),
            });
        }
        for path in &lessons.paths {
            let source = path_page(path, &lessons, &library, css, demo_script, lang);
            files.push(SiteFile { file_name: index_file(&path_page_path(path, lang)), source });
        }
        if !lessons.exercises.is_empty() {
            let source = practice_index(&lessons, &library, css, demo_script, lang);
            files.push(SiteFile { file_name: index_file(&practice_path(lang)), source });
        }
        for exercise in &lessons.exercises {
            let (source, page_problems) = exercise_page(exercise, &library, css, demo_script, lang);
            files.push(SiteFile { file_name: index_file(&exercise_page_path(exercise, lang)), source });
            problems.extend(page_problems);
        }
    }
    files.push(SiteFile { file_name: "404.html".to_owned(), source: not_found_page(css) });
    files.push(SiteFile { file_name: "sitemap.xml".to_owned(), source: sitemap(&library, &lessons, today) });
    files.push(SiteFile { file_name: "robots.txt".to_owned(), source: robots() });
    Site { files, library, lessons, problems }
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
    use crate::formula_sections::FORMULA_SECTIONS;
    use crate::names::{has_word, trademark};
    use statlab_report::examples::menus::all_leaves;

    fn sources() -> Vec<ArticleSource> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/learn");
        read_sources(&root).unwrap()
    }

    /// The tools in the menus, the Help menu's aside.
    /// The menus' working commands that an article teaches: not Help's, and not the project
    /// workspace's (P4), whose tools name their article themselves (`ToolDef::learn`).
    fn tools() -> Vec<String> {
        all_leaves().into_iter().map(|(id, _)| id).filter(|id| !id.starts_with("help.") && !id.starts_with("project.")).collect()
    }

    #[test]
    fn builds_the_learn_site_without_problems() {
        let sources = sources();
        assert!(sources.len() > 400);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/learn");
        let lessons = crate::learning::read_lesson_sources(&root).unwrap();
        let site = build_site(&sources, &lessons, "/assets/learn.css", "2026-12-13", Some("/assets/demos.js"));
        assert_eq!(site.problems, Vec::<String>::new());
        // The hubs, 404, sitemap and robots.txt; and the paths and exercises with a list of each.
        let pages = 2 * (site.lessons.paths.len() + 1 + site.lessons.exercises.len() + 1);
        assert_eq!(site.files.len(), sources.len() + 5 + pages);
        let demos = site.files.iter().filter(|f| f.source.contains("<figure class=\"demo ")).count();
        assert!(demos >= 8, "{demos} pages with demos");
    }

    // v1's src/site/content.test.ts: the real articles in content/learn/ cover every tool in the
    // menus in both languages and keep to the format in content/learn/README.md.

    fn articles() -> Vec<Article> {
        parsed_articles(&sources())
    }

    fn utf16_len(text: &str) -> usize {
        text.encode_utf16().count()
    }

    #[test]
    fn finds_the_trademarks_v1_found() {
        for text in [concat!("Mini", "tab"), "Red-X", "red x", "GREEN Y", "a CART model", "MARS", "Random Forests", "StatLab®", "Sixpack™"]
        {
            assert!(trademark(text).is_some(), "{text}");
        }
        for text in ["shredx", "Cartesian", "Mars bar", "random forests of trees", "green yellow"] {
            assert!(trademark(text).is_none(), "{text}");
        }
    }

    #[test]
    fn articles_cover_every_tool_in_the_menus_in_english_and_spanish() {
        let articles = articles();
        for lang in [Lang::En, Lang::Es] {
            let covered: Vec<&String> = articles.iter().filter(|a| a.lang == lang).flat_map(|a| &a.tools).collect();
            let missing: Vec<String> = tools().into_iter().filter(|id| !covered.contains(&id)).collect();
            assert_eq!(missing, Vec::<String>::new(), "tools without a {} article", lang.code());
        }
    }

    #[test]
    fn the_app_links_every_tool_to_its_article_in_the_interface_language() {
        // v1's src/app/learnLinks.test.ts, on the links `cargo xtask build` gives the app.
        let links = read_tool_links(&sources());
        let link = |tool: &str, lang: Lang| {
            links.iter().find(|(id, _)| id == tool).and_then(|(_, by_lang)| by_lang.iter().find(|(l, _)| *l == lang)).map(|(_, link)| link)
        };
        assert_eq!(link("stat.basic.descriptive", Lang::En).unwrap().path, "/learn/descriptive-statistics/");
        let es = &link("stat.basic.descriptive", Lang::Es).unwrap().path;
        assert!(es.starts_with("/es/aprende/") && es.ends_with('/') && es.len() > 13, "{es}");
        let missing: Vec<String> = tools().into_iter().filter(|id| link(id, Lang::En).is_none() || link(id, Lang::Es).is_none()).collect();
        assert_eq!(missing, Vec::<String>::new());
    }

    #[test]
    fn articles_include_the_topic_guides_that_lead_into_the_tools() {
        let library = Library::new(articles());
        for id in ["what-is-spc", "control-charts-explained", "how-spc-improves-manufacturing"] {
            assert!(library.get(id, Lang::En).is_some() && library.get(id, Lang::Es).is_some(), "{id}");
        }
    }

    #[test]
    fn articles_have_titles_and_descriptions_that_fit_search_results() {
        let articles = articles();
        let long: Vec<String> = articles
            .iter()
            .filter(|a| utf16_len(&a.title) > 70)
            .map(|a| format!("{}/{} ({})", a.lang.code(), a.id, utf16_len(&a.title)))
            .collect();
        assert_eq!(long, Vec::<String>::new(), "titles over 70 characters");
        let off: Vec<String> = articles
            .iter()
            .filter(|a| !(70..=200).contains(&utf16_len(&a.description)))
            .map(|a| format!("{}/{} ({})", a.lang.code(), a.id, utf16_len(&a.description)))
            .collect();
        assert_eq!(off, Vec::<String>::new(), "descriptions outside 70 to 200 characters");
    }

    #[test]
    fn tool_articles_answer_common_questions() {
        let missing: Vec<String> = articles()
            .iter()
            .filter(|a| {
                !a.tools.is_empty()
                    && !a.body.lines().any(|line| matches!(line.trim_end(), "## Frequently asked questions" | "## Preguntas frecuentes"))
            })
            .map(|a| format!("{}/{}", a.lang.code(), a.id))
            .collect();
        assert_eq!(missing, Vec::<String>::new());
    }

    #[test]
    fn articles_write_kaizen_only_as_a_lowercase_description_never_as_a_name() {
        let found: Vec<String> = articles()
            .iter()
            .filter(|a| has_word(&format!("{}\n{}\n{}", a.title, a.description, a.body), "Kaizen"))
            .map(|a| format!("{}/{}", a.lang.code(), a.id))
            .collect();
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn articles_keep_trademarks_out() {
        let found: Vec<String> = articles()
            .iter()
            .filter_map(|a| {
                trademark(&format!("{}\n{}\n{}", a.title, a.description, a.body)).map(|name| format!("{}/{}: {name}", a.lang.code(), a.id))
            })
            .collect();
        assert_eq!(found, Vec::<String>::new());
    }

    fn formula_link(links: &FormulaLinks, tool: &str) -> Vec<(Lang, String)> {
        links.iter().find(|(id, _)| id == tool).map(|(_, by_lang)| by_lang.clone()).unwrap_or_default()
    }

    #[test]
    fn the_app_sends_each_tool_to_its_section_of_the_formulas_page_in_both_languages() {
        let (links, problems) = formula_links(&articles());
        assert_eq!(problems, Vec::<String>::new());
        let both = |en: &str, es: &str| vec![(Lang::En, en.to_owned()), (Lang::Es, es.to_owned())];
        assert_eq!(
            formula_link(&links, "stat.control-charts.subgroups.xbar-r"),
            both("/learn/formulas/#charts-for-subgroups", "/es/aprende/formulas/#graficas-de-subgrupos")
        );
        assert_eq!(
            formula_link(&links, "stat.quality.capability.summary"),
            both("/learn/formulas/#process-capability", "/es/aprende/formulas/#capacidad-de-proceso")
        );
        assert_eq!(
            formula_link(&links, "stat.quality.chunky-data"),
            both("/learn/formulas/#chunky-data-check", "/es/aprende/formulas/#revision-de-resolucion-de-los-datos")
        );
        // Tools without formulas of their own get no link.
        assert_eq!(formula_link(&links, "data.sort"), vec![]);
    }

    #[test]
    fn the_formulas_page_names_only_working_tools_each_once() {
        let working: Vec<String> = all_leaves().into_iter().filter(|(_, leaf)| leaf.phase.is_none()).map(|(id, _)| id).collect();
        let tools: Vec<&str> = FORMULA_SECTIONS.iter().flat_map(|section| section.tools.iter().copied()).collect();
        assert_eq!(tools.iter().filter(|id| !working.iter().any(|w| w == *id)).collect::<Vec<_>>(), Vec::<&&str>::new());
        let mut unique = tools.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), tools.len());
    }

    #[test]
    fn reports_a_section_the_formulas_page_does_not_have() {
        let renamed: Vec<Article> = articles()
            .into_iter()
            .map(|mut a| {
                if a.id == "formulas" && a.lang == Lang::Es {
                    a.body = a.body.replacen("### Gráficas de subgrupos", "### Subgrupos", 1);
                }
                a
            })
            .collect();
        let (links, problems) = formula_links(&renamed);
        assert_eq!(
            problems,
            ["es/formulas: no heading \"Gráficas de subgrupos\", the section for stat.control-charts.subgroups.xbar-r and 4 more"]
        );
        assert_eq!(
            formula_link(&links, "stat.control-charts.subgroups.xbar-r"),
            vec![(Lang::En, "/learn/formulas/#charts-for-subgroups".to_owned())]
        );
    }
}
