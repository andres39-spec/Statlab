//! The life-tests example's data and steps for Stat › Reliability/Survival › Accelerated life
//! testing, Regression with life data and Probit analysis: three tests harder than the street.

use super::{ExampleColumn, ExampleItem, Js, Localized, named, note, numeric, object, step, text, words};

/// Hours to failure of 15 drivers of the new design at each of three chamber temperatures, all by
/// the capacitor; 2,000 h, when the test stopped, is a driver still running. Made with NumPy's
/// `default_rng(2)` as Weibull lives of shape 4.2 whose scale is 4,300 h at 75 °C and falls with an
/// activation energy of 0.8 eV.
const HOT: [(f64, [u32; 15]); 3] = [
    (85.0, [1257, 1423, 1743, 1881, 2000, 2000, 1465, 1348, 1737, 1791, 2000, 1598, 2000, 2000, 1682]),
    (105.0, [662, 585, 665, 280, 332, 291, 464, 600, 575, 490, 532, 516, 537, 451, 441]),
    (125.0, [106, 120, 164, 146, 177, 140, 120, 154, 204, 150, 153, 114, 133, 178, 127]),
];
const HOT_END: u32 = 2000;

/// Cycles to the first cracked joint of 32 boards by the temperature swing (°C), the solder paste
/// and the board's thickness (mm); 3,000, when the test stopped, is a board with none. Made with
/// NumPy's `default_rng(2)` as Weibull lives of shape 2.8 and scale exp(9.35 − 0.022·swing), 1.57
/// times as long with paste Q and the same at either thickness.
const CYCLING: [(f64, u8, f64, f64); 32] = [
    (60.0, b'P', 1.0, 1482.0),
    (80.0, b'P', 1.0, 1150.0),
    (100.0, b'P', 1.0, 1005.0),
    (120.0, b'P', 1.0, 726.0),
    (60.0, b'Q', 1.0, 3000.0),
    (80.0, b'Q', 1.0, 3000.0),
    (100.0, b'Q', 1.0, 1214.0),
    (120.0, b'Q', 1.0, 690.0),
    (60.0, b'P', 1.6, 2408.0),
    (80.0, b'P', 1.6, 1624.0),
    (100.0, b'P', 1.6, 1587.0),
    (120.0, b'P', 1.6, 568.0),
    (60.0, b'Q', 1.6, 3000.0),
    (80.0, b'Q', 1.6, 3000.0),
    (100.0, b'Q', 1.6, 1494.0),
    (120.0, b'Q', 1.6, 1857.0),
    (60.0, b'P', 1.0, 3000.0),
    (80.0, b'P', 1.0, 2869.0),
    (100.0, b'P', 1.0, 504.0),
    (120.0, b'P', 1.0, 421.0),
    (60.0, b'Q', 1.0, 2021.0),
    (80.0, b'Q', 1.0, 2620.0),
    (100.0, b'Q', 1.0, 2486.0),
    (120.0, b'Q', 1.0, 1500.0),
    (60.0, b'P', 1.6, 2818.0),
    (80.0, b'P', 1.6, 2051.0),
    (100.0, b'P', 1.6, 1262.0),
    (120.0, b'P', 1.6, 863.0),
    (60.0, b'Q', 1.6, 3000.0),
    (80.0, b'Q', 1.6, 2432.0),
    (100.0, b'Q', 1.6, 1160.0),
    (120.0, b'Q', 1.6, 911.0),
];
const CYCLING_END: f64 = 3000.0;

/// Settings to predict: a street lamp's swing with each paste, and a mild one with paste Q.
const STREET: [(f64, u8, f64); 3] = [(60.0, b'P', 1.6), (60.0, b'Q', 1.6), (40.0, b'Q', 1.6)];

