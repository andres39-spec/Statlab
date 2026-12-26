//! P9's grouping: Stat › Multivariate › Cluster observations, the rows grouped by 2 to 50 numeric
//! columns with an optional column of labels, and Cluster variables, the columns themselves
//! grouped by their correlations; each by a distance and a linkage, cut at a number of clusters or
//! a similarity level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;

use super::analyses::{initial_columns, numeric_columns, words};
use super::power_dialogs::{field, read_one};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios};

/// The most columns either command takes.
const MOST_COLUMNS: usize = 50;

pub(crate) fn observations(tool: Tool) -> Form {
    cluster(tool, false)
}

pub(crate) fn variables(tool: Tool) -> Form {
    cluster(tool, true)
}

fn whole_clusters(value: f64) -> bool {
    (1.0..=2000.0).contains(&value) && value.fract() == 0.0
}

fn any_level(value: f64) -> bool {
    value.is_finite()
}

fn cluster(tool: Tool, variables: bool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let columns = tool.start("columns", initial_columns(&usable, tool));
    let labels = tool.start("labels", -1i64);
    let standardize = tool.start("standardize", false);
    let distance = tool.start("distance", if variables { "correlation" } else { "euclidean" });
    let linkage = tool.start("linkage", "single");
    let partition = tool.start("partition", "clusters");
    let clusters_text = tool.start("clusters", "1".to_owned());
    let clusters = read_one(tool, clusters_text, whole_clusters, dl::cldClustersInvalid);
    let similarity_text = tool.start("similarity", "90".to_owned());
    let similarity = read_one(tool, similarity_text, any_level, dl::cldSimilarityHint);
    let too_many = Memo::new(move |_| columns.with(Vec::len) > MOST_COLUMNS);
    let can_submit = Signal::derive(move || {
        let count = columns.with(Vec::len);
        let level = if partition.get() == "similarity" {
            similarity.with(|(value, _)| value.is_some())
        } else {
            clusters.with(|(value, _)| value.is_some())
        };
        (2..=MOST_COLUMNS).contains(&count) && level
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let by_similarity = partition.get_untracked() == "similarity";
            let mut settings = json!({
                "columns": columns.get_untracked(),
                "distance": distance.get_untracked(),
                "linkage": linkage.get_untracked(),
                "partition": partition.get_untracked(),
                "clusters": clusters.get_untracked().0.unwrap_or(1.0),
                "similarity": if by_similarity { json!(similarity.get_untracked().0) } else { json!(null) },
            });
            if !variables {
                let chosen = labels.get_untracked();
                settings["labels"] = if chosen >= 0 { json!(chosen) } else { json!(null) };
                settings["standardize"] = json!(standardize.get_untracked());
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::mgdNeedsTwo);
            }
            let numeric = Signal::stored(usable.clone());
            // The labels can be any column the measurements do not use.
            let others = Signal::derive({
                let all = all.clone();
                move || columns.with(|columns| all.iter().copied().filter(|index| !columns.contains(index)).collect::<Vec<_>>())
            });
            Effect::new(move |_| {
                let chosen = labels.get_untracked();
                if chosen >= 0 && columns.with(|columns| columns.contains(&(chosen as usize))) {
                    labels.set(-1);
                }
            });
            let columns_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if too_many.get() {
                    tool.t(dl::cldTooMany)().to_owned()
                } else {
                    tool.t(if variables { dl::cldColumnsHintVariables } else { dl::cldColumnsHint })().to_owned()
                }
            }));
            let bad_columns = Signal::derive(move || too_many.get());
            let labels_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || tool.t(dl::cldLabelsHint)().to_owned()));
            let distances: &[(&'static str, _)] = if variables {
                &[("correlation", dl::cldCorrelation), ("absolute", dl::cldAbsolute)]
            } else {
                &[
                    ("euclidean", dl::cldEuclidean),
                    ("squaredEuclidean", dl::cldSquaredEuclidean),
                    ("manhattan", dl::cldManhattan),
                    ("pearson", dl::cldPearson),
                    ("squaredPearson", dl::cldSquaredPearson),
                ]
            };
            let observation_choices = (!variables).then(|| {
                view! {
                    {column_choice(tool, words(tool, dl::cldLabels), others, labels.into(), move |chosen| labels.set(chosen), true, labels_hint)}
                    {check(tool, dl::cldStandardize, standardize)}
                }
            });
            let level = move || {
                if partition.get() == "similarity" {
                    field(
                        tool,
                        dl::cldSimilarity,
                        similarity_text,
                        Signal::derive(move || similarity.with(|(_, p)| p.clone())),
                        Some(dl::cldSimilarityHint),
                    )
                } else {
                    field(tool, dl::cldClusters, clusters_text, Signal::derive(move || clusters.with(|(_, p)| p.clone())), None)
                }
            };
            view! {
                {column_picks(tool, words(tool, dl::cldColumns), numeric, columns.into(), move |picked| columns.set(picked), columns_hint, bad_columns)}
                {observation_choices}
                {radios(tool, if variables { "cluster-variables-distance" } else { "cluster-distance" }, dl::cldDistance, distances, distance)}
                {radios(
                    tool,
                    if variables { "cluster-variables-linkage" } else { "cluster-linkage" },
                    dl::cldLinkage,
                    &[
                        ("single", dl::cldSingle),
                        ("complete", dl::cldComplete),
                        ("average", dl::cldAverage),
                        ("centroid", dl::cldCentroid),
                        ("median", dl::cldMedian),
                        ("mcquitty", dl::cldMcquitty),
                        ("ward", dl::cldWard),
                    ],
                    linkage,
                )}
                {radios(
                    tool,
                    if variables { "cluster-variables-partition" } else { "cluster-partition" },
                    dl::cldPartition,
                    &[("clusters", dl::cldByClusters), ("similarity", dl::cldBySimilarity)],
                    partition,
                )}
                {level}
            }
            .into_any()
        }),
    }
}
