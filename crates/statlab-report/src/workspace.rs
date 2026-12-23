//! The project workspace's outputs (P4): each tool's drawing, family by family, and the storyboard
//! report that tells the whole project phase by phase.

pub mod decisions;
pub mod define;
pub mod ideas;
pub mod improve;
pub mod lean;
pub mod maps;
pub mod risk;
pub mod storyboard;

use crate::charts::shapes::Drawing;
use statlab_data::json::Js;
use statlab_data::workspace::{Family, tool};

/// A tool's drawing (a fishbone, a process map, a Gantt chart…), or `None` for a tool that is a
/// form and its tables only. `lang` is "en" or "es".
pub fn tool_drawing(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match tool(kind)?.family {
        Family::Define => define::draw(kind, data, lang),
        Family::Maps => maps::draw(kind, data, lang),
        Family::Ideas => ideas::draw(kind, data, lang),
        Family::Risk => risk::draw(kind, data, lang),
        Family::Decisions => decisions::draw(kind, data, lang),
        Family::Lean => lean::draw(kind, data, lang),
        Family::Improve => improve::draw(kind, data, lang),
    }
}
