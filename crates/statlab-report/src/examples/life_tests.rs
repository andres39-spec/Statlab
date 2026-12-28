//! Example 9: how long does an LED driver last? A maker of drivers for street lights tests its
//! current design against a new one, and follows the question from the test chamber to the field
//! (P11's reliability commands).
//!
//! Each command's columns and steps are a block of their own, a file in `life_tests/` with
//! `columns()` and `steps()`, listed below (the story takes the test plans before the hot tests, and the returns and the gel last):
//!
//! - `distribution.rs`: 40 drivers of each design at full load in a 75 °C chamber until they fail or
//!   the test ends, with what failed; a damp-heat test looked at only now and then; and 12 drivers
//!   of the new design, sealed, none of which has failed.
//! - `field.rs`: 60 drivers in the street with their case's temperature, mains voltage and capacitor's
//!   maker, to see what makes one fail sooner, and the repairs of the cabinets that feed the lights.
//! - `stress.rs`: drivers run hotter than any street until they fail, boards cycled hot and cold until
//!   a solder joint cracks, and drivers hit once by a surge.
//! - `plans.rs`: how many drivers a test needs to show that they last, or to say how long at the
//!   street's temperature; eight months of shipments and returns; and the sealing gel's strength
//!   over 18 months in its cartridge.

use statlab_data::json::Js;
use statlab_data::worksheet::{CellValue, ColumnType, Value};

use super::example::{ColumnValues, Example, ExampleColumn, ExampleItem, list, note, number, object, step, text};
use crate::i18n::{Lang, Localized};

mod distribution;
mod field;
mod plans;
mod stress;

