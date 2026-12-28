//! The worked example in the file for AI assistants (v1's `src/recipes/aiExample.ts`): a whole
//! project as an assistant should write one, with its data, notes and analyses. Its data are made
//! up for the example. Tests check that it reads, that its data are sound and that every step is
//! ready to run.

use statlab_data::json::Js;
use statlab_data::recipe::Recipe;

use super::example::{list, number, object, text};
use crate::i18n::Lang;

const DIAMETERS: [f64; 20] = [
    25.012, 24.998, 25.004, 25.021, 24.99, 25.007, 25.015, 24.996, 25.003, 25.018, 25.009, 24.993, 25.011, 25.002, 25.024, 24.997, 25.006,
    25.014, 25.0, 25.008,
];

fn times() -> Vec<String> {
    (0..DIAMETERS.len())
        .map(|index| {
            let minutes = 7 * 60 + 30 * index;
            format!("2026-12-01 {:02}:{:02}", minutes / 60, minutes % 60)
        })
        .collect()
}

struct Words {
    name: &'static str,
    description: &'static str,
    diameter: &'static str,
    operator: &'static str,
    time: &'static str,
    notes: [&'static str; 5],
}

const EN: Words = Words {
    name: "Lathe 3 shaft diameters",
    description: "Does lathe 3 turn shafts within 25.00 ± 0.05 mm? Twenty shafts measured in the order made on 1 December 2026, by two operators.",
    diameter: "Diameter (mm)",
    operator: "Operator",
    time: "Measured at",
    notes: [
        "Question: can lathe 3 hold the shaft diameter within 25.00 ± 0.05 mm? The data are 20 shafts measured with a bench micrometer, one every 30 minutes during the day shift, in the order they were made.",
        "First, stability. The I-MR chart shows whether the diameter stays steady from shaft to shaft; points beyond the limits, or long runs on one side of the center line, would mean something changed during the shift.",
        "If the process is stable, the capability summary compares its spread with the specification, 24.95 to 25.05 mm. Compare Cpk with the customer’s minimum of 1.33, and see whether the mean sits near the 25.00 target.",
        "Ana ran the lathe in the morning and Luis in the afternoon. The boxplot shows whether their diameters differ.",
        "What to decide: if Cpk is below 1.33, find out whether centering the process or reducing its spread gains more; if the operators’ boxes differ, compare how each one sets up the lathe.",
    ],
};

const ES: Words = Words {
    name: "Diámetros de ejes del torno 3",
    description: "¿El torno 3 hace ejes dentro de 25.00 ± 0.05 mm? Veinte ejes medidos en el orden en que se hicieron el 1 de diciembre de 2026, por dos operadores.",
    diameter: "Diámetro (mm)",
    operator: "Operador",
    time: "Medido a las",
    notes: [
        "Pregunta: ¿puede el torno 3 mantener el diámetro de los ejes dentro de 25.00 ± 0.05 mm? Los datos son 20 ejes medidos con un micrómetro de banco, uno cada 30 minutos durante el turno de día, en el orden en que se hicieron.",
        "Primero, la estabilidad. La gráfica I-MR muestra si el diámetro se mantiene estable de un eje a otro; puntos fuera de los límites, o rachas largas de un lado de la línea central, indicarían que algo cambió durante el turno.",
        "Si el proceso es estable, el resumen de capacidad compara su dispersión con la especificación, de 24.95 a 25.05 mm. Compara el Cpk con el mínimo del cliente, 1.33, y mira si la media queda cerca del objetivo de 25.00.",
        "Ana operó el torno en la mañana y Luis en la tarde. La gráfica de caja muestra si sus diámetros son distintos.",
        "Qué decidir: si el Cpk es menor que 1.33, averigua si gana más centrar el proceso o reducir su dispersión; si las cajas de los operadores difieren, compara cómo prepara cada uno el torno.",
    ],
};

fn note(text_: &str) -> Js {
    object([("note", text(text_))])
}

/// `aiExample`: the example project, in a language.
pub fn ai_example(lang: Lang) -> Recipe {
    let words = match lang {
        Lang::En => &EN,
        Lang::Es => &ES,
    };
    let [question, stability, capability, operators, decide] = words.notes;
    let column = |name: &str, kind: &str, values: Js| object([("name", text(name)), ("type", text(kind)), ("values", values)]);
    Recipe {
        name: words.name.to_owned(),
        description: words.description.to_owned(),
        data: Some(object([(
            "columns",
            list([
                column(words.diameter, "numeric", list(DIAMETERS.map(number))),
                column(words.operator, "text", list((0..DIAMETERS.len()).map(|index| text(if index < 10 { "Ana" } else { "Luis" })))),
                column(words.time, "date", list(times().into_iter().map(text))),
            ]),
        )])),
        steps: vec![
            note(question),
            note(stability),
            object([
                ("command", text("stat.control-charts.individuals.i-mr")),
                ("settings", object([("columns", list([text(words.diameter)]))])),
            ]),
            note(capability),
            object([
                ("command", text("stat.quality.capability.summary")),
                (
                    "settings",
                    object([
                        ("columns", list([text(words.diameter)])),
                        ("subgroup", object([("kind", text("number")), ("value", number(1.0))])),
                        ("lsl", number(24.95)),
                        ("usl", number(25.05)),
                        ("target", number(25.0)),
                    ]),
                ),
            ]),
            note(operators),
            object([
                ("command", text("graph.boxplot")),
                ("settings", object([("columns", list([text(words.diameter)])), ("group", text(words.operator))])),
            ]),
            note(decide),
        ],
    }
}
