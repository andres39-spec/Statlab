//! v1's `src/files/project.ts`: a StatLab project file (`.statlab`), versioned JSON with everything
//! needed to pick the work up on another computer: the worksheet, the output (results, notes, what
//! was done), the project's details and the report settings.

use crate::entries::{read_entries, read_info};
use crate::files::xlsx::parse_iso_date;
use crate::js;
use crate::json::{self, Js, get, is_record, number, text};
use crate::report_settings::read_report_settings;
use crate::storage::{deserialize_js, serialize};
use crate::worksheet::Worksheet;

pub const PROJECT_EXTENSION: &str = ".statlab";
const FORMAT: &str = "statlab-project";
/// Version 2 added the output, the project details and the report settings.
const VERSION: f64 = 2.0;

/// What a project holds: the worksheet, and the rest as v1 keeps it (`info`, `output`, `report`).
pub struct ProjectContent {
    pub worksheet: Worksheet,
    pub info: Js,
    pub output: Js,
    pub report: Js,
}

/// A project read back, with when and by whom it was saved, and how many output entries were left
/// out because they were damaged or from a newer StatLab.
pub struct OpenedProject {
    pub content: ProjectContent,
    pub saved_at: Option<String>,
    pub saved_by: Option<String>,
    pub skipped: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectError {
    NotAProject,
    NewerVersion,
    Damaged,
}

impl ProjectError {
    pub fn code(self) -> &'static str {
        match self {
            ProjectError::NotAProject => "not-a-project",
            ProjectError::NewerVersion => "newer-version",
            ProjectError::Damaged => "damaged",
        }
    }
}

/// `projectToJson`: the file's text. `now` is the time it is saved, in milliseconds since 1970.
pub fn project_to_json(content: &ProjectContent, now: f64, saved_by: &str, app: &str) -> Result<String, String> {
    let saved_at = js::to_iso_string(now).ok_or("Invalid time value")?;
    // Through its text, which keeps its fields in their order, as serde_json's map would not.
    let worksheet = serde_json::to_string(&serialize(&content.worksheet)).map_err(|error| error.to_string())?;
    let worksheet = json::parse(&worksheet).map_err(|_| "The worksheet could not be written")?;
    let mut project = vec![("format", Js::String(FORMAT.to_owned())), ("version", Js::Number(VERSION)), ("savedAt", Js::String(saved_at))];
    let saved_by = js::trim(saved_by);
    if !saved_by.is_empty() {
        project.push(("savedBy", Js::String(saved_by.to_owned())));
    }
    project.extend([
        ("app", Js::String(app.to_owned())),
        ("info", content.info.clone()),
        ("worksheet", worksheet),
        ("output", content.output.clone()),
        ("report", content.report.clone()),
    ]);
    Ok(json::stringify(&Js::Object(project.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())))
}

/// `parseProject`: a project file of any version up to this one.
pub fn parse_project(source: &str) -> Result<OpenedProject, ProjectError> {
    let data = json::parse(source).map_err(|_| ProjectError::NotAProject)?;
    let data = Some(&data);
    if !is_record(data) || text(get(data, "format")) != Some(FORMAT) {
        return Err(ProjectError::NotAProject);
    }
    let version = number(get(data, "version"));
    if version.is_some_and(|version| version > VERSION) {
        return Err(ProjectError::NewerVersion);
    }
    if version != Some(1.0) && version != Some(2.0) {
        return Err(ProjectError::Damaged);
    }
    let worksheet = get(data, "worksheet").and_then(deserialize_js).ok_or(ProjectError::Damaged)?;
    let (entries, skipped) = read_entries(get(data, "output"));
    let saved_at = text(get(data, "savedAt")).filter(|time| !parse_iso_date(time).is_nan()).map(str::to_owned);
    let saved_by = text(get(data, "savedBy")).map(js::trim).filter(|name| !name.is_empty()).map(|name| js::slice(name, 0.0, Some(200.0)));
    Ok(OpenedProject {
        content: ProjectContent {
            worksheet,
            info: read_info(get(data, "info")),
            output: Js::Array(entries),
            report: read_report_settings(get(data, "report")),
        },
        saved_at,
        saved_by,
        skipped,
    })
}
