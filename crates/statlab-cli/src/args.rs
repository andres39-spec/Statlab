//! The command line's arguments (v1's `src/node/cliArgs.ts`): which command, which files and which
//! options, or what is wrong with them. Options may come before, between or after the files; "--"
//! ends them. A recipe that brings its own data runs without a data file.
//!
//! v1 checks a locale with `Intl.getCanonicalLocales`; here the caller gives that check, since the
//! native program has no `Intl` (see `crate::locale`).

use statlab_report::i18n::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    Letter,
    A4,
}

impl Paper {
    pub fn name(self) -> &'static str {
        match self {
            Paper::Letter => "letter",
            Paper::A4 => "a4",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileOptions {
    /// Files to write, by their extension.
    pub out: Vec<String>,
    pub title: Option<String>,
    pub sheet: Option<String>,
    /// Whether the first row holds column names; detected when not given.
    pub header: Option<bool>,
    pub lang: Option<Lang>,
    pub locale: Option<String>,
    pub paper: Option<Paper>,
    pub statistics: bool,
    pub quiet: bool,
}

/// `run`, `check` and `ai-file`: the commands that read and write files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileCommandKind {
    Run,
    Check,
    AiFile,
}

impl FileCommandKind {
    pub fn name(self) -> &'static str {
        match self {
            FileCommandKind::Run => "run",
            FileCommandKind::Check => "check",
            FileCommandKind::AiFile => "ai-file",
        }
    }
}

/// v1's `FileCommand`: `run`, `check` or `ai-file`, with its files and options. `recipe` is empty
/// for `ai-file`.
#[derive(Clone, Debug, PartialEq)]
pub struct FileCommand {
    pub command: FileCommandKind,
    pub recipe: String,
    pub data: Option<String>,
    pub options: FileOptions,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CliCommand {
    Help { lang: Option<Lang> },
    Version { lang: Option<Lang> },
    File(FileCommand),
    Mcp(FileOptions),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgsError {
    NoCommand,
    UnknownCommand(String),
    UnknownOption(String),
    OptionValue(String),
    NeedsFiles(String),
    ExtraArgument(String),
    BadLang(String),
    BadPaper(String),
    BadLocale(String),
    NotForCommand { option: String, command: String },
}

const VALUED: [&str; 6] = ["--out", "--title", "--sheet", "--lang", "--locale", "--paper"];
const FLAGS: [&str; 6] = ["--header", "--no-header", "--statistics", "--quiet", "--help", "--version"];

fn short(name: &str) -> Option<&'static str> {
    Some(match name {
        "-o" => "--out",
        "-q" => "--quiet",
        "-h" => "--help",
        "-v" => "--version",
        _ => return None,
    })
}

/// The options each command uses, beyond --lang, --locale, --quiet and --help.
fn uses(command: &str) -> &'static [&'static str] {
    match command {
        "run" => &["--out", "--title", "--sheet", "--header", "--no-header", "--paper"],
        "check" => &["--sheet", "--header", "--no-header"],
        "ai-file" => &["--out", "--sheet", "--header", "--no-header", "--statistics"],
        _ => &["--paper"],
    }
}
const EVERYWHERE: [&str; 5] = ["--lang", "--locale", "--quiet", "--help", "--version"];

/// `isLang`.
pub fn lang_of(value: &str) -> Option<Lang> {
    match value {
        "en" => Some(Lang::En),
        "es" => Some(Lang::Es),
        _ => None,
    }
}

