//! Help › Examples and the file for AI assistants, translated from v1's `src/examples/` and
//! `src/recipes/aiFile.ts` with `aiExample.ts`, `docs.ts` and the `aiGuide` templates.
//!
//! This module is v1's `src/examples/examples.ts`: the examples under Help › Examples, in the
//! order the dialog lists them. Together they use every working Stat and Graph command, so each
//! new phase extends them.

pub mod ai_example;
pub mod ai_file;
pub mod build;
pub mod coffee_roastery;
pub mod commands;
pub mod data;
pub mod docs;
pub mod example;
pub mod fill_weights;
// P12: predictive analytics.
pub mod leaky_castings;
// P11: the reliability commands.
pub mod life_tests;
pub mod menus;
pub mod molding_defects;
pub mod notes;
pub mod number_format;
// P10: the wafer plot and the binned scatterplot.
pub mod oxide_film;
pub mod pump_noise;
pub mod recipe_strings;
pub mod recipe_texts;
pub mod resin_strength;
pub mod shaft_diameters;
pub mod spot_welding;
pub mod workspace;

use example::Example;

/// `EXAMPLES`, in the order the dialog lists them.
pub fn examples() -> Vec<Example> {
    vec![
        shaft_diameters::shaft_diameters(),
        molding_defects::molding_defects(),
        resin_strength::resin_strength(),
        fill_weights::fill_weights(),
        spot_welding::spot_welding(),
        pump_noise::pump_noise(),
        coffee_roastery::coffee_roastery(),
        oxide_film::oxide_film(),
        life_tests::life_tests(),
        leaky_castings::leaky_castings(),
    ]
}

/// `EXAMPLES_DATE`: when the examples' notes and results were last brought up to date, the date
/// their projects and reports carry (15 January 2027, 05:00 UTC), in milliseconds.
pub fn examples_date() -> f64 {
    statlab_data::js::date_utc(2027.0, 0.0, 16.0).unwrap_or(f64::NAN) + 5.0 * 60.0 * 60_000.0
}
