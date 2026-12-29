//! Data › Plant-floor data entry (P10): the entry screen, over the whole window, for a tablet or a
//! phone beside a machine. An operator types or taps readings (or a gauge types them), each goes
//! into the worksheet at once, the engine draws the last points and its alarms wait in a banner
//! until what was found or done is written beside the reading.
//!
//! What a station is and what its readings mean live elsewhere (statlab-data's and statlab-report's
//! `plant_floor`); this only shows them. Its state is the worksheet and the station, so an undo or a
//! reload leaves nothing to put right here.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use js_sys::{Array, Function, Promise};
use leptos::html;
use leptos::prelude::*;
use statlab_data::json::Js;
use statlab_data::plant_floor::{
    Entry, Found, Readings, Station, add_entry, explain, find_columns, read_station, readings, remove_last, write_station,
};
use statlab_data::regional::Decimal;
use statlab_data::worksheet::EditResult;
use statlab_report::charts::shapes::{APP_PALETTE, drawing_to_svg};
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Localized, plant_floor as pf, translate};
use statlab_report::plant_floor::chart::{Look, live_chart};
use statlab_report::plant_floor::entry::{Doubt, Refusal, doubt, read_pasted, read_size, read_value, refusal};
use statlab_report::plant_floor::live::{
    Alarm, Live, Signal as Reason, command, new_limits, new_since, output_settings, question, read, settle, spec_alarms, take_limits,
};
use statlab_report::plant_floor::words::{limits_words, next_words, shown, signal_words, state_words, with_unit};
use statlab_report::scripts::analyses::analysis_run;
use wasm_bindgen::prelude::*;

use super::app::App;
use super::dialog::{Content, show};
use super::get;
use super::tools::shows;

/// The entry screen's kind among the app's dialogs.
pub(crate) const KIND: &str = "floor";

pub(crate) use super::plant_floor_setup::set_up;

/// The station of a project just opened: its screen closed, whatever it was when it was saved.
pub(crate) fn at_rest(station: &Js) -> Js {
    read_station(station).map_or(Js::Null, |station| write_station(&Station { running: false, ..station }))
}

/// Come back to the entry screen when the page closed with it open.
pub(crate) fn resume(app: App) {
    if read_station(&app.plant_floor()).is_some_and(|station| station.running) {
        super::skip_welcome();
        open(app);
    }
}

/// How soon after a reading an Enter with nothing typed is the same one still, in milliseconds.
const SAME_ENTER: f64 = 1000.0;

/// What the screen last said, and whether it is a problem.
#[derive(Clone, PartialEq, Default)]
struct Said {
    words: String,
    problem: bool,
}

/// A reading held until someone says whether it is right.
#[derive(Clone, PartialEq)]
struct Held {
    value: f64,
    doubt: Doubt,
}

/// The entry screen.
#[derive(Clone, Copy)]
struct Floor {
    app: App,
    station: Memo<Option<Station>>,
    /// The readings as they are; the names of the columns that are gone.
    readings: RwSignal<Arc<Readings>>,
    gone: RwSignal<Option<String>>,
    live: RwSignal<Option<Live>>,
    alarms: RwSignal<Vec<Alarm>>,
    /// Why the engine could not answer.
    failed: RwSignal<Option<String>>,
    /// Which question to the engine is the latest.
    asked: StoredValue<u32>,
    typed: RwSignal<String>,
    size: RwSignal<String>,
    fields: StoredValue<Vec<RwSignal<String>>>,
    /// The first of the station's waiting entries, until someone says whether it is right.
    held: Memo<Option<Held>>,
    said: RwSignal<Said>,
    /// When a reading was last taken, in milliseconds.
    taken: StoredValue<f64>,
    sound: RwSignal<bool>,
    audio: StoredValue<Option<web_sys::AudioContext>, LocalStorage>,
    input: NodeRef<html::Input>,
}

impl Floor {
    fn t(self, words: Localized) -> impl Fn() -> &'static str + Copy + Send + Sync + 'static {
        self.app.t(words)
    }

    /// Words with their values, following the language.
    fn say(self, words: Localized, vars: &[(&str, &str)]) -> String {
        translate(&words, self.app.lang.get(), vars)
    }

    /// Say something once, in the language now.
    fn tell(self, words: Localized, vars: &[(&str, &str)], problem: bool) {
        self.said.set(Said { words: translate(&words, self.app.lang.get_untracked(), vars), problem });
    }

    fn found(self) -> Option<(Station, Found)> {
        let station = self.station.get_untracked()?;
        let found = find_columns(&self.app.worksheet(), &station).ok()?;
        Some((station, found))
    }

    fn unit(self, value: f64) -> String {
        self.station
            .with_untracked(|station| station.as_ref().map(|station| with_unit(station, value, self.app.regional.get_untracked())))
            .unwrap_or_default()
    }

