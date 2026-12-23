//! The files a report can be downloaded as (v1's `src/report/bundle.ts`): the whole report (PDF,
//! HTML, Markdown) and its parts (each graph, table and script, and the data), alone or together in
//! one ZIP. v1 adds a PNG copy of each graph where the browser can draw one (`raster.ts`, a canvas);
//! that stays in the browser, so these bundles have none, as the command line's never had. A
//! storyboard's bundle (P4) also holds each tool's drawing and tables.

use statlab_data::files::csv::{csv_options_for, worksheet_to_csv};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{Worksheet, used_column_count};

use super::document::{ReportInput, ReportSettings, build_report, is_included, part_name, report_analyses, report_items};
use super::html::{Paper, report_html};
use super::markdown::{MarkdownImages, graph_path, report_markdown};
use super::notebook::{NotebookResult, notebook};
use super::pdf::report_pdf;
use super::zip::{ZipFile, zip};
use crate::charts::shapes::{Drawing, PRINT_PALETTE, drawing_to_svg};

const UTF8_BOM: [u8; 3] = [0xef, 0xbb, 0xbf];

/// A worksheet as CSV bytes with the region's separators, marked UTF-8 so Excel reads accents right.
pub fn csv_bytes(worksheet: &Worksheet, regional: Regional) -> Vec<u8> {
    let mut bytes = UTF8_BOM.to_vec();
    bytes.extend_from_slice(worksheet_to_csv(worksheet, csv_options_for(regional)).as_bytes());
    bytes
}

pub fn svg_bytes(drawing: &Drawing) -> Vec<u8> {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}\n", drawing_to_svg(drawing, &PRINT_PALETTE)).into_bytes()
}

pub struct BundleOptions {
    pub paper: Paper,
    /// The project file, so whoever gets the ZIP can open the work itself.
    pub project: Option<ZipFile>,
}

/// The report and every part of it, as files for a ZIP.
pub fn report_bundle(input: &ReportInput, settings: &ReportSettings, options: BundleOptions) -> Result<Vec<ZipFile>, String> {
    let doc = build_report(input, settings);
    let mut files = vec![
        ZipFile { name: "report.pdf".into(), data: report_pdf(&doc, options.paper, input.now)? },
        ZipFile { name: "report.html".into(), data: report_html(&doc, options.paper, None).into_bytes() },
        ZipFile { name: "report.md".into(), data: report_markdown(&doc, MarkdownImages::Files).into_bytes() },
    ];
    let items = report_items(input);
    let included: Vec<&str> =
        items.iter().filter(|item| is_included(&item.key, item.default_on, settings)).map(|item| item.key.as_str()).collect();
    let mut scripts = Vec::new();
    for analysis in report_analyses(input.entries) {
        let (entry, name) = (analysis.entry, &analysis.name);
        if !included.contains(&entry.id.as_str()) {
            continue;
        }
        let view = (input.view_of)(entry);
        for (i, graph) in view.graphs.iter().enumerate() {
            let file = part_name(name, i, view.graphs.len());
            files.push(ZipFile { name: graph_path(&file), data: svg_bytes(&graph.drawing) });
        }
        for (i, table) in view.tables.iter().enumerate() {
            files.push(ZipFile {
                name: format!("tables/{}.csv", part_name(name, i, view.tables.len())),
                data: csv_bytes(&table.table.sheet, input.regional),
            });
        }
        files.push(ZipFile { name: format!("code/{name}.py"), data: entry.code.clone().into_bytes() });
        scripts.push(NotebookResult {
            title: entry.title.get(input.lang).to_owned(),
            author: entry.author.clone(),
            when: entry.updated_at.clone().unwrap_or_else(|| entry.created_at.clone()),
            code: entry.code.clone(),
        });
    }
    // The storyboard's tools: each drawing and table beside the analyses'.
    for tool in crate::workspace::storyboard::tool_files(input, settings) {
        if let Some(drawing) = &tool.drawing {
            files.push(ZipFile { name: graph_path(&tool.name), data: svg_bytes(drawing) });
        }
        for (i, table) in tool.tables.iter().enumerate() {
            files.push(ZipFile {
                name: format!("tables/{}.csv", part_name(&tool.name, i, tool.tables.len())),
                data: csv_bytes(&table.sheet, input.regional),
            });
        }
    }
    // Every script in one notebook, to run the whole report's calculations in Jupyter.
    if !scripts.is_empty() {
        files.push(ZipFile {
            name: "code/notebook.ipynb".into(),
            data: notebook(&scripts, input.lang, Some(&doc.title), input.time_zone_offset).into_bytes(),
        });
    }
    if used_column_count(&input.worksheet) > 0 {
        files.push(ZipFile { name: "data/data.csv".into(), data: csv_bytes(&input.worksheet, input.regional) });
    }
    if let Some(project) = options.project {
        files.push(project);
    }
    Ok(files)
}

/// The bundle as one ZIP file.
pub fn report_zip(input: &ReportInput, settings: &ReportSettings, options: BundleOptions) -> Result<Vec<u8>, String> {
    Ok(zip(&report_bundle(input, settings, options)?, input.now, input.time_zone_offset))
}
