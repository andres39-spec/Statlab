//! Show code's Rust program runs: the engine takes the input it holds (M4 review: every control
//! chart with tests was refused, its input written with 1.0 for a count).

use statlab_cli::data::{DataOptions, read_data_file};
use statlab_data::json;
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::rust_program::rust_program;

/// The JSON a program holds between `r##"` and `"##`.
fn program_input(program: &str) -> &str {
    const PREFIX: &str = "const INPUT: &str = r";
    let rest = &program[program.find(PREFIX).unwrap() + PREFIX.len()..];
    let open = rest.find('"').unwrap();
    let hashes = &rest[..open];
    let close = format!("\"{hashes};");
    let end = rest.find(&close).unwrap();
    &rest[open + 1..end]
}

#[test]
fn a_control_charts_program_with_tests_runs() {
    let csv = b"Diameter\n25.012\n24.998\n25.004\n25.021\n24.990\n25.030\n24.985\n25.007\n";
    let data = read_data_file("d.csv", csv, &DataOptions { regional: DEFAULT_REGIONAL, sheet: None, header: Some(true) }).unwrap();
    let natural = |a: &str, b: &str| a.cmp(b);
    for (id, settings) in [
        ("stat.control-charts.individuals.i-mr", serde_json::json!({ "columns": ["Diameter"], "tests": [1, 2, 3, 4, 5, 6, 7, 8] })),
        ("stat.control-charts.individuals.i", serde_json::json!({ "columns": ["Diameter"], "tests": [1, 3] })),
    ] {
        let step = json::from_serde(&serde_json::json!({ "command": id, "settings": settings }));
        let StepCheck::Analysis { settings, .. } = check_step(&step, &data.worksheet) else { panic!("{id} is not ready") };
        let run = analysis_run(id, &data.worksheet, &json::to_serde(&settings), DEFAULT_REGIONAL, &natural).unwrap();
        let program = rust_program(&run.command, &run.input, None);
        let input = program_input(&program);
        assert!(!input.contains("1.0,"), "{input}");
        statlab_engine::run(&run.command, input).unwrap_or_else(|error| panic!("{id}: {error}"));
    }
}