    /// Work out again what the worksheet and the station say, whenever either changes.
    fn follow(self) {
        let Some(station) = self.station.get() else { return };
        let sheet = self.app.sheet.get();
        let found = match find_columns(&sheet, &station) {
            Ok(found) => found,
            Err(names) => {
                self.gone.set(Some(names.join(", ")));
                return;
            }
        };
        self.gone.set(None);
        let now = readings(&sheet, &found);
        // An undo, here or in the worksheet, may have taken readings the limits came from.
        let mut settled = station.clone();
        if settle(&mut settled, &now) {
            self.app.set_plant_floor(write_station(&settled), true);
            return;
        }
        self.readings.set(Arc::new(now.clone()));
        let Some(serial) = self.asked.try_update_value(|asked| {
            *asked += 1;
            *asked
        }) else {
            return;
        };
        let Some(asked) = question(&station, &now) else {
            self.live.set(None);
            self.failed.set(None);
            self.raise(spec_alarms(&station, &now));
            return;
        };
        let engine = self.app.env.with_value(|env| env.engine.clone());
        engine.run_rust(&asked.command, &asked.input, move |answer| {
            // Closed, or overtaken by another reading.
            if self.asked.try_get_value() != Some(serial) {
                return;
            }
            let answer = match answer {
                Ok(answer) => answer,
                Err(error) => {
                    self.failed.set(Some(error.message));
                    self.live.set(None);
                    self.raise(spec_alarms(&station, &now));
                    return;
                }
            };
            self.failed.set(None);
            if let Some(limits) = new_limits(&station, &now, &answer) {
                let mut held = station.clone();
                take_limits(&mut held, limits);
                self.app.set_plant_floor(write_station(&held), true);
                return;
            }
            if let Some(live) = read(&station, &now, &answer) {
                self.raise(live.alarms.clone());
                self.live.set(Some(live));
            }
        });
    }

    /// Show these alarms, with a sound for one that was not there.
    fn raise(self, alarms: Vec<Alarm>) {
        if self.alarms.with_untracked(|before| new_since(&alarms, before)) {
            self.beep();
            let navigator = window().navigator();
            if let Ok(vibrate) = get(&navigator, "vibrate").dyn_into::<Function>() {
                let pattern = Array::of5(&300.into(), &120.into(), &300.into(), &120.into(), &600.into());
                _ = vibrate.call1(&navigator, &pattern);
            }
        }
        if self.alarms.with_untracked(|before| *before != alarms) {
            self.alarms.set(alarms);
        }
    }

    /// Three rising tones, when the sound is on.
    fn beep(self) {
        if !self.sound.get_untracked() {
            return;
        }
        let play = |context: &web_sys::AudioContext| -> Result<(), JsValue> {
            _ = context.resume()?;
            for (k, pitch) in [660.0, 880.0, 1100.0].into_iter().enumerate() {
                let tone = context.create_oscillator()?;
                let volume = context.create_gain()?;
                let at = context.current_time() + 0.25 * k as f64;
                tone.frequency().set_value(pitch);
                // Faded in and out, so that no tone clicks.
                volume.gain().set_value_at_time(0.0001, at)?;
                volume.gain().exponential_ramp_to_value_at_time(0.5, at + 0.02)?;
                volume.gain().exponential_ramp_to_value_at_time(0.0001, at + 0.2)?;
                tone.connect_with_audio_node(&volume)?;
                volume.connect_with_audio_node(&context.destination())?;
                tone.start_with_when(at)?;
                tone.stop_with_when(at + 0.22)?;
            }
            Ok(())
        };
        self.audio.with_value(|audio| _ = audio.as_ref().map(play));
    }

    /// Browsers let a page make a sound only from a touch or a key: turning it on plays it once.
    fn toggle_sound(self) {
        let on = !self.sound.get_untracked();
        if on && self.audio.with_value(Option::is_none) {
            self.audio.set_value(web_sys::AudioContext::new().ok());
        }
        self.sound.set(on);
        self.beep();
        self.back();
    }

    /// Back to the reading's field, ready for the next one.
    fn back(self) {
        if let Some(input) = self.input.get_untracked() {
            _ = input.focus();
        }
    }

    // ---- Entries --------------------------------------------------------------------------------

    /// The number inspected, for the charts that need one.
    fn inspected(self, station: &Station) -> Option<f64> {
        station.sized().then(|| read_size(station, &self.size.get_untracked())).flatten()
    }

    /// Why these cannot be written, said; whether they can.
    fn fit(self, station: &Station, values: &[f64]) -> bool {
        let size = self.inspected(station);
        let Some((value, why)) = values.iter().find_map(|&value| refusal(station, value, size).map(|why| (value, why))) else {
            return true;
        };
        let value = self.unit(value);
        match why {
            Refusal::NotACount => self.tell(pf::notACount, &[], true),
            Refusal::MoreThanInspected => self.tell(pf::moreThanInspected, &[("value", &value)], true),
            Refusal::BadSize => self.tell(pf::badInspectedNow, &[], true),
        }
        false
    }

