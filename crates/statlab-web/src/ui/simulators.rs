//! Help › Simulators (P10): a panel beside the worksheet with three processes to practice on, a
//! machining line, a gauge and a catapult. Each writes its readings into the worksheet as they
//! are taken, so the learner analyzes them with StatLab's own commands, and tells what really
//! happened when asked. The models are statlab-data's `simulators`, the pictures, words and
//! debriefs statlab-report's.
//!
//! A process follows from its number and what was done to it, so that is all the browser keeps
//! (`statlab.simulators` in its storage), and opening the panel again plays it back.

use std::any::Any;

use leptos::html;
use leptos::prelude::*;
use statlab_core::random::is_seed;
use statlab_data::format::column_label;
use statlab_data::js;
use statlab_data::json;
use statlab_data::operations::store_column;
use statlab_data::parse::parse_number;
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::simulators::catapult::{self, Ball, DesignProblem, FACTORS, Factor, MIDDLE, Session, Settings};
use statlab_data::simulators::gage::{self, Gauge, Instrument, Reading, Study};
use statlab_data::simulators::line::{self, Act, Level};
use statlab_data::simulators::saved::{CatapultSaved, GageSaved, LineSaved, Saved, Which};
use statlab_data::simulators::write_run;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};
use statlab_report::charts::shapes::{APP_PALETTE, Drawing, drawing_to_svg};
use statlab_report::examples::menus::command_title;
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::simulators::words::*;
use statlab_report::simulators::{
    Page, StudyResult, Told, ball_words, catapult_debrief, catapult_picture, clock, crossed_errors, factor_words, gauge_chart,
    gauge_debrief, gauge_picture, line_chart, line_debrief, line_picture, master_errors, range_words, stop_words,
};
use statlab_report::views::chart_decimal;
use wasm_bindgen::prelude::*;

use super::app::App;
use super::sheet::natural_order;
use super::tools::{LogText, Tool, choice, field, marked, pick, radios, text_box};
use super::workspace::focus_later;

const STORAGE_KEY: &str = "statlab.simulators";
const COMMAND: &str = "help.simulators";

// ---- What the browser keeps -----------------------------------------------------------------------

fn storage() -> Option<web_sys::Storage> {
    // Storage can be blocked (private windows, site policies): the simulators still work.
    window().local_storage().ok().flatten()
}

fn load() -> Saved {
    let text = storage().and_then(|storage| storage.get_item(STORAGE_KEY).ok().flatten());
    text.and_then(|text| Saved::read(&text)).unwrap_or_default()
}

// ---- The games in progress ------------------------------------------------------------------------

#[derive(Clone)]
struct LineGame {
    run: line::Run,
    names: Vec<String>,
    over: bool,
}

#[derive(Clone)]
struct GageGame {
    plan: gage::Plan,
    gauge: Gauge,
    crossed: Vec<Reading>,
    masters: Vec<(usize, f64)>,
    names: Vec<String>,
    over: bool,
}

impl GageGame {
    fn new(plan: gage::Plan) -> GageGame {
        let gauge = Gauge::new(plan.seed, plan.instrument);
        let (crossed, masters) = match plan.study {
            Study::Crossed => (gauge.crossed(&plan), Vec::new()),
            Study::Masters => (Vec::new(), gauge.masters()),
        };
        GageGame { plan, gauge, crossed, masters, names: Vec::new(), over: false }
    }

    fn columns(&self, lang: Lang) -> Vec<Column> {
        let [pin, person, trial, reading, master] = [gagePin, gagePerson, gageTrial, gageReading, gageMaster].map(|word| word.get(lang));
        match self.plan.study {
            Study::Crossed => gage::crossed_columns(&self.crossed, [pin, person, trial, reading]),
            Study::Masters => gage::master_columns(&self.masters, [master, reading]),
        }
    }

    fn last(&self) -> Option<f64> {
        self.crossed.last().map(|reading| reading.value).or(self.masters.last().map(|reading| reading.1))
    }

    fn count(&self) -> usize {
        self.crossed.len() + self.masters.len()
    }
}

#[derive(Clone)]
struct CatapultGame {
    session: Session,
    names: Vec<String>,
    over: bool,
}

/// What every simulator's view works with.
#[derive(Clone, Copy)]
struct Sims {
    app: App,
    tool: Tool,
    base: StoredValue<String>,
    which: RwSignal<Which>,
    line: RwSignal<Option<LineGame>>,
    gage: RwSignal<Option<GageGame>>,
    catapult: RwSignal<Option<CatapultGame>>,
    /// What the last act came to, announced to screen readers.
    said: RwSignal<String>,
}

impl Sims {
    fn page(self) -> Page {
        Page { lang: self.app.lang.get(), decimal: chart_decimal(self.app.regional.get()) }
    }

    fn t(self, words: Localized) -> impl Fn() -> &'static str + Copy + Send + Sync + 'static {
        self.app.t(words)
    }

    fn id(self, part: &str) -> String {
        self.base.with_value(|base| format!("{base}-{part}"))
    }

    fn say(self, words: &Localized, vars: &[(&str, &str)]) {
        self.said.set(translate(words, self.app.lang.get_untracked(), vars));
    }

    fn number(self, text: &str) -> Option<f64> {
        parse_number(js::trim(text), self.app.regional.get_untracked().decimal)
    }

    /// Write a run's columns into the worksheet as one undo step; the first time, say so in the output.
    fn write(self, simulator: Localized, seed: u32, columns: &[Column], names: &[String], from: usize) -> Vec<String> {
        let (next, written) = write_run(&self.app.worksheet(), columns, names, from);
        self.app.replace_worksheet(next);
        if written != names {
            let told = |lang: Lang| {
                translate(
                    &simLog,
                    lang,
                    &[("seed", &seed.to_string()), ("what", &simulator.get(lang).to_lowercase()), ("names", &written.join(", "))],
                )
            };
            self.app.log_text(COMMAND, &LogText::Filled(told(Lang::En), told(Lang::Es)));
        }
        written
    }

