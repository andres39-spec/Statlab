//! `cargo xtask build`: the whole site into dist/, as Cloudflare serves it. In place of v1's Vite
//! build and its plugins (vite.config.ts and scripts/vite/), each step a translation of theirs:
//!
//! - the WebAssembly (`cargo xtask wasm`), then the page: index.html with the app's start (the
//!   settings the interface reads and the few lines that load it), its stylesheet and fonts, and
//!   the interface, the engine's worker and the Learn demos under /assets/ with a hash of their
//!   contents in their names;
//! - the Learn site (`learn.ts`), Help › Examples and the files for AI assistants (`examples.ts`,
//!   with the Rust engine where v1 ran the Python one), the command line's npm package (`cli.ts`),
//!   the service worker (`serviceWorker.ts`), what `public/` holds and the licenses of the fonts;
//! - and the check against Cloudflare's free plan (`limits.ts`).
//!
//! Where it differs from v1: a file's hash is the start of its SHA-256 in hexadecimal; the
//! stylesheet is stripped of comments and indentation rather than minified by Lightning CSS; and the
//! message shown when the interface can't load is in both languages, where v1 chose one.

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use statlab_data::files::project::project_to_json;
use statlab_data::json::{self, Js};
use statlab_data::worksheet::empty_worksheet;
use statlab_report::examples::ai_file::{AiFileOptions, LearnSummary, Via, ai_file};
use statlab_report::examples::build::{BuiltExample, EXAMPLE_AUTHOR, StepRun, build_example, example_paper};
use statlab_report::examples::example::{Example, example_path};
use statlab_report::examples::recipe_strings as recipes;
use statlab_report::examples::{examples, examples_date};
use statlab_report::i18n::{Lang, translate};
use statlab_report::scripts::analyses::AnalysisRun;
use statlab_report::scripts::steps::{StepRunOptions, run_analysis_entry};
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ResultView, result_view};
use statlab_report::writers::document::{AnalysisEntry, LearnLink, OutputEntry, ProjectInfo, ReportInput, ReportSettings, build_report};
use statlab_report::writers::html::{Paper, report_html};
use statlab_report::writers::pdf::report_pdf;
use statlab_site::articles::ToolLink;
use statlab_site::learning::read_lesson_sources;
use statlab_site::site::{build_site, read_formula_links, read_sources, read_tool_links};

use crate::limits::{ASSET_LIMITS, ASSET_WARNING, AssetFile, asset_problems, asset_summary, asset_warnings, github_report};
use crate::practice::practice_files;
use crate::tarball::{TarFile, tar_gz};
use crate::{Result, cli_version, root, sha256};

/// Where the site is built, from the repository's root.
pub const DIST: &str = "dist";
/// The comment of index.html that the build replaces with the lines that start the interface.
const PAGE_SCRIPT: &str =
    "<!-- statlab:start: cargo xtask build writes the app's settings here, and the script that loads it into the head. -->";