/// Drivers dead of 12 of each design after one surge of so many kilovolts, a new driver for each.
/// Made with NumPy's `default_rng(2)` as lognormal strengths of median 4.6 kV in the current design
/// and 6.2 kV in the new one, with a spread of 0.28 in their logarithms.
const SURGES: [(u8, f64, f64); 14] = [
    (b'C', 2.0, 0.0),
    (b'C', 3.0, 0.0),
    (b'C', 4.0, 4.0),
    (b'C', 5.0, 8.0),
    (b'C', 6.0, 7.0),
    (b'C', 8.0, 12.0),
    (b'C', 10.0, 12.0),
    (b'N', 2.0, 0.0),
    (b'N', 3.0, 0.0),
    (b'N', 4.0, 1.0),
    (b'N', 5.0, 1.0),
    (b'N', 6.0, 5.0),
    (b'N', 8.0, 10.0),
    (b'N', 10.0, 12.0),
];

const FAILED: Localized = Localized { en: "Failed", es: "Falló" };
const RUNNING: Localized = Localized { en: "Running", es: "Funciona" };

fn status(ended: bool) -> Option<Localized> {
    Some(if ended { RUNNING } else { FAILED })
}

pub fn columns() -> Vec<ExampleColumn> {
    let hot = || HOT.into_iter().flat_map(|(celsius, hours)| hours.map(|h| (celsius, h)));
    let paste = |letter: u8| Some(if letter == b'P' { named("P", "P") } else { named("Q", "Q") });
    vec![
        numeric("hotTemperature", named("Hot: chamber °C", "Calor: cámara °C"), hot().map(|(celsius, _)| Some(celsius))),
        numeric("hotHours", named("Hot: hours", "Calor: horas"), hot().map(|(_, hours)| Some(f64::from(hours)))),
        words("hotStatus", named("Hot: status", "Calor: estado"), hot().map(|(_, hours)| status(hours == HOT_END))),
        numeric(
            "swing",
            named("Cycling: swing °C", "Ciclos: salto °C"),
            CYCLING.iter().map(|b| Some(b.0)).chain(STREET.iter().map(|s| Some(s.0))),
        ),
        words(
            "paste",
            named("Cycling: solder paste", "Ciclos: pasta de soldar"),
            CYCLING.iter().map(|b| paste(b.1)).chain(STREET.iter().map(|s| paste(s.1))),
        ),
        numeric(
            "thickness",
            named("Cycling: board mm", "Ciclos: tarjeta mm"),
            CYCLING.iter().map(|b| Some(b.2)).chain(STREET.iter().map(|s| Some(s.2))),
        ),
        numeric("cycles", named("Cycling: cycles", "Ciclos: número"), CYCLING.map(|b| Some(b.3))),
        words("cyclingStatus", named("Cycling: status", "Ciclos: estado"), CYCLING.map(|b| status(b.3 == CYCLING_END))),
        words(
            "surgeDesign",
            named("Surge: design", "Sobretensión: diseño"),
            SURGES.map(|s| Some(if s.0 == b'C' { named("Current", "Actual") } else { named("New", "Nuevo") })),
        ),
        numeric("surge", named("Surge: kV", "Sobretensión: kV"), SURGES.map(|s| Some(s.1))),
        numeric("surged", named("Surge: drivers tried", "Sobretensión: controladores probados"), SURGES.map(|_| Some(12.0))),
        numeric("dead", named("Surge: drivers dead", "Sobretensión: controladores muertos"), SURGES.map(|s| Some(s.2))),
    ]
}

pub fn steps() -> Vec<ExampleItem> {
    let numbers = |values: &[f64]| Js::Array(values.iter().map(|&v| Js::Number(v)).collect());
    vec![
        step("stat.reliability.accelerated-life", move |c, lang| {
            object([
                ("times", text(c("hotHours"))),
                ("status", text(c("hotStatus"))),
                ("failed", text(FAILED.get(lang))),
                ("family", text("weibull")),
                ("stress", text(c("hotTemperature"))),
                ("relation", text("arrhenius")),
                ("design", numbers(&[45.0])),
                ("percents", numbers(&[1.0, 10.0, 50.0])),
                ("survivalAt", numbers(&[40000.0])),
            ])
        }),
        HEAT,
        step("stat.reliability.life-regression", move |c, lang| {
            object([
                ("times", text(c("cycles"))),
                ("status", text(c("cyclingStatus"))),
                ("failed", text(FAILED.get(lang))),
                ("family", text("weibull")),
                ("continuous", Js::Array(vec![text(c("swing")), text(c("thickness"))])),
                ("categorical", Js::Array(vec![text(c("paste"))])),
                ("predict", Js::Bool(true)),
                ("percents", numbers(&[10.0, 50.0])),
            ])
        }),
        CYCLES,
        step("stat.reliability.probit", move |c, _| {
            object([
                ("response", text(c("dead"))),
                ("trials", text(c("surged"))),
                ("stress", text(c("surge"))),
                ("group", text(c("surgeDesign"))),
                ("family", text("lognormal")),
                ("percents", numbers(&[1.0, 10.0, 50.0])),
                ("stresses", numbers(&[4.0])),
            ])
        }),
        SURGE,
    ]
}

