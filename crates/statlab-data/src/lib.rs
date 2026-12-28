//! StatLab's worksheet, translated from v1's TypeScript (`src/data/`): typed columns, the number
//! and date formats people type and read, the Calc › Calculator formula language and the Data
//! and Calc operations, and the text files it reads and writes (`src/files/`). Every operation
//! takes a worksheet and gives a new one, as v1's do.

pub mod assistant;
pub mod collate;
mod collate_data;
pub mod commands;
pub mod data_steps;
pub mod delimited;
pub mod doe_definitive;
pub mod doe_design;
pub mod doe_mixture;
pub mod doe_optimal;
pub mod doe_split_plot;
pub mod doe_surface;
pub mod doe_taguchi;
pub mod entries;
pub mod files;
// P11: distribution identification, the Johnson transformation and automated capability.
pub mod fits;
pub mod format;
pub mod formula;
pub mod gage_worksheet;
pub mod history;
pub mod js;
pub mod json;
pub mod life_plans;
pub mod menu_leaves;
pub mod operations;
pub mod parse;
pub mod plant_floor;
pub mod recipe;
pub mod recipe_data;
pub mod recipe_json;
pub mod regional;
pub mod report_settings;
pub mod results;
pub mod settings;
pub mod shape;
pub mod simulators;
pub mod source;
pub mod stability_worksheet;
pub mod storage;
pub mod worksheet;
pub mod workspace;

pub use commands::{COMMANDS, TextOrder, run};
