//! What a result shows, as v1's `src/analyses/view.ts` types it: the pieces the report lays out.
//! These mirror the TypeScript for the writers while the result views are ported beside them; at
//! the merge they are replaced by `crate::views`' own types, and the commands' precomputed views by
//! the views themselves.

use serde::{Deserialize, Serialize};
use statlab_data::worksheet::Worksheet;

use crate::charts::shapes::Drawing;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableData {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Which columns hold numbers (right-aligned).
    pub numeric: Vec<bool>,
    /// The same table with full-precision numbers, for CSV and Excel files.
    pub sheet: Worksheet,
}

impl TableData {
    /// `table.numeric[i]`, false past its end as JavaScript's undefined.
    pub fn is_numeric(&self, column: usize) -> bool {
        self.numeric.get(column) == Some(&true)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewTable {
    pub table: TableData,
    /// What a heading means, shown when pointing at it; by column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub titles: Option<Vec<Option<String>>>,
    /// A heading above the table when a result has several.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewGraph {
    /// Such as "Summary plot" or "Histogram of Bore".
    pub title: String,
    /// The whole picture.
    pub drawing: Drawing,
    /// The same picture in pieces (one per column) that a page break may separate; empty if it is one piece.
    pub parts: Vec<Drawing>,
    /// How to read the graph, under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlossaryEntry {
    pub term: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResultView {
    pub tables: Vec<ViewTable>,
    pub graphs: Vec<ViewGraph>,
    /// The reading in words, a paragraph each.
    pub explain: Vec<String>,
    pub glossary: Vec<GlossaryEntry>,
}
