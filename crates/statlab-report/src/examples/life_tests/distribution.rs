//! The life-tests example's data and steps for Stat › Reliability/Survival › Distribution analysis.

use super::{ExampleColumn, ExampleItem, Js, Localized, list, named, note, number, numeric, object, step, text, words};

/// Hours on test at 75 °C of 40 drivers of each design, and what failed: the capacitor (C), a
/// solder joint (S), the switching transistor (T) or nothing yet (-). Made with NumPy's `default_rng(10)`
/// from three independent Weibull lives: a capacitor of shape 4.2 and scale 2,700 h in the current
/// design and 4,300 h in the new one, solder of shape 1.1 and 9,000 h, a transistor of shape 1 and
/// 14,000 h; the test stops at 3,000 h, and at 1,000 h for the 12th and the 28th driver.
const CURRENT: [(f64, u8); 40] = [
    (2540.0, b'C'),
    (678.0, b'T'),
    (2360.0, b'S'),
    (2383.0, b'C'),
    (2523.0, b'C'),
    (3000.0, b'-'),
    (1590.0, b'C'),
    (2504.0, b'S'),
    (2086.0, b'C'),
    (1758.0, b'C'),
    (1863.0, b'C'),
    (1000.0, b'-'),
    (2140.0, b'C'),
    (3000.0, b'-'),
    (992.0, b'S'),
    (2225.0, b'C'),
    (2109.0, b'C'),
    (2301.0, b'C'),
    (2758.0, b'C'),
    (3000.0, b'-'),
    (1780.0, b'S'),
    (3000.0, b'-'),
    (2635.0, b'C'),
    (1730.0, b'C'),
    (2697.0, b'C'),
    (2896.0, b'C'),
    (354.0, b'S'),
    (1000.0, b'-'),
    (2243.0, b'C'),
    (1605.0, b'S'),
    (432.0, b'S'),
    (2323.0, b'C'),
    (623.0, b'S'),
    (1259.0, b'S'),
    (1575.0, b'C'),
    (2009.0, b'C'),
    (333.0, b'S'),
    (1748.0, b'T'),
    (2690.0, b'C'),
    (3000.0, b'-'),
];
const NEW: [(f64, u8); 40] = [
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (1510.0, b'C'),
    (133.0, b'S'),
    (1183.0, b'S'),
    (1000.0, b'-'),
    (408.0, b'T'),
    (915.0, b'S'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (639.0, b'S'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (2961.0, b'C'),
    (3000.0, b'-'),
    (2453.0, b'C'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (1000.0, b'-'),
    (3000.0, b'-'),
    (2176.0, b'S'),
    (3000.0, b'-'),
    (3000.0, b'-'),
    (2168.0, b'T'),
    (2881.0, b'C'),
    (1750.0, b'S'),
    (433.0, b'T'),
    (2225.0, b'C'),
    (1031.0, b'S'),
    (2188.0, b'T'),
    (3000.0, b'-'),
];

/// The damp-heat test: 50 drivers of the new design checked at 250, 500, 750, 1,000, 1,250, 1,500 and 2,000 h, how
/// many were found dead at each check, and how many still worked at the last.
const DAMP: [(Option<f64>, Option<f64>, f64); 8] = [
    (None, Some(250.0), 2.0),
    (Some(250.0), Some(500.0), 3.0),
    (Some(500.0), Some(750.0), 7.0),
    (Some(750.0), Some(1000.0), 10.0),
    (Some(1000.0), Some(1250.0), 8.0),
    (Some(1250.0), Some(1500.0), 10.0),
    (Some(1500.0), Some(2000.0), 5.0),
    (Some(2000.0), None, 5.0),
];

/// Hours so far in the same damp heat of 12 drivers of the new design, sealed against moisture, put
/// in over two months; none has failed.
const SEALED: [f64; 12] = [3000.0, 3000.0, 3000.0, 3000.0, 2600.0, 2600.0, 2600.0, 2600.0, 2100.0, 2100.0, 1700.0, 1700.0];

const FAILED: Localized = Localized { en: "Failed", es: "Falló" };
const RUNNING: Localized = Localized { en: "Running", es: "Funciona" };

fn mode(letter: u8) -> Option<Localized> {
    match letter {
        b'C' => Some(named("Capacitor", "Capacitor")),
        b'S' => Some(named("Solder joint", "Soldadura")),
        b'T' => Some(named("Transistor", "Transistor")),
        _ => None,
    }
}

pub fn columns() -> Vec<ExampleColumn> {
    let designs = [(named("Current", "Actual"), CURRENT), (named("New", "Nuevo"), NEW)];
    let tested = || designs.into_iter().flat_map(|(design, drivers)| drivers.map(|(hours, letter)| (design, hours, letter)));
    vec![
        words("design", named("Design", "Diseño"), tested().map(|(design, ..)| Some(design))),
        numeric("hours", named("Hours on test", "Horas en prueba"), tested().map(|(_, hours, _)| Some(hours))),
        words("status", named("Status", "Estado"), tested().map(|(.., letter)| Some(if letter == b'-' { RUNNING } else { FAILED }))),
        words("mode", named("What failed", "Qué falló"), tested().map(|(.., letter)| mode(letter))),
        numeric("dampStart", named("Damp: working at h", "Húmedo: funcionaba a las h"), DAMP.map(|(start, ..)| start)),
        numeric("dampEnd", named("Damp: dead by h", "Húmedo: muerto a las h"), DAMP.map(|(_, end, _)| end)),
        numeric("dampCount", named("Damp: drivers", "Húmedo: controladores"), DAMP.map(|(.., count)| Some(count))),
        numeric("sealedHours", named("Sealed: hours", "Sellados: horas"), SEALED.map(Some)),
        words("sealedStatus", named("Sealed: status", "Sellados: estado"), SEALED.map(|_| Some(RUNNING))),
    ]
}

pub fn steps() -> Vec<ExampleItem> {
    vec![
        step("stat.tables.cross-tabulation", |c, _| {
            object([
                ("rowVariable", text(c("design"))),
                ("columnVariable", text(c("status"))),
                ("percents", text("row")),
                ("expected", Js::Bool(false)),
            ])
        }),
        COUNTS,
        step(DISTRIBUTION, |c, _| {
            object([
                ("time", text(c("hours"))),
                ("status", text(c("status"))),
                ("group", text(c("design"))),
                ("analysis", text("survival")),
                ("times", list([number(1000.0), number(2000.0)])),
            ])
        }),
        SURVIVAL,
        step(DISTRIBUTION, |c, _| {
            object([("time", text(c("hours"))), ("status", text(c("status"))), ("group", text(c("design"))), ("analysis", text("compare"))])
        }),
        CURVES,
        step(DISTRIBUTION, |c, _| {
            object([
                ("time", text(c("hours"))),
                ("status", text(c("status"))),
                ("group", text(c("design"))),
                ("times", list([number(1000.0), number(2000.0)])),
            ])
        }),
        FITS,
        step(DISTRIBUTION, |c, _| {
            object([
                ("time", text(c("hours"))),
                ("status", text(c("status"))),
                ("group", text(c("design"))),
                ("analysis", text("modes")),
                ("mode", text(c("mode"))),
            ])
        }),
        MODES,
        step(DISTRIBUTION, |c, _| {
            object([("time", text(c("dampStart"))), ("end", text(c("dampEnd"))), ("frequencies", text(c("dampCount")))])
        }),
        DAMP_HEAT,
        step(DISTRIBUTION, |c, _| {
            object([("time", text(c("sealedHours"))), ("status", text(c("sealedStatus"))), ("assumed", number(2.0))])
        }),
        SEALED_NOTE,
    ]
}

const DISTRIBUTION: &str = "stat.reliability.distribution";

const COUNTS: ExampleItem = note(
    "The simplest look first: 33 of the 40 current drivers failed during the test (82.5%), and 16 of the 40 new ones (40%), a difference far larger than luck alone would easily give. But a count of failures wastes most of what the test cost. It does not say when they failed, it treats a driver that died at 354 hours like one that died at 2896, and it counts the drivers taken out at 1000 hours as if they had lasted the whole test. The analyses that follow use every hour of every driver, failed or not.",
    "Primero lo más sencillo: 33 de los 40 controladores actuales fallaron durante la prueba (82.5%), y 16 de los 40 nuevos (40%), una diferencia mucho mayor de la que daría fácilmente el azar. Pero contar fallas desperdicia casi todo lo que costó la prueba. No dice cuándo fallaron, trata igual a un controlador que murió a las 354 horas que a uno que murió a las 2896, y cuenta los que se sacaron a las 1000 horas como si hubieran durado toda la prueba. Los análisis que siguen usan cada hora de cada controlador, haya fallado o no.",
);

const SURVIVAL: ExampleItem = note(
    "The staircases show when drivers died, with no curve assumed. After 1000 hours the two designs look alike: 85% of the current drivers and 87.5% of the new ones were still running. The difference comes later. By 2000 hours it is 61.09% against 76.89%, and half of the current drivers had failed by 2225 hours, a point the new design never reached during the test. Lives this far apart would hardly ever come from two designs that last alike (p = 0.0002 by the log-rank test).",
    "Las escaleras muestran cuándo murieron los controladores, sin suponer ninguna curva. Después de 1000 horas los dos diseños se parecen: seguían funcionando el 85% de los actuales y el 87.5% de los nuevos. La diferencia llega más tarde. A las 2000 horas es 61.09% contra 76.89%, y la mitad de los actuales había fallado a las 2225 horas, un punto al que el diseño nuevo no llegó durante la prueba. Vidas tan distintas casi nunca saldrían de dos diseños que duran lo mismo (p = 0.0002 con la prueba log-rank).",
);

const CURVES: ExampleItem = note(
    "To say more than the staircase can, such as when 1 driver in 10 dies with a range around it, or what happens after 3000 hours, a curve has to be fitted. Of the four usual ones, the Weibull follows the current design most closely (AIC 557.42, against 564.47 for the next). For the new design, with 16 failures, the data cannot tell the four apart (311.39 to 313.15), so the notes keep the Weibull, whose shape also says whether drivers wear out or die at random.",
    "Para decir más de lo que puede la escalera, como cuándo muere 1 de cada 10 controladores con un rango alrededor, o qué pasa después de 3000 horas, hay que ajustar una curva. De las cuatro habituales, la Weibull es la que mejor sigue al diseño actual (AIC 557.42, contra 564.47 de la siguiente). Para el diseño nuevo, con 16 fallas, los datos no distinguen entre las cuatro (311.39 a 313.15), así que las notas se quedan con la Weibull, cuya forma además dice si los controladores se desgastan o mueren al azar.",
);

const FITS: ExampleItem = note(
    "Here is the surprise. Half of the new drivers should last about 3680 hours against 2031, 1.81 times longer (1.17 to 2.81). But 1 in 10 dies by about 834 hours in the new design and 954 in the current one: the first failures, the ones customers complain about, are no later. The shapes tell why. The current design's, 2.49, is that of parts wearing out together; the new design's, 1.27, is close to deaths at random. The new capacitor put off the wear, and something else kills drivers early in both.",
    "Aquí está la sorpresa. La mitad de los controladores nuevos debería durar unas 3680 horas contra 2031, 1.81 veces más (1.17 a 2.81). Pero 1 de cada 10 muere más o menos a las 834 horas en el diseño nuevo y a las 954 en el actual: las primeras fallas, las que hacen que se quejen los clientes, no llegan más tarde. Las formas dicen por qué. La del diseño actual, 2.49, es la de piezas que se desgastan juntas; la del nuevo, 1.27, está cerca de muertes al azar. El capacitor nuevo aplazó el desgaste, y algo más mata controladores temprano en ambos.",
);

const MODES: ExampleItem = note(
    "The column of what failed names it. In the current design, curing the capacitor would move the typical life from about 2208 to 3984 hours, but the first tenth only from 837 to 852 (it was 954 above, where one curve stood for every failure; here each way of failing has a curve of its own, which follows the early deaths more closely). Without solder failures, that first tenth would last about 1610 hours. In the new design too, the solder is what to fix first for the early failures: the first tenth would go from 839 to 1879 hours. The engineers had worked on the capacitor, the part that failed most often (21 of 33 current drivers); the early returns come from the solder.",
    "La columna de qué falló le pone nombre. En el diseño actual, eliminar las fallas del capacitor movería la vida típica de unas 2208 a 3984 horas, pero el primer décimo solo de 837 a 852 (arriba era 954, donde una sola curva representaba todas las fallas; aquí cada forma de fallar tiene su propia curva, que sigue más de cerca las muertes tempranas). Sin fallas de soldadura, ese primer décimo duraría unas 1610 horas. En el diseño nuevo, lo que conviene corregir primero para las fallas tempranas también es la soldadura: el primer décimo pasaría de 839 a 1879 horas. Los ingenieros habían trabajado en el capacitor, la pieza que fallaba más seguido (21 de 33 controladores actuales); las devoluciones tempranas vienen de la soldadura.",
);

const DAMP_HEAT: ExampleItem = note(
    "In damp heat nobody watched the 50 drivers of the new design; they were checked at set hours, so all that is known of each failure is the two checks it fell between. That is enough: half die by about 1093 hours and 1 in 10 by 452 (328 to 622), with a shape of 2.13, wear again. Writing down the check at which each driver was found dead as its hour of death would have made lives look longer than they are.",
    "En el calor húmedo nadie vigilaba los 50 controladores del diseño nuevo; se revisaban a horas fijas, así que de cada falla solo se sabe entre qué dos revisiones cayó. Con eso basta: la mitad muere más o menos a las 1093 horas y 1 de cada 10 a las 452 (328 a 622), con una forma de 2.13, otra vez desgaste. Anotar como hora de muerte la de la revisión en que se encontró muerto cada controlador habría hecho ver las vidas más largas de lo que son.",
);

const SEALED_NOTE: ExampleItem = note(
    "The sealed drivers have run up to 3000 hours in the same damp heat and none has failed, so no curve can be fitted. Moisture kills by wear with a shape near 2, as the test before this one found, and with that shape assumed the hours already run promise something: with 95% confidence, 9 of every 10 sealed drivers last at least 1652 hours. Even that least is far beyond the 622 hours at the top of the unsealed drivers' range. The promise is as good as the shape behind it, and it grows as the drivers keep running.",
    "Los controladores sellados llevan hasta 3000 horas en el mismo calor húmedo y ninguno ha fallado, así que no se puede ajustar una curva. La humedad mata por desgaste con una forma cercana a 2, como encontró la prueba anterior, y con esa forma supuesta las horas ya corridas prometen algo: con 95% de confianza, 9 de cada 10 controladores sellados duran al menos 1652 horas. Incluso ese mínimo queda muy por encima de las 622 horas del extremo superior del rango de los no sellados. La promesa vale lo que valga la forma en que se apoya, y crece mientras los controladores sigan funcionando.",
);