fn named(en: &'static str, es: &'static str) -> Localized {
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

pub fn life_tests() -> Example {
    Example {
        id: "life-tests",
        file: named("life-tests", "pruebas-de-vida"),
        title: named("How long does an LED driver last?", "¿Cuánto dura un controlador LED?"),
        summary: named(
            "A maker of drivers for LED street lights tests its current design against a new one, with drivers still running when the test ends: how long they last, what fails, which design lasts longer, what a test without a single failure can promise, how long a hot test says they last on the street, what makes them fail sooner in service, what surge they withstand, whether the cabinets that feed them wear out, how many will come back under warranty, and how long the sealing gel keeps.",
            "Un fabricante de controladores para luminarias LED de alumbrado público prueba su diseño actual contra uno nuevo, con controladores que siguen funcionando cuando termina la prueba: cuánto duran, qué falla, qué diseño dura más, qué puede prometer una prueba sin una sola falla, cuánto duran en la calle según una prueba en caliente, qué hace que fallen antes en servicio, qué sobretensión soportan, si se desgastan los gabinetes que los alimentan, cuántos volverán en garantía y cuánto se conserva el gel sellador.",
        ),
        // One line for each block.
        columns: [distribution::columns(), field::columns(), stress::columns(), plans::columns()].into_iter().flatten().collect(),
        // One line for each block.
        givens: &[
            // The chamber's temperature, the test's end, when some were taken out for a look, and two
            // drivers' hours.
            "75", "3000", "1000", "354", "2896", "2000",
            // The harsher tests: a year of nights and the hot test's end in hours, its drivers at each
            // temperature, the next group's hours, and the boards, their swings and their drivers a surge.
            "4000", "2000", "5000", "15", "75", "32", "80", "100", "120", "12",
        ],
        items: [
            vec![INTRO],
            distribution::steps(),
            plans::test_steps(),
            stress::steps(),
            field::steps(),
            plans::returns_and_gel_steps(),
            vec![CONCLUSION],
        ]
        .into_iter()
        .flatten()
        .collect(),
    }
}

const INTRO: ExampleItem = note(
    "A driver turns the mains into the steady current an LED street light needs, and when it dies the street goes dark and a truck has to go out. The maker wants to know how long its drivers last, and whether a new design with a better capacitor lasts longer. The worksheet has a test of 40 drivers of each design, run at full load in a chamber at 75 °C: the hours each one ran, whether it failed or was still running when it was taken out, and what failed. The test ended at 3000 hours, and two drivers of each design were taken out at 1000 hours for a look inside, still working. Beside it are a second test, in damp heat, where drivers of the new design were checked only now and then, and a third of drivers sealed against moisture.",
    "Un controlador convierte la corriente de la red en la corriente estable que necesita una luminaria LED, y cuando muere la calle se queda a oscuras y tiene que salir una camioneta. El fabricante quiere saber cuánto duran sus controladores, y si un diseño nuevo con un capacitor mejor dura más. La hoja tiene una prueba de 40 controladores de cada diseño, a plena carga en una cámara a 75 °C: las horas que funcionó cada uno, si falló o seguía funcionando cuando se sacó, y qué falló. La prueba terminó a las 3000 horas, y dos controladores de cada diseño se sacaron a las 1000 horas para verlos por dentro, todavía funcionando. A un lado hay una segunda prueba, en calor húmedo, en la que los controladores del diseño nuevo se revisaban solo de vez en cuando, y una tercera de controladores sellados contra la humedad.",
);

const CONCLUSION: ExampleItem = note(
    "Findings and next steps:\n\n1. The new design's typical driver lasts about 1.81 times as long, but its first failures come no later than before. Next: do not promise a longer warranty yet.\n2. The early failures of both designs are solder joints. Next: look at the solder of the drivers that died first, fix the process, and test 40 more.\n3. Damp heat wears out the new drivers in less than a third of the time they last dry. Next: seal them, and keep the 12 sealed ones running until some fail, so that their own shape replaces the one assumed.\n4. On the street, heat and a high mains make drivers fail sooner, and vented cabinets need their repairs closer together as they age. Next: vent the drivers' cases, not the cabinets, and overhaul the vented cabinets by their hours.\n5. Carried back to the street, the hot test gives the new capacitor about six to ten years before 1 in 10 fails. Next: promise five, and run a group at 75 °C.\n6. Solder paste Q makes joints last about 1.7 times as long, and the new design survives a 4 kV surge about 96 times in 100. Next: change to paste Q and give the input a larger surge arrester.\n7. About 249 more drivers should come back in the next six months, and the sealing gel has been seen to hold for 18. Next: set aside 14800 for the returns, and stamp the cartridges with 18 months.",
    "Hallazgos y siguientes pasos:\n\n1. El controlador típico del diseño nuevo dura unas 1.81 veces más, pero sus primeras fallas no llegan más tarde que antes. Siguiente paso: todavía no prometer una garantía más larga.\n2. Las fallas tempranas de ambos diseños son soldaduras. Siguiente paso: revisar la soldadura de los controladores que murieron primero, corregir el proceso y probar otros 40.\n3. El calor húmedo desgasta los controladores nuevos en menos de la tercera parte del tiempo que duran en seco. Siguiente paso: sellarlos, y dejar funcionando los 12 sellados hasta que fallen algunos, para que su propia forma sustituya a la supuesta.\n4. En la calle, el calor y una red alta hacen que los controladores fallen antes, y los gabinetes con rejillas necesitan reparaciones cada vez más seguidas con la edad. Siguiente paso: ventilar las carcasas de los controladores, no los gabinetes, y reacondicionar por horas los gabinetes con rejillas.\n5. Llevada de vuelta a la calle, la prueba en caliente le da al capacitor nuevo de unos seis a diez años antes de que falle 1 de cada 10. Siguiente paso: prometer cinco, y probar un grupo a 75 °C.\n6. La pasta de soldar Q hace que las soldaduras duren cerca de 1.7 veces más, y el diseño nuevo sobrevive a una sobretensión de 4 kV unas 96 veces de cada 100. Siguiente paso: cambiar a la pasta Q y poner en la entrada un supresor de sobretensiones más grande.\n7. En los próximos seis meses deberían volver unos 249 controladores más, y se ha visto que el gel sellador aguanta 18. Siguiente paso: apartar 14800 para las devoluciones, y marcar los cartuchos con 18 meses.",
);
