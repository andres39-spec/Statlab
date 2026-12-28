//! v1's `src/node/cliArgs.test.ts`.

use statlab_cli::args::{ArgsError, CliCommand, FileCommand, FileCommandKind, FileOptions, Paper, parse_args};
use statlab_cli::locale::valid_locale;
use statlab_report::i18n::Lang;

fn parse(argv: &[&str]) -> Result<CliCommand, (ArgsError, Option<Lang>)> {
    let argv: Vec<String> = argv.iter().map(|arg| (*arg).to_owned()).collect();
    parse_args(&argv, &valid_locale)
}

fn ok(argv: &[&str]) -> CliCommand {
    parse(argv).unwrap_or_else(|error| panic!("Expected a command, got {error:?}"))
}

fn error(argv: &[&str]) -> ArgsError {
    match parse(argv) {
        Err((error, _)) => error,
        Ok(command) => panic!("Expected an error, got {command:?}"),
    }
}

fn file(command: FileCommandKind, recipe: &str, data: Option<&str>, options: FileOptions) -> CliCommand {
    CliCommand::File(FileCommand { command, recipe: recipe.to_owned(), data: data.map(str::to_owned), options })
}

#[test]
fn reads_run_with_its_files_and_every_option() {
    let argv = [
        "run",
        "weekly.json",
        "lot 12.csv",
        "-o",
        "a.pdf",
        "--out=b.html",
        "--title",
        "Lot 12",
        "--sheet",
        "Data",
        "--no-header",
        "--lang",
        "es",
        "--locale",
        "es-MX",
        "--paper",
        "a4",
        "-q",
    ];
    let options = FileOptions {
        out: vec!["a.pdf".into(), "b.html".into()],
        title: Some("Lot 12".into()),
        sheet: Some("Data".into()),
        header: Some(false),
        lang: Some(Lang::Es),
        locale: Some("es-MX".into()),
        paper: Some(Paper::A4),
        statistics: false,
        quiet: true,
    };
    assert_eq!(ok(&argv), file(FileCommandKind::Run, "weekly.json", Some("lot 12.csv"), options));
}

#[test]
fn leaves_out_what_is_not_given() {
    assert_eq!(ok(&["check", "r.json", "d.xlsx"]), file(FileCommandKind::Check, "r.json", Some("d.xlsx"), FileOptions::default()));
    // A recipe that brings its own data needs no data file.
    let out = FileOptions { out: vec!["p.pdf".into()], ..FileOptions::default() };
    assert_eq!(ok(&["run", "project.json", "-o", "p.pdf"]), file(FileCommandKind::Run, "project.json", None, out));
    assert_eq!(
        ok(&["mcp", "--lang", "es", "--paper", "a4"]),
        CliCommand::Mcp(FileOptions { lang: Some(Lang::Es), paper: Some(Paper::A4), ..FileOptions::default() })
    );
    assert_eq!(ok(&["ai-file"]), file(FileCommandKind::AiFile, "", None, FileOptions::default()));
    let options = FileOptions { header: Some(true), statistics: true, ..FileOptions::default() };
    assert_eq!(ok(&["ai-file", "d.csv", "--statistics", "--header"]), file(FileCommandKind::AiFile, "", Some("d.csv"), options));
}

#[test]
fn takes_options_before_the_files_and_a_file_after_double_dash_even_with_a_dash() {
    let CliCommand::File(command) = ok(&["run", "--lang", "en", "r.json", "--", "-data.csv"]) else { panic!("not a file command") };
    assert_eq!((command.recipe.as_str(), command.data.as_deref(), command.options.lang), ("r.json", Some("-data.csv"), Some(Lang::En)));
}

#[test]
fn reads_help_and_version_however_they_are_asked_for() {
    for argv in [&[][..], &["help"], &["--help"], &["-h"], &["run", "--help"]] {
        assert!(matches!(ok(argv), CliCommand::Help { .. }), "{argv:?}");
    }
    for argv in [&["--version"][..], &["-v"], &["version"]] {
        assert!(matches!(ok(argv), CliCommand::Version { .. }), "{argv:?}");
    }
    assert_eq!(ok(&["help", "--lang", "es"]), CliCommand::Help { lang: Some(Lang::Es) });
}

#[test]
fn names_what_is_wrong() {
    let not_for = |option: &str, command: &str| ArgsError::NotForCommand { option: option.into(), command: command.into() };
    assert_eq!(error(&["plot"]), ArgsError::UnknownCommand("plot".into()));
    assert_eq!(error(&["--lang", "en"]), ArgsError::NoCommand);
    assert_eq!(error(&["run"]), ArgsError::NeedsFiles("run".into()));
    assert_eq!(error(&["mcp", "r.json"]), ArgsError::ExtraArgument("r.json".into()));
    assert_eq!(error(&["mcp", "--out", "x.pdf"]), not_for("--out", "mcp"));
    assert_eq!(error(&["check"]), ArgsError::NeedsFiles("check".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "e.csv"]), ArgsError::ExtraArgument("e.csv".into()));
    assert_eq!(error(&["ai-file", "d.csv", "e.csv"]), ArgsError::ExtraArgument("e.csv".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "--colour"]), ArgsError::UnknownOption("--colour".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "--out"]), ArgsError::OptionValue("--out".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "--title="]), ArgsError::OptionValue("--title".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "--lang", "fr"]), ArgsError::BadLang("fr".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "--paper", "legal"]), ArgsError::BadPaper("legal".into()));
    assert_eq!(error(&["run", "r.json", "d.csv", "--locale", "not a locale"]), ArgsError::BadLocale("not a locale".into()));
    assert_eq!(error(&["check", "r.json", "d.csv", "--statistics"]), not_for("--statistics", "check"));
    assert_eq!(error(&["check", "r.json", "d.csv", "-o", "x.pdf"]), not_for("--out", "check"));
    assert_eq!(error(&["ai-file", "--title", "x"]), not_for("--title", "ai-file"));
}

#[test]
fn keeps_the_language_of_a_bad_command_line_so_the_error_can_be_in_it() {
    assert_eq!(parse(&["plot", "--lang", "es"]), Err((ArgsError::UnknownCommand("plot".into()), Some(Lang::Es))));
}
