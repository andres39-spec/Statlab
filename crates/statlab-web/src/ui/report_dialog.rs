//! File › Report, a translation of v1's `src/report/ReportDialog.tsx` and `raster.ts`: tick what
//! goes in the report, see it as it will print, and download it as PDF, HTML, Markdown or a ZIP of
//! everything, or download one graph, table or script on its own.

use std::rc::Rc;
use std::sync::Arc;

use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use statlab_data::files::xlsx::worksheet_to_xlsx;
use statlab_data::json::{self, Js};
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;
use statlab_report::charts::shapes::{ColorRole, Drawing, PRINT_PALETTE, drawing_to_svg};
use statlab_report::i18n::{Lang, Localized, strings as ui};
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ResultView, result_view};
use statlab_report::writers::bundle::{BundleOptions, csv_bytes, report_bundle, svg_bytes};
use statlab_report::writers::document::{
    AnalysisEntry, LearnLink, OutputEntry, ProjectInfo, ReportInput, ReportItem, ReportSettings, build_report, file_slug, is_included,
    part_name, report_analyses, report_items, toggle,
};
use statlab_report::writers::html::{Paper, report_html};
use statlab_report::writers::markdown::{MarkdownImages, report_markdown};
use statlab_report::writers::notebook::{NotebookResult, notebook};
use statlab_report::writers::pdf::report_pdf;
use statlab_report::writers::zip::{ZipFile, zip};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::app::{App, fields, text};
use super::dialog::{Content, show};
use super::file_access::{download, download_name};

const PAPERS: [&str; 3] = ["auto", "letter", "a4"];

/// Regions that use US Letter paper; the rest of the world uses A4.
const LETTER_REGIONS: [&str; 16] = ["US", "CA", "MX", "PH", "CL", "CO", "VE", "CR", "GT", "PR", "PA", "SV", "DO", "NI", "HN", "BO"];

/// `resolvePaper`: the page size for a setting; auto follows the first browser language that names
/// a region.
fn resolve_paper(paper: &str, languages: &[String]) -> Paper {
    match paper {
        "letter" => return Paper::Letter,
        "a4" => return Paper::A4,
        _ => {}
    }
    for language in languages {
        if let Some(region) = language.split(['-', '_']).nth(1)
            && region.len() == 2
            && region.bytes().all(|b| b.is_ascii_alphabetic())
        {
            return if LETTER_REGIONS.contains(&region.to_ascii_uppercase().as_str()) { Paper::Letter } else { Paper::A4 };
        }
    }
    if languages.first().is_some_and(|language| language.to_lowercase().starts_with("en")) { Paper::Letter } else { Paper::A4 }
}

fn browser_languages() -> Vec<String> {
    let navigator = window().navigator();
    let languages: Vec<String> = navigator.languages().iter().filter_map(|language| language.as_string()).collect();
    if languages.is_empty() { navigator.language().into_iter().collect() } else { languages }
}

/// What the report is made from, besides the time it is dated.
#[derive(Clone, PartialEq)]
struct Parts {
    info: ProjectInfo,
    entries: Vec<OutputEntry>,
    worksheet: Worksheet,
    author: String,
    file_name: Option<String>,
    regional: Regional,
    lang: Lang,
    /// The project workspace (P4), `null` for none: with one, the report is the storyboard.
    workspace: Arc<Js>,
}

fn view_of(entry: &AnalysisEntry, regional: Regional, lang: Lang) -> ResultView {
    match entry.status.get("result").map(AnalysisResult::from_value) {
        Some(Ok(result)) => result_view(&result, regional, lang),
        _ => ResultView::default(),
    }
}

fn settings_of(report: &Js) -> ReportSettings {
    serde_json::from_value(json::to_serde(report)).unwrap_or(ReportSettings { toggled: Vec::new(), paper: "auto".to_owned() })
}

fn settings_js(settings: &ReportSettings) -> Js {
    fields(vec![("toggled", Js::Array(settings.toggled.iter().map(text).collect())), ("paper", text(&settings.paper))])
}

