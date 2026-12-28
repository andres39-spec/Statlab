//! Stat › DOE › Mixture design › Create mixture design: a simplex lattice, a simplex centroid or
//! the extreme vertices of the region the components' limits leave, with each component's name
//! and limits, the total every blend adds up to, the overall centroid and the axial check blends,
//! replicates and the runs shuffled within each block, written into new columns.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_core::random::{MAX_SEED, is_seed};
use statlab_data::doe_design::{MOST_DESIGN_RUNS, MOST_REPLICATES, factor_letters};
use statlab_data::doe_mixture::{
    MIXTURE_COMPONENTS, MOST_LATTICE_DEGREE, Mixture, MixtureColumnNames, MixtureKind, MixturePoint, MixtureProblem, MixtureRun,
    add_mixture_worksheet, mixture_runs,
};
use statlab_data::format::column_label;
use statlab_data::js::trim;
use statlab_data::parse::parse_number;
use statlab_data::worksheet::used_column_count;
use statlab_report::i18n::dialogs as dl;
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};

use super::analyses::words;
use super::analyses::{hint, initial_columns, numeric_columns};
use super::calc_tools::{count_all, fill_all, new_seed, same};
use super::doe_dialogs::{blocks_in, count_in, short};
use super::gage_dialogs::{number_box, number_reader, required};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, marked, radios, text_box};

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Design {
    Lattice,
    Centroid,
    Extreme,
}

/// One component's row: its name, lower limit and upper limit as typed.
type Row = (RwSignal<String>, RwSignal<String>, RwSignal<String>);

/// The components' names, lower limits and upper limits.
type Limits = (Vec<String>, Vec<f64>, Vec<f64>);

