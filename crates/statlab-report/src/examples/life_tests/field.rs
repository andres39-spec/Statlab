//! The life-tests example's data and steps for the drivers in the field: Cox regression of what
//! makes one fail sooner in the street, and the repairs of the cabinets that feed the lights
//! (Repairable systems).

use super::{ExampleColumn, ExampleItem, Js, Localized, named, note, numeric, object, step, text, words};
use statlab_data::json::Js::Array;

/// 60 drivers of the current design in service: hours until each failed or was last seen working,
/// whether it failed, its case's temperature (°C) on a summer night, the mains voltage at its pole
/// and who made its capacitor. Made with NumPy's `default_rng(40)` from a Weibull life of shape 2.2
/// and scale 9,000 h at 45 °C and 230 V, each °C multiplying the hazard by e^0.075 and each volt by
/// e^0.055, and no difference between makers to speak of.
const DRIVERS: [(f64, bool, f64, f64, usize); 60] = [
    (4030.0, true, 52.0, 236.0, 1),
    (7160.0, true, 51.0, 220.0, 2),
    (4050.0, true, 57.0, 233.0, 2),
    (4210.0, true, 35.0, 223.0, 1),
    (5830.0, false, 51.0, 229.0, 1),
    (5300.0, true, 56.0, 231.0, 2),
    (7590.0, false, 45.0, 226.0, 1),
    (6930.0, false, 42.0, 232.0, 1),
    (7530.0, false, 48.0, 224.0, 2),
    (1580.0, true, 52.0, 229.0, 2),
    (4910.0, true, 37.0, 235.0, 1),
    (6390.0, false, 37.0, 226.0, 0),
    (5310.0, true, 49.0, 232.0, 1),
    (5720.0, false, 35.0, 223.0, 0),
    (6950.0, false, 35.0, 232.0, 0),
    (5920.0, false, 42.0, 222.0, 0),
    (5240.0, false, 39.0, 226.0, 2),
    (6740.0, false, 53.0, 222.0, 1),
    (5860.0, false, 53.0, 232.0, 1),
    (7820.0, false, 38.0, 226.0, 1),
    (6520.0, false, 37.0, 228.0, 1),
    (5400.0, false, 43.0, 232.0, 2),
    (4040.0, true, 47.0, 235.0, 1),
    (5070.0, true, 47.0, 234.0, 0),
    (1460.0, true, 43.0, 230.0, 0),
    (1340.0, true, 44.0, 238.0, 2),
    (7490.0, false, 43.0, 235.0, 0),
    (1370.0, true, 41.0, 230.0, 0),
    (5910.0, false, 49.0, 240.0, 2),
    (6420.0, false, 40.0, 226.0, 2),
    (7980.0, false, 44.0, 230.0, 0),
    (1120.0, true, 46.0, 237.0, 1),
    (5930.0, true, 41.0, 235.0, 2),
    (2170.0, true, 42.0, 233.0, 0),
    (3570.0, true, 40.0, 229.0, 2),
    (6510.0, false, 40.0, 226.0, 2),
    (6970.0, false, 39.0, 229.0, 0),
    (6050.0, true, 41.0, 234.0, 2),
    (4640.0, true, 51.0, 229.0, 2),
    (6240.0, true, 37.0, 224.0, 2),
    (5510.0, true, 49.0, 229.0, 0),
    (4350.0, true, 46.0, 242.0, 0),
    (7780.0, false, 39.0, 236.0, 0),
    (5930.0, true, 42.0, 242.0, 2),
    (7110.0, false, 42.0, 232.0, 2),
    (480.0, true, 41.0, 231.0, 2),
    (8060.0, false, 37.0, 229.0, 0),
    (780.0, true, 47.0, 241.0, 0),
    (6210.0, false, 49.0, 228.0, 2),
    (5310.0, false, 38.0, 231.0, 2),
    (6500.0, false, 35.0, 235.0, 1),
    (5210.0, false, 46.0, 225.0, 0),
    (2620.0, true, 43.0, 229.0, 1),
    (5510.0, false, 37.0, 227.0, 0),
    (7640.0, false, 36.0, 231.0, 2),
    (2690.0, true, 58.0, 234.0, 0),
    (8060.0, false, 53.0, 227.0, 1),
    (1500.0, true, 49.0, 234.0, 0),
    (5390.0, false, 44.0, 228.0, 2),
    (5800.0, true, 56.0, 231.0, 0),
];

/// Two poles to come, both at 230 V with a capacitor of the first maker: one of the closed kind,
/// at 52 °C, and one with vents, at 40 °C.
const POLES: [(f64, f64); 2] = [(52.0, 230.0), (40.0, 230.0)];