/// A graph as a PNG picture, for slides and documents that take images: the SVG drawn on a canvas
/// at twice its size on a white background. `size` is the drawing's, or else the picture's own.
async fn png(svg: String, size: Option<(f64, f64)>) -> Option<Vec<u8>> {
    let blob = super::file_access::blob(svg.as_bytes(), "image/svg+xml")?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
    let drawn = async {
        let image = web_sys::HtmlImageElement::new().ok()?;
        image.set_src(&url);
        // Called through Reflect so a browser without `decode` (or one that throws) gives no picture, as in v1.
        let decode: js_sys::Function = js_sys::Reflect::get(&image, &"decode".into()).ok()?.dyn_into().ok()?;
        let decoded: js_sys::Promise = decode.call0(&image).ok()?.dyn_into().ok()?;
        JsFuture::from(decoded).await.ok()?;
        let (width, height) = size.unwrap_or((image.natural_width() as f64, image.natural_height() as f64));
        let canvas: web_sys::HtmlCanvasElement = document().create_element("canvas").ok()?.unchecked_into();
        canvas.set_width((width * 2.0).round() as u32);
        canvas.set_height((height * 2.0).round() as u32);
        let context: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.unchecked_into();
        context.set_fill_style_str(PRINT_PALETTE.color(ColorRole::Paper));
        context.fill_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
        context.draw_image_with_html_image_element_and_dw_and_dh(&image, 0.0, 0.0, canvas.width() as f64, canvas.height() as f64).ok()?;
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            let done = Closure::once_into_js(move |blob: JsValue| _ = resolve.call1(&JsValue::NULL, &blob));
            _ = canvas.to_blob_with_type(done.unchecked_ref(), "image/png");
        });
        let blob: web_sys::Blob = JsFuture::from(promise).await.ok()?.dyn_into().ok()?;
        let buffer = JsFuture::from(blob.array_buffer()).await.ok()?;
        Some(js_sys::Uint8Array::new(&buffer).to_vec())
    };
    let bytes = drawn.await;
    _ = web_sys::Url::revoke_object_url(&url);
    bytes
}

fn drawing_png(drawing: &Drawing) -> impl Future<Output = Option<Vec<u8>>> + 'static {
    png(drawing_to_svg(drawing, &PRINT_PALETTE), Some((drawing.width, drawing.height)))
}

/// A file one item can be downloaded as on its own: its format, what it holds, and how to make it.
struct FileChoice {
    format: String,
    what: String,
    name: String,
    mime: &'static str,
    make: Make,
}

/// Makes a file's bytes, or says why it could not.
type MakeBytes = Rc<dyn Fn() -> Result<Vec<u8>, String>>;

/// How a download is made: at once, or a PNG drawn by the browser.
enum Make {
    Bytes(MakeBytes),
    Png(Drawing),
}

