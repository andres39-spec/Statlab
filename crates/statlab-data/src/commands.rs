//! Every worksheet operation by name, with its JSON input and output in the shapes v1's
//! TypeScript used, so the two could be run side by side (v1's differential tests, until R11
//! removed the TypeScript); the Rust tests call them too.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value as Json, json};
use std::cmp::Ordering;

use crate::delimited::{parse_delimited, to_delimited};
use crate::entries::{read_entries, read_info, save_entries};
use crate::files::csv::{CsvOptions, csv_options_for, worksheet_to_csv};
use crate::files::detect::{decode_text, detect_date_order, detect_decimal, detect_delimiter, detect_regional};
use crate::files::import_data::{ImportOptions, count_data, import_rows, suggest_header};
use crate::files::project::{ProjectContent, parse_project, project_to_json};
use crate::format::{column_label, display_number, display_value, format_date, format_number, format_value};
use crate::formula::{FormulaValue, calculate, evaluate_formula, formula_functions, is_reserved_name};
use crate::json::{self, Js};
use crate::menu_leaves::MENU_LEAVES;
use crate::operations::{
    DatePart, Pattern, RecodeRule, SortKey, StackOptions, change_column_type, delete_columns, delete_rows, extract_date_part, filter_rows,
    insert_columns, insert_rows, parse_row_list, patterned_values, recode_column, sort_rows, stack_columns, store_column, unstack_column,
};
use crate::parse::{ParsedCell, decimal_hint, parse_date, parse_input, parse_number};
use crate::recipe::{check_step, json_inline, parse_recipe, recipe_defaults, recipe_from_entries, recipe_text};
use crate::recipe_data::{prepare_recipe, read_recipe_data};
use crate::recipe_json::{prepared_json, reading_json, recipe_data_json, recipe_error_json, recipe_from_js, recipe_json, step_check_json};
use crate::regional::{DateOrder, Decimal, Regional};
use crate::report_settings::read_report_settings;
use crate::results::is_analysis_result;
use crate::settings::{read_settings, shape_of, write_settings};
use crate::source::{column_ref, data_fingerprint, find_column, read_source};
use crate::storage::{deserialize, read_autosave, serialize};
use crate::worksheet::{CellValue, Column, ColumnType, Fill, Range, Worksheet, clear_range, paste_block, rename_column, write_block};

/// How text is ordered: `compare` as JavaScript's `localeCompare`, `natural` as an
/// `Intl.Collator` with `numeric: true`.
pub struct TextOrder<'a> {
    pub compare: &'a dyn Fn(&str, &str) -> Ordering,
    pub natural: &'a dyn Fn(&str, &str) -> Ordering,
}

/// The commands `run` knows.
pub const COMMANDS: &[&str] = &[
    "parse.input",
    "parse.number",
    "parse.date",
    "parse.decimalHint",
    "format.number",
    "format.display",
    "format.date",
    "format.value",
    "format.displayValue",
    "format.label",
    "worksheet.writeBlock",
    "worksheet.pasteBlock",
    "worksheet.clearRange",
    "worksheet.renameColumn",
    "formula.evaluate",
    "formula.calculate",
    "formula.isReservedName",
    "formula.functions",
    "operations.storeColumn",
    "operations.sortRows",
    "operations.filterRows",
    "operations.deleteRows",
    "operations.insertRows",
    "operations.parseRowList",
    "operations.insertColumns",
    "operations.deleteColumns",
    "operations.stackColumns",
    "operations.unstackColumn",
    "operations.recodeColumn",
    "operations.changeColumnType",
    "operations.extractDatePart",
    "operations.patternedValues",
    "delimited.parse",
    "delimited.join",
    "files.csvOptionsFor",
    "files.worksheetToCsv",
    "files.importRows",
    "files.suggestHeader",
    "files.countData",
    "files.detectDelimiter",
    "files.detectDecimal",
    "files.detectDateOrder",
    "files.detectRegional",
    "files.decodeText",
    "storage.serialize",
    "storage.deserialize",
    "storage.readAutosave",
    "json.roundTrip",
    "results.check",
    "source.read",
    "source.fingerprint",
    "source.findColumn",
    "source.columnRef",
    "entries.read",
    "entries.save",
    "entries.readInfo",
    "report.read",
    "project.parse",
    "project.toJson",
    "settings.read",
    "settings.write",
    "settings.doc",
    "recipe.parse",
    "recipe.checkStep",
    "recipe.defaults",
    "recipe.data",
    "recipe.prepare",
    "recipe.fromEntries",
    "recipe.text",
    "recipe.jsonInline",
    "menu.leaves",
];

