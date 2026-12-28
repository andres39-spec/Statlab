//! The script behind the interactive demos on the Learn pages, a translation of v1's
//! `src/site/demoClient.ts`. The pages load it only when they have a demo, a quiz or a path's
//! progress (`learn_lessons.rs`). It shows each demo's
//! sliders and redraws the chart, numbers and summary as they move, with the same code and seeded
//! data the build used (statlab-site's `demos`), so nothing jumps when it starts.
//!
//! Where it differs from v1: a slider's value is snapped to its step and kept within its range
//! before the demo draws it, as statlab-site's demos do, where v1 drew any number the input held
//! (the browser keeps a range input on its steps, so the pages read the same).

use std::cell::RefCell;
use std::rc::Rc;

use statlab_site::Lang;
use statlab_site::demos::{Demo, Slider, Values, parse_demo, stats_html};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlInputElement};

/// How long the summary waits for a slider to settle, so screen readers announce one sentence.
const SUMMARY_DELAY: i32 = 300;

#[wasm_bindgen]
extern "C" {
    // The global timers, looked up when called, as v1's script calls them.
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(callback: &js_sys::Function, delay: i32) -> JsValue;
    #[wasm_bindgen(js_name = clearTimeout)]
    fn clear_timeout(handle: &JsValue);
}

/// One started demo: what `update` reads and writes.
struct Started {
    demo: Demo,
    lang: Lang,
    id: String,
    sliders: Vec<Slider>,
    /// The inputs, in the sliders' order.
    inputs: Vec<HtmlInputElement>,
    controls: Element,
    chart: Element,
    stats: Option<Element>,
    summary: Element,
    /// The summary to show once the sliders settle, and the timer that will show it.
    pending: RefCell<String>,
    timer: RefCell<JsValue>,
    show_summary: RefCell<Option<Closure<dyn FnMut()>>>,
}

/// A number as JavaScript's `Number` reads an input's value.
fn js_number(text: &str) -> f64 {
    statlab_data::js::number(text)
}

impl Started {
    fn input(&self, name: &str) -> Option<&HtmlInputElement> {
        self.sliders.iter().position(|s| s.name == name).map(|index| &self.inputs[index])
    }

    fn update(&self, moved: Option<&str>) {
        // The bounds of an interval push each other rather than cross.
        if let Some(slider) = moved.and_then(|name| self.sliders.iter().find(|s| s.name == name)) {
            let own = &self.inputs[self.sliders.iter().position(|s| s.name == slider.name).unwrap_or(0)];
            if let Some(other) = slider.at_most.and_then(|name| self.input(name))
                && js_number(&own.value()) > js_number(&other.value())
            {
                other.set_value(&own.value());
            }
            if let Some(other) = slider.at_least.and_then(|name| self.input(name))
                && js_number(&own.value()) < js_number(&other.value())
            {
                other.set_value(&own.value());
            }
        }
        let values: Values =
            self.sliders.iter().zip(&self.inputs).map(|(s, input)| (s.name.to_owned(), js_number(&input.value()))).collect();
        for (s, input) in self.sliders.iter().zip(&self.inputs) {
            let text = (s.format)(values[s.name]);
            let _ = input.set_attribute("aria-valuetext", &text);
            if let Ok(Some(output)) = self.controls.query_selector(&format!("output[for=\"{}\"]", input.id())) {
                output.set_text_content(Some(&text));
            }
        }
        let Ok(view) = self.demo.view(&values, self.lang, &self.id) else { return };
        self.chart.set_inner_html(&view.svg);
        if let Some(stats) = &self.stats {
            stats.set_inner_html(&stats_html(&view.stats));
        }
        *self.pending.borrow_mut() = view.summary;
        clear_timeout(&self.timer.borrow());
        if let Some(show) = self.show_summary.borrow().as_ref() {
            *self.timer.borrow_mut() = set_timeout(show.as_ref().unchecked_ref(), SUMMARY_DELAY);
        }
    }
}

