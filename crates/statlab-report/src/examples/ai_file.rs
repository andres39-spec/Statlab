//! Assistant › Don’t know where to start? (v1's `src/recipes/aiFile.ts`): a Markdown file that teaches an
//! AI assistant to interview a person who may not know StatLab, gather their data and write their
//! whole project as one recipe (data, details, notes and analyses), which StatLab opens and runs,
//! ready for a report. Its words are in `aiGuide.<lang>.md`; the lists come from the commands
//! themselves (their settings' shapes, defaults, notes and rules), the menus (what works and what
//! is planned) and the Learn articles, so it never offers a setting StatLab would refuse. Made in
//! the app, it holds the worksheet's column names and types (summary statistics only if the person
//! asks), never its values.
//!
//! One difference from v1: `fillTemplate` knows only the flags and values it is given, where v1's
//! `in` also finds the names every JavaScript object has (`toString`, `constructor`…), which no
//! template uses.

use std::collections::HashSet;

use statlab_core::distribution_catalog::{DISTRIBUTION_IDS, ParameterKind};
use statlab_data::format::format_date;
use statlab_data::js;
use statlab_data::recipe::{MAX_STEPS, json_inline, recipe_defaults, recipe_text};
use statlab_data::recipe_data::{MAX_DATA_COLUMNS, MAX_DATA_VALUES};
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::results::ANALYSIS_IDS;
use statlab_data::settings::shape_of;
use statlab_data::source::column_ref;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet, row_count, used_column_count};

use super::ai_example::ai_example;
use super::docs;
use super::menus::{MENUS, MenuEntry, MenuLeaf, MenuNode};
use super::number_format::format_number;
use super::recipe_strings as words;
use crate::i18n::{Lang, Localized, strings as ui, translate};

/// `SITE` (v1's `src/site/articles.ts`): where the Learn articles live.
pub const SITE: &str = "https://statlab.cc";

const GUIDE_EN: &str = include_str!("aiGuide.en.md");
const GUIDE_ES: &str = include_str!("aiGuide.es.md");

/// Where the assistant reads the file: in a chat, from a file the person gives it (the default), or
/// from StatLab's MCP server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Via {
    Chat,
    Mcp,
}

/// A tool's Learn article in one language, as `virtual:learn-summaries` gives it: made at build
/// time from `content/learn/`, so the file's maker passes it in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LearnSummary {
    pub path: String,
    pub description: String,
}

/// The Learn article about a menu tool in a language, if it has one.
pub type LearnSummaries<'a> = dyn Fn(&str, Lang) -> Option<LearnSummary> + 'a;

pub struct AiFileOptions<'a> {
    pub worksheet: &'a Worksheet,
    pub lang: Lang,
    /// Add each column's summary statistics (mean, standard deviation, range; distinct values;
    /// first and last date).
    pub statistics: bool,
    /// The app's build, to tell which StatLab made the file.
    pub build: &'a str,
    /// Today, as YYYY-MM-DD.
    pub date: &'a str,
    pub via: Via,
    pub summaries: &'a LearnSummaries<'a>,
}

struct Trail {
    id: String,
    leaf: MenuLeaf,
    path: Vec<MenuNode>,
}

