//! The command line itself (v1's `src/node/cli.ts`): read the arguments, then run, check or write
//! the file for AI assistants, saying how it goes on the terminal, or serve MCP (`crate::mcp`).
//! Each analysis runs in `statlab_engine`, where v1 started Python, so the words about downloading
//! and starting Python are gone; everything else says and writes what v1 does.

use serde::de::DeserializeOwned;
use statlab_data::files::detect::decode_text;
use statlab_data::files::project::{ProjectContent, ProjectError, project_to_json};
use statlab_data::format::column_label;
use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_data::recipe::{Recipe, RecipeError, StepCheck, check_steps, count_steps, parse_recipe};
use statlab_data::recipe_data::read_recipe_data;
use statlab_data::regional::{Decimal, Regional};
use statlab_data::worksheet::{Worksheet, empty_worksheet, row_count, used_column_count};
use statlab_report::examples::ai_file::{AiFileOptions, Via, ai_file};
use statlab_report::examples::menus::{command_title, result_title};
use statlab_report::examples::recipe_strings as recipes;
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Lang, Localized, plural, strings as ui, translate};
use statlab_report::scripts::analyses::AnalysisRun;
use statlab_report::scripts::steps::{StepRunOptions, run_steps};
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ResultView, result_view};
use statlab_report::writers::bundle::{BundleOptions, report_zip};
use statlab_report::writers::document::{
    AnalysisEntry, LearnLink, OutputEntry, ProjectInfo, ReportInput, ReportSettings, STORYBOARD, build_report, file_slug, report_items,
};
use statlab_report::writers::html::{Paper, report_html};
use statlab_report::writers::markdown::{MarkdownImages, report_markdown};
use statlab_report::writers::notebook::{NotebookResult, notebook};
use statlab_report::writers::pdf::report_pdf;
use statlab_report::writers::zip::ZipFile;

use crate::args::{ArgsError, CliCommand, FileCommand, FileCommandKind, parse_args};
use crate::data::{DataError, DataFile, DataOptions, read_data_file};
use crate::texts::{data_problem_text, error_text, problem_text, quote, recipe_log};
use crate::words;
use crate::{BUILD, CLI_VERSION, Io, cli_tarball, learn_link, learn_summary};

/// Exit statuses: every step ran; a step was not ready or failed; anything else went wrong.
pub const DONE: i32 = 0;
pub const STEPS: i32 = 1;
pub const TROUBLE: i32 = 2;

/// What `--out` can write, by extension.
pub const OUTPUTS: [&str; 6] = [".pdf", ".html", ".md", ".zip", ".statlab", ".ipynb"];

/// What an output file is, by its extension (`path.extname`).
fn output_kind(extension: &str) -> Option<&'static str> {
    let extension = extension.to_lowercase();
    OUTPUTS.iter().copied().find(|kind| *kind == extension)
}

/// A recipe file's name without its extensions, such as “shafts” for shafts.recipe.json.
fn recipe_base(base: &str) -> String {
    let lower = base.to_ascii_lowercase();
    let mut cut = base.len();
    for extension in [".json", ".txt", ".md"] {
        if lower.ends_with(extension) {
            cut = base.len() - extension.len();
            if lower[..cut].ends_with(".recipe") {
                cut -= ".recipe".len();
            }
            break;
        }
    }
    let name = &base[..cut];
    if name.is_empty() { "report".to_owned() } else { name.to_owned() }
}

/// The language: --lang, else the locale's when it is Spanish (`/^es\b/i`), else English.
pub fn lang_for(lang: Option<Lang>, locale: &str) -> Lang {
    lang.unwrap_or_else(|| {
        let bytes = locale.as_bytes();
        let spanish = bytes.len() >= 2
            && bytes[..2].eq_ignore_ascii_case(b"es")
            && bytes.get(2).is_none_or(|c| !(c.is_ascii_alphanumeric() || *c == b'_'));
        if spanish { Lang::Es } else { Lang::En }
    })
}

fn t(text: &Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    translate(text, lang, vars)
}

