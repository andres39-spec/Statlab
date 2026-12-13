//! The Learn articles (`content/learn/{en,es}/<id>.md`): reading their front matter, and checking
//! the whole set before the build turns it into pages. A translation of v1's `src/site/articles.ts`;
//! the format is in `content/learn/README.md`.

use std::collections::{BTreeMap, HashMap, HashSet};

use statlab_data::collate::{Options, locale_compare};
use statlab_data::menu_leaves::MENU_LEAVES;

use crate::Lang;

pub const SITE: &str = "https://statlab.cc";
pub const ARTICLE_LANGS: [Lang; 2] = [Lang::En, Lang::Es];

/// Categories in the order the Learn hub lists them: the id, then its name in English and Spanish.
pub const CATEGORIES: &[(&str, &str, &str)] = &[
    ("spc", "Statistical process control", "Control estadístico de procesos"),
    ("control-charts", "Control charts", "Gráficas de control"),
    ("capability", "Process capability", "Capacidad de proceso"),
    ("msa", "Measurement systems", "Sistemas de medición"),
    ("quality-tools", "Quality tools", "Herramientas de calidad"),
    ("dominant-cause", "Dominant-cause search", "Búsqueda de la causa dominante"),
    ("improvement", "Improvement methods", "Métodos de mejora"),
    ("basic-statistics", "Basic statistics", "Estadística básica"),
    ("hypothesis-tests", "Hypothesis tests", "Pruebas de hipótesis"),
    ("anova", "ANOVA", "ANOVA"),
    ("regression", "Regression", "Regresión"),
    ("doe", "Design of experiments", "Diseño de experimentos"),
    ("power", "Power and sample size", "Potencia y tamaño de muestra"),
    ("reliability", "Reliability and survival", "Confiabilidad y supervivencia"),
    ("time-series", "Time series", "Series de tiempo"),
    ("multivariate", "Multivariate analysis", "Análisis multivariado"),
    ("predictive", "Predictive analytics", "Analítica predictiva"),
    ("graphs", "Graphs", "Gráficas"),
    ("data", "Data and calculations", "Datos y cálculos"),
    ("reference", "Reference: formulas, constants and glossary", "Referencia: fórmulas, constantes y glosario"),
];

/// A category's place in the hub, if it is one.
pub fn category_index(id: &str) -> Option<usize> {
    CATEGORIES.iter().position(|(key, _, _)| *key == id)
}

/// A category's name in a language.
pub fn category_name(id: &str, lang: Lang) -> &'static str {
    let (_, en, es) = CATEGORIES[category_index(id).unwrap_or(0)];
    lang.pick(en, es)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Article {
    pub id: String,
    pub lang: Lang,
    pub title: String,
    pub description: String,
    pub slug: String,
    pub category: String,
    /// Dotted menu ids of the tools the article covers.
    pub tools: Vec<String>,
    /// Ids of related articles.
    pub related: Vec<String>,
    /// YYYY-MM-DD
    pub updated: String,
    /// Markdown after the front matter.
    pub body: String,
}

/// What is wrong with an article file, naming it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleError(pub String);

const KEYS: [&str; 7] = ["title", "description", "slug", "category", "tools", "related", "updated"];