/// Every menu command with the menus leading to it, in menu order.
fn trails() -> Vec<Trail> {
    fn walk(entries: &[MenuEntry], path: &[MenuNode], out: &mut Vec<Trail>) {
        for entry in entries {
            let node = match entry {
                MenuEntry::Separator => continue,
                MenuEntry::Leaf(leaf) => MenuNode::Leaf(*leaf),
                MenuEntry::Submenu(submenu) => MenuNode::Submenu(*submenu),
            };
            let mut here = path.to_vec();
            here.push(node);
            match entry {
                MenuEntry::Submenu(submenu) => walk(submenu.children, &here, out),
                MenuEntry::Leaf(leaf) => {
                    let id = here.iter().map(MenuNode::id).collect::<Vec<_>>().join(".");
                    out.push(Trail { id, leaf: *leaf, path: here });
                }
                MenuEntry::Separator => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(MENUS, &[], &mut out);
    out
}

fn label(node: &MenuNode, lang: Lang) -> String {
    let text = node.label().get(lang);
    text.strip_suffix('…').unwrap_or(text).to_owned()
}

fn menu_path(path: &[MenuNode], lang: Lang) -> String {
    path.iter().map(|node| label(node, lang)).collect::<Vec<_>>().join(" › ")
}

/// `short`: a number as short as it can be while keeping six significant digits.
fn short(value: f64) -> String {
    js::number_to_string(js::number(&js::to_precision(value, 6)))
}

/// `{ decimal: '.', dateOrder: 'ymd' }`.
const ISO: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Ymd };

fn t(text: Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    translate(&text, lang, vars)
}

/// `new Set(values).size`: how many different values, strings by their text and numbers by
/// SameValueZero.
fn distinct(values: &[&Value]) -> usize {
    let mut seen: HashSet<(bool, String)> = HashSet::new();
    for value in values {
        let key = match value {
            Value::Text(text) => (true, text.clone()),
            Value::Number(x) if x.is_nan() => (false, "NaN".to_owned()),
            Value::Number(x) => (false, (if *x == 0.0 { 0.0 } else { *x }).to_bits().to_string()),
        };
        seen.insert(key);
    }
    seen.len()
}

fn column_line(worksheet: &Worksheet, index: usize, column: &Column, lang: Lang, statistics: bool) -> String {
    let present: Vec<&Value> = column.values.iter().flatten().collect();
    let kind = t(
        match column.kind {
            ColumnType::Numeric => words::aiTypeNumeric,
            ColumnType::Text => words::aiTypeText,
            ColumnType::Date => words::aiTypeDate,
        },
        lang,
        &[],
    );
    let name = format!(
        "`{}`{}",
        column_ref(worksheet, index),
        if column.name.is_empty() { format!(" {}", t(words::aiNoName, lang, &[])) } else { String::new() }
    );
    let count = present.len().to_string();
    let missing = (column.values.len() - present.len()).to_string();
    let mut parts = vec![t(words::aiValues, lang, &[("count", &count), ("missing", &missing)])];
    if statistics && !present.is_empty() {
        if column.kind == ColumnType::Text {
            parts.push(t(words::aiTextStatistics, lang, &[("count", &distinct(&present).to_string())]));
        } else {
            let numbers: Vec<f64> = present
                .iter()
                .filter_map(|value| match value {
                    Value::Number(x) if x.is_finite() => Some(*x),
                    _ => None,
                })
                .collect();
            let min = numbers.iter().fold(f64::INFINITY, |result, &value| js::min(result, value));
            let max = numbers.iter().fold(f64::NEG_INFINITY, |result, &value| js::max(result, value));
            if column.kind == ColumnType::Date {
                parts.push(t(words::aiDateStatistics, lang, &[("first", &format_date(min, ISO)), ("last", &format_date(max, ISO))]));
            } else {
                let count = numbers.len() as f64;
                let mean = numbers.iter().fold(0.0, |sum, value| sum + value) / count;
                let sd = if numbers.len() > 1 {
                    (numbers.iter().fold(0.0, |sum, value| sum + js::pow(value - mean, 2.0)) / (count - 1.0)).sqrt()
                } else {
                    f64::NAN
                };
                let sd = if sd.is_finite() { short(sd) } else { "*".to_owned() };
                parts.push(t(
                    words::aiNumericStatistics,
                    lang,
                    &[("mean", &short(mean)), ("sd", &sd), ("min", &short(min)), ("max", &short(max))],
                ));
            }
        }
    }
    format!("- {name}: {kind}; {}", parts.join("; "))
}

/// `worksheetLines`: the worksheet's columns, one line each: name, type, how many values and how
/// many missing, and statistics if asked.
pub fn worksheet_lines(worksheet: &Worksheet, lang: Lang, statistics: bool) -> Vec<String> {
    let count = used_column_count(worksheet);
    worksheet.columns[..count]
        .iter()
        .enumerate()
        .filter(|(_, column)| !column.name.is_empty() || !column.values.is_empty())
        .map(|(index, column)| column_line(worksheet, index, column, lang, statistics))
        .collect()
}

fn kinds(kind: ParameterKind) -> Localized {
    match kind {
        ParameterKind::Real => words::aiKindReal,
        ParameterKind::Positive => words::aiKindPositive,
        ParameterKind::Probability => words::aiKindProbability,
        ParameterKind::Count => words::aiKindCount,
        ParameterKind::Whole => words::aiKindWhole,
    }
}

/// `PARAMETER_LABELS` (v1's `src/i18n/distributionText.ts`): each distribution parameter's name.
pub fn parameter_label(id: &str) -> Option<Localized> {
    Some(match id {
        "mean" => ui::paramMean,
        "sd" => ui::paramSd,
        "location" => ui::paramLocation,
        "scale" => ui::paramScale,
        "shape" => ui::paramShape,
        "threshold" => ui::paramThreshold,
        "a" => ui::paramA,
        "b" => ui::paramB,
        "lower" => ui::paramLower,
        "upper" => ui::paramUpper,
        "df" => ui::paramDf,
        "df1" => ui::paramDf1,
        "df2" => ui::paramDf2,
        "trials" => ui::paramTrials,
        "probability" => ui::paramProbability,
        "minimum" => ui::paramMinimum,
        "maximum" => ui::paramMaximum,
        _ => return None,
    })
}

/// The parameters `PARAMETER_LABELS` names, in v1's order.
pub const PARAMETER_IDS: [&str; 17] = [
    "mean",
    "sd",
    "location",
    "scale",
    "shape",
    "threshold",
    "a",
    "b",
    "lower",
    "upper",
    "df",
    "df1",
    "df2",
    "trials",
    "probability",
    "minimum",
    "maximum",
];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// A line `<!-- if flag -->` or `<!-- if !flag -->`: whether it is negated, and the flag.
fn condition(line: &str) -> Option<(bool, &str)> {
    let inner = line.strip_prefix("<!-- if ")?.strip_suffix(" -->")?;
    let (negated, name) = match inner.strip_prefix('!') {
        Some(name) => (true, name),
        None => (false, inner),
    };
    (!name.is_empty() && name.chars().all(is_word)).then_some((negated, name))
}

/// `fillTemplate`: keep the lines inside `<!-- if flag -->` … `<!-- end -->` (or `<!-- if !flag -->`)
/// when the flag says so, blocks nesting, then put each `{{value}}` in.
pub fn fill_template(template: &str, flags: &[(&str, bool)], values: &[(&str, String)]) -> Result<String, String> {
    let mut open: Vec<bool> = Vec::new();
    let mut kept: Vec<&str> = Vec::new();
    for line in template.split('\n') {
        if let Some((negated, name)) = condition(line) {
            let flag = flags.iter().find(|(known, _)| *known == name).ok_or_else(|| format!("Unknown flag: {name}"))?;
            open.push(flag.1 != negated);
        } else if line == "<!-- end -->" {
            if open.pop().is_none() {
                return Err("An <!-- end --> without its <!-- if -->".to_owned());
            }
        } else if open.iter().all(|&kept| kept) {
            kept.push(line);
        }
    }
    if !open.is_empty() {
        return Err("An <!-- if --> without its <!-- end -->".to_owned());
    }
    let joined = kept.join("\n");
    // `.replace(/\{\{(\w+)\}\}/g, …)`: each placeholder, left to right; what goes in is not read again.
    let mut filled = String::with_capacity(joined.len());
    let mut rest = joined.as_str();
    while let Some(at) = rest.find("{{") {
        let after = &rest[at + 2..];
        let name_length = after.find(|c: char| !is_word(c)).unwrap_or(after.len());
        if name_length > 0 && after[name_length..].starts_with("}}") {
            let name = &after[..name_length];
            let value = values.iter().find(|(known, _)| *known == name).ok_or_else(|| format!("Unknown placeholder: {name}"))?;
            filled.push_str(&rest[..at]);
            filled.push_str(&value.1);
            rest = &after[name_length + 2..];
        } else {
            filled.push_str(&rest[..at + 1]);
            rest = &rest[at + 1..];
        }
    }
    filled.push_str(rest);
    // `.replace(/\n{3,}/g, '\n\n')`.
    let mut out = String::with_capacity(filled.len());
    let mut breaks = 0;
    for c in filled.chars() {
        if c == '\n' {
            breaks += 1;
            continue;
        }
        out.push_str(if breaks >= 3 { "\n\n" } else { &"\n\n"[..breaks] });
        breaks = 0;
        out.push(c);
    }
    out.push_str(if breaks >= 3 { "\n\n" } else { &"\n\n"[..breaks] });
    Ok(out)
}

/// `trimEnd`.
fn trim_end(text: &str) -> &str {
    text.trim_end_matches(js::is_space)
}

/// Every command in menu order, with its settings, defaults, notes and rules.
fn commands_text(lang: Lang, summaries: &LearnSummaries) -> String {
    let mut lines: Vec<String> = Vec::new();
    for Trail { id, path, .. } in trails() {
        if !ANALYSIS_IDS.contains(&id.as_str()) {
            continue;
        }
        let about = match summaries(&id, lang) {
            Some(summary) => format!(" {} [{}]({SITE}{})", summary.description, t(words::aiLearnMore, lang, &[]), summary.path),
            None => String::new(),
        };
        lines.extend([format!("### {}", menu_path(&path, lang)), String::new(), format!("`{id}`.{about}"), String::new()]);
        let shape = shape_of(&id);
        let defaults = recipe_defaults(&id);
        let notes = docs::notes(&id);
        for (key, field) in shape.as_ref().map_or(&[][..], |shape| shape.fields()) {
            let given = match defaults.iter().find(|(known, _)| known == key) {
                None => t(words::aiRequired, lang, &[]),
                Some((_, fallback)) => t(words::aiDefault, lang, &[("value", &json_inline(fallback))]),
            };
            // `t(notes[key])`: a note for every field (`undefined` would fail in v1).
            let note = notes.iter().find(|(known, _)| known == key).map_or("", |(_, note)| note.get(lang));
            lines.push(format!("- `{key}`: {}; {given}. {note}", field.doc(true)));
        }
        if let Some(rules) = docs::rules(&id) {
            lines.extend([String::new(), t(words::aiRules, lang, &[("rules", rules.get(lang))])]);
        }
        lines.push(String::new());
    }
    trim_end(&lines.join("\n")).to_owned()
}

/// The menu commands not built yet, by menu and phase.
fn planned_text(lang: Lang) -> String {
    let mut groups: Vec<(String, &'static str, Vec<String>)> = Vec::new();
    for Trail { leaf, path, .. } in trails() {
        let Some(phase) = leaf.phase else { continue };
        let menu = menu_path(&path[..path.len() - 1], lang);
        let name = label(&MenuNode::Leaf(leaf), lang);
        match groups.iter_mut().find(|(known, known_phase, _)| *known == menu && *known_phase == phase) {
            Some(group) => group.2.push(name),
            None => groups.push((menu, phase, vec![name])),
        }
    }
    groups
        .iter()
        .map(|(menu, phase, commands)| {
            format!("- {}", t(words::aiPlannedGroup, lang, &[("menu", menu), ("phase", phase), ("commands", &commands.join(", "))]))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `aiFile`: the file, in the interface language.
pub fn ai_file(options: &AiFileOptions) -> Result<String, String> {
    let AiFileOptions { worksheet, lang, statistics, build, date, via, summaries } = *options;
    let columns = worksheet_lines(worksheet, lang, statistics);
    let planned = planned_text(lang);
    let rows = row_count(worksheet);
    let size = t(words::aiWorksheetSize, lang, &[("columns", &columns.len().to_string()), ("rows", &rows.to_string())]);
    let tests = [ui::ccTest1, ui::ccTest2, ui::ccTest3, ui::ccTest4, ui::ccTest5, ui::ccTest6, ui::ccTest7, ui::ccTest8]
        .iter()
        .enumerate()
        .map(|(index, text)| format!("{}. {}", index + 1, t(*text, lang, &[])))
        .collect::<Vec<_>>();
    let distributions = DISTRIBUTION_IDS
        .iter()
        .map(|id| {
            let params = id
                .spec()
                .params
                .iter()
                .map(|param| {
                    let name = parameter_label(param.id).map_or(String::new(), |label| t(label, lang, &[]).to_lowercase());
                    format!("{name} ({})", t(kinds(param.kind), lang, &[]))
                })
                .collect::<Vec<_>>();
            format!("- \"{}\": {}", id.as_str(), params.join(", "))
        })
        .collect::<Vec<_>>();
    let example = ["```json".to_owned(), trim_end(&recipe_text(&ai_example(lang))).to_owned(), "```".to_owned()].join("\n");
    fill_template(
        match lang {
            Lang::En => GUIDE_EN,
            Lang::Es => GUIDE_ES,
        },
        &[
            ("chat", via == Via::Chat),
            ("mcp", via == Via::Mcp),
            ("worksheet", !columns.is_empty()),
            ("statistics", statistics),
            // Since P12 no menu command waits for a phase, until the next one is planned.
            ("planned", !planned.is_empty()),
        ],
        &[
            ("build", build.to_owned()),
            ("date", date.to_owned()),
            ("size", size),
            ("columns", columns.join("\n")),
            ("example", example),
            ("maxSteps", MAX_STEPS.to_string()),
            ("maxColumns", format_number(MAX_DATA_COLUMNS as f64, lang)),
            ("maxValues", format_number(MAX_DATA_VALUES as f64, lang)),
            ("commands", commands_text(lang, summaries)),
            ("tests", tests.join("\n")),
            ("distributions", distributions.join("\n")),
            ("planned", planned),
        ],
    )
}