/// `runCli`: the command line's whole run, to its exit status.
pub fn run_cli(argv: &[String], io: &mut dyn Io) -> i32 {
    let parsed = {
        let valid = |tag: &str| io.valid_locale(tag);
        parse_args(argv, &valid)
    };
    let asked = match &parsed {
        Ok(CliCommand::Help { lang } | CliCommand::Version { lang }) => *lang,
        Ok(CliCommand::File(command)) => command.options.lang,
        Ok(CliCommand::Mcp(options)) => options.lang,
        Err((_, lang)) => *lang,
    };
    let lang = lang_for(asked, &io.locale());
    match parsed {
        Err((error, _)) => {
            let (text, vars) = args_error_text(&error);
            let vars: Vec<(&str, &str)> = vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
            io.err(&t(&text, lang, &vars));
            io.err(&t(&words::cliHelpHint, lang, &[]));
            TROUBLE
        }
        Ok(CliCommand::Version { .. }) => {
            io.out(&t(&words::cliVersion, lang, &[("version", CLI_VERSION), ("build", BUILD)]));
            DONE
        }
        Ok(CliCommand::Help { .. }) => {
            let ai = t(&recipes::aiFileName, lang, &[]);
            io.out(&t(&words::cliHelp, lang, &[("version", CLI_VERSION), ("tarball", &cli_tarball()), ("aiFile", &ai)]));
            DONE
        }
        Ok(CliCommand::Mcp(options)) => crate::mcp::serve_mcp(&options, io, lang),
        Ok(CliCommand::File(command)) => Session::new(&command, io, lang, CommandHooks::default()).run(),
    }
}

fn args_error_text(error: &ArgsError) -> (Localized, Vec<(&'static str, String)>) {
    match error {
        ArgsError::NoCommand => (words::cliNoCommand, vec![]),
        ArgsError::UnknownCommand(command) => (words::cliUnknownCommand, vec![("command", command.clone())]),
        ArgsError::UnknownOption(option) => (words::cliUnknownOption, vec![("option", option.clone())]),
        ArgsError::OptionValue(option) => (words::cliOptionValue, vec![("option", option.clone())]),
        ArgsError::NeedsFiles(command) => (words::cliNeedsFiles, vec![("command", command.clone())]),
        ArgsError::ExtraArgument(argument) => (words::cliExtraArgument, vec![("argument", argument.clone())]),
        ArgsError::BadLang(value) => (words::cliBadLang, vec![("value", value.clone())]),
        ArgsError::BadPaper(value) => (words::cliBadPaper, vec![("value", value.clone())]),
        ArgsError::BadLocale(value) => (words::cliBadLocale, vec![("value", value.clone())]),
        ArgsError::NotForCommand { option, command } => {
            (words::cliNotForCommand, vec![("option", option.clone()), ("command", command.clone())])
        }
    }
}

/// What a caller other than the terminal can give a command, and hear back from it (`crate::mcp`).
#[derive(Default)]
pub struct CommandHooks {
    /// The recipe itself, instead of reading the file the command names.
    pub recipe_text: Option<String>,
    /// Set to have the run keep the report's text (v1's `onProject` and the MCP server's
    /// `reportText`): the data and code left out, graphs by their titles.
    pub want_report_text: bool,
    /// The report's text, once every output is written.
    pub report_text: Option<String>,
}

/// `runFileCommand`: run, check or write the file for AI assistants, as the terminal would; the
/// exit status.
pub fn run_file_command(command: &FileCommand, io: &mut dyn Io, lang: Lang, hooks: &mut CommandHooks) -> i32 {
    let mut session = Session::new(command, io, lang, std::mem::take(hooks));
    let status = session.run();
    *hooks = session.hooks;
    status
}

/// `resolvePaper(paper, [locale])`: the paper asked for, or by `auto`, the one the locale's region uses.
pub fn resolve_paper(paper: &str, locale: &str) -> Paper {
    match paper {
        "letter" => Paper::Letter,
        "a4" => Paper::A4,
        _ => {
            const LETTER_REGIONS: [&str; 16] =
                ["US", "CA", "MX", "PH", "CL", "CO", "VE", "CR", "GT", "PR", "PA", "SV", "DO", "NI", "HN", "BO"];
            if let Some(region) = locale.split(['-', '_']).nth(1)
                && region.len() == 2
                && region.bytes().all(|b| b.is_ascii_alphabetic())
            {
                return if LETTER_REGIONS.contains(&region.to_ascii_uppercase().as_str()) { Paper::Letter } else { Paper::A4 };
            }
            if locale.to_lowercase().starts_with("en") { Paper::Letter } else { Paper::A4 }
        }
    }
}

/// A value as the type that reads it, through its JSON text, as `JSON.stringify` writes it: whole
/// numbers then read as integers, which the result views' counts need. Without serde_json's limit
/// of 128 levels: `json::parse` has already refused anything deeper than `json::MAX_DEPTH`, and a
/// saved result may keep an extra field nested deeper than 128, which v1 reports as it stands.
fn from_js<T: DeserializeOwned>(value: &Js, what: &str) -> Result<T, String> {
    let text = json::stringify(value);
    let mut reader = serde_json::Deserializer::from_str(&text);
    reader.disable_recursion_limit();
    T::deserialize(&mut reader).and_then(|value| reader.end().map(|()| value)).map_err(|error| format!("The {what}: {error}"))
}

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn localized(en: &str, es: &str) -> Js {
    Js::Object(vec![("en".to_owned(), s(en)), ("es".to_owned(), s(es))])
}

/// `JSON.stringify`-free truthiness of text: `a || b`.
fn or<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.is_empty() { b } else { a }
}