/// 16 cabinets that feed the street's lights, over their first two to three years: each one's name,
/// whether its enclosure is sealed rather than vented, the hours at which its contactor or its
/// timer had to be repaired and the hours at which the record closes. Made with NumPy's
/// `default_rng(22)` from power law processes of shape 2 and scale 4,300 h for the vented ones and
/// of shape 1 (a steady rate) and scale 5,200 h for the sealed ones.
const CABINETS: [(&str, bool, &[f64], f64); 16] = [
    ("V1", false, &[2410.0, 2670.0, 4290.0, 6840.0, 8050.0, 8180.0, 8650.0], 9060.0),
    ("V2", false, &[3340.0, 4220.0, 4760.0, 5740.0, 6740.0], 6850.0),
    ("V3", false, &[8200.0, 8380.0], 9080.0),
    ("V4", false, &[4590.0, 5610.0, 6630.0], 6970.0),
    ("V5", false, &[6170.0, 9470.0], 10170.0),
    ("V6", false, &[2460.0, 3580.0, 7380.0], 9390.0),
    ("V7", false, &[2690.0, 4570.0, 6280.0, 7870.0, 7930.0, 9370.0], 9440.0),
    ("V8", false, &[6030.0, 7520.0, 8640.0, 8770.0, 9530.0, 11420.0], 11560.0),
    ("S1", true, &[490.0, 7450.0, 10480.0], 13040.0),
    ("S2", true, &[7670.0, 10610.0], 10740.0),
    ("S3", true, &[1670.0, 2730.0, 7030.0], 8050.0),
    ("S4", true, &[1270.0, 9380.0], 12240.0),
    ("S5", true, &[2400.0, 6470.0], 7690.0),
    ("S6", true, &[4210.0], 11900.0),
    ("S7", true, &[1770.0, 3460.0, 5010.0, 8260.0], 8750.0),
    ("S8", true, &[4140.0, 10160.0], 11620.0),
];

const VENTED: Localized = Localized { en: "Vented", es: "Con rejillas" };
const SEALED: Localized = Localized { en: "Sealed", es: "Sellado" };
const REPAIR: Localized = Localized { en: "Repair", es: "Reparación" };
const END: Localized = Localized { en: "End", es: "Fin" };

/// The cabinets' records row by row: each repair, then the end of the record.
fn records() -> Vec<(&'static str, bool, f64, bool)> {
    CABINETS
        .iter()
        .flat_map(|&(name, sealed, repairs, end)| {
            repairs.iter().map(move |&age| (name, sealed, age, false)).chain([(name, sealed, end, true)])
        })
        .collect()
}

const MAKERS: [Localized; 3] =
    [Localized { en: "Aro", es: "Aro" }, Localized { en: "Bela", es: "Bela" }, Localized { en: "Cima", es: "Cima" }];

const FAILED: Localized = Localized { en: "Failed", es: "Falló" };
const RUNNING: Localized = Localized { en: "Running", es: "Funciona" };

pub fn columns() -> Vec<ExampleColumn> {
    vec![
        numeric("fieldHours", named("Street: hours", "Calle: horas"), DRIVERS.map(|d| Some(d.0))),
        words("fieldStatus", named("Street: status", "Calle: estado"), DRIVERS.map(|d| Some(if d.1 { FAILED } else { RUNNING }))),
        numeric(
            "fieldTemp",
            named("Street: case °C", "Calle: carcasa °C"),
            DRIVERS.iter().map(|d| Some(d.2)).chain(POLES.map(|pole| Some(pole.0))),
        ),
        numeric(
            "fieldVolts",
            named("Street: mains V", "Calle: red V"),
            DRIVERS.iter().map(|d| Some(d.3)).chain(POLES.map(|pole| Some(pole.1))),
        ),
        words(
            "fieldMaker",
            named("Street: capacitor maker", "Calle: marca del capacitor"),
            DRIVERS.iter().map(|d| Some(MAKERS[d.4])).chain(POLES.map(|_| Some(MAKERS[0]))),
        ),
        numeric("repairHours", named("Cabinet: hours", "Gabinete: horas"), records().iter().map(|r| Some(r.2))),
        words("repairWhat", named("Cabinet: record", "Gabinete: registro"), records().iter().map(|r| Some(if r.3 { END } else { REPAIR }))),
        words("repairCabinet", named("Cabinet: name", "Gabinete: nombre"), records().iter().map(|r| Some(Localized { en: r.0, es: r.0 }))),
        words(
            "repairEnclosure",
            named("Cabinet: enclosure", "Gabinete: caja"),
            records().iter().map(|r| Some(if r.1 { SEALED } else { VENTED })),
        ),
    ]
}

pub fn steps() -> Vec<ExampleItem> {
    vec![
        step("stat.reliability.cox", |c, _| {
            object([
                ("time", text(c("fieldHours"))),
                ("status", text(c("fieldStatus"))),
                ("continuous", Array(vec![text(c("fieldTemp")), text(c("fieldVolts"))])),
                ("categorical", Array(vec![text(c("fieldMaker"))])),
                ("predict", Js::Bool(true)),
            ])
        }),
        COX,
        step("stat.reliability.repairable", |c, _| {
            object([
                ("time", text(c("repairHours"))),
                ("status", text(c("repairWhat"))),
                ("system", text(c("repairCabinet"))),
                ("group", text(c("repairEnclosure"))),
                ("ahead", Js::Number(4000.0)),
            ])
        }),
        REPAIRABLE,
    ]
}

