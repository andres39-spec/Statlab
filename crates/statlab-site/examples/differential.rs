//! For the differential tests beside v1's TypeScript (src/site/site.differential.test.ts): reads a
//! JSON request on standard input and writes what the Rust site gives for it as JSON.
//!
//! {"content": "content/learn", "css": …, "today": …, "demoScript": …,
//!  "demos": [{"spec": "<JSON text>", "lang": "en", "id": "d", "values": {…} | null}]}
//! gives {"files": [[name, source]…], "problems": […], "toolLinks": […], "formulaLinks": […],
//! "demos": [{"html": …} | {"view": {svg, summary, stats}} | {"error": …}],
//! "charts": [{"svg": …, "title": …} | {"error": …}]} for "charts": [{"spec", "lang", "id"}].

use std::io::Read;

use statlab_data::json::{self, Js};
use statlab_site::Lang;
use statlab_site::charts::render_chart;
use statlab_site::demos::{Values, parse_demo, render_demo};
use statlab_site::site::{build_site, read_formula_links, read_sources, read_tool_links};

fn s(text: impl Into<String>) -> Js {
    Js::String(text.into())
}

fn obj(entries: Vec<(&str, Js)>) -> Js {
    Js::Object(entries.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn text<'a>(request: &'a Js, key: &str) -> Option<&'a str> {
    match request.get(key) {
        Some(Js::String(text)) => Some(text),
        _ => None,
    }
}

fn lang_of(code: Option<&str>) -> Lang {
    if code == Some("es") { Lang::Es } else { Lang::En }
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("a request");
    let request = json::parse(&input).expect("a JSON request");
    let mut out = Vec::new();
    if let Some(content) = text(&request, "content") {
        let sources = read_sources(std::path::Path::new(content)).expect("the articles");
        let site =
            build_site(&sources, text(&request, "css").unwrap_or(""), text(&request, "today").unwrap_or(""), text(&request, "demoScript"));
        let files = site.files.into_iter().map(|f| Js::Array(vec![s(f.file_name), s(f.source)])).collect();
        out.push(("files", Js::Array(files)));
        out.push(("problems", Js::Array(site.problems.into_iter().map(s).collect())));
        let links = read_tool_links(&sources)
            .into_iter()
            .map(|(tool, by_lang)| {
                let langs = by_lang
                    .into_iter()
                    .map(|(lang, link)| {
                        obj(vec![
                            ("lang", s(lang.code())),
                            ("path", s(link.path)),
                            ("title", s(link.title)),
                            ("description", s(link.description)),
                        ])
                    })
                    .collect();
                Js::Array(vec![s(tool), Js::Array(langs)])
            })
            .collect();
        out.push(("toolLinks", Js::Array(links)));
        let formulas = read_formula_links(&sources)
            .into_iter()
            .map(|(tool, by_lang)| {
                Js::Array(vec![
                    s(tool),
                    Js::Array(by_lang.into_iter().map(|(lang, path)| Js::Array(vec![s(lang.code()), s(path)])).collect()),
                ])
            })
            .collect();
        out.push(("formulaLinks", Js::Array(formulas)));
    }
    let mut demos = Vec::new();
    if let Some(Js::Array(requests)) = request.get("demos") {
        for demo in requests {
            let spec = text(demo, "spec").unwrap_or("");
            let lang = lang_of(text(demo, "lang"));
            let id = text(demo, "id").unwrap_or("d");
            let answer = match demo.get("values") {
                Some(Js::Object(values)) => {
                    let values: Values =
                        values.iter().filter_map(|(k, v)| if let Js::Number(n) = v { Some((k.clone(), *n)) } else { None }).collect();
                    parse_demo(spec).and_then(|d| d.view(&values, lang, id)).map(|view| {
                        let stats = view.stats.into_iter().map(|st| obj(vec![("label", s(st.label)), ("value", s(st.value))])).collect();
                        obj(vec![("view", obj(vec![("svg", s(view.svg)), ("summary", s(view.summary)), ("stats", Js::Array(stats))]))])
                    })
                }
                _ => render_demo(spec, lang, id).map(|(html, _)| obj(vec![("html", s(html))])),
            };
            demos.push(answer.unwrap_or_else(|error| obj(vec![("error", s(error.0))])));
        }
    }
    out.push(("demos", Js::Array(demos)));
    let mut charts = Vec::new();
    if let Some(Js::Array(requests)) = request.get("charts") {
        for chart in requests {
            let answer = render_chart(text(chart, "spec").unwrap_or(""), lang_of(text(chart, "lang")), text(chart, "id").unwrap_or("c"));
            charts.push(match answer {
                Ok((svg, title)) => obj(vec![("svg", s(svg)), ("title", s(title))]),
                Err(error) => obj(vec![("error", s(error.0))]),
            });
        }
    }
    out.push(("charts", Js::Array(charts)));
    print!("{}", json::stringify(&obj(out)));
}