    fn save(self) {
        let saved = Saved {
            which: self.which.get(),
            line: self.line.with(|game| {
                game.as_ref().map(|game| LineSaved {
                    plan: game.run.plan,
                    acts: game.run.acts.clone(),
                    names: game.names.clone(),
                    over: game.over,
                })
            }),
            gage: self
                .gage
                .with(|game| game.as_ref().map(|game| GageSaved { plan: game.plan, names: game.names.clone(), over: game.over })),
            catapult: self.catapult.with(|game| {
                game.as_ref().map(|game| CatapultSaved {
                    seed: game.session.seed,
                    shots: game.session.shots.iter().zip(&game.session.kinds).map(|(shot, kind)| (shot.0, *kind)).collect(),
                    names: game.names.clone(),
                    over: game.over,
                })
            }),
        };
        if let (Some(storage), Some(text)) = (storage(), saved.text()) {
            _ = storage.set_item(STORAGE_KEY, &text);
        }
    }
}

// ---- The panel ------------------------------------------------------------------------------------

/// The panel in the page, until `unmount`.
pub(crate) struct Panel {
    first: NodeRef<html::Button>,
    mounted: Option<Box<dyn Any>>,
    /// Where focus was when it opened, to go back to when it closes.
    previous: Option<web_sys::HtmlElement>,
}

impl Panel {
    /// Bring focus to the panel: on opening, and whenever the simulators are asked for again.
    pub fn focus(&self) {
        if let Some(first) = self.first.try_get_untracked().flatten() {
            _ = first.focus();
        }
    }

    pub fn unmount(&mut self) {
        // Focus goes back only when it was in here: the calculator, opening in this place, has taken it.
        let panel = document().query_selector(".simpane").ok().flatten();
        let had_focus = panel.is_some_and(|panel| panel.contains(document().active_element().as_deref()));
        self.mounted = None;
        if let Some(previous) = self.previous.take()
            && had_focus
            && previous.is_connected()
        {
            _ = previous.focus();
        }
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.unmount();
    }
}

/// Draw the panel in `parent`.
pub(crate) fn mount(app: App, parent: web_sys::HtmlElement) -> Panel {
    let previous = document().active_element().and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    let base = app.with_shell(|shell| {
        shell.next_id += 1;
        format!("sim{}", shell.next_id)
    });
    let owner = app.new_owner();
    let first = owner.with(NodeRef::<html::Button>::new);
    let handle = owner.with(|| {
        let sims = start(app, base);
        leptos::mount::mount_to(parent, move || view(sims, first))
    });
    let panel = Panel { first, mounted: Some(Box::new((handle, owner))), previous };
    panel.focus();
    panel
}

/// The panel's state, each simulator played back to where it was left.
fn start(app: App, base: String) -> Sims {
    let saved = load();
    let line = saved.line.filter(|saved| saved.plan.is_ok()).map(|saved| LineGame {
        run: line::Run::replay(saved.plan, &saved.acts),
        names: saved.names,
        over: saved.over,
    });
    let gage = saved.gage.filter(|saved| saved.plan.is_ok()).map(|saved| GageGame {
        names: saved.names,
        over: saved.over,
        ..GageGame::new(saved.plan)
    });
    let catapult = saved.catapult.filter(|saved| saved.seed > 0).map(|saved| CatapultGame {
        session: Session::replay(saved.seed, &saved.shots),
        names: saved.names,
        over: saved.over,
    });
    let sims = Sims {
        app,
        tool: Tool::beside(app, COMMAND, &base),
        base: StoredValue::new(base),
        which: RwSignal::new(saved.which),
        line: RwSignal::new(line),
        gage: RwSignal::new(gage),
        catapult: RwSignal::new(catapult),
        said: RwSignal::new(String::new()),
    };
    Effect::new(move |_| sims.save());
    sims
}

fn view(sims: Sims, first: NodeRef<html::Button>) -> impl IntoView {
    let title_id = sims.id("title");
    let close = move || sims.app.sim.update(|(open, _)| *open = false);
    let choose = move |which: Which| {
        sims.said.set(String::new());
        sims.which.set(which);
    };
    let tab = move |which: Which, words: Localized| {
        view! {
            <button
                type="button"
                class="simpane__tab"
                aria-pressed=move || if sims.which.get() == which { "true" } else { "false" }
                on:click=move |_| choose(which)
            >
                {sims.t(words)}
            </button>
        }
    };
    let chosen = Memo::new(move |_| sims.which.get());
    view! {
        <aside
            class="pane simpane"
            aria-labelledby=title_id.clone()
            on:keydown=move |event: web_sys::KeyboardEvent| {
                if event.key() == "Escape" && !event.default_prevented() {
                    event.prevent_default();
                    close();
                }
            }
        >
            <header class="pane__header">
                <h2 id=title_id.clone() class="pane__title">
                    {sims.t(simTitle)}
                </h2>
                <button type="button" class="calcpad__close simpane__close" aria-label=sims.t(simClose) on:click=move |_| close()>
                    "×"
                </button>
            </header>
            <div class="pane__body simpane__body">
                <p class="simpane__intro">{sims.t(simIntro)}</p>
                <div class="simpane__tabs" role="group" aria-label=sims.t(simWhich)>
                    <button
                        node_ref=first
                        type="button"
                        class="simpane__tab"
                        aria-pressed=move || if sims.which.get() == Which::Line { "true" } else { "false" }
                        on:click=move |_| choose(Which::Line)
                    >
                        {sims.t(simLine)}
                    </button>
                    {tab(Which::Gage, simGage)}
                    {tab(Which::Catapult, simCatapult)}
                </div>
                {move || match chosen.get() {
                    Which::Line => line_view(sims),
                    Which::Gage => gage_view(sims),
                    Which::Catapult => catapult_view(sims),
                }}
            </div>
        </aside>
    }
}

/// What a simulator is for, with the link to its guided exercise.
fn about(sims: Sims, what: Localized, article: Localized) -> impl IntoView {
    view! {
        <p>
            {sims.t(what)}
            " "
            <a href=sims.t(article) target="_blank" rel="noopener">
                {sims.t(simLesson)}
                <span class="sr-only">" " {sims.t(ui::opensInNewTab)}</span>
            </a>
        </p>
    }
}

/// The process's number, with a button for another one.
fn seed_field(sims: Sims, text: RwSignal<String>, wrong: Signal<bool>) -> impl IntoView {
    let hint = move || Some(sims.t(if wrong.get() { simSeedWrong } else { simSeedHint })().to_owned());
    view! {
        {text_box(sims.tool, move || sims.t(simSeed)().to_owned(), text, hint, wrong, marked(false, wrong), Some("numeric"))}
        <button type="button" class="button simpane__other" on:click=move |_| text.set(any_seed())>
            {sims.t(simNewSeed)}
        </button>
    }
}