fn field<T: DeserializeOwned>(input: &Json, name: &str) -> Result<T, String> {
    serde_json::from_value(input.get(name).cloned().unwrap_or(Json::Null)).map_err(|error| format!("{name}: {error}"))
}

fn optional<T: DeserializeOwned>(input: &Json, name: &str) -> Result<Option<T>, String> {
    match input.get(name) {
        None | Some(Json::Null) => Ok(None),
        Some(_) => field(input, name).map(Some),
    }
}

fn parsed_json(cell: ParsedCell) -> Json {
    match cell {
        ParsedCell::Missing => json!({ "kind": "missing" }),
        ParsedCell::Number(value) => json!({ "kind": "number", "value": value }),
        ParsedCell::Date(value) => json!({ "kind": "date", "value": value }),
        ParsedCell::Text(value) => json!({ "kind": "text", "value": value }),
    }
}

fn decimal_json(decimal: Option<Decimal>) -> Json {
    serde_json::to_value(decimal).unwrap_or(Json::Null)
}

/// A delimiter: one ASCII character.
fn ascii(text: &str) -> Result<u8, String> {
    match text.as_bytes() {
        [byte] => Ok(*byte),
        _ => Err(format!("delimiter: {text:?} is not one ASCII character")),
    }
}

/// Variables as `[name, value]` pairs, in the order they were made.
#[derive(Deserialize)]
struct Variable(String, FormulaValue);

/// A value from its JSON text, read as `JSON.parse` does; none if it throws.
fn js_input(text: &str) -> Option<Js> {
    json::parse(text).ok()
}

