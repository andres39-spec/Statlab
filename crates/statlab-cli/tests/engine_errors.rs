//! The engine's refusals reach a Spanish reader in Spanish: real messages from `statlab_engine::run`
//! on inputs it refuses translate whole, their numbers and names kept, and `statlab run --lang es`
//! prints them so.

mod common;

use common::{FakeIo, recipe};
use statlab_report::i18n::Lang;
use statlab_report::i18n::engine_errors::engine_error;

/// The engine's refusal of `input` for `command`.
fn refusal(command: &str, input: &str) -> String {
    statlab_engine::run(command, input).expect_err(input).to_string()
}

/// English words that would mean a sentence was left untranslated.
const ENGLISH: &[&str] = &["The ", " the ", " must ", " needs ", " takes ", " is ", " are ", " at least ", " with ", " than ", " can't "];

#[track_caller]
fn spanish(message: &str, kept: &[&str]) -> String {
    let es = engine_error(message, Lang::Es);
    assert_ne!(es, message, "{message:?} was not translated");
    for word in ENGLISH {
        assert!(!es.contains(word), "{es:?}, from {message:?}, still has {word:?}");
    }
    for piece in kept {
        assert!(message.contains(piece), "{message:?} lacks {piece:?}");
        assert!(es.contains(piece), "{es:?}, from {message:?}, lost {piece:?}");
    }
    es
}

#[test]
fn the_engines_refusals_translate_whole_and_keep_their_numbers_and_names() {
    let p = |counts: &str| {
        format!(
            r#"{{"chart":"p","charts":[{{"name":"X","counts":{counts},"sizes":[10,20,30],"stages":[0]}}],"tests":[[1,3]],"sigma":"rbar","historical":{{"mean":[null],"sigma":[null]}}}}"#
        )
    };
    let above = refusal("stat.control-charts.attributes.p", &p("[11,2,3]"));
    assert_eq!(
        spanish(&above, &["1", "11", "10"]),
        "El subgrupo 1 cuenta 11 defectuosos de 10 artículos: el conteo de una gráfica P o NP no puede ser mayor que el tamaño de su subgrupo."
    );
    let negative = refusal("stat.control-charts.attributes.p", &p("[1,-2,3]"));
    assert_eq!(
        spanish(&negative, &["2", "-2"]),
        "El subgrupo 2 tiene un conteo de -2, menor que 0: un conteo de defectuosos o de defectos no puede ser negativo."
    );

    let anom = |input: &str| refusal("stat.anova.means", input);
    assert_eq!(
        spanish(&anom(r#"{"distribution":"normal","alpha":0,"levels":[[1,2],[3,4]]}"#), &["0", "1"]),
        "El nivel de significancia debe estar entre 0 y 1."
    );
    assert_eq!(
        spanish(&anom(r#"{"distribution":"binomial","alpha":0.05,"counts":[1,20],"size":10}"#), &[]),
        "Un conteo es mayor que el tamaño de la muestra."
    );

    // A column's name stays as the person wrote it.
    let tolerance = refusal(
        "stat.quality.tolerance-intervals",
        r#"{"samples":[[25.01]],"names":["Diámetro (mm)"],"coverage":0.95,"confidence":0.95,"interval":"two-sided"}"#,
    );
    assert_eq!(spanish(&tolerance, &["Diámetro (mm)", "2"]), "Diámetro (mm) necesita al menos 2 valores.");

    let unknown = refusal("stat.nothing", "{}");
    assert_eq!(spanish(&unknown, &["stat.nothing"]), "El motor de Rust no tiene ningún comando llamado stat.nothing.");

    // A word a helper passes in reads in Spanish too.
    let one_variance =
        refusal("stat.basic.one-variance", r#"{"samples":[{"values":[1,2,3]}],"hypothesized":-1,"alternative":"not-equal","level":0.95}"#);
    assert_eq!(spanish(&one_variance, &["0"]), "La desviación estándar hipotética no es mayor que 0.");
}

#[test]
fn run_in_spanish_prints_the_engines_refusal_in_spanish() {
    let data = "Size\n-1e308\n1e308\n";
    let steps = r#"{"command":"graph.histogram","settings":{"columns":["Size"]}}"#;
    let mut io = FakeIo::new(&[("r.json", &recipe(steps, "Revisión semanal")), ("lot.csv", data)]);
    assert_eq!(io.run(&["run", "r.json", "lot.csv", "-o", "out/lot.statlab", "--lang", "es"]), 1);
    let line = io.stdout.iter().find(|line| line.starts_with("  ✕")).expect("a failed analysis");
    assert!(
        line.ends_with(
            "El motor informó un error: Estos valores están demasiado cerca de 0 o demasiado separados para dividirlos en intervalos del mismo ancho."
        ),
        "{line}"
    );
    // The project keeps the engine's own words, so it reads in either language when opened again.
    assert!(
        io.text("out/lot.statlab").contains("These values are too close to 0 or too far apart to divide into intervals of equal width.")
    );
}