/// One run of run, check or ai-file.
struct Session<'a> {
    args: &'a FileCommand,
    io: &'a mut dyn Io,
    lang: Lang,
    locale: String,
    regional: Regional,
    hooks: CommandHooks,
}

impl<'a> Session<'a> {
    fn new(args: &'a FileCommand, io: &'a mut dyn Io, lang: Lang, hooks: CommandHooks) -> Self {
        let locale = args.options.locale.clone().unwrap_or_else(|| io.locale());
        let regional = io.regional_for(&locale);
        Session { args, io, lang, locale, regional, hooks }
    }

    fn t(&self, text: &Localized, vars: &[(&str, &str)]) -> String {
        t(text, self.lang, vars)
    }

    fn say(&mut self, line: &str) {
        if !self.args.options.quiet {
            self.io.out(line);
        }
    }

    fn fail(&mut self, text: &Localized, vars: &[(&str, &str)]) -> i32 {
        let line = self.t(text, vars);
        self.io.err(&line);
        TROUBLE
    }

    fn path(&self, file: &str) -> String {
        self.io.resolve(file)
    }

    fn run(&mut self) -> i32 {
        let args = self.args;
        let ai = args.command == FileCommandKind::AiFile;
        // Outputs first, so a mistake there costs nothing.
        let recipe_file = if ai || self.hooks.recipe_text.is_some() { None } else { Some(args.recipe.as_str()) };
        let inputs: Vec<String> = [recipe_file, args.data.as_deref()].into_iter().flatten().map(|file| self.path(file)).collect();
        let mut outputs: Vec<String> =
            if ai && args.options.out.is_empty() { vec![self.t(&recipes::aiFileName, &[])] } else { args.options.out.clone() };
        for file in &outputs {
            let extension = self.io.extname(file);
            let bad = if ai { extension.to_lowercase() != ".md" } else { output_kind(&extension).is_none() };
            if bad {
                return self.fail(if ai { &words::cliAiOutput } else { &words::cliBadOutput }, &[("file", file)]);
            }
            if inputs.contains(&self.path(file)) {
                return self.fail(&words::cliOutputIsInput, &[("file", file)]);
            }
        }
        if ai {
            return self.ai_file(&outputs);
        }

        let Some(recipe) = self.read_recipe(&args.recipe) else { return TROUBLE };
        let own = recipe.data.is_some();
        if own && args.data.is_some() {
            return self.fail(&words::cliDataTwice, &[("file", &args.recipe)]);
        }
        if !own && args.data.is_none() {
            return self.fail(&words::cliNeedsData, &[("file", &args.recipe)]);
        }
        // The report is named after the data, or after the recipe when it brings its own.
        let base = match &args.data {
            None => recipe_base(&self.io.basename(&args.recipe)),
            Some(data) => {
                let (name, extension) = (self.io.basename(data), self.io.extname(data));
                let name = name.strip_suffix(extension.as_str()).filter(|name| !name.is_empty()).unwrap_or(&name);
                if name.is_empty() { "report".to_owned() } else { name.to_owned() }
            }
        };
        if args.command == FileCommandKind::Run && outputs.is_empty() {
            let name = format!("{base}.pdf");
            if inputs.contains(&self.path(&name)) {
                return self.fail(&words::cliOutputIsInput, &[("file", &name)]);
            }
            outputs.push(name);
        }

        let data = match &args.data {
            None => match read_recipe_data(recipe.data.as_ref().unwrap_or(&Js::Null)) {
                Err(problems) => {
                    let line = self.t(&words::cliDataProblems, &[]);
                    self.say(&line);
                    for problem in &problems {
                        let line = format!("  ✕ {}", data_problem_text(problem, self.lang));
                        self.say(&line);
                    }
                    if args.command == FileCommandKind::Run {
                        let line = self.t(&words::cliNothingRan, &[]);
                        self.io.err(&line);
                    }
                    return STEPS;
                }
                Ok(worksheet) => {
                    let name = self.t(&words::cliRecipeData, &[]);
                    self.say_data(&name, &worksheet);
                    DataFile { worksheet, project: None, decimal_guess: None }
                }
            },
            Some(file) => match self.read_data(file) {
                Some(data) => data,
                None => return TROUBLE,
            },
        };

        let line = if recipe.name.is_empty() {
            self.t(&words::cliUnnamedRecipe, &[("file", &args.recipe)])
        } else {
            self.t(&words::cliRecipe, &[("name", &quote(&recipe.name))])
        };
        self.say(&line);
        let checks = check_steps(&recipe.steps, &data.worksheet);
        for (index, (check, step)) in checks.iter().zip(&recipe.steps).enumerate() {
            self.say_check(check, step, index);
        }
        let (commands, ready, _) = count_steps(&checks);
        let line = if commands == 0 {
            self.t(&words::cliNoAnalyses, &[])
        } else if ready < commands {
            self.t(&words::cliStepsSome, &[("ready", &ready.to_string()), ("count", &commands.to_string())])
        } else {
            self.t(&plural(commands as f64, words::cliStepsReadyOne, words::cliStepsReady), &[("count", &commands.to_string())])
        };
        self.say(&line);
        if args.command == FileCommandKind::Check {
            return if ready == commands { DONE } else { STEPS };
        }
        if ready < commands {
            let line = self.t(&words::cliNothingRan, &[]);
            self.io.err(&line);
            return STEPS;
        }
        self.run_steps(&recipe, &checks, data, &base, &outputs)
    }

