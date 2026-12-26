//! Plant-floor data entry (P10): a station at a machine, where an operator keys readings in and
//! watches a live chart. This is the station as an engineer sets it up, what a project keeps of it,
//! and the worksheet columns its readings go into. What the readings mean (the chart, the alarms)
//! is statlab-report's `plant_floor`, on the engine's own numbers.
//!
//! A station's state is in the worksheet: how many readings there are, which subgroup is filling,
//! which alarms wait for an answer. So autosave, undo, a reload and an edit in the grid all leave
//! the station and its columns telling the same story.

use std::collections::HashSet;

use crate::js;
use crate::json::{self, Js, array, is_record, number, text};
use crate::operations::store_column;
use crate::worksheet::{CellValue, Column, ColumnType, Value, Worksheet, has_data, unique_name, used_column_count};

/// The version a station is written with, on its own: a station of a newer one is not read.
const VERSION: f64 = 1.0;

/// The charts a station can draw.
pub const CHARTS: [&str; 8] = ["i-mr", "xbar-r", "xbar-s", "p", "np", "c", "u", PRE_CONTROL];
pub const PRE_CONTROL: &str = "pre-control";

/// The tests that raise an alarm unless the engineer chooses others: a point past a limit, nine in
/// a row on one side, two of three far out and four of five leaning one way. Together they catch a
/// jump, a slow drift and a shift; the other four react to patterns (a saw tooth, points too close
/// to the middle) that an operator can seldom act on at the machine, and each test added stops a
/// steady process more often for nothing.
pub const USUAL_TESTS: [u8; 4] = [1, 2, 5, 6];

/// The most subgroups' values, fields and choices a station takes.
pub const MOST_SUBGROUP: usize = 25;
pub const MOST_FIELDS: usize = 6;
pub const MOST_CHOICES: usize = 60;
const MOST_TEXT: f64 = 200.0;
/// The most points limits can wait for.
pub const MOST_POINTS: usize = 1000;

/// Something recorded beside every reading: the operator, the lot, the machine.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct EntryField {
    pub name: String,
    /// The values to pick from; empty for free text.
    pub choices: Vec<String>,
}

/// Where the control limits come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitsFrom {
    /// The engineer gave the center and the spread.
    Known,
    /// Readings already in the worksheet when the station was set up.
    Baseline,
    /// The station's own first points: limits are worked out when there are enough and then kept.
    Estimate,
}

impl LimitsFrom {
    pub fn code(self) -> &'static str {
        match self {
            LimitsFrom::Known => "known",
            LimitsFrom::Baseline => "baseline",
            LimitsFrom::Estimate => "estimate",
        }
    }

    pub fn of(code: &str) -> Option<LimitsFrom> {
        [LimitsFrom::Known, LimitsFrom::Baseline, LimitsFrom::Estimate].into_iter().find(|from| from.code() == code)
    }
}

/// The center and the spread every later point is held to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// μ; the proportion or the rate for a chart of counts.
    pub mean: f64,
    /// σ of single readings; none for a chart of counts.
    pub sigma: Option<f64>,
    /// How many points they were worked out from; 0 when they were given.
    pub points: usize,
}

/// The worksheet's columns a station writes, by name.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Columns {
    pub time: String,
    pub value: String,
    /// The number inspected, for the charts that need one.
    pub size: Option<String>,
    /// One for each of the station's fields.
    pub fields: Vec<String>,
    pub cause: String,
    pub action: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    /// What is measured or counted, and its unit.
    pub measure: String,
    pub unit: String,
    /// One of `CHARTS`.
    pub chart: String,
    /// Readings in a subgroup (Xbar charts), or the usual number inspected (P, NP and U charts).
    pub size: f64,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    /// Pre-Control with one limit: the best value.
    pub target: Option<f64>,
    /// The tests that raise an alarm.
    pub tests: Vec<u8>,
    /// How many decimals readings are shown with; none for as many as they have.
    pub decimals: Option<usize>,
    pub fields: Vec<EntryField>,
    /// What an operator can pick as found and as done.
    pub causes: Vec<String>,
    pub actions: Vec<String>,
    pub from: LimitsFrom,
    /// How many points the limits wait for (`LimitsFrom::Estimate`).
    pub points: usize,
    /// The limits in force; none while they wait, and for Pre-Control, which has the specification.
    pub limits: Option<Limits>,
    pub columns: Columns,
    /// The first row (from 0) this station wrote: readings above it were there before.
    pub start: usize,
    /// The first row whose point the limits judge: those the limits were worked out from are not.
    pub judged: usize,
    /// Whether the entry screen is open, so that a tablet that restarts comes back to it.
    pub running: bool,
    /// Entries not in the worksheet yet: one nobody would expect, held until someone says whether it
    /// is right, then those that came after it. Kept here, so that a reload loses none.
    pub waiting: Vec<Entry>,
}

