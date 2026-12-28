//! v1's `src/report/settings.ts`: the report's settings a project keeps, read back.

use std::collections::HashSet;

use crate::js;
use crate::json::{Js, array, get, is_one_of, is_record, text};

pub const PAPERS: &[&str] = &["auto", "letter", "a4"];

/// `readReportSettings`: the report items toggled from their defaults, and the paper.
pub fn read_report_settings(data: Option<&Js>) -> Js {
    let mut toggled = Vec::new();
    let mut paper = "auto";
    if is_record(data) {
        let mut seen = HashSet::new();
        for key in array(get(data, "toggled")).unwrap_or_default() {
            if let Js::String(key) = key
                && js::length(key) <= 200
                && seen.insert(key.as_str())
            {
                toggled.push(Js::String(key.clone()));
            }
        }
        toggled.truncate(10_000);
        if is_one_of(get(data, "paper"), PAPERS) {
            paper = text(get(data, "paper")).unwrap_or("auto");
        }
    }
    Js::Object(vec![("toggled".to_owned(), Js::Array(toggled)), ("paper".to_owned(), Js::String(paper.to_owned()))])
}