/// A process number of up to four digits, short enough to say aloud.
fn any_seed() -> String {
    (1 + (js_sys::Math::random() * 9999.0) as u32).to_string()
}

fn seed_of(sims: Sims, text: RwSignal<String>) -> Memo<Option<u32>> {
    Memo::new(move |_| {
        sims.app.regional.track();
        text.with(|text| sims.number(text)).filter(|seed| is_seed(*seed)).map(|seed| seed as u32)
    })
}

/// A picture with its name for screen readers, at most as wide as it was drawn.
fn picture(drawing: &Drawing) -> AnyView {
    // drawing_to_svg escapes every piece of text it writes.
    let svg = drawing_to_svg(drawing, &APP_PALETTE);
    view! { <div class="chart__picture simpane__picture" style=format!("max-width: {}px;", drawing.width) inner_html=svg></div> }.into_any()
}

/// The steps to try, each with the command it uses.
fn guide(sims: Sims, steps: &'static [(Localized, Option<&'static str>)]) -> impl IntoView {
    let items = steps
        .iter()
        .map(|&(words, command)| {
            let open = command.map(|command| {
                let title = command_title(command);
                let words = move || format!("{}…", if sims.app.lang.get() == Lang::Es { title.es.clone() } else { title.en.clone() });
                view! {
                    <button type="button" class="link-button" on:click=move |_| sims.app.command(command)>
                        {words}
                    </button>
                }
            });
            view! { <li>{sims.t(words)} " " {open}</li> }
        })
        .collect_view();
    view! {
        <h3 class="simpane__heading">{sims.t(simTryTitle)}</h3>
        <ol class="simpane__steps">{items}</ol>
    }
}

/// The line that says what the last act came to.
fn status(sims: Sims) -> impl IntoView {
    view! { <p class="simpane__said" role="status">{move || sims.said.get()}</p> }
}

fn wrote(sims: Sims, names: impl Fn() -> Vec<String> + Send + Sync + 'static) -> impl IntoView {
    move || {
        let names = names();
        (!names.is_empty())
            .then(|| view! { <p class="simpane__note">{translate(&simWrote, sims.app.lang.get(), &[("names", &names.join(", "))])}</p> })
    }
}

/// What really happened, told twice.
fn truth(sims: Sims, told: &Told, chart: Option<AnyView>) -> AnyView {
    let paragraphs = |texts: &[String]| texts.iter().map(|text| view! { <p>{text.clone()}</p> }).collect_view();
    view! {
        <section class="simpane__truth" aria-labelledby=sims.id("truth")>
            <h3 id=sims.id("truth") tabindex="-1" class="simpane__heading">
                {sims.t(simTruth)}
            </h3>
            {chart}
            <h4>{sims.t(simPlain)}</h4>
            {paragraphs(&told.plain)}
            <h4>{sims.t(simDetails)}</h4>
            <div class="simpane__details">{paragraphs(&told.details)}</div>
        </section>
    }
    .into_any()
}

/// The buttons that end a run: the truth, or another run once it is out.
fn ending(
    sims: Sims,
    over: Signal<bool>,
    reveal: impl Fn() + Copy + Send + Sync + 'static,
    again: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <div class="simpane__buttons">
            <button
                type="button"
                class="button"
                disabled=move || over.get()
                on:click=move |_| {
                    sims.said.set(String::new());
                    reveal();
                    focus_later(sims.id("truth"));
                }
            >
                {sims.t(simReveal)}
            </button>
            <button
                type="button"
                class="button"
                on:click=move |_| {
                    sims.said.set(String::new());
                    again();
                    focus_later(sims.id("start"));
                }
            >
                {sims.t(simStartOver)}
            </button>
        </div>
    }
}

// ---- The machining line ---------------------------------------------------------------------------

const LINE_ARTICLE: Localized = Localized { en: "/learn/simulator-machining-line/", es: "/es/aprende/simulador-linea-de-maquinado/" };
const LEVELS: [(&str, Level, Localized); 3] =
    [("easy", Level::Easy, lineEasy), ("medium", Level::Medium, lineMedium), ("hard", Level::Hard, lineHard)];

fn line_view(sims: Sims) -> AnyView {
    let started = Memo::new(move |_| sims.line.with(Option::is_some));
    view! {
        {about(sims, simLineWhat, LINE_ARTICLE)}
        {move || if started.get() { line_running(sims) } else { line_start(sims) }}
    }
    .into_any()
}

fn line_start(sims: Sims) -> AnyView {
    let tool = sims.tool;
    let seed_text = RwSignal::new(any_seed());
    let seed = seed_of(sims, seed_text);
    let level = RwSignal::new("easy");
    let size_text = RwSignal::new("5".to_owned());
    let size = Memo::new(move |_| {
        size_text.with(|text| sims.number(text)).filter(|n| n.fract() == 0.0 && (1.0..=line::MOST_SAMPLED as f64).contains(n))
    });
    let every = RwSignal::new(20_usize);
    let wrong = Signal::derive(move || size.get().is_none());
    let submit = move || {
        let (Some(seed), Some(size)) = (seed.get_untracked(), size.get_untracked()) else { return };
        let level = LEVELS.iter().find(|(id, ..)| *id == level.get_untracked()).map_or(Level::Easy, |(_, level, _)| *level);
        let plan = line::Plan { seed, level, size: size as usize, every: every.get_untracked() };
        if plan.is_ok() {
            sims.said.set(String::new());
            sims.line.set(Some(LineGame { run: line::Run::new(plan), names: Vec::new(), over: false }));
            focus_later(sims.id("next"));
        }
    };
    let hint = move || wrong.get().then(|| sims.t(linePlanWrong)().to_owned());
    view! {
        <form
            class="simpane__form"
            on:submit=move |event| {
                event.prevent_default();
                submit();
            }
        >
            {seed_field(sims, seed_text, Signal::derive(move || seed.get().is_none()))}
            {choice(tool, lineLevel, || LEVELS.map(|(id, _, words)| (id, words)).to_vec(), level.into(), move |id| level.set(id), || None)}
            {text_box(tool, move || sims.t(lineSize)().to_owned(), size_text, hint, wrong, marked(false, wrong), Some("numeric"))}
            {pick(tool, move || sims.t(lineEvery)().to_owned(), || line::EVERY.map(|n| (n, n.to_string())).to_vec(), every, || None)}
            <button
                id=sims.id("start")
                type="submit"
                class="button button--primary"
                disabled=move || seed.get().is_none() || size.get().is_none()
            >
                {sims.t(simStart)}
            </button>
        </form>
    }
    .into_any()
}