impl Station {
    /// Whether the chart is one of counts (defectives or defects).
    pub fn counts(&self) -> bool {
        matches!(self.chart.as_str(), "p" | "np" | "c" | "u")
    }

    /// Whether each count comes with the number inspected.
    pub fn sized(&self) -> bool {
        matches!(self.chart.as_str(), "p" | "np" | "u")
    }

    /// Readings a point of the chart takes.
    pub fn subgroup(&self) -> usize {
        if matches!(self.chart.as_str(), "xbar-r" | "xbar-s") { (self.size as usize).clamp(2, MOST_SUBGROUP) } else { 1 }
    }

    pub fn pre_control(&self) -> bool {
        self.chart == PRE_CONTROL
    }
}

// ---- What a project keeps ----------------------------------------------------------------------

fn string(value: &str) -> Js {
    Js::String(value.to_owned())
}

fn optional(value: Option<f64>) -> Js {
    value.map_or(Js::Null, Js::Number)
}

fn object(entries: Vec<(&str, Js)>) -> Js {
    Js::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn strings(values: &[String]) -> Js {
    Js::Array(values.iter().map(|value| string(value)).collect())
}

/// The station as a project and autosave write it.
pub fn write_station(station: &Station) -> Js {
    let limits = station.limits.map_or(Js::Null, |limits| {
        object(vec![("mean", Js::Number(limits.mean)), ("sigma", optional(limits.sigma)), ("points", Js::Number(limits.points as f64))])
    });
    let fields = station.fields.iter().map(|field| object(vec![("name", string(&field.name)), ("choices", strings(&field.choices))]));
    let columns = object(vec![
        ("time", string(&station.columns.time)),
        ("value", string(&station.columns.value)),
        ("size", station.columns.size.as_deref().map_or(Js::Null, string)),
        ("fields", strings(&station.columns.fields)),
        ("cause", string(&station.columns.cause)),
        ("action", string(&station.columns.action)),
    ]);
    object(vec![
        ("version", Js::Number(VERSION)),
        ("measure", string(&station.measure)),
        ("unit", string(&station.unit)),
        ("chart", string(&station.chart)),
        ("size", Js::Number(station.size)),
        ("lsl", optional(station.lsl)),
        ("usl", optional(station.usl)),
        ("target", optional(station.target)),
        ("tests", Js::Array(station.tests.iter().map(|&test| Js::Number(f64::from(test))).collect())),
        ("decimals", optional(station.decimals.map(|decimals| decimals as f64))),
        ("fields", Js::Array(fields.collect())),
        ("causes", strings(&station.causes)),
        ("actions", strings(&station.actions)),
        ("from", string(station.from.code())),
        ("points", Js::Number(station.points as f64)),
        ("limits", limits),
        ("columns", columns),
        ("start", Js::Number(station.start as f64)),
        ("judged", Js::Number(station.judged as f64)),
        ("running", Js::Bool(station.running)),
        ("waiting", Js::Array(station.waiting.iter().map(write_entry).collect())),
    ])
}

fn write_entry(entry: &Entry) -> Js {
    object(vec![
        ("time", Js::Number(entry.time)),
        ("value", Js::Number(entry.value)),
        ("size", optional(entry.size)),
        ("fields", strings(&entry.fields)),
    ])
}

/// A waiting entry, with a text for each of the station's fields; none without its value or, on a
/// chart that needs it, the number inspected.
fn read_entry(value: &Js, fields: usize, sized: bool) -> Option<Entry> {
    let value = Some(value).filter(|value| is_record(Some(value)))?;
    let given = array(value.get("fields")).unwrap_or_default();
    let field = |k: usize| text(given.get(k)).map(|text| js::slice(text, 0.0, Some(MOST_TEXT))).unwrap_or_default();
    let size = finite(value.get("size")).filter(|&size| size > 0.0);
    Some(Entry { time: finite(value.get("time"))?, value: finite(value.get("value"))?, size, fields: (0..fields).map(field).collect() })
        .filter(|entry| !sized || entry.size.is_some())
}

fn finite(value: Option<&Js>) -> Option<f64> {
    number(value).filter(|x| x.is_finite())
}

/// A count of 0 or more, up to `most`.
fn count(value: Option<&Js>, most: f64) -> Option<usize> {
    finite(value).filter(|x| x.fract() == 0.0 && (0.0..=most).contains(x)).map(|x| x as usize)
}

fn name(value: Option<&Js>) -> Option<String> {
    text(value).map(|name| js::slice(js::trim(name), 0.0, Some(MOST_TEXT))).filter(|name| !name.is_empty())
}

/// A list of texts, without the blank and the repeated ones.
fn names(value: Option<&Js>, most: usize) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for entry in array(value).unwrap_or_default() {
        if let Some(entry) = name(Some(entry)).filter(|entry| !list.contains(entry)) {
            list.push(entry);
        }
    }
    list.truncate(most);
    list
}