    fn read(&mut self, file: &str) -> Option<Vec<u8>> {
        let path = self.path(file);
        match self.io.read_file(&path) {
            Ok(bytes) => Some(bytes),
            Err(detail) => {
                self.fail(&words::cliCantRead, &[("file", file), ("detail", &detail)]);
                None
            }
        }
    }

    fn read_recipe(&mut self, file: &str) -> Option<Recipe> {
        let text = match self.hooks.recipe_text.clone() {
            Some(text) => text,
            None => decode_text(&self.read(file)?).0,
        };
        let error = match parse_recipe(&text) {
            Ok(recipe) => return Some(recipe),
            Err(error) => error,
        };
        let problem = match &error {
            RecipeError::Project => self.t(&words::cliRecipeIsProject, &[]),
            RecipeError::Newer(version) => self.t(&words::cliRecipeNewer, &[("version", version)]),
            other => error_text(other, self.lang),
        };
        self.fail(&words::cliRecipeProblem, &[("file", file), ("problem", &problem)]);
        None
    }

    fn read_data(&mut self, file: &str) -> Option<DataFile> {
        let bytes = self.read(file)?;
        let options = DataOptions { regional: self.regional, sheet: self.args.options.sheet.as_deref(), header: self.args.options.header };
        match read_data_file(file, &bytes, &options) {
            Ok(data) => {
                self.say_data(file, &data.worksheet);
                if let Some(decimal) = data.decimal_guess {
                    let note = self.t(decimal_guess_words(decimal), &[("file", file)]);
                    self.say(&note);
                }
                Some(data)
            }
            Err(error) => {
                let line = data_error_text(&error, file, self.lang);
                self.io.err(&line);
                None
            }
        }
    }

