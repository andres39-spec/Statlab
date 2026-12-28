//! The life-tests example's data and steps for Stat › Reliability/Survival › Test plans, Warranty
//! analysis and Stability study.

use super::{ExampleColumn, ExampleItem, Js, Localized, named, note, numeric, object, step, text, words};

const fn both(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

/// Drivers of the current design shipped in each of the last eight months, and how many came back
/// in each month since. Made with NumPy's `default_rng(11)`, a Weibull life of shape 1.2 and scale
/// 400 months in the field a driver.
const SHIPPED: [(Localized, f64, &[f64]); 8] = [
    (both("May", "May"), 2600.0, &[0.0, 5.0, 2.0, 3.0, 2.0, 6.0, 4.0, 4.0]),
    (both("Jun", "Jun"), 2900.0, &[3.0, 3.0, 0.0, 3.0, 2.0, 3.0, 1.0]),
    (both("Jul", "Jul"), 3100.0, &[1.0, 1.0, 2.0, 2.0, 7.0, 2.0]),
    (both("Aug", "Ago"), 2800.0, &[2.0, 2.0, 4.0, 2.0, 4.0]),
    (both("Sep", "Sep"), 3000.0, &[2.0, 3.0, 5.0, 3.0]),
    (both("Oct", "Oct"), 3300.0, &[3.0, 6.0, 4.0]),
    (both("Nov", "Nov"), 3200.0, &[2.0, 3.0]),
    (both("Dec", "Dic"), 3400.0, &[3.0]),
];

const MONTHS: [(&str, Localized); 8] = [
    ("back1", both("Returns: month 1", "Devueltos: mes 1")),
    ("back2", both("Returns: month 2", "Devueltos: mes 2")),
    ("back3", both("Returns: month 3", "Devueltos: mes 3")),
    ("back4", both("Returns: month 4", "Devueltos: mes 4")),
    ("back5", both("Returns: month 5", "Devueltos: mes 5")),
    ("back6", both("Returns: month 6", "Devueltos: mes 6")),
    ("back7", both("Returns: month 7", "Devueltos: mes 7")),
    ("back8", both("Returns: month 8", "Devueltos: mes 8")),
];

/// The strength in MPa of the gel that seals a driver, six lots of it kept in their cartridges and
/// tested at 0, 3, 6, 9, 12 and 18 months. Made with NumPy's `default_rng(11)`: each lot starts at
/// 1.62 ± 0.03 and loses 0.0125 ± 0.0012 a month, with a scatter of 0.02.
const AGES: [f64; 6] = [0.0, 3.0, 6.0, 9.0, 12.0, 18.0];
const GEL: [(&str, [f64; 6]); 6] = [
    ("A", [1.65, 1.58, 1.55, 1.51, 1.5, 1.42]),
    ("B", [1.67, 1.6, 1.57, 1.51, 1.46, 1.39]),
    ("C", [1.64, 1.62, 1.55, 1.5, 1.5, 1.4]),
    ("D", [1.55, 1.5, 1.45, 1.44, 1.42, 1.32]),
    ("E", [1.61, 1.56, 1.54, 1.51, 1.45, 1.36]),
    ("F", [1.65, 1.57, 1.54, 1.5, 1.45, 1.41]),
];

pub fn columns() -> Vec<ExampleColumn> {
    let mut columns = vec![
        words("batch", named("Returns: shipped in", "Devueltos: enviados en"), SHIPPED.map(|(month, ..)| Some(month))),
        numeric("shipped", named("Returns: drivers shipped", "Devueltos: controladores enviados"), SHIPPED.map(|(_, n, _)| Some(n))),
    ];
    columns
        .extend(MONTHS.into_iter().enumerate().map(|(k, (key, name))| numeric(key, name, SHIPPED.map(|(.., back)| back.get(k).copied()))));
    let gel = || GEL.into_iter().flat_map(|(lot, values)| AGES.into_iter().zip(values).map(move |(age, value)| (lot, age, value)));
    columns.extend([
        words("gelLot", named("Gel: lot", "Gel: lote"), gel().map(|(lot, ..)| Some(named(lot, lot)))),
        numeric("gelMonths", named("Gel: months stored", "Gel: meses guardado"), gel().map(|(_, age, _)| Some(age))),
        numeric("gelStrength", named("Gel: strength MPa", "Gel: resistencia MPa"), gel().map(|(.., value)| Some(value))),
    ]);
    columns
}

fn n(value: f64) -> Js {
    Js::Number(value)
}

fn numbers(values: &[f64]) -> Js {
    Js::Array(values.iter().copied().map(Js::Number).collect())
}

/// Before the tests: how many capacitors they need, and what mild ovens would teach.
pub fn test_steps() -> Vec<ExampleItem> {
    vec![
        PLANS,
        step("stat.reliability.test-plans", |_, _| {
            object([
                ("plan", text("demonstration")),
                ("family", text("weibull")),
                ("shape", n(4.0)),
                ("level", n(90.0)),
                ("goal", text("reliability")),
                ("value", n(2000.0)),
                ("at", n(90.0)),
                ("failures", numbers(&[0.0, 1.0])),
                ("times", numbers(&[2000.0, 3000.0])),
            ])
        }),
        DEMONSTRATED,
        step("stat.reliability.test-plans", |_, _| {
            object([
                ("plan", text("accelerated")),
                ("family", text("weibull")),
                ("shape", n(4.0)),
                ("target", text("percentile")),
                ("targetAt", n(10.0)),
                ("points", Js::Array(vec![object([("percent", n(50.0)), ("time", n(4000.0)), ("stress", n(75.0))])])),
                ("slope", n(0.9)),
                ("censor", text("time")),
                ("stops", numbers(&[3000.0])),
                ("sizes", numbers(&[60.0, 120.0])),
                ("relation", text("arrhenius")),
                ("design", n(45.0)),
                ("stresses", numbers(&[65.0, 75.0, 85.0])),
                ("allocation", text("equal")),
            ])
        }),
        ACCELERATED,
    ]
}

/// The returns under warranty and the sealing gel's shelf life.
pub fn returns_and_gel_steps() -> Vec<ExampleItem> {
    vec![
        step("stat.reliability.warranty", |c, _| {
            object([
                ("layout", text("triangle")),
                ("shipments", text(c("shipped"))),
                ("returns", Js::Array(MONTHS.iter().map(|(key, _)| text(c(key))).collect())),
                ("warranty", n(36.0)),
                ("unit", text("month")),
                ("periods", n(6.0)),
                ("production", numbers(&[3400.0])),
                ("cost", n(45.0)),
            ])
        }),
        RETURNS,
        step("stat.reliability.stability", |c, _| {
            object([("response", text(c("gelStrength"))), ("time", text(c("gelMonths"))), ("batch", text(c("gelLot"))), ("lower", n(1.2))])
        }),
        LOTS,
        step("stat.reliability.stability", |c, _| {
            object([
                ("response", text(c("gelStrength"))),
                ("time", text(c("gelMonths"))),
                ("batch", text(c("gelLot"))),
                ("batches", text("random")),
                ("percent", n(95.0)),
                ("lower", n(1.2)),
            ])
        }),
        GEL_LIFE,
    ]
}

const PLANS: ExampleItem = note(
    "Three questions are left before the new design ships: what a test must do to show that its capacitor is good enough, how long that capacitor lasts at the street's temperature, and what is already happening to the drivers in the field. First the test. A capacitor can be aged on its own, without a driver around it, and the earlier tests say how it wears out: slowly at first and then almost all at once. The buyer asks the maker to show, with 90% confidence, that at least 90% of the capacitors last 2000 hours in the 75 °C chamber.",
    "Quedan tres preguntas antes de enviar el diseño nuevo: qué debe hacer una prueba para demostrar que su capacitor es bastante bueno, cuánto dura ese capacitor a la temperatura de la calle y qué les está pasando ya a los controladores en el campo. Primero, la prueba. Un capacitor se puede envejecer solo, sin un controlador alrededor, y las pruebas anteriores dicen cómo se desgasta: despacio al principio y luego casi todos a la vez. El comprador pide al fabricante demostrar, con 90% de confianza, que al menos el 90% de los capacitores dura 2000 horas en la cámara a 75 °C.",
);
const DEMONSTRATED: ExampleItem = note(
    "Stopped at 2000 hours, the test needs 22 capacitors without a single failure. Kept going to 3000 hours, it needs only 5, because a part that wears out ages the most in those last 1000 hours. The second table is the one to read before signing, though: a capacitor that only just meets the requirement passes less than one time in ten. To pass 9 times in 10 with 5 capacitors and no failure allowed, it must really last 2.24 times what is asked; with 8 capacitors and one failure allowed, 1.655 times. The maker runs 8 to 3000 hours and allows one to fail: three more capacitors buy a fairer test.",
    "Si termina a las 2000 horas, la prueba necesita 22 capacitores sin una sola falla. Si sigue hasta las 3000 horas, le bastan 5, porque una pieza que se desgasta envejece más que nunca en esas últimas 1000 horas. Pero la segunda tabla es la que hay que leer antes de firmar: un capacitor que apenas cumple el requisito pasa menos de una vez en diez. Para pasar 9 de cada 10 veces con 5 capacitores y sin fallas permitidas, debe durar de verdad 2.24 veces lo que se pide; con 8 capacitores y una falla permitida, 1.655 veces. El fabricante prueba 8 hasta las 3000 horas y permite que falle uno: tres capacitores más compran una prueba más justa.",
);
const ACCELERATED: ExampleItem = note(
    "On the street the capacitor sits near 45 °C, where the maker expects 10% of them to fail only after some 42270 hours, more than ten years of nights. Nobody can wait that long, so heat hurries the wear: ovens at 65, 75 and 85 °C, stopped at 3000 hours, with a line through the three that is carried back to 45 °C. The plan says what that buys before a single oven is switched on. With 60 capacitors the low end of the range would sit at 12888 hours, and with 120 at 18251, still less than half of what is expected. The table of stress levels says why: at 65 °C only 0.63% of the capacitors would fail by the end, so that oven would teach almost nothing. A mildest oven near 77 °C, with 65.3% of the capacitors, would do with about 62 what this plan does with 100. The maker moves the coolest oven up before spending a cent.",
    "En la calle el capacitor está cerca de 45 °C, donde el fabricante espera que falle el 10% apenas después de unas 42270 horas, más de diez años de noches. Nadie puede esperar tanto, así que el calor apura el desgaste: hornos a 65, 75 y 85 °C, detenidos a las 3000 horas, con una recta por los tres que se lleva de regreso a 45 °C. El plan dice qué compra eso antes de encender un solo horno. Con 60 capacitores el extremo bajo del rango quedaría en 12888 horas, y con 120 en 18251, todavía menos de la mitad de lo esperado. La tabla de los niveles de esfuerzo dice por qué: a 65 °C solo el 0.63% de los capacitores fallaría al final, así que ese horno no enseñaría casi nada. Un horno más suave cerca de 77 °C, con el 65.3% de los capacitores, haría con unos 62 lo que este plan hace con 100. El fabricante sube la temperatura del horno más fresco antes de gastar un centavo.",
);
const RETURNS: ExampleItem = note(
    "Then the returns. The current design has shipped 24300 drivers in eight months and 104 have come back, which sounds like very little until you ask how old they are: most have been on the street for a few months only. Reading each return at its age, the chance of coming back grows with time, and by the end of the 36-month warranty 5.14% of the drivers would be back. That figure is a long step past the data, since no driver is older than eight months, and anything from 3.27% to 8.02% fits nearly as well. The next six months are firmer: about 249 more returns, between 184 and 329, counting the 3400 drivers a month still to ship. At 45 a return the maker expects to pay about 11200, and sets aside 14800.",
    "Luego las devoluciones. Del diseño actual se han enviado 24300 controladores en ocho meses y han vuelto 104, lo que suena a muy poco hasta que se pregunta qué edad tienen: la mayoría lleva solo unos meses en la calle. Al leer cada devolución a su edad, la probabilidad de volver crece con el tiempo, y al terminar la garantía de 36 meses habría vuelto el 5.14% de los controladores. Esa cifra va mucho más allá de los datos, porque ningún controlador tiene más de ocho meses, y cualquier valor entre 3.27% y 8.02% encaja casi igual de bien. Los próximos seis meses son más firmes: unas 249 devoluciones más, entre 184 y 329, contando los 3400 controladores al mes que faltan por enviar. A 45 por devolución, el fabricante espera pagar cerca de 11200, y aparta 14800.",
);
const LOTS: ExampleItem = note(
    "One part ages before it is even used: the gel that seals a driver against damp weakens in its cartridge, and below 1.2 MPa it no longer holds. Six lots were kept on a shelf and tested for a year and a half. May the six share one line? The guidance that medicines follow asks that question with a lenient cutoff, 0.25 rather than 0.05, because joining lots that differ would promise too long a life. Here the slopes come out at p = 0.244, just under it, so each lot keeps its own line and the shortest life counts for all: 25.8 months, from lot D, which started out the weakest. Lot D loses strength more slowly than any other; it runs out first only because it started so low.",
    "Una pieza envejece antes de usarse: el gel que sella un controlador contra la humedad se debilita en su cartucho, y por debajo de 1.2 MPa ya no aguanta. Seis lotes se guardaron en un estante y se probaron durante año y medio. ¿Pueden los seis compartir una recta? La guía que siguen los medicamentos hace esa pregunta con un corte indulgente, 0.25 en vez de 0.05, porque unir lotes que difieren prometería una vida demasiado larga. Aquí las pendientes dan p = 0.244, apenas por debajo, así que cada lote conserva su propia recta y la vida más corta cuenta para todos: 25.8 meses, la del lote D, que empezó siendo el más débil. El lote D pierde resistencia más despacio que cualquier otro; se agota primero solo porque empezó muy abajo.",
);
const GEL_LIFE: ExampleItem = note(
    "That date speaks of the average seal from these six lots. But the drivers to come will be sealed with gel from lots not made yet, and every seal has to hold, not only the average one. So the second analysis takes the six as a sample of all the lots to come and asks for 95% of the seals to stay above 1.2 MPa, and the date comes down to 22.4 months. Both dates lie past the 18 months measured, on the strength of a straight line nobody has seen that far.\n\nWhat the team decides: the cartridges are stamped with 18 months, as far as the gel has been seen to hold; the six lots stay on the shelf and are tested again at 24 months; and a lot that starts below the others is used first.",
    "Esa fecha habla del sello promedio de estos seis lotes. Pero los controladores por venir se sellarán con gel de lotes que aún no se hacen, y tiene que aguantar cada sello, no solo el promedio. Por eso el segundo análisis toma los seis como una muestra de todos los lotes por venir y pide que el 95% de los sellos siga arriba de 1.2 MPa, y la fecha baja a 22.4 meses. Las dos fechas quedan más allá de los 18 meses medidos, apoyadas en una recta que nadie ha visto llegar tan lejos.\n\nLo que decide el equipo: los cartuchos se marcan con 18 meses, hasta donde se ha visto que el gel aguanta; los seis lotes se quedan en el estante y se prueban otra vez a los 24 meses; y un lote que empieza más débil que los demás se usa primero.",
);
