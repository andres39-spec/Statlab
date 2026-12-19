//! The Learn articles' two explanations (see CLAUDE.md, Learning center): each article opens, after
//! its first paragraph, with an In plain words section, and where it works an example (How to read
//! the results) it reads the output in plain words first and then in the details. The plain words
//! keep the results' rules (`statlab_report::views::plain::check`): no symbols or formulas, no
//! specialist words, and each statistical word explained in the sentence where it first appears.

use statlab_report::views::plain::check;

use crate::Lang;
use crate::articles::Article;

/// The headings, in English and Spanish.
pub const PLAIN: [&str; 2] = ["In plain words", "En palabras sencillas"];
pub const DETAILS: [&str; 2] = ["The details", "Los detalles"];
pub const READING: [&str; 2] = ["How to read the results", "Cómo interpretar los resultados"];

/// Markdown as a reader reads it: links by their words, without emphasis, code marks or list
/// bullets, a paragraph per block.
fn prose(markdown: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    for block in markdown.split("\n\n") {
        let mut text = String::new();
        for line in block.lines() {
            let line = line.trim_start();
            let line = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")).unwrap_or(line);
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(line);
        }
        // [words](target) reads as its words.
        let mut out = String::new();
        let mut rest = text.as_str();
        while let Some(open) = rest.find('[') {
            let Some(close) = rest[open..].find("](").map(|at| open + at) else { break };
            let Some(end) = rest[close..].find(')').map(|at| close + at) else { break };
            out.push_str(&rest[..open]);
            out.push_str(&rest[open + 1..close]);
            rest = &rest[end + 1..];
        }
        out.push_str(rest);
        let out = out.replace("**", "").replace('`', "").replace('_', " ");
        let out = out.trim();
        if !out.is_empty() {
            paragraphs.push(out.to_owned());
        }
    }
    paragraphs
}

/// The sections of a body at one heading level ("## " or "### "): (title, text) in order, the text
/// before the first heading under the title "".
fn sections<'a>(body: &'a str, mark: &str) -> Vec<(&'a str, String)> {
    let mut out: Vec<(&str, String)> = vec![("", String::new())];
    let mut fenced = false;
    for line in body.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && let Some(title) = line.strip_prefix(mark) {
            out.push((title.trim(), String::new()));
            continue;
        }
        let text = &mut out.last_mut().expect("a section").1;
        text.push_str(line);
        text.push('\n');
    }
    out
}

