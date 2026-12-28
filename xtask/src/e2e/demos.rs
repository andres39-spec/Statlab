//! The Learn pages' demos (statlab-web's `learn.rs`, v1's src/site/demoClient.ts): the server's
//! markup for a demo, from statlab-site's `render_demo`, put on a Learn page whose own demos have
//! started, then started by the page's own `startDemos` (v1's src/site/demoClient.test.ts, which
//! ran it in jsdom with fake timers; here the summary's wait is real).

use serde_json::{Value, json};
use statlab_site::Lang;
use statlab_site::demos::render_demo;

use super::{Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("demos: show the controls and leave the server-drawn chart as it is", controls),
    ("demos: redraw the chart and update the value, the numbers and then the summary when a slider moves", slider),
    ("demos: match the server exactly when the sliders are back at their starting values", reset),
    ("demos: keep the lower bound at or below the upper bound", bounds),
    ("demos: leave a demo it cannot read as the server drew it", unreadable),
];

/// The page's demo module, once its own demos have started, and helpers: `figure` is the demo put
/// on the page, `move` sets a slider as a person does, `settle` waits for the summary.
const PRELUDE: &str = r#"
const script = document.querySelector('script[src*="learn-demos-"]').src;
const glue = new URL((await (await fetch(script)).text()).match(/from "([^"]+)"/)[1], script).href;
while (document.querySelector('.demo__controls[hidden]')) await new Promise((done) => setTimeout(done, 20));
const { startDemos } = await import(glue);
document.body.innerHTML = MARKUP;
const figure = document.getElementById('demo-1');
const $ = (selector) => figure.querySelector(selector);
function move(name, value) {
  const input = $(`input[name="${name}"]`);
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
  return input;
}
const settle = () => new Promise((done) => setTimeout(done, 600));
"#;

fn check(site: &Site, spec: Value, lang: Lang, body: &str, expected: Value) -> Result<()> {
    let (markup, _) = render_demo(&spec.to_string(), lang, "demo-1").map_err(|error| format!("{error:?}"))?;
    let mut page = site.open(Setup { path: "/learn/what-is-spc/", ..Setup::default() })?;
    let prelude = PRELUDE.replace("MARKUP", &json!(markup).to_string());
    let found = page.eval(&format!("(async () => {{ {prelude}\n{body} }})()"))?;
    page.no_errors()?;
    if found == expected { Ok(()) } else { Err(format!("expected {expected}, found {found}")) }
}

fn controls(site: &Site) -> Result<()> {
    check(
        site,
        json!({ "type": "control-shift", "title": "Shift" }),
        Lang::En,
        "const before = $('.demo__chart').innerHTML; const hidden = $('.demo__controls').hasAttribute('hidden');
         startDemos(document);
         const shown = !$('.demo__controls').hasAttribute('hidden'); const same = $('.demo__chart').innerHTML === before;
         startDemos(document);
         return [hidden, shown, same, figure.querySelectorAll('.demo__controls').length];",
        json!([true, true, true, 1]),
    )
}

fn slider(site: &Site) -> Result<()> {
    check(
        site,
        json!({ "type": "control-shift", "title": "Shift" }),
        Lang::En,
        "startDemos(document);
         const chart = $('.demo__chart'); const summary = $('.demo__summary'); const before = chart.innerHTML;
         const input = move('shift', '2');
         const redrawn = chart.innerHTML !== before;
         const described = chart.querySelector('svg').getAttribute('aria-describedby');
         const flags = chart.querySelectorAll('.c-flag').length > 0;
         const value = [input.getAttribute('aria-valuetext'), $('output[for=\"demo-1-shift\"]').textContent];
         const waiting = summary.textContent.includes('No test fires');
         await settle();
         return [redrawn, described, flags, value, waiting, summary.textContent.includes('Test 1 (a point beyond a control limit) fires on')];",
        json!([true, "demo-1-summary", true, ["+2.0σ", "+2.0σ"], true, true]),
    )
}

fn reset(site: &Site) -> Result<()> {
    check(
        site,
        json!({ "type": "capability", "title": "Cpk", "lsl": 9, "usl": 11 }),
        Lang::Es,
        "const chart = $('.demo__chart').innerHTML; const stats = $('.demo__stats').innerHTML; const summary = $('.demo__summary').textContent;
         startDemos(document);
         move('mean', '10.5'); await settle();
         const moved = $('.demo__summary').textContent.includes('Cpk es menor que Cp');
         $('.demo__reset').click(); await settle();
         return [moved, $('.demo__chart').innerHTML === chart, $('.demo__stats').innerHTML === stats,
           $('.demo__summary').textContent === summary, $('input[name=\"mean\"]').value];",
        json!([true, true, true, true, "10"]),
    )
}

fn bounds(site: &Site) -> Result<()> {
    check(
        site,
        json!({ "type": "normal-area", "title": "Area" }),
        Lang::En,
        "startDemos(document);
         move('lower', '2'); const upper = $('input[name=\"upper\"]').value;
         move('upper', '-3'); const lower = $('input[name=\"lower\"]').value;
         await settle();
         return [upper, lower, $('.demo__summary').textContent.includes('P(−3.00 ≤ X ≤ −3.00) = 0.0000')];",
        json!(["2", "-3", true]),
    )
}

fn unreadable(site: &Site) -> Result<()> {
    check(
        site,
        json!({ "type": "normal-area", "title": "Area" }),
        Lang::En,
        "figure.dataset.demo = '{\"type\": \"nope\"}';
         startDemos(document);
         return $('.demo__controls').hasAttribute('hidden');",
        json!(true),
    )
}
