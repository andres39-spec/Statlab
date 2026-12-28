//! The Data and Calc dialogs, opened from the menus on a worksheet as a person opens them (v1's
//! src/tools/tools.app.test.ts); each change is read back from the worksheet autosave stored.

use serde_json::{Value, json};
use statlab_engine::calc::{Mode, ProbabilityInput, RandomInput, probabilities, random_columns};

use super::{El, Name, Page, Site, Test, cell_el, mx, stored};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("sort: sorts every column by the selected column, descending when asked", sort_descending),
    ("sort: breaks ties with a second key", sort_ties),
    ("subset: previews and keeps the rows a condition accepts", subset_condition),
    ("subset: says what is wrong with a condition", subset_errors),
    ("subset: keeps rows by number", subset_rows),
    ("stack: stacks the chosen columns after the last one, with their sources", stack),
    ("unstack: unstacks by a text column, one new column per group", unstack),
    ("recode: recodes into a new column named after the original", recode_new),
    ("recode: can replace the original column, and add rules", recode_replace),
    ("change type: turns text into numbers and reports what could not be read", change_type),
    ("extract date: offers date columns only and names the result after the part", extract_date),
    ("extract date: explains when there are no dates", extract_no_dates),
    ("patterned data: previews and stores the pattern in the next empty column", patterned),
    ("patterned data: refuses a pattern that never ends", patterned_endless),
    ("calculator: previews the result and stores it in a new named column", calculator_stores),
    ("calculator: inserts columns and functions at the cursor", calculator_inserts),
    ("calculator: shows errors in place of the preview, and Enter runs a valid formula", calculator_errors),
    ("calculator: can overwrite an existing column, keeping its name", calculator_overwrites),
    ("tools: close on Cancel without changing anything", cancel),
    ("random data: fills a column from the standard normal, recording the seed", random_normal),
    ("random data: makes several numbered columns from another distribution", random_weibull),
    ("random data: refuses parameters, sizes and seeds out of range", random_ranges),
    ("random data: says when parameters are too large to draw from", random_too_large),
    ("distributions: reports cumulative probabilities without changing the worksheet", distributions_cdf),
    ("distributions: gives the smallest count that reaches a probability", distributions_discrete),
    ("distributions: refuses probabilities outside 0 to 1 for the inverse", distributions_range),
    ("distributions: stores the density of every value in a column in a new column", distributions_density),
    ("gage worksheet: writes a crossed study's runs in the standard order, with the operators' names", gage_worksheet_standard),
    ("gage worksheet: shuffles the parts within each operator and trial, and refuses what it cannot write", gage_worksheet_shuffled),
    ("factorial design: writes a half fraction in the standard order, with a text factor", factorial_design),
    ("general factorial design: writes every combination of three temperatures and two suppliers in two blocks", general_design),
    ("plackett-burman design: lays out replicates as blocks with center points, shuffled within each", plackett_burman_design),
    ("response surface design: writes a central composite design in two orthogonal blocks", composite_design),
    ("response surface design: writes a Box-Behnken design with a block for each replicate", box_behnken_design),
    ("mixture design: writes the Learn article's augmented simplex lattice", mixture_lattice),
    ("mixture design: writes the extreme vertices of a flare's limits", mixture_extreme_vertices),
    ("taguchi design: writes an L9 of numbers and words, naming the interaction a factor mixes with", taguchi_l9),
    ("tools: each links to its Learn article, in a new tab", learn_links),
];

/// Midnight UTC of a day, in milliseconds.
fn day(y: i64, m: i64, d: i64) -> f64 {
    statlab_data::files::xlsx::parse_iso_date(&format!("{y:04}-{m:02}-{d:02}"))
}

fn sheet() -> Value {
    json!([
        { "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, null, 10.0] },
        { "name": "Line", "type": "text", "values": ["B", "A", "B", "A"] },
        { "name": "When", "type": "date", "values": [day(2026, 12, 2), day(2026, 12, 3), day(2026, 12, 4), day(2027, 1, 4)] },
    ])
}

/// Every number as a double, so 10 and 10.0 compare equal.
pub(super) fn norm(value: &Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64()),
        Value::Array(items) => Value::Array(items.iter().map(norm).collect()),
        Value::Object(fields) => Value::Object(fields.iter().map(|(key, value)| (key.clone(), norm(value))).collect()),
        other => other.clone(),
    }
}

/// A tool open on a worksheet, with the cells from `from` to `to` selected.
pub(super) struct Tool {
    pub(super) page: Page,
    pub(super) dialog: El,
    start: Value,
}

fn open(site: &Site, menu: &[&str], worksheet: Value, from: (usize, usize), to: (usize, usize)) -> Result<Tool> {
    let mut page = site.open(mx().worksheet(worksheet.clone()))?;
    page.wait_for("the worksheet", |page| Ok(cell_el(page, from.0, from.1).is_ok()))?;
    let first = cell_el(&mut page, from.0, from.1)?;
    page.click(first)?;
    if to != from {
        let last = cell_el(&mut page, to.0, to.1)?;
        page.click_with(last, "Shift")?;
    }
    page.menu(menu)?;
    let dialog = page.find(None, "dialog", Name::Any)?;
    Ok(Tool { page, dialog, start: norm(&worksheet) })
}

pub(super) fn open_at(site: &Site, menu: &[&str]) -> Result<Tool> {
    open(site, menu, sheet(), (0, 0), (0, 0))
}

impl Tool {
    fn field(&mut self, name: &str) -> Result<El> {
        self.page.find(Some(self.dialog), "textbox", Name::Is(name))
    }

    pub(super) fn fill(&mut self, name: &str, text: &str) -> Result<()> {
        let field = self.field(name)?;
        self.page.fill(field, text)
    }

    pub(super) fn value(&mut self, role: &str, name: &str) -> Result<Value> {
        let el = self.page.find(Some(self.dialog), role, Name::Is(name))?;
        self.page.prop(el, "value")
    }

    pub(super) fn click(&mut self, role: &str, name: &str) -> Result<()> {
        let el = self.page.find(Some(self.dialog), role, Name::Is(name))?;
        self.page.click(el)
    }

    /// Choose an option of a drop-down list by its value or its text.
    fn choose(&mut self, list: El, option: &str) -> Result<()> {
        let value = self.page.call(
            list,
            "function(o){const found=[...this.options].find((x)=>x.value===o||x.textContent===o);return found?found.value:null}",
            &[json!(option)],
        )?;
        self.page.select(list, value.as_str().ok_or_else(|| format!("no option {option:?}"))?)
    }

    pub(super) fn choose_in(&mut self, name: &str, option: &str) -> Result<()> {
        let list = self.page.find(Some(self.dialog), "combobox", Name::Is(name))?;
        self.choose(list, option)
    }

    pub(super) fn wait_status(&mut self, expected: &str) -> Result<()> {
        let dialog = self.dialog;
        self.page.wait_eq(expected.to_owned(), |page| {
            let status = page.find(Some(dialog), "status", Name::Any)?;
            page.text(status)
        })
    }