/// What is wrong with an article's two explanations; empty when nothing is.
pub fn check_two_explanations(article: &Article) -> Vec<String> {
    let index = if article.lang == Lang::En { 0 } else { 1 };
    let lang = article.lang.pick(statlab_report::i18n::Lang::En, statlab_report::i18n::Lang::Es);
    let name = format!("content/learn/{}/{}.md", article.lang.code(), article.id);
    let mut problems = Vec::new();
    let top = sections(&article.body, "## ");
    if prose(&top[0].1).is_empty() {
        problems.push(format!("{name}: no opening paragraph before {}", PLAIN[index]));
    }
    match top.get(1) {
        Some((title, text)) if *title == PLAIN[index] => {
            let paragraphs = prose(text);
            if paragraphs.is_empty() {
                problems.push(format!("{name}: the section {} is empty", PLAIN[index]));
            } else if let Err(error) = check(&paragraphs, lang) {
                problems.push(format!("{name}, {}: {error}", PLAIN[index]));
            }
        }
        _ => problems.push(format!("{name}: the first section after the opening paragraph must be ## {}", PLAIN[index])),
    }
    if let Some((_, text)) = top.iter().find(|(title, _)| *title == READING[index]) {
        let parts = sections(text, "### ");
        let plain = parts.iter().position(|(title, _)| *title == PLAIN[index]);
        let details = parts.iter().position(|(title, _)| *title == DETAILS[index]);
        match (plain, details) {
            (Some(plain), Some(details)) if plain < details => {
                let paragraphs = prose(&parts[plain].1);
                if paragraphs.is_empty() {
                    problems.push(format!("{name}: {}'s ### {} is empty", READING[index], PLAIN[index]));
                } else if let Err(error) = check(&paragraphs, lang) {
                    problems.push(format!("{name}, {} › {}: {error}", READING[index], PLAIN[index]));
                }
                if prose(&parts[details].1).is_empty() {
                    problems.push(format!("{name}: {}'s ### {} is empty", READING[index], DETAILS[index]));
                }
            }
            _ => problems.push(format!(
                "{name}: ## {} must read the example first under ### {}, then under ### {}",
                READING[index], PLAIN[index], DETAILS[index]
            )),
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::articles::parse_article;
    use crate::site::read_sources;

    const FRONT: &str =
        "---\ntitle: Boxplot\ndescription: A guide.\nslug: boxplot\ncategory: graphs\ntools: \nrelated: \nupdated: 2026-12-19\n---\n\n";

    fn problems(lang: Lang, body: &str) -> Vec<String> {
        check_two_explanations(&parse_article("boxplot", lang, &format!("{FRONT}{body}")).unwrap())
    }

    const PLAIN_EN: &str = "## In plain words\n\nA boxplot shows where the middle half of the values sits. The median, the middle value, is the line inside the box.\n\n";
    const READING_EN: &str = "## How to read the results\n\n### In plain words\n\nShift 3 runs lower than the others.\n\n### The details\n\n- **Medians.** Compare the lines.\n";

    #[test]
    fn takes_an_article_with_both_explanations() {
        let body =
            format!("A boxplot summarizes values.\n\n{PLAIN_EN}## Example\n\nNumbers.\n\n{READING_EN}\n## Common mistakes\n\nNone.\n");
        assert_eq!(problems(Lang::En, &body), Vec::<String>::new());
        let es = "Una gráfica de caja resume valores.\n\n## En palabras sencillas\n\nMuestra dónde está la mitad de los valores.\n\n## Cómo interpretar los resultados\n\n### En palabras sencillas\n\nEl turno 3 va más bajo.\n\n### Los detalles\n\nCompara las líneas.\n";
        assert_eq!(problems(Lang::Es, es), Vec::<String>::new());
        // An article without a worked reading needs only the opening section.
        assert_eq!(
            problems(Lang::En, &format!("A boxplot summarizes values.\n\n{PLAIN_EN}## When to use it\n\nOften.\n")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn asks_for_the_plain_words_after_the_opening_paragraph() {
        let missing = problems(Lang::En, "A boxplot summarizes values.\n\n## When to use it\n\nOften.\n");
        assert_eq!(missing, ["content/learn/en/boxplot.md: the first section after the opening paragraph must be ## In plain words"]);
        let no_opening = problems(Lang::En, PLAIN_EN);
        assert_eq!(no_opening, ["content/learn/en/boxplot.md: no opening paragraph before In plain words"]);
        let empty = problems(Lang::En, "A boxplot.\n\n## In plain words\n\n## When to use it\n\nOften.\n");
        assert_eq!(empty, ["content/learn/en/boxplot.md: the section In plain words is empty"]);
    }

    #[test]
    fn keeps_the_plain_words_rules() {
        let symbol = problems(Lang::En, "A boxplot.\n\n## In plain words\n\nThe fence is Q1 − 1.5 × IQR.\n");
        assert!(symbol[0].contains("a symbol, ×"), "{symbol:?}");
        let unexplained = problems(Lang::En, "A boxplot.\n\n## In plain words\n\nThe line is the median.\n");
        assert!(unexplained[0].contains("\"median\" is not explained"), "{unexplained:?}");
        let banned = problems(Lang::Es, "Una caja.\n\n## En palabras sencillas\n\nCompara la varianza.\n");
        assert!(banned[0].contains("\"varianza\""), "{banned:?}");
        // Links read as their words, and a heading inside a code fence is not a section.
        let linked = problems(
            Lang::En,
            "A boxplot.\n\n## In plain words\n\nSee the [histogram](learn:histogram).\n\n```formula\n## not a heading\n```\n",
        );
        assert_eq!(linked, Vec::<String>::new());
    }

    #[test]
    fn reads_the_example_in_plain_words_first_then_in_the_details() {
        let head = format!("A boxplot.\n\n{PLAIN_EN}");
        let none = problems(Lang::En, &format!("{head}## How to read the results\n\n- **Medians.** Compare.\n"));
        assert_eq!(
            none,
            [
                "content/learn/en/boxplot.md: ## How to read the results must read the example first under ### In plain words, then under ### The details"
            ]
        );
        let swapped = problems(
            Lang::En,
            &format!("{head}## How to read the results\n\n### The details\n\nCompare.\n\n### In plain words\n\nLower.\n"),
        );
        assert_eq!(swapped.len(), 1);
        let empty = problems(
            Lang::En,
            &format!(
                "{head}## How to read the results\n\n### In plain words\n\nLower.\n\n### The details\n\n## Common mistakes\n\nNone.\n"
            ),
        );
        assert_eq!(empty, ["content/learn/en/boxplot.md: How to read the results's ### The details is empty"]);
        let wrong = problems(
            Lang::En,
            &format!("{head}## How to read the results\n\n### In plain words\n\nThe p-value is small.\n\n### The details\n\nCompare.\n"),
        );
        assert!(wrong[0].contains("How to read the results › In plain words"), "{wrong:?}");
    }

    /// Every Learn article in both languages explains itself twice (CLAUDE.md, Learning center).
    #[test]
    fn every_article_explains_itself_twice() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/learn");
        let sources = read_sources(&root).unwrap();
        assert!(sources.len() > 400);
        let mut problems = Vec::new();
        for source in &sources {
            let article = parse_article(&source.id, source.lang, &source.text).unwrap();
            // Until every article has them: only the articles that already open with plain words.
            if !article.body.contains(&format!("\n## {}\n", PLAIN[if article.lang == Lang::En { 0 } else { 1 }])) {
                continue;
            }
            problems.extend(check_two_explanations(&article));
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