    /// The form's Enter, from a key, a gauge or the button.
    fn submit(self) {
        let Some((station, _)) = self.found() else { return };
        let typed = self.typed.get_untracked();
        let text = typed.trim();
        // A gauge may end its reading with two line ends, and a finger may press twice: neither is
        // another reading, nor a sample with none.
        if text.is_empty() {
            if station.counts() && js_sys::Date::now() - self.taken.get_value() > SAME_ENTER {
                self.tell(pf::noneTyped, &[], true);
            }
            return;
        }
        let Some(value) = read_value(&station, text) else {
            if station.counts() {
                self.tell(pf::notACount, &[], true)
            } else {
                self.tell(pf::notANumber, &[("text", text)], true)
            }
            // The next key, or the next reading of a gauge, takes its place.
            if let Some(input) = self.input.get_untracked() {
                input.select();
            }
            return;
        };
        if self.fit(&station, &[value]) {
            self.typed.set(String::new());
            self.take(vec![value]);
        }
    }

    /// Write readings, up to one nobody would expect; while one is held, all of them wait behind it.
    fn take(self, values: Vec<f64>) {
        let Some((station, found)) = self.found() else { return };
        self.taken.set_value(js_sys::Date::now());
        let size = self.inspected(&station);
        let fields: Vec<String> = self.fields.with_value(|fields| fields.iter().map(|field| field.get_untracked()).collect());
        let entries = values.iter().map(|&value| Entry { time: wall_clock(), value, size, fields: fields.clone() });
        let waiting: Vec<Entry> = station.waiting.iter().cloned().chain(entries).collect();
        // The next sample is of the usual size unless the operator says so again.
        if station.sized() {
            self.size.set(shown(&station, station.size, self.app.regional.get_untracked()));
        }
        let Some(held) = station.waiting.first().map(|entry| self.unit(entry.value)) else {
            return self.write(&station, &found, waiting, false);
        };
        self.keep(&station, waiting);
        match values[..] {
            [value] => self.tell(pf::doubtLater, &[("value", &self.unit(value)), ("held", &held)], true),
            _ => self.tell(pf::doubtLaterMany, &[("n", &values.len().to_string()), ("held", &held)], true),
        }
    }

    /// Keep these entries with the station, where autosave has them.
    fn keep(self, station: &Station, waiting: Vec<Entry>) {
        if station.waiting != waiting {
            self.app.set_plant_floor(write_station(&Station { waiting, ..station.clone() }), true);
        }
    }

    /// Write these entries, up to one nobody would expect (the first is `sure`), as one step of the
    /// worksheet's undo; the rest wait.
    fn write(self, station: &Station, found: &Found, entries: Vec<Entry>, mut sure: bool) {
        let mut sheet = (*self.app.worksheet()).clone();
        let mut written = 0;
        for entry in &entries {
            if !std::mem::take(&mut sure) && doubt(station, &readings(&sheet, found), entry.value, entry.size).is_some() {
                break;
            }
            sheet = add_entry(&sheet, found, entry).0;
            written += 1;
        }
        if written > 0 {
            self.app.edit(|_| EditResult { worksheet: sheet, conversions: vec![], error: None });
            match written {
                1 => self.tell(pf::written, &[("value", &self.unit(entries[0].value))], false),
                n => self.tell(pf::writtenMany, &[("n", &n.to_string())], false),
            }
        }
        self.keep(station, entries[written..].to_vec());
    }

    /// The answer about the reading held: write this instead, or nothing.
    fn settle_doubt(self, value: Option<f64>) {
        let Some((station, found)) = self.found() else { return };
        let mut entries = station.waiting.clone();
        if entries.is_empty() {
            return;
        }
        match value {
            Some(value) => entries[0].value = value,
            None => {
                let left = entries.remove(0);
                self.tell(pf::leftOut, &[("value", &self.unit(left.value))], false);
            }
        }
        self.write(&station, &found, entries, value.is_some());
        self.back();
    }

    /// Whether the screen can be left: not while a reading waits for an answer, unless its columns
    /// are gone and none can be written (it then waits with the station).
    fn can_leave(self) -> bool {
        let Some((station, _)) = self.found() else { return true };
        let Some(first) = station.waiting.first() else { return true };
        self.tell(pf::doubtLeaving, &[("held", &self.unit(first.value))], true);
        false
    }

    fn undo(self) {
        let Some((station, found)) = self.found() else { return };
        let sheet = self.app.worksheet();
        let Some((after, row)) = remove_last(&sheet, &station, &found) else { return };
        let value = readings(&sheet, &found).values.get(row).copied().flatten();
        self.app.edit(|_| EditResult { worksheet: after, conversions: vec![], error: None });
        self.tell(pf::undone, &[("value", &value.map(|value| self.unit(value)).unwrap_or_default())], false);
        self.back();
    }