pub(crate) fn open(app: App) {
    let owner = app.new_owner();
    let now = js_sys::Date::now();
    let offset = -js_sys::Date::new(&now.into()).get_timezone_offset();
    let languages = browser_languages();
    let (parts, settings, status, busy) = owner.with(|| {
        let parts = Memo::new(move |_| {
            let output = app.output.get();
            let entries = output.entries.iter().filter_map(|entry| serde_json::from_value(json::to_serde(entry)).ok()).collect();
            let info = serde_json::from_value(json::to_serde(&output.info))
                .unwrap_or(ProjectInfo { title: String::new(), description: String::new() });
            Arc::new(Parts {
                info,
                entries,
                worksheet: (*app.sheet.get()).clone(),
                author: app.author.get(),
                file_name: app.project.with(|project| project.as_ref().map(|project| project.name.clone())),
                regional: app.regional.get(),
                lang: app.lang.get(),
                workspace: Arc::clone(&output.workspace),
            })
        });
        let settings = Memo::new(move |_| app.output.with(|output| settings_of(&output.report)));
        (parts, settings, RwSignal::new(String::new()), RwSignal::new(false))
    });
    // The report's input, with the Learn links and views the app gives.
    let with_input = move |parts: &Parts, then: &mut dyn FnMut(&ReportInput)| {
        let learn = move |tool: &str, lang: Lang| app.learn_link(tool, lang).map(|(path, title)| LearnLink { path, title });
        let (regional, lang) = (parts.regional, parts.lang);
        let view = move |entry: &AnalysisEntry| view_of(entry, regional, lang);
        then(&ReportInput {
            info: parts.info.clone(),
            entries: &parts.entries,
            worksheet: parts.worksheet.clone(),
            author: parts.author.clone(),
            file_name: parts.file_name.clone(),
            regional,
            lang,
            now,
            time_zone_offset: offset,
            learn_link: Some(&learn),
            view_of: &view,
            workspace: Some(&*parts.workspace).filter(|workspace| matches!(workspace, Js::Object(_))),
        });
    };
    // A project that chooses no paper takes the one of the preferences.
    let preferred = app.preferences.with_untracked(|preferences| preferences.paper);
    let paper_of = move |paper: &str, languages: &[String]| resolve_paper(if paper == "auto" { preferred } else { paper }, languages);
    let (items, doc, paper, html) = owner.with(|| {
        let items = Memo::new(move |_| {
            let mut items = Vec::new();
            parts.with(|parts| with_input(parts, &mut |input| items = report_items(input)));
            items
        });
        let doc = Memo::new(move |_| {
            let mut doc = None;
            let settings = settings.get();
            parts.with(|parts| with_input(parts, &mut |input| doc = Some(Arc::new(build_report(input, &settings)))));
            doc.expect("the report is built")
        });
        let languages = languages.clone();
        let paper = Memo::new(move |_| settings.with(|settings| paper_of(&settings.paper, &languages)));
        let html = Memo::new(move |_| {
            let nothing = app.t(ui::reportNothing)();
            doc.with(|doc| report_html(doc, paper.get(), Some(nothing)))
        });
        (items, doc, paper, html)
    });
    let auto_paper = paper_of("auto", &languages);
    let empty = owner.with(|| Signal::derive(move || doc.with(|doc| doc.blocks.len() <= 1)));
    let base = move || doc.with(|doc| file_slug(&doc.title));
    let change = move |next: ReportSettings| app.set_report(settings_js(&next));

    let save = move |name: String, mime: &'static str, make: Make| {
        busy.set(true);
        status.set(app.say(&ui::reportBusy, &[("name", &name)]));
        spawn_local(async move {
            let made = match make {
                Make::Bytes(make) => make(),
                Make::Png(drawing) => drawing_png(&drawing).await.ok_or_else(|| "No PNG".to_owned()),
            };
            match made {
                Ok(bytes) => {
                    download(&bytes, mime, &download_name(&name));
                    _ = status.try_set(app.say(&ui::reportDone, &[("name", &name)]));
                }
                Err(message) => _ = status.try_set(app.say(&ui::reportFailed, &[("name", &name), ("message", &message)])),
            }
            _ = busy.try_set(false);
        });
    };

    let whole_zip = move || {
        let name = format!("{}.zip", base());
        busy.set(true);
        status.set(app.say(&ui::reportBusy, &[("name", &name)]));
        let (project_name, project) = match super::project::project_file(app) {
            Ok(file) => file,
            Err(message) => {
                busy.set(false);
                status.set(app.say(&ui::reportFailed, &[("name", &name), ("message", &message)]));
                return;
            }
        };
        let (parts, settings, paper) = (parts.get_untracked(), settings.get_untracked(), paper.get_untracked());
        spawn_local(async move {
            let mut files = Err(String::new());
            with_input(&parts, &mut |input| {
                files = report_bundle(
                    input,
                    &settings,
                    BundleOptions { paper, project: Some(ZipFile { name: project_name.clone(), data: project.clone() }) },
                );
            });
            let made = match files {
                Ok(files) => {
                    // v1 adds a PNG copy after each graph where the browser can draw one.
                    let mut out = Vec::with_capacity(files.len());
                    for file in files {
                        let svg = file.name.strip_prefix("graphs/").and_then(|rest| rest.strip_suffix(".svg")).map(str::to_owned);
                        let picture = match &svg {
                            Some(_) => png(String::from_utf8_lossy(&file.data).into_owned(), None).await,
                            None => None,
                        };
                        out.push(file);
                        if let (Some(stem), Some(data)) = (svg, picture) {
                            out.push(ZipFile { name: format!("graphs/{stem}.png"), data });
                        }
                    }
                    Ok(zip(&out, now, offset))
                }
                Err(message) => Err(message),
            };
            match made {
                Ok(bytes) => {
                    download(&bytes, "application/zip", &download_name(&name));
                    _ = status.try_set(app.say(&ui::reportDone, &[("name", &name)]));
                }
                Err(message) => _ = status.try_set(app.say(&ui::reportFailed, &[("name", &name), ("message", &message)])),
            }
            _ = busy.try_set(false);
        });
    };

    // The files one item can be downloaded as on its own.
    let files_for = move |item: &ReportItem| -> Vec<FileChoice> {
        let parts = parts.get_untracked();
        let base = base();
        let (regional, lang) = (parts.regional, parts.lang);
        let say = |words: &Localized, vars: &[(&str, &str)]| app.say(words, vars);
        if item.key == "data" {
            let what = say(&ui::reportTheData, &[]);
            let (sheet, xlsx) = (parts.worksheet.clone(), parts.worksheet.clone());
            return vec![
                FileChoice {
                    format: "CSV".into(),
                    what: what.clone(),
                    name: format!("{base}-data.csv"),
                    mime: "text/csv;charset=utf-8",
                    make: Make::Bytes(Rc::new(move || Ok(csv_bytes(&sheet, regional)))),
                },
                FileChoice {
                    format: "Excel".into(),
                    what,
                    name: format!("{base}-data.xlsx"),
                    mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    make: Make::Bytes(Rc::new(move || Ok(worksheet_to_xlsx(&xlsx)))),
                },
            ];
        }
        let Some((id, part)) = item.key.split_once('#') else { return Vec::new() };
        let analyses = report_analyses(&parts.entries);
        let Some(analysis) = analyses.iter().find(|analysis| analysis.entry.id == id) else { return Vec::new() };
        let title = analysis.entry.title.get(lang).to_owned();
        let view = view_of(analysis.entry, regional, lang);
        // "CSV", or "CSV 2" for a result's second table.
        let format = |name: &str, i: usize, count: usize| if count > 1 { format!("{name} {}", i + 1) } else { name.to_owned() };
        match part {
            "table" => {
                let count = view.tables.len();
                view.tables
                    .into_iter()
                    .enumerate()
                    .flat_map(|(i, table)| {
                        let what = match &table.caption {
                            Some(caption) => say(&ui::reportTableNamed, &[("table", caption), ("title", &title)]),
                            None => say(&ui::reportTableOf, &[("title", &title)]),
                        };
                        let file = part_name(&analysis.name, i, count);
                        let (sheet, xlsx) = (table.table.sheet.clone(), table.table.sheet);
                        [
                            FileChoice {
                                format: format("CSV", i, count),
                                what: what.clone(),
                                name: format!("{file}.csv"),
                                mime: "text/csv;charset=utf-8",
                                make: Make::Bytes(Rc::new(move || Ok(csv_bytes(&sheet, regional)))),
                            },
                            FileChoice {
                                format: format("Excel", i, count),
                                what,
                                name: format!("{file}.xlsx"),
                                mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                                make: Make::Bytes(Rc::new(move || Ok(worksheet_to_xlsx(&xlsx)))),
                            },
                        ]
                    })
                    .collect()
            }
            "graph" => {
                let count = view.graphs.len();
                view.graphs
                    .into_iter()
                    .enumerate()
                    .flat_map(|(i, graph)| {
                        let what = say(&ui::reportGraphOf, &[("graph", &graph.title), ("title", &title)]);
                        let file = part_name(&analysis.name, i, count);
                        let drawing = graph.drawing;
                        let svg = drawing.clone();
                        [
                            FileChoice {
                                format: format("SVG", i, count),
                                what: what.clone(),
                                name: format!("{file}.svg"),
                                mime: "image/svg+xml",
                                make: Make::Bytes(Rc::new(move || Ok(svg_bytes(&svg)))),
                            },
                            FileChoice {
                                format: format("PNG", i, count),
                                what,
                                name: format!("{file}.png"),
                                mime: "image/png",
                                make: Make::Png(drawing),
                            },
                        ]
                    })
                    .collect()
            }
            "code" => {
                let what = say(&ui::reportCodeOf, &[("title", &title)]);
                let entry = analysis.entry.clone();
                let code = entry.code.clone();
                let result = NotebookResult {
                    title: title.clone(),
                    author: entry.author.clone(),
                    when: entry.updated_at.clone().unwrap_or_else(|| entry.created_at.clone()),
                    code: entry.code,
                };
                vec![
                    FileChoice {
                        format: ".py".into(),
                        what: what.clone(),
                        name: format!("{}.py", analysis.name),
                        mime: "text/x-python;charset=utf-8",
                        make: Make::Bytes(Rc::new(move || Ok(code.clone().into_bytes()))),
                    },
                    FileChoice {
                        format: ".ipynb".into(),
                        what,
                        name: format!("{}.ipynb", analysis.name),
                        mime: "application/x-ipynb+json",
                        make: Make::Bytes(Rc::new(move || Ok(notebook(std::slice::from_ref(&result), lang, None, offset).into_bytes()))),
                    },
                ]
            }
            _ => Vec::new(),
        }
    };

    let row = move |item: ReportItem, disabled: Signal<bool>| {
        let files = files_for(&item);
        let key = item.key.clone();
        let default_on = item.default_on;
        let checked = move || settings.with(|settings| is_included(&key, default_on, settings));
        let key = item.key.clone();
        let files = (!files.is_empty()).then(|| {
            let buttons = files
                .into_iter()
                .map(|file| {
                    let label = app.say(&ui::reportDownloadItem, &[("what", &file.what), ("format", &file.format)]);
                    let FileChoice { format, name, mime, make, .. } = file;
                    let make = Rc::new(make);
                    view! {
                        <button
                            type="button"
                            class="report__file"
                            aria-label=label.clone()
                            title=label
                            disabled=move || busy.get()
                            on:click=move |_| {
                                let make = match &*make {
                                    Make::Bytes(bytes) => Make::Bytes(Rc::clone(bytes)),
                                    Make::Png(drawing) => Make::Png(drawing.clone()),
                                };
                                save(name.clone(), mime, make);
                            }
                        >
                            {format}
                        </button>
                    }
                })
                .collect_view();
            view! { <span class="report__files" role="group" aria-label=move || app.t(ui::reportItemFiles)()>{buttons}</span> }
        });
        view! {
            <div class="report__item">
                <label class="report__check">
                    <input
                        type="checkbox"
                        prop:checked=checked
                        disabled=move || disabled.get()
                        on:change=move |_| change(toggle(&settings.get_untracked(), &key, &items.get_untracked()))
                    />
                    <span>{item.label}</span>
                </label>
                {files}
            </div>
        }
        .into_any()
    };

    let frame = owner.with(NodeRef::<html::Iframe>::new);
    let body = Box::new(move || {
        let list = move || {
            items
                .get()
                .into_iter()
                .map(|item| {
                    let parent_key = item.key.clone();
                    let parent_default = item.default_on;
                    let off = Signal::derive(move || !settings.with(|settings| is_included(&parent_key, parent_default, settings)));
                    let children = item.children.clone().map(|children| {
                        let rows = children.into_iter().map(|child| view! { <li>{row(child, off)}</li> }).collect_view();
                        view! { <ul class="report__children">{rows}</ul> }
                    });
                    view! { <li>{row(item, Signal::stored(false))}{children}</li> }
                })
                .collect_view()
        };
        let paper_name = move |choice: &str| match choice {
            "auto" => {
                let size = app.t(if auto_paper == Paper::Letter { ui::reportPaperLetter } else { ui::reportPaperA4 })();
                app.say(&ui::reportPaperAuto, &[("size", size)])
            }
            "letter" => app.t(ui::reportPaperLetter)().to_owned(),
            _ => app.t(ui::reportPaperA4)().to_owned(),
        };
        let papers = PAPERS
            .iter()
            .map(|&choice| {
                view! {
                    <option value=choice prop:selected=move || settings.with(|settings| settings.paper == choice)>
                        {move || { app.lang.track(); paper_name(choice) }}
                    </option>
                }
            })
            .collect_view();
        view! {
            <div class="report">
                <section class="report__choices" aria-label=move || app.t(ui::reportContents)()>
                    <h3 class="report__heading">{app.t(ui::reportContents)}</h3>
                    <ul class="report__items">{list}</ul>
                    <button
                        type="button"
                        class="button report__reset"
                        disabled=move || settings.with(|settings| settings.toggled.is_empty())
                        on:click=move |_| change(ReportSettings { toggled: Vec::new(), paper: settings.get_untracked().paper })
                    >
                        {app.t(ui::reportReset)}
                    </button>
                    <label class="report__paper">
                        <span>{app.t(ui::reportPaper)}</span>
                        <select on:change=move |event| {
                            let chosen = event_target_value(&event);
                            if PAPERS.contains(&chosen.as_str()) {
                                change(ReportSettings { toggled: settings.get_untracked().toggled, paper: chosen });
                            }
                        }>{papers}</select>
                    </label>
                    <p class="report__note">{app.t(ui::reportSettingsSaved)}</p>
                    <p class="report__note">{app.t(ui::reportPdfNote)}</p>
                </section>
                <section class="report__preview" aria-label=move || app.t(ui::reportPreview)()>
                    // No scripts run in the preview; same-origin lets Print reach it, modals let it print.
                    <iframe
                        node_ref=frame
                        class="report__frame"
                        title=move || app.t(ui::reportPreview)()
                        sandbox="allow-same-origin allow-modals allow-popups allow-popups-to-escape-sandbox"
                        srcdoc=move || html.get()
                    ></iframe>
                </section>
            </div>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;

    let footer = Box::new(move || {
        let whole: [(Localized, &'static str, Option<Localized>); 3] =
            [(ui::reportPdf, "pdf", None), (ui::reportHtml, "html", None), (ui::reportMarkdown, "md", None)];
        let buttons = whole
            .into_iter()
            .map(|(label, extension, _)| {
                let class = if extension == "pdf" { "button button--primary" } else { "button" };
                view! {
                    <button
                        type="button"
                        class=class
                        disabled=move || empty.get() || busy.get()
                        on:click=move |_| {
                            let name = format!("{}.{extension}", base());
                            let (doc, paper) = (doc.get_untracked(), paper.get_untracked());
                            let (mime, make): (&'static str, MakeBytes) = match extension {
                                "pdf" => ("application/pdf", Rc::new(move || report_pdf(&doc, paper, now))),
                                "html" => ("text/html;charset=utf-8", Rc::new(move || Ok(report_html(&doc, paper, None).into_bytes()))),
                                _ => ("text/markdown;charset=utf-8", Rc::new(move || Ok(report_markdown(&doc, MarkdownImages::Inline).into_bytes()))),
                            };
                            save(name, mime, Make::Bytes(make));
                        }
                    >
                        {app.t(label)}
                    </button>
                }
            })
            .collect_view();
        view! {
            <p class="dialog__summary report__status" role="status">{move || status.get()}</p>
            <span class="report__downloads" role="group" aria-label=move || app.t(ui::reportDownload)()>
                <button
                    type="button"
                    class="button"
                    disabled=move || empty.get()
                    on:click=move |_| {
                        if let Some(window) = frame.get_untracked().and_then(|frame| frame.content_window()) {
                            _ = window.print();
                        }
                    }
                >
                    {app.t(ui::reportPrint)}
                </button>
                {buttons}
                <button
                    type="button"
                    class="button"
                    disabled=move || empty.get() || busy.get()
                    title=move || app.t(ui::reportZipTitle)()
                    on:click=move |_| whole_zip()
                >
                    {app.t(ui::reportZip)}
                </button>
            </span>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;

    show(
        app,
        "report",
        owner,
        Content {
            title: Box::new(move || app.t(ui::reportTitle)().to_owned()),
            class: "dialog--report",
            focus_field: false,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || app.close("report")),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_the_paper() {
        let languages = |list: &[&str]| list.iter().map(|language| (*language).to_owned()).collect::<Vec<_>>();
        assert_eq!(resolve_paper("auto", &languages(&["es-MX"])), Paper::Letter);
        assert_eq!(resolve_paper("auto", &languages(&["es", "es-ES"])), Paper::A4);
        assert_eq!(resolve_paper("auto", &languages(&["en"])), Paper::Letter);
        assert_eq!(resolve_paper("auto", &languages(&["fr"])), Paper::A4);
        assert_eq!(resolve_paper("a4", &languages(&["en-US"])), Paper::A4);
    }
}
