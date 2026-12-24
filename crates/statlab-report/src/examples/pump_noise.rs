//! Example 6: why are some centrifugal pumps noisy, and where do their housings leak? A
//! dominant-cause search: a components search between the quietest and the loudest pump returned
//! under warranty, a variables search over six settings of the motor's assembly, and a
//! concentration chart of the leak spots found on returned housings.

use statlab_data::worksheet::{CellValue, ColumnType, Value};

use super::example::{ColumnValues, Example, ExampleColumn, ExampleItem, note, number_cells, object, step, text};
use crate::i18n::{Lang, Localized};

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

fn numeric(key: &'static str, name: Localized, values: &[Option<f64>]) -> ExampleColumn {
    let cells: Vec<CellValue> = values.iter().map(|v| v.map(Value::Number)).collect();
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(cells)), formula: None }
}

/// A text column whose cells are each language's words, a blank where there are none.
fn words(key: &'static str, name: Localized, values: &'static [Option<(&'static str, &'static str)>]) -> ExampleColumn {
    let by_lang = move |lang: Lang| -> Vec<CellValue> {
        values.iter().map(|v| v.map(|(en, es)| Value::Text(if lang == Lang::En { en } else { es }.to_owned()))).collect()
    };
    ExampleColumn { key, name, kind: ColumnType::Text, values: Some(ColumnValues::ByLang(Box::new(by_lang))), formula: None }
}

/// The components search: stage 1 (the best and the worst pump, as built and twice rebuilt), each
/// part swapped between them, and the capping run.
const PARTS: &[Option<(&str, &str)>] = &[
    None,
    None,
    None,
    Some(("Impeller", "Impulsor")),
    Some(("Bearing", "Rodamiento")),
    Some(("Motor", "Motor")),
    Some(("Seal", "Sello")),
    Some(("Housing", "Carcasa")),
    Some(("Motor", "Motor")),
];
const PART_STAGES: [f64; 9] = [1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 3.0];
const PART_BEST: [f64; 9] = [61.2, 61.8, 61.5, 61.6, 62.0, 68.4, 61.4, 61.9, 68.7];
const PART_WORST: [f64; 9] = [68.9, 69.4, 68.6, 68.8, 69.1, 62.1, 69.0, 68.7, 61.7];

/// The variables search over the motor's assembly: stage 1 (every setting at its best level and at
/// its marginal level, three runs each), each setting swapped, and the capping run.
const SETTINGS: &[Option<(&str, &str)>] = &[
    None,
    None,
    None,
    Some(("Rotor balance", "Balanceo del rotor")),
    Some(("Bearing preload", "Precarga del rodamiento")),
    Some(("End play", "Juego axial")),
    Some(("Fan clearance", "Holgura del ventilador")),
    Some(("Coupling alignment", "Alineación del acoplamiento")),
    Some(("Mounting torque", "Par de montaje")),
    Some(("Bearing preload, Coupling alignment", "Precarga del rodamiento, Alineación del acoplamiento")),
];
const SETTING_STAGES: [f64; 10] = [1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 3.0];
const SETTING_BEST: [f64; 10] = [62.1, 62.6, 61.9, 62.4, 66.3, 62.0, 62.8, 65.2, 62.3, 70.2];
const SETTING_MARGINAL: [f64; 10] = [70.4, 69.8, 70.9, 70.1, 65.6, 70.6, 69.9, 66.0, 70.3, 62.4];

/// The housing's zones, the leak spots found on 22 returned housings and each zone's area, cm².
const ZONES: &[Option<(&str, &str)>] = &[
    Some(("Inlet flange", "Brida de entrada")),
    Some(("Outlet flange", "Brida de salida")),
    Some(("Volute top", "Voluta superior")),
    Some(("Volute bottom", "Voluta inferior")),
    Some(("Seal chamber", "Cámara del sello")),
    Some(("Drain plug", "Tapón de drenaje")),
];
const LEAKS: [f64; 6] = [3.0, 2.0, 1.0, 2.0, 13.0, 1.0];
const AREAS: [f64; 6] = [40.0, 40.0, 120.0, 120.0, 30.0, 10.0];

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