/// `parseArgs`: the command, or what is wrong with the arguments and the language asked for, if any.
pub fn parse_args(argv: &[String], valid_locale: &dyn Fn(&str) -> bool) -> Result<CliCommand, (ArgsError, Option<Lang>)> {
    let mut positional: Vec<String> = Vec::new();
    let mut used: Vec<&'static str> = Vec::new();
    let mut options = FileOptions::default();
    let mut help = false;
    let mut version = false;
    let mut problem: Option<ArgsError> = None;
    let fail = |problem: &mut Option<ArgsError>, error: ArgsError| {
        if problem.is_none() {
            *problem = Some(error);
        }
    };

    let mut i = 0;
    while i < argv.len() {
        let arg = &argv[i];
        if arg == "--" {
            positional.extend(argv[i + 1..].iter().cloned());
            break;
        }
        if !arg.starts_with('-') || arg == "-" {
            positional.push(arg.clone());
            i += 1;
            continue;
        }
        // `indexOf('=')`, for long options only.
        let equals = if arg.starts_with("--") { arg.find('=') } else { None };
        let head = equals.map_or(arg.as_str(), |at| &arg[..at]);
        let name: &str = short(head).unwrap_or(head);
        if let Some(&flag) = FLAGS.iter().find(|flag| **flag == name)
            && equals.is_none()
        {
            used.push(flag);
            match flag {
                "--help" => help = true,
                "--version" => version = true,
                "--header" | "--no-header" => options.header = Some(flag == "--header"),
                "--statistics" => options.statistics = true,
                _ => options.quiet = true,
            }
            i += 1;
            continue;
        }
        let Some(&valued) = VALUED.iter().find(|valued| **valued == name) else {
            fail(&mut problem, ArgsError::UnknownOption(head.to_owned()));
            i += 1;
            continue;
        };
        let value = match equals {
            Some(at) => Some(arg[at + 1..].to_owned()),
            None => {
                i += 1;
                argv.get(i).cloned()
            }
        };
        i += 1;
        let Some(value) = value.filter(|value| !value.is_empty()) else {
            fail(&mut problem, ArgsError::OptionValue(valued.to_owned()));
            continue;
        };
        used.push(valued);
        match valued {
            "--out" => options.out.push(value),
            "--title" => options.title = Some(value),
            "--sheet" => options.sheet = Some(value),
            "--lang" => match lang_of(&value) {
                Some(lang) => options.lang = Some(lang),
                None => fail(&mut problem, ArgsError::BadLang(value)),
            },
            "--locale" => {
                if valid_locale(&value) {
                    options.locale = Some(value);
                } else {
                    fail(&mut problem, ArgsError::BadLocale(value));
                }
            }
            _ => match value.as_str() {
                "letter" => options.paper = Some(Paper::Letter),
                "a4" => options.paper = Some(Paper::A4),
                _ => fail(&mut problem, ArgsError::BadPaper(value)),
            },
        }
    }

    let lang = options.lang;
    if help || (argv.is_empty() && problem.is_none()) {
        return Ok(CliCommand::Help { lang });
    }
    if version {
        return Ok(CliCommand::Version { lang });
    }
    if let Some(problem) = problem {
        return Err((problem, lang));
    }

    let mut positional = positional.into_iter();
    let Some(command) = positional.next() else { return Err((ArgsError::NoCommand, lang)) };
    let files: Vec<String> = positional.collect();
    match command.as_str() {
        "help" => return Ok(CliCommand::Help { lang }),
        "version" => return Ok(CliCommand::Version { lang }),
        "run" | "check" | "ai-file" | "mcp" => {}
        _ => return Err((ArgsError::UnknownCommand(command), lang)),
    }
    if let Some(stray) = used.iter().find(|option| !EVERYWHERE.contains(option) && !uses(&command).contains(option)) {
        return Err((ArgsError::NotForCommand { option: (*stray).to_owned(), command }, lang));
    }
    match command.as_str() {
        "mcp" => match files.first() {
            Some(file) => Err((ArgsError::ExtraArgument(file.clone()), lang)),
            None => Ok(CliCommand::Mcp(options)),
        },
        "ai-file" => match files.get(1) {
            Some(file) => Err((ArgsError::ExtraArgument(file.clone()), lang)),
            None => Ok(CliCommand::File(FileCommand {
                command: FileCommandKind::AiFile,
                recipe: String::new(),
                data: files.into_iter().next(),
                options,
            })),
        },
        _ => {
            if files.is_empty() {
                return Err((ArgsError::NeedsFiles(command), lang));
            }
            if let Some(file) = files.get(2) {
                return Err((ArgsError::ExtraArgument(file.clone()), lang));
            }
            let mut files = files.into_iter();
            let kind = if command == "run" { FileCommandKind::Run } else { FileCommandKind::Check };
            Ok(CliCommand::File(FileCommand { command: kind, recipe: files.next().unwrap_or_default(), data: files.next(), options }))
        }
    }
}