    pub(super) fn ok_disabled(&mut self) -> Result<bool> {
        let ok = self.page.find(Some(self.dialog), "button", Name::Is("OK"))?;
        Ok(self.page.prop(ok, "disabled")? == json!(true))
    }

    pub(super) fn ok(&mut self) -> Result<()> {
        self.click("button", "OK")
    }

    /// The worksheet autosave stored, as its columns.
    fn stored(&mut self) -> Result<Value> {
        stored_columns(&mut self.page)
    }

    /// Wait for the change the tool applied: the worksheet stored and the last Output line.
    pub(super) fn applied(&mut self) -> Result<(Value, String)> {
        let start = self.start.clone();
        let mut columns = Value::Null;
        self.page.wait_for("the change to be saved", |page| {
            columns = stored_columns(page)?;
            Ok(!columns.is_null() && columns != start)
        })?;
        let log = last_log(&mut self.page)?;
        Ok((columns, log))
    }

    /// The Output line of a result that left the worksheet alone, in a language.
    fn reported(&mut self, lang: &str) -> Result<String> {
        if lang == "es" {
            let language = self.page.find(None, "combobox", Name::Is("Language"))?;
            self.choose(language, "es")?;
            self.page.wait_for("Spanish", |page| Ok(page.query(None, "log", Name::Is("Resultados"))?.is_some()))?;
        }
        let mut log = String::new();
        self.page.wait_for("an Output line", |page| {
            log = last_log(page)?;
            Ok(!log.is_empty())
        })?;
        Ok(log)
    }
}

/// The worksheet autosave last stored (`{ savedAt, worksheet: { version, columns } }`), as its
/// columns, or null before the first save.
fn stored_columns(page: &mut Page) -> Result<Value> {
    let text = stored(page, "worksheet")?;
    let record: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let worksheet = match &record["worksheet"] {
        Value::String(text) => serde_json::from_str(text).unwrap_or(Value::Null),
        worksheet => worksheet.clone(),
    };
    Ok(norm(&worksheet["columns"]))
}

/// The text of the last Output entry, without its title.
fn last_log(page: &mut Page) -> Result<String> {
    let log = super::output(page)?;
    let entries = page.all(Some(log), "article", Name::Any)?;
    let Some(entry) = entries.last() else { return Ok(String::new()) };
    let text =
        page.call(*entry, "function(){const h=this.querySelector('header');return this.textContent.slice(h?h.textContent.length:0)}", &[])?;
    Ok(text.as_str().unwrap_or_default().to_owned())
}

fn values(columns: &Value, index: usize) -> Value {
    columns[index]["values"].clone()
}

fn sort_descending(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Sort"])?;
    let list = tool.page.find(Some(tool.dialog), "listbox", Name::Is("Columns to sort"))?;
    tool.page.wait_eq(true, |page| page.focused(list))?;
    assert_eq!(tool.value("combobox", "Sort by")?, "0");
    let order = tool.page.all(Some(tool.dialog), "combobox", Name::Is("Order"))?[0];
    tool.choose(order, "Descending")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(values(&worksheet, 0), norm(&json!([10.2, 10.0, 9.8, null])));
    assert_eq!(values(&worksheet, 1), json!(["B", "A", "A", "B"]));
    assert_eq!(log, "Sorted 3 columns by C1 Diameter ↓.");
    tool.page.no_errors()
}

fn sort_ties(site: &Site) -> Result<()> {
    let mut tool = open(site, &["Data", "Sort"], sheet(), (0, 1), (0, 1))?;
    assert_eq!(tool.value("combobox", "Sort by")?, "1");
    let then = tool.page.all(Some(tool.dialog), "combobox", Name::Is("Then by"))?[0];
    tool.choose(then, "C1 Diameter")?;
    tool.ok()?;
    assert_eq!(values(&tool.applied()?.0, 0), norm(&json!([9.8, 10.0, 10.2, null])));
    tool.page.no_errors()
}