    /// What data a recipe runs on: its rows and columns.
    fn say_data(&mut self, file: &str, worksheet: &Worksheet) {
        let count = used_column_count(worksheet);
        let line = if count == 0 {
            self.t(&words::cliNoColumns, &[("file", file)])
        } else {
            let columns: Vec<String> = worksheet.columns[..count]
                .iter()
                .enumerate()
                .map(|(index, column)| if column.name.is_empty() { column_label(index, None) } else { column.name.clone() })
                .collect();
            let rows = row_count(worksheet);
            let text = plural(rows as f64, words::cliDataRowsOne, words::cliDataRows);
            self.t(&text, &[("file", file), ("rows", &rows.to_string()), ("columns", &columns.join(", "))])
        };
        self.say(&line);
    }

    fn say_check(&mut self, check: &StepCheck, step: &Js, index: usize) {
        let number = index + 1;
        if let StepCheck::Note(text) = check {
            // `text.replace(/\s+/g, ' ')`, then at most 70 UTF-16 units.
            let mut line = String::new();
            let mut space = false;
            for c in text.chars() {
                if js::is_space(c) {
                    if !space {
                        line.push(' ');
                    }
                    space = true;
                } else {
                    line.push(c);
                    space = false;
                }
            }
            let shown = if js::length(&line) > 70 { format!("{}…", js::slice(&line, 0.0, Some(69.0))) } else { line };
            let note = self.t(&words::cliNote, &[]);
            self.say(&format!("  · {number}. {note}: {shown}"));
            return;
        }
        let command = match step.get("command") {
            Some(Js::String(command)) => command.as_str(),
            _ => "",
        };
        let id = match check {
            StepCheck::Analysis { id, .. } | StepCheck::Data { id, .. } => Some(id.as_str()),
            StepCheck::Bad { id, .. } => id.as_deref(),
            StepCheck::Note(_) => None,
        };
        let name = match id {
            Some(id) => {
                let title = result_title(id);
                match self.lang {
                    Lang::En => title.en,
                    Lang::Es => title.es,
                }
            }
            None if !command.is_empty() => command.to_owned(),
            None => self.t(&recipes::runRecipeUnnamedStep, &[("number", &number.to_string())]),
        };
        match check {
            StepCheck::Analysis { columns, .. } | StepCheck::Data { columns, .. } => {
                let columns = if columns.is_empty() { String::new() } else { format!(": {}", columns.join(", ")) };
                self.say(&format!("  ✓ {number}. {name}{columns}"));
            }
            StepCheck::Bad { problems, .. } => {
                self.say(&format!("  ✕ {number}. {name}"));
                for problem in problems {
                    let line = format!("       {}", problem_text(problem, id, self.lang));
                    self.say(&line);
                }
            }
            StepCheck::Note(_) => {}
        }
    }