/// A saved station, or none when any part it cannot work without is missing or wrong.
pub fn read_station(value: &Js) -> Option<Station> {
    let value = Some(value).filter(|value| is_record(Some(value)))?;
    let of = |key: &str| value.get(key);
    if number(of("version")).is_none_or(|version| version > VERSION) {
        return None;
    }
    let chart = text(of("chart")).filter(|chart| CHARTS.contains(chart))?.to_owned();
    let size = finite(of("size")).filter(|&size| size > 0.0)?;
    let columns = of("columns").filter(|columns| is_record(Some(columns)))?;
    let columns = Columns {
        time: name(columns.get("time"))?,
        value: name(columns.get("value"))?,
        size: name(columns.get("size")),
        fields: array(columns.get("fields")).unwrap_or_default().iter().map(|field| name(Some(field))).collect::<Option<_>>()?,
        cause: name(columns.get("cause"))?,
        action: name(columns.get("action"))?,
    };
    let fields = array(of("fields")).unwrap_or_default().iter();
    let fields: Vec<EntryField> = fields
        .map(|field| Some(EntryField { name: name(field.get("name"))?, choices: names(field.get("choices"), MOST_CHOICES) }))
        .collect::<Option<_>>()?;
    let limits = match of("limits") {
        None | Some(Js::Null) => None,
        given => Some(Limits {
            mean: finite(json::get(given, "mean"))?,
            sigma: finite(json::get(given, "sigma")).filter(|&sigma| sigma > 0.0),
            points: count(json::get(given, "points"), 1e9)?,
        }),
    };
    let sized = matches!(chart.as_str(), "p" | "np" | "u");
    let waiting = array(of("waiting")).unwrap_or_default().iter();
    let waiting = waiting.filter_map(|entry| read_entry(entry, fields.len(), sized)).collect();
    let station = Station {
        measure: name(of("measure"))?,
        unit: name(of("unit")).unwrap_or_default(),
        chart,
        size,
        lsl: finite(of("lsl")),
        usl: finite(of("usl")),
        target: finite(of("target")),
        tests: array(of("tests"))?
            .iter()
            .map(|test| count(Some(test), 8.0).filter(|&test| test > 0).map(|test| test as u8))
            .collect::<Option<_>>()?,
        decimals: count(of("decimals"), 10.0),
        fields,
        causes: names(of("causes"), MOST_CHOICES),
        actions: names(of("actions"), MOST_CHOICES),
        from: LimitsFrom::of(text(of("from"))?)?,
        points: count(of("points"), MOST_POINTS as f64)?,
        limits,
        columns,
        start: count(of("start"), 1e9)?,
        judged: count(of("judged"), 1e9)?,
        running: matches!(of("running"), Some(Js::Bool(true))),
        waiting,
    };
    // What the chart needs: a field for each of its columns, σ for one of readings, a limit of the
    // specification for Pre-Control, and an order in the limits.
    let ordered = station.lsl.zip(station.usl).is_none_or(|(lsl, usl)| lsl < usl);
    let whole =
        !matches!(station.chart.as_str(), "xbar-r" | "xbar-s") || (size.fract() == 0.0 && (2.0..=MOST_SUBGROUP as f64).contains(&size));
    let spread = station.counts() || station.limits.is_none_or(|limits| limits.sigma.is_some());
    let zones = !station.pre_control() || zones_set(station.lsl, station.usl, station.target);
    let columns = station.columns.fields.len() == station.fields.len() && station.columns.size.is_some() == station.sized();
    (ordered && whole && spread && zones && columns && station.fields.len() <= MOST_FIELDS).then_some(station)
}