    /// A pasted block: every line a reading, or none of them.
    fn paste(self, event: &web_sys::Event) {
        let on_field = event.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()).is_some_and(|target| {
            target.matches("input, textarea").unwrap_or(false)
                && self.input.get_untracked().is_none_or(|input| *AsRef::<web_sys::Element>::as_ref(&input) != target)
        });
        let Some((station, _)) = self.found().filter(|_| !on_field) else { return };
        let data = get(event, "clipboardData").dyn_into::<web_sys::DataTransfer>().ok();
        let Some(text) = data.and_then(|data| data.get_data("text").ok()).filter(|text| !text.trim().is_empty()) else { return };
        event.prevent_default();
        let values = if station.counts() {
            let pieces = text.split(['\n', '\r', '\t', ';', ' ']).filter(|piece| !piece.is_empty());
            pieces.map(|piece| read_value(&station, piece).ok_or_else(|| piece.chars().take(40).collect())).collect()
        } else {
            read_pasted(&text)
        };
        match values {
            Err(text) => self.tell(pf::notANumber, &[("text", &text)], true),
            Ok(values) if self.fit(&station, &values) => self.take(values),
            Ok(_) => {}
        }
        self.back();
    }

    /// A key outside the reading's field: what a gauge types goes there wherever the focus is.
    fn key(self, event: &web_sys::KeyboardEvent) {
        if event.key() == "Enter" && event.repeat() {
            // A finger left on Enter writes one reading, not ten.
            event.prevent_default();
            return;
        }
        if event.ctrl_key() || event.meta_key() || event.alt_key() {
            return;
        }
        let in_text = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|target| target.matches("input, textarea").unwrap_or(false));
        let key = event.key();
        if !in_text && key.len() == 1 && key.starts_with(|c: char| c.is_ascii_digit() || ".,-+".contains(c)) {
            self.back();
        }
    }

    // ---- The keypad -----------------------------------------------------------------------------

    fn tap(self, key: char) {
        self.typed.update(|typed| match key {
            '⌫' => _ = typed.pop(),
            '±' => match typed.strip_prefix('-') {
                Some(rest) => *typed = rest.to_owned(),
                None => typed.insert(0, '-'),
            },
            '.' | ',' => {
                if !typed.contains(['.', ',']) {
                    typed.push(key);
                }
            }
            digit => typed.push(digit),
        });
    }

    /// One more or one fewer of what is counted.
    fn step(self, by: f64) {
        let now = self.typed.with_untracked(|typed| typed.trim().parse::<u32>().unwrap_or(0));
        self.typed.set((f64::from(now) + by).max(0.0).to_string());
    }

    // ---- Alarms ---------------------------------------------------------------------------------

    /// The oldest alarm that waits, and how many do.
    fn waiting(self) -> Option<(Alarm, usize)> {
        self.alarms.with(|alarms| {
            let mut waiting = alarms.iter().filter(|alarm| !alarm.explained);
            let first = waiting.next()?.clone();
            Some((first, waiting.count() + 1))
        })
    }

    fn answer(self, row: usize, cause: &str, action: &str) -> bool {
        if cause.trim().is_empty() && action.trim().is_empty() {
            self.tell(pf::alarmNeeds, &[], true);
            return false;
        }
        let Some((_, found)) = self.found() else { return false };
        self.app.edit(|sheet| EditResult { worksheet: explain(sheet, &found, row, cause, action), conversions: vec![], error: None });
        self.tell(pf::alarmSaved, &[], false);
        self.back();
        true
    }

    // ---- Leaving --------------------------------------------------------------------------------

    /// The station's chart as an ordinary result.
    fn send(self) {
        let Some((station, found)) = self.found() else { return };
        let app = self.app;
        let id = command(&station);
        let natural = super::sheet::natural_order();
        match analysis_run(&id, &app.worksheet(), &output_settings(&station, &found), app.regional.get_untracked(), &natural) {
            Ok(run) => {
                app.run_analysis(&id, run);
                self.tell(pf::chartSent, &[], false);
            }
            Err(error) => {
                let why = engine_error(&error, app.lang.get_untracked());
                self.tell(pf::engineFailed, &[("why", &why)], true);
            }
        }
        self.back();
    }
}

fn leave(floor: Floor) {
    if floor.can_leave() {
        exit(floor.app);
    }
}

fn exit(app: App) {
    if let Some(station) = read_station(&app.plant_floor()) {
        app.set_plant_floor(write_station(&Station { running: false, ..station }), false);
    }
    app.close(KIND);
}

/// The time on the wall, as a date column keeps it: to the second, as if it were UTC.
fn wall_clock() -> f64 {
    let now = js_sys::Date::new_0();
    ((now.get_time() - now.get_timezone_offset() * 60_000.0) / 1000.0).floor() * 1000.0
}