    fn run_steps(&mut self, recipe: &Recipe, checks: &[StepCheck], data: DataFile, base: &str, outputs: &[String]) -> i32 {
        let natural = self.io.natural_order();
        let options =
            StepRunOptions { worksheet: &data.worksheet, regional: self.regional, natural: &*natural, now: self.io.now(), author: None };
        // Every entry's id is made first, so the steps can say how they go as they run.
        let mut ids: Vec<String> = (0..checks.len()).map(|_| self.io.new_entry_id()).collect();
        ids.reverse();
        let mut new_id = || ids.pop().unwrap_or_default();
        let mut failed = 0;
        let mut analyses = 0;
        let (lang, quiet) = (self.lang, self.args.options.quiet);
        let io = &mut *self.io;
        let mut on_entry = |entry: &Js| {
            let kind = text_of(entry.get("kind"));
            if kind == "message" && !quiet {
                // A Data or Calc command: what it did to the worksheet.
                let said = text_of(entry.get("text").and_then(|text| text.get(crate::lang_code(lang))));
                io.out(&format!("  ✓ {said}"));
            }
            if kind != "analysis" {
                return;
            }
            analyses += 1;
            let title = text_of(entry.get("title").and_then(|title| title.get(crate::lang_code(lang))));
            let status = entry.get("status");
            let state = status.and_then(|status| status.get("state"));
            let line = if matches!(state, Some(Js::String(state)) if state == "done") {
                format!("  ✓ {title}")
            } else {
                failed += 1;
                let python = matches!(state, Some(Js::String(state)) if state == "failed")
                    && matches!(status.and_then(|status| status.get("reason")), Some(Js::String(reason)) if reason == "python");
                let why = if python {
                    let message = text_of(status.and_then(|status| status.get("message")));
                    t(&ui::analysisPythonFailed, lang, &[("message", &engine_error(&message, lang))])
                } else {
                    t(&ui::analysisBadResult, lang, &[])
                };
                format!("  ✕ {title}: {why}")
            };
            if !quiet {
                io.out(&line);
            }
        };
        let (entries, worksheet) = match run_steps(checks, &options, &mut engine, &mut new_id, &mut on_entry) {
            Ok(ran) => ran,
            Err(error) => {
                self.io.err(&error);
                return TROUBLE;
            }
        };

        let args = self.args;
        let project = data.project.as_ref();
        let (commands, ..) = count_steps(checks);
        let (text, vars) = recipe_log(&recipe.name, commands, commands);
        let title = command_title("file.run-recipe");
        let ran = Js::Object(vec![
            ("id".to_owned(), s(&self.io.new_entry_id())),
            ("createdAt".to_owned(), s(&js::to_iso_string(self.io.now()).unwrap_or_default())),
            ("kind".to_owned(), s("message")),
            ("title".to_owned(), localized(&title.en, &title.es)),
            ("text".to_owned(), localized(text.en, text.es)),
            ("vars".to_owned(), Js::Object(vars.into_iter().map(|(name, value)| (name.to_owned(), Js::String(value))).collect())),
            ("tone".to_owned(), s("info")),
        ]);
        let (info_title, info_description) = match project.map(|project| &project.content.info) {
            Some(info) => (text_of(info.get("title")), text_of(info.get("description"))),
            None => (String::new(), String::new()),
        };
        let report_settings = project.map_or_else(
            || Js::Object(vec![("toggled".to_owned(), Js::Array(Vec::new())), ("paper".to_owned(), s("auto"))]),
            |project| project.content.report.clone(),
        );
        let mut output = match project.map(|project| &project.content.output) {
            Some(Js::Array(earlier)) => earlier.clone(),
            _ => Vec::new(),
        };
        output.push(ran);
        output.extend(entries);
        let title = args.options.title.clone().unwrap_or_else(|| or(or(&info_title, &recipe.name), base).to_owned());
        let info =
            Js::Object(vec![("title".to_owned(), s(&title)), ("description".to_owned(), s(or(&info_description, &recipe.description)))]);
        // The project's workspace (P4) stays with it, and its report is the storyboard.
        let workspace = project.map_or(Js::Null, |project| project.content.workspace.clone());
        // Its plant-floor station (P10) stays with it too.
        let plant_floor = project.map_or(Js::Null, |project| project.content.plant_floor.clone());
        let content = ProjectContent { worksheet, info, output: Js::Array(output), report: report_settings, workspace, plant_floor };

        let file_name = match (project, &args.data) {
            (Some(_), Some(file)) => Some(self.io.basename(file)),
            _ => None,
        };
        if let Err(status) = self.write_outputs(&content, file_name, outputs) {
            return status;
        }

        if failed == 0 {
            return DONE;
        }
        let line = self.t(&words::cliFailedSome, &[("failed", &failed.to_string()), ("count", &analyses.to_string())]);
        self.io.err(&line);
        STEPS
    }

