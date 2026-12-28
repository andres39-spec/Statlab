//! The leaky-castings example's steps for Stat › Predictive Analytics › Decision tree.

use super::{ExampleItem, names, note, object, step, text};

pub fn steps() -> Vec<ExampleItem> {
    vec![
        step("stat.predictive.decision-tree", |c, _| {
            object([
                ("response", text(c("leak"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
            ])
        }),
        LEAKS,
        step("stat.predictive.decision-tree", |c, _| {
            object([
                ("response", text(c("porosity"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
                ("groups", text(c("melt"))),
            ])
        }),
        POROSITY,
    ]
}

const LEAKS: ExampleItem = note(
    "A decision tree (Stat › Predictive Analytics › Decision tree) asks the records one yes-or-no question after another, each time the one that best sorts the housings that leak from the good ones. Three questions are enough. At 61.5 MPa or less, 89.7% of 68 housings leaked. With more pressure, the plunger’s speed decides: up to 3.45 m/s, 97.5% of 238 were good. Faster than that, it depends on the cavity: A and C still gave 98.0% good, while B and D leaked 77.3% of the time. No one told the tree that speed matters only in two of the cavities; averaged over all four, the effect would have looked half as large. The humidity, the metal’s temperature and the die’s never come up.\n\nCan it be believed? The tree was judged in ten turns, each tenth of the housings by a tree that had not seen them, not even to settle how many questions to keep. It got 94.0% right, where calling every housing good would get 74.5%, and it caught 95 of the housings that leaked and missed 7. The gain, 19.5 points with a standard error of 2.5, is far more than luck would give; had it been under twice that error, StatLab would have said so first and offered no rule at all. A larger tree, of 9 leaves, did better on its own housings and worse on new ones, so StatLab kept the small one. Of the settings not run yet, it warns against the fast plunger in cavities B and D, and against 60 and 45 MPa; but no housing was ever made at 45 MPa, so that one is marked as beyond the data.",
    "Un árbol de decisión (Estadísticas › Análisis predictivo › Árbol de decisión) hace a los registros una pregunta de sí o no tras otra, cada vez la que mejor separa las carcasas con fuga de las buenas. Bastan tres preguntas. Con 61.5 MPa o menos, tuvo fuga el 89.7% de 68 carcasas. Con más presión, decide la velocidad del pistón: hasta 3.45 m/s, el 97.5% de 238 salió bien. Más rápido, depende de la cavidad: A y C todavía dieron 98.0% de buenas, mientras que B y D tuvieron fuga el 77.3% de las veces. Nadie le dijo al árbol que la velocidad importa solo en dos de las cavidades; promediado entre las cuatro, el efecto habría parecido la mitad. La humedad, la temperatura del metal y la del molde no aparecen nunca.\n\n¿Se le puede creer? El árbol se juzgó en diez turnos, cada décima parte de las carcasas con un árbol que no las había visto, ni siquiera para decidir cuántas preguntas conservar. Acertó el 94.0%, cuando decir que todas están bien acertaría el 74.5%, y atrapó 95 de las carcasas con fuga y se le escaparon 7. La ganancia, 19.5 puntos con un error estándar de 2.5, es mucho más de lo que daría la suerte; si no hubiera llegado al doble de ese error, StatLab lo habría dicho primero y no habría ofrecido ninguna regla. Un árbol más grande, de 9 hojas, resultó mejor con sus propias carcasas y peor con las nuevas, así que StatLab se quedó con el pequeño. De los ajustes sin correr, advierte contra el pistón rápido en las cavidades B y D, y contra 60 y 45 MPa; pero nunca se hizo una carcasa a 45 MPa, así que ese queda marcado como fuera de los datos.",
);
const POROSITY: ExampleItem = note(
    "Do the same settings explain how porous the metal is, a number rather than a yes or no? The housings of one melt resemble each other, so this time **Rows that belong together** names the melt, and every tree is judged on melts it had never met. The tree finds the same three questions, which makes the first result easier to believe: about 2.72% porosity at low pressure, 2.31% with a fast plunger in cavities B and D, and around 1% everywhere else. It adds a small one, cooler metal being a little sounder, 0.87% against 1.11%. On new melts it accounts for 87.8% of the ups and downs of the porosity and misses by 0.21 points on average. A tree of 6 leaves had a slightly smaller error, but the difference is well within chance, so StatLab kept 5: that is the one-standard-error rule.",
    "¿Los mismos ajustes explican qué tan poroso sale el metal, un número y no un sí o no? Las carcasas de una misma colada se parecen, así que esta vez **Filas que van juntas** indica la colada, y cada árbol se juzga con coladas que nunca había visto. El árbol encuentra las mismas tres preguntas, lo que hace más creíble el primer resultado: cerca de 2.72% de porosidad con poca presión, 2.31% con el pistón rápido en las cavidades B y D, y alrededor de 1% en todo lo demás. Agrega una pequeña: el metal más frío sale un poco más sano, 0.87% contra 1.11%. Con coladas nuevas explica el 87.8% de los altibajos de la porosidad y falla por 0.21 puntos en promedio. Un árbol de 6 hojas tuvo un error ligeramente menor, pero la diferencia cabe de sobra en el azar, así que StatLab se quedó con 5: esa es la regla de un error estándar.",
);
