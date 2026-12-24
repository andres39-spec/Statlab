//! The project workspace (P4): a roadmap of phases (DMAIC, dominant-cause search, 8D and the rest),
//! each with its tollgate, the tools filled in along the way (a charter, a SIPOC, a fishbone, an FMEA,
//! a control plan…) and the analyses of the Output pane attached to a phase. It lives in the project
//! file beside the worksheet and the output, as JSON that `read_workspace` checks field by field, so a
//! damaged or newer file loses only what it cannot read.
//!
//! The tools are data: each is a [`ToolDef`] of fields and tables (with computed columns where a
//! tool works something out, as an FMEA's action priority or a Pugh matrix's totals), which one
//! editor draws, one writer puts in reports and one reader checks. A tool may also take its first
//! rows from the tools before it (`seed`), so the causes on a fishbone feed the cause-and-effect
//! matrix, its top inputs the FMEA and the FMEA's controls the control plan.

pub mod roadmaps;
pub mod simulate;
pub mod tools;

use std::collections::HashSet;

use crate::js;
use crate::json::{Js, array, get, is_object, number, text};

pub use roadmaps::{PhaseDef, Roadmap, roadmap, roadmaps};
pub use tools::{Check, Column, Family, FieldDef, FieldKind, Section, TableDef, ToolDef, tool, tools};

/// A phrase in both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    pub en: &'static str,
    pub es: &'static str,
}

impl Words {
    pub const fn new(en: &'static str, es: &'static str) -> Self {
        Words { en, es }
    }

    pub fn get(self, lang: &str) -> &'static str {
        if lang == "es" { self.es } else { self.en }
    }
}

/// The longest text a field keeps, so a damaged file cannot stall the app.
pub const MAX_TEXT: usize = 100_000;
/// The most tools, rows and links a workspace keeps.
pub const MAX_TOOLS: usize = 500;
pub const MAX_ROWS: usize = 2_000;
pub const MAX_LINKS: usize = 5_000;

fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn string(value: &str) -> Js {
    Js::String(value.to_owned())
}

/// A text of at most `max` UTF-16 units, or `None`: for identifiers, which a cut would change into
/// another.
fn short(value: Option<&Js>, max: usize) -> Option<String> {
    let value = text(value)?;
    (value.len() <= max || js::length(value) <= max).then(|| value.to_owned())
}

/// A text cut to its first `max` UTF-16 units, never inside a character, or `None` when it is not
/// a text: what a person wrote is kept as far as the limit rather than lost whole.
fn clipped(value: Option<&Js>, max: usize) -> Option<String> {
    let value = text(value)?;
    if value.len() <= max {
        return Some(value.to_owned());
    }
    let mut units = 0;
    let end = value
        .char_indices()
        .find(|(_, c)| {
            units += c.len_utf16();
            units > max
        })
        .map_or(value.len(), |(at, _)| at);
    Some(value[..end].to_owned())
}

/// An identifier: letters, digits, `-` and `_`, at most 100 characters.
pub fn is_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 100 && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A new workspace on a roadmap: every phase open, the first current, no tools or links.
pub fn new_workspace(roadmap_id: &str) -> Option<Js> {
    let roadmap = roadmap(roadmap_id)?;
    let phases = roadmap.phases.iter().map(new_phase).collect();
    Some(object(vec![
        ("roadmap", string(roadmap.id)),
        ("current", string(roadmap.phases[0].id)),
        ("phases", Js::Array(phases)),
        ("tools", Js::Array(Vec::new())),
        ("links", Js::Array(Vec::new())),
    ]))
}

fn new_phase(phase: &PhaseDef) -> Js {
    object(vec![
        ("id", string(phase.id)),
        ("status", string("open")),
        ("checks", Js::Array(phase.checklist.iter().map(|_| Js::Bool(false)).collect())),
        ("notes", string("")),
        ("signedBy", string("")),
        ("signedAt", string("")),
    ])
}