const HEAT: ExampleItem = note(
    "A street does not run at 75 °C. A driver up there spends its nights near 45 °C, about 4000 hours a year, and nobody can wait ten years to see how it ages. The plan had shown that an oven little hotter than the street teaches almost nothing, so the maker ran three groups of 15 new drivers, hotter still, at 85, 105 and 125 °C, until their capacitors failed or 2000 hours had passed. Heat speeds up this kind of wear by a known rule, the Arrhenius relation, and the fit measures how much: an activation energy of 0.776228 eV (0.727345 to 0.82511), so an hour at 105 °C ages a capacitor as much as 89.3292 hours at 45 °C. Carried back to the street, 1 capacitor in 10 would fail by 30916.2 hours, somewhere between 22904.6 and 41730.1, which is nearly six to a little over ten years of nights. The chance of lasting 40000 hours, ten years, is 0.6561, but its range, 0.1313 to 0.9163, shows how little a test this small can say about a date so far off. Both checks pass: the three temperatures share one shape (p = 0.888) and lie on one line (p = 0.374). Even so, the street is 40 °C cooler than the coolest chamber, so the answer leans on the rule holding all the way down. The team starts a fourth group at 75 °C, which will run for 5000 hours, about seven months, and until it reports promises five years for the capacitor, not ten.",
    "En la calle no hay 75 °C. Un controlador allá arriba pasa sus noches cerca de los 45 °C, unas 4000 horas al año, y nadie puede esperar diez años para ver cómo envejece. El plan había mostrado que un horno poco más caliente que la calle no enseña casi nada, así que el fabricante probó tres grupos de 15 controladores nuevos, todavía más calientes, a 85, 105 y 125 °C, hasta que fallaron sus capacitores o pasaron 2000 horas. El calor acelera este desgaste según una regla conocida, la relación de Arrhenius, y el ajuste mide cuánto: una energía de activación de 0.776228 eV (0.727345 a 0.82511), así que una hora a 105 °C envejece un capacitor tanto como 89.3292 horas a 45 °C. De vuelta en la calle, 1 capacitor de cada 10 fallaría hacia las 30916.2 horas, en algún punto entre 22904.6 y 41730.1, que son de casi seis a poco más de diez años de noches. La probabilidad de durar 40000 horas, diez años, es 0.6561, pero su rango, 0.1313 a 0.9163, muestra lo poco que una prueba tan pequeña puede decir de una fecha tan lejana. Las dos comprobaciones salen bien: las tres temperaturas comparten una sola forma (p = 0.888) y caen en una sola recta (p = 0.374). Aun así, la calle está 40 °C más fría que la cámara menos caliente, así que la respuesta se apoya en que la regla valga hasta allá abajo. El equipo empieza un cuarto grupo a 75 °C, que correrá 5000 horas, unos siete meses, y mientras no dé resultados promete cinco años para el capacitor, no diez.",
);
const CYCLES: ExampleItem = note(
    "The other weak point is the solder, which cracks from warming up every evening and cooling down every morning. The maker put 32 boards in a chamber that swings by 60, 80, 100 or 120 °C, with two solder pastes and two board thicknesses, until a joint cracked or 3000 cycles had passed; 6 boards had no crack when it stopped, and the regression counts them as what they are. The swing matters most: each 10 °C more of it multiplies the life by 0.7932 (0.7431 to 0.8467), a loss of about a fifth. Joints made with paste Q last 1.696 times as long as those made with paste P (1.307 to 2.2), far more than luck would easily give, while the thickness of the board makes no difference these boards can show (p = 0.659). Three rows below the data ask about settings no board had a time for. With a swing of 60 °C a day, 1 joint in 10 would crack by 1550.57 cycles with paste P and by 2629.15 with paste Q, about four years and seven. For a mild street that swings by 40 °C the model says 4179.04, but no board was tried below 60 °C, so StatLab marks that row as beyond the data. The team changes to paste Q and keeps the thinner board, which is cheaper.",
    "El otro punto débil es la soldadura, que se agrieta de tanto calentarse cada noche y enfriarse cada mañana. El fabricante puso 32 tarjetas en una cámara cuya temperatura salta 60, 80, 100 o 120 °C, con dos pastas de soldar y dos espesores de tarjeta, hasta que se agrietó una soldadura o pasaron 3000 ciclos; 6 tarjetas no tenían grietas cuando se detuvo, y la regresión las cuenta como lo que son. Lo que más importa es el salto de temperatura: cada 10 °C más multiplican la vida por 0.7932 (0.7431 a 0.8467), una pérdida de cerca de una quinta parte. Las soldaduras hechas con la pasta Q duran 1.696 veces lo que las hechas con la pasta P (1.307 a 2.2), mucho más de lo que daría fácilmente el azar, mientras que el espesor de la tarjeta no hace una diferencia que estas tarjetas puedan mostrar (p = 0.659). Tres filas debajo de los datos preguntan por condiciones para las que ninguna tarjeta tenía un tiempo. Con un salto de 60 °C al día, 1 soldadura de cada 10 se agrietaría hacia los 1550.57 ciclos con la pasta P y hacia los 2629.15 con la pasta Q, unos cuatro años y siete. Para una calle templada con saltos de 40 °C el modelo dice 4179.04, pero no se probó ninguna tarjeta por debajo de 60 °C, así que StatLab marca esa fila como más allá de los datos. El equipo cambia a la pasta Q y conserva la tarjeta más delgada, que es más barata.",
);
const SURGE: ExampleItem = note(
    "Lightning nearby kills a driver in one blow, so hours say nothing about it: what counts is how big a surge a driver withstands. The maker gave one surge each to 12 new drivers of each design at each of seven voltages, from 2 to 10 kV, and then looked at whether each one was dead or alive. Nobody sees the exact voltage that would have killed a driver, but probit analysis joins all those yes and no answers into one curve for each design. Half of the current drivers would die at 4.85107 kV and half of the new ones at 6.29663, so the new design is 1.29799 times as strong (1.11784 to 1.51732). The specification asks a driver to survive 4 kV: 0.7749 of the current ones would, and 0.9621 of the new ones (0.8757 to 0.9918). That is much better, yet about 4 in 100 would still die there, and the surge that kills only 1 in 100 is 3.47546 kV, short of the 4 asked for. The team keeps the new design, gives its input a larger surge arrester, and plans the next test around 4 kV, where the question is, rather than at 2 or 10 kV, where every driver lived or every driver died.",
    "Un rayo cercano mata a un controlador de un golpe, así que las horas no dicen nada de eso: lo que cuenta es qué sobretensión soporta. El fabricante dio una sobretensión a cada uno de 12 controladores sin uso de cada diseño en cada uno de siete voltajes, de 2 a 10 kV, y después vio si cada uno estaba muerto o vivo. Nadie ve el voltaje exacto que habría matado a un controlador, pero el análisis probit une todas esas respuestas de sí y no en una curva para cada diseño. La mitad de los controladores actuales moriría a 4.85107 kV y la mitad de los nuevos a 6.29663, así que el diseño nuevo es 1.29799 veces más resistente (1.11784 a 1.51732). La especificación pide que un controlador sobreviva a 4 kV: lo haría una proporción de 0.7749 de los actuales y de 0.9621 de los nuevos (0.8757 a 0.9918). Es mucho mejor, pero cerca de 4 de cada 100 todavía morirían ahí, y la sobretensión que mata solo a 1 de cada 100 es 3.47546 kV, menos de los 4 que se piden. El equipo conserva el diseño nuevo, le pone en la entrada un supresor de sobretensiones más grande y planea la siguiente prueba alrededor de 4 kV, donde está la pregunta, y no a 2 o 10 kV, donde todos los controladores vivieron o todos murieron.",
);
