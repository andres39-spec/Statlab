//! Example 10: which castings will leak? A die-casting cell's records of 400 aluminum housings, their
//! settings, the porosity weighed in each and whether it leaked (P12's predictive analytics).
//!
//! The records are here, since every command of the area works on them; each command's steps are a
//! block of their own, a file in `leaky_castings/` with `steps()`, listed below:
//!
//! - `tree.rs`: a decision tree of which housings leak, and one of their porosity.
//! - `forest.rs`: a random forest of each.
//! - `gradient_boosting.rs`: gradient boosting of the porosity, and of the leaks.
//! - `model_comparison.rs`: which kind of model to use.

use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::{CellValue, ColumnType, Value};

use super::example::{ColumnValues, Example, ExampleColumn, ExampleItem, names, note, object, step, text};
use crate::i18n::{Lang, Localized};

mod forest;
mod gradient_boosting;
mod model_comparison;
mod tree;

const fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

/// A numeric column, blank where there is no number.
fn numeric(key: &'static str, name: Localized, values: impl IntoIterator<Item = Option<f64>>) -> ExampleColumn {
    let cells: Vec<CellValue> = values.into_iter().map(|v| v.map(Value::Number)).collect();
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(cells)), formula: None }
}

/// A text column whose cells are each language's words, a blank where there are none.
fn words(key: &'static str, name: Localized, values: impl IntoIterator<Item = Option<Localized>>) -> ExampleColumn {
    let values: Vec<Option<Localized>> = values.into_iter().collect();
    let by_lang =
        move |lang: Lang| -> Vec<CellValue> { values.iter().map(|v| v.map(|word| Value::Text(word.get(lang).to_owned()))).collect() };
    ExampleColumn { key, name, kind: ColumnType::Text, values: Some(ColumnValues::ByLang(Box::new(by_lang))), formula: None }
}

/// A housing: its settings, and its porosity and whether it leaked once they are known.
struct Casting {
    melt: f64,
    pressure: f64,
    metal: f64,
    die: Option<f64>,
    speed: f64,
    dwell: f64,
    cavity: usize,
    humidity: f64,
    porosity: Option<f64>,
    leaks: Option<bool>,
}

/// The records, seeded, so the same every time, with only sums and products of uniform draws, so the
/// same on every machine: 40 melts of 10 housings. A pressure below 62 MPa adds 1.7 points of
/// porosity; above it, a plunger faster than 3.4 m/s adds 1.3 in cavities B and D alone; the metal's
/// temperature, the dwell and the melt add a little; the die's temperature and the humidity nothing.
/// The more porous a housing, the likelier it leaks. The die's thermocouple was out for melts 17 and
/// 18. After them come six settings the plant has not run yet, one of them far from any it has.
fn castings() -> Vec<Casting> {
    fn noise(random: &mut impl Random) -> f64 {
        (0..12).map(|_| random.next()).sum::<f64>() - 6.0
    }
    let mut random = create_random(1);
    let mut charge = 0.0;
    let mut made: Vec<Casting> = (0..400)
        .map(|i| {
            let melt = f64::from(i / 10 + 1);
            if i % 10 == 0 {
                charge = 0.12 * noise(&mut random);
            }
            let mut whole = |low: f64, count: f64| low + (count * random.next()).floor();
            let (pressure, metal, die) = (whole(57.0, 34.0), whole(665.0, 41.0), whole(170.0, 61.0));
            let (speed, dwell, humidity) = (whole(22.0, 19.0) / 10.0, whole(8.0, 17.0) / 2.0, whole(30.0, 51.0));
            let cavity = (i % 4) as usize;
            let mut porosity = 1.0 + 0.01 * (metal - 685.0) - 0.04 * (dwell - 8.0) + 0.2 * noise(&mut random) + charge;
            if pressure < 62.0 {
                porosity += 1.7;
            } else if cavity % 2 == 1 && speed > 3.4 {
                porosity += 1.3;
            }
            let porosity = ((porosity * 100.0 + 0.5).floor() / 100.0).max(0.1);
            let leaks = random.next() < ((porosity - 1.4) / 1.2).clamp(0.03, 0.97);
            let die = (melt != 17.0 && melt != 18.0).then_some(die);
            Casting { melt, pressure, metal, die, speed, dwell, cavity, humidity, porosity: Some(porosity), leaks: Some(leaks) }
        })
        .collect();
    let planned = [
        (75.0, 685.0, Some(200.0), 2.8, 8.0, 1, 50.0),
        (75.0, 685.0, Some(200.0), 3.6, 8.0, 1, 50.0),
        (75.0, 685.0, Some(200.0), 3.6, 8.0, 2, 50.0),
        (60.0, 685.0, Some(200.0), 2.8, 8.0, 2, 50.0),
        (45.0, 685.0, Some(200.0), 2.8, 8.0, 2, 50.0),
        (75.0, 700.0, None, 3.6, 6.0, 3, 70.0),
    ];
    made.extend(planned.map(|(pressure, metal, die, speed, dwell, cavity, humidity)| Casting {
        melt: 41.0,
        pressure,
        metal,
        die,
        speed,
        dwell,
        cavity,
        humidity,
        porosity: None,
        leaks: None,
    }));
    made
}