/// Whether Pre-Control's zones can be set, as its command takes them: both limits in order and no
/// target, an upper limit above the target (0 if none), or a lower limit below a target.
pub fn zones_set(lsl: Option<f64>, usl: Option<f64>, target: Option<f64>) -> bool {
    match (lsl, usl) {
        (Some(lsl), Some(usl)) => lsl < usl && target.is_none(),
        (None, Some(usl)) => target.unwrap_or(0.0) < usl,
        (Some(lsl), None) => target.is_some_and(|target| target > lsl),
        (None, None) => false,
    }
}

/// The station a project or autosave holds, checked: `null` for none, and whether there was one
/// this StatLab cannot read (damaged, or from a newer one), which saving again would lose.
pub fn checked_station(value: Option<&Js>) -> (Js, bool) {
    match value {
        None | Some(Js::Null) => (Js::Null, false),
        Some(given) => match read_station(given) {
            Some(station) => (write_station(&station), false),
            None => (Js::Null, true),
        },
    }
}

// ---- The worksheet's columns -------------------------------------------------------------------

/// Where each of a station's columns stands in the worksheet.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Found {
    pub time: usize,
    pub value: usize,
    pub size: Option<usize>,
    pub fields: Vec<usize>,
    pub cause: usize,
    pub action: usize,
}

impl Found {
    fn all(&self) -> impl Iterator<Item = usize> + '_ {
        [self.time, self.value].into_iter().chain(self.size).chain(self.fields.iter().copied()).chain([self.cause, self.action])
    }
}

/// The column of that name (names are unique ignoring case), if it can hold the kind.
fn find(worksheet: &Worksheet, name: &str, kind: ColumnType) -> Option<usize> {
    let wanted = name.to_lowercase();
    let index = worksheet.columns.iter().position(|column| !column.name.is_empty() && column.name.to_lowercase() == wanted)?;
    let column = &worksheet.columns[index];
    (column.kind == kind || !has_data(column)).then_some(index)
}

/// The station's columns, or the names of those that are gone or hold something else.
pub fn find_columns(worksheet: &Worksheet, station: &Station) -> Result<Found, Vec<String>> {
    let mut lost = Vec::new();
    let mut at = |name: &str, kind: ColumnType| {
        find(worksheet, name, kind).unwrap_or_else(|| {
            lost.push(name.to_owned());
            0
        })
    };
    let names = &station.columns;
    let found = Found {
        time: at(&names.time, ColumnType::Date),
        value: at(&names.value, ColumnType::Numeric),
        size: names.size.as_deref().map(|size| at(size, ColumnType::Numeric)),
        fields: names.fields.iter().map(|field| at(field, ColumnType::Text)).collect(),
        cause: at(&names.cause, ColumnType::Text),
        action: at(&names.action, ColumnType::Text),
    };
    if lost.is_empty() { Ok(found) } else { Err(lost) }
}

/// The names new columns take.
#[derive(Clone, Debug)]
pub struct Names<'a> {
    pub time: &'a str,
    pub size: &'a str,
    pub cause: &'a str,
    pub action: &'a str,
}

/// Adds columns after a worksheet's last, each with a name of its own.
struct Adding {
    sheet: Worksheet,
    taken: HashSet<String>,
    at: usize,
}

impl Adding {
    fn to(worksheet: &Worksheet) -> Adding {
        let taken = worksheet.columns.iter().map(|column| column.name.to_lowercase()).filter(|name| !name.is_empty()).collect();
        Adding { sheet: worksheet.clone(), taken, at: used_column_count(worksheet) }
    }