/// Do these things to the line, write the new samples and say what came of it.
fn line_acts(sims: Sims, acts: &[Act]) {
    let Some(mut game) = sims.line.get_untracked().filter(|game| !game.over) else { return };
    let page = untrack(|| sims.page());
    let before = game.run.samples.iter().map(|sample| sample.sizes.len()).sum::<usize>();
    let sampled = game.run.samples.len();
    for act in acts {
        game.run.act(*act);
    }
    if game.run.samples.len() > sampled {
        let columns = game.run.columns([lineSample, linePart, lineDiameter].map(|words| words.get(page.lang)));
        game.names = sims.write(simLine, game.run.plan.seed, &columns, &game.names, before);
    }
    let offset = page.number(game.run.offset, 3);
    let mut said = match acts.last() {
        Some(Act::Sample) => {
            let words = if acts.len() > 1 { lineSampledLast } else { lineSampled };
            let mean = game.run.samples.last().map_or_else(String::new, |sample| page.number(sample.mean(), 4));
            translate(&words, page.lang, &[("n", &game.run.samples.len().to_string()), ("mean", &mean)])
        }
        Some(Act::Stop) => stop_words(&game.run, page),
        Some(Act::Adjust(_)) => translate(&lineMoved, page.lang, &[("offset", &offset)]),
        Some(Act::Correct(on)) => (if *on { lineCorrecting } else { lineNotCorrecting }).get(page.lang).to_owned(),
        None => String::new(),
    };
    if game.run.is_over() {
        said = format!("{said} {}", lineOver.get(page.lang));
    }
    sims.said.set(said);
    sims.line.set(Some(game));
}

fn line_running(sims: Sims) -> AnyView {
    let game = move |read: fn(&LineGame) -> bool| sims.line.with(|game| game.as_ref().is_some_and(read));
    let over = Signal::derive(move || game(|game| game.over));
    let stopped = Signal::derive(move || game(|game| game.over || game.run.is_over()));
    let adjust_text = RwSignal::new(String::new());
    let adjust = Memo::new(move |_| adjust_text.with(|text| sims.number(text)).filter(|by| by.abs() >= 0.0005 && by.abs() <= 1.0));
    let tried = RwSignal::new(false);
    let wrong = Signal::derive(move || tried.get() && adjust.get().is_none());
    let correcting = Signal::derive(move || game(|game| game.run.correcting));
    let move_it = move || match adjust.get_untracked() {
        Some(by) => {
            line_acts(sims, &[Act::Adjust(by)]);
            adjust_text.set(String::new());
            tried.set(false);
        }
        None => tried.set(true),
    };
    let drawn = move |draw: fn(&LineGame, Page) -> Drawing| {
        let page = sims.page();
        sims.line.with(|game| game.as_ref().map(|game| picture(&draw(game, page))))
    };
    let clock_words = move || {
        let page = sims.page();
        sims.line.with(|game| {
            game.as_ref().map(|game| {
                translate(
                    &lineClock,
                    page.lang,
                    &[
                        ("time", &clock(game.run.now)),
                        ("now", &game.run.now.to_string()),
                        ("of", &line::PARTS.to_string()),
                        ("offset", &page.number(game.run.offset, 3)),
                    ],
                )
            })
        })
    };
    let spec = move || {
        let page = sims.page();
        translate(&lineSpec, page.lang, &[("lower", &page.number(line::LOWER, 3)), ("upper", &page.number(line::UPPER, 3))])
    };
    let told = move || {
        let page = sims.page();
        sims.line.with(|game| {
            let game = game.as_ref().filter(|game| game.over)?;
            Some(truth(sims, &line_debrief(&game.run, page), Some(picture(&line_chart(&game.run, true, page)))))
        })
    };
    view! {
        <p>{spec}</p>
        <p class="simpane__seed">
            {sims.t(simSeed)} ": " {move || sims.line.with(|game| game.as_ref().map(|game| game.run.plan.seed.to_string()))}
        </p>
        {move || drawn(|game, page| line_picture(&game.run, page))}
        <p class="simpane__clock">{clock_words}</p>
        <div class="simpane__buttons">
            <button
                id=sims.id("next")
                type="button"
                class="button button--primary"
                disabled=move || stopped.get()
                on:click=move |_| line_acts(sims, &[Act::Sample])
            >
                {sims.t(lineNext)}
            </button>
            <button type="button" class="button" disabled=move || stopped.get() on:click=move |_| line_acts(sims, &[Act::Sample; 5])>
                {sims.t(lineNextFive)}
            </button>
            <button type="button" class="button" disabled=move || stopped.get() on:click=move |_| line_acts(sims, &[Act::Stop])>
                {sims.t(lineStop)}
            </button>
        </div>
        {status(sims)}
        <form
            class="simpane__form"
            on:submit=move |event| {
                event.prevent_default();
                move_it();
            }
        >
            {text_box(
                sims.tool,
                move || sims.t(lineAdjust)().to_owned(),
                adjust_text,
                move || wrong.get().then(|| sims.t(lineAdjustWrong)().to_owned()),
                wrong,
                marked(false, wrong),
                Some("decimal"),
            )}
            <button type="submit" class="button simpane__other" disabled=move || stopped.get()>
                {sims.t(lineAdjustDo)}
            </button>
            <label class="field field--check">
                <input
                    type="checkbox"
                    aria-describedby=sims.id("correct")
                    disabled=move || stopped.get()
                    prop:checked=move || correcting.get()
                    on:change=move |event| line_acts(sims, &[Act::Correct(event_target_checked(&event))])
                />
                <span>{sims.t(lineCorrect)}</span>
            </label>
            <p id=sims.id("correct") class="field__hint">
                {sims.t(lineCorrectHint)}
            </p>
        </form>
        {move || (!over.get()).then(|| drawn(|game, page| line_chart(&game.run, false, page)))}
        {wrote(sims, move || sims.line.with(|game| game.as_ref().map(|game| game.names.clone()).unwrap_or_default()))}
        {ending(
            sims,
            Signal::derive(move || over.get() || game(|game| game.run.now == 0)),
            move || sims.line.update(|game| if let Some(game) = game { game.over = true }),
            move || sims.line.set(None),
        )}
        {told}
        {guide(
            sims,
            &[
                (lineGuide1, Some("stat.control-charts.subgroups.xbar-r")),
                (lineGuide2, None),
                (lineGuide3, None),
                (lineGuide4, None),
            ],
        )}
    }
    .into_any()
}