/// Lowercase words of ASCII letters and digits joined by single hyphens.
fn is_id(text: &str) -> bool {
    !text.is_empty() && text.split('-').all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

fn list(value: &str) -> Vec<String> {
    value.split(',').map(str::trim).filter(|item| !item.is_empty()).map(str::to_owned).collect()
}

/// JavaScript's `trim`: the white space `\s` matches at both ends.
fn trim(text: &str) -> &str {
    statlab_data::js::trim(text)
}

/// Reads one article file. The error names the file when its front matter is wrong.
pub fn parse_article(id: &str, lang: Lang, text: &str) -> Result<Article, ArticleError> {
    let where_ = format!("content/learn/{}/{id}.md", lang.code());
    let fail = |message: String| Err(ArticleError(format!("{where_}: {message}")));
    let normalized = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n").replace('\r', "\n");
    // /^---\n([\s\S]*?)\n---\n?/
    let Some(rest) = normalized.strip_prefix("---\n") else {
        return fail("missing front matter between --- lines".into());
    };
    let Some(end) = rest.find("\n---") else {
        return fail("missing front matter between --- lines".into());
    };
    let front = &rest[..end];
    let mut matched = 4 + end + 4;
    if normalized[matched..].starts_with('\n') {
        matched += 1;
    }
    let mut data: HashMap<String, String> = HashMap::new();
    for line in front.split('\n') {
        if trim(line).is_empty() {
            continue;
        }
        // /^([a-z]+):(.*)$/
        let key_end = line.bytes().take_while(u8::is_ascii_lowercase).count();
        if key_end == 0 || line.as_bytes().get(key_end) != Some(&b':') {
            return fail(format!("front matter line is not \"key: value\": {line}"));
        }
        data.insert(line[..key_end].to_owned(), trim(&line[key_end + 1..]).to_owned());
    }
    for key in KEYS {
        if !data.contains_key(key) {
            return fail(format!("front matter is missing \"{key}\""));
        }
    }
    for key in ["title", "description", "slug", "category", "updated"] {
        if data[key].is_empty() {
            return fail(format!("\"{key}\" is empty"));
        }
    }
    if !is_id(id) {
        return fail("the file name must be lowercase words and hyphens".into());
    }
    let slug = &data["slug"];
    if !is_id(slug) {
        return fail(format!("slug \"{slug}\" must be lowercase letters, digits and hyphens"));
    }
    let category = &data["category"];
    if category_index(category).is_none() {
        return fail(format!("unknown category \"{category}\""));
    }
    let updated = &data["updated"];
    let digits = |range: std::ops::Range<usize>| updated.get(range).is_some_and(|part| part.bytes().all(|b| b.is_ascii_digit()));
    if !(updated.len() == 10 && digits(0..4) && &updated[4..5] == "-" && digits(5..7) && &updated[7..8] == "-" && digits(8..10)) {
        return fail("\"updated\" must be YYYY-MM-DD".into());
    }
    Ok(Article {
        id: id.to_owned(),
        lang,
        title: data["title"].clone(),
        description: data["description"].clone(),
        slug: slug.clone(),
        category: category.clone(),
        tools: list(&data["tools"]),
        related: list(&data["related"]),
        updated: updated.clone(),
        body: trim(&normalized[matched..]).to_owned(),
    })
}

/// Where the app links to read about a tool, and, for the file for AI assistants, the article's
/// description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolLink {
    pub path: String,
    pub title: String,
    pub description: String,
}

/// For each menu tool (by dotted id, in the order v1's object keeps them), in each language, the
/// article that covers it most closely: the one listing the fewest tools.
pub fn tool_links(articles: &[Article]) -> Vec<(String, Vec<(Lang, ToolLink)>)> {
    let mut closest: Vec<&Article> = articles.iter().collect();
    closest.sort_by(|p, q| p.tools.len().cmp(&q.tools.len()).then_with(|| locale_compare(&p.id, &q.id, Options::default())));
    let mut out: Vec<(String, Vec<(Lang, ToolLink)>)> = Vec::new();
    for article in closest {
        for tool in &article.tools {
            let index = match out.iter().position(|(id, _)| id == tool) {
                Some(index) => index,
                None => {
                    out.push((tool.clone(), Vec::new()));
                    out.len() - 1
                }
            };
            let for_tool = &mut out[index].1;
            if !for_tool.iter().any(|(lang, _)| *lang == article.lang) {
                for_tool.push((
                    article.lang,
                    ToolLink { path: article_path(article), title: article.title.clone(), description: article.description.clone() },
                ));
            }
        }
    }
    out
}

pub fn hub_path(lang: Lang) -> &'static str {
    lang.pick("/learn/", "/es/aprende/")
}

pub fn article_path(article: &Article) -> String {
    format!("{}{}/", hub_path(article.lang), article.slug)
}

