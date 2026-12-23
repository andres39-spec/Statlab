//! Show code's Rust: a program that runs StatLab's own engine, the crate `statlab-engine`, on the
//! very input that computed a result, so anyone can reproduce it and read the code behind it.

use serde_json::Value;

/// The repository whose engine the app runs.
pub const REPOSITORY: &str = "https://github.com/andres39-spec/Statlab";

/// A raw string literal holding `text`, with as many `#` as it needs so nothing in it ends it.
fn raw_string(text: &str) -> String {
    let mut hashes = 1;
    while text.contains(&format!("\"{}", "#".repeat(hashes))) {
        hashes += 1;
    }
    let fence = "#".repeat(hashes);
    format!("r{fence}\"{text}\"{fence}")
}

/// The program for `command` on `input`, its engine taken from the repository at `revision` (the
/// app's commit), or from its main branch when the build has none.
pub fn rust_program(command: &str, input: &Value, revision: Option<&str>) -> String {
    let at = match revision {
        Some(revision) => format!("--rev {revision}"),
        None => "--branch main".to_owned(),
    };
    format!(
        "// StatLab's engine computed this result in Rust; this program runs it again on the same input.\n\
         // In a new folder: cargo new statlab-check && cd statlab-check\n\
         //                  cargo add statlab-engine --git {REPOSITORY} {at}\n\
         // then put this in src/main.rs and run: cargo run --release\n\
         // The result is the JSON the app reads its tables and graphs from.\n\
         \n\
         const COMMAND: &str = \"{command}\";\n\
         const INPUT: &str = {input};\n\
         \n\
         fn main() {{\n    \
             match statlab_engine::run(COMMAND, INPUT) {{\n        \
                 Ok(result) => println!(\"{{result}}\"),\n        \
                 Err(error) => eprintln!(\"{{error}}\"),\n    \
             }}\n\
         }}\n",
        // As the app sends it, JSON.stringify's: a count of 3, not 3.0, which the engine refuses
        // for a whole number (M4 review: every control chart with tests).
        input = raw_string(&statlab_data::json::stringify(&statlab_data::json::from_serde(input))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fences_the_input_so_nothing_in_it_ends_it() {
        assert_eq!(raw_string("plain"), "r#\"plain\"#");
        assert_eq!(raw_string("a\"#b"), "r##\"a\"#b\"##");
        assert_eq!(raw_string("a\"##b\"#"), "r###\"a\"##b\"#\"###");
    }

    #[test]
    fn writes_a_program_that_runs_the_engine_on_the_input() {
        let program =
            rust_program("stat.basic.descriptive", &json!({ "columns": [{ "name": "x\"#", "values": [1.5, null] }] }), Some("abc1234"));
        assert!(program.contains("cargo add statlab-engine --git https://github.com/andres39-spec/Statlab --rev abc1234\n"));
        assert!(program.contains("const COMMAND: &str = \"stat.basic.descriptive\";\n"));
        assert!(program.contains(r###"const INPUT: &str = r##"{"columns":[{"name":"x\"#","values":[1.5,null]}]}"##;"###));
        assert!(program.contains("statlab_engine::run(COMMAND, INPUT)"));
        assert!(rust_program("calc.random", &json!({}), None).contains("--branch main\n"));
    }
}