// ---- The gauge ------------------------------------------------------------------------------------

const GAGE_ARTICLE: Localized = Localized { en: "/learn/simulator-gage/", es: "/es/aprende/simulador-instrumento-de-medicion/" };
const INSTRUMENTS: [(&str, Instrument, Localized); 4] = [
    ("unknown", Instrument::Unknown, gageUnknown),
    ("good", Instrument::Good, gageGood),
    ("average", Instrument::Average, gageAverage),
    ("poor", Instrument::Poor, gagePoor),
];

fn gage_view(sims: Sims) -> AnyView {
    let started = Memo::new(move |_| sims.gage.with(Option::is_some));
    view! {
        {about(sims, simGageWhat, GAGE_ARTICLE)}
        {move || if started.get() { gage_running(sims) } else { gage_start(sims) }}
    }
    .into_any()
}

fn gage_start(sims: Sims) -> AnyView {
    let tool = sims.tool;
    let seed_text = RwSignal::new(any_seed());
    let seed = seed_of(sims, seed_text);
    let instrument = RwSignal::new("unknown");
    let study = RwSignal::new(Study::Crossed);
    let counts = ["10", "3", "3"].map(|text| RwSignal::new(text.to_owned()));
    let shuffled = RwSignal::new(true);
    let plan = Memo::new(move |_| {
        let whole = |text: RwSignal<String>| {
            text.with(|text| sims.number(text)).filter(|n| n.fract() == 0.0 && (1.0..=100.0).contains(n)).map(|n| n as usize)
        };
        let [parts, operators, trials] = if study.get() == Study::Crossed { counts.map(whole) } else { [Some(10), Some(3), Some(3)] };
        let instrument = INSTRUMENTS.iter().find(|(id, ..)| *id == instrument.get()).map_or(Instrument::Unknown, |(_, each, _)| *each);
        let plan = gage::Plan {
            seed: seed.get().unwrap_or(1),
            instrument,
            study: study.get(),
            parts: parts?,
            operators: operators?,
            trials: trials?,
            shuffled: shuffled.get(),
        };
        plan.is_ok().then_some(plan)
    });
    let wrong = Signal::derive(move || plan.get().is_none());
    let submit = move || {
        let Some(plan) = plan.get_untracked().filter(|_| seed.get_untracked().is_some()) else { return };
        let mut game = GageGame::new(plan);
        game.names = sims.write(simGage, plan.seed, &game.columns(sims.app.lang.get_untracked()), &[], 0);
        sims.say(&gageMeasured, &[("n", &game.count().to_string())]);
        sims.gage.set(Some(game));
        focus_later(sims.id("reveal"));
    };
    let count = move |at: usize, words: Localized| {
        let hint = move || (at == 2 && wrong.get()).then(|| sims.t(gageWrong)().to_owned());
        text_box(tool, move || sims.t(words)().to_owned(), counts[at], hint, wrong, marked(false, wrong), Some("numeric"))
    };
    view! {
        <p>{sims.t(gageSpec)}</p>
        <form
            class="simpane__form"
            on:submit=move |event| {
                event.prevent_default();
                submit();
            }
        >
            {seed_field(sims, seed_text, Signal::derive(move || seed.get().is_none()))}
            {choice(
                tool,
                gageInstrument,
                || INSTRUMENTS.map(|(id, _, words)| (id, words)).to_vec(),
                instrument.into(),
                move |id| instrument.set(id),
                || None,
            )}
            {radios(tool, "sim-study", gageStudy, &[(Study::Crossed, gageCrossed), (Study::Masters, gageMasters)], study)}
            {move || {
                (study.get() == Study::Crossed)
                    .then(|| {
                        view! {
                            <div class="simpane__counts">
                                {count(0, gageParts)} {count(1, gageOperators)} {count(2, gageTrials)}
                            </div>
                            <label class="field field--check">
                                <input
                                    type="checkbox"
                                    aria-describedby=sims.id("shuffled")
                                    prop:checked=move || shuffled.get()
                                    on:change=move |event| shuffled.set(event_target_checked(&event))
                                />
                                <span>{sims.t(gageShuffled)}</span>
                            </label>
                            <p id=sims.id("shuffled") class="field__hint">
                                {sims.t(gageShuffledHint)}
                            </p>
                        }
                    })
            }}
            <button
                id=sims.id("start")
                type="submit"
                class="button button--primary"
                disabled=move || seed.get().is_none() || plan.get().is_none()
            >
                {sims.t(gageMeasure)}
            </button>
        </form>
        {gage_guide(sims)}
    }
    .into_any()
}

fn gage_guide(sims: Sims) -> impl IntoView {
    guide(
        sims,
        &[
            (gageGuide1, None),
            (gageGuide2, Some("stat.quality.gage.crossed")),
            (gageGuide3, None),
            (gageGuide4, Some("stat.quality.gage.linearity-bias")),
        ],
    )
}

/// Work out what the learner's own columns say, as they are now: none when they are gone or the study
/// cannot be run on them.
fn study_of(sims: Sims, plan: gage::Plan, names: &[String], done: impl FnOnce(Option<StudyResult>) + 'static) {
    let run = || {
        let (command, settings) = StudyResult::settings(&plan, names)?;
        let step = json::from_serde(&serde_json::json!({ "command": command, "settings": settings }));
        let worksheet = sims.app.worksheet();
        let StepCheck::Analysis { id, settings, .. } = check_step(&step, &worksheet) else { return None };
        analysis_run(&id, &worksheet, &json::to_serde(&settings), sims.app.regional.get_untracked(), &natural_order()).ok()
    };
    match run() {
        None => done(None),
        Some(run) => {
            let engine = sims.app.env.with_value(|env| env.engine.clone());
            engine.run_rust(&run.command, &run.input, move |outcome| {
                done(outcome.ok().and_then(|output| StudyResult::read(&plan, &json::to_serde(&output))));
            });
        }
    }
}