fn same(values: &[f64]) -> ColumnValues {
    ColumnValues::Same(number_cells(values.iter().copied()))
}

pub fn pump_noise() -> Example {
    Example {
        id: "pump-noise",
        file: named("pump-noise", "ruido-de-bombas"),
        title: named("Noisy pumps: a dominant-cause search", "Bombas ruidosas: una búsqueda de la causa dominante"),
        summary: named(
            "Why are some centrifugal pumps noisy, and where do their housings leak? A components search swaps the parts of the quietest and the loudest pump until the noise follows one, a variables search swaps six settings of the motor’s assembly, and a concentration chart counts the leak spots on returned housings by zone.",
            "¿Por qué algunas bombas centrífugas son ruidosas, y dónde fugan sus carcasas? Una búsqueda de componentes intercambia las piezas de la bomba más silenciosa y la más ruidosa hasta que el ruido sigue a una, una búsqueda de variables intercambia seis ajustes del ensamble del motor, y una gráfica de concentración cuenta los puntos de fuga en las carcasas devueltas por zona.",
        ),
        columns: vec![
            numeric("partStage", named("Parts stage", "Etapa de piezas"), &some(&PART_STAGES)),
            words("part", named("Part swapped", "Pieza intercambiada"), PARTS),
            numeric("partBest", named("Best pump dB(A)", "Bomba mejor dB(A)"), &some(&PART_BEST)),
            numeric("partWorst", named("Worst pump dB(A)", "Bomba peor dB(A)"), &some(&PART_WORST)),
            numeric("settingStage", named("Settings stage", "Etapa de ajustes"), &some(&SETTING_STAGES)),
            words("setting", named("Setting swapped", "Ajuste intercambiado"), SETTINGS),
            numeric("settingBest", named("Best settings dB(A)", "Ajustes mejores dB(A)"), &some(&SETTING_BEST)),
            numeric("settingMarginal", named("Marginal settings dB(A)", "Ajustes marginales dB(A)"), &some(&SETTING_MARGINAL)),
            words("zone", named("Zone", "Zona"), ZONES),
            ExampleColumn {
                key: "leaks",
                name: named("Leaks", "Fugas"),
                kind: ColumnType::Numeric,
                values: Some(same(&LEAKS)),
                formula: None,
            },
            ExampleColumn {
                key: "area",
                name: named("Area cm²", "Área cm²"),
                kind: ColumnType::Numeric,
                values: Some(same(&AREAS)),
                formula: None,
            },
        ],
        givens: &["1.25", "40", "120", "30", "10"],
        items: vec![
            INTRO,
            step("stat.dominant-cause.components-search", |c, _| {
                object([
                    ("stage", text(c("partStage"))),
                    ("name", text(c("part"))),
                    ("best", text(c("partBest"))),
                    ("worst", text(c("partWorst"))),
                ])
            }),
            COMPONENTS,
            step("stat.dominant-cause.variables-search", |c, _| {
                object([
                    ("stage", text(c("settingStage"))),
                    ("name", text(c("setting"))),
                    ("best", text(c("settingBest"))),
                    ("worst", text(c("settingMarginal"))),
                ])
            }),
            VARIABLES,
            step("stat.dominant-cause.concentration", |c, _| {
                object([("layout", text("zones")), ("zones", text(c("zone"))), ("counts", text(c("leaks"))), ("areas", text(c("area")))])
            }),
            CONCENTRATION,
            CONCLUSION,
        ],
    }
}