const COX: ExampleItem = note(
    "Now the street, where no chamber holds the conditions still. 60 drivers of the current design were followed at their poles: 29 failed and 31 were still working when last seen. Cox regression asks what makes one fail sooner without assuming any shape for their life: at each failure it compares the driver that failed with every driver still working at that moment. Heat and voltage both count. A case 10 °C hotter on a summer night has 2.215 times the risk of failing at any moment (between 1.212 and 4.047), and 10 V more in the mains 3.036 times (between 1.461 and 6.311). Who made the capacitor shows no difference the data can tell from luck. With 29 failures for 4 effects those multiples are rough, and the test of proportional hazards (p = 0.258) says nothing against taking them as the same from the first hour to the last. The two rows at the end of the columns are poles still to be built, with the same mains and capacitor: one with a closed case, at 52 °C, and one with a vented case, at 40 °C. The closed one would carry 1.75 times the risk of a typical driver, with half of such drivers gone by 5310 hours, and the vented one 0.674 times. Vents are a cheap way to buy life, and the places where the mains runs high need drivers that take it.",
    "Ahora la calle, donde ninguna cámara mantiene quietas las condiciones. Se siguieron 60 controladores del diseño actual en sus postes: 29 fallaron y 31 seguían funcionando cuando se vieron por última vez. La regresión de Cox pregunta qué hace que uno falle antes sin suponer ninguna forma para su vida: en cada falla compara el controlador que falló con todos los que seguían funcionando en ese momento. El calor y el voltaje cuentan. Una carcasa 10 °C más caliente en una noche de verano tiene 2.215 veces el riesgo de fallar en cualquier momento (entre 1.212 y 4.047), y 10 V más en la red, 3.036 veces (entre 1.461 y 6.311). Quién hizo el capacitor no muestra una diferencia que los datos puedan distinguir del azar. Con 29 fallas para 4 efectos esos múltiplos son aproximados, y la prueba de riesgos proporcionales (p = 0.258) no dice nada en contra de tomarlos como iguales desde la primera hora hasta la última. Las dos filas al final de las columnas son postes por construir, con la misma red y el mismo capacitor: uno con la carcasa cerrada, a 52 °C, y otro con la carcasa ventilada, a 40 °C. El cerrado llevaría 1.75 veces el riesgo de un controlador típico, con la mitad de esos controladores fuera de servicio para las 5310 horas, y el ventilado 0.674 veces. Las rejillas son una manera barata de comprar vida, y los lugares donde la red anda alta necesitan controladores que la aguanten.",
);

const REPAIRABLE: ExampleItem = note(
    "A driver that dies is replaced; the cabinet that feeds a street of them is repaired and goes on, so the question changes: do its repairs come closer together as it ages? The last four columns follow 16 cabinets, 8 with a vented enclosure and 8 with a sealed one, one row for each repair of a contactor or a timer with the cabinet's hours at that moment, and one more for the hours at which its record closes. Vents that kept the drivers cool do the cabinets no good. The vented ones have a shape of 2.15998, well above 1, and the tests of trend agree (p < 0.001): their repairs crowd together with age, as dust and moisture would have it. One of them, at 11560 hours, can expect a repair every 769 hours or so. The sealed ones show no such drift (shape 1.07845, p = 0.586): about one repair every 4038 hours at 13040. The graph of the difference tells the same story without any model: by 11420 hours a vented cabinet had needed 3.742 repairs more than a sealed one, and the two groups are not alike (p = 0.005). Over the next 4000 hours the crews should plan for about 39.7 repairs of the vented cabinets and 7.9 of the sealed ones. That is a case for new enclosures, and for overhauling the vented cabinets by their hours; a sealed one is no worse for its age, so replacing it early would gain little.",
    "Un controlador que muere se reemplaza; el gabinete que alimenta una calle entera se repara y sigue, así que la pregunta cambia: ¿sus reparaciones se juntan conforme envejece? Las últimas cuatro columnas siguen 16 gabinetes, 8 con rejillas y 8 sellados, una fila por cada reparación de un contactor o de un temporizador con las horas del gabinete en ese momento, y una más con las horas en que se cierra su registro. Las rejillas que mantenían frescos a los controladores no les hacen ningún bien a los gabinetes. Los que las tienen dan una forma de 2.15998, muy por encima de 1, y las pruebas de tendencia coinciden (p < 0.001): sus reparaciones se amontonan con la edad, como lo harían el polvo y la humedad. Uno de ellos, a las 11560 horas, puede esperar una reparación cada 769 horas más o menos. Los sellados no muestran esa deriva (forma 1.07845, p = 0.586): alrededor de una reparación cada 4038 horas a las 13040. La gráfica de la diferencia cuenta lo mismo sin ningún modelo: hasta las 11420 horas un gabinete con rejillas había necesitado 3.742 reparaciones más que uno sellado, y los dos grupos no se parecen (p = 0.005). En las próximas 4000 horas las cuadrillas deben contar con unas 39.7 reparaciones de los gabinetes con rejillas y 7.9 de los sellados. Es un argumento a favor de cajas nuevas, y de reacondicionar por horas los gabinetes con rejillas; uno sellado no está peor por su edad, así que reemplazarlo antes de tiempo ganaría poco.",
);