fn gage_running(sims: Sims) -> AnyView {
    let over = Signal::derive(move || sims.gage.with(|game| game.as_ref().is_some_and(|game| game.over)));
    // What the learner's study says: none while it is worked out.
    let study = RwSignal::new(None::<Option<StudyResult>>);
    Effect::new(move |_| {
        if !over.get() {
            return;
        }
        let Some((plan, names)) = sims.gage.with_untracked(|game| game.as_ref().map(|game| (game.plan, game.names.clone()))) else {
            return;
        };
        // The panel may have closed meanwhile, disposing the signal.
        study_of(sims, plan, &names, move |result| _ = study.try_set(Some(result)));
    });
    let shown = move || {
        let page = sims.page();
        sims.gage.with(|game| game.as_ref().map(|game| picture(&gauge_picture(game.last(), game.gauge.steps, page))))
    };
    let told = move || {
        if !over.get() {
            return None;
        }
        let page = sims.page();
        let Some(result) = study.get() else {
            return Some(view! { <p id=sims.id("truth") tabindex="-1" role="status">{gageWorking.get(page.lang)}</p> }.into_any());
        };
        sims.gage.with(|game| {
            let game = game.as_ref()?;
            let errors =
                if game.plan.study == Study::Crossed { crossed_errors(&game.gauge, &game.crossed) } else { master_errors(&game.masters) };
            Some(truth(
                sims,
                &gauge_debrief(&game.gauge, &game.plan, result, page),
                Some(picture(&gauge_chart(&game.gauge, &errors, page))),
            ))
        })
    };
    // The truth's heading takes focus once the study is in.
    Effect::new(move |_| {
        if study.with(Option::is_some) {
            focus_later(sims.id("truth"));
        }
    });
    view! {
        <p>{sims.t(gageSpec)}</p>
        <p class="simpane__seed">
            {sims.t(simSeed)} ": " {move || sims.gage.with(|game| game.as_ref().map(|game| game.plan.seed.to_string()))}
        </p>
        {shown}
        {status(sims)}
        {wrote(sims, move || sims.gage.with(|game| game.as_ref().map(|game| game.names.clone()).unwrap_or_default()))}
        <div id=sims.id("reveal") tabindex="-1">
            {ending(
                sims,
                over,
                move || sims.gage.update(|game| if let Some(game) = game { game.over = true }),
                move || sims.gage.set(None),
            )}
        </div>
        {told}
        {gage_guide(sims)}
    }
    .into_any()
}

// ---- The catapult ---------------------------------------------------------------------------------

const CATAPULT_ARTICLE: Localized = Localized { en: "/learn/simulator-catapult/", es: "/es/aprende/simulador-catapulta/" };

/// The words a design may name the balls with, foam and rubber.
const BALLS: [&[&str]; 2] = [&[catFoam.en, catFoam.es], &[catRubber.en, catRubber.es]];

fn catapult_view(sims: Sims) -> AnyView {
    let started = Memo::new(move |_| sims.catapult.with(Option::is_some));
    view! {
        {about(sims, simCatapultWhat, CATAPULT_ARTICLE)}
        {move || if started.get() { catapult_running(sims) } else { catapult_start(sims) }}
    }
    .into_any()
}

fn catapult_start(sims: Sims) -> AnyView {
    let seed_text = RwSignal::new(any_seed());
    let seed = seed_of(sims, seed_text);
    let submit = move || {
        let Some(seed) = seed.get_untracked() else { return };
        sims.said.set(String::new());
        sims.catapult.set(Some(CatapultGame { session: Session::new(seed), names: Vec::new(), over: false }));
        focus_later(sims.id("shoot"));
    };
    view! {
        <form
            class="simpane__form"
            on:submit=move |event| {
                event.prevent_default();
                submit();
            }
        >
            {seed_field(sims, seed_text, Signal::derive(move || seed.get().is_none()))}
            <button id=sims.id("start") type="submit" class="button button--primary" disabled=move || seed.get().is_none()>
                {sims.t(simStart)}
            </button>
        </form>
    }
    .into_any()
}

/// The column with this name, if it is still there.
fn column_named(worksheet: &Worksheet, name: &str) -> Option<usize> {
    worksheet.columns.iter().position(|column| column.name == name)
}

/// The last column named as a setting, in either language, that is not one the simulator wrote.
fn column_for(worksheet: &Worksheet, factor: Factor, own: &[String]) -> Option<String> {
    let words = factor_words(factor);
    let named = |name: &str| {
        // "Pull angle_2" is a second design's Pull angle.
        let base =
            name.rsplit_once('_').filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(name, |(base, _)| base);
        [words.en, words.es].iter().any(|word| word.to_lowercase() == base.to_lowercase())
    };
    worksheet.columns.iter().rev().find(|column| named(&column.name) && !own.contains(&column.name)).map(|column| column.name.clone())
}

/// The design being shot: the column each setting comes from, the runs shot and the column of their
/// distances.
#[derive(Clone, Default, PartialEq)]
struct Design {
    columns: [Option<String>; 6],
    shot: usize,
    response: Option<String>,
}

#[derive(Clone, Copy)]
struct Catapulting {
    sims: Sims,
    texts: [RwSignal<String>; 5],
    ball: RwSignal<Ball>,
    design: RwSignal<Design>,
    /// Why the last shot could not be taken.
    problem: RwSignal<Option<String>>,
}

impl Catapulting {
    fn setting(self, i: usize) -> Option<f64> {
        let (low, high) = FACTORS[i].range()?;
        self.texts[i].with(|text| self.sims.number(text)).filter(|value| (low..=high).contains(value))
    }

    fn settings(self) -> Result<Settings, Factor> {
        let mut settings = MIDDLE.with(Factor::Ball, f64::from(u8::from(self.ball.get() == Ball::Rubber)));
        for (i, &factor) in FACTORS.iter().enumerate().take(5) {
            settings = settings.with(factor, self.setting(i).ok_or(factor)?);
        }
        Ok(settings)
    }

