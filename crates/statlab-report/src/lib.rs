//! StatLab's outputs, translated from v1's TypeScript: charts as lists of shapes that become SVG
//! on screen and in files and vector graphics in PDF reports (`src/charts/`), and from R6 on the
//! result views, the reports, the notebooks with the Show-code Python, the examples and the file
//! for AI assistants.

pub mod charts;
pub mod commands;

pub use commands::{COMMANDS, run};
