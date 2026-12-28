//! File › Run recipe, File › Save recipe and Assistant › Don’t know where to start?, a translation of v1's
//! `src/recipes/RecipeDialogs.tsx`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use statlab_data::json::{self, Js};
use statlab_data::recipe::{RecipeError, StepCheck, parse_recipe, recipe_from_entries, recipe_text};
use statlab_data::recipe_data::{PreparedRecipe, prepare_recipe};
use statlab_data::worksheet::{ColumnType, Worksheet, row_count};
use statlab_report::examples::ai_file::{AiFileOptions, LearnSummary, Via, ai_file};
use statlab_report::examples::menus::{command_title, result_title};
use statlab_report::examples::recipe_strings as words;
use statlab_report::examples::recipe_texts::{change_text, data_problem_text, error_text, problem_text, recipe_log, recipe_start_log};
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Lang, Localized, plural, strings as ui};
use statlab_report::scripts::analyses::analysis_run;
use wasm_bindgen::prelude::*;

use super::app::{App, info_text, text, title_of};
use super::file_access::{FileKind, SaveResult, choose_file, download, download_name, file_text, save_file};
use super::tools::{Form, Tool, open_form, open_labelled, shows};
use super::{code, get};

/// The largest recipe file StatLab reads.
const MAX_FILE: f64 = 5_000_000.0;

fn json_kind(app: App) -> FileKind {
    FileKind { description: app.say(&words::runRecipeFileKind, &[]), mime: "application/json", extensions: vec![".json"] }
}

fn text_kind(app: App) -> FileKind {
    FileKind { description: app.say(&words::runRecipeTextKind, &[]), mime: "text/plain", extensions: vec![".txt", ".md"] }
}

/// A Copy button that copies some text and says whether it could.
pub(super) fn copy_button(tool: Tool, copy: Rc<dyn Fn() -> String>) -> AnyView {
    let state = RwSignal::new(0u8);
    let serial = StoredValue::new(0u32);
    let on_copy = move |_| {
        let text = copy();
        serial.update_value(|n| *n += 1);
        let mine = serial.get_value();
        spawn_local(async move {
            let clipboard = window().navigator().clipboard();
            let copied = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(&text)).await.is_ok();
            _ = state.try_set(if copied { 1 } else { 2 });
            set_timeout(
                move || {
                    if serial.try_get_value() == Some(mine) {
                        _ = state.try_set(0);
                    }
                },
                std::time::Duration::from_secs(4),
            );
        });
    };
    view! {
        <div class="recipe__copy">
            <button type="button" class="button" on:click=on_copy>{tool.t(words::recipeCopy)}</button>
            <span role="status" class="field__hint">
                {move || match state.get() {
                    1 => tool.t(words::recipeCopied)(),
                    2 => tool.t(words::recipeCopyFailed)(),
                    _ => "",
                }}
            </span>
        </div>
    }
    .into_any()
}

/// What a recipe runs, in order: notes, analyses, and Data and Calc commands, with their settings by
/// position on the worksheet as the ones before leave it.
pub(super) enum RecipeItem {
    Note(String),
    Analysis(String, Js),
    Data(String, Js),
}

/// The checks to run, in order.
pub(super) fn items_of(checks: &[StepCheck]) -> Vec<RecipeItem> {
    let item = |check: &StepCheck| match check {
        StepCheck::Note(note) => Some(RecipeItem::Note(note.clone())),
        StepCheck::Analysis { id, settings, .. } => Some(RecipeItem::Analysis(id.clone(), settings.clone())),
        StepCheck::Data { id, settings, .. } => Some(RecipeItem::Data(id.clone(), settings.clone())),
        StepCheck::Bad { .. } => None,
    };
    checks.iter().filter_map(item).collect()
}

/// Run a recipe's items: each analysis with its script made for the worksheet as it is then, each
/// Data or Calc command as an undo step of its own.
pub(super) fn run_items(app: App, items: Vec<RecipeItem>) {
    let natural = super::sheet::natural_order();
    for item in items {
        match item {
            RecipeItem::Note(note) => _ = app.log(vec![("kind", text("note")), ("text", text(note))]),
            RecipeItem::Analysis(id, settings) => {
                let regional = app.regional.get_untracked();
                match analysis_run(&id, &app.worksheet(), &json::to_serde(&settings), regional, &natural) {
                    Ok(run) => app.run_analysis(&id, run),
                    Err(error) => refused(app, &id, [Lang::En, Lang::Es].map(|lang| engine_error(&error, lang))),
                }
            }
            RecipeItem::Data(id, settings) => {
                if let Err(problem) = app.run_step(&id, &settings) {
                    refused(app, &id, [Lang::En, Lang::Es].map(|lang| change_text(&problem, lang)));
                }
            }
        }
    }
}