    /// Shoot these settings: free shots and shots at the target go into the columns of their own.
    fn shoot(self, count: usize, kind: catapult::Kind) {
        let sims = self.sims;
        let page = untrack(|| sims.page());
        let settings = match untrack(|| self.settings()) {
            Ok(settings) => settings,
            Err(factor) => {
                let words = factor_words(factor).get(page.lang);
                self.problem.set(Some(translate(&catWrong, page.lang, &[("name", words), ("range", &range_words(factor, page))])));
                return;
            }
        };
        let Some(mut game) = sims.catapult.get_untracked().filter(|game| !game.over) else { return };
        let first = game.session.shots.len() + 1;
        let before = game.session.kinds.iter().filter(|kind| **kind != catapult::Kind::Design).count();
        let distances: Vec<String> = (0..count).filter_map(|_| game.session.shoot(&settings, kind)).map(|x| page.number(x, 0)).collect();
        if distances.is_empty() {
            self.problem.set(Some(catFull.get(page.lang).to_owned()));
            return;
        }
        self.problem.set(None);
        let words = [catShotColumn, catPull, catStop, catHook, catTension, catCup, catBall, catDistance]
            .map(|words| words.get(page.lang).to_owned());
        let columns = catapult::shot_columns(&game.session, &words, [catFoam.get(page.lang), catRubber.get(page.lang)]);
        game.names = sims.write(simCatapult, game.session.seed, &columns, &game.names, before);
        self.tell(first, &distances, page);
        sims.catapult.set(Some(game));
    }

    fn tell(self, first: usize, distances: &[String], page: Page) {
        self.sims.said.set(match distances {
            [one] => translate(&catShot, page.lang, &[("n", &first.to_string()), ("distance", one)]),
            many => translate(
                &catShots,
                page.lang,
                &[("from", &first.to_string()), ("to", &(first + many.len() - 1).to_string()), ("distances", &many.join(", "))],
            ),
        });
    }

    /// The design's runs as the worksheet has them now, each with its row.
    fn runs(self, worksheet: &Worksheet) -> Result<Vec<(usize, Settings)>, DesignProblem> {
        let columns = self.design.with(|design| design.columns.clone().map(|name| name.and_then(|name| column_named(worksheet, &name))));
        if columns.iter().all(Option::is_none) {
            return Err(DesignProblem::Empty);
        }
        // A setting without a column stays as it is typed, or in the middle while that cannot be read.
        catapult::read_design(worksheet, &columns, &self.settings().unwrap_or(MIDDLE), BALLS)
    }

    fn why(self, problem: DesignProblem, page: Page) -> String {
        match problem {
            DesignProblem::Empty => catDesignEmpty.get(page.lang).to_owned(),
            DesignProblem::Cell { row, factor } => {
                let name = self.design.with(|design| design.columns[factor as usize].clone().unwrap_or_default());
                let words = if factor == Factor::Ball { catDesignBall } else { catDesignCell };
                translate(&words, page.lang, &[("row", &(row + 1).to_string()), ("name", &name), ("range", &range_words(factor, page))])
            }
        }
    }

    /// Shoot the design's next runs, their distances beside their rows.
    fn shoot_design(self, count: usize) {
        let sims = self.sims;
        let page = untrack(|| sims.page());
        let worksheet = sims.app.worksheet();
        let runs = match untrack(|| self.runs(&worksheet)) {
            Ok(runs) => runs,
            Err(problem) => return self.problem.set(Some(untrack(|| self.why(problem, page)))),
        };
        let Some(mut game) = sims.catapult.get_untracked().filter(|game| !game.over) else { return };
        let mut design = self.design.get_untracked();
        let left = runs.len().saturating_sub(design.shot);
        let take = count.min(left);
        if take == 0 {
            return;
        }
        if game.session.shots.len() + take > catapult::MOST_SHOTS {
            self.problem.set(Some(translate(&catDesignLong, page.lang, &[("runs", &runs.len().to_string())])));
            return;
        }
        self.problem.set(None);
        let mut next = (*worksheet).clone();
        let at = design.response.as_ref().and_then(|name| column_named(&next, name)).unwrap_or_else(|| {
            let at = used_column_count(&next);
            let empty = Column { name: catDistance.get(page.lang).to_owned(), kind: ColumnType::Numeric, values: Vec::new() };
            next = store_column(&next, at, empty);
            at
        });
        let first = game.session.shots.len() + 1;
        let mut distances = Vec::new();
        for (row, settings) in &runs[design.shot..design.shot + take] {
            let Some(distance) = game.session.shoot(settings, catapult::Kind::Design) else { break };
            let values = &mut next.columns[at].values;
            values.resize(values.len().max(row + 1), None);
            values[*row] = Some(Value::Number(distance));
            distances.push(page.number(distance, 0));
        }
        let name = next.columns[at].name.clone();
        sims.app.replace_worksheet(next);
        if design.response.as_ref() != Some(&name) {
            let told = |lang: Lang| {
                translate(
                    &simLog,
                    lang,
                    &[("seed", &game.session.seed.to_string()), ("what", &simCatapult.get(lang).to_lowercase()), ("names", &name)],
                )
            };
            sims.app.log_text(COMMAND, &LogText::Filled(told(Lang::En), told(Lang::Es)));
        }
        design.response = Some(name);
        design.shot += distances.len();
        self.design.set(design);
        self.tell(first, &distances, page);
        sims.catapult.set(Some(game));
    }
}

