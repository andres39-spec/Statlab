//! The workspace's tools as data. Each family is a module with its own `TOOLS`, so a tool is added
//! by writing its definition, not by changing the editor, the reader or the reports.

pub mod decisions;
pub mod define;
pub mod ideas;
pub mod improve;
pub mod lean;
pub mod maps;
pub mod risk;

use super::Words;
use crate::json::Js;

/// The tool library's families, as the Project menu groups them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Charter, SIPOC, voice of the customer, CTQ tree, stakeholders, RACI, benefits, plan.
    Define,
    /// Process map with swimlanes, value stream map, data collection plan.
    Maps,
    /// Fishbone, mind map, CT tree, 5 Whys, cause-and-effect matrix.
    Ideas,
    /// DFMEA and PFMEA, control plan, Monte Carlo simulation.
    Risk,
    /// Pugh matrix, solution desirability, impact vs. effort, Kano, house of quality, SWOT.
    Decisions,
    /// Line balancing, quick changeover, kanban and supermarket sizing, 5S audit, standard work.
    Lean,
    /// Pilot plan, before/after, handoff and the other Improve and Control checklists.
    Improve,
}

impl Family {
    pub const ALL: [Family; 7] =
        [Family::Define, Family::Maps, Family::Ideas, Family::Risk, Family::Decisions, Family::Lean, Family::Improve];

    pub fn id(self) -> &'static str {
        match self {
            Family::Define => "define",
            Family::Maps => "maps",
            Family::Ideas => "ideas",
            Family::Risk => "risk",
            Family::Decisions => "decisions",
            Family::Lean => "lean",
            Family::Improve => "improve",
        }
    }

    pub fn name(self) -> Words {
        match self {
            Family::Define => Words::new("Define and plan", "Definir y planear"),
            Family::Maps => Words::new("Maps", "Mapas"),
            Family::Ideas => Words::new("Ideas and causes", "Ideas y causas"),
            Family::Risk => Words::new("Risk and control", "Riesgo y control"),
            Family::Decisions => Words::new("Decisions", "Decisiones"),
            Family::Lean => Words::new("Lean", "Lean"),
            Family::Improve => Words::new("Improve and hand off", "Mejorar y entregar"),
        }
    }
}

/// A computed value: from the row (or the tool's data, for a field) and the tool's data.
pub type Compute = fn(&Js, &Js) -> Option<f64>;

/// What a field holds.
#[derive(Clone, Copy)]
pub enum FieldKind {
    /// One line of text.
    Text,
    /// Several lines of text.
    LongText,
    /// A number, or blank.
    Number,
    /// A date, as the person types it (YYYY-MM-DD from the date picker).
    Date,
    /// A tick box.
    Check,
    /// One of a list: each option's stored value and its words.
    Choice(&'static [(&'static str, Words)]),
    /// Worked out from the rest, never typed: shown read-only and in reports.
    Computed(Compute),
}

/// A field of a tool, or a column of one of its tables.
#[derive(Clone, Copy)]
pub struct FieldDef {
    pub key: &'static str,
    pub label: Words,
    pub kind: FieldKind,
    /// A hint shown under the field, or `None`.
    pub hint: Option<Words>,
}

/// A table's column is a field.
pub type Column = FieldDef;

/// A table of rows the person adds and removes.
#[derive(Clone, Copy)]
pub struct TableDef {
    pub key: &'static str,
    pub label: Words,
    pub columns: &'static [Column],
    /// The empty rows a new tool starts with.
    pub start_rows: usize,
    /// Totals under the table: each a label and its value from the tool's data.
    pub totals: &'static [(Words, Compute)],
}

/// A part of a tool's form.
#[derive(Clone, Copy)]
pub enum Section {
    /// A group of single fields under an optional heading.
    Fields { heading: Option<Words>, fields: &'static [FieldDef] },
    /// A table.
    Table(TableDef),
}

/// A tool of the library.
pub struct ToolDef {
    /// Its identifier in files and recipes, as "charter" or "pfmea".
    pub kind: &'static str,
    pub name: Words,
    pub family: Family,
    /// What it is for, in a sentence, shown in the menu's dialog and the report.
    pub purpose: Words,
    pub sections: &'static [Section],
    /// Its first data from the workspace's earlier tools, or `None` to start empty.
    pub seed: Option<fn(&Js) -> Js>,
    /// The Learn article that teaches it ("" when none yet).
    pub learn: &'static str,
}

/// Every tool, family by family.
pub fn tools() -> impl Iterator<Item = &'static ToolDef> {
    define::TOOLS
        .iter()
        .chain(maps::TOOLS)
        .chain(ideas::TOOLS)
        .chain(risk::TOOLS)
        .chain(decisions::TOOLS)
        .chain(lean::TOOLS)
        .chain(improve::TOOLS)
}

/// A tool by its kind.
pub fn tool(kind: &str) -> Option<&'static ToolDef> {
    tools().find(|def| def.kind == kind)
}

/// Shorthand for a field.
pub const fn field(key: &'static str, en: &'static str, es: &'static str, kind: FieldKind) -> FieldDef {
    FieldDef { key, label: Words::new(en, es), kind, hint: None }
}

/// Shorthand for a field with a hint.
pub const fn hinted(key: &'static str, en: &'static str, es: &'static str, kind: FieldKind, hint: Words) -> FieldDef {
    FieldDef { key, label: Words::new(en, es), kind, hint: Some(hint) }
}