/// Every problem with the set, one line each. An empty list means the set can be built.
pub fn check_articles(articles: &[Article]) -> Vec<String> {
    let mut problems = Vec::new();
    let by_key: HashMap<(Lang, &str), &Article> = articles.iter().map(|a| ((a.lang, a.id.as_str()), a)).collect();
    let mut ids: Vec<&str> = Vec::new();
    for article in articles {
        if !ids.contains(&article.id.as_str()) {
            ids.push(&article.id);
        }
    }
    for id in &ids {
        for lang in ARTICLE_LANGS {
            if !by_key.contains_key(&(lang, *id)) {
                problems.push(format!("{id}: missing the {} version", lang.code()));
            }
        }
        if let (Some(en), Some(es)) = (by_key.get(&(Lang::En, *id)), by_key.get(&(Lang::Es, *id))) {
            if en.category != es.category {
                problems.push(format!("{id}: the category differs between languages"));
            }
            let mut en_tools = en.tools.clone();
            let mut es_tools = es.tools.clone();
            en_tools.sort();
            es_tools.sort();
            if en_tools != es_tools {
                problems.push(format!("{id}: the tools differ between languages"));
            }
        }
    }
    for lang in ARTICLE_LANGS {
        let mut seen: HashMap<&str, &str> = HashMap::new();
        for article in articles.iter().filter(|a| a.lang == lang) {
            if let Some(other) = seen.get(article.slug.as_str()) {
                problems.push(format!("{}/{}: slug \"{}\" is also used by {other}", lang.code(), article.id, article.slug));
            }
            seen.insert(&article.slug, &article.id);
        }
    }
    let menu_ids: HashSet<&str> = MENU_LEAVES.iter().map(|(id, _)| *id).collect();
    let all_ids: HashSet<&str> = ids.iter().copied().collect();
    for article in articles {
        let where_ = format!("{}/{}", article.lang.code(), article.id);
        for tool in &article.tools {
            if !menu_ids.contains(tool.as_str()) {
                problems.push(format!("{where_}: unknown tool \"{tool}\""));
            }
        }
        for id in &article.related {
            if *id == article.id {
                problems.push(format!("{where_}: lists itself as related"));
            } else if !all_ids.contains(id.as_str()) {
                problems.push(format!("{where_}: related article \"{id}\" does not exist"));
            }
        }
    }
    problems
}

/// All articles, in both languages.
pub struct Library {
    pub articles: Vec<Article>,
    by_key: BTreeMap<(Lang, String), usize>,
}

impl Library {
    pub fn new(articles: Vec<Article>) -> Library {
        let by_key = articles.iter().enumerate().map(|(index, a)| ((a.lang, a.id.clone()), index)).collect();
        Library { articles, by_key }
    }

    pub fn get(&self, id: &str, lang: Lang) -> Option<&Article> {
        self.by_key.get(&(lang, id.to_owned())).map(|index| &self.articles[*index])
    }

    /// One language's articles in hub order: by category, topic guides first, then by title.
    pub fn in_lang(&self, lang: Lang) -> Vec<&Article> {
        let options = Options { numeric: false, spanish: lang == Lang::Es };
        let mut list: Vec<&Article> = self.articles.iter().filter(|a| a.lang == lang).collect();
        list.sort_by(|p, q| {
            category_index(&p.category)
                .cmp(&category_index(&q.category))
                .then_with(|| (!p.tools.is_empty()).cmp(&!q.tools.is_empty()))
                .then_with(|| locale_compare(&p.title, &q.title, options))
        });
        list
    }
}

impl std::fmt::Debug for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Library").field("articles", &self.articles.len()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "---\ntitle: What is SPC\ndescription: A guide.\nslug: what-is-spc\ncategory: spc\ntools: stat.basic.descriptive, graph.histogram\nrelated: \nupdated: 2026-12-01\n---\n\n## Hello\n\nText.\n";

    #[test]
    fn reads_front_matter() {
        let article = parse_article("what-is-spc", Lang::En, GOOD).unwrap();
        assert_eq!(article.title, "What is SPC");
        assert_eq!(article.tools, ["stat.basic.descriptive", "graph.histogram"]);
        assert!(article.related.is_empty());
        assert_eq!(article.body, "## Hello\n\nText.");
        assert_eq!(article_path(&article), "/learn/what-is-spc/");
    }

    #[test]
    fn names_the_file_when_front_matter_is_wrong() {
        let error = parse_article("x", Lang::Es, "no front matter").unwrap_err();
        assert_eq!(error.0, "content/learn/es/x.md: missing front matter between --- lines");
        let error = parse_article("x", Lang::En, &GOOD.replace("category: spc", "category: nope")).unwrap_err();
        assert_eq!(error.0, "content/learn/en/x.md: unknown category \"nope\"");
        let error = parse_article("x", Lang::En, &GOOD.replace("updated: 2026-12-01", "updated: 1 Dec")).unwrap_err();
        assert!(error.0.ends_with("\"updated\" must be YYYY-MM-DD"));
        let error = parse_article("Bad_Name", Lang::En, GOOD).unwrap_err();
        assert!(error.0.ends_with("the file name must be lowercase words and hyphens"));
    }
}