/// Whether a workspace holds anything: none is `null`.
pub fn is_empty(workspace: &Js) -> bool {
    !matches!(workspace, Js::Object(_))
}

/// `read_workspace`: a saved workspace checked field by field, or `null` when there is none or its
/// roadmap is unknown. A phase the roadmap lacks, a tool of an unknown kind and a link to a phase
/// that does not exist are left out; a known tool's data keep only the fields its definition has.
pub fn read_workspace(data: Option<&Js>) -> Js {
    read_workspace_counted(data).0
}

/// What a saved workspace lost when it was read: whether there was one that could not be read at
/// all (its roadmap unknown, as from a newer StatLab, or not an object), and how many of its tools
/// were left out (a kind or phase this StatLab does not know, a damaged or repeated id, or past the
/// most it keeps), so the person can be told, as with Output entries left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceLoss {
    pub lost: bool,
    pub tools: usize,
}

impl WorkspaceLoss {
    pub fn any(&self) -> bool {
        self.lost || self.tools > 0
    }
}

/// [`read_workspace`], with what it left out.
pub fn read_workspace_counted(data: Option<&Js>) -> (Js, WorkspaceLoss) {
    let saved_tools = array(get(data, "tools")).map_or(0, <[Js]>::len);
    if data.is_none() || matches!(data, Some(Js::Null)) {
        return (Js::Null, WorkspaceLoss::default());
    }
    let lost = WorkspaceLoss { lost: true, tools: saved_tools };
    if !is_object(data) {
        return (Js::Null, lost);
    }
    let Some(map) = text(get(data, "roadmap")).and_then(roadmap) else { return (Js::Null, lost) };
    let saved = array(get(data, "phases")).unwrap_or_default();
    let phases: Vec<Js> = map
        .phases
        .iter()
        .map(|phase| {
            let found = saved.iter().find(|item| text(item.get("id")) == Some(phase.id));
            read_phase(phase, found)
        })
        .collect();
    let has_phase = |id: &str| map.phases.iter().any(|phase| phase.id == id);
    let current = text(get(data, "current")).filter(|id| has_phase(id)).unwrap_or(map.phases[0].id);
    let mut seen = HashSet::new();
    let tools: Vec<Js> = array(get(data, "tools"))
        .unwrap_or_default()
        .iter()
        .filter_map(|item| {
            let tool = read_tool(item, &has_phase)?;
            let id = text(tool.get("id"))?.to_owned();
            seen.insert(id).then_some(tool)
        })
        .take(MAX_TOOLS)
        .collect();
    // Each entry once, the newest link kept: link_entry adds a link at the end.
    let mut linked = HashSet::new();
    let mut links: Vec<Js> = array(get(data, "links"))
        .unwrap_or_default()
        .iter()
        .rev()
        .filter_map(|item| {
            let entry = short(item.get("entry"), 100).filter(|id| !id.is_empty())?;
            let phase = text(item.get("phase")).filter(|id| has_phase(id))?;
            linked.insert(entry.clone()).then(|| object(vec![("entry", Js::String(entry)), ("phase", string(phase))]))
        })
        .take(MAX_LINKS)
        .collect();
    links.reverse();
    let loss = WorkspaceLoss { lost: false, tools: saved_tools - tools.len() };
    let workspace = object(vec![
        ("roadmap", string(map.id)),
        ("current", string(current)),
        ("phases", Js::Array(phases)),
        ("tools", Js::Array(tools)),
        ("links", Js::Array(links)),
    ]);
    (workspace, loss)
}

/// A workspace without its links to Output entries that are not among these ids: an entry removed
/// in a StatLab that kept the link, or left out when the project was read.
pub fn prune_links(workspace: &Js, entries: &HashSet<&str>) -> Js {
    let Some(links) = array(workspace.get("links")) else { return workspace.clone() };
    let kept: Vec<Js> = links.iter().filter(|link| text(link.get("entry")).is_some_and(|entry| entries.contains(entry))).cloned().collect();
    if kept.len() == links.len() { workspace.clone() } else { with_field(workspace, "links", Js::Array(kept)) }
}

