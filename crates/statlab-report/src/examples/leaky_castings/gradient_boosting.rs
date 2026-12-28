//! The leaky-castings example's steps for Stat › Predictive Analytics › Gradient boosting.

use super::{ExampleItem, names, note, object, step, text};

pub fn steps() -> Vec<ExampleItem> {
    vec![
        step("stat.predictive.gradient-boosting", |c, _| {
            object([
                ("response", text(c("porosity"))),
                ("continuous", names(c, ["pressure", "metal", "die", "speed", "dwell", "humidity"])),
                ("categorical", names(c, ["cavity"])),
                ("groups", text(c("melt"))),
            ])
        }),
        POROSITY,
        step("stat.predictive.gradient-boosting", |c, _| {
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
    "Gradient boosting (Stat › Predictive Analytics › Gradient boosting) adds up many small trees where the last command kept one: each corrects a little of what the ones before it still get wrong. No one can read 65 rounds of trees, so is the forecast better? Judged on whole melts it had never met, it accounts for 89.26% of the ups and downs of the porosity and misses by 0.194 points on average; the tree of 5 leaves gave 87.8% and 0.21. A little better, then, and that is worth knowing: the rules you can read lose almost nothing.\n\nIt leans on the pressure most, then on the cavity and the plunger’s speed, and a little on the metal’s temperature and the dwell. Shuffling the die’s temperature or the humidity makes its forecasts no worse than luck would. Of all the pairs, the cavity and the speed work together most for what they do: 16.51% of their joint effect belongs to neither alone, which is the fast plunger hurting only cavities B and D. At 45 MPa it expects 2.74% porosity, almost the same as at 60 MPa; that is not good news about 45 MPa but the model repeating the last thing it learned, and the row is marked as beyond the data.",
    "La potenciación del gradiente (Estadísticas › Análisis predictivo › Potenciación del gradiente) suma muchos árboles pequeños donde el comando anterior conservaba uno: cada uno corrige un poco de lo que los anteriores aún fallan. Nadie puede leer 65 rondas de árboles, así que ¿es mejor el pronóstico? Juzgado con coladas completas que nunca había visto, explica el 89.26% de los altibajos de la porosidad y falla por 0.194 puntos en promedio; el árbol de 5 hojas dio 87.8% y 0.21. Un poco mejor, entonces, y vale la pena saberlo: las reglas que puedes leer no pierden casi nada.\n\nSe apoya sobre todo en la presión, luego en la cavidad y en la velocidad del pistón, y un poco en la temperatura del metal y en la espera. Barajar la temperatura del molde o la humedad no empeora sus pronósticos más que el azar. De todos los pares, la cavidad y la velocidad son los que más actúan juntos para lo que hacen: el 16.51% de su efecto conjunto no es de ninguna por separado, que es el pistón rápido dañando solo las cavidades B y D. A 45 MPa espera 2.74% de porosidad, casi lo mismo que a 60 MPa; no es una buena noticia sobre los 45 MPa, sino el modelo repitiendo lo último que aprendió, y la fila queda marcada como fuera de los datos.",
);
const LEAKS: ExampleItem = note(
    "The same on the leak test, where the answer is a yes or a no. It names the wrong class for 6.50% of the housings it had not seen; the tree of three questions missed 6.0%. Where a few clear rules tell the whole story, many trees add nothing, so for this question use the tree. What boosting adds is a chance for each row of its own: 0.703 of a leak for the fast plunger in cavity B and 0.937 at 60 MPa, where the tree gives every housing of a leaf the same.\n\nA warning comes with it. Here the humidity gets a “perhaps”: shuffling it hurt the forecasts a little, but among seven columns the luckiest useless one often does as much, so it is a hint and not a finding. The porosity model and both trees found nothing in it, and one faint sign that three other looks deny is no reason to go back to blaming the humidity.",
    "Lo mismo con la prueba de fuga, donde la respuesta es un sí o un no. Nombra la clase equivocada en el 6.50% de las carcasas que no había visto; el árbol de tres preguntas falló en el 6.0%. Donde unas pocas reglas claras lo dicen todo, muchos árboles no añaden nada, así que para esta pregunta usa el árbol. Lo que añade la potenciación es una probabilidad propia para cada fila: 0.703 de tener fuga con el pistón rápido en la cavidad B y 0.937 a 60 MPa, donde el árbol da la misma a todas las carcasas de una hoja.\n\nTrae consigo una advertencia. Aquí la humedad recibe un «quizá»: barajarla empeoró un poco los pronósticos, pero entre siete columnas la inútil con más suerte a menudo logra lo mismo, así que es una pista y no un hallazgo. El modelo de la porosidad y los dos árboles no encontraron nada en ella, y una señal débil que otras tres miradas desmienten no es razón para volver a culpar a la humedad.",
);