/// Root files the app uses on every visit: its icons and web app manifest (v1's `ROOT_FILES`).
fn is_root_file(name: &str) -> bool {
    let icon = name.strip_prefix("icon-").and_then(|rest| rest.strip_suffix(".png"));
    matches!(name, "favicon.ico" | "favicon.svg" | "apple-touch-icon.png" | "manifest.webmanifest")
        || icon.is_some_and(|middle| !middle.is_empty() && middle.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
}

fn io<T>(path: &Path, result: std::io::Result<T>) -> Result<T> {
    result.map_err(|error| format!("{}: {error}", path.display()))
}

fn read(path: &Path) -> Result<Vec<u8>> {
    io(path, fs::read(path))
}

fn read_text(path: &Path) -> Result<String> {
    io(path, fs::read_to_string(path))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The site being built: the files written so far, by their path from its root.
struct Site {
    dist: PathBuf,
    files: Vec<(String, Vec<u8>)>,
}

impl Site {
    fn write(&mut self, path: &str, data: Vec<u8>) -> Result<()> {
        if self.files.iter().any(|(written, _)| written == path) {
            return Err(format!("{path} is written twice"));
        }
        let to = self.dist.join(path);
        if let Some(folder) = to.parent() {
            io(folder, fs::create_dir_all(folder))?;
        }
        io(&to, fs::write(&to, &data))?;
        self.files.push((path.to_owned(), data));
        Ok(())
    }

    /// A file under assets/ with a hash of its contents in its name, which never changes once
    /// served; its path from the site's root, such as `assets/learn-1a2b3c4d.css`.
    fn asset(&mut self, name: &str, extension: &str, data: Vec<u8>) -> Result<String> {
        let path = format!("assets/{name}-{}.{extension}", &hex(&sha256(&data))[..8]);
        self.write(&path, data)?;
        Ok(path)
    }
}

/// Every file under `folder`, as paths relative to it with forward slashes, in order.
pub fn files_under(folder: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(relative) = stack.pop() {
        let at = folder.join(&relative);
        for entry in io(&at, fs::read_dir(&at))? {
            let entry = io(&at, entry)?;
            let path = relative.join(entry.file_name());
            if io(&entry.path(), entry.file_type())?.is_dir() {
                stack.push(path);
            } else {
                found.push(path.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Comments and indentation out of a stylesheet, its rules unchanged.
pub fn strip_css(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut chars = css.chars().peekable();
    let mut quote = None;
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                out.push(c);
                if c == '\\' {
                    out.extend(chars.next());
                } else if c == q {
                    quote = None;
                }
            }
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                out.push(c);
            }
            None if c == '/' && chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            None => out.push(c),
        }
    }
    let lines: Vec<&str> = out.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

/// JSON for a `<script type="application/json">`: `<` escaped, so no text in it can end the script.
pub fn script_json(value: &Value) -> String {
    value.to_string().replace('<', "\\u003c")
}

/// The commit a build says it is: Workers Builds' short hash, or `dev`.
fn commit() -> String {
    std::env::var("WORKERS_CI_COMMIT_SHA")
        .ok()
        .filter(|sha| !sha.is_empty())
        .map_or_else(|| "dev".to_owned(), |sha| sha.chars().take(7).collect())
}

/// Today in UTC, as YYYY-MM-DD.
fn today() -> String {
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |since| since.as_millis() as f64);
    statlab_data::js::to_iso_string(millis).map_or_else(String::new, |iso| iso[..10].to_owned())
}

fn site_lang(lang: Lang) -> statlab_site::Lang {
    match lang {
        Lang::En => statlab_site::Lang::En,
        Lang::Es => statlab_site::Lang::Es,
    }
}

/// The Learn site's links for the app: `learnLinks`, `formulaLinks` and `learnSummaries`, as v1's
/// virtual modules gave them.
fn links_json(
    tools: &[(String, Vec<(statlab_site::Lang, ToolLink)>)],
    formulas: &statlab_site::formula_sections::FormulaLinks,
) -> (Value, Value, Value) {
    let mut links = Map::new();
    let mut summaries = Map::new();
    for (tool, by_lang) in tools {
        let mut link = Map::new();
        let mut summary = Map::new();
        for (lang, found) in by_lang {
            link.insert(lang.code().to_owned(), json!({ "path": found.path, "title": found.title }));
            summary.insert(lang.code().to_owned(), json!({ "path": found.path, "description": found.description }));
        }
        links.insert(tool.clone(), Value::Object(link));
        summaries.insert(tool.clone(), Value::Object(summary));
    }
    let mut formula_links = Map::new();
    for (tool, by_lang) in formulas {
        let paths: Map<String, Value> = by_lang.iter().map(|(lang, path)| (lang.code().to_owned(), json!(path))).collect();
        formula_links.insert(tool.clone(), Value::Object(paths));
    }
    (Value::Object(links), Value::Object(formula_links), Value::Object(summaries))
}

/// The project workspace's tools (P4) link to the article each names (`ToolDef::learn`), keyed by
/// its Project menu command, for the tool editor's link. Only the page has them: the articles do
/// not list the workspace's tools, which are not analyses, so the AI files leave them out.
fn add_workspace_links(links: &mut Value, sources: &[statlab_site::site::ArticleSource]) {
    let Value::Object(links) = links else { return };
    for def in statlab_data::workspace::tools().filter(|def| !def.learn.is_empty()) {
        let mut by_lang = Map::new();
        for source in sources.iter().filter(|source| source.id == def.learn) {
            let Ok(article) = statlab_site::articles::parse_article(&source.id, source.lang, &source.text) else { continue };
            let path = statlab_site::articles::article_path(&article);
            by_lang.insert(source.lang.code().to_owned(), json!({ "path": path, "title": article.title }));
        }
        let id = format!("project.{}.{}", def.family.id(), def.kind);
        if !by_lang.is_empty() && !links.contains_key(&id) {
            links.insert(id, Value::Object(by_lang));
        }
    }
}

fn find_link<'a>(tools: &'a [(String, Vec<(statlab_site::Lang, ToolLink)>)], tool: &str, lang: statlab_site::Lang) -> Option<&'a ToolLink> {
    let by_lang = &tools.iter().find(|(id, _)| id == tool)?.1;
    by_lang.iter().find(|(at, _)| *at == lang).map(|(_, link)| link)
}

/// A value of the examples' JSON read as one of the report's types.
fn from_js<T: serde::de::DeserializeOwned>(value: &Js, what: &str) -> Result<T> {
    serde_json::from_str(&json::stringify(value)).map_err(|error| format!("The examples' {what}: {error}"))
}

/// The analyses run as the app runs them, in the Rust engine.
pub(crate) fn engine(run: &AnalysisRun) -> Result<Js> {
    let input = json::stringify(&json::from_serde(&run.input));
    let output = statlab_engine::run(&run.command, &input).map_err(|error| error.to_string())?;
    json::parse(&output).map_err(|error| format!("The engine's output: {error}"))
}

/// An example built as Help › Examples opens it, each step run in the Rust engine.
pub(crate) fn run_example(example: &Example, lang: Lang) -> Result<BuiltExample> {
    let natural = |a: &str, b: &str| -> Ordering { statlab_data::collate::natural_compare(a, b) };
    let mut engine = engine;
    let mut run_step = |step: StepRun| {
        let options = StepRunOptions {
            worksheet: step.worksheet,
            regional: step.regional,
            natural: &natural,
            now: step.now,
            author: Some(step.author),
        };
        run_analysis_entry(step.id, step.settings, &options, &mut engine, "")
    };
    build_example(example, lang, &mut run_step, examples_date()).map_err(|error| format!("Example {}: {error}", example.id))
}

/// Help › Examples (v1's `exampleFiles`): for each example and language, the project file Help ›
/// Examples opens, and its report as a web page and a PDF.
fn write_examples(site: &mut Site, tools: &[(String, Vec<(statlab_site::Lang, ToolLink)>)], app: &str) -> Result<()> {
    let now = examples_date();
    for example in examples() {
        for lang in [Lang::En, Lang::Es] {
            let built = run_example(&example, lang)?;
            let project = project_to_json(&built.content, now, EXAMPLE_AUTHOR, app)?;

            let report = &built.report;
            let info: ProjectInfo = from_js(&report.info, "project details")?;
            let entries: Vec<OutputEntry> = report.entries.iter().map(|entry| from_js(entry, "output entries")).collect::<Result<_>>()?;
            let settings: ReportSettings = from_js(&built.content.report, "report settings")?;
            let regional = report.regional;
            let view_of = |entry: &AnalysisEntry| -> ResultView {
                match entry.status.get("result").map(AnalysisResult::from_value) {
                    Some(Ok(result)) => result_view(&result, regional, lang),
                    _ => ResultView {
                        plain: Vec::new(),
                        details: Vec::new(),
                        tables: Vec::new(),
                        graphs: Vec::new(),
                        explain: Vec::new(),
                        glossary: Vec::new(),
                    },
                }
            };
            // v1's `learnLink`: the article in the report's language, or else in English.
            let learn = |tool: &str, lang: Lang| -> Option<LearnLink> {
                find_link(tools, tool, site_lang(lang))
                    .or_else(|| find_link(tools, tool, statlab_site::Lang::En))
                    .map(|link| LearnLink { path: link.path.clone(), title: link.title.clone() })
            };
            let input = ReportInput {
                info,
                entries: &entries,
                worksheet: report.worksheet.clone(),
                author: report.author.clone(),
                file_name: Some(report.file_name.clone()),
                regional,
                lang,
                now: report.now,
                // The examples are built in UTC, as on the build machines.
                time_zone_offset: 0.0,
                learn_link: Some(&learn),
                view_of: &view_of,
                // An example with a project workspace (the fill weights) reports as a storyboard.
                workspace: (!statlab_data::workspace::is_empty(&built.content.workspace)).then_some(&built.content.workspace),
            };
            let doc = build_report(&input, &settings);
            let paper = if example_paper(lang) == "a4" { Paper::A4 } else { Paper::Letter };
            let path = |extension: &str| example_path(example.file, lang, extension)[1..].to_owned();
            site.write(&path(".statlab"), project.into_bytes())?;
            site.write(&path(".html"), report_html(&doc, paper, None).into_bytes())?;
            site.write(&path(".pdf"), report_pdf(&doc, paper, now)?)?;
        }
    }
    Ok(())
}

/// The file for AI assistants, as StatLab makes it with an empty worksheet, at /ai/<its name> in
/// each language (v1's `aiFiles`).
fn write_ai_files(site: &mut Site, tools: &[(String, Vec<(statlab_site::Lang, ToolLink)>)], app: &str, date: &str) -> Result<()> {
    let empty = empty_worksheet();
    for lang in [Lang::En, Lang::Es] {
        let summaries = |tool: &str, lang: Lang| -> Option<LearnSummary> {
            find_link(tools, tool, site_lang(lang))
                .map(|link| LearnSummary { path: link.path.clone(), description: link.description.clone() })
        };
        let text = ai_file(&AiFileOptions {
            worksheet: &empty,
            lang,
            statistics: false,
            build: app,
            date,
            via: Via::Chat,
            summaries: &summaries,
        })?;
        site.write(&format!("ai/{}", translate(&recipes::aiFileName, lang, &[])), text.into_bytes())?;
    }
    Ok(())
}

/// The npm package's README (v1's, in scripts/vite/cli.ts).
fn cli_readme(version: &str) -> String {
    format!(
        "# StatLab command line

Runs StatLab recipes on data files and writes the reports, on your computer: the same checks,
analyses and reports as File › Run recipe at https://statlab.cc, written in Rust and compiled to
WebAssembly. The data never leaves your computer, and nothing is downloaded: every analysis runs
here. Native programs for Windows, macOS and Linux are on GitHub's releases page.

    npx -y https://statlab.cc/cli/statlab-{version}.tgz run recipe.json data.csv -o report.pdf
    npm install -g https://statlab.cc/cli/statlab.tgz
    statlab help

npx keeps the copy it downloads from an address; each version has its own address, so the newest
command is always the one at https://statlab.cc/learn/recipes/. Installed with npm, run the same
npm install -g again to update.

Ejecuta recetas de StatLab sobre archivos de datos y escribe los reportes, en tu computadora.
Ayuda en español: `statlab help --lang es`.

More / Más: https://statlab.cc/learn/recipes/ · https://statlab.cc/es/aprende/recetas/
GNU AGPL version 3 (LICENSE); what StatLab makes for you is yours. Third-party licenses: THIRD-PARTY-LICENSES.md.
"
    )
}

/// The command line as an npm package, at this version's address and at the newest one (v1's
/// `cli.ts`): the command line compiled to WebAssembly for Node, the few lines that start it, its
/// README and the licenses, every file dated as `npm pack` dates them.
fn write_cli(site: &mut Site, root: &Path) -> Result<()> {
    let version =
        cli_version(&read_text(&root.join("crates/statlab-cli/src/lib.rs"))?).ok_or("crates/statlab-cli/src/lib.rs has no CLI_VERSION")?;
    // JSON.stringify(manifest, null, 2), its keys in v1's order.
    let manifest = format!(
        r#"{{
  "name": "statlab",
  "version": {},
  "description": "StatLab’s command line: run StatLab recipes on data files and write the reports, on your computer.",
  "license": "AGPL-3.0-only",
  "homepage": "https://statlab.cc/learn/recipes/",
  "repository": {{
    "type": "git",
    "url": "git+https://github.com/andres39-spec/Statlab.git"
  }},
  "bin": {{
    "statlab": "statlab.cjs"
  }},
  "engines": {{
    "node": ">=22"
  }}
}}
"#,
        Value::String(version.clone())
    );
    let launcher = read(&root.join("crates/statlab-cli/npm/statlab.cjs"))?;
    let glue = read(&root.join("src/node/rust/statlab_cli.js"))?;
    let wasm = read(&root.join("src/node/rust/statlab_cli_bg.wasm"))?;
    let readme = cli_readme(&version);
    let license = read(&root.join("LICENSE"))?;
    let licenses = read(&root.join("public/licenses/rust.txt"))?;
    let file = |name, data, executable| TarFile { name, data, executable };
    let archive = tar_gz(
        &[
            file("package/package.json", manifest.as_bytes(), false),
            file("package/statlab.cjs", &launcher, true),
            file("package/statlab_cli.js", &glue, false),
            file("package/statlab_cli_bg.wasm", &wasm, false),
            file("package/README.md", readme.as_bytes(), false),
            file("package/LICENSE", &license, false),
            file("package/THIRD-PARTY-LICENSES.md", &licenses, false),
        ],
        // Date.UTC(1985, 9, 26, 8, 15), as npm pack gives them, so a build is reproducible.
        499_162_500,
    )?;
    site.write(&format!("cli/statlab-{version}.tgz"), archive.clone())?;
    site.write("cli/statlab.tgz", archive)
}