fn read_phase(phase: &PhaseDef, saved: Option<&Js>) -> Js {
    let status = if text(get(saved, "status")) == Some("passed") { "passed" } else { "open" };
    let checks = array(get(saved, "checks")).unwrap_or_default();
    let checks = (0..phase.checklist.len()).map(|i| Js::Bool(matches!(checks.get(i), Some(Js::Bool(true))))).collect();
    let field = |key| Js::String(clipped(get(saved, key), MAX_TEXT).unwrap_or_default());
    let short_field = |key| Js::String(clipped(get(saved, key), 200).unwrap_or_default());
    object(vec![
        ("id", string(phase.id)),
        ("status", string(status)),
        ("checks", Js::Array(checks)),
        ("notes", field("notes")),
        ("signedBy", short_field("signedBy")),
        ("signedAt", short_field("signedAt")),
    ])
}

fn read_tool(item: &Js, has_phase: &dyn Fn(&str) -> bool) -> Option<Js> {
    let id = short(item.get("id"), 100).filter(|id| is_id(id))?;
    let def = text(item.get("kind")).and_then(tool)?;
    let phase = text(item.get("phase")).filter(|id| has_phase(id))?;
    let title = clipped(item.get("title"), 500).unwrap_or_default();
    let mut fields = vec![
        ("id", Js::String(id)),
        ("kind", string(def.kind)),
        ("phase", string(phase)),
        ("title", Js::String(title)),
        ("data", read_data(def, item.get("data"))),
    ];
    if let Some(updated) = short(item.get("updatedAt"), 40) {
        fields.push(("updatedAt", Js::String(updated)));
    }
    Some(object(fields))
}

/// A field's value as its kind keeps it: text as a string, a number as a number or `null`, a choice
/// as one of its values or "".
fn read_value(kind: &FieldKind, value: Option<&Js>) -> Js {
    match kind {
        FieldKind::Number => match number(value) {
            Some(x) if x.is_finite() => Js::Number(x),
            _ => Js::Null,
        },
        FieldKind::Check => Js::Bool(matches!(value, Some(Js::Bool(true)))),
        FieldKind::Choice(options) => {
            let chosen = text(value).filter(|chosen| options.iter().any(|(id, _)| id == chosen));
            Js::String(chosen.unwrap_or_default().to_owned())
        }
        FieldKind::Computed(_) => Js::Null,
        FieldKind::Text | FieldKind::LongText | FieldKind::Date => Js::String(clipped(value, MAX_TEXT).unwrap_or_default()),
    }
}

/// A tool's data with every field of its definition, in order.
pub fn read_data(def: &ToolDef, data: Option<&Js>) -> Js {
    let mut fields = Vec::new();
    for section in def.sections {
        match section {
            Section::Fields { fields: defs, .. } => {
                for field in *defs {
                    if !matches!(field.kind, FieldKind::Computed(_)) {
                        fields.push((field.key, read_value(&field.kind, get(data, field.key))));
                    }
                }
            }
            Section::Table(table) => {
                let rows = array(get(data, table.key))
                    .unwrap_or_default()
                    .iter()
                    .take(MAX_ROWS)
                    .map(|row| {
                        let cells = table
                            .columns
                            .iter()
                            .filter(|column| !matches!(column.kind, FieldKind::Computed(_)))
                            .map(|column| (column.key, read_value(&column.kind, row.get(column.key))))
                            .collect();
                        object(cells)
                    })
                    .collect();
                fields.push((table.key, Js::Array(rows)));
            }
        }
    }
    object(fields)
}

/// An empty tool's data: every field blank and each table with its starting rows.
pub fn empty_data(def: &ToolDef) -> Js {
    let mut data = read_data(def, None);
    if let Js::Object(fields) = &mut data {
        for section in def.sections {
            if let Section::Table(table) = section {
                let rows = (0..table.start_rows).map(|_| empty_row(table)).collect();
                if let Some((_, value)) = fields.iter_mut().find(|(key, _)| key == table.key) {
                    *value = Js::Array(rows);
                }
            }
        }
    }
    data
}