    /// Write every output, then keep the report's text if it is wanted; the exit status if one fails.
    fn write_outputs(&mut self, content: &ProjectContent, file_name: Option<String>, outputs: &[String]) -> Result<(), i32> {
        let lang = self.lang;
        let regional = self.regional;
        let fail = |io: &mut dyn Io, file: &str, detail: &str| {
            io.err(&t(&words::cliCantWrite, lang, &[("file", file), ("detail", detail)]));
            TROUBLE
        };
        let parsed = (|| -> Result<(ProjectInfo, Vec<OutputEntry>, ReportSettings), String> {
            Ok((
                from_js(&content.info, "project's details")?,
                from_js(&content.output, "output")?,
                from_js(&content.report, "report's settings")?,
            ))
        })();
        let (info, entries, settings) = match parsed {
            Ok(parsed) => parsed,
            Err(error) => {
                self.io.err(&error);
                return Err(TROUBLE);
            }
        };
        let learn = |tool: &str, lang: Lang| -> Option<LearnLink> { learn_link(tool, lang) };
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
        let now = self.io.now();
        let input = ReportInput {
            info: info.clone(),
            entries: &entries,
            worksheet: content.worksheet.clone(),
            author: String::new(),
            file_name,
            regional,
            lang,
            now,
            time_zone_offset: self.io.time_zone_offset(now),
            learn_link: Some(&learn),
            view_of: &view_of,
            workspace: Some(&content.workspace).filter(|workspace| matches!(workspace, Js::Object(_))),
        };
        let paper = match self.args.options.paper {
            Some(crate::args::Paper::Letter) => Paper::Letter,
            Some(crate::args::Paper::A4) => Paper::A4,
            None => resolve_paper(&settings.paper, &self.locale),
        };
        for file in outputs {
            let kind = output_kind(&self.io.extname(file)).unwrap_or_default();
            let made = self.output(kind, content, &input, &settings, paper);
            let written = made.and_then(|data| self.io.write_file(&self.path(file), &data));
            if let Err(detail) = written {
                return Err(fail(self.io, file, &detail));
            }
            let line = self.t(&words::cliWrote, &[("file", file)]);
            self.say(&line);
        }
        if self.hooks.want_report_text {
            // `reportText`: the data and code left out, graphs by their titles; a project with a
            // workspace told phase by phase, unless its report settings untick the storyboard.
            let toggled = report_items(&input)
                .into_iter()
                .filter(|item| {
                    (item.key == "data" && item.default_on)
                        || (item.key == STORYBOARD && settings.toggled.iter().any(|key| key == STORYBOARD))
                })
                .map(|item| item.key)
                .collect();
            let doc = build_report(&input, &ReportSettings { toggled, paper: settings.paper.clone() });
            self.hooks.report_text = Some(report_markdown(&doc, MarkdownImages::Labels));
        }
        Ok(())
    }

    fn output(
        &self,
        kind: &str,
        content: &ProjectContent,
        input: &ReportInput,
        settings: &ReportSettings,
        paper: Paper,
    ) -> Result<Vec<u8>, String> {
        let project_text = || project_to_json(content, input.now, "", BUILD);
        Ok(match kind {
            ".statlab" => project_text()?.into_bytes(),
            ".pdf" => report_pdf(&build_report(input, settings), paper, input.now)?,
            ".html" => report_html(&build_report(input, settings), paper, None).into_bytes(),
            ".md" => report_markdown(&build_report(input, settings), MarkdownImages::Inline).into_bytes(),
            ".zip" => {
                let slug = file_slug(&input.info.title);
                let name = format!("{}.statlab", if slug.is_empty() { "project" } else { &slug });
                let project = ZipFile { name, data: project_text()?.into_bytes() };
                report_zip(input, settings, BundleOptions { paper, project: Some(project) })?
            }
            _ => {
                let results: Vec<NotebookResult> = input
                    .entries
                    .iter()
                    .filter_map(|entry| match entry {
                        OutputEntry::Analysis(entry) if json_state(&entry.status) == Some("done") => Some(NotebookResult {
                            title: entry.title.get(self.lang).to_owned(),
                            author: entry.author.clone(),
                            when: entry.updated_at.clone().unwrap_or_else(|| entry.created_at.clone()),
                            code: entry.code.clone(),
                        }),
                        _ => None,
                    })
                    .collect();
                notebook(&results, self.lang, Some(&input.info.title), input.time_zone_offset).into_bytes()
            }
        })
    }