fn start_demo(figure: &Element) {
    if figure.get_attribute("data-started").is_some_and(|started| !started.is_empty()) {
        return;
    }
    let Ok(demo) = parse_demo(&figure.get_attribute("data-demo").unwrap_or_default()) else {
        // Keep the chart and summary the build drew.
        return;
    };
    let lang = if figure.get_attribute("data-lang").as_deref() == Some("es") { Lang::Es } else { Lang::En };
    let sliders = demo.sliders(lang);
    let find = |selector: &str| figure.query_selector(selector).ok().flatten();
    let controls = find(".demo__controls");
    let chart = find(".demo__chart");
    let stats = find(".demo__stats");
    let summary = find(".demo__summary");
    let inputs: Vec<Option<HtmlInputElement>> = sliders
        .iter()
        .map(|s| {
            let input = controls.as_ref()?.query_selector(&format!("input[name=\"{}\"]", s.name)).ok().flatten()?;
            input.dyn_into::<HtmlInputElement>().ok()
        })
        .collect();
    let (Some(controls), Some(chart), Some(summary)) = (controls, chart, summary) else { return };
    let Some(inputs) = inputs.into_iter().collect::<Option<Vec<_>>>() else { return };
    let started = Rc::new(Started {
        demo,
        lang,
        id: figure.id(),
        sliders,
        inputs,
        controls,
        chart,
        stats,
        summary,
        pending: RefCell::new(String::new()),
        timer: RefCell::new(JsValue::UNDEFINED),
        show_summary: RefCell::new(None),
    });
    // The summary's timer holds only a weak reference, so the demo and its closure don't keep
    // each other.
    let weak = Rc::downgrade(&started);
    *started.show_summary.borrow_mut() = Some(Closure::new(move || {
        if let Some(started) = weak.upgrade() {
            let text = started.pending.borrow().clone();
            started.summary.set_text_content(Some(&text));
        }
    }));

    for (s, input) in started.sliders.iter().zip(&started.inputs) {
        let name = s.name;
        let demo = Rc::clone(&started);
        let listener = Closure::<dyn FnMut()>::new(move || demo.update(Some(name)));
        let _ = input.add_event_listener_with_callback("input", listener.as_ref().unchecked_ref());
        // The page keeps its demos as long as it lives, as v1's listeners.
        listener.forget();
    }
    if let Ok(Some(reset)) = started.controls.query_selector(".demo__reset") {
        let demo = Rc::clone(&started);
        let listener = Closure::<dyn FnMut()>::new(move || {
            for (s, input) in demo.sliders.iter().zip(&demo.inputs) {
                input.set_value(&statlab_data::js::number_to_string(s.value));
            }
            demo.update(None);
        });
        let _ = reset.add_event_listener_with_callback("click", listener.as_ref().unchecked_ref());
        listener.forget();
    }
    let _ = started.controls.remove_attribute("hidden");
    let _ = figure.set_attribute("data-started", "true");
}

/// Starts every demo under `root` (the page when not given) that has not started yet.
#[wasm_bindgen(js_name = startDemos)]
pub fn start_demos(root: JsValue) {
    const SELECTOR: &str = "figure.demo[data-demo]";
    let figures = if let Some(element) = root.dyn_ref::<Element>() {
        element.query_selector_all(SELECTOR)
    } else if let Some(document) = root.dyn_ref::<Document>() {
        document.query_selector_all(SELECTOR)
    } else {
        match web_sys::window().and_then(|window| window.document()) {
            Some(document) => document.query_selector_all(SELECTOR),
            None => return,
        }
    };
    let Ok(figures) = figures else { return };
    for index in 0..figures.length() {
        if let Some(figure) = figures.get(index).and_then(|node| node.dyn_into::<Element>().ok()) {
            start_demo(&figure);
        }
    }
}

/// Starts the page's demos as soon as the script loads, as v1's did, then its quizzes and progress.
#[wasm_bindgen(start)]
pub fn start() {
    start_demos(JsValue::UNDEFINED);
    crate::learn_lessons::start_lessons();
}