    fn column(&mut self, name: &str, kind: ColumnType, values: Vec<CellValue>) -> String {
        let name = unique_name(name, &self.taken);
        self.taken.insert(name.to_lowercase());
        self.sheet = store_column(&self.sheet, self.at, Column { name: name.clone(), kind, values });
        self.at += 1;
        name
    }

    /// A column already there; it needs a name for the station to find it by.
    fn kept(&mut self, index: usize) -> String {
        if self.sheet.columns[index].name.is_empty() {
            let name = unique_name(&crate::format::column_label(index, None), &self.taken);
            self.taken.insert(name.to_lowercase());
            self.sheet.columns[index].name = name;
        }
        self.sheet.columns[index].name.clone()
    }

    /// The number inspected for readings already in column `value`: the usual one.
    fn usual_sizes(&mut self, name: &str, station: &Station, value: Option<usize>) -> String {
        let before = value.map(|value| self.sheet.columns[value].values.clone()).unwrap_or_default();
        let sizes = before.iter().map(|cell| cell.as_ref().map(|_| Value::Number(station.size))).collect();
        self.column(name, ColumnType::Numeric, sizes)
    }
}

/// Make a new station's columns after the worksheet's last, and write in the station where
/// everything goes. `value` is a numeric column of readings to go on with, or none for a new one;
/// `size` its column of numbers inspected.
pub fn make_columns(worksheet: &Worksheet, station: &mut Station, value: Option<usize>, size: Option<usize>, names: &Names) -> Worksheet {
    let mut adding = Adding::to(worksheet);
    station.columns = Columns {
        time: adding.column(names.time, ColumnType::Date, Vec::new()),
        value: match value {
            Some(value) => adding.kept(value),
            None => adding.column(&station.measure, ColumnType::Numeric, Vec::new()),
        },
        size: station.sized().then(|| match size {
            Some(size) => adding.kept(size),
            None => adding.usual_sizes(names.size, station, value),
        }),
        fields: station.fields.iter().map(|field| adding.column(&field.name, ColumnType::Text, Vec::new())).collect(),
        cause: adding.column(names.cause, ColumnType::Text, Vec::new()),
        action: adding.column(names.action, ColumnType::Text, Vec::new()),
    };
    adding.sheet
}

/// Go on with the columns of the station that was set up before, adding only those the new setup
/// needs and the old one lacked; none when some of the old ones are gone.
pub fn go_on(worksheet: &Worksheet, before: &Station, station: &mut Station, names: &Names) -> Option<Worksheet> {
    let found = find_columns(worksheet, before).ok()?;
    let mut adding = Adding::to(worksheet);
    let had = &before.columns;
    let size = station.sized().then(|| had.size.clone().unwrap_or_else(|| adding.usual_sizes(names.size, station, Some(found.value))));
    let fields = station.fields.iter().map(|field| {
        let same = before.fields.iter().position(|old| old.name.to_lowercase() == field.name.to_lowercase());
        same.map_or_else(|| adding.column(&field.name, ColumnType::Text, Vec::new()), |at| had.fields[at].clone())
    });
    let fields = fields.collect();
    station.columns =
        Columns { time: had.time.clone(), value: had.value.clone(), size, fields, cause: had.cause.clone(), action: had.action.clone() };
    Some(adding.sheet)
}

/// The readings of a column that was not a station's, to work limits out from: its rows down to the
/// last one, the number inspected the usual one where there is no column of them.
pub fn column_readings(worksheet: &Worksheet, value: usize, size: Option<usize>, usual: f64) -> Readings {
    let column = &worksheet.columns[value];
    let rows = column.values.iter().rposition(Option::is_some).map_or(0, |row| row + 1);
    let sizes = (0..rows).map(|row| match size {
        Some(size) => cell_number(&worksheet.columns[size], row),
        None => Some(usual),
    });
    Readings { values: (0..rows).map(|row| cell_number(column, row)).collect(), sizes: sizes.collect(), explained: vec![false; rows] }
}

/// One entry at the station.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Entry {
    /// The time on the wall, as a date column keeps it (the milliseconds of that time in UTC).
    pub time: f64,
    pub value: f64,
    pub size: Option<f64>,
    /// One text for each of the station's fields, blank for none.
    pub fields: Vec<String>,
}