fn catapult_running(sims: Sims) -> AnyView {
    let tool = sims.tool;
    let texts = [0, 1, 2, 3, 4].map(|i| RwSignal::new(js::number_to_string(MIDDLE.get(FACTORS[i]))));
    let game = Catapulting {
        sims,
        texts,
        ball: RwSignal::new(Ball::Rubber),
        design: RwSignal::new(Design::default()),
        problem: RwSignal::new(None),
    };
    let over = Signal::derive(move || sims.catapult.with(|game| game.as_ref().is_some_and(|game| game.over)));
    // The columns named as the settings are chosen as soon as a design brings them.
    let named = Memo::new(move |_| sims.app.sheet.with(|sheet| sheet.columns.iter().map(|column| column.name.clone()).collect::<Vec<_>>()));
    Effect::new(move |_| {
        named.track();
        let own = sims.catapult.with_untracked(|game| game.as_ref().map(|game| game.names.clone()).unwrap_or_default());
        let worksheet = sims.app.worksheet();
        let columns = FACTORS.map(|factor| column_for(&worksheet, factor, &own));
        if game.design.with_untracked(|design| design.columns != columns) && columns.iter().any(Option::is_some) {
            game.design.set(Design { columns, ..Design::default() });
        }
    });
    let shown = move || {
        let page = sims.page();
        let settings = game.settings().unwrap_or(MIDDLE);
        sims.catapult.with(|game| game.as_ref().map(|game| picture(&catapult_picture(&game.session, &settings, page))))
    };
    let target = move || {
        let page = sims.page();
        sims.catapult.with(|game| {
            game.as_ref().map(|game| {
                let target = translate(&catTarget, page.lang, &[("target", &page.number(game.session.catapult.target, 0))]);
                format!("{target} {}", translate(&catCount, page.lang, &[("n", &game.session.shots.len().to_string())]))
            })
        })
    };
    let setting = move |i: usize| {
        let factor = FACTORS[i];
        let wrong = Signal::derive(move || game.setting(i).is_none());
        let label = move || sims.t(factor_words(factor))().to_owned();
        let hint = move || Some(range_words(factor, sims.page()));
        text_box(tool, label, texts[i], hint, wrong, marked(false, wrong), Some("decimal"))
    };
    let column = move |i: usize| {
        let label = move || sims.t(factor_words(FACTORS[i]))().to_owned();
        field(tool, label, None, "", move |id, _| {
            let chosen = move || game.design.with(|design| design.columns[i].clone());
            let options = move || {
                let own = sims.catapult.with(|game| game.as_ref().map(|game| game.names.clone()).unwrap_or_default());
                sims.app.sheet.with(|sheet| {
                    (0..used_column_count(sheet))
                        .filter(|&at| !own.contains(&sheet.columns[at].name) && !sheet.columns[at].name.is_empty())
                        .map(|at| {
                            let name = sheet.columns[at].name.clone();
                            let title = column_title(sheet, at);
                            let mine = name.clone();
                            view! { <option value=name prop:selected=move || chosen().as_ref() == Some(&mine)>{title}</option> }
                        })
                        .collect_view()
                })
            };
            view! {
                <select
                    id=id
                    on:change=move |event| {
                        let name = Some(event_target_value(&event)).filter(|name| !name.is_empty());
                        // Other columns are another design, shot from its first run.
                        game.design
                            .update(|design| {
                                let mut columns = design.columns.clone();
                                columns[i] = name;
                                *design = Design { columns, ..Design::default() };
                            });
                        game.problem.set(None);
                    }
                >
                    <option value="" prop:selected=move || chosen().is_none()>
                        {sims.t(catHeld)}
                    </option>
                    {options}
                </select>
            }
            .into_any()
        })
    };
    let progress = Memo::new(move |_| {
        let sheet = sims.app.sheet.get();
        let runs = game.runs(&sheet).map_or(0, |runs| runs.len());
        game.design.with(|design| (runs, runs.saturating_sub(design.shot), design.response.clone().unwrap_or_default()))
    });
    let progress_words = move || {
        let (runs, left, name) = progress.get();
        let lang = sims.app.lang.get();
        match (runs, left) {
            (0, _) => String::new(),
            (_, 0) => translate(&catDesignDone, lang, &[("runs", &runs.to_string()), ("name", &name)]),
            _ => translate(&catDesignLeft, lang, &[("runs", &runs.to_string()), ("left", &left.to_string())]),
        }
    };
    let done = move || {
        let (runs, left, _) = progress.get();
        over.get() || (runs > 0 && left == 0)
    };
    let told = move || {
        let page = sims.page();
        sims.catapult.with(|game| {
            let game = game.as_ref().filter(|game| game.over)?;
            Some(truth(sims, &catapult_debrief(&game.session, page), None))
        })
    };
    view! {
        <p>{target}</p>
        <p class="simpane__seed">
            {sims.t(simSeed)} ": " {move || sims.catapult.with(|game| game.as_ref().map(|game| game.session.seed.to_string()))}
        </p>
        {shown}
        <fieldset class="simpane__settings">
            <legend class="simpane__heading">{sims.t(catSettings)}</legend>
            {(0..5).map(setting).collect_view()}
            {radios(tool, "sim-ball", catBall, &[(Ball::Foam, ball_words(Ball::Foam)), (Ball::Rubber, ball_words(Ball::Rubber))], game.ball)}
        </fieldset>
        <div class="simpane__buttons">
            <button
                id=sims.id("shoot")
                type="button"
                class="button button--primary"
                disabled=move || over.get()
                on:click=move |_| game.shoot(1, catapult::Kind::Free)
            >
                {sims.t(catShoot)}
            </button>
            <button type="button" class="button" disabled=move || over.get() on:click=move |_| game.shoot(5, catapult::Kind::Aimed)>
                {sims.t(catAim)}
            </button>
        </div>
        {status(sims)}
        {move || game.problem.get().map(|why| view! { <p class="tool__refusal" role="alert">{why}</p> })}
        <fieldset class="simpane__settings">
            <legend class="simpane__heading">{sims.t(catDesign)}</legend>
            <p class="field__hint simpane__wide">{sims.t(catDesignHint)}</p>
            {(0..6).map(column).collect_view()}
        </fieldset>
        <p class="simpane__note">{progress_words}</p>
        <div class="simpane__buttons">
            <button type="button" class="button" disabled=done on:click=move |_| game.shoot_design(1)>
                {sims.t(catDesignNext)}
            </button>
            <button type="button" class="button" disabled=done on:click=move |_| game.shoot_design(usize::MAX)>
                {sims.t(catDesignAll)}
            </button>
        </div>
        {wrote(sims, move || sims.catapult.with(|game| game.as_ref().map(|game| game.names.clone()).unwrap_or_default()))}
        {ending(
            sims,
            over,
            move || sims.catapult.update(|game| if let Some(game) = game { game.over = true }),
            move || sims.catapult.set(None),
        )}
        {told}
        {guide(
            sims,
            &[
                (catGuide1, Some("stat.doe.factorial.create")),
                (catGuide2, None),
                (catGuide3, Some("stat.doe.factorial.analyze")),
                (catGuide4, Some("stat.regression.optimizer")),
            ],
        )}
    }
    .into_any()
}

fn column_title(worksheet: &Worksheet, at: usize) -> String {
    let column = &worksheet.columns[at];
    format!("{} {}", column_label(at, Some(column)), column.name)
}