/// Say in the Output pane why a step did not run.
fn refused(app: App, id: &str, [en, es]: [String; 2]) {
    app.log(vec![
        ("kind", text("message")),
        ("title", title_of(&command_title(id))),
        ("text", super::app::fields(vec![("en", text(en)), ("es", text(es))])),
        ("tone", text("error")),
    ]);
}

fn log_line(app: App, (words, vars): (Localized, Vec<(&'static str, String)>)) {
    app.message(title_of(&command_title("file.run-recipe")), &words, &vars, "info", false);
}

/// One step of a recipe as checked: what it runs and on which columns, a note, or what is wrong.
fn step_item(tool: Tool, check: &StepCheck, step: Option<&Js>, index: usize) -> AnyView {
    let lang = tool.lang;
    if let StepCheck::Note(note) = check {
        let shown = if note.encode_utf16().count() > 160 {
            format!("{}…", String::from_utf16_lossy(&note.encode_utf16().take(159).collect::<Vec<_>>()))
        } else {
            note.clone()
        };
        return view! {
            <li class="recipe__step recipe__step--note">
                <span class="recipe__mark" aria-hidden="true">"✎"</span>
                <div class="recipe__about">
                    <span class="recipe__name">{tool.t(words::runRecipeNote)}</span>
                    <span class="recipe__columns">{shown}</span>
                </div>
            </li>
        }
        .into_any();
    }
    let command = step.and_then(|step| json::text(step.get("command"))).unwrap_or_default().to_owned();
    let id = match check {
        StepCheck::Analysis { id, .. } | StepCheck::Data { id, .. } => Some(id.clone()),
        StepCheck::Bad { id, .. } => id.clone(),
        StepCheck::Note(_) => None,
    };
    let ok = matches!(check, StepCheck::Analysis { .. } | StepCheck::Data { .. });
    let name = move || match &id {
        Some(id) => {
            let title = result_title(id);
            if lang.get() == Lang::Es { title.es } else { title.en }
        }
        None if !command.is_empty() => command.clone(),
        None => tool.say(words::runRecipeUnnamedStep, &[("number", &(index + 1).to_string())]),
    };
    let detail = match check {
        StepCheck::Analysis { columns, .. } | StepCheck::Data { columns, .. } => {
            (!columns.is_empty()).then(|| view! { <span class="recipe__columns">{columns.join(", ")}</span> }.into_any())
        }
        StepCheck::Bad { id, problems } => {
            let (id, problems) = (id.clone(), problems.clone());
            Some(
                view! {
                    <ul class="recipe__problems">
                        {move || problems.iter().map(|problem| view! { <li>{problem_text(problem, id.as_deref(), lang.get())}</li> }).collect_view()}
                    </ul>
                }
                .into_any(),
            )
        }
        StepCheck::Note(_) => None,
    };
    view! {
        <li class=if ok { "recipe__step" } else { "recipe__step recipe__step--problem" }>
            <span class="recipe__mark" aria-hidden="true">{if ok { "✓" } else { "✕" }}</span>
            <div class="recipe__about">
                <span class="recipe__name">
                    {name}
                    <span class="sr-only">", " {tool.t(if ok { words::runRecipeStepReady } else { words::runRecipeStepProblem })}</span>
                </span>
                {detail}
            </div>
        </li>
    }
    .into_any()
}

/// What a recipe's own data hold: each column with its type, and the rows.
fn data_summary(tool: Tool, worksheet: &Worksheet) -> AnyView {
    let rows = row_count(worksheet);
    let columns: Vec<(String, ColumnType)> = worksheet.columns.iter().map(|column| (column.name.clone(), column.kind)).collect();
    let text = move || {
        let listed: Vec<String> = columns
            .iter()
            .map(|(name, kind)| {
                let kind = match kind {
                    ColumnType::Numeric => words::aiTypeNumeric,
                    ColumnType::Text => words::aiTypeText,
                    ColumnType::Date => words::aiTypeDate,
                };
                format!("{name} ({})", tool.t(kind)())
            })
            .collect();
        let rows_text =
            tool.say(plural(rows as f64, words::runRecipeDataRowsOne, words::runRecipeDataRows), &[("rows", &rows.to_string())]);
        format!("{} · {rows_text}", listed.join(", "))
    };
    view! { <p class="recipe__columns">{text}</p> }.into_any()
}

/// File › Run recipe: paste or open a recipe, see each step checked, and run the ones that are
/// ready. A recipe that brings its own data starts a new project with them instead.
pub(crate) fn run(app: App, initial: Option<(String, String)>) {
    open_labelled(app, "file.run-recipe", Box::new(move |tool| run_dialog(tool, initial)));
}

fn run_dialog(tool: Tool, initial: Option<(String, String)>) -> (Form, Option<Signal<String>>) {
    let app = tool.app;
    let text = RwSignal::new(initial.map(|(_, text)| text).unwrap_or_default());
    let file_error = RwSignal::new(None::<Localized>);
    let steps_id = tool.field_id();
    let data_id = tool.field_id();
    let parsed = Memo::new(move |_| text.with(|text| parse_recipe(text).map(Arc::new)));
    let worksheet = tool.worksheet().worksheet.clone();
    let prepared = Memo::new(move |_| {
        parsed.with(|parsed| parsed.as_ref().ok().map(|recipe| Arc::new(PreparedHolder(prepare_recipe(recipe, &worksheet)))))
    });
    let own = Signal::derive(move || parsed.with(|parsed| parsed.as_ref().is_ok_and(|recipe| recipe.data.is_some())));
    let counts =
        Signal::derive(move || prepared.with(|prepared| prepared.as_ref().map_or((0, 0), |held| (held.0.counts.0, held.0.counts.1))));
    let data_problems =
        Signal::derive(move || prepared.with(|prepared| prepared.as_ref().is_some_and(|held| !held.0.data_problems.is_empty())));

    let label = move |one: Localized, all: Localized, some: Localized| {
        let (count, ready) = counts.get();
        if ready == count {
            if count == 1 { tool.t(one)().to_owned() } else { tool.say(all, &[("count", &count.to_string())]) }
        } else {
            tool.say(some, &[("ready", &ready.to_string()), ("count", &count.to_string())])
        }
    };
    let submit_text = Signal::derive(move || {
        let (count, _) = counts.get();
        if prepared.with(Option::is_none) {
            return tool.t(ui::ok)().to_owned();
        }
        if own.get() {
            if count == 0 || data_problems.get() {
                tool.t(words::runRecipeStart)().to_owned()
            } else {
                label(words::runRecipeStartOne, words::runRecipeStartAll, words::runRecipeStartSome)
            }
        } else if count > 0 {
            label(words::runRecipeRunOne, words::runRecipeRunAll, words::runRecipeRunSome)
        } else {
            tool.t(ui::ok)().to_owned()
        }
    });
    let can_run = Signal::derive(move || prepared.with(Option::is_some) && !data_problems.get() && (own.get() || counts.get().1 > 0));

    let submit = Rc::new(move || {
        let Ok(recipe) = parsed.get_untracked() else { return };
        let Some(held) = prepared.get_untracked() else { return };
        if !can_run.get_untracked() {
            return;
        }
        let prepared = &held.0;
        let (count, ready, _) = prepared.counts;
        let log = recipe_log(&recipe.name, ready, count);
        let items = items_of(&prepared.checks);
        tool.close();
        match &prepared.data {
            Some(data) => {
                let mut lines = vec![recipe_start_log(&recipe.name, row_count(data))];
                if count > 0 {
                    lines.push(log);
                }
                let pending = RefCell::new(Some((lines, items)));
                super::project::start_project(app, data.clone(), recipe.name.clone(), recipe.description.clone(), move || {
                    if let Some((lines, items)) = pending.take() {
                        for line in lines {
                            log_line(app, line);
                        }
                        run_items(app, items);
                        app.from_top.update(|n| *n += 1);
                    }
                });
            }
            None => {
                log_line(app, log);
                // A project without a title takes the recipe's name and description.
                let info = app.output.with_untracked(|output| output.info.clone());
                if info_text(&info, "title").is_empty() && !recipe.name.is_empty() {
                    let description = info_text(&info, "description");
                    app.set_info(recipe.name.clone(), if description.is_empty() { recipe.description.clone() } else { description });
                }
                run_items(app, items);
            }
        }
    });

    let open = move |_| {
        spawn_local(async move {
            let Some((file, _)) = choose_file(&[json_kind(app), text_kind(app)]).await else { return };
            if file.size() > MAX_FILE {
                _ = file_error.try_set(Some(words::runRecipeTooBig));
                return;
            }
            match file_text(&file).await {
                Some(read) => {
                    _ = text.try_set(read);
                    _ = file_error.try_set(None);
                }
                None => _ = file_error.try_set(Some(words::runRecipeUnreadable)),
            }
        });
    };

    let body = Box::new(move || {
        let field_id = tool.field_id();
        let hint_id = format!("{field_id}-hint");
        let shown_hint = hint_id.clone();
        let problem = move || {
            parsed.with(|parsed| match parsed {
                Err(error) if *error != RecipeError::Empty => {
                    Some(view! { <p class="recipe__error">{error_text(error, tool.lang.get())}</p> })
                }
                _ => None,
            })
        };
        let summary = move || {
            let (count, ready) = counts.get();
            (prepared.with(Option::is_some) && !own.get() && count > 0)
                .then(|| view! { <p class="field__hint">{tool.say(words::runRecipeSummary, &[("ready", &ready.to_string()), ("count", &count.to_string())])}</p> })
        };
        let data_section = move || {
            if !own.get() {
                return None;
            }
            let data_id = data_id.clone();
            let content = prepared.with(|prepared| {
                let held = prepared.as_ref()?;
                Some(match &held.0.data {
                    Some(data) => view! {
                        {data_summary(tool, data)}
                        <p class="field__hint">{tool.t(words::runRecipeNewProject)}</p>
                    }
                    .into_any(),
                    None => {
                        let problems = held.0.data_problems.clone();
                        view! {
                            <p class="recipe__error">{tool.t(words::runRecipeDataProblems)}</p>
                            <ul class="recipe__problems recipe__data-problems">
                                {move || problems.iter().map(|problem| view! { <li>{data_problem_text(problem, tool.lang.get())}</li> }).collect_view()}
                            </ul>
                        }
                        .into_any()
                    }
                })
            });
            Some(view! {
                <section aria-labelledby=data_id.clone() class="recipe__section">
                    <h3 id=data_id.clone() class="field__label">{tool.t(words::runRecipeData)}</h3>
                    {content}
                </section>
            })
        };
        let steps_section = move || {
            let recipe = parsed.get().ok()?;
            let held = prepared.get()?;
            if recipe.steps.is_empty() || !held.0.data_problems.is_empty() {
                return None;
            }
            let steps_id = steps_id.clone();
            let own = recipe.data.is_some();
            let name = recipe.name.clone();
            let heading = move || {
                if name.is_empty() {
                    tool.t(words::runRecipeSteps)().to_owned()
                } else {
                    tool.say(words::runRecipeStepsNamed, &[("name", &name)])
                }
            };
            let (count, ready, _) = held.0.counts;
            let description =
                (own && !recipe.description.is_empty()).then(|| view! { <p class="recipe__description">{recipe.description.clone()}</p> });
            let own_summary = (own && count > 0)
                .then(|| view! { <p class="field__hint">{move || tool.say(words::runRecipeSummary, &[("ready", &ready.to_string()), ("count", &count.to_string())])}</p> });
            let steps = held
                .0
                .checks
                .iter()
                .enumerate()
                .map(|(index, check)| step_item(tool, check, recipe.steps.get(index), index))
                .collect_view();
            Some(view! {
                <section aria-labelledby=steps_id.clone() class="recipe__section">
                    <h3 id=steps_id.clone() class="field__label">{heading}</h3>
                    {description}
                    {own_summary}
                    <ol class="recipe__steps">{steps}</ol>
                </section>
            })
        };
        view! {
            <p class="tool__note">{tool.t(words::runRecipeIntro)}</p>
            <div class=move || if file_error.with(Option::is_some) { "field field--error" } else { "field " }>
                <label for=field_id.clone() class="field__label">{tool.t(words::runRecipeText)}</label>
                <textarea
                    id=field_id
                    data-autofocus
                    aria-describedby=move || file_error.with(Option::is_some).then(|| hint_id.clone())
                    class="tool__code recipe__text"
                    rows="8"
                    spellcheck="false"
                    autocapitalize="off"
                    autocomplete="off"
                    use:shows=move || text.get()
                    on:input=move |event| {
                        text.set(event_target_value(&event));
                        file_error.set(None);
                    }
                ></textarea>
                {move || file_error.get().map(|error| view! { <span id=shown_hint.clone() class="field__hint">{tool.t(error)}</span> })}
            </div>
            <button type="button" class="button" on:click=open>{tool.t(words::runRecipeOpen)}</button>
            <div aria-live="polite">{problem}{summary}</div>
            {data_section}
            {steps_section}
        }
        .into_any()
    });
    (Form { wide: true, can_submit: can_run, submit, submit_label: None, body }, Some(submit_text))
}

/// A prepared recipe, compared by identity, so a memo of it stays cheap.
struct PreparedHolder(PreparedRecipe);

impl PartialEq for PreparedHolder {
    fn eq(&self, _: &PreparedHolder) -> bool {
        false
    }
}

/// The name a recipe starts with: the project file's, or "My recipe".
pub(super) fn default_recipe_name(app: App) -> String {
    let name = app.project.with_untracked(|project| project.as_ref().map(|project| project.name.clone())).unwrap_or_default();
    let stem = if name.to_lowercase().ends_with(".statlab") { name[..name.len() - 8].to_owned() } else { name };
    if stem.is_empty() { app.say(&words::saveRecipeDefaultName, &[]) } else { stem }
}

/// Save a recipe's text as a file, say so as command `id`, and close the dialog.
pub(super) fn save_recipe_file(tool: Tool, id: &'static str, text: String, name: String) {
    let app = tool.app;
    let trimmed = name.trim().to_owned();
    let file_name = format!("{}.recipe.json", if trimmed.is_empty() { app.say(&words::saveRecipeDefaultName, &[]) } else { trimmed });
    spawn_local(async move {
        let result = save_file(text.as_bytes(), &file_name, &json_kind(app), &JsValue::NULL).await;
        let title = title_of(&command_title(id));
        match result {
            SaveResult::Cancelled => return,
            SaveResult::Failed => app.message(title, &words::saveRecipeFailed, &[], "error", true),
            SaveResult::Saved { name, downloaded, .. } => {
                let words = if downloaded { words::saveRecipeDownloaded } else { words::saveRecipeSaved };
                app.message(title, &words, &[("name", name)], "info", true);
            }
        }
        tool.close();
    });
}

/// File › Save recipe: choose results, name the recipe and save it as a file.
pub(crate) fn save(app: App) {
    open_form(app, "file.save-recipe", Box::new(save_dialog));
}

fn save_dialog(tool: Tool) -> Form {
    let app = tool.app;
    let entries: Vec<Arc<Js>> = app.output.with_untracked(|output| output.entries.clone());
    let results: Vec<Arc<Js>> = entries.into_iter().filter(|entry| json::text(entry.get("kind")) == Some("analysis")).collect();
    let usable: Vec<Arc<Js>> =
        results.iter().filter(|entry| entry.get("source").is_some_and(|source| !matches!(source, Js::Null))).cloned().collect();
    let some_old = usable.len() < results.len();
    let id_of = |entry: &Js| json::text(entry.get("id")).unwrap_or_default().to_owned();
    let chosen = RwSignal::new(usable.iter().map(|entry| id_of(entry)).collect::<Vec<String>>());
    let name = RwSignal::new(default_recipe_name(app));
    let usable = Arc::new(usable);
    let recipe_text_now = {
        let usable = Arc::clone(&usable);
        Memo::new(move |_| {
            let picked: Vec<Js> =
                chosen.with(|chosen| usable.iter().filter(|entry| chosen.contains(&id_of(entry))).map(|entry| (**entry).clone()).collect());
            let recipe = recipe_from_entries(name.get().trim(), &picked);
            (recipe.steps.len(), recipe_text(&recipe))
        })
    };
    let can_submit = Signal::derive(move || recipe_text_now.with(|(steps, _)| *steps > 0));
    let submit = Rc::new(move || {
        let text = recipe_text_now.with_untracked(|(_, text)| text.clone());
        save_recipe_file(tool, "file.save-recipe", text, name.get_untracked());
    });
    let body = Box::new(move || {
        if usable.is_empty() {
            return view! {
                <p class="tool__note">{tool.t(words::saveRecipeIntro)}</p>
                <p class="tool__empty">{tool.t(words::saveRecipeNone)}</p>
            }
            .into_any();
        }
        let name_id = tool.field_id();
        let results_id = tool.field_id();
        let results_label = results_id.clone();
        let lang = tool.lang;
        let choices = usable
            .iter()
            .map(|entry| {
                let id = id_of(entry);
                let title = entry.get("title").cloned().unwrap_or(Js::Null);
                let columns: Vec<String> = json::array(entry.get("source").and_then(|source| source.get("columns")))
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|column| json::text(Some(column)).map(str::to_owned))
                    .collect();
                let (checked_id, change_id) = (id.clone(), id);
                view! {
                    <li>
                        <label class="field--check">
                            <input
                                type="checkbox"
                                prop:checked=move || chosen.with(|chosen| chosen.contains(&checked_id))
                                on:change=move |event| {
                                    let on = event_target_checked(&event);
                                    chosen.update(|chosen| {
                                        chosen.retain(|each| *each != change_id);
                                        if on {
                                            chosen.push(change_id.clone());
                                        }
                                    });
                                }
                            />
                            <span>
                                {move || json::text(title.get(code(lang.get()))).unwrap_or_default().to_owned()}
                                {(!columns.is_empty()).then(|| view! { <span class="recipe__columns">" · " {columns.join(", ")}</span> })}
                            </span>
                        </label>
                    </li>
                }
            })
            .collect_view();
        let preview = move || recipe_text_now.with(|(_, text)| text.clone());
        view! {
            <p class="tool__note">{tool.t(words::saveRecipeIntro)}</p>
            <div class="field ">
                <label for=name_id.clone() class="field__label">{tool.t(words::saveRecipeName)}</label>
                <input id=name_id data-autofocus maxlength="200" use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) />
            </div>
            <fieldset class="field recipe__results" aria-labelledby=results_label>
                <legend id=results_id class="field__label">{tool.t(words::saveRecipeResults)}</legend>
                <ul class="recipe__choices">{choices}</ul>
            </fieldset>
            {some_old.then(|| view! { <p class="field__hint">{tool.t(words::saveRecipeOld)}</p> })}
            <div class="field">
                <span class="field__label">{tool.t(words::saveRecipePreview)}</span>
                <pre class="tool__code recipe__preview" tabindex="0">{preview}</pre>
            </div>
            {copy_button(tool, Rc::new(move || recipe_text_now.with_untracked(|(_, text)| text.clone())))}
        }
        .into_any()
    });
    Form { wide: true, can_submit, submit, submit_label: Some(words::saveRecipeSave), body }
}