pub fn leaky_castings() -> Example {
    const CAVITIES: [&str; 4] = ["A", "B", "C", "D"];
    let made = castings();
    let column = |key, name, value: fn(&Casting) -> Option<f64>| numeric(key, name, made.iter().map(value).collect::<Vec<_>>());
    Example {
        id: "leaky-castings",
        file: named("leaky-castings", "piezas-con-fuga"),
        title: named("Which castings will leak?", "¿Qué piezas tendrán fuga?"),
        summary: SUMMARY,
        columns: vec![
            column("melt", named("Melt", "Colada"), |c| Some(c.melt)),
            column("pressure", named("Pressure MPa", "Presión MPa"), |c| Some(c.pressure)),
            column("metal", named("Metal °C", "Metal °C"), |c| Some(c.metal)),
            column("die", named("Die °C", "Molde °C"), |c| c.die),
            column("speed", named("Speed m/s", "Velocidad m/s"), |c| Some(c.speed)),
            column("dwell", named("Dwell s", "Espera s"), |c| Some(c.dwell)),
            words("cavity", named("Cavity", "Cavidad"), made.iter().map(|c| Some(named(CAVITIES[c.cavity], CAVITIES[c.cavity])))),
            column("humidity", named("Humidity %", "Humedad %"), |c| Some(c.humidity)),
            column("porosity", named("Porosity %", "Porosidad %"), |c| c.porosity),
            words(
                "leak",
                named("Leak test", "Prueba de fuga"),
                made.iter().map(|c| c.leaks.map(|leaks| if leaks { named("Leaks", "Fuga") } else { named("Good", "Buena") })),
            ),
        ],
        // The records, the melts and the housings of a melt.
        givens: &["400", "40", "10"],
        // One line for each block.
        items: [vec![INTRO], tree::steps(), forest::steps(), gradient_boosting::steps(), model_comparison::steps(), vec![CONCLUSION]]
            .into_iter()
            .flatten()
            .collect(),
    }
}

const SUMMARY: Localized = named(
    "A die-casting cell makes aluminum housings for pumps, and one in four leaks. From the records of 400 of them, a decision tree finds the rules by itself: which pressure is too low, and how fast the plunger may go in each cavity of the die. Its answers are judged on housings it had not seen, its porosity on whole new melts, and it predicts six settings the plant has not run yet.",
    "Una celda de fundición a presión hace carcasas de aluminio para bombas, y una de cada cuatro tiene fuga. Con los registros de 400 de ellas, un árbol de decisión encuentra las reglas por sí solo: qué presión es demasiado baja y qué tan rápido puede ir el pistón en cada cavidad del molde. Sus respuestas se juzgan con carcasas que no había visto, su porosidad con coladas nuevas completas, y predice seis ajustes que la planta aún no ha corrido.",
);
const INTRO: ExampleItem = note(
    "A plunger shoots molten aluminum into a steel die with four cavities, A to D, and then squeezes it hard while it freezes. The housings that come out must hold pressure, and about one in four leaks. Nobody knows why: on the floor they blame the humidity, the metal and the die in turn. The cell already records everything, so the team takes the records of 400 housings, 40 melts of 10: the squeezing pressure, the temperatures of the metal and of the die, the plunger’s speed, the seconds the metal is held in the die, the cavity and the room’s humidity, then the porosity found by weighing each housing in water, and whether it leaked. The die’s thermocouple was out for two melts, so some cells are empty. The last six rows are settings the plant has not run yet, with no answer.",
    "Un pistón inyecta aluminio fundido en un molde de acero con cuatro cavidades, de la A a la D, y luego lo aprieta con fuerza mientras se solidifica. Las carcasas que salen deben aguantar presión, y cerca de una de cada cuatro tiene fuga. Nadie sabe por qué: en la planta culpan por turnos a la humedad, al metal y al molde. La celda ya registra todo, así que el equipo toma los registros de 400 carcasas, 40 coladas de 10: la presión con que se aprieta, las temperaturas del metal y del molde, la velocidad del pistón, los segundos que el metal se sostiene en el molde, la cavidad y la humedad del cuarto; después la porosidad, que se obtiene pesando cada carcasa en agua, y si tuvo fuga. El termopar del molde falló en dos coladas, así que hay celdas vacías. Las últimas seis filas son ajustes que la planta aún no ha corrido, sin respuesta.",
);
const CONCLUSION: ExampleItem = note(
    "Findings and next steps:\n\n1. A squeeze of 61.5 MPa or less goes with leaks in every cavity. Next: set the machine’s alarm above that, and find out why the pressure sags.\n2. A plunger faster than 3.45 m/s goes with leaks in cavities B and D only. Next: look at the air vents of those two cavities, and keep the plunger slower until they are clean.\n3. The humidity never comes up. Next: stop blaming it.\n4. These are records, not an experiment, so each rule is a strong lead and not yet a proven cause. Next: run a day with the pressure and the speed set on purpose on both sides of each line, in all four cavities, and see whether the leaks follow.",
    "Hallazgos y siguientes pasos:\n\n1. Apretar con 61.5 MPa o menos va de la mano con las fugas en todas las cavidades. Siguiente paso: poner la alarma de la máquina por encima de eso y averiguar por qué baja la presión.\n2. Un pistón más rápido que 3.45 m/s va de la mano con las fugas solo en las cavidades B y D. Siguiente paso: revisar las salidas de aire de esas dos cavidades, y llevar el pistón más lento hasta que estén limpias.\n3. La humedad no aparece nunca. Siguiente paso: dejar de culparla.\n4. Son registros, no un experimento, así que cada regla es una pista fuerte y todavía no una causa demostrada. Siguiente paso: correr un día con la presión y la velocidad puestas a propósito a uno y otro lado de cada línea, en las cuatro cavidades, y ver si las fugas las siguen.",
);