/// A table's empty row.
pub fn empty_row(table: &TableDef) -> Js {
    object(
        table
            .columns
            .iter()
            .filter(|column| !matches!(column.kind, FieldKind::Computed(_)))
            .map(|column| (column.key, read_value(&column.kind, None)))
            .collect(),
    )
}

/// The phases' definitions of a workspace's roadmap.
pub fn workspace_roadmap(workspace: &Js) -> Option<&'static Roadmap> {
    text(workspace.get("roadmap")).and_then(roadmap)
}

/// The tools of a workspace, in order.
pub fn workspace_tools(workspace: &Js) -> &[Js] {
    array(workspace.get("tools")).unwrap_or_default()
}

/// A fresh identifier for a tool: `t` and one more than the largest number any tool has, so an id
/// is not given again while a tool with a larger one is there (undo puts a removed tool back
/// through [`restore_tool`], which renames it if its id has been taken meanwhile).
pub fn next_tool_id(workspace: &Js) -> String {
    let largest = workspace_tools(workspace)
        .iter()
        .filter_map(|tool| text(tool.get("id")))
        .filter_map(|id| id.strip_prefix('t').and_then(|n| n.parse::<u64>().ok()))
        .max()
        .unwrap_or(0);
    format!("t{}", largest.saturating_add(1))
}

/// A workspace with a removed tool put back at the end (as undo does), checked as a saved tool is,
/// and the id it has there: its own, or a fresh one when another tool has taken it since. A tool the
/// workspace cannot hold (an unknown kind, or a phase its roadmap lacks) leaves the workspace as it
/// was and gives "".
pub fn restore_tool(workspace: &Js, tool: &Js) -> (Js, String) {
    restore_tool_at(workspace, tool, usize::MAX)
}

/// [`restore_tool`] at a place in the list of tools (past the end puts it last).
pub fn restore_tool_at(workspace: &Js, tool: &Js, index: usize) -> (Js, String) {
    let Some(map) = workspace_roadmap(workspace) else { return (workspace.clone(), String::new()) };
    let has_phase = |id: &str| map.phases.iter().any(|phase| phase.id == id);
    // A tool whose id is missing or damaged is still put back, under a fresh id.
    let mut candidate = tool.clone();
    if short(tool.get("id"), 100).filter(|id| is_id(id)).is_none() {
        candidate = with_field(&candidate, "id", string("t0"));
    }
    let Some(read) = read_tool(&candidate, &has_phase) else { return (workspace.clone(), String::new()) };
    let own = text(read.get("id")).unwrap_or_default().to_owned();
    let taken = own == "t0" || workspace_tools(workspace).iter().any(|item| text(item.get("id")) == Some(own.as_str()));
    let id = if taken { next_tool_id(workspace) } else { own };
    let read = with_field(&read, "id", Js::String(id.clone()));
    let mut tools = workspace_tools(workspace).to_vec();
    tools.insert(index.min(tools.len()), read);
    (with_field(workspace, "tools", Js::Array(tools)), id)
}

/// A workspace with a field replaced.
pub fn with_field(workspace: &Js, key: &str, value: Js) -> Js {
    match workspace {
        Js::Object(fields) => {
            let mut fields = fields.clone();
            match fields.iter_mut().find(|(k, _)| k == key) {
                Some((_, slot)) => *slot = value,
                None => fields.push((key.to_owned(), value)),
            }
            Js::Object(fields)
        }
        other => other.clone(),
    }
}