/// The licenses of what the page bundles besides the Rust crates: the Sora font, in the words
/// Vite's license file used.
fn third_party_licenses(root: &Path) -> Result<String> {
    let license = read_text(&root.join("src/fonts/LICENSE"))?;
    Ok(format!(
        "# Licenses\n\nThe app bundles dependencies which contain the following licenses:\n\n## @fontsource-variable/sora - 5.3.0 (OFL-1.1)\n\n{}\n",
        license.trim_end()
    ))
}

/// The files the service worker caches when it installs, as site paths (v1's `precachePaths`):
/// the app's page, as "/", everything under assets/ and the icons.
pub fn precache_paths(files: &[String]) -> Vec<String> {
    let mut paths: Vec<String> = files
        .iter()
        .filter_map(|file| {
            if file == "index.html" {
                Some("/".to_owned())
            } else if file.starts_with("assets/") || is_root_file(file) {
                Some(format!("/{file}"))
            } else {
                None
            }
        })
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// Base64, for the service worker's WebAssembly inside its script.
pub fn base64(data: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &byte)| n | u32::from(byte) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(DIGITS[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// sw.js (v1's `serviceWorker.ts`): the service worker compiled from Rust (crates/statlab-web's
/// `sw` feature), its WebAssembly inside the script so it starts at once, with the files to cache
/// and a version that changes whenever one of them does.
fn write_service_worker(site: &mut Site, root: &Path) -> Result<()> {
    let mut names: Vec<String> = site.files.iter().map(|(path, _)| path.clone()).collect();
    for file in files_under(&root.join("public"))? {
        if !names.contains(&file) {
            names.push(file);
        }
    }
    let paths = precache_paths(&names);
    if !paths.iter().any(|path| path == "/") {
        return Err("The service worker found no index.html to cache.".to_owned());
    }
    let mut hashed = Vec::new();
    for path in &paths {
        let file = if path == "/" { "index.html" } else { &path[1..] };
        let data = match site.files.iter().find(|(written, _)| written == file) {
            Some((_, data)) => data.clone(),
            None => read(&root.join("public").join(file))?,
        };
        hashed.extend_from_slice(path.as_bytes());
        hashed.push(0);
        hashed.extend_from_slice(&data);
        hashed.push(0);
    }
    let version = hex(&sha256(&hashed))[..12].to_owned();
    let folder = root.join("src/sw/rust");
    let glue = read_text(&folder.join("statlab_sw.js"))?;
    let wasm = read(&folder.join("statlab_sw_bg.wasm"))?;
    let build = json!({ "version": version, "paths": paths });
    let script = format!(
        "{}\nwasm_bindgen.initSync({{ module: Uint8Array.from(atob(\"{}\"), (c) => c.charCodeAt(0)) }});\nwasm_bindgen.serve({});\n",
        glue.trim_end(),
        base64(&wasm),
        build
    );
    site.write("sw.js", script.into_bytes())
}

/// The page's script, the only JavaScript of the app that is not wasm-bindgen's: a file of its own, since
/// the site's rules (`public/_headers`) run no script written in the page. In the head, so before
/// the page is first drawn, it gives the page its language, theme and text size and leaves the welcome
/// page out when the person turned it off (or the address opens an exercise). Then it loads the first screen
/// (statlab-web's `first`) and, behind it, the interface, which takes its place; if the interface
/// can't load, it tries again until it can, and says so where there is no first screen to use meanwhile.
fn start_js(first: &(String, String), interface: &(String, String)) -> String {
    include_str!("start.js")
        .replace("FIRST_GLUE", &format!("/{}", first.0))
        .replace("FIRST_WASM", &format!("/{}", first.1))
        .replace("INTERFACE_GLUE", &format!("/{}", interface.0))
        .replace("INTERFACE_WASM", &format!("/{}", interface.1))
}

/// The page: index.html with its stylesheet, the settings the interface starts with, the script that
/// loads it and the message that script shows if it can't.
fn page_html(template: &str, css: &str, start: &Value, script: &str) -> Result<String> {
    let failure = "<p id=\"start-failure\" class=\"start-failure\" role=\"alert\" hidden>StatLab couldn't start. Reload the page; if it still \
         fails, try a recent version of Chrome, Edge, Firefox or Safari. <span lang=\"es\">StatLab no pudo iniciar. Recarga la página; si sigue \
         igual, prueba con una versión reciente de Chrome, Edge, Firefox o Safari.</span></p>";
    let root = "<div id=\"root\"></div>";
    for needed in [PAGE_SCRIPT, root, "</head>"] {
        if !template.contains(needed) {
            return Err(format!("index.html has no {needed}"));
        }
    }
    let settings = format!("<script type=\"application/json\" id=\"statlab-start\">{}</script>", script_json(start));
    Ok(template
        .replace("</head>", &format!("  <link rel=\"stylesheet\" href=\"/{css}\">\n    <script src=\"/{script}\"></script>\n  </head>"))
        .replace(PAGE_SCRIPT, &settings)
        .replace(root, &format!("{root}\n    {failure}")))
}

/// Check the built site against Cloudflare's free plan (v1's `limits.ts`), with GitHub's
/// annotations and the run's summary when it runs on GitHub Actions.
fn check_limits(site: &Site) -> Result<()> {
    let files: Vec<AssetFile> = site.files.iter().map(|(path, data)| AssetFile { path: path.clone(), bytes: data.len() as u64 }).collect();
    let problems = asset_problems(&files, &ASSET_LIMITS);
    let warnings = asset_warnings(&files, &ASSET_LIMITS, &ASSET_WARNING);
    let summary = asset_summary(&files, &ASSET_LIMITS);
    if std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true") {
        let (lines, markdown) = github_report(&summary, &warnings, &problems);
        for line in lines {
            println!("{line}");
        }
        if let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY")
            && !path.is_empty()
        {
            use std::io::Write;
            let mut file = io(Path::new(&path), fs::OpenOptions::new().create(true).append(true).open(&path))?;
            io(Path::new(&path), file.write_all(markdown.as_bytes()))?;
        }
    }
    for warning in &warnings {
        eprintln!("xtask: warning: {warning}");
    }
    if !problems.is_empty() {
        return Err(format!("The site is too large for Cloudflare's free plan:\n{}", problems.join("\n")));
    }
    println!("{summary}");
    Ok(())
}

pub fn build(args: &[String]) -> Result<()> {
    match args {
        [] => crate::wasm(&[])?,
        // The WebAssembly as `cargo xtask wasm` last built it, to try a change to the site quickly.
        [flag] if flag == "--no-wasm" => {}
        _ => return Err("Usage: cargo xtask build [--no-wasm]".to_owned()),
    }
    let root = root();
    let dist = root.join(DIST);
    if dist.exists() {
        io(&dist, fs::remove_dir_all(&dist))?;
    }
    io(&dist, fs::create_dir_all(&dist))?;
    let mut site = Site { dist: dist.clone(), files: Vec::new() };
    let app = commit();
    let date = today();

    // What public/ holds, as it is.
    for file in files_under(&root.join("public"))? {
        site.write(&file, read(&root.join("public").join(&file))?)?;
    }
    site.write("licenses/third-party.txt", third_party_licenses(&root)?.into_bytes())?;

    // The stylesheet with its fonts.
    let mut fonts = read_text(&root.join("src/fonts/sora.css"))?;
    for font in ["sora-latin-wght-normal", "sora-latin-ext-wght-normal"] {
        let path = site.asset(font, "woff2", read(&root.join(format!("src/fonts/{font}.woff2")))?)?;
        fonts = fonts.replace(&format!("./{font}.woff2"), &format!("./{}", &path["assets/".len()..]));
    }
    let css = strip_css(&format!("{fonts}\n{}", read_text(&root.join("src/styles.css"))?));
    let css = site.asset("index", "css", css.into_bytes())?;

    // The WebAssembly and the glue that loads it.
    let wasm_pair = |site: &mut Site, folder: &str, name: &str| -> Result<(String, String)> {
        let folder = root.join(folder);
        let wasm = site.asset(&format!("{name}_bg"), "wasm", read(&folder.join(format!("{name}_bg.wasm")))?)?;
        let glue = site.asset(name, "js", read(&folder.join(format!("{name}.js")))?)?;
        Ok((glue, wasm))
    };
    let interface = wasm_pair(&mut site, "src/app/rust", "statlab_interface")?;
    let first = wasm_pair(&mut site, "src/first/rust", "statlab_first")?;
    let (engine_glue, engine_wasm) = wasm_pair(&mut site, "src/engine/rust", "statlab_engine")?;
    // The engine's worker: requests that come while the WebAssembly loads wait for it.
    let worker = format!(
        "import init, {{ serve }} from \"./{}\";\nconst waiting = [];\nself.onmessage = (event) => waiting.push(event.data);\n\
         init({{ module_or_path: new URL(\"./{}\", import.meta.url) }}).then(() => serve(waiting), (error) => setTimeout(() => {{ throw error; }}));\n",
        &engine_glue["assets/".len()..],
        &engine_wasm["assets/".len()..]
    );
    let worker = site.asset("engine-worker", "js", worker.into_bytes())?;

    // The Learn site, with the script of its demos, quizzes and progress if a page has one.
    let sources = io(&root.join("content/learn"), read_sources(&root.join("content/learn")))?;
    let lesson_sources = io(&root.join("content/learn"), read_lesson_sources(&root.join("content/learn")))?;
    let learn_css = site.asset("learn", "css", read(&root.join("src/site/learn.css"))?)?;
    let (learn_glue, learn_wasm) = {
        let folder = root.join("src/site/rust");
        let wasm = read(&folder.join("statlab_learn_bg.wasm"))?;
        let glue = read(&folder.join("statlab_learn.js"))?;
        let at = |name: &str, extension: &str, data: &[u8]| format!("assets/{name}-{}.{extension}", &hex(&sha256(data))[..8]);
        (at("statlab_learn", "js", &glue), at("statlab_learn_bg", "wasm", &wasm))
    };
    let demos = format!(
        "import init from \"./{}\";\ninit({{ module_or_path: new URL(\"./{}\", import.meta.url) }});\n",
        &learn_glue["assets/".len()..],
        &learn_wasm["assets/".len()..]
    );
    let demos_path = format!("assets/learn-demos-{}.js", &hex(&sha256(demos.as_bytes()))[..8]);
    let learn = build_site(&sources, &lesson_sources, &format!("/{learn_css}"), &date, Some(&format!("/{demos_path}")));
    if !learn.problems.is_empty() {
        return Err(format!(
            "The Learn articles have {} problem(s):\n{}",
            learn.problems.len(),
            learn.problems.iter().map(|problem| format!("  - {problem}")).collect::<Vec<_>>().join("\n")
        ));
    }
    if learn.files.iter().any(|file| file.source.contains(&demos_path)) {
        wasm_pair(&mut site, "src/site/rust", "statlab_learn")?;
        site.write(&demos_path, demos.into_bytes())?;
    }
    for file in learn.files {
        site.write(&file.file_name, file.source.into_bytes())?;
    }
    for (path, data) in practice_files(&learn.lessons, &app)? {
        site.write(&path, data)?;
    }

    // The page, which starts the interface with the Learn links and the guides.
    let tools = read_tool_links(&sources);
    let (mut learn_links, formula_links, learn_summaries) = links_json(&tools, &read_formula_links(&sources));
    add_workspace_links(&mut learn_links, &sources);
    let guide = |lang: &str| -> Result<Value> {
        serde_json::from_str(&read_text(&root.join(format!("src/app/rust/guide.{lang}.json")))?).map_err(|error| error.to_string())
    };
    // The engine's own Rust for Show code, each file under assets/, so it is kept offline too.
    let rust = crate::rust_source::sources(&root)?;
    let mut rust_files = serde_json::Map::new();
    for file in &rust.files {
        let name = file.trim_start_matches("crates/").trim_end_matches(".rs").replace(['/', '_'], "-").replace("-src-", "-");
        let path = site.asset(&format!("source-{name}"), "txt", read(&root.join(file))?)?;
        rust_files.insert(file.clone(), json!(format!("/{path}")));
    }
    let revision = std::env::var("WORKERS_CI_COMMIT_SHA").ok().filter(|sha| !sha.is_empty());
    // What only the interface reads, over a megabyte with the guides: apart from the page, which so
    // arrives and shows at once.
    let more = json!({
        "rustSource": { "revision": revision, "commands": rust.commands, "files": rust_files },
        "guides": { "en": guide("en")?, "es": guide("es")? },
        "learnLinks": learn_links,
        "formulaLinks": formula_links,
        "learnSummaries": learn_summaries,
    });
    let more = site.asset("more", "json", more.to_string().into_bytes())?;
    let start = json!({ "commit": app, "worker": format!("/{worker}"), "serviceWorker": true, "more": format!("/{more}") });
    let script = site.asset("start", "js", start_js(&first, &interface).into_bytes())?;
    let page = page_html(&read_text(&root.join("index.html"))?, &css, &start, &script)?;
    site.write("index.html", page.into_bytes())?;

    write_ai_files(&mut site, &tools, &app, &date)?;
    write_examples(&mut site, &tools, &app)?;
    write_cli(&mut site, &root)?;
    write_service_worker(&mut site, &root)?;
    println!("Built the site into {DIST}/ ({} files, commit {app}).", site.files.len());
    check_limits(&site)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v1's `src/node/aiFiles.test.ts`: the site publishes the file for AI assistants, so someone
    /// who has never opened StatLab can give it to their assistant.
    #[test]
    fn publishes_the_file_for_ai_assistants_at_ai_in_each_language_made_with_an_empty_worksheet() {
        let sources = read_sources(&super::super::root().join("content/learn")).unwrap();
        let dist = std::env::temp_dir().join(format!("statlab-ai-files-{}", std::process::id()));
        let mut site = Site { dist: dist.clone(), files: Vec::new() };
        write_ai_files(&mut site, &read_tool_links(&sources), "abc1234", "2026-12-03").unwrap();
        _ = fs::remove_dir_all(&dist);
        let paths: Vec<&str> = site.files.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(paths, ["ai/statlab-for-ai-assistants.md", "ai/statlab-para-asistentes-de-ia.md"]);
        let [en, es] = [0, 1].map(|i| String::from_utf8(site.files[i].1.clone()).unwrap());
        assert!(en.starts_with("# StatLab for AI assistants\n\nMade by StatLab SPC (build abc1234) on 2026-12-03."), "{}", &en[..200]);
        assert!(en.contains("StatLab hasn’t seen any data yet"));
        assert!(es.starts_with("# StatLab para asistentes de IA\n"));
    }

    #[test]
    fn strips_comments_and_indentation_from_css() {
        let css = "/* the app */\n.a {\n  color: red; /* why */\n  content: '/* kept */';\n}\n\n\n.b{x:\"a\\\"/*\"}\n";
        assert_eq!(strip_css(css), ".a {\ncolor: red;\ncontent: '/* kept */';\n}\n.b{x:\"a\\\"/*\"}\n");
    }

    #[test]
    fn keeps_the_start_settings_from_ending_their_script() {
        let text = script_json(&json!({ "html": "</script><p>" }));
        assert!(!text.contains('<'));
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), json!({ "html": "</script><p>" }));
    }

    /// v1's precache tests (src/sw/precache.test.ts).
    #[test]
    fn caches_the_page_assets_and_icons() {
        let files: Vec<String> = [
            "index.html",
            "assets/index-abc.js",
            "assets/statlab_engine_bg-1.wasm",
            "favicon.ico",
            "favicon.svg",
            "apple-touch-icon.png",
            "icon-192.png",
            "icon-maskable-512.png",
            "manifest.webmanifest",
            "og-image.jpg",
            "learn/index.html",
            "sitemap.xml",
            "_headers",
            "sw.js",
            "icon-.png",
        ]
        .map(str::to_owned)
        .to_vec();
        assert_eq!(
            precache_paths(&files),
            [
                "/",
                "/apple-touch-icon.png",
                "/assets/index-abc.js",
                "/assets/statlab_engine_bg-1.wasm",
                "/favicon.ico",
                "/favicon.svg",
                "/icon-192.png",
                "/icon-maskable-512.png",
                "/manifest.webmanifest"
            ]
        );
    }

    #[test]
    fn writes_base64() {
        for (data, text) in
            [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
        {
            assert_eq!(base64(data.as_bytes()), text);
        }
        assert_eq!(base64(&[0xff, 0xfe, 0x00]), "//4A");
    }

    #[test]
    fn puts_the_start_into_the_page() {
        let template = format!("<head>\n  </head><body><div id=\"root\"></div>\n    {PAGE_SCRIPT}</body>");
        let page = page_html(&template, "assets/index-1.css", &json!({ "commit": "dev" }), "assets/start-3.js").unwrap();
        assert!(page.contains(
            "<link rel=\"stylesheet\" href=\"/assets/index-1.css\">\n    <script src=\"/assets/start-3.js\"></script>\n  </head>"
        ));
        assert!(page.contains(r#"<script type="application/json" id="statlab-start">{"commit":"dev"}</script>"#));
        assert!(page.contains("<div id=\"root\"></div>\n    <p id=\"start-failure\""));
        assert!(!page.contains("statlab:start"));
        assert!(page_html("<head></head>", "a", &json!({}), "b").is_err());
    }

    #[test]
    fn starts_the_first_screen_and_the_interface() {
        let pair = |name: &str| (format!("assets/{name}-1.js"), format!("assets/{name}_bg-2.wasm"));
        let script = start_js(&pair("first"), &pair("whole"));
        for path in ["/assets/first-1.js", "/assets/first_bg-2.wasm", "/assets/whole-1.js", "/assets/whole_bg-2.wasm"] {
            assert_eq!(script.matches(&format!("\"{path}\"")).count(), 1, "{path}");
        }
        assert!(!script.contains("FIRST_") && !script.contains("INTERFACE_"));
        // The names it reads the browser's storage by are the app's.
        let preferences = include_str!("../../crates/statlab-web/src/preferences.rs");
        let bars = include_str!("../../crates/statlab-web/src/ui/bars.rs");
        assert!(script.contains("\"statlab.preferences\"") && preferences.contains("\"statlab.preferences\""));
        assert!(script.contains("\"statlab.lang\"") && bars.contains("\"statlab.lang\""));
    }
}
