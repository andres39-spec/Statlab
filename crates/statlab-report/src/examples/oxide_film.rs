//! Example 8: a furnace that grows a thin oxide film on silicon wafers. The film's thickness at 13
//! sites on three wafers of one load, the electrical test of every die of one wafer, and the
//! furnace's log of a day, minute by minute: the data of P10's wafer plot and binned scatterplot.

use statlab_core::random::{Random, create_random};
use statlab_data::json::Js;
use statlab_data::worksheet::{CellValue, ColumnType, Value};

use super::example::{ColumnValues, Example, ExampleColumn, ExampleItem, names, note, number, object, step, text, text_cells};
use crate::i18n::{Lang, Localized};

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

fn numeric(key: &'static str, name: Localized, values: impl IntoIterator<Item = f64>) -> ExampleColumn {
    let cells: Vec<CellValue> = values.into_iter().map(|v| Some(Value::Number(v))).collect();
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(cells)), formula: None }
}

/// The 13 sites measured on every 200 mm wafer, mm from its center.
const SITES: [(f64, f64); 13] = [
    (0.0, 0.0),
    (0.0, 45.0),
    (45.0, 0.0),
    (0.0, -45.0),
    (-45.0, 0.0),
    (0.0, 90.0),
    (64.0, 64.0),
    (90.0, 0.0),
    (64.0, -64.0),
    (0.0, -90.0),
    (-64.0, -64.0),
    (-90.0, 0.0),
    (-64.0, 64.0),
];

/// The film's thickness, nm, on the wafers at the front, the middle and the back of the load.
const THICKNESS: [[f64; 13]; 3] = [
    [101.1, 100.6, 101.3, 100.7, 100.0, 98.9, 99.5, 99.8, 99.4, 99.0, 98.3, 98.2, 98.3],
    [101.7, 101.5, 102.0, 101.3, 100.8, 99.9, 100.5, 100.9, 100.2, 99.7, 99.4, 99.1, 99.5],
    [102.7, 101.9, 102.2, 102.3, 101.5, 100.0, 100.5, 100.9, 100.7, 100.1, 99.6, 99.4, 99.7],
];

/// The dies of one wafer, row by row from the top: passed (.), leaked (L) or shorted (S).
const DIES: &str =
    "......S....LL.S....LL.S........S.......S.L..........S..L..L........LL...........LL.........LL..........LL......LL........";

/// The dies' centers: a square grid of 15 mm, those within 92 mm of the wafer's center.
fn die_places() -> Vec<(f64, f64)> {
    let mut places = Vec::new();
    for up in (-6..=6).rev() {
        for across in -6..=6 {
            let (x, y) = (15.0 * f64::from(across), 15.0 * f64::from(up));
            if x * x + y * y <= 92.0 * 92.0 {
                places.push((x, y));
            }
        }
    }
    places
}

fn die_result(letter: u8, lang: Lang) -> &'static str {
    match (letter, lang) {
        (b'L', Lang::En) => "Leakage",
        (b'L', Lang::Es) => "Fuga",
        (b'S', Lang::En) => "Short",
        (b'S', Lang::Es) => "Corto",
        (_, Lang::En) => "Pass",
        (_, Lang::Es) => "Pasa",
    }
}

/// The furnace's log: 1,440 minutes with a load every 240, each load cooling the tube by some 7 °C
/// for 35 minutes, and the film's growth rate beside the temperature (seeded, so the same every
/// time; sums of uniform draws, so the same on every machine).
fn furnace_log() -> (Vec<f64>, Vec<f64>) {
    let mut random = create_random(900);
    let mut noise = || (0..12).map(|_| random.next()).sum::<f64>() - 6.0;
    let (mut temperature, mut rate) = (Vec::new(), Vec::new());
    for minute in 0..1440 {
        let since = f64::from(minute % 240);
        let warming = if since < 35.0 { 7.0 * (1.0 - since / 35.0) } else { 0.0 };
        let t = ((900.0 - warming + 0.5 * noise()) * 10.0).round() / 10.0;
        temperature.push(t);
        rate.push(((0.5 + 0.0045 * (t - 900.0) + 0.006 * noise()) * 1000.0).round() / 1000.0);
    }
    (temperature, rate)
}