/// A workspace with a new tool of a kind in a phase, its first rows taken from the tools before it
/// where the kind says how; and the new tool's id.
pub fn add_tool(workspace: &Js, kind: &str, phase: &str, title: &str, now: &str) -> Option<(Js, String)> {
    let def = tool(kind)?;
    let map = workspace_roadmap(workspace)?;
    if !map.phases.iter().any(|p| p.id == phase) {
        return None;
    }
    let id = next_tool_id(workspace);
    let data = match def.seed {
        Some(seed) => read_data(def, Some(&seed(workspace))),
        None => empty_data(def),
    };
    let title = if title.trim().is_empty() { def.name.en.to_owned() } else { title.to_owned() };
    let entry = object(vec![
        ("id", Js::String(id.clone())),
        ("kind", string(def.kind)),
        ("phase", string(phase)),
        ("title", Js::String(title)),
        ("data", data),
        ("updatedAt", string(now)),
    ]);
    let mut tools = workspace_tools(workspace).to_vec();
    tools.push(entry);
    Some((with_field(workspace, "tools", Js::Array(tools)), id))
}

/// A workspace with one tool replaced by `update` of it: the first with that id, should a damaged
/// workspace hold two.
pub fn update_tool(workspace: &Js, id: &str, update: impl Fn(&Js) -> Js) -> Js {
    let mut done = false;
    let tools = workspace_tools(workspace)
        .iter()
        .map(|item| {
            if !done && text(item.get("id")) == Some(id) {
                done = true;
                update(item)
            } else {
                item.clone()
            }
        })
        .collect();
    with_field(workspace, "tools", Js::Array(tools))
}

/// A workspace without a tool.
pub fn remove_tool(workspace: &Js, id: &str) -> Js {
    let tools = workspace_tools(workspace).iter().filter(|item| text(item.get("id")) != Some(id)).cloned().collect();
    with_field(workspace, "tools", Js::Array(tools))
}

/// A workspace with an Output entry attached to a phase (once), or detached when `phase` is `None`.
pub fn link_entry(workspace: &Js, entry: &str, phase: Option<&str>) -> Js {
    let mut links: Vec<Js> =
        array(workspace.get("links")).unwrap_or_default().iter().filter(|link| text(link.get("entry")) != Some(entry)).cloned().collect();
    if let Some(phase) = phase {
        links.push(object(vec![("entry", string(entry)), ("phase", string(phase))]));
    }
    with_field(workspace, "links", Js::Array(links))
}

/// The phase an Output entry is attached to.
pub fn entry_phase<'a>(workspace: &'a Js, entry: &str) -> Option<&'a str> {
    array(workspace.get("links"))
        .unwrap_or_default()
        .iter()
        .find(|link| text(link.get("entry")) == Some(entry))
        .and_then(|link| text(link.get("phase")))
}

/// A workspace with one phase replaced by `update` of it.
pub fn update_phase(workspace: &Js, id: &str, update: impl Fn(&Js) -> Js) -> Js {
    let phases = array(workspace.get("phases"))
        .unwrap_or_default()
        .iter()
        .map(|item| if text(item.get("id")) == Some(id) { update(item) } else { item.clone() })
        .collect();
    with_field(workspace, "phases", Js::Array(phases))
}

/// The value of a computed field or column: its function on the row (or the tool's data) and the
/// tool's data.
pub fn computed(kind: &FieldKind, row: &Js, data: &Js) -> Option<f64> {
    match kind {
        FieldKind::Computed(f) => f(row, data).filter(|x| x.is_finite()),
        _ => None,
    }
}

/// A number typed in a tool that its field does not take ([`FieldDef::is_invalid`]): the field, and
/// for a table's cell the table and the row (counted from 0).
#[derive(Clone, Copy)]
pub struct Invalid {
    pub field: &'static FieldDef,
    pub table: Option<(&'static TableDef, usize)>,
}

/// Every number typed in a tool's data that its field does not take, in the order of the form.
pub fn invalid_entries(def: &'static ToolDef, data: &Js) -> Vec<Invalid> {
    let mut found = Vec::new();
    for section in def.sections {
        match section {
            Section::Fields { fields, .. } => {
                found.extend(fields.iter().filter(|field| field.is_invalid(data)).map(|field| Invalid { field, table: None }));
            }
            Section::Table(table) => {
                for (at, item) in rows(data, table.key).iter().enumerate() {
                    for column in table.columns.iter().filter(|column| column.is_invalid(item)) {
                        found.push(Invalid { field: column, table: Some((table, at)) });
                    }
                }
            }
        }
    }
    found
}

/// A number in a row or the data, if one is there.
pub fn num(row: &Js, key: &str) -> Option<f64> {
    number(row.get(key)).filter(|x| x.is_finite())
}

/// A text in a row or the data, "" if none.
pub fn txt<'a>(row: &'a Js, key: &str) -> &'a str {
    text(row.get(key)).unwrap_or_default()
}