fn subset_condition(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Subset worksheet"])?;
    let condition = tool.field("Condition")?;
    tool.page.wait_eq(true, |page| page.focused(condition))?;
    assert!(tool.ok_disabled()?);
    tool.page.type_text(r#"Diameter >= 10 AND Line = "B""#)?;
    tool.wait_status("Keeps 1 of 4 rows.")?;
    tool.click("radio", "Delete these rows")?;
    tool.wait_status("Keeps 3 of 4 rows.")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(values(&worksheet, 0), norm(&json!([9.8, null, 10.0])));
    assert_eq!(log, "Kept 3 of 4 rows.");
    tool.page.no_errors()
}

fn subset_errors(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Subset worksheet"])?;
    tool.fill("Condition", "Diametr > 10")?;
    tool.wait_status("There is no column named “Diametr”. (at character 1)")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Condition", "Line")?;
    let dialog = tool.dialog;
    tool.page.wait_for("the error", |page| {
        let status = page.find(Some(dialog), "status", Name::Any)?;
        Ok(page.text(status)?.contains("must be true or false"))
    })?;
    tool.page.no_errors()
}

fn subset_rows(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Subset worksheet"])?;
    tool.click("radio", "Row numbers")?;
    tool.fill("Rows", "2:3")?;
    tool.wait_status("Keeps 2 of 4 rows.")?;
    tool.ok()?;
    assert_eq!(values(&tool.applied()?.0, 1), json!(["A", "B"]));
    tool.page.no_errors()
}

fn stack(site: &Site) -> Result<()> {
    let wide = json!([
        { "name": "Before", "type": "numeric", "values": [1, 2] },
        { "name": "After", "type": "numeric", "values": [3, 4] },
    ]);
    let mut tool = open(site, &["Data", "Stack columns"], wide, (0, 0), (0, 0))?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(
        worksheet.as_array().map(|columns| columns[2..].to_vec()),
        Some(vec![
            norm(&json!({ "name": "Stacked", "type": "numeric", "values": [1, 2, 3, 4] })),
            json!({ "name": "Source", "type": "text", "values": ["Before", "Before", "After", "After"] }),
        ])
    );
    assert_eq!(log, "Stacked 2 columns into C3.");
    tool.page.no_errors()
}

fn unstack(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Unstack column"])?;
    let groups = tool.page.find(Some(tool.dialog), "combobox", Name::Has("Groups"))?;
    assert_eq!(tool.page.prop(groups, "value")?, "1");
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    let added: Vec<Value> =
        worksheet.as_array().into_iter().flatten().skip(3).map(|column| json!([column["name"], column["values"]])).collect();
    assert_eq!(added, [norm(&json!(["Diameter_B", [10.2, null]])), norm(&json!(["Diameter_A", [9.8, 10.0]]))]);
    assert_eq!(log, "Unstacked C1 Diameter into 2 columns.");
    tool.page.no_errors()
}

fn recode_new(site: &Site) -> Result<()> {
    let mut tool = open(site, &["Data", "Recode values"], sheet(), (0, 1), (0, 1))?;
    assert!(tool.ok_disabled()?);
    tool.fill("Rule 1: Current value", "A")?;
    tool.fill("Rule 1: New value", "Line A")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(worksheet[3], json!({ "name": "Line_coded", "type": "text", "values": ["B", "Line A", "B", "Line A"] }));
    assert_eq!(log, "Recoded C2-T Line into C4.");
    tool.page.no_errors()
}

fn recode_replace(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Recode values"])?;
    tool.click("button", "Add a rule")?;
    tool.fill("Rule 4: Current value", "*")?;
    tool.fill("Rule 4: New value", "0")?;
    tool.click("radio", "Replace the original column")?;
    tool.ok()?;
    assert_eq!(tool.applied()?.0[0], norm(&json!({ "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, 0, 10.0] })));
    tool.page.no_errors()
}

fn change_type(site: &Site) -> Result<()> {
    let reading = json!([{ "name": "Reading", "type": "text", "values": ["1.5", "n/a", "2"] }]);
    let mut tool = open(site, &["Data", "Change data type"], reading, (0, 0), (0, 0))?;
    assert!(tool.page.text(tool.dialog)?.contains("Now holds: text"));
    assert_eq!(tool.value("combobox", "Change to")?, "numeric");
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(worksheet[0], norm(&json!({ "name": "Reading", "type": "numeric", "values": [1.5, null, 2] })));
    assert_eq!(log, "Changed C1-T Reading to numbers. 1 value could not be read and is now missing.");
    tool.page.no_errors()
}

fn extract_date(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Extract from date/time"])?;
    let column = tool.page.find(Some(tool.dialog), "combobox", Name::Is("Column"))?;
    let options = tool.page.call(column, "function(){return [...this.options].map((o)=>o.textContent)}", &[])?;
    assert_eq!(options, json!(["C3-D When"]));
    tool.choose_in("Extract", "Week of the year (ISO)")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(worksheet[3], norm(&json!({ "name": "When_week", "type": "numeric", "values": [49, 49, 49, 1] })));
    assert_eq!(log, "Extracted week of the year (iso) from C3-D When into C4.");
    tool.page.no_errors()
}

fn extract_no_dates(site: &Site) -> Result<()> {
    let only = json!([sheet()[0]]);
    let mut tool = open(site, &["Data", "Extract from date/time"], only, (0, 0), (0, 0))?;
    assert!(tool.page.text(tool.dialog)?.contains("No column holds dates."));
    assert!(tool.ok_disabled()?);
    tool.page.no_errors()
}

fn patterned(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Make patterned data"])?;
    tool.fill("To", "3")?;
    tool.fill("Repeat each value (times)", "2")?;
    tool.wait_status("6 values: 1, 1, 2, 2, 3, 3")?;
    tool.fill("Name of the new column (optional)", "Part")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(worksheet[3], norm(&json!({ "name": "Part", "type": "numeric", "values": [1, 1, 2, 2, 3, 3] })));
    assert_eq!(log, "Stored 6 values in C4.");
    tool.page.no_errors()
}

fn patterned_endless(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Make patterned data"])?;
    tool.fill("In steps of", "0")?;
    let dialog = tool.dialog;
    tool.page.wait_for("the refusal", |page| {
        let status = page.find(Some(dialog), "status", Name::Any)?;
        Ok(page.text(status)?.contains("never reach the end"))
    })?;
    assert!(tool.ok_disabled()?);
    tool.page.no_errors()
}

fn calculator_stores(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Calculator"])?;
    let formula = tool.field("Formula")?;
    tool.page.wait_eq(true, |page| page.focused(formula))?;
    assert!(tool.ok_disabled()?);
    tool.page.type_text("Diameter * 2")?;
    tool.wait_status("Numbers, 4 values: 20.4, 19.6, *, 20")?;
    tool.fill("Name of the new column (optional)", "Double")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(worksheet[3], norm(&json!({ "name": "Double", "type": "numeric", "values": [20.4, 19.6, null, 20] })));
    assert_eq!(log, "Stored Diameter * 2 in C4.");
    tool.page.no_errors()
}

fn calculator_inserts(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Calculator"])?;
    tool.choose_in("Insert a function", "STDEV")?;
    tool.click("button", "Insert STDEV")?;
    let formula = tool.field("Formula")?;
    assert_eq!(tool.page.prop(formula, "value")?, "STDEV(");
    tool.page.wait_eq(true, |page| page.focused(formula))?;
    tool.click("button", "Insert C1 Diameter")?;
    tool.page.type_text(")")?;
    assert_eq!(tool.page.prop(formula, "value")?, "STDEV('Diameter')");
    tool.wait_status("Numbers, a single value: 0.2")?;
    tool.page.no_errors()
}

fn calculator_errors(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Calculator"])?;
    let formula = tool.field("Formula")?;
    tool.page.click(formula)?;
    tool.page.type_text(r#"UPPER(Line) & "-" & ("#)?;
    tool.wait_status("The formula ends too soon. (at character 22)")?;
    assert!(tool.ok_disabled()?);
    // & turns numbers into text.
    tool.page.type_text("Diameter)")?;
    tool.wait_status(r#"Text, 4 values: B-10.2, A-9.8, "", A-10"#)?;
    tool.page.fill(formula, "UPPER(Diameter)")?;
    tool.wait_status("UPPER works with text only. (at character 1)")?;
    tool.page.fill(formula, "YEAR(When)")?;
    tool.page.press("Enter")?;
    assert_eq!(values(&tool.applied()?.0, 3), norm(&json!([2026, 2026, 2026, 2027])));
    tool.page.no_errors()
}

fn calculator_overwrites(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Calculator"])?;
    tool.choose_in("Store the result in", "C1 Diameter")?;
    let dialog = tool.dialog;
    tool.page.wait_for("the name to go", |page| {
        Ok(page.query(Some(dialog), "textbox", Name::Is("Name of the new column (optional)"))?.is_none())
    })?;
    tool.fill("Formula", "ROUND(Diameter, 0)")?;
    tool.page.press("Enter")?;
    assert_eq!(tool.applied()?.0[0], norm(&json!({ "name": "Diameter", "type": "numeric", "values": [10, 10, null, 10] })));
    tool.page.no_errors()
}

fn cancel(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Data", "Sort"])?;
    tool.click("button", "Cancel")?;
    tool.page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    tool.page.eval("new Promise((done) => setTimeout(done, 400))")?;
    let stored = tool.stored()?;
    assert!(stored.is_null() || stored == tool.start, "{stored}");
    assert_eq!(last_log(&mut tool.page)?, "");
    tool.page.no_errors()
}

fn random(distribution: &str, parameters: Vec<f64>, seed: f64, rows: usize, columns: usize) -> Result<Vec<Vec<f64>>> {
    let input = RandomInput { distribution: distribution.to_owned(), parameters, seed, rows, columns };
    random_columns(&input).map_err(|error| format!("{error:?}"))?.ok_or_else(|| "no random values".to_owned())
}

/// Values drawn in the page against the same draws here: natively, exp, ln and pow are glibc's,
/// and in WebAssembly the libm crate's, which can part in the last bit.
fn assert_close(actual: &Value, expected: &[f64]) {
    let actual: Vec<f64> = actual.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    assert_eq!(actual.len(), expected.len(), "{actual:?} {expected:?}");
    for (a, b) in actual.iter().zip(expected) {
        assert!((a - b).abs() <= 1e-14 * b.abs(), "{actual:?} {expected:?}");
    }
}

fn random_normal(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Random data"])?;
    assert_eq!(tool.value("textbox", "Rows")?, "4");
    tool.fill("Seed", "2026")?;
    let expected = random("normal", vec![0.0, 1.0], 2026.0, 4, 1)?.remove(0);
    // The preview writes each value to 12 significant digits, as JavaScript does.
    let shown = tool.page.eval(&format!("{}.map((x) => String(Number(x.toPrecision(12)))).join(', ')", json!(expected)))?;
    tool.wait_status(&format!("First values: {}", shown.as_str().unwrap_or_default()))?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!([&worksheet[3]["name"], &worksheet[3]["type"]], [&json!(""), &json!("numeric")]);
    assert_close(&worksheet[3]["values"], &expected);
    assert_eq!(log, "Stored 4 random values in C4. Normal, mean = 0, standard deviation = 1; seed 2026.");
    tool.page.no_errors()
}

fn random_weibull(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Random data"])?;
    tool.choose_in("Distribution", "weibull")?;
    assert!(tool.page.text(tool.dialog)?.contains("The scale is the life by which 63.2% have failed"));
    tool.fill("Shape", "1.5")?;
    tool.fill("Scale", "100")?;
    tool.fill("Rows", "3")?;
    tool.fill("Columns", "2")?;
    tool.fill("Name of the new columns (optional)", "Life")?;
    tool.fill("Seed", "7")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    let expected = random("weibull", vec![1.5, 100.0, 0.0], 7.0, 3, 2)?;
    assert_eq!(worksheet.as_array().map(Vec::len), Some(5));
    for (index, name) in [(3, "Life 1"), (4, "Life 2")] {
        assert_eq!([&worksheet[index]["name"], &worksheet[index]["type"]], [&json!(name), &json!("numeric")]);
        assert_close(&worksheet[index]["values"], &expected[index - 3]);
    }
    assert_eq!(log, "Stored 2 columns of 3 random values in C4 to C5. Weibull, shape = 1.5, scale = 100; seed 7.");
    tool.page.no_errors()
}

fn random_ranges(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Random data"])?;
    tool.fill("Standard deviation", "0")?;
    tool.wait_status("Standard deviation must be greater than 0.")?;
    let sd = tool.field("Standard deviation")?;
    assert_eq!(tool.page.attr(sd, "aria-invalid")?.as_deref(), Some("true"));
    assert!(tool.ok_disabled()?);
    tool.fill("Standard deviation", "2")?;
    tool.fill("Rows", "2000000")?;
    let dialog = tool.dialog;
    tool.page.wait_for("the size refusal", |page| {
        let status = page.find(Some(dialog), "status", Name::Any)?;
        Ok(page.text(status)?.contains("up to 1,000,000 values"))
    })?;
    tool.fill("Rows", "10")?;
    tool.fill("Seed", "0")?;
    tool.wait_status("The seed is a whole number from 1 to 4294967295.")?;
    assert!(tool.ok_disabled()?);
    tool.page.no_errors()
}

fn random_too_large(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Random data"])?;
    tool.choose_in("Distribution", "poisson")?;
    tool.fill("Mean", "1000000000")?;
    tool.wait_status("These parameters are too large to draw values from.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Mean", "1000000")?;
    let ok = tool.page.find(Some(tool.dialog), "button", Name::Is("OK"))?;
    tool.page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    tool.page.no_errors()
}

fn distributions_cdf(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Probability distributions"])?;
    let cumulative = tool.page.find(Some(tool.dialog), "radio", Name::Is("Cumulative probability, P(X ≤ x)"))?;
    assert_eq!(tool.page.prop(cumulative, "checked")?, true);
    assert!(tool.ok_disabled()?);
    tool.fill("Values of x", "1.96 3")?;
    tool.wait_status("P(X ≤ 1.96) = 0.975002104852; P(X ≤ 3) = 0.998650101968")?;
    tool.ok()?;
    assert_eq!(tool.reported("en")?, "Normal, mean = 0, standard deviation = 1: P(X ≤ 1.96) = 0.975002104852; P(X ≤ 3) = 0.998650101968.");
    let stored = tool.stored()?;
    assert!(stored.is_null() || stored == tool.start, "{stored}");
    assert_eq!(
        tool.reported("es")?,
        "Normal, media = 0, desviación estándar = 1: P(X ≤ 1.96) = 0.975002104852; P(X ≤ 3) = 0.998650101968."
    );
    tool.page.no_errors()
}

fn distributions_discrete(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Probability distributions"])?;
    tool.choose_in("Distribution", "binomial")?;
    tool.page.find(Some(tool.dialog), "radio", Name::Is("Probability, P(X = x)"))?;
    tool.click("radio", "Inverse cumulative probability: x from P(X ≤ x)")?;
    tool.fill("Event probability", "0.3")?;
    tool.fill("Probabilities", "0.5")?;
    tool.ok()?;
    assert_eq!(
        tool.reported("en")?,
        "Binomial, number of trials = 10, event probability = 0.3: x = 3 is the smallest x with P(X ≤ x) ≥ 0.5; P(X ≤ 3) = 0.6496107184."
    );
    tool.page.no_errors()
}

fn distributions_range(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Probability distributions"])?;
    tool.click("radio", "Inverse cumulative probability: x from P(X ≤ x)")?;
    tool.fill("Probabilities", "0.5 1.5")?;
    tool.wait_status("Probabilities go from 0 to 1.")?;
    assert!(tool.ok_disabled()?);
    tool.page.no_errors()
}

fn distributions_density(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Calc", "Probability distributions"])?;
    tool.click("radio", "Probability density, f(x)")?;
    tool.fill("Mean", "10")?;
    tool.fill("Standard deviation", "0.2")?;
    tool.click("radio", "A column, with the results in a new column")?;
    assert_eq!(tool.value("combobox", "Input column")?, "0");
    let name = tool.field("Name of the new column (optional)")?;
    assert_eq!(tool.page.prop(name, "placeholder")?, "Density of Diameter");
    let dialog = tool.dialog;
    tool.page.wait_for("the preview", |page| {
        let status = page.find(Some(dialog), "status", Name::Any)?;
        Ok(page.text(status)?.starts_with("Numbers, 4 values: "))
    })?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    let density = |x: f64| -> Result<Value> {
        let input = ProbabilityInput { mode: Mode::Pdf, distribution: "normal".to_owned(), parameters: vec![10.0, 0.2], x: vec![x] };
        Ok(json!(probabilities(&input).map_err(|error| format!("{error:?}"))?[0]))
    };
    let expected = json!({
        "name": "Density of Diameter",
        "type": "numeric",
        "values": [density(10.2)?, density(9.8)?, null, density(10.0)?],
    });
    assert_eq!(worksheet[3], norm(&expected));
    assert_eq!(log, "Stored the probability density of Diameter in C4. Normal, mean = 10, standard deviation = 0.2.");
    tool.page.no_errors()
}

fn learn_links(site: &Site) -> Result<()> {
    let menus: [&[&str]; 11] = [
        &["Data", "Sort"],
        &["Data", "Subset worksheet"],
        &["Data", "Stack columns"],
        &["Data", "Unstack column"],
        &["Data", "Recode values"],
        &["Data", "Change data type"],
        &["Data", "Extract from date/time"],
        &["Calc", "Calculator"],
        &["Calc", "Make patterned data"],
        &["Calc", "Random data"],
        &["Calc", "Probability distributions"],
    ];
    for menu in menus {
        let mut tool = open_at(site, menu)?;
        // Data and Calc tools have no formulas page section, so the lesson is the only link.
        let links = tool.page.all(Some(tool.dialog), "link", Name::Any)?;
        assert_eq!(links.len(), 1, "{menu:?}");
        assert_eq!(tool.page.text(links[0])?, "Learn about this tool (opens in a new tab)");
        let href = tool.page.attr(links[0], "href")?.unwrap_or_default();
        let slug = href.strip_prefix("/learn/").and_then(|rest| rest.strip_suffix('/')).unwrap_or_default();
        assert!(!slug.is_empty() && slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{href}");
        assert_eq!(tool.page.attr(links[0], "target")?.as_deref(), Some("_blank"));
        tool.page.no_errors()?;
    }
    Ok(())
}

const GAGE_WORKSHEET: [&str; 4] = ["Stat", "Quality Tools", "Gage study", "Create gage R&R study worksheet"];

fn gage_worksheet_standard(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &GAGE_WORKSHEET)?;
    assert_eq!(tool.value("textbox", "Number of parts")?, "10");
    tool.fill("Number of parts", "3")?;
    tool.fill("Number of operators", "2")?;
    tool.fill("Number of trials", "2")?;
    tool.fill("Operators' names (optional)", "Ana, Luis")?;
    tool.fill("Name of the readings' column", "Bore")?;
    tool.click("radio", "Keep the standard order (no shuffling)")?;
    tool.fill("Seed", "7")?;
    tool.wait_status("12 runs. The first: Ana measures part 1 (trial 1); Ana measures part 2 (trial 1); Ana measures part 3 (trial 1); …")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(log, "Created a gage R&R study worksheet: 3 parts × 2 operators × 2 trials, 12 runs in columns C4 to C9 (seed 7).");
    let names: Vec<&Value> = (3..9).map(|j| &worksheet[j]["name"]).collect();
    assert_eq!(names, [&json!("Run order"), &json!("Std order"), &json!("Part"), &json!("Operator"), &json!("Trial"), &json!("Bore")]);
    let numbers = |values: &[f64]| norm(&json!(values));
    assert_eq!(norm(&worksheet[3]["values"]), numbers(&[1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12.]));
    assert_eq!(norm(&worksheet[4]["values"]), numbers(&[1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 11., 12.]));
    assert_eq!(norm(&worksheet[5]["values"]), numbers(&[1., 2., 3., 1., 2., 3., 1., 2., 3., 1., 2., 3.]));
    assert_eq!(worksheet[6]["values"], json!(["Ana", "Ana", "Ana", "Luis", "Luis", "Luis", "Ana", "Ana", "Ana", "Luis", "Luis", "Luis"]));
    assert_eq!(worksheet[6]["type"], json!("text"));
    assert_eq!(norm(&worksheet[7]["values"]), numbers(&[1., 1., 1., 1., 1., 1., 2., 2., 2., 2., 2., 2.]));
    assert_eq!(worksheet[8]["type"], json!("numeric"));
    assert!(worksheet[8]["values"].as_array().is_none_or(|values| values.iter().all(Value::is_null)));
    tool.page.no_errors()
}

fn gage_worksheet_shuffled(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &GAGE_WORKSHEET)?;
    // Too few parts, names that do not match the operators, a seed out of range: OK waits.
    tool.fill("Number of parts", "1")?;
    tool.wait_status("Give at least 2 parts, 1 operator and 1 trial (at most 500 parts, 50 operators, 20 trials and 100,000 runs).")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Number of parts", "10")?;
    tool.fill("Operators' names (optional)", "Ana, Luis")?;
    tool.wait_status("Give 3 names, one for each operator, or none.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Operators' names (optional)", "")?;
    tool.fill("Seed", "0")?;
    tool.wait_status("The seed is a whole number from 1 to 4294967295.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Seed", "2026")?;
    let dialog = tool.dialog;
    tool.page.wait_for("the preview", |page| {
        let status = page.find(Some(dialog), "status", Name::Any)?;
        Ok(page.text(status)?.starts_with("60 runs. The first: A measures part "))
    })?;
    tool.ok()?;
    let (worksheet, _) = tool.applied()?;
    // Each operator and trial a block of the ten parts in a shuffled order, A, B, C in turn.
    let parts: Vec<i64> =
        worksheet[5]["values"].as_array().into_iter().flatten().filter_map(|value| value.as_f64().map(|x| x as i64)).collect();
    let operators: Vec<&str> = worksheet[6]["values"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    assert_eq!((parts.len(), operators.len()), (60, 60));
    for (k, block) in parts.chunks(10).enumerate() {
        let mut sorted = block.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, (1..=10).collect::<Vec<i64>>());
        assert!(operators[k * 10..(k + 1) * 10].iter().all(|name| *name == ["A", "B", "C"][k % 3]));
    }
    assert!(parts.chunks(10).any(|block| block != (1..=10).collect::<Vec<i64>>()));
    tool.page.no_errors()
}

const FACTORIAL: [&str; 4] = ["Stat", "DOE", "Factorial design", "Create 2-level factorial design"];

fn factorial_design(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &FACTORIAL)?;
    assert_eq!(tool.value("textbox", "Number of factors")?, "3");
    tool.wait_status("8 runs: 8 corner runs and 0 center points, in 1 block. Full factorial: every effect can be estimated on its own.")?;
    tool.fill("Number of factors", "4")?;
    // Four factors start at the half fraction of resolution IV; the full factorial is offered too.
    assert_eq!(tool.value("combobox", "Runs")?, "8");
    tool.choose_in("Runs", "16 runs, full factorial")?;
    tool.wait_status("16 runs: 16 corner runs and 0 center points, in 1 block. Full factorial: every effect can be estimated on its own.")?;
    tool.choose_in("Runs", "8 runs, 1/2 fraction, resolution IV")?;
    tool.fill("Factor 1: name", "Temp")?;
    tool.fill("Factor 1: low", "160")?;
    tool.fill("Factor 1: high", "180")?;
    tool.fill("Factor 4: name", "Supplier")?;
    tool.fill("Factor 4: low", "Acme")?;
    tool.fill("Factor 4: high", "Best")?;
    // A name used twice, and center points with a factor in words: OK waits.
    tool.fill("Factor 2: name", "Temp")?;
    tool.wait_status("Factor 2 needs a name no other factor has and two different levels: two numbers, or two words.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Factor 2: name", "B")?;
    tool.fill("Center points per block", "2")?;
    tool.wait_status("Center points need every factor in numbers; factor 4 has words for its levels.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Center points per block", "0")?;
    tool.click("checkbox", "Randomize the runs within each block")?;
    tool.wait_status(
        "8 runs: 8 corner runs and 0 center points, in 1 block. Generators: D = ABC. Defining relation: I = ABCD. \
         Aliases, up to three factors: A + BCD; B + ACD; C + ABD; D + ABC; AB + CD; AC + BD; AD + BC.",
    )?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(log, "Created a 2-level factorial design: 4 factors, 8 runs, 1 block, in columns C4 to C11, in standard order.");
    let names: Vec<&Value> = (3..11).map(|j| &worksheet[j]["name"]).collect();
    assert_eq!(
        names,
        [
            &json!("Std order"),
            &json!("Run order"),
            &json!("Center pt"),
            &json!("Blocks"),
            &json!("Temp"),
            &json!("B"),
            &json!("C"),
            &json!("Supplier")
        ]
    );
    let numbers = |values: &[f64]| norm(&json!(values));
    assert_eq!(norm(&worksheet[3]["values"]), numbers(&[1., 2., 3., 4., 5., 6., 7., 8.]));
    assert_eq!(norm(&worksheet[4]["values"]), numbers(&[1., 2., 3., 4., 5., 6., 7., 8.]));
    assert_eq!(norm(&worksheet[5]["values"]), numbers(&[1.; 8]));
    assert_eq!(norm(&worksheet[6]["values"]), numbers(&[1.; 8]));
    assert_eq!(norm(&worksheet[7]["values"]), numbers(&[160., 180., 160., 180., 160., 180., 160., 180.]));
    assert_eq!(norm(&worksheet[8]["values"]), numbers(&[-1., -1., 1., 1., -1., -1., 1., 1.]));
    assert_eq!(norm(&worksheet[9]["values"]), numbers(&[-1., -1., -1., -1., 1., 1., 1., 1.]));
    // D = ABC, as the e-Handbook's 2^(4-1) design gives it.
    assert_eq!(worksheet[10]["values"], json!(["Acme", "Best", "Best", "Acme", "Best", "Acme", "Acme", "Best"]));
    assert_eq!(worksheet[10]["type"], json!("text"));
    tool.page.no_errors()
}

const GENERAL: [&str; 4] = ["Stat", "DOE", "Factorial design", "Create general full factorial design"];

fn general_design(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &GENERAL)?;
    assert_eq!(tool.value("textbox", "Number of factors")?, "2");
    let analyze = "Every main effect and interaction can be estimated. Analyze the results with Stat › ANOVA › General linear model.";
    tool.wait_status(&format!("6 runs: every combination of 3 × 2 levels, in 1 block. {analyze}"))?;
    tool.fill("Factor 1: name", "Temp")?;
    tool.fill("Factor 1: levels", "150; 175; 150")?;
    tool.wait_status("Factor 1 needs a name no other factor has and from 2 to 100 different levels, separated by semicolons.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Factor 1: levels", "150; 175; 200")?;
    tool.fill("Factor 2: name", "Supplier")?;
    tool.fill("Factor 2: levels", "North; South")?;
    tool.fill("Replicates", "2")?;
    tool.choose_in("Blocks", "2 blocks")?;
    tool.click("checkbox", "Randomize the runs within each block")?;
    tool.wait_status(&format!("12 runs: every combination of 3 × 2 levels, in 2 blocks. {analyze}"))?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(log, "Created a general full factorial design: 2 factors, 12 runs, 2 blocks, in columns C4 to C9, in standard order.");
    let names: Vec<&Value> = (3..9).map(|j| &worksheet[j]["name"]).collect();
    assert_eq!(
        names,
        [&json!("Std order"), &json!("Run order"), &json!("Center pt"), &json!("Blocks"), &json!("Temp"), &json!("Supplier")]
    );
    let numbers = |values: &[f64]| norm(&json!(values));
    assert_eq!(norm(&worksheet[3]["values"]), numbers(&(1..=12).map(f64::from).collect::<Vec<_>>()));
    assert_eq!(norm(&worksheet[5]["values"]), numbers(&[1.; 12]));
    assert_eq!(norm(&worksheet[6]["values"]), numbers(&[1., 1., 1., 1., 1., 1., 2., 2., 2., 2., 2., 2.]));
    assert_eq!(norm(&worksheet[7]["values"]), numbers(&[150., 150., 175., 175., 200., 200., 150., 150., 175., 175., 200., 200.]));
    assert_eq!(
        worksheet[8]["values"],
        json!(["North", "South", "North", "South", "North", "South", "North", "South", "North", "South", "North", "South"])
    );
    assert_eq!(worksheet[8]["type"], json!("text"));
    tool.page.no_errors()
}

const RESPONSE_SURFACE: [&str; 4] = ["Stat", "DOE", "Response surface design", "Create response surface design"];

const FIT_QUADRATIC: &str = "Analyze the results with Stat › DOE › Response surface design › Analyze response surface design.";

fn composite_design(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &RESPONSE_SURFACE)?;
    assert_eq!(tool.value("textbox", "Number of factors")?, "3");
    assert_eq!(tool.value("textbox", "Center points")?, "6");
    tool.wait_status(&format!(
        "20 runs: 8 cube runs, 6 axial points at α = 1.68179 and 6 center points, in 1 block. The factors run over A from -1.68179 to \
         1.68179; B from -1.68179 to 1.68179; C from -1.68179 to 1.68179. {FIT_QUADRATIC}"
    ))?;
    tool.fill("Number of factors", "2")?;
    tool.fill("Factor 1: name", "Temp")?;
    tool.fill("Factor 1: low", "10")?;
    tool.fill("Factor 1: high", "20")?;
    tool.fill("Factor 2: name", "Time")?;
    tool.fill("Factor 2: low", "1")?;
    tool.fill("Factor 2: high", "3")?;
    tool.click("radio", "Orthogonal blocks")?;
    tool.wait_status("Orthogonal blocks need the design in 2 or more blocks.")?;
    assert!(tool.ok_disabled()?);
    tool.choose_in("Blocks", "2 blocks: the cube, then the axial points")?;
    tool.click("checkbox", "Randomize the runs within each block")?;
    tool.wait_status(&format!(
        "14 runs: 4 cube runs, 4 axial points at α = 1.41421 and 6 center points, in 2 blocks. The factors run over Temp from 7.92893 \
         to 22.0711; Time from 0.585786 to 3.41421. {FIT_QUADRATIC}"
    ))?;
    assert_eq!(tool.value("textbox", "Center points in each cube block")?, "3");
    assert_eq!(tool.value("textbox", "Center points in the axial block")?, "3");
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(
        log,
        "Created a central composite design: 2 factors, 14 runs, 2 blocks, α = 1.41421, in columns C4 to C9, in standard order."
    );
    let names: Vec<&Value> = (3..9).map(|j| &worksheet[j]["name"]).collect();
    assert_eq!(names, [&json!("Std order"), &json!("Run order"), &json!("Pt type"), &json!("Blocks"), &json!("Temp"), &json!("Time")]);
    let numbers = |values: &[f64]| norm(&json!(values));
    let alpha = std::f64::consts::SQRT_2;
    assert_eq!(norm(&worksheet[5]["values"]), numbers(&[1., 1., 1., 1., 0., 0., 0., -1., -1., -1., -1., 0., 0., 0.]));
    assert_eq!(norm(&worksheet[6]["values"]), numbers(&[[1.; 7], [2.; 7]].concat()));
    assert_eq!(
        norm(&worksheet[7]["values"]),
        numbers(&[10., 20., 10., 20., 15., 15., 15., 15. - alpha * 5., 15. + alpha * 5., 15., 15., 15., 15., 15.])
    );
    assert_eq!(norm(&worksheet[8]["values"]), numbers(&[1., 1., 3., 3., 2., 2., 2., 2., 2., 2. - alpha, 2. + alpha, 2., 2., 2.]));
    tool.page.no_errors()
}

fn box_behnken_design(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &RESPONSE_SURFACE)?;
    tool.click("radio", "Box-Behnken")?;
    let edges = "runs at the middles of the edges";
    tool.wait_status(&format!("15 runs: 12 {edges} and 3 center points, in 1 block; each factor takes three levels. {FIT_QUADRATIC}"))?;
    assert_eq!(tool.value("textbox", "Center points")?, "3");
    tool.fill("Number of factors", "8")?;
    tool.wait_status("Give a whole number of factors from 3 to 7.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Number of factors", "3")?;
    tool.fill("Replicates", "2")?;
    tool.click("checkbox", "Put each replicate in a block of its own")?;
    tool.fill("Seed", "7")?;
    tool.wait_status(&format!("30 runs: 24 {edges} and 6 center points, in 2 blocks; each factor takes three levels. {FIT_QUADRATIC}"))?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(
        log,
        "Created a Box-Behnken design: 3 factors, 30 runs, 2 blocks, in columns C4 to C10, the runs shuffled within each block (seed 7)."
    );
    let column = |j: usize| -> Vec<f64> { worksheet[j]["values"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
    let (standard, point, blocks) = (column(3), column(5), column(6));
    assert_eq!(blocks, [[1.; 15], [2.; 15]].concat());
    for b in 0..2 {
        let mut order: Vec<f64> = standard[b * 15..(b + 1) * 15].to_vec();
        order.sort_by(f64::total_cmp);
        assert_eq!(order, (b * 15 + 1..=(b + 1) * 15).map(|i| i as f64).collect::<Vec<_>>());
        let block = &point[b * 15..(b + 1) * 15];
        assert_eq!((block.iter().filter(|&&p| p == 2.).count(), block.iter().filter(|&&p| p == 0.).count()), (12, 3));
    }
    // Each run sets two factors at ±1 and one at 0, or all three at 0.
    let settings: Vec<Vec<f64>> = (7..10).map(column).collect();
    for (i, &kind) in point.iter().enumerate() {
        let zeros = settings.iter().filter(|factor| factor[i] == 0.).count();
        assert_eq!(zeros, if kind == 0. { 3 } else { 1 }, "run {i}");
    }
    tool.page.no_errors()
}

const MIXTURE: [&str; 4] = ["Stat", "DOE", "Mixture design", "Create mixture design"];

fn mixture_lattice(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &MIXTURE)?;
    assert_eq!(tool.value("textbox", "Number of components")?, "3");
    assert_eq!(tool.value("textbox", "Degree of the lattice")?, "2");
    tool.wait_status(
        "10 runs: 3 vertices, 3 other blends on the edges and faces, 1 at the centroid and 3 axial check blends, in 1 block.",
    )?;
    tool.fill("Degree of the lattice", "0")?;
    tool.wait_status("Give the degree as a whole number from 1 to 10.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Degree of the lattice", "2")?;
    tool.fill("Component 2: name", "A")?;
    tool.wait_status("Component 2 needs a name of its own, a lower limit of 0 or more and an upper limit above it.")?;
    tool.fill("Component 2: name", "B")?;
    tool.click("checkbox", "Randomize the runs within each block")?;
    tool.wait_status(
        "10 runs: 3 vertices, 3 other blends on the edges and faces, 1 at the centroid and 3 axial check blends, in 1 block.",
    )?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(
        log,
        "Created a simplex lattice mixture design of degree 2: 3 components, 10 runs, 1 block, in columns C4 to C10, in standard order."
    );
    let names: Vec<&Value> = (3..10).map(|j| &worksheet[j]["name"]).collect();
    assert_eq!(
        names,
        [&json!("Std order"), &json!("Run order"), &json!("Pt type"), &json!("Blocks"), &json!("A"), &json!("B"), &json!("C")]
    );
    let numbers = |values: &[f64]| norm(&json!(values));
    assert_eq!(norm(&worksheet[5]["values"]), numbers(&[1., 1., 1., 2., 2., 2., 0., -1., -1., -1.]));
    let (third, sixth) = (1.0 / 3.0, 1.0 / 6.0);
    assert_eq!(norm(&worksheet[7]["values"]), numbers(&[1., 0., 0., 0.5, 0.5, 0., third, 2. / 3., sixth, sixth]));
    tool.page.no_errors()
}

fn mixture_extreme_vertices(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &MIXTURE)?;
    tool.click("radio", "Extreme vertices (lower and upper limits)")?;
    assert_eq!(tool.value("textbox", "Degree of the design")?, "1");
    tool.fill("Number of components", "4")?;
    // McLean and Anderson's flare: magnesium, two nitrates and a binder.
    for (n, (name, low, high)) in
        [("Mg", "0.4", "0.6"), ("NaNO3", "0.1", "0.5"), ("SrNO3", "0.1", "0.5"), ("Binder", "0.03", "0.08")].into_iter().enumerate()
    {
        tool.fill(&format!("Component {}: name", n + 1), name)?;
        tool.fill(&format!("Component {}: lower limit", n + 1), low)?;
        tool.fill(&format!("Component {}: upper limit", n + 1), high)?;
    }
    tool.wait_status(
        "17 runs: 8 vertices, 0 other blends on the edges and faces, 1 at the centroid and 8 axial check blends, in 1 block.",
    )?;
    tool.fill("Component 1: lower limit", "0.9")?;
    tool.wait_status("Component 1 needs a name of its own, a lower limit of 0 or more and an upper limit above it.")?;
    tool.fill("Component 1: upper limit", "0.95")?;
    tool.wait_status(
        "The lower limits must add up to less than the total, and the upper ones to more, so that some blends are left to try.",
    )?;
    assert!(tool.ok_disabled()?);
    tool.fill("Component 1: lower limit", "0.4")?;
    tool.fill("Component 1: upper limit", "0.6")?;
    tool.fill("Degree of the design", "2")?;
    tool.click("checkbox", "Add the axial check blends, halfway between the centroid and each vertex")?;
    tool.fill("Replicates", "2")?;
    tool.click("checkbox", "Put each replicate in a block of its own")?;
    tool.fill("Seed", "11")?;
    tool.wait_status(
        "42 runs: 16 vertices, 24 other blends on the edges and faces, 2 at the centroid and 0 axial check blends, in 2 blocks.",
    )?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(
        log,
        "Created an extreme vertices mixture design of degree 2: 4 components, 42 runs, 2 blocks, in columns C4 to C11, the runs shuffled within each block (seed 11)."
    );
    let column = |j: usize| -> Vec<f64> { worksheet[j]["values"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
    assert_eq!(column(6), [[1.; 21], [2.; 21]].concat());
    // Every blend adds up to 1 and keeps each component within its limits.
    let amounts: Vec<Vec<f64>> = (7..11).map(column).collect();
    for i in 0..42 {
        let total: f64 = amounts.iter().map(|component| component[i]).sum();
        assert!((total - 1.0).abs() < 1e-12, "run {i}: {total}");
        assert!((0.4 - 1e-12..=0.6 + 1e-12).contains(&amounts[0][i]) && (0.03 - 1e-12..=0.08 + 1e-12).contains(&amounts[3][i]));
    }
    tool.page.no_errors()
}

const TAGUCHI: [&str; 4] = ["Stat", "DOE", "Taguchi design", "Create Taguchi design"];

fn taguchi_l9(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &TAGUCHI)?;
    assert_eq!(tool.value("textbox", "Number of factors")?, "3");
    tool.choose_in("Orthogonal array", "L9 (3⁴)")?;
    // The new array resets each factor to three levels in the columns 1, 2 and 3; an L9 puts the
    // interaction of its first two columns in the third and fourth.
    assert_eq!(tool.value("textbox", "Factor 1: levels")?, "1; 2; 3");
    tool.fill("Factor 1: name", "Current")?;
    tool.fill("Factor 2: name", "Time")?;
    tool.fill("Factor 3: name", "Tip")?;
    tool.fill("Factor 1: levels", "9.5; 10.5")?;
    tool.wait_status(
        "Factor 1 needs a name no other factor has, a column from 1 to 4 no other factor uses, and as many different levels as its column has (3), separated by semicolons.",
    )?;
    assert!(tool.ok_disabled()?);
    tool.fill("Factor 1: levels", "9.5; 10.5; 11.5")?;
    tool.fill("Factor 2: levels", "14; 17; 20")?;
    tool.fill("Factor 3: levels", "New; Worn; Old")?;
    let dialog = tool.dialog;
    tool.page.wait_for("the summary", |page| {
        let status = page.find(Some(dialog), "status", Name::Any)?;
        let text = page.text(status)?;
        Ok(text.starts_with("9 runs of the L9 (3⁴) array, its columns 1, 2, 3 holding the factors.")
            && text.contains("Column 3 holds the interaction of Current and Time, so the effect of Tip mixes with it."))
    })?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(log, "Created a Taguchi design on the L9 (3⁴) array: 3 factors, 9 runs, in columns C4 to C6.");
    let names: Vec<&Value> = (3..6).map(|j| &worksheet[j]["name"]).collect();
    assert_eq!(names, [&json!("Current"), &json!("Time"), &json!("Tip")]);
    let numbers = |values: &[f64]| norm(&json!(values));
    assert_eq!(norm(&worksheet[3]["values"]), numbers(&[9.5, 9.5, 9.5, 10.5, 10.5, 10.5, 11.5, 11.5, 11.5]));
    assert_eq!(norm(&worksheet[4]["values"]), numbers(&[14., 17., 20., 14., 17., 20., 14., 17., 20.]));
    assert_eq!(worksheet[5]["values"], json!(["New", "Worn", "Old", "Worn", "Old", "New", "Old", "New", "Worn"]));
    tool.page.no_errors()
}

const PLACKETT_BURMAN: [&str; 4] = ["Stat", "DOE", "Screening design", "Create Plackett-Burman design"];

fn plackett_burman_design(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &PLACKETT_BURMAN)?;
    assert_eq!(tool.value("textbox", "Number of factors")?, "7");
    assert_eq!(tool.value("combobox", "Runs")?, "12");
    tool.fill("Replicates of the corner runs", "2")?;
    tool.choose_in("Blocks", "2 blocks")?;
    tool.fill("Center points per block", "1")?;
    tool.fill("Seed", "5")?;
    tool.wait_status(
        "26 runs: 24 corner runs and 2 center points, in 2 blocks. Each main effect is partly mixed with two-factor interactions, \
         so the design screens for the factors that matter most.",
    )?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(
        log,
        "Created a Plackett-Burman design: 7 factors, 26 runs, 2 blocks, in columns C4 to C14, the runs shuffled within each block (seed 5)."
    );
    let column = |j: usize| -> Vec<f64> { worksheet[j]["values"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
    let (standard, center, blocks) = (column(3), column(5), column(6));
    assert_eq!(blocks, [[1.; 13], [2.; 13]].concat());
    // Each block holds its own 13 runs of the standard order, in a shuffled order, one a center point.
    for b in 0..2 {
        let mut order: Vec<f64> = standard[b * 13..(b + 1) * 13].to_vec();
        order.sort_by(f64::total_cmp);
        assert_eq!(order, (b * 13 + 1..=(b + 1) * 13).map(|i| i as f64).collect::<Vec<_>>());
        assert_eq!(center[b * 13..(b + 1) * 13].iter().filter(|&&c| c == 0.).count(), 1);
    }
    assert!(standard[..13] != (1..=13).map(f64::from).collect::<Vec<_>>()[..]);
    // Each factor high in six corner runs of each replicate, and at 0 in the center points.
    for j in 7..14 {
        let factor = column(j);
        assert_eq!(factor.iter().filter(|&&x| x == 1.).count(), 12);
        assert_eq!(factor.iter().filter(|&&x| x == 0.).count(), 2);
    }
    tool.page.no_errors()
}
