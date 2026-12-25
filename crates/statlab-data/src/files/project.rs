//! v1's `src/files/project.ts`: a StatLab project file (`.statlab`), versioned JSON with everything
//! needed to pick the work up on another computer: the worksheet, the output (results, notes, what
//! was done), the project's details and the report settings.

use std::collections::HashSet;

use crate::entries::{read_entries, read_info};
use crate::files::xlsx::parse_iso_date;
use crate::js;
use crate::json::{self, Js, get, is_record, number, text};
use crate::plant_floor::checked_station;
use crate::report_settings::read_report_settings;
use crate::storage::{deserialize_js, serialize};
use crate::worksheet::Worksheet;
use crate::workspace::{WorkspaceLoss, prune_links, read_workspace_counted};

pub const PROJECT_EXTENSION: &str = ".statlab";
const FORMAT: &str = "statlab-project";
/// Version 2 added the output, the project details and the report settings; version 3 the project
/// workspace (P4). A project without a workspace is still written as version 2, so StatLab before
/// P4 opens it; one with a workspace is version 3, which it refuses as newer rather than drop the
/// workspace without a word. In the same way one with a plant-floor station (P10) is version 4.
const VERSION: f64 = 4.0;
const WITH_WORKSPACE: f64 = 3.0;

/// What a project holds: the worksheet, the rest as v1 keeps it (`info`, `output`, `report`), and
/// the project workspace and the plant-floor station (each `null` when there is none).
pub struct ProjectContent {
    pub worksheet: Worksheet,
    pub info: Js,
    pub output: Js,
    pub report: Js,
    pub workspace: Js,
    pub plant_floor: Js,
}

/// A project read back, with when and by whom it was saved, how many output entries were left
/// out because they were damaged or from a newer StatLab, and what of its workspace was.
pub struct OpenedProject {
    pub content: ProjectContent,
    pub saved_at: Option<String>,
    pub saved_by: Option<String>,
    pub skipped: usize,
    /// The workspace's roadmap or tools that could not be read (a kind this StatLab does not know,
    /// as from a newer one), which saving the project again would lose: tell the person, as for
    /// `skipped`.
    pub workspace_loss: WorkspaceLoss,
    /// Whether its plant-floor station could not be read, which saving again would lose too.
    pub station_lost: bool,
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
    let has_workspace = matches!(content.workspace, Js::Object(_));
    let has_station = matches!(content.plant_floor, Js::Object(_));
    let version = if has_station {
        VERSION
    } else if has_workspace {
        WITH_WORKSPACE
    } else {
        2.0
    };
    let mut project = vec![("format", Js::String(FORMAT.to_owned())), ("version", Js::Number(version)), ("savedAt", Js::String(saved_at))];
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
    if has_workspace {
        project.push(("workspace", content.workspace.clone()));
    }
    if has_station {
        project.push(("plantFloor", content.plant_floor.clone()));
    }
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
    if version.is_none_or(|version| ![1.0, 2.0, WITH_WORKSPACE, VERSION].contains(&version)) {
        return Err(ProjectError::Damaged);
    }
    let worksheet = get(data, "worksheet").and_then(deserialize_js).ok_or(ProjectError::Damaged)?;
    let (entries, skipped) = read_entries(get(data, "output"));
    let saved_at = text(get(data, "savedAt")).filter(|time| !parse_iso_date(time).is_nan()).map(str::to_owned);
    let saved_by = text(get(data, "savedBy")).map(js::trim).filter(|name| !name.is_empty()).map(|name| js::slice(name, 0.0, Some(200.0)));
    let (workspace, workspace_loss) = read_workspace_counted(get(data, "workspace"));
    // A link to an entry that is not in the output (removed, or left out above) goes with it.
    let ids: HashSet<&str> = entries.iter().filter_map(|entry| text(entry.get("id"))).collect();
    let workspace = if matches!(workspace, Js::Object(_)) { prune_links(&workspace, &ids) } else { workspace };
    let (plant_floor, station_lost) = checked_station(get(data, "plantFloor"));
    Ok(OpenedProject {
        content: ProjectContent {
            worksheet,
            info: read_info(get(data, "info")),
            output: Js::Array(entries),
            report: read_report_settings(get(data, "report")),
            workspace,
            plant_floor,
        },
        saved_at,
        saved_by,
        skipped,
        workspace_loss,
        station_lost,
    })
}