/// The rows of a table in a tool's data.
pub fn rows<'a>(data: &'a Js, key: &str) -> &'a [Js] {
    array(data.get(key)).unwrap_or_default()
}

/// A fingerprint of some cells of a tool's data: the fields named at the top and, in each row of a
/// table, the columns named, by FNV-1a over their kind and contents. Two data alike in those cells
/// share it; anything else in the data does not change it.
pub(crate) fn fingerprint(data: &Js, fields: &[&str], table: &str, columns: &[&str]) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    fn eat(hash: u64, byte: u8) -> u64 {
        (hash ^ u64::from(byte)).wrapping_mul(PRIME)
    }
    fn cell(mut hash: u64, value: Option<&Js>) -> u64 {
        match value {
            Some(Js::String(text)) => {
                hash = eat(hash, 1);
                for &byte in text.as_bytes() {
                    hash = eat(hash, byte);
                }
                // The end of the text, so "ab" then "c" is not "a" then "bc".
                eat(hash, 0xff)
            }
            Some(Js::Number(x)) => x.to_bits().to_le_bytes().iter().fold(eat(hash, 2), |hash, &byte| eat(hash, byte)),
            Some(Js::Bool(b)) => eat(hash, if *b { 3 } else { 4 }),
            _ => eat(hash, 0),
        }
    }
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for field in fields {
        hash = cell(hash, data.get(field));
    }
    let table = rows(data, table);
    hash = cell(hash, Some(&Js::Number(table.len() as f64)));
    for item in table {
        for column in columns {
            hash = cell(hash, item.get(column));
        }
    }
    hash
}

/// Something worked out once from a tool's data and kept for the next question about the same data,
/// keyed by its [`fingerprint`]: a computed column is asked for row by row, and each answer may need
/// the whole table (a mind map's levels, a line's station times, the solutions' ranks).
pub(crate) type Memo<T> = std::cell::RefCell<Option<(u64, std::rc::Rc<T>)>>;

/// The value kept in a memo for this fingerprint, or `make`'s, kept for next time.
pub(crate) fn remember<T: 'static>(
    slot: &'static std::thread::LocalKey<Memo<T>>,
    fingerprint: u64,
    make: impl FnOnce() -> T,
) -> std::rc::Rc<T> {
    if let Some(kept) = slot.with(|memo| memo.borrow().as_ref().filter(|(key, _)| *key == fingerprint).map(|(_, value)| value.clone())) {
        return kept;
    }
    let value = std::rc::Rc::new(make());
    slot.with(|memo| *memo.borrow_mut() = Some((fingerprint, value.clone())));
    value
}

/// The data of every tool of a kind in a workspace, in order.
pub fn data_of<'a>(workspace: &'a Js, kind: &str) -> Vec<&'a Js> {
    workspace_tools(workspace).iter().filter(|item| text(item.get("kind")) == Some(kind)).filter_map(|item| item.get("data")).collect()
}

/// A seeded table: the rows given, each an object of column values.
pub fn seeded(key: &str, rows: Vec<Js>) -> Js {
    object(vec![(key, Js::Array(rows))])
}

/// A row of text cells.
pub fn row(cells: &[(&str, &str)]) -> Js {
    object(cells.iter().map(|(key, value)| (*key, string(value))).collect())
}
