//! Graph › 3D plots › Contour plot, 3D surface plot and 3D wireframe plot: a response Z over two
//! settings X and Y, drawn from the rows themselves when they form a full grid of X and Y, else
//! interpolated on a mesh.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::surface_grid::{DEFAULT_MESH, FEWEST_MESH, MOST_LEVELS, MOST_MESH, SurfacePlotKind};

use super::analyses::{hint, initial_columns, numeric_columns, whole_number, words};
use super::tools::{Form, Tool, column_choice, marked, text_box};

/// The numeric column other than `not` to start with: the first of `preferred`, else the first.
fn another(numeric: &[usize], not: &[i64], preferred: &[usize]) -> i64 {
    let free = |index: &&usize| !not.contains(&(**index as i64));
    preferred.iter().find(free).or_else(|| numeric.iter().find(free)).map_or(-1, |&index| index as i64)
}

/// The dialog of each of the three plots; the wireframe draws no colored bands, so it has no
/// contour levels to choose.
fn surface_plot(tool: Tool, kind: SurfacePlotKind) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    // Selected columns fill X, Y and Z in that order, as a design's columns usually sit.
    let start = initial_columns(&numeric, tool);
    let first_x = another(&numeric, &[], &start);
    let first_y = another(&numeric, &[first_x], &start);
    let first_z = another(&numeric, &[first_x, first_y], &start);
    let (x, y, z) = (tool.start("x", first_x), tool.start("y", first_y), tool.start("z", first_z));
    let mesh_text = tool.start("mesh", DEFAULT_MESH.to_string());
    let levels_text = tool.start("levels", "0".to_owned());
    let has_levels = kind != SurfacePlotKind::Wireframe;
    let mesh = Memo::new(move |_| mesh_text.with(|text| whole_number(text, FEWEST_MESH as f64).filter(|&value| value <= MOST_MESH as f64)));
    let levels = Memo::new(move |_| levels_text.with(|text| whole_number(text, 0.0).filter(|&value| value <= MOST_LEVELS as f64)));
    let ready = Signal::derive(move || {
        let (x, y, z) = (x.get(), y.get(), z.get());
        x >= 0 && y >= 0 && z >= 0 && x != y && x != z && y != z && mesh.get().is_some() && (!has_levels || levels.get().is_some())
    });
    Form {
        wide: false,
        can_submit: ready,
        submit: Rc::new(move || {
            tool.run(json!({
                "z": z.get_untracked(),
                "y": y.get_untracked(),
                "x": x.get_untracked(),
                "mesh": mesh.get_untracked().unwrap_or(DEFAULT_MESH as f64),
                "levels": if has_levels { levels.get_untracked().unwrap_or(0.0) } else { 0.0 },
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 3 {
                return view! { <p class="tool__empty">{move || tool.say(dl::graphNeedColumns, &[("n", "3")])}</p> }.into_any();
            }
            let but = |a: RwSignal<i64>, b: RwSignal<i64>| {
                let numeric = numeric.clone();
                Signal::derive(move || {
                    numeric.iter().copied().filter(|&index| index as i64 != a.get() && index as i64 != b.get()).collect()
                })
            };
            let (fewest, most, most_levels) = (FEWEST_MESH.to_string(), MOST_MESH.to_string(), MOST_LEVELS.to_string());
            let mesh_bad = Signal::derive(move || mesh.get().is_none());
            let mesh_hint = {
                let (fewest, most) = (fewest.clone(), most.clone());
                move || {
                    let text = if mesh_bad.get() { dl::graphSurfaceWholeError } else { dl::graphSurfaceMeshHint };
                    Some(tool.say(text, &[("min", &fewest), ("max", &most)]))
                }
            };
            let levels_bad = Signal::derive(move || levels.get().is_none());
            let levels_hint = move || {
                let text = if levels_bad.get() { dl::graphSurfaceWholeError } else { dl::graphSurfaceLevelsHint };
                Some(tool.say(text, &[("min", "0"), ("max", &most_levels)]))
            };
            view! {
                {column_choice(
                    tool,
                    words(tool, dl::graphSurfaceZ),
                    but(x, y),
                    z.into(),
                    move |column| z.set(column),
                    false,
                    hint(tool, dl::graphSurfaceZHint),
                )}
                {column_choice(tool, words(tool, dl::graphSurfaceY), but(x, z), y.into(), move |column| y.set(column), false, None)}
                {column_choice(tool, words(tool, dl::graphSurfaceX), but(y, z), x.into(), move |column| x.set(column), false, None)}
                {text_box(tool, words(tool, dl::graphSurfaceMesh), mesh_text, mesh_hint, mesh_bad, marked(false, mesh_bad), Some("numeric"))}
                {has_levels.then(|| {
                    text_box(
                        tool,
                        words(tool, dl::graphSurfaceLevels),
                        levels_text,
                        levels_hint,
                        levels_bad,
                        marked(false, levels_bad),
                        Some("numeric"),
                    )
                })}
            }
            .into_any()
        }),
    }
}

/// Graph › 3D plots › Contour plot.
pub(crate) fn contour_plot(tool: Tool) -> Form {
    surface_plot(tool, SurfacePlotKind::Contour)
}

/// Graph › 3D plots › 3D surface plot.
pub(crate) fn surface_3d_plot(tool: Tool) -> Form {
    surface_plot(tool, SurfacePlotKind::Surface)
}

/// Graph › 3D plots › 3D wireframe plot.
pub(crate) fn wireframe_plot(tool: Tool) -> Form {
    surface_plot(tool, SurfacePlotKind::Wireframe)
}