/// Open the entry screen of the project's station.
pub(crate) fn open(app: App) {
    let Some(first) = read_station(&app.plant_floor()) else { return };
    let owner = app.new_owner();
    let station = owner.with(|| Memo::new(move |_| app.output.with(|output| read_station(&output.plant_floor))));
    let held = move |_: Option<&Option<Held>>| {
        let station = station.get()?;
        let first = station.waiting.first()?;
        let sheet = app.sheet.get();
        let found = find_columns(&sheet, &station).ok()?;
        // Held already, it is asked about whatever its neighbours have become.
        let doubt = doubt(&station, &readings(&sheet, &found), first.value, first.size).unwrap_or(Doubt { instead: None });
        Some(Held { value: first.value, doubt })
    };
    let floor = owner.with(|| Floor {
        app,
        station,
        readings: RwSignal::new(Arc::new(Readings::default())),
        gone: RwSignal::new(None),
        live: RwSignal::new(None),
        alarms: RwSignal::new(Vec::new()),
        failed: RwSignal::new(None),
        asked: StoredValue::new(0),
        typed: RwSignal::new(String::new()),
        size: RwSignal::new(if first.sized() { shown(&first, first.size, app.regional.get_untracked()) } else { String::new() }),
        fields: StoredValue::new(first.fields.iter().map(|_| RwSignal::new(String::new())).collect()),
        held: Memo::new(held),
        said: RwSignal::new(Said::default()),
        taken: StoredValue::new(f64::NEG_INFINITY),
        sound: RwSignal::new(false),
        audio: StoredValue::new_local(None),
        input: NodeRef::new(),
    });
    owner.with(|| {
        Effect::new(move |_| floor.follow());
        // Both go with the screen.
        _ = StoredValue::new_local(Awake::new());
        on_cleanup(move || {
            if let Some(Some(audio)) = floor.audio.try_update_value(Option::take) {
                _ = audio.close();
            }
        });
    });
    let title = if first.unit.is_empty() { first.measure.clone() } else { format!("{} ({})", first.measure, first.unit) };
    show(
        app,
        KIND,
        owner,
        Content {
            title: Box::new(move || title.clone()),
            class: "dialog--floor",
            focus_field: true,
            body: Box::new(move || body(floor, &first).into_any()),
            footer: Some(Box::new(move || footer(floor).into_any())),
            on_close: Rc::new(move || leave(floor)),
        },
    );
}

fn footer(floor: Floor) -> impl IntoView {
    let app = floor.app;
    let sound = move || floor.t(if floor.sound.get() { pf::soundOn } else { pf::soundOff })();
    let empty = move || floor.readings.with(|readings| readings.rows() == 0) || floor.gone.get().is_some();
    view! {
        <button type="button" class="button floor__sound" on:click=move |_| floor.toggle_sound()>
            {sound}
        </button>
        <button type="button" class="button" disabled=empty on:click=move |_| floor.send()>
            {floor.t(pf::sendChart)}
        </button>
        // Over this screen, so that Cancel comes back to it; a new setup opens it again.
        <button type="button" class="button" on:click=move |_| {
            if floor.can_leave() {
                set_up(app);
            }
        }>
            {floor.t(pf::changeSetup)}
        </button>
        <button type="button" class="button" on:click=move |_| leave(floor)>
            {floor.t(pf::exit)}
        </button>
    }
}

fn body(floor: Floor, station: &Station) -> impl IntoView {
    let entry = entry_form(floor, station).into_any();
    let picks = (station.causes.clone(), station.actions.clone());
    view! {
        <div class="floor" on:keydown=move |event| floor.key(&event) on:paste=move |event| floor.paste(&event)>
            {alarm_banner(floor, picks)}
            {move || {
                floor
                    .gone
                    .get()
                    .map(|names| view! { <p class="floor__gone" role="alert">{move || floor.say(pf::columnsGone, &[("names", &names)])}</p> })
            }}
            <div class="floor__main">{chart_view(floor)} {entry}</div>
        </div>
    }
}

