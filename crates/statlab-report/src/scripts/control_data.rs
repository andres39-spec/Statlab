//! v1's `controlData.ts`: the data behind a control chart, taken from the worksheet the way the
//! dialog describes it: subgroups of a fixed size, subgroups marked by an ID column, or one subgroup
//! per row across several columns; one value per row for individuals; counts with their subgroup
//! sizes for attributes. Stages start wherever the stage column's value changes.

use statlab_data::format::display_value;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Column, Worksheet};

use super::{finite, values_of};

/// Subgroup size: a number of consecutive rows, or a column whose value changes where a new
/// subgroup starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SubgroupSpec {
    Number(f64),
    Column(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    /// The first point of the stage.
    pub start: usize,
    pub name: String,
}

pub struct SubgroupData {
    /// Each subgroup's values, missing ones included.
    pub subgroups: Vec<Vec<CellValue>>,
    /// Under each point: the subgroup's ID when an ID column marks them, otherwise `None` for 1, 2, 3…
    pub labels: Option<Vec<String>>,
    /// The rows each subgroup came from (first and last, counting from 1), for tooltips.
    pub rows: Vec<[usize; 2]>,
}

/// `valueText`.
fn value_text(column: Option<&Column>, value: &CellValue, regional: Regional) -> String {
    match column {
        None => String::new(),
        Some(_) if value.is_none() => "*".to_owned(),
        Some(column) => display_value(value, column.kind, regional),
    }
}

/// `columnSubgroups`: subgroups from one column, fixed-size runs of rows, or runs of equal IDs.
pub fn column_subgroups(worksheet: &Worksheet, column: usize, spec: SubgroupSpec, regional: Regional) -> SubgroupData {
    let values = values_of(worksheet, column);
    let mut subgroups: Vec<Vec<CellValue>> = Vec::new();
    let mut rows: Vec<[usize; 2]> = Vec::new();
    let id_column = match spec {
        SubgroupSpec::Number(value) => {
            let size = value.floor().max(1.0) as usize;
            let mut start = 0;
            while start < values.len() {
                let end = values.len().min(start + size);
                subgroups.push(values[start..end].to_vec());
                rows.push([start + 1, end]);
                start += size;
            }
            return SubgroupData { subgroups, labels: None, rows };
        }
        SubgroupSpec::Column(index) => index,
    };
    let ids = worksheet.columns.get(id_column);
    let id_values = values_of(worksheet, id_column);
    let id_at = |row: usize| id_values.get(row).cloned().flatten();
    let mut labels: Vec<String> = Vec::new();
    for (row, value) in values.iter().enumerate() {
        let id = id_at(row);
        if row == 0 || id != id_at(row - 1) {
            subgroups.push(Vec::new());
            rows.push([row + 1, row + 1]);
            labels.push(value_text(ids, &id, regional));
        }
        subgroups.last_mut().expect("a subgroup was started").push(value.clone());
        rows.last_mut().expect("a subgroup was started")[1] = row + 1;
    }
    SubgroupData { subgroups, labels: Some(labels), rows }
}

/// `rowSubgroups`: one subgroup per row, across several columns.
pub fn row_subgroups(worksheet: &Worksheet, columns: &[usize]) -> SubgroupData {
    let length = columns.iter().map(|&index| values_of(worksheet, index).len()).max().unwrap_or(0);
    let mut subgroups = Vec::with_capacity(length);
    let mut rows = Vec::with_capacity(length);
    for row in 0..length {
        subgroups.push(columns.iter().map(|&index| values_of(worksheet, index).get(row).cloned().flatten()).collect());
        rows.push([row + 1, row + 1]);
    }
    SubgroupData { subgroups, labels: None, rows }
}

/// `stagesOf`: stages from a column, a new stage wherever its value changes from one point to the
/// next, read at each point's first row. No column gives no stages.
pub fn stages_of(worksheet: &Worksheet, column: Option<usize>, first_rows: &[usize], regional: Regional) -> Vec<Stage> {
    let Some(stage) = column.and_then(|index| worksheet.columns.get(index)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut previous: CellValue = None;
    for (point, &row) in first_rows.iter().enumerate() {
        let value = stage.values.get(row - 1).cloned().flatten();
        if point == 0 || value != previous {
            out.push(Stage { start: point, name: value_text(Some(stage), &value, regional) });
        }
        previous = value;
    }
    out
}

/// `attributeSizes`: subgroup sizes for P, NP and U charts, a number for every row, or a column
/// (missing sizes stay missing).
pub fn attribute_sizes(worksheet: &Worksheet, length: usize, spec: SubgroupSpec) -> Vec<Option<f64>> {
    match spec {
        SubgroupSpec::Number(value) => vec![Some(value); length],
        SubgroupSpec::Column(index) => {
            let values = values_of(worksheet, index);
            (0..length).map(|row| values.get(row).and_then(finite)).collect()
        }
    }
}