const INTRO: ExampleItem = note(
    "A maker of small centrifugal pumps gets warranty returns for two complaints: a loud hum and a leaking housing. Rather than guess at the cause, the quality engineer runs a dominant-cause search, which follows the difference between good and bad units until one cause carries it. Noise is measured in dB(A) one metre from the pump, so lower is better.\n\nFirst a components search between the quietest and the loudest pump (Parts stage, Part swapped, Best pump and Worst pump), then a variables search over six settings of the part it points to (Settings stage, Setting swapped, Best settings and Marginal settings), and last a concentration chart of the leak spots marked on 22 returned housings (Zone, Leaks and each zone’s Area). Each note follows the result it explains.",
    "Un fabricante de bombas centrífugas pequeñas recibe devoluciones en garantía por dos quejas: un zumbido fuerte y una carcasa que fuga. En lugar de adivinar la causa, la ingeniera de calidad hace una búsqueda de la causa dominante, que sigue la diferencia entre unidades buenas y malas hasta que una causa la lleva. El ruido se mide en dB(A) a un metro de la bomba, así que menos es mejor.\n\nPrimero una búsqueda de componentes entre la bomba más silenciosa y la más ruidosa (Etapa de piezas, Pieza intercambiada, Bomba mejor y Bomba peor), luego una búsqueda de variables sobre seis ajustes de la pieza a la que apunta (Etapa de ajustes, Ajuste intercambiado, Ajustes mejores y Ajustes marginales), y al final una gráfica de concentración de los puntos de fuga marcados en 22 carcasas devueltas (Zona, Fugas y el Área de cada zona). Cada nota va después del resultado que explica.",
);

const COMPONENTS: ExampleItem = note(
    "The components search (Stat › Dominant-Cause Tools › Components search) starts by checking that the difference lives in the parts: each pump was measured as built and after being taken apart and put back together twice. The best pump’s median is 61.5 dB(A) and the worst’s 68.9, a gap D of 7.4 against an average range d of 0.7 from rebuilding, so D/d is 10.5714, far past the 1.25 the method asks for, and every reading of the best pump is quieter than every reading of the worst. The decision limits, each median ± 1.07651, run from 60.4235 to 62.5765 dB(A) for the best pump and from 67.8235 to 69.9765 for the worst. Swapping the impeller, bearing, seal and housing left both pumps inside their limits; swapping the motor turned them around, the quiet pump reading 68.4 and the loud one 62.1. The capping run, the motor swapped back again, did the same, so the motor is the dominant cause.",
    "La búsqueda de componentes (Estadísticas › Herramientas de causa dominante › Búsqueda de componentes) empieza por comprobar que la diferencia vive en las piezas: cada bomba se midió tal como se armó y después de desarmarla y volver a armarla dos veces. La mediana de la bomba mejor es de 61.5 dB(A) y la de la peor de 68.9, una diferencia D de 7.4 contra un rango promedio d de 0.7 por el rearmado, así que D/d es de 10.5714, muy por encima de las 1.25 que pide el método, y cada lectura de la bomba mejor es más silenciosa que cada lectura de la peor. Los límites de decisión, cada mediana ± 1.07651, van de 60.4235 a 62.5765 dB(A) para la bomba mejor y de 67.8235 a 69.9765 para la peor. Intercambiar el impulsor, el rodamiento, el sello y la carcasa dejó ambas bombas dentro de sus límites; intercambiar el motor las invirtió, la bomba silenciosa marcó 68.4 y la ruidosa 62.1. La corrida de confirmación, el motor intercambiado otra vez, hizo lo mismo, así que el motor es la causa dominante.",
);