/// The alarms' banner: what happened and what it means, in words, then the answer.
fn alarm_banner(floor: Floor, (causes, actions): (Vec<String>, Vec<String>)) -> impl IntoView {
    let app = floor.app;
    let waiting = Memo::new(move |_| floor.waiting());
    let open = RwSignal::new(false);
    let (cause, action) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    // Another alarm starts with a blank answer.
    let row = Memo::new(move |_| waiting.with(|waiting| waiting.as_ref().map(|(alarm, _)| alarm.row)));
    Effect::new(move |_| {
        row.track();
        cause.set(String::new());
        action.set(String::new());
        open.set(false);
    });
    // Kept while they stay the same, so that a screen reader is not told them again at each reading.
    let texts = Memo::new(move |_| {
        let (alarm, count) = waiting.get()?;
        let station = floor.station.get()?;
        let (lang, regional) = (app.lang.get(), app.regional.get());
        let signals = floor.readings.with(|readings| {
            let words = alarm.signals.iter().map(|signal| {
                // What a customer would refuse is said apart from what the process does.
                let spec = matches!(signal, Reason::OutOfSpec { .. });
                let kind = if spec { pf::alarmSpec } else { pf::alarmChart }.get(lang);
                let (title, why) = signal_words(signal, &alarm, &station, readings, regional, lang);
                (kind, title, why)
            });
            words.collect::<Vec<_>>()
        });
        let place = (count > 1).then(|| format!(" {}", floor.say(pf::alarmOf, &[("k", "1"), ("n", &count.to_string())])));
        Some((format!("{}{}", pf::alarmTitle.get(lang), place.unwrap_or_default()), signals))
    });
    let words = move || {
        let (title, signals) = texts.get()?;
        let signals = signals.into_iter().map(|(kind, title, why)| {
            view! {
                <div class="floor__signal">
                    <p class="floor__what">
                        <span class="floor__kind">{kind}</span>
                        " "
                        <strong>{title}</strong>
                    </p>
                    <p class="floor__why">{why}</p>
                </div>
            }
        });
        Some(view! {
            <p class="floor__alarm-title">
                <span aria-hidden="true">"⚠ "</span>
                {title}
            </p>
            <div class="floor__signals">{signals.collect_view()}</div>
        })
    };
    let causes = StoredValue::new(causes);
    let actions = StoredValue::new(actions);
    let picks = move |label: Localized, list: StoredValue<Vec<String>>, text: RwSignal<String>, id: &'static str| {
        let chips = list.get_value().into_iter().map(|choice| {
            let own = choice.clone();
            let chosen = move || text.with(|text| *text == own);
            let pressed = chosen.clone();
            let click = choice.clone();
            view! {
                <button
                    type="button"
                    class="floor__pick"
                    class:floor__pick--on=chosen
                    aria-pressed=move || if pressed() { "true" } else { "false" }
                    on:click=move |_| text.update(|text| *text = if *text == click { String::new() } else { click.clone() })
                >
                    {choice}
                </button>
            }
        });
        view! {
            <fieldset class="floor__question">
                <legend>{floor.t(label)}</legend>
                <div class="floor__picks">{chips.collect_view()}</div>
                <label for=id class="floor__own">{floor.t(pf::alarmOther)}</label>
                <input
                    id=id
                    type="text"
                    maxlength="200"
                    autocomplete="off"
                    use:shows=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                />
            </fieldset>
        }
    };
    let save = move || {
        if let Some(row) = row.get_untracked() {
            floor.answer(row, &cause.get_untracked(), &action.get_untracked());
        }
    };
    let answer = move || {
        row.get()?;
        if !open.get() {
            return Some(
                view! {
                    <button type="button" class="button floor__answer-button" aria-expanded="false" on:click=move |_| open.set(true)>
                        {floor.t(pf::alarmAnswer)}
                    </button>
                }
                .into_any(),
            );
        }
        Some(
            view! {
                <form
                    class="floor__answer"
                    on:submit=move |event| {
                        event.prevent_default();
                        save();
                    }
                >
                    {picks(pf::alarmFound, causes, cause, "floor-found")}
                    {picks(pf::alarmDone, actions, action, "floor-done")}
                    <button type="submit" class="button floor__answer-button">{floor.t(pf::alarmSave)}</button>
                </form>
            }
            .into_any(),
        )
    };
    view! {
        <section class="floor__alarm" class:floor__alarm--on=move || row.get().is_some() class:floor__alarm--open=move || open.get() aria-label=floor.t(pf::alarmTitle)>
            <div role="alert">{words}</div>
            {answer}
        </section>
    }
}

/// A ResizeObserver and what it calls.
type Observer = (web_sys::ResizeObserver, Closure<dyn FnMut(Array)>);

/// The last value, the chart, what its marks mean and where its lines come from.
fn chart_view(floor: Floor) -> impl IntoView {
    let app = floor.app;
    // The room there is for the chart, now and whenever it changes.
    let room = RwSignal::new((0.0, 0.0));
    let frame = NodeRef::<html::Div>::new();
    let measure = move || {
        let Some(frame) = frame.get_untracked() else { return };
        let now = (f64::from(frame.client_width()), f64::from(frame.client_height()));
        if room.get_untracked() != now {
            room.set(now);
        }
    };
    let observer: StoredValue<Option<Observer>, LocalStorage> = StoredValue::new_local(None);
    frame.on_load(move |frame| {
        measure();
        let changed = Closure::<dyn FnMut(Array)>::new(move |_| measure());
        if let Ok(resize) = web_sys::ResizeObserver::new(changed.as_ref().unchecked_ref()) {
            resize.observe(&frame);
            observer.set_value(Some((resize, changed)));
        }
    });
    on_cleanup(move || {
        if let Some(Some((resize, _))) = observer.try_update_value(Option::take) {
            resize.disconnect();
        }
    });

    let last = move || {
        let value = floor.readings.with(|readings| readings.values.iter().rev().find_map(|value| *value))?;
        let shown = floor.station.with(|station| station.as_ref().map(|station| with_unit(station, value, app.regional.get())))?;
        Some(view! { <span class="floor__label">{floor.t(pf::lastValue)}</span> " " <strong>{shown}</strong> })
    };
    let state = move || {
        if let Some(why) = floor.failed.get() {
            return floor.say(pf::engineFailed, &[("why", &engine_error(&why, app.lang.get()))]);
        }
        let empty = || {
            // Pre-Control starts with parts to qualify, before there is anything to ask the engine.
            let zones = floor.station.with(|station| station.as_ref().is_some_and(|station| station.chart == "pre-control"));
            if zones { floor.say(pf::pcQualify, &[("k", "0")]) } else { String::new() }
        };
        floor.live.with(|live| live.as_ref().map(|live| state_words(live, app.lang.get()))).unwrap_or_else(empty)
    };
    let drawn = Memo::new(move |_| {
        let (width, height) = room.get();
        if width < 100.0 || height < 80.0 {
            return None;
        }
        let look = Look {
            width,
            height,
            font: (width / 45.0).clamp(12.0, 22.0).min(height / 16.0).max(11.0),
            last: if width < 520.0 {
                25
            } else if width < 1000.0 {
                35
            } else {
                50
            },
        };
        let station = floor.station.get()?;
        let readings = floor.readings.get();
        floor.live.with(|live| {
            let (drawing, marks) = live_chart(&station, &readings, live.as_ref()?, look, app.regional.get(), app.lang.get())?;
            // drawing_to_svg escapes every piece of text it writes.
            Some((drawing_to_svg(&drawing, &APP_PALETTE), marks))
        })
    });
    let picture = move || match drawn.get() {
        Some((svg, _)) => view! { <div class="floor__picture" inner_html=svg></div> }.into_any(),
        None => view! { <p class="floor__empty">{floor.t(pf::chartEmpty)}</p> }.into_any(),
    };
    let key = move || {
        let (_, marks) = drawn.get()?;
        let of = |shown: bool, words: Localized| shown.then(|| view! { <span>{floor.t(words)}</span> });
        Some(view! { {of(marks.alarm, pf::keyAlarm)} {of(marks.explained, pf::keyExplained)} {of(marks.spec, pf::keySpec)} })
    };
    let lines = move || {
        let station = floor.station.get()?;
        let readings = floor.readings.get();
        floor.live.with(|live| limits_words(&station, &readings, live.as_ref(), app.lang.get()))
    };
    view! {
        <section class="floor__view" aria-label=floor.t(pf::alarmChart)>
            <p class="floor__now">
                <span class="floor__last">{last}</span>
                <span class="floor__state">{state}</span>
            </p>
            <div class="floor__chart" node_ref=frame>{picture}</div>
            <p class="floor__key">{key}</p>
            <p class="floor__lines">{lines}</p>
        </section>
    }
}

