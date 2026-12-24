//! A data file given to the command line (v1's `src/node/cliData.ts`), read into a worksheet the
//! way File › Import data and File › Open project read it in the app: the delimiter, decimal mark,
//! date order and column names of a text file detected, an Excel sheet's cells as they are, a
//! project's worksheet and results.

use statlab_data::delimited::parse_delimited;
use statlab_data::files::detect::{decimal_unsettled, decode_text, delimiter_decimal, detect_delimiter, detect_text_regional};
use statlab_data::files::import_data::{ImportMode, ImportOptions, import_rows, suggest_header};
use statlab_data::files::project::{OpenedProject, ProjectError, parse_project};
use statlab_data::files::xlsx::{XLSX_FORMATS, read_workbook};
use statlab_data::regional::{Decimal, Regional};
use statlab_data::worksheet::{Worksheet, empty_worksheet};

pub struct DataFile {
    pub worksheet: Worksheet,
    /// The project, when the file is one: its details, results and report settings.
    pub project: Option<OpenedProject>,
    /// The decimal separator a text file was read with when nothing in it settled which, for a
    /// note: a wrong guess reads 1,234 a thousand times off.
    pub decimal_guess: Option<Decimal>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataError {
    DataKind,
    SheetOption,
    NoSheet { sheet: String, sheets: Vec<String> },
    Project(ProjectError),
    Unreadable(String),
}

pub struct DataOptions<'a> {
    /// The user's formats: the starting point for detecting a text file's.
    pub regional: Regional,
    /// The Excel sheet to read; the first when not given.
    pub sheet: Option<&'a str>,
    /// Whether the first row holds column names; detected when not given.
    pub header: Option<bool>,
}

const TEXT: [&str; 3] = [".csv", ".tsv", ".txt"];

/// `/\.[^./\\]+$/`, lowercased: a file name's extension, or nothing.
pub fn extension(name: &str) -> String {
    let at = name.rfind(['.', '/', '\\']);
    match at {
        Some(at) if name[at..].starts_with('.') && at + 1 < name.len() => name[at..].to_lowercase(),
        _ => String::new(),
    }
}

fn rows_to_worksheet(rows: &[Vec<String>], formats: Regional, header: Option<bool>, text_columns: Vec<usize>) -> Worksheet {
    let header = header.unwrap_or_else(|| suggest_header(rows, formats));
    let options =
        ImportOptions { header, decimal: formats.decimal, date_order: formats.date_order, mode: ImportMode::Replace, text_columns };
    import_rows(&empty_worksheet(), rows, &options).worksheet
}

/// `readDataFile`: the file's worksheet, and its project when it is one, or why it can't be read.
pub fn read_data_file(name: &str, bytes: &[u8], options: &DataOptions) -> Result<DataFile, DataError> {
    let kind = extension(name);
    if kind == ".xlsx" {
        let sheets = read_workbook(bytes).map_err(DataError::Unreadable)?;
        let sheet = match options.sheet {
            None => sheets.first(),
            Some(wanted) => sheets.iter().find(|each| each.name == wanted),
        };
        let Some(sheet) = sheet else {
            return Err(DataError::NoSheet {
                sheet: options.sheet.unwrap_or_default().to_owned(),
                sheets: sheets.iter().map(|each| each.name.clone()).collect(),
            });
        };
        let worksheet = rows_to_worksheet(&sheet.rows, XLSX_FORMATS, options.header, sheet.text_columns.clone());
        return Ok(DataFile { worksheet, project: None, decimal_guess: None });
    }
    if options.sheet.is_some() && (kind == ".statlab" || TEXT.contains(&kind.as_str())) {
        return Err(DataError::SheetOption);
    }
    if kind == ".statlab" {
        let opened = parse_project(&decode_text(bytes).0).map_err(DataError::Project)?;
        return Ok(DataFile { worksheet: opened.content.worksheet.clone(), project: Some(opened), decimal_guess: None });
    }
    if !TEXT.contains(&kind.as_str()) {
        return Err(DataError::DataKind);
    }
    let (text, _) = decode_text(bytes);
    let delimiter = detect_delimiter(&text, options.regional.decimal);
    let rows = parse_delimited(&text, delimiter, true);
    let regional = detect_text_regional(&rows, options.regional, delimiter);
    let decimal_guess = (delimiter_decimal(&rows, delimiter).is_none() && decimal_unsettled(&rows)).then_some(regional.decimal);
    let worksheet = rows_to_worksheet(&rows, regional, options.header, Vec::new());
    Ok(DataFile { worksheet, project: None, decimal_guess })
}
