//! What the browser keeps of the simulators: each process's number and what was done to it, from
//! which it is played back.

use serde::{Deserialize, Serialize};

use super::catapult::{Kind, Settings};
use super::line::Act;
use super::{gage, line};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Which {
    #[default]
    Line,
    Gage,
    Catapult,
}

/// A simulator's run as it is kept: the names of its columns in the worksheet, and whether the truth
/// was shown.
#[derive(Clone, Serialize, Deserialize)]
pub struct LineSaved {
    pub plan: line::Plan,
    pub acts: Vec<Act>,
    pub names: Vec<String>,
    pub over: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct GageSaved {
    pub plan: gage::Plan,
    pub names: Vec<String>,
    pub over: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CatapultSaved {
    pub seed: u32,
    pub shots: Vec<(Settings, Kind)>,
    pub names: Vec<String>,
    pub over: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Saved {
    pub which: Which,
    pub line: Option<LineSaved>,
    pub gage: Option<GageSaved>,
    pub catapult: Option<CatapultSaved>,
}

impl Saved {
    /// None when the text is not one this version wrote: the simulators then start afresh.
    pub fn read(text: &str) -> Option<Saved> {
        serde_json::from_str(text).ok()
    }

    pub fn text(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }
}