/// The reading's field with its keypad, the station's other fields, and what was last done.
fn entry_form(floor: Floor, station: &Station) -> impl IntoView {
    let app = floor.app;
    let counts = station.counts();
    let mark = if app.regional.get_untracked().decimal == Decimal::Comma { ',' } else { '.' };
    let label = match station.chart.as_str() {
        "p" | "np" => pf::enterDefectives,
        "c" | "u" => pf::enterDefects,
        _ => pf::enterReading,
    };
    let next = move || {
        let station = floor.station.get()?;
        Some(floor.readings.with(|readings| next_words(&station, readings, app.lang.get())))
    };
    // A button of the keypad leaves the focus where it was: in the field, for a gauge.
    let key = move |face: String, name: Option<Localized>, class: &'static str, press: Rc<dyn Fn()>| {
        view! {
            <button
                type="button"
                class=format!("floor__key-button {class}")
                aria-label=name.map(|name| floor.t(name))
                on:mousedown=move |event| event.prevent_default()
                on:click=move |_| press()
            >
                {face}
            </button>
        }
        .into_any()
    };
    let tap = move |face: char, name: Option<Localized>, class: &'static str| {
        key(face.to_string(), name, class, Rc::new(move || floor.tap(face)))
    };
    let digits = move |row: [char; 3]| row.into_iter().map(|digit| tap(digit, None, "")).collect_view();
    let keypad = view! {
        <div class="floor__keypad" class:floor__keypad--counts=counts role="group" aria-label=floor.t(pf::keypad)>
            {digits(['7', '8', '9'])}
            {tap('⌫', Some(pf::keyDelete), "floor__key-button--aside")}
            {digits(['4', '5', '6'])}
            {if counts {
                key("−".to_owned(), Some(pf::keyMinus), "floor__key-button--aside", Rc::new(move || floor.step(-1.0)))
            } else {
                tap('±', Some(pf::keySign), "floor__key-button--aside")
            }}
            {digits(['1', '2', '3'])}
            <button type="submit" class="floor__key-button floor__key-button--enter" on:mousedown=move |event| event.prevent_default()>
                {floor.t(pf::enterButton)}
            </button>
            {tap('0', None, "floor__key-button--zero")}
            {if counts {
                key("+".to_owned(), Some(pf::keyPlus), "floor__key-button--aside", Rc::new(move || floor.step(1.0)))
            } else {
                tap(mark, Some(pf::keyMark), "")
            }}
        </div>
    };
    let size = station.sized().then(|| {
        let id = "floor-size";
        view! {
            <div class="floor__field">
                <label for=id>{floor.t(pf::enterInspected)}</label>
                <input
                    id=id
                    type="text"
                    inputmode=if station.chart == "u" { "decimal" } else { "numeric" }
                    autocomplete="off"
                    use:shows=move || floor.size.get()
                    on:input=move |event| floor.size.set(event_target_value(&event))
                />
            </div>
        }
    });
    let others = station.fields.iter().enumerate().map(|(k, field)| {
        let id = format!("floor-field-{k}");
        let text = floor.fields.with_value(|fields| fields[k]);
        let control = if field.choices.is_empty() {
            view! {
                <input
                    id=id.clone()
                    type="text"
                    maxlength="200"
                    autocomplete="off"
                    use:shows=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                />
            }
            .into_any()
        } else {
            let options =
                field.choices.iter().map(|choice| view! { <option value=choice.clone()>{choice.clone()}</option> }).collect_view();
            view! {
                <select
                    id=id.clone()
                    on:change=move |event| {
                        text.set(event_target_value(&event));
                        floor.back();
                    }
                >
                    <option value="">{floor.t(pf::pickOne)}</option>
                    {options}
                </select>
            }
            .into_any()
        };
        view! {
            <div class="floor__field">
                <label for=id>{field.name.clone()}</label>
                {control}
            </div>
        }
    });
    let others = others.collect_view();
    let held = move || {
        let held = floor.held.get()?;
        let value = floor.unit(held.value);
        let behind = floor.station.with(|station| station.as_ref().map_or(0, |station| station.waiting.len().saturating_sub(1)));
        let instead = held.doubt.instead.map(|instead| {
            let words = floor.say(pf::doubtInstead, &[("value", &floor.unit(instead))]);
            view! {
                <button type="button" class="button button--primary" on:click=move |_| floor.settle_doubt(Some(instead))>
                    {words}
                </button>
            }
        });
        Some(view! {
            <div class="floor__doubt" role="alert">
                <p>
                    <strong>{floor.say(pf::doubtTitle, &[("value", &value)])}</strong>
                    " "
                    {floor.t(pf::doubtWhy)}
                    {(behind > 0).then(|| format!(" {}", floor.say(pf::doubtHeld, &[("n", &behind.to_string())])))}
                </p>
                <div class="floor__doubt-buttons">
                    {instead}
                    <button type="button" class="button" on:click=move |_| floor.settle_doubt(Some(held.value))>
                        {floor.say(pf::doubtYes, &[("value", &value)])}
                    </button>
                    <button type="button" class="button" on:click=move |_| floor.settle_doubt(None)>
                        {floor.t(pf::doubtNo)}
                    </button>
                </div>
            </div>
        })
    };
    let nothing = move || {
        let start = floor.station.with(|station| station.as_ref().map_or(0, |station| station.start));
        floor.readings.with(|readings| readings.rows() <= start)
    };
    view! {
        <form
            class="floor__entry"
            on:submit=move |event| {
                event.prevent_default();
                floor.submit();
            }
        >
            <p id="floor-next" class="floor__next">{next}</p>
            <div class="floor__value">
                <label for="floor-value">{floor.t(label)}</label>
                <input
                    id="floor-value"
                    node_ref=floor.input
                    data-autofocus="true"
                    type="text"
                    // The keypad beside it is the keyboard; a gauge or a real one still types here.
                    inputmode="none"
                    enterkeyhint="enter"
                    autocomplete="off"
                    aria-describedby="floor-next floor-hint"
                    disabled=move || floor.gone.get().is_some()
                    use:shows=move || floor.typed.get()
                    on:input=move |event| floor.typed.set(event_target_value(&event))
                />
            </div>
            {held}
            <p class="floor__said" class:floor__said--problem=move || floor.said.with(|said| said.problem) role="status">
                {move || floor.said.with(|said| said.words.clone())}
            </p>
            {keypad}
            {size}
            {others}
            <button type="button" class="button floor__undo" disabled=nothing on:click=move |_| floor.undo()>
                {floor.t(pf::undoLast)}
            </button>
            <p id="floor-hint" class="floor__hint">{(!counts).then(|| floor.t(pf::enterHint))}</p>
        </form>
    }
}