pub fn oxide_film() -> Example {
    let (temperature, rate) = furnace_log();
    let dies = die_places();
    Example {
        id: "oxide-film",
        file: named("oxide-film", "pelicula-de-oxido"),
        title: named("An uneven oxide film on wafers", "Una película de óxido dispareja en obleas"),
        summary: named(
            "Why do the chips at one edge of the wafer fail? A furnace grows a thin film on silicon wafers: wafer maps of its thickness at 13 sites on three wafers, one by one and stacked, a map of the electrical test of 121 dies, and a day of the furnace’s log, 1,440 minutes, as a binned scatterplot.",
            "¿Por qué fallan los chips de un borde de la oblea? Un horno hace crecer una película delgada en obleas de silicio: mapas de su espesor en 13 sitios de tres obleas, una por una y apiladas, un mapa de la prueba eléctrica de 121 dados, y un día del registro del horno, 1,440 minutos, como gráfica de dispersión agrupada.",
        ),
        columns: vec![
            ExampleColumn {
                key: "wafer",
                name: named("Wafer", "Oblea"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::ByLang(Box::new(|lang| {
                    let names = if lang == Lang::En { ["1 Front", "2 Middle", "3 Back"] } else { ["1 Frente", "2 Medio", "3 Fondo"] };
                    text_cells(names.into_iter().flat_map(|name| [name; 13]))
                }))),
                formula: None,
            },
            numeric("siteX", named("Site X mm", "Sitio X mm"), (0..3).flat_map(|_| SITES.map(|(x, _)| x))),
            numeric("siteY", named("Site Y mm", "Sitio Y mm"), (0..3).flat_map(|_| SITES.map(|(_, y)| y))),
            numeric("film", named("Film nm", "Película nm"), THICKNESS.into_iter().flatten()),
            numeric("dieX", named("Die X mm", "Dado X mm"), dies.iter().map(|die| die.0).collect::<Vec<_>>()),
            numeric("dieY", named("Die Y mm", "Dado Y mm"), dies.iter().map(|die| die.1).collect::<Vec<_>>()),
            ExampleColumn {
                key: "result",
                name: named("Die test", "Prueba del dado"),
                kind: ColumnType::Text,
                values: Some(ColumnValues::ByLang(Box::new(|lang| text_cells(DIES.bytes().map(|die| die_result(die, lang)))))),
                formula: None,
            },
            numeric("tube", named("Tube °C", "Tubo °C"), temperature),
            numeric("rate", named("Growth nm/min", "Crecimiento nm/min"), rate),
        ],
        givens: &["200", "121", "1440", "240", "35"],
        items: vec![
            INTRO,
            step("graph.advanced.wafer", |c, _| {
                object([
                    ("x", text(c("siteX"))),
                    ("y", text(c("siteY"))),
                    ("value", text(c("film"))),
                    ("wafer", text(c("wafer"))),
                    ("diameter", number(200.0)),
                    ("scale", text("diverging")),
                    ("target", number(100.0)),
                ])
            }),
            EACH,
            step("graph.advanced.wafer", |c, _| {
                object([
                    ("x", text(c("siteX"))),
                    ("y", text(c("siteY"))),
                    ("value", text(c("film"))),
                    ("wafer", text(c("wafer"))),
                    ("layout", text("stack")),
                    ("diameter", number(200.0)),
                    ("smooth", Js::Bool(true)),
                ])
            }),
            STACK,
            step("graph.advanced.wafer", |c, _| {
                object([
                    ("x", text(c("dieX"))),
                    ("y", text(c("dieY"))),
                    ("measure", text("code")),
                    ("value", text(c("result"))),
                    ("diameter", number(200.0)),
                ])
            }),
            YIELD,
            step("graph.advanced.binned-scatterplot", |c, _| {
                object([("y", text(c("rate"))), ("x", text(c("tube"))), ("means", Js::Bool(true)), ("scale", text("log"))])
            }),
            LOG,
            // P11: the Johnson transformation.
            step("stat.quality.johnson", |c, _| object([("columns", names(c, ["tube"]))])),
            TUBE_JOHNSON,
            CONCLUSION,
        ],
    }
}