/// Run a worksheet command on its JSON input and give its JSON output.
pub fn run(command: &str, input: &str, order: &TextOrder) -> Result<String, String> {
    let source = input;
    let input: Json = serde_json::from_str(input).map_err(|error| format!("input: {error}"))?;
    let regional = || field::<Regional>(&input, "regional");
    let worksheet = || field::<Worksheet>(&input, "worksheet");
    let text = || field::<String>(&input, "text");
    let rows = || field::<Vec<Vec<String>>>(&input, "rows");
    let output = match command {
        "parse.input" => parsed_json(parse_input(&text()?, regional()?)),
        "parse.number" => json!(parse_number(&text()?, field(&input, "preferred")?)),
        "parse.date" => json!(parse_date(&text()?, field::<DateOrder>(&input, "order")?)),
        "parse.decimalHint" => decimal_json(decimal_hint(&text()?)),
        "format.number" => json!(format_number(field(&input, "value")?, regional()?)),
        "format.display" => json!(display_number(field(&input, "value")?, regional()?)),
        "format.date" => json!(format_date(field(&input, "timestamp")?, regional()?)),
        "format.value" | "format.displayValue" => {
            let (value, kind) = (field::<CellValue>(&input, "value")?, field::<ColumnType>(&input, "type")?);
            let write = if command == "format.value" { format_value } else { display_value };
            json!(write(&value, kind, regional()?))
        }
        "format.label" => json!(column_label(field(&input, "index")?, optional::<Column>(&input, "column")?.as_ref())),
        "worksheet.writeBlock" => {
            let text_columns: Option<Vec<usize>> = optional(&input, "textColumns")?;
            let block: Vec<Vec<String>> = field(&input, "block")?;
            json!(write_block(
                &worksheet()?,
                field(&input, "top")?,
                field(&input, "left")?,
                &block,
                regional()?,
                &text_columns.unwrap_or_default()
            ))
        }
        "worksheet.pasteBlock" => {
            let text_columns: Option<Vec<usize>> = optional(&input, "textColumns")?;
            let block: Vec<Vec<String>> = field(&input, "block")?;
            let fill: Option<Fill> = optional(&input, "fill")?;
            json!(paste_block(
                &worksheet()?,
                field(&input, "top")?,
                field(&input, "left")?,
                &block,
                regional()?,
                fill,
                &text_columns.unwrap_or_default()
            ))
        }
        "worksheet.clearRange" => json!(clear_range(&worksheet()?, field::<Range>(&input, "range")?)),
        "worksheet.renameColumn" => json!(rename_column(&worksheet()?, field(&input, "index")?, &field::<String>(&input, "name")?)),
        "formula.evaluate" => match evaluate_formula(&text()?, &worksheet()?, order.compare) {
            Ok(result) => json!({ "result": result }),
            Err(error) => json!({ "error": error }),
        },
        "formula.calculate" => {
            let variables: Vec<Variable> = field(&input, "variables")?;
            let variables: Vec<(String, FormulaValue)> = variables.into_iter().map(|Variable(name, value)| (name, value)).collect();
            match calculate(&field::<String>(&input, "input")?, &worksheet()?, &variables, order.compare) {
                Ok(calculation) => json!({ "calculation": calculation }),
                Err(error) => json!({ "error": error }),
            }
        }
        "formula.isReservedName" => json!(is_reserved_name(&field::<String>(&input, "name")?)),
        "formula.functions" => json!(formula_functions()),
        "operations.storeColumn" => json!(store_column(&worksheet()?, field(&input, "index")?, field(&input, "column")?)),
        "operations.sortRows" => {
            let (columns, keys): (Vec<usize>, Vec<SortKey>) = (field(&input, "columns")?, field(&input, "keys")?);
            json!(sort_rows(&worksheet()?, &columns, &keys, order.natural))
        }
        "operations.filterRows" => {
            let keep: Vec<usize> = field(&input, "rows")?;
            json!(filter_rows(&worksheet()?, |row| keep.binary_search(&row).is_ok()))
        }
        "operations.deleteRows" => json!(delete_rows(&worksheet()?, field(&input, "first")?, field(&input, "last")?)),
        "operations.insertRows" => json!(insert_rows(&worksheet()?, field(&input, "at")?, field(&input, "count")?)),
        "operations.parseRowList" => json!(parse_row_list(&text()?)),
        "operations.insertColumns" => json!(insert_columns(&worksheet()?, field(&input, "at")?, field(&input, "count")?)),
        "operations.deleteColumns" => json!(delete_columns(&worksheet()?, field(&input, "first")?, field(&input, "last")?)),
        "operations.stackColumns" => {
            let (sources, options): (Vec<usize>, StackOptions) = (field(&input, "sources")?, field(&input, "options")?);
            json!(stack_columns(&worksheet()?, &sources, &options, regional()?))
        }
        "operations.unstackColumn" => {
            json!(unstack_column(&worksheet()?, field(&input, "values")?, field(&input, "by")?, field(&input, "at")?, regional()?))
        }
        "operations.recodeColumn" => {
            let rules: Vec<RecodeRule> = field(&input, "rules")?;
            json!({ "worksheet": recode_column(&worksheet()?, field(&input, "index")?, &rules, field(&input, "target")?, regional()?) })
        }
        "operations.changeColumnType" => {
            json!(change_column_type(&worksheet()?, field(&input, "index")?, field(&input, "to")?, regional()?))
        }
        "operations.extractDatePart" => {
            json!(extract_date_part(&worksheet()?, field(&input, "index")?, field::<DatePart>(&input, "part")?, field(&input, "target")?))
        }
        "operations.patternedValues" => json!(patterned_values(field::<Pattern>(&input, "pattern")?)),
        "delimited.parse" => {
            let delimiter = ascii(&field::<String>(&input, "delimiter")?)?;
            json!(parse_delimited(&text()?, delimiter, optional::<bool>(&input, "pad")?.unwrap_or(true)))
        }
        "delimited.join" => {
            let delimiter = char::from(ascii(&field::<String>(&input, "delimiter")?)?);
            json!(to_delimited(&field::<Vec<Vec<String>>>(&input, "rows")?, delimiter))
        }
        "files.csvOptionsFor" => json!(csv_options_for(regional()?)),
        "files.worksheetToCsv" => json!(worksheet_to_csv(&worksheet()?, field::<CsvOptions>(&input, "options")?)),
        "files.importRows" => {
            json!(import_rows(&worksheet()?, &rows()?, &field::<ImportOptions>(&input, "options")?))
        }
        "files.suggestHeader" => json!(suggest_header(&rows()?, regional()?)),
        "files.countData" => {
            let (rows, columns) = count_data(&rows()?, field(&input, "header")?);
            json!({ "rows": rows, "columns": columns })
        }
        "files.detectDelimiter" => json!(String::from(char::from(detect_delimiter(&text()?, field(&input, "decimal")?)))),
        "files.detectDecimal" => json!(detect_decimal(&rows()?, field(&input, "fallback")?)),
        "files.detectDateOrder" => json!(detect_date_order(&rows()?, field(&input, "fallback")?)),
        "files.detectRegional" => json!(detect_regional(&rows()?, regional()?)),
        "files.decodeText" => {
            let (text, encoding) = decode_text(&field::<Vec<u8>>(&input, "bytes")?);
            json!({ "text": text, "encoding": encoding })
        }
        "storage.serialize" => json!(serialize(&worksheet()?)),
        "storage.deserialize" => json!(deserialize(input.get("data").unwrap_or(&Json::Null))),
        "storage.readAutosave" => json!(read_autosave(input.get("data").unwrap_or(&Json::Null))),
        "json.roundTrip" => match json::parse(&text()?) {
            Ok(value) => json!({ "text": json::stringify(&value) }),
            Err(_) => json!({ "error": true }),
        },
        "results.check" => json!(js_input(&text()?).is_some_and(|value| is_analysis_result(Some(&value)))),
        "source.read" => {
            js_input(&text()?).and_then(|value| read_source(Some(&value))).map_or(Json::Null, |source| json::to_serde(&source))
        }
        "source.fingerprint" => match data_fingerprint(&worksheet()?, &field::<Vec<String>>(&input, "refs")?) {
            Ok(data) => json!({ "data": data }),
            Err(missing) => json!({ "missing": missing }),
        },
        "source.findColumn" => json!(find_column(&worksheet()?, &field::<String>(&input, "ref")?).map_or(-1, |index| index as i64)),
        "source.columnRef" => json!(column_ref(&worksheet()?, field(&input, "index")?)),
        "entries.read" => {
            let (entries, skipped) = read_entries(js_input(&text()?).as_ref());
            json!({ "entries": json::to_serde(&Js::Array(entries)), "skipped": skipped })
        }
        "entries.save" => match js_input(&text()?) {
            Some(Js::Array(entries)) => json::to_serde(&Js::Array(save_entries(&entries))),
            _ => return Err("text: not a list of entries".to_owned()),
        },
        "entries.readInfo" => json::to_serde(&read_info(js_input(&text()?).as_ref())),
        "report.read" => json::to_serde(&read_report_settings(js_input(&text()?).as_ref())),
        "project.parse" => match parse_project(&text()?) {
            Err(error) => json!({ "error": error.code() }),
            Ok(opened) => json!({
                "worksheet": opened.content.worksheet,
                "info": json::to_serde(&opened.content.info),
                "output": json::to_serde(&opened.content.output),
                "report": json::to_serde(&opened.content.report),
                "savedAt": opened.saved_at,
                "savedBy": opened.saved_by,
                "skipped": opened.skipped,
                "workspaceLost": opened.workspace_loss.lost,
                "skippedTools": opened.workspace_loss.tools,
                "stationLost": opened.station_lost,
            }),
        },
        "project.toJson" => {
            // Read again in its own order, which serde_json's map would sort.
            let raw = js_input(source);
            let part = |name: &str| json::get(raw.as_ref(), name).cloned().unwrap_or(Js::Null);
            let content = ProjectContent {
                worksheet: worksheet()?,
                info: part("info"),
                output: part("output"),
                report: part("report"),
                workspace: crate::workspace::read_workspace(Some(&part("workspace"))),
                plant_floor: crate::plant_floor::checked_station(Some(&part("plantFloor"))).0,
            };
            json!(project_to_json(&content, field(&input, "now")?, &field::<String>(&input, "savedBy")?, &field::<String>(&input, "app")?)?)
        }
        "settings.read" => {
            let id = field::<String>(&input, "id")?;
            if shape_of(&id).is_none() {
                return Err(format!("id: {id} is not a command"));
            }
            let settings = js_input(&text()?).ok_or("text: not JSON")?;
            reading_json(&read_settings(&id, &settings, &worksheet()?))
        }
        "settings.write" => {
            let id = field::<String>(&input, "id")?;
            let settings = js_input(&text()?).ok_or("text: not JSON")?;
            let (written, columns) = write_settings(&id, &settings, &worksheet()?).ok_or_else(|| format!("id: {id} is not a command"))?;
            json!({ "json": json::to_serde(&written), "columns": columns })
        }
        "settings.doc" => {
            let id = field::<String>(&input, "id")?;
            let shape = shape_of(&id).ok_or_else(|| format!("id: {id} is not a command"))?;
            let fields: Vec<Json> = shape.fields().iter().map(|(key, field)| json!([key, field.doc(true)])).collect();
            json!({ "doc": shape.doc(false), "inline": shape.doc(true), "fields": fields })
        }
        "recipe.parse" => match parse_recipe(&text()?) {
            Ok(recipe) => json!({ "recipe": recipe_json(&recipe) }),
            Err(error) => json!({ "error": recipe_error_json(&error) }),
        },
        "recipe.checkStep" => step_check_json(&check_step(&js_input(&text()?).ok_or("text: not JSON")?, &worksheet()?)),
        "recipe.defaults" => {
            let defaults = recipe_defaults(&field::<String>(&input, "id")?);
            json::to_serde(&Js::Object(defaults.into_iter().map(|(key, value)| (key.to_owned(), value)).collect()))
        }
        "recipe.data" => recipe_data_json(&read_recipe_data(&js_input(&text()?).ok_or("text: not JSON")?)),
        "recipe.prepare" => {
            let recipe = js_input(&text()?).as_ref().and_then(recipe_from_js).ok_or("text: not a recipe")?;
            prepared_json(&recipe, &prepare_recipe(&recipe, &worksheet()?))
        }
        "recipe.fromEntries" => match js_input(&text()?) {
            Some(Js::Array(entries)) => recipe_json(&recipe_from_entries(&field::<String>(&input, "name")?, &entries)),
            _ => return Err("text: not a list of entries".to_owned()),
        },
        "recipe.text" => {
            let recipe = js_input(&text()?).as_ref().and_then(recipe_from_js).ok_or("text: not a recipe")?;
            json!(recipe_text(&recipe))
        }
        "recipe.jsonInline" => json!(json_inline(&js_input(&text()?).ok_or("text: not JSON")?)),
        "menu.leaves" => json!(MENU_LEAVES.iter().map(|(id, phase)| json!([id, phase])).collect::<Vec<_>>()),
        _ => return Err(format!("Unknown command: {command}")),
    };
    Ok(output.to_string())
}