// ---- Keeping the screen awake --------------------------------------------------------------------

/// A screen wake lock while the entry screen is open, where the browser has one (it is taken back
/// whenever the page is hidden, so it is asked for again when the page shows).
struct Awake {
    lock: Rc<RefCell<JsValue>>,
    closed: Rc<Cell<bool>>,
    shown: Closure<dyn Fn()>,
}

impl Awake {
    fn new() -> Awake {
        let lock = Rc::new(RefCell::new(JsValue::NULL));
        let closed = Rc::new(Cell::new(false));
        let ask = {
            let (lock, closed) = (Rc::clone(&lock), Rc::clone(&closed));
            move || {
                if document().visibility_state() != web_sys::VisibilityState::Visible {
                    return;
                }
                let wake = get(&window().navigator(), "wakeLock");
                let Ok(request) = get(&wake, "request").dyn_into::<Function>() else { return };
                let Some(promise) = request.call1(&wake, &"screen".into()).ok().and_then(|promise| promise.dyn_into::<Promise>().ok())
                else {
                    return;
                };
                let (lock, closed) = (Rc::clone(&lock), Rc::clone(&closed));
                wasm_bindgen_futures::spawn_local(async move {
                    // Refused when the battery is low, say: the screen then sleeps as it always did.
                    let Ok(given) = wasm_bindgen_futures::JsFuture::from(promise).await else { return };
                    if closed.get() {
                        release(&given);
                    } else {
                        release(&lock.replace(given));
                    }
                });
            }
        };
        ask();
        let shown = Closure::<dyn Fn()>::new(ask);
        _ = document().add_event_listener_with_callback("visibilitychange", shown.as_ref().unchecked_ref());
        Awake { lock, closed, shown }
    }
}

fn release(lock: &JsValue) {
    if lock.is_object()
        && let Ok(release) = get(lock, "release").dyn_into::<Function>()
    {
        _ = release.call0(lock);
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        self.closed.set(true);
        _ = document().remove_event_listener_with_callback("visibilitychange", self.shown.as_ref().unchecked_ref());
        release(&self.lock.borrow());
    }
}