const INTRO: ExampleItem = note(
    "A furnace grows a thin insulating film of silicon oxide, meant to be 100 nm thick, on 200 mm silicon wafers, and too many chips fail their electrical test. The worksheet has the film’s thickness at 13 sites of three wafers of one load, at the front, the middle and the back of the tube; the test of each of the 121 dies of one wafer; and the furnace’s own log of a day, the tube’s temperature and the film’s growth rate at each of 1440 minutes. All positions are in mm from the wafer’s center, with its notch at the bottom.",
    "Un horno hace crecer una película aislante delgada de óxido de silicio, que debe medir 100 nm, en obleas de silicio de 200 mm, y demasiados chips fallan su prueba eléctrica. La hoja tiene el espesor de la película en 13 sitios de tres obleas de una carga, al frente, en medio y al fondo del tubo; la prueba de cada uno de los 121 dados de una oblea; y el registro del propio horno durante un día, la temperatura del tubo y la velocidad de crecimiento de la película en cada uno de 1440 minutos. Todas las posiciones van en mm desde el centro de la oblea, con su muesca abajo.",
);
const EACH: ExampleItem = note(
    "The wafer plot (Graph › Advanced plots › Wafer plot) puts each reading at its place, blue below the 100 nm target and orange above it, all three wafers on one scale. The averages, 99.6231 at the front, 100.5 in the middle and 100.8846 at the back, look fine, and hide the pattern: on every wafer the center is thicker than the edge, by 2.77 nm on the first, and the film leans toward the right, by 1.91 nm from edge to edge. The thinnest site of each wafer is at its left edge: 98.2, 99.1 and 99.4 nm.",
    "La gráfica de oblea (Gráfica › Gráficas avanzadas › Gráfica de oblea) pone cada lectura en su lugar, azul por debajo del objetivo de 100 nm y naranja por encima, las tres obleas con una misma escala. Los promedios, 99.6231 al frente, 100.5 en medio y 100.8846 al fondo, se ven bien, y esconden el patrón: en cada oblea el centro es más grueso que el borde, por 2.77 nm en la primera, y la película se inclina hacia la derecha, 1.91 nm de borde a borde. El sitio más delgado de cada oblea está en su borde izquierdo: 98.2, 99.1 y 99.4 nm.",
);
const STACK: ExampleItem = note(
    "Stacked, each site shows its mean over the three wafers, so what they share stands out and what belongs to one wafer fades: the dome (2.74 nm) and the lean toward the right (1.76 nm) are both still there. A pattern that comes back in the same place on every wafer points to the furnace, the gas entering from one side or the wafers sitting off center, rather than to the wafers. The shading between the 13 sites is interpolated: only the circles were measured.",
    "Apiladas, cada sitio muestra su media entre las tres obleas, así que lo que comparten resalta y lo propio de una sola se desvanece: el domo (2.74 nm) y la inclinación hacia la derecha (1.76 nm) siguen ahí. Un patrón que vuelve en el mismo lugar en cada oblea señala al horno, al gas que entra por un lado o a las obleas mal centradas, más que a las obleas. El sombreado entre los 13 sitios es interpolado: solo los círculos se midieron.",
);
const YIELD: ExampleItem = note(
    "Do the failures follow the film? The same plot with **Pass or fail, or a bin code** maps the electrical test: 98 of the 121 dies pass, 80.99%, and 17 of the 23 failures are leakage, the failure a thin film would give. They crowd the left edge, where the film is thinnest. The outer ring yields 66.67% and the lower left quadrant 60.00%, both further below the rest than luck would easily give, even counting that the lowest ring and quadrant were picked by looking. The 6 shorts are scattered, a different problem.",
    "¿Las fallas siguen a la película? La misma gráfica con **Pasa o falla, o un código** hace el mapa de la prueba eléctrica: 98 de los 121 dados pasan, 80.99%, y 17 de las 23 fallas son fugas, la falla que daría una película delgada. Se amontonan en el borde izquierdo, donde la película es más delgada. El anillo de afuera rinde 66.67% y el cuadrante de abajo a la izquierda 60.00%, ambos más por debajo del resto de lo que el azar daría fácilmente, aun contando que el anillo y el cuadrante más bajos se eligieron mirando. Los 6 cortos están dispersos, un problema distinto.",
);
const LOG: ExampleItem = note(
    "The furnace writes its temperature and growth rate every minute, 1440 points that would cover one another in a scatterplot. The binned scatterplot (Graph › Advanced plots › Binned scatterplot) colors each small box by how many minutes fall in it, on a logarithmic scale so the rare ones show too. The furnace spends most of the day in a few boxes around 900 °C, and a faint tail runs down to about 893 °C: the first 35 minutes after each load, one every 240 minutes, when the cold wafers cool the tube. The growth rate follows the temperature, 0.0045 nm/min more for each °C (r = 0.756), so the film grown while the tube recovers is thinner than the recipe expects. The means in each strip, drawn as circles, follow the line.",
    "El horno escribe su temperatura y su velocidad de crecimiento cada minuto, 1440 puntos que se taparían entre sí en una gráfica de dispersión. La gráfica de dispersión agrupada (Gráfica › Gráficas avanzadas › Gráfica de dispersión agrupada) colorea cada cuadrito según cuántos minutos caen en él, con una escala logarítmica para que también se vean los pocos frecuentes. El horno pasa la mayor parte del día en unos cuantos cuadros alrededor de 900 °C, y una cola tenue baja hasta unos 893 °C: los primeros 35 minutos después de cada carga, una cada 240 minutos, cuando las obleas frías enfrían el tubo. La velocidad de crecimiento sigue a la temperatura, 0.0045 nm/min más por cada °C (r = 0.756), así que la película que crece mientras el tubo se recupera es más delgada de lo que espera la receta. Las medias de cada franja, dibujadas como círculos, siguen la recta.",
);
const TUBE_JOHNSON: ExampleItem = note(
    "Could the temperature at least be made bell-shaped, so that the usual limits and charts apply to it? The Johnson transformation (Stat › Quality Tools › Johnson transformation) tries its curves on the 1440 minutes, and none will do: even the best leaves the normality test’s p below 0.005, so StatLab gives none. No formula repairs a mixture. The log holds two furnaces, one at rest around 900 °C and one still warming up after a load, and they have to be split before either can be described.",
    "¿Se podría al menos dar a la temperatura forma de campana, para usar con ella los límites y las gráficas de siempre? La transformación de Johnson (Estadísticas › Herramientas de calidad › Transformación de Johnson) prueba sus curvas con los 1440 minutos y ninguna sirve: aun con la mejor, el valor p de la prueba de normalidad queda por debajo de 0.005, así que StatLab no da ninguna. Ninguna fórmula arregla una mezcla. El registro contiene dos hornos, uno en reposo alrededor de 900 °C y otro que todavía se calienta después de una carga, y hay que separarlos antes de describir cualquiera de los dos.",
);
const CONCLUSION: ExampleItem = note(
    "Findings and next steps:\n\n1. Every wafer has the same dome and the same thin left edge, so the cause is in the furnace, not in one wafer. Next: turn a few wafers half a turn in the boat; if the thin side stays on the left of the tube, the gas flow or the boat’s position is the suspect.\n2. The leakage failures sit where the film is thinnest. That is a lead, not proof: map the film and the electrical test of the same wafers, more than one, and see whether they match again.\n3. The tube takes about half an hour to recover after each load. Next: start the growth step only once the temperature is back.",
    "Hallazgos y siguientes pasos:\n\n1. Todas las obleas tienen el mismo domo y el mismo borde izquierdo delgado, así que la causa está en el horno, no en una oblea. Siguiente paso: girar media vuelta algunas obleas en el soporte; si el lado delgado se queda a la izquierda del tubo, el flujo de gas o la posición del soporte es el sospechoso.\n2. Las fallas por fuga están donde la película es más delgada. Eso es una pista, no una prueba: hacer el mapa de la película y de la prueba eléctrica de las mismas obleas, más de una, y ver si coinciden otra vez.\n3. El tubo tarda una media hora en recuperarse después de cada carga. Siguiente paso: empezar el crecimiento solo cuando la temperatura haya vuelto.",
);
