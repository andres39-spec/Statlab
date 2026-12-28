//! The leaky-castings example's steps for Stat › Predictive Analytics › Automated model comparison.

use super::{ExampleItem, names, note, object, step, text};

pub fn steps() -> Vec<ExampleItem> {
    vec![
        step("stat.predictive.model-comparison", |c, _| {
            object([
                ("response", text(c("porosity"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
                ("groups", text(c("melt"))),
            ])
        }),
        POROSITY,
        step("stat.predictive.model-comparison", |c, _| {
            object([
                ("response", text(c("leak"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
            ])
        }),
        LEAKS,
    ]
}

const POROSITY: ExampleItem = note(
    "Three kinds of model have now been tried one by one, each with its own way of dealing out the rows. Automated model comparison (Stat › Predictive Analytics › Automated model comparison) sets them side by side, with the regressions and with plain guessing, on the same rows: the 380 housings with every reading, whole melts kept together.\n\nGradient boosting comes out ahead, missing by 0.2419 points on melts it had not met; the decision tree misses by 0.2547 and always guessing the average by 0.7596. But is boosting’s lead more than luck? Counting whole melts, the test says these records do not settle it (p = 0.241), so StatLab suggests the tree: it is simple enough to post at the machine, and if it loses anything it is little. The regressions fall far behind, since the porosity jumps at a certain pressure rather than climbing step by step. So does the forest with its usual settings, which looks at only two readings at each question; asking it to look at more would help it.",
    "Ya se probaron tres tipos de modelo uno por uno, cada uno con su propia forma de repartir las filas. La comparación automática de modelos (Estadísticas › Análisis predictivo › Comparación automática de modelos) los pone lado a lado, junto con las regresiones y con el simple suponer, sobre las mismas filas: las 380 carcasas con todas las lecturas, con las coladas completas.\n\nLa potenciación del gradiente queda adelante, con una falla de 0.2419 puntos en coladas que no conocía; el árbol de decisión falla por 0.2547 y suponer siempre el promedio por 0.7596. ¿Pero la ventaja de la potenciación es más que suerte? Contando coladas completas, la prueba dice que estos registros no lo resuelven (p = 0.241), así que StatLab sugiere el árbol: es tan sencillo que se puede pegar junto a la máquina, y si pierde algo es poco. Las regresiones quedan muy atrás, porque la porosidad salta a cierta presión en vez de subir poco a poco. También el bosque con sus ajustes usuales, que mira solo dos lecturas en cada pregunta; pedirle que mire más lo ayudaría.",
);
const LEAKS: ExampleItem = note(
    "For the leak test there is no contest: the tree does best and is the simplest of those the test cannot tell apart, the forest and boosting being the others. It names the wrong class for 6.05% of the housings it had not seen, where always saying Good is wrong for 26.05%.\n\nSo both questions end with the same answer: use the tree. That is worth a comparison, because nobody has to wonder any more whether something cleverer was left on the table. It still only predicts. That the pressure and the plunger cause the leaks is for the trial below to show.",
    "En la prueba de fuga no hay competencia: el árbol es el mejor y también el más sencillo de los que la prueba no distingue, que son además el bosque y la potenciación. Nombra la clase equivocada en el 6.05% de las carcasas que no había visto, mientras que decir siempre Buena falla en el 26.05%.\n\nAsí que las dos preguntas terminan con la misma respuesta: usa el árbol. Eso vale una comparación, porque ya nadie tiene que preguntarse si se dejó algo más ingenioso sobre la mesa. Aun así, solo predice. Que la presión y el pistón causen las fugas le toca demostrarlo al ensayo que sigue.",
);