pub(crate) fn mixture(tool: Tool) -> Form {
    let regional = tool.regional;
    let most = *MIXTURE_COMPONENTS.end();
    let kind = tool.start("kind", Design::Lattice);
    let components_text = tool.start("components", "3".to_owned());
    let degree_text = tool.start("degree", "2".to_owned());
    let total_text = tool.start("total", "1".to_owned());
    let replicates_text = tool.start("replicates", "1".to_owned());
    let center = tool.start("center", true);
    let axial = tool.start("axial", true);
    let blocked = tool.start("blocked", false);
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let rows: Vec<Row> = factor_letters(most)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (
                tool.start(format!("name.{j}"), letter),
                tool.start(format!("lower.{j}"), "0".to_owned()),
                tool.start(format!("upper.{j}"), "1".to_owned()),
            )
        })
        .collect();
    let number =
        move |text: RwSignal<String>| text.with(|text| parse_number(trim(text), regional.decimal)).filter(|value| value.is_finite());
    let whole = move |text: RwSignal<String>, low: usize, high: usize| {
        Memo::new(move |_| {
            number(text).filter(|value| value.fract() == 0.0 && *value >= low as f64 && *value <= high as f64).map(|value| value as usize)
        })
    };
    let q = whole(components_text, *MIXTURE_COMPONENTS.start(), most);
    let degree = whole(degree_text, 1, MOST_LATTICE_DEGREE);
    let replicates = whole(replicates_text, 1, MOST_REPLICATES);
    let total = Memo::new(move |_| number(total_text).filter(|total| *total > 0.0));
    // A new design offers its usual degree: 2 for a lattice, 1 (the vertices) for extreme vertices.
    Effect::new(move |previous: Option<Design>| {
        let now = kind.get();
        if previous.is_some_and(|previous| previous != now) {
            degree_text.set(if now == Design::Extreme { "1" } else { "2" }.to_owned());
        }
        now
    });
    let limits = {
        let rows = rows.clone();
        Memo::new(move |_| -> Result<Limits, usize> {
            let extreme = kind.get() == Design::Extreme;
            let (mut names, mut lower, mut upper) = (Vec::<String>::new(), Vec::new(), Vec::new());
            for (j, (name, low, high)) in rows.iter().take(q.get().unwrap_or(0)).enumerate() {
                let name = name.with(|name| trim(name).to_owned());
                let low = number(*low).filter(|low| *low >= 0.0);
                let high = if extreme { number(*high) } else { Some(f64::INFINITY) };
                match (low, high) {
                    (Some(low), Some(high)) if high > low && !name.is_empty() && !names.contains(&name) => {
                        names.push(name);
                        lower.push(low);
                        upper.push(if extreme { high } else { 1.0 });
                    }
                    _ => return Err(j + 1),
                }
            }
            Ok((names, lower, upper))
        })
    };
    let design = Memo::new(move |_| -> Option<Mixture> {
        let (_, lower, upper) = limits.get().ok()?;
        let kind = match kind.get() {
            Design::Lattice => MixtureKind::Lattice(degree.get()?),
            Design::Centroid => MixtureKind::Centroid,
            Design::Extreme => MixtureKind::ExtremeVertices(degree.get()?),
        };
        Some(Mixture { kind, total: total.get()?, lower, upper, center: center.get(), axial: axial.get() })
    });
    let built = Memo::new(move |_| design.get().map(|design| mixture_runs(&design, replicates.get().unwrap_or(1), false, false, 0)));
    let seed = Memo::new(move |_| seed_text.with(|text| parse_number(trim(text), regional.decimal)).filter(|seed| is_seed(*seed)));
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
        if q.get().is_none() {
            return Some(say(dl::mixComponentsInvalid, &[("min", &MIXTURE_COMPONENTS.start().to_string()), ("max", &most.to_string())]));
        }
        if kind.get() != Design::Centroid && degree.get().is_none() {
            return Some(say(dl::mixDegreeInvalid, &[("max", &MOST_LATTICE_DEGREE.to_string())]));
        }
        if total.get().is_none() {
            return Some(say(dl::mixTotalInvalid, &[]));
        }
        if let Err(n) = limits.get() {
            return Some(say(dl::mixLimitsInvalid, &[("n", &n.to_string())]));
        }
        if replicates.get().is_none() {
            return Some(say(dl::doeReplicatesInvalid, &[("max", &MOST_REPLICATES.to_string())]));
        }
        match built.get() {
            Some(Ok(_)) => {}
            Some(Err(MixtureProblem::NoRegion)) => return Some(say(dl::mixNoRegion, &[])),
            Some(Err(MixtureProblem::Limits)) => return Some(say(dl::mixLimitsInvalid, &[("n", "1")])),
            _ => return Some(say(dl::doeTooManyRuns, &[("max", &count_in(MOST_DESIGN_RUNS, lang))])),
        }
        if randomize.get() && seed.get().is_none() {
            return Some(say(ui::randomSeedInvalid, &[("max", &(MAX_SEED as u64).to_string())]));
        }
        None
    });
    let total_blocks = Memo::new(move |_| if blocked.get() { replicates.get().unwrap_or(1) } else { 1 });
    let ready = Memo::new(move |_| {
        if problem.with(Option::is_some) {
            return None;
        }
        let names = limits.get().ok()?.0;
        Some((
            design.get()?,
            names,
            replicates.get()?,
            blocked.get(),
            randomize.get(),
            if randomize.get() { seed.get()? as u32 } else { 0 },
        ))
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some((design, names, replicates, blocked, randomize, seed)) = ready.get_untracked() else { return };
            let Ok(runs) = mixture_runs(&design, replicates, blocked, randomize, seed) else { return };
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let q = names.len();
            let order = LANGS.map(|lang| {
                if randomize {
                    translate(&dl::doeLogRandom, lang, &[("seed", &seed.to_string())])
                } else {
                    dl::doeLogStandard.get(lang).to_owned()
                }
            });
            let mut fills = vec![
                ("components", count_all(q as f64)),
                ("runs", count_all(runs.len() as f64)),
                ("blocks", LANGS.map(|lang| blocks_in(total_blocks.get_untracked(), lang))),
                ("first", same(column_label(target, None))),
                ("last", same(column_label(target + 3 + q, None))),
                ("order", order),
            ];
            let text = match design.kind {
                MixtureKind::Lattice(m) => {
                    fills.push(("degree", same(m.to_string())));
                    dl::mixLogLattice
                }
                MixtureKind::Centroid => dl::mixLogCentroid,
                MixtureKind::ExtremeVertices(m) => {
                    fills.push(("degree", same(m.to_string())));
                    dl::mixLogExtreme
                }
            };
            let log = fill_all(text, &fills);
            tool.apply(
                move |worksheet| {
                    let columns = MixtureColumnNames {
                        standard: dl::doeColumnStandard.get(lang),
                        run: dl::doeColumnRun.get(lang),
                        point: dl::rsmColumnPoint.get(lang),
                        blocks: dl::doeColumnBlocks.get(lang),
                    };
                    add_mixture_worksheet(worksheet, &runs, &names, &columns)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let extreme = Memo::new(move |_| kind.get() == Design::Extreme);
            let field = move |label: Localized, text: RwSignal<String>, bad: Signal<bool>, hint: Option<Localized>, mode: &'static str| {
                let shown = move || hint.map(|hint| tool.t(hint)().to_owned());
                text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some(mode))
            };
            let components_hint =
                move || Some(tool.say(dl::rsmFactorsHint, &[("min", &MIXTURE_COMPONENTS.start().to_string()), ("max", &most.to_string())]));
            let components_bad = Signal::derive(move || q.with(Option::is_none));
            let degree_bad = Signal::derive(move || degree.with(Option::is_none));
            let total_bad = Signal::derive(move || total.with(Option::is_none));
            let replicates_bad = Signal::derive(move || replicates.with(Option::is_none));
            let bad_row = Memo::new(move |_| limits.with(|limits| limits.as_ref().err().copied()));
            let row_view = {
                let rows = rows.clone();
                move |j: usize| {
                    let (name, low, high) = rows[j];
                    let n = (j + 1).to_string();
                    let bad = Signal::derive(move || bad_row.get() == Some(j + 1));
                    let label = move |text: Localized| {
                        let n = n.clone();
                        move || tool.say(text, &[("n", &n)])
                    };
                    view! {
                        <div class="tool__row">
                            {text_box(tool, label(dl::mixNameN), name, || None, bad, marked(false, bad), None)}
                            {text_box(tool, label(dl::mixLowerN), low, || None, bad, marked(false, bad), Some("decimal"))}
                            {move || extreme.get().then(|| text_box(tool, label(dl::mixUpperN), high, || None, bad, marked(false, bad), Some("decimal")))}
                        </div>
                    }
                }
            };
            let seed_bad = Signal::derive(move || randomize.get() && seed.with(Option::is_none));
            let preview = move || {
                problem.get().unwrap_or_else(|| {
                    mixture_summary(
                        tool,
                        design.get(),
                        built.get(),
                        total_blocks.get(),
                        limits.get().map(|limits| limits.0).unwrap_or_default(),
                    )
                })
            };
            view! {
                {radios(
                    tool,
                    "mixture-design",
                    dl::mixType,
                    &[(Design::Lattice, dl::mixLattice), (Design::Centroid, dl::mixCentroid), (Design::Extreme, dl::mixExtreme)],
                    kind,
                )}
                {text_box(tool, words(tool, dl::mixComponents), components_text, components_hint, components_bad, marked(false, components_bad), Some("numeric"))}
                {move || match kind.get() {
                    Design::Lattice => Some(field(dl::mixDegree, degree_text, degree_bad, Some(dl::mixDegreeHint), "numeric")),
                    Design::Extreme => Some(field(dl::mixDegreeEv, degree_text, degree_bad, Some(dl::mixDegreeEvHint), "numeric")),
                    Design::Centroid => None,
                }}
                {field(dl::mixTotal, total_text, total_bad, Some(dl::mixTotalHint), "decimal")}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::mixComponentTable)}</legend>
                    <span class="field__hint">{move || if extreme.get() { tool.t(dl::mixComponentTableHintEv)() } else { tool.t(dl::mixComponentTableHint)() }}</span>
                    <For each=move || 0..q.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                {check(tool, dl::mixCenter, center)}
                {check(tool, dl::mixAxial, axial)}
                {field(dl::mixReplicates, replicates_text, replicates_bad, None, "numeric")}
                {check(tool, dl::rsmBlockReplicates, blocked)}
                {check(tool, dl::doeRandomize, randomize)}
                {text_box(tool, words(tool, ui::randomSeed), seed_text, move || Some(tool.t(ui::randomSeedHint)().to_owned()), seed_bad, marked(false, seed_bad), Some("numeric"))}
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

/// The preview of a mixture design: its runs by kind and, when lower limits shrink the simplex,
/// how far each component then reaches.
fn mixture_summary(
    tool: Tool,
    design: Option<Mixture>,
    built: Option<Result<Vec<MixtureRun>, MixtureProblem>>,
    blocks: usize,
    names: Vec<String>,
) -> String {
    let lang = tool.lang.get();
    let (Some(design), Some(Ok(runs))) = (design, built) else { return String::new() };
    let count = |test: fn(MixturePoint) -> bool| count_in(runs.iter().filter(|run| test(run.point)).count(), lang);
    let mut lines = vec![tool.say(
        dl::mixSummary,
        &[
            ("runs", &count_in(runs.len(), lang)),
            ("vertices", &count(|point| point == MixturePoint::Vertex)),
            ("blends", &count(|point| matches!(point, MixturePoint::Blend(_)))),
            ("centers", &count(|point| point == MixturePoint::Center)),
            ("axial", &count(|point| point == MixturePoint::Axial)),
            ("blocks", &blocks_in(blocks, lang)),
        ],
    )];
    let low_sum: f64 = design.lower.iter().sum();
    if !matches!(design.kind, MixtureKind::ExtremeVertices(_)) && low_sum > 0.0 {
        let free = design.total - low_sum;
        let ranges: Vec<String> =
            design.lower.iter().zip(&names).map(|(low, name)| format!("{name} {}", short(low + free, tool.regional))).collect();
        lines.push(tool.say(dl::mixSummaryPseudo, &[("ranges", &ranges.join(", "))]));
    }
    lines.join(" ")
}

/// Stat › DOE › Mixture design › Analyze mixture design: a response, 2 to 10 component columns,
/// the blocks if any, Scheffé's model, pseudo-components, the significance level, the response
/// trace and the residual plots.
pub(crate) fn analyze(tool: Tool) -> Form {
    use statlab_report::scripts::mixture::{FEWEST_COMPONENTS, MOST_COMPONENTS};
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let components = tool.start("components", Vec::<usize>::new());
    let blocks = tool.start("blocks", -1_i64);
    let model = tool.start("model", "quadratic");
    let pseudo = tool.start("pseudo", false);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let trace = tool.start("trace", true);
    let residuals = tool.start("residuals", true);
    let too_few = Signal::derive(move || components.with(Vec::len) < FEWEST_COMPONENTS);
    let too_many = Signal::derive(move || components.with(Vec::len) > MOST_COMPONENTS);
    let special_short = Signal::derive(move || model.get() == "specialCubic" && components.with(Vec::len) < 3);
    let can_submit = Signal::derive(move || {
        response.get() >= 0 && !too_few.get() && !too_many.get() && !special_short.get() && alpha.with(|(value, _)| value.is_some())
    });
    Effect::new(move |_| {
        let (chosen, block) = (response.get(), blocks.get());
        components.update(|picked| picked.retain(|&column| column as i64 != chosen && column as i64 != block));
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "components": components.get_untracked(),
                "blocks": blocks.get_untracked(),
                "model": model.get_untracked(),
                "pseudo": pseudo.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "trace": trace.get_untracked(),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let component_columns = Signal::derive({
                let usable = usable.clone();
                move || {
                    let (response, block) = (response.get(), blocks.get());
                    usable.iter().copied().filter(|&index| index as i64 != response && index as i64 != block).collect::<Vec<_>>()
                }
            });
            let block_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    components.with(|picked| {
                        all.iter().copied().filter(|&index| index as i64 != response && !picked.contains(&index)).collect::<Vec<_>>()
                    })
                }
            });
            let components_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if too_many.get() {
                    tool.say(dl::mixaTooMany, &[("max", &MOST_COMPONENTS.to_string())])
                } else if special_short.get() {
                    tool.t(dl::mixaSpecialNeedsThree)().to_owned()
                } else {
                    tool.t(if too_few.get() { dl::mixaTooFew } else { dl::mixaComponentsHint })().to_owned()
                }
            }));
            let bad_components = Signal::derive(move || too_few.get() || too_many.get() || special_short.get());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::mixaComponents), component_columns, components.into(), move |picked| components.set(picked), components_hint, bad_components)}
                {column_choice(tool, words(tool, dl::facBlocks), block_columns, blocks.into(), move |chosen| blocks.set(chosen), true, hint(tool, dl::facBlocksHint))}
                {radios(tool, "mixture-model", dl::mixaModel, &[("quadratic", dl::mixaQuadratic), ("linear", dl::mixaLinear), ("specialCubic", dl::mixaSpecialCubic), ("fullCubic", dl::mixaFullCubic)], model)}
                {check(tool, dl::mixaPseudo, pseudo)}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::rsaAlphaHint))}
                {check(tool, dl::mixaTrace, trace)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}
