//! The workspace's tools as data. Each family is a module with its own `TOOLS`, so a tool is added
//! by writing its definition, not by changing the editor, the reader or the reports.

pub mod decisions;
pub mod define;
pub mod ideas;
pub mod improve;
pub mod lean;
pub mod lock;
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

/// Whether a number typed in a field is one it takes: from the value and its row (or the tool's
/// data, for a field), so a count of parts found bad can be held to the parts checked.
pub type Check = fn(f64, &Js) -> bool;

/// A field of a tool, or a column of one of its tables.
#[derive(Clone, Copy)]
pub struct FieldDef {
    pub key: &'static str,
    pub label: Words,
    pub kind: FieldKind,
    /// A hint shown under the field, or `None`.
    pub hint: Option<Words>,
    /// For a number field, which numbers it takes (a rating from 1 to 10, a score from 0 to 4, a
    /// count of 0 or more); a number it does not take is invalid ([`FieldDef::is_invalid`]), flagged
    /// in the editor and the report and left out of what the tool works out. `None` takes any.
    pub check: Option<Check>,
    /// For a computed field whose number is a code (an action priority, a Kano category, a
    /// quadrant), each code's words, which the editor and the report show in place of the number.
    pub codes: &'static [(f64, Words)],
}

impl FieldDef {
    /// The field with a check of the numbers it takes.
    pub const fn checked(mut self, check: Check) -> Self {
        self.check = Some(check);
        self
    }

    /// The computed field with words for its codes.
    pub const fn coded(mut self, codes: &'static [(f64, Words)]) -> Self {
        self.codes = codes;
        self
    }

    /// Whether the field in a row (or the tool's data) holds a number it does not take. A blank is
    /// never invalid.
    pub fn is_invalid(&self, row: &Js) -> bool {
        match (self.kind, self.check) {
            (FieldKind::Number, Some(check)) => crate::json::number(row.get(self.key)).is_some_and(|x| x.is_finite() && !check(x, row)),
            _ => false,
        }
    }

    /// A code's words, for a coded computed field; `None` for a number that is not one of its codes
    /// or a field without codes.
    pub fn code_words(&self, value: f64) -> Option<Words> {
        self.codes.iter().find(|(code, _)| *code == value).map(|(_, words)| *words)
    }

    /// A computed value as the editor and reports write it in words, for a coded field ("High",
    /// "Must-be"); `None` when the field has no codes, so the caller writes the number.
    pub fn code_text(&self, value: f64, lang: &str) -> Option<&'static str> {
        self.code_words(value).map(|words| words.get(lang))
    }
}

// Checks shared by the tools.

/// A whole number from 1 to 10, such as an FMEA rating.
pub fn rating_1_to_10(x: f64, _: &Js) -> bool {
    x.fract() == 0.0 && (1.0..=10.0).contains(&x)
}

/// 0 or more, such as a time or a demand.
pub fn zero_or_more(x: f64, _: &Js) -> bool {
    x >= 0.0
}

/// A whole number, 0 or more, such as a count of parts.
pub fn whole_zero_or_more(x: f64, _: &Js) -> bool {
    x >= 0.0 && x.fract() == 0.0
}

/// A percentage from 0 to 100.
pub fn percent_0_to_100(x: f64, _: &Js) -> bool {
    (0.0..=100.0).contains(&x)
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
        .chain(lock::TOOLS)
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
    FieldDef { key, label: Words::new(en, es), kind, hint: None, check: None, codes: &[] }
}

/// Shorthand for a field with a hint.
pub const fn hinted(key: &'static str, en: &'static str, es: &'static str, kind: FieldKind, hint: Words) -> FieldDef {
    FieldDef { key, label: Words::new(en, es), kind, hint: Some(hint), check: None, codes: &[] }
}