/// Today, as YYYY-MM-DD in local time.
fn today() -> String {
    let now = js_sys::Date::new_0();
    format!("{}-{:02}-{:02}", now.get_full_year(), now.get_month() + 1, now.get_date())
}

/// Assistant › Don’t know where to start?: download the file that teaches an AI assistant to
/// interview the person and write their project as a recipe.
pub(crate) fn ai(app: App) {
    open_form(app, "assistant.start", Box::new(ai_dialog));
}

fn ai_dialog(tool: Tool) -> Form {
    let app = tool.app;
    let statistics = RwSignal::new(false);
    let make = Rc::new(move || {
        let (summaries_js, build) = app.env.with_value(|env| (env.summaries.clone(), env.commit.clone()));
        let summaries = move |id: &str, lang: Lang| {
            let summary = get(&get(&summaries_js, id), code(lang));
            Some(LearnSummary {
                path: get(&summary, "path").as_string()?,
                description: get(&summary, "description").as_string().unwrap_or_default(),
            })
        };
        let worksheet = app.worksheet();
        let date = today();
        ai_file(&AiFileOptions {
            worksheet: &worksheet,
            lang: app.lang.get_untracked(),
            statistics: statistics.get_untracked(),
            build: &build,
            date: &date,
            via: Via::Chat,
            summaries: &summaries,
        })
        .unwrap_or_default()
    });
    let submit = {
        let make = Rc::clone(&make);
        Rc::new(move || {
            download(make().as_bytes(), "text/markdown", &download_name(&app.say(&words::aiFileName, &[])));
            tool.close();
        })
    };
    let body = Box::new(move || {
        view! {
            <p class="tool__note tool__start" tabindex="-1" data-autofocus="">{tool.t(words::aiDialogIntro)}</p>
            <ol class="tool__steps">
                <li>{tool.t(words::aiDialogStep1)}</li>
                <li>{tool.t(words::aiDialogStep2)}</li>
                <li>{tool.t(words::aiDialogStep3)}</li>
            </ol>
            <p class="tool__note">{tool.t(words::aiDialogNumbers)}</p>
            <p class="tool__note">{tool.t(words::aiDialogPrivacy)}</p>
            <label class="field field--check">
                <input type="checkbox" prop:checked=move || statistics.get() on:change=move |event| statistics.set(event_target_checked(&event)) />
                {tool.t(words::aiDialogStatistics)}
            </label>
            {copy_button(tool, make)}
        }
        .into_any()
    });
    Form { wide: false, can_submit: Signal::stored(true), submit, submit_label: Some(words::aiDialogDownload), body }
}
