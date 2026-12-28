//! The leaky-castings example's steps for Stat › Predictive Analytics › Random forest.

use super::super::example::number;
use super::{ExampleItem, names, note, object, step, text};

pub fn steps() -> Vec<ExampleItem> {
    vec![
        step("stat.predictive.random-forest", |c, _| {
            object([
                ("response", text(c("leak"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
            ])
        }),
        LEAKS,
        step("stat.predictive.random-forest", |c, _| {
            object([
                ("response", text(c("porosity"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
                ("groups", text(c("melt"))),
                ("tries", number(5.0)),
            ])
        }),
        POROSITY,
    ]
}

const LEAKS: ExampleItem = note(
    "One tree is one opinion: with other records it might have asked other questions. A random forest (Stat › Predictive Analytics › Random forest) asks 300 trees, each grown on its own random draw of the housings and with a few of the seven columns to choose from at each question, and averages their answers. Every housing is judged only by the trees that never saw it, so no housings need to be set aside. It gets 91.8% right, against 74.5% for calling every housing good, and catches 83 of the 102 that leaked. That is no better than the single tree, which caught 95: a forest helps most when many settings each add a little, and here three sharp rules say nearly everything. A forest gives no rules to read either, so the tree stays the one to put on the wall.\n\nWhat it adds is a fairer look at the seven columns. Each was shuffled among the housings to see how much worse the forest did without it. Only three stand out from chance: the pressure (30.64 points), the plunger’s speed (11.35) and the cavity (6.82). The humidity, at 0.15, is within luck, and so are the metal, the die and the dwell: a second method, looking in another way, clears the same suspects. The last six rows are predicted as well. The final one is a coin toss, 55.0% good against 45.0% leaks, where the tree sounded sure.",
    "Un árbol es una sola opinión: con otros registros quizá habría hecho otras preguntas. Un bosque aleatorio (Estadísticas › Análisis predictivo › Bosque aleatorio) consulta 300 árboles, cada uno crecido con su propio sorteo de las carcasas y con unas cuantas de las siete columnas para elegir en cada pregunta, y promedia sus respuestas. Cada carcasa la juzgan solo los árboles que nunca la vieron, así que no hace falta apartar ninguna. Acierta el 91.8%, contra el 74.5% de decir que todas están bien, y atrapa 83 de las 102 con fuga. No es mejor que el árbol solo, que atrapó 95: un bosque ayuda más cuando muchos ajustes aportan un poco cada uno, y aquí tres reglas tajantes dicen casi todo. Un bosque tampoco da reglas para leer, así que el árbol sigue siendo el que conviene pegar en la pared.\n\nLo que agrega es una mirada más justa a las siete columnas. Cada una se barajó entre las carcasas para ver cuánto peor lo hacía el bosque sin ella. Solo tres sobresalen del azar: la presión (30.64 puntos), la velocidad del pistón (11.35) y la cavidad (6.82). La humedad, con 0.15, cabe en la suerte, igual que el metal, el molde y la espera: un segundo método, que mira de otra manera, descarta a los mismos sospechosos. También se predicen las últimas seis filas. La última es un volado, 55.0% buena contra 45.0% fuga, donde el árbol sonaba seguro.",
);
const POROSITY: ExampleItem = note(
    "For the porosity, a number, the forest does pull ahead. Whole melts are drawn together, as before, and since few of the columns carry the signal, each question may choose among 5 of them rather than the usual 2. On melts its trees had not seen it accounts for 89.8% of the ups and downs, against the tree’s 87.8%, and misses by 0.19 points on average. The error stopped falling long before the last tree, so 300 are plenty.\n\nThe graphs show the shape of what it learned. Along the pressure the prediction is not a slope but a cliff, and along the speed a step, each right where the tree drew its line: at 61.5 MPa and at 3.45 m/s. With 300 opinions, two more columns now stand out from chance, though they matter far less: the metal’s temperature (1.81 points of R², where the pressure has 64.02) and the dwell (1.19). The humidity and the die’s temperature still say nothing. One caution about the 45 MPa row: a forest cannot guess past what it has seen, so it only repeats what happened at the lowest pressures it knows, and StatLab marks it.",
    "Con la porosidad, que es un número, el bosque sí toma la delantera. Las coladas se sortean completas, como antes, y como pocas de las columnas llevan la señal, cada pregunta puede elegir entre 5 de ellas en vez de las 2 habituales. Con coladas que sus árboles no habían visto explica el 89.8% de los altibajos, contra el 87.8% del árbol, y falla por 0.19 puntos en promedio. El error dejó de bajar mucho antes del último árbol, así que 300 sobran.\n\nLas gráficas muestran la forma de lo que aprendió. Según la presión, la predicción no es una rampa sino un precipicio, y según la velocidad un escalón, cada uno justo donde el árbol trazó su línea: en 61.5 MPa y en 3.45 m/s. Con 300 opiniones, dos columnas más sobresalen ahora del azar, aunque importan mucho menos: la temperatura del metal (1.81 puntos de R², cuando la presión tiene 64.02) y la espera (1.19). La humedad y la temperatura del molde siguen sin decir nada. Una advertencia sobre la fila de 45 MPa: un bosque no puede adivinar más allá de lo que ha visto, así que solo repite lo que pasó con las presiones más bajas que conoce, y StatLab la marca.",
);
