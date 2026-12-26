//! Plant-floor data entry (P10): what a station's readings mean. `entry` reads what a keypad, a
//! gauge or the clipboard sends and asks about a value nobody would expect; `live` asks the engine
//! for the chart, tells which alarms wait for an answer and freezes the limits; `chart` draws the
//! last points with the control charts' and Pre-Control's own drawings; `words` says it all in
//! plain language; `setup` reads what the engineer typed into a station. None of them works out a limit or a test: those are the engine's.
//!
//! The interface (statlab-web's `ui/plant_floor.rs`) keeps no state of its own about the readings:
//! everything here is worked out again from the worksheet and the station (statlab-data's
//! `plant_floor`), so an undo, a reload or an edit in the grid cannot leave them telling two
//! stories.

pub mod chart;
pub mod entry;
pub mod live;
pub mod setup;
pub mod words;