/// What the station's columns hold.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Readings {
    /// Row by row down to the last entry; none where a cell was cleared in the worksheet.
    pub values: Vec<Option<f64>>,
    pub sizes: Vec<Option<f64>>,
    /// Whether what was found or done is written beside the reading.
    pub explained: Vec<bool>,
}

impl Readings {
    /// The row the next entry goes into.
    pub fn rows(&self) -> usize {
        self.values.len()
    }
}

fn cell_number(column: &Column, row: usize) -> Option<f64> {
    match column.values.get(row) {
        Some(Some(Value::Number(x))) if x.is_finite() => Some(*x),
        _ => None,
    }
}

/// Rows down to the station's last reading or time, whatever its other columns hold further down.
fn used_rows(worksheet: &Worksheet, found: &Found) -> usize {
    let last = |index: usize| worksheet.columns[index].values.iter().rposition(Option::is_some).map_or(0, |row| row + 1);
    last(found.value).max(last(found.time))
}

pub fn readings(worksheet: &Worksheet, found: &Found) -> Readings {
    let rows = used_rows(worksheet, found);
    let written = |index: usize, row: usize| worksheet.columns[index].values.get(row).is_some_and(Option::is_some);
    Readings {
        values: (0..rows).map(|row| cell_number(&worksheet.columns[found.value], row)).collect(),
        sizes: found.size.map(|size| (0..rows).map(|row| cell_number(&worksheet.columns[size], row)).collect()).unwrap_or_default(),
        explained: (0..rows).map(|row| written(found.cause, row) || written(found.action, row)).collect(),
    }
}

/// Put a value in a cell, the column taking its kind if it had nothing yet.
fn put(column: &mut Column, row: usize, kind: ColumnType, value: CellValue) {
    if !has_data(column) {
        column.kind = kind;
    }
    if column.values.len() <= row {
        column.values.resize(row + 1, None);
    }
    column.values[row] = value;
}

fn written_text(value: &str) -> CellValue {
    let value = js::trim(value);
    (!value.is_empty()).then(|| Value::Text(value.to_owned()))
}

/// The worksheet with one more entry, and the row it took.
pub fn add_entry(worksheet: &Worksheet, found: &Found, entry: &Entry) -> (Worksheet, usize) {
    let row = used_rows(worksheet, found);
    let mut sheet = worksheet.clone();
    put(&mut sheet.columns[found.time], row, ColumnType::Date, Some(Value::Number(entry.time)));
    put(&mut sheet.columns[found.value], row, ColumnType::Numeric, Some(Value::Number(entry.value)));
    if let Some(size) = found.size {
        put(&mut sheet.columns[size], row, ColumnType::Numeric, entry.size.map(Value::Number));
    }
    for (k, &field) in found.fields.iter().enumerate() {
        put(&mut sheet.columns[field], row, ColumnType::Text, written_text(entry.fields.get(k).map_or("", String::as_str)));
    }
    // The answers start blank, so a row reused after an undo does not keep an old one.
    for index in [found.cause, found.action] {
        put(&mut sheet.columns[index], row, ColumnType::Text, None);
    }
    (sheet, row)
}

/// The worksheet without the station's last entry (its cells cleared, the rest of the row left as it
/// is), and the row it was in; none when the station has written nothing yet.
pub fn remove_last(worksheet: &Worksheet, station: &Station, found: &Found) -> Option<(Worksheet, usize)> {
    let row = used_rows(worksheet, found).checked_sub(1).filter(|&row| row >= station.start)?;
    let mut sheet = worksheet.clone();
    for index in found.all() {
        let values = &mut sheet.columns[index].values;
        if let Some(cell) = values.get_mut(row) {
            *cell = None;
        }
        // The column ends where its readings now end.
        if values.len() > row && values[row..].iter().all(Option::is_none) {
            values.truncate(row);
        }
    }
    Some((sheet, row))
}

/// The worksheet with what was found and done written beside a reading.
pub fn explain(worksheet: &Worksheet, found: &Found, row: usize, cause: &str, action: &str) -> Worksheet {
    let mut sheet = worksheet.clone();
    put(&mut sheet.columns[found.cause], row, ColumnType::Text, written_text(cause));
    put(&mut sheet.columns[found.action], row, ColumnType::Text, written_text(action));
    sheet
}