const VARIABLES: ExampleItem = note(
    "Which of the motor’s assembly settings makes it hum? The variables search (Stat › Dominant-Cause Tools › Variables search) builds motors with all six settings at their best level and with all six at their marginal level, three of each: medians of 62.1 and 70.4 dB(A), D = 8.3 against d = 0.9, D/d = 9.22222. Then each setting is swapped on its own. Rotor balance, end play, fan clearance and mounting torque leave both sides inside their limits, so they can be set aside. Bearing preload and coupling alignment each move both sides out of their limits without turning them around: each plays a part, but neither carries the noise alone. The capping run swaps the two together and turns the results fully around, 70.2 and 62.4 dB(A), so between them they carry the whole difference. Reading every run as a small factorial of those two, moving the preload from its marginal level to its best lowers the noise by 4.36 dB(A) and the alignment by 3.61, each far beyond the noise (t = −15.63 and −12.94); their interaction, 0.52, is within it (p = 0.136), so each acts largely on its own.",
    "¿Cuál de los ajustes del ensamble del motor lo hace zumbar? La búsqueda de variables (Estadísticas › Herramientas de causa dominante › Búsqueda de variables) arma motores con los seis ajustes en su nivel mejor y con los seis en su nivel marginal, tres de cada uno: medianas de 62.1 y 70.4 dB(A), D = 8.3 contra d = 0.9, D/d = 9.22222. Luego se intercambia cada ajuste por separado. El balanceo del rotor, el juego axial, la holgura del ventilador y el par de montaje dejan ambos lados dentro de sus límites, así que pueden descartarse. La precarga del rodamiento y la alineación del acoplamiento sacan cada una ambos lados de sus límites sin invertirlos: cada una tiene un papel, pero ninguna lleva el ruido sola. La corrida de confirmación intercambia las dos juntas e invierte por completo los resultados, 70.2 y 62.4 dB(A), así que entre las dos llevan toda la diferencia. Leyendo cada corrida como un pequeño factorial de esas dos, pasar la precarga de su nivel marginal al mejor baja el ruido 4.36 dB(A) y la alineación 3.61, cada una muy por encima del ruido (t = −15.63 y −12.94); su interacción, 0.52, queda dentro de él (p = 0.136), así que cada una actúa en buena parte por su cuenta.",
);

const CONCENTRATION: ExampleItem = note(
    "Where do the housings leak? The concentration chart (Stat › Dominant-Cause Tools › Concentration chart) counts the 22 leak spots by zone, each zone weighed by its area, so the two large volute zones, 120 cm² each, are expected to hold the most. They do not: the seal chamber, 30 cm² of the housing, holds 13 leaks where an even spread would put 1.833, 7.091 times as many, 59.09% of the leaks on 8.33% of the area. The test of an even spread gives a chi-square of 77.8182 on 5 degrees of freedom; with some zones expecting fewer than 5 leaks the exact chance, counting every way 22 leaks can fall, is less than once in a million. The leaks gather at the seal chamber, which points to the seal’s seat or the way the seal is pressed in, not to porous castings, which would leak anywhere.",
    "¿Dónde fugan las carcasas? La gráfica de concentración (Estadísticas › Herramientas de causa dominante › Gráfica de concentración) cuenta los 22 puntos de fuga por zona, cada zona pesada por su área, así que se espera que las dos zonas grandes de la voluta, de 120 cm² cada una, tengan más. No es así: la cámara del sello, 30 cm² de la carcasa, tiene 13 fugas donde una distribución pareja pondría 1.833, 7.091 veces más, el 59.09% de las fugas en el 8.33% del área. La prueba de una distribución pareja da una chi-cuadrada de 77.8182 con 5 grados de libertad; como algunas zonas esperan menos de 5 fugas, la probabilidad exacta, que cuenta cada forma en que pueden caer 22 fugas, es de menos de una vez en un millón. Las fugas se juntan en la cámara del sello, lo que apunta al asiento del sello o a la forma de prensarlo, no a fundiciones porosas, que fugarían en cualquier parte.",
);

const CONCLUSION: ExampleItem = note(
    "Conclusion: the noise follows the motor, and within the motor two assembly settings, the bearing preload and the coupling alignment, carry the whole difference between a quiet pump and a loud one. Next, set realistic tolerances for those two and lock them in at assembly; the leaks are a separate cause, gathered at the seal chamber.",
    "Conclusión: el ruido sigue al motor, y dentro del motor dos ajustes del ensamble, la precarga del rodamiento y la alineación del acoplamiento, llevan toda la diferencia entre una bomba silenciosa y una ruidosa. Lo siguiente es fijar tolerancias realistas para esos dos y asegurarlas en el ensamble; las fugas son otra causa, juntas en la cámara del sello.",
);