    fn ai_file(&mut self, outputs: &[String]) -> i32 {
        let worksheet = match self.args.data.clone() {
            Some(file) => match self.read_data(&file) {
                Some(data) => data.worksheet,
                None => return TROUBLE,
            },
            None => empty_worksheet(),
        };
        let date = js::to_iso_string(self.io.now()).unwrap_or_default();
        let summaries = |tool: &str, lang: Lang| learn_summary(tool, lang);
        let options = AiFileOptions {
            worksheet: &worksheet,
            lang: self.lang,
            statistics: self.args.options.statistics,
            build: BUILD,
            date: date.get(..10).unwrap_or_default(),
            via: Via::Chat,
            summaries: &summaries,
        };
        let text = match ai_file(&options) {
            Ok(text) => text,
            Err(error) => {
                self.io.err(&error);
                return TROUBLE;
            }
        };
        for file in outputs {
            if let Err(detail) = self.io.write_file(&self.path(file), text.as_bytes()) {
                return self.fail(&words::cliCantWrite, &[("file", file), ("detail", &detail)]);
            }
            let line = self.t(&words::cliWrote, &[("file", file)]);
            self.say(&line);
        }
        DONE
    }
}

/// Runs one analysis in the Rust engine: its output, or the error it stopped with.
fn engine(run: &AnalysisRun) -> Result<Js, String> {
    // As the app sends it, JSON.stringify's: 2, not 2.0.
    let input = json::stringify(&json::from_serde(&run.input));
    let output = statlab_engine::run(&run.command, &input).map_err(|error| error.to_string())?;
    json::parse(&output).map_err(|error| format!("The engine's output: {error}"))
}

fn json_state(status: &serde_json::Value) -> Option<&str> {
    status.get("state").and_then(serde_json::Value::as_str)
}

fn text_of(value: Option<&Js>) -> String {
    match value {
        Some(Js::String(text)) => text.clone(),
        _ => String::new(),
    }
}

/// A data file's problem in words, as the terminal and the MCP tools say it.
pub fn data_error_text(error: &DataError, file: &str, lang: Lang) -> String {
    match error {
        DataError::DataKind => t(&words::cliDataKind, lang, &[("file", file)]),
        DataError::SheetOption => t(&words::cliSheetOption, lang, &[("file", file)]),
        DataError::NoSheet { sheet, sheets } => {
            let sheets: Vec<String> = sheets.iter().map(|sheet| quote(sheet)).collect();
            t(&words::cliNoSheet, lang, &[("sheet", sheet), ("sheets", &sheets.join(", "))])
        }
        DataError::Unreadable(detail) => t(&words::cliCantRead, lang, &[("file", file), ("detail", detail)]),
        DataError::Project(error) => {
            let text = match error {
                ProjectError::NewerVersion => words::cliNewerProject,
                ProjectError::Damaged => ui::errorDamagedProject,
                ProjectError::NotAProject => ui::errorNotProject,
            };
            t(&text, lang, &[("name", file)])
        }
    }
}

/// Read a data file as the command line reads it, for the MCP tools: its worksheet, or why not.
/// With the worksheet comes a note when the decimal separator was a guess.
pub fn read_data_for(io: &mut dyn Io, file: &str, options: &DataOptions, lang: Lang) -> Result<(Worksheet, Option<String>), String> {
    let bytes = io.read_file(&io.resolve(file)).map_err(|detail| t(&words::cliCantRead, lang, &[("file", file), ("detail", &detail)]))?;
    let data = read_data_file(file, &bytes, options).map_err(|error| mcp_data_error_text(&error, file, lang))?;
    let note = data.decimal_guess.map(|decimal| t(decimal_guess_words(decimal), lang, &[("file", file)]));
    Ok((data.worksheet, note))
}

/// The note for a decimal separator that nothing in a file settled.
fn decimal_guess_words(decimal: Decimal) -> &'static Localized {
    match decimal {
        Decimal::Point => &words::cliDecimalGuessPoint,
        Decimal::Comma => &words::cliDecimalGuessComma,
    }
}

/// The MCP server's words for a data file's problem: as the terminal's, but the sheets unquoted.
fn mcp_data_error_text(error: &DataError, file: &str, lang: Lang) -> String {
    match error {
        DataError::NoSheet { sheet, sheets } => t(&words::cliNoSheet, lang, &[("sheet", sheet), ("sheets", &sheets.join(", "))]),
        other => data_error_text(other, file, lang),
    }
}
