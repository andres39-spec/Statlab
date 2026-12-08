//! A command line with its files in memory under /work, as v1's tests' `fakeIo`.
#![allow(dead_code)]

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicU32, Ordering};

use statlab_cli::{Io, NaturalOrder, locale};
use statlab_data::regional::Regional;

/// 2026-12-03T12:00:00Z.
pub const NOW: f64 = 1_796_299_200_000.0;

pub const CSV: &str = "Diameter,Shift\n25.012,A\n24.998,B\n25.004,A\n25.021,B\n24.990,A\n";

pub struct FakeIo {
    pub files: BTreeMap<String, Vec<u8>>,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    pub input: VecDeque<String>,
    pub locale: String,
}

/// Entry ids, unique across every io, as v1's random ones are: a project keeps one entry per id.
static IDS: AtomicU32 = AtomicU32::new(0);

impl FakeIo {
    pub fn new(files: &[(&str, &str)]) -> Self {
        FakeIo {
            files: files.iter().map(|(name, text)| (format!("/work/{name}"), text.as_bytes().to_vec())).collect(),
            stdout: Vec::new(),
            stderr: Vec::new(),
            input: VecDeque::new(),
            locale: "en-US".to_owned(),
        }
    }

    pub fn with_locale(mut self, locale: &str) -> Self {
        self.locale = locale.to_owned();
        self
    }

    pub fn text(&self, name: &str) -> String {
        String::from_utf8_lossy(&self.files[&format!("/work/{name}")]).into_owned()
    }

    pub fn has(&self, name: &str) -> bool {
        self.files.contains_key(&format!("/work/{name}"))
    }

    pub fn run(&mut self, argv: &[&str]) -> i32 {
        let argv: Vec<String> = argv.iter().map(|arg| (*arg).to_owned()).collect();
        statlab_cli::run_cli(&argv, self)
    }
}

impl Io for FakeIo {
    fn cwd(&self) -> String {
        "/work".to_owned()
    }
    fn locale(&self) -> String {
        self.locale.clone()
    }
    fn now(&self) -> f64 {
        NOW
    }
    fn time_zone_offset(&self, _time: f64) -> f64 {
        0.0
    }
    fn resolve(&self, file: &str) -> String {
        let mut parts: Vec<&str> = Vec::new();
        let full = if file.starts_with('/') { file.to_owned() } else { format!("/work/{file}") };
        for part in full.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                part => parts.push(part),
            }
        }
        format!("/{}", parts.join("/"))
    }
    fn read_file(&mut self, path: &str) -> Result<Vec<u8>, String> {
        // A file that makes StatLab stop on an internal error, for the MCP server's tests.
        assert!(!path.ends_with("/panic.csv"), "an internal error while reading {path}");
        self.files.get(path).cloned().ok_or_else(|| format!("ENOENT: no such file or directory, open '{path}'"))
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        self.files.insert(path.to_owned(), data.to_vec());
        Ok(())
    }
    fn out(&mut self, line: &str) {
        self.stdout.push(line.to_owned());
    }
    fn err(&mut self, line: &str) {
        self.stderr.push(line.to_owned());
    }
    fn read_line(&mut self) -> Option<String> {
        self.input.pop_front()
    }
    fn regional_for(&self, locale: &str) -> Regional {
        locale::regional_for(locale)
    }
    fn valid_locale(&self, tag: &str) -> bool {
        locale::valid_locale(tag)
    }
    fn natural_order(&self) -> NaturalOrder {
        Box::new(locale::natural_compare)
    }
    fn new_entry_id(&mut self) -> String {
        format!("e-{}", IDS.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// A version 1 recipe with these steps, as JSON.
pub fn recipe(steps: &str, name: &str) -> String {
    format!(r#"{{"format":"statlab-recipe","version":1,"name":{},"steps":[{steps}]}}"#, serde_json::to_string(name).unwrap())
}

pub const DESCRIPTIVE: &str = r#"{"command":"stat.basic.descriptive","settings":{"columns":["Diameter"]}}"#;
pub const IMR: &str = r#"{"command":"stat.control-charts.individuals.i-mr","settings":{"columns":["Diameter"]}}"#;
