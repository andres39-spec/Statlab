//! What the file for AI assistants says of the settings of accelerated life testing, regression
//! with life data and probit analysis (P11).

use super::{Notes, Text, means_level, n};

/// Where the lives are, and their distribution.
fn lives() -> Notes {
    vec![
        (
            "times",
            n(
                "A numeric column: each unit's time to failure or, if it had not failed, the time it had run. With \"ends\", the last time it was seen working (blank: it had failed by its first look).",
                "Una columna numérica: el tiempo hasta la falla de cada unidad o, si no había fallado, el tiempo que llevaba funcionando. Con \"ends\", la última vez que se vio funcionando (en blanco: ya había fallado en la primera revisión).",
            ),
        ),
        (
            "ends",
            n(
                "For units looked at only now and then: a column with the first time each was seen failed (blank: still working at the last look; the same as \"times\": it failed exactly then); null otherwise.",
                "Para unidades revisadas solo de vez en cuando: una columna con la primera vez que cada una se vio fallada (en blanco: seguía funcionando en la última revisión; igual que \"times\": falló justo entonces); null si no.",
            ),
        ),
        (
            "status",
            n(
                "A column that says how each unit ended: one value means that it failed, any other that it was still running. Null: every unit failed. Never leave out the units still running: they count.",
                "Una columna que dice cómo terminó cada unidad: un valor significa que falló, y cualquier otro que seguía funcionando. Null: todas fallaron. Nunca dejes fuera las unidades que siguen funcionando: cuentan.",
            ),
        ),
        (
            "failed",
            n(
                "The value of \"status\" that means failed, as text (\"1\" for the number 1), or null for the larger of two numbers or the one word that begins like \"failed\".",
                "El valor de \"status\" que significa que falló, como texto (\"1\" para el número 1), o null para el mayor de dos números o la única palabra que empieza como \"falló\".",
            ),
        ),
        (
            "frequency",
            n(
                "A column with the number of units each row stands for (whole numbers), or null for one a row.",
                "Una columna con el número de unidades que representa cada fila (enteros), o null si es una por fila.",
            ),
        ),
        (
            "family",
            n(
                "The distribution of the lives: \"weibull\" (wear and most failures), \"lognormal\" (electronics, fatigue, corrosion), \"exponential\" (failures at random), \"loglogistic\", or, for times that may be below 0, \"normal\", \"logistic\", \"smallest-extreme\" or \"largest-extreme\".",
                "La distribución de las vidas: \"weibull\" (desgaste y la mayoría de las fallas), \"lognormal\" (electrónica, fatiga, corrosión), \"exponential\" (fallas al azar), \"loglogistic\" o, para tiempos que pueden ser menores que 0, \"normal\", \"logistic\", \"smallest-extreme\" o \"largest-extreme\".",
            ),
        ),
    ]
}

/// What the fit is asked for.
fn asked() -> Notes {
    vec![
        (
            "given",
            n(
                "The shape (Weibull) or scale (the others) to hold rather than estimate, when earlier tests of the same failure give it, or null.",
                "La forma (Weibull) o la escala (las demás) que se mantiene en vez de estimarse, cuando pruebas anteriores de la misma falla la dan, o null.",
            ),
        ),
        (
            "percents",
            n(
                "The percents of units, between 0 and 100, to give the times of failure of: 10 for the B10 life, 50 for the median.",
                "Los porcentajes de unidades, entre 0 y 100, cuyos tiempos de falla se dan: 10 para la vida B10, 50 para la mediana.",
            ),
        ),
        (
            "survivalAt",
            n(
                "Times to give the chance of lasting past, such as the warranty's.",
                "Tiempos cuya probabilidad de superarse se da, como el de la garantía.",
            ),
        ),
        ("level", means_level()),
        ("residuals", n("Draw the probability plots of the residuals.", "Dibuja las gráficas de probabilidad de los residuos.")),
    ]
}

/// The settings' notes, if the command is one of these.
pub(super) fn notes(id: &str) -> Option<Notes> {
    let mut notes = lives();
    match id {
        "stat.reliability.accelerated-life" => {
            notes.extend([
                (
                    "stress",
                    n(
                        "A numeric column with the stress each unit ran under: the temperature in °C, the voltage, the load.",
                        "Una columna numérica con el esfuerzo bajo el que trabajó cada unidad: la temperatura en °C, el voltaje, la carga.",
                    ),
                ),
                (
                    "relation",
                    n(
                        "How life goes with the stress: \"arrhenius\" for a temperature in °C (gives the activation energy), \"inverse\" for 1 over the absolute temperature, \"power\" for a voltage, load, pressure or speed (life falls by the same share each time the stress doubles), \"linear\" for the stress as it is.",
                        "Cómo va la vida con el esfuerzo: \"arrhenius\" para una temperatura en °C (da la energía de activación), \"inverse\" para 1 sobre la temperatura absoluta, \"power\" para un voltaje, carga, presión o velocidad (la vida baja en la misma proporción cada vez que el esfuerzo se duplica), \"linear\" para el esfuerzo tal como es.",
                    ),
                ),
                ("stress2", n("A second stress, or null.", "Un segundo esfuerzo, o null.")),
                ("relation2", n("How life goes with the second stress.", "Cómo va la vida con el segundo esfuerzo.")),
                (
                    "interaction",
                    n(
                        "Whether the effect of one stress depends on the other's value; needs enough combinations tested.",
                        "Si el efecto de un esfuerzo depende del valor del otro; necesita suficientes combinaciones probadas.",
                    ),
                ),
                (
                    "design",
                    n(
                        "The stress in ordinary use, one value or more: the life there is what the test is for.",
                        "El esfuerzo en el uso normal, uno o más valores: la vida ahí es para lo que se hace la prueba.",
                    ),
                ),
                (
                    "design2",
                    n(
                        "The second stress in ordinary use: as many values as \"design\", paired in order.",
                        "El segundo esfuerzo en el uso normal: tantos valores como \"design\", emparejados en orden.",
                    ),
                ),
            ]);
            notes.extend(asked());
        }
        "stat.reliability.life-regression" => {
            notes.extend([
                (
                    "continuous",
                    n(
                        "Numeric predictors: columns whose size may change life.",
                        "Predictores numéricos: columnas cuyo tamaño puede cambiar la vida.",
                    ),
                ),
                (
                    "categorical",
                    n(
                        "Predictors taken as groups (text or numbers), each compared with its first group.",
                        "Predictores tomados como grupos (texto o números), cada uno comparado con su primer grupo.",
                    ),
                ),
                (
                    "model",
                    n(
                        "\"linear\": each predictor's own effect; \"interactions\": every pair's interaction too; \"quadratic\": those and the numeric predictors' squares.",
                        "\"linear\": el efecto propio de cada predictor; \"interactions\": también la interacción de cada par; \"quadratic\": esas y los cuadrados de los predictores numéricos.",
                    ),
                ),
                (
                    "predict",
                    n(
                        "Give the times and chances for the rows that have every predictor but no life.",
                        "Da los tiempos y probabilidades de las filas que tienen todos los predictores pero no la vida.",
                    ),
                ),
            ]);
            notes.extend(asked());
        }
        "stat.reliability.probit" => {
            notes = vec![
                (
                    "response",
                    n(
                        "How many units gave way (broke, tripped, failed) at each stress, when \"trials\" is given; else one unit's outcome a row, with two values.",
                        "Cuántas unidades cedieron (se rompieron, se dispararon, fallaron) en cada esfuerzo, cuando se da \"trials\"; si no, el resultado de una unidad por fila, con dos valores.",
                    ),
                ),
                (
                    "trials",
                    n(
                        "A column with how many units were tried at each stress, or null for one unit a row.",
                        "Una columna con cuántas unidades se probaron en cada esfuerzo, o null si hay una unidad por fila.",
                    ),
                ),
                (
                    "event",
                    n(
                        "With one unit a row, the outcome that means that it gave way, as text, or null for the larger number or the last text in order.",
                        "Con una unidad por fila, el resultado que significa que cedió, como texto, o null para el número mayor o el último texto en orden.",
                    ),
                ),
                (
                    "stress",
                    n(
                        "A numeric column with the stress: the drop height, the voltage, the force, the dose.",
                        "Una columna numérica con el esfuerzo: la altura de caída, el voltaje, la fuerza, la dosis.",
                    ),
                ),
                (
                    "group",
                    n(
                        "A column that tells kinds of unit apart (suppliers, designs), to compare their strengths, or null.",
                        "Una columna que distingue tipos de unidad (proveedores, diseños), para comparar sus resistencias, o null.",
                    ),
                ),
                (
                    "family",
                    n(
                        "The distribution of the strengths: \"normal\" (the probit), \"lognormal\", \"logistic\", \"loglogistic\", \"weibull\", \"smallest-extreme\" or \"largest-extreme\"; the lognormal, loglogistic and Weibull take the stress's logarithm.",
                        "La distribución de las resistencias: \"normal\" (el probit), \"lognormal\", \"logistic\", \"loglogistic\", \"weibull\", \"smallest-extreme\" o \"largest-extreme\"; la lognormal, la loglogística y la Weibull toman el logaritmo del esfuerzo.",
                    ),
                ),
                (
                    "natural",
                    n(
                        "The share of units (0 to below 1) that give way with no stress at all, if known; 0 otherwise.",
                        "La proporción de unidades (de 0 a menos de 1) que ceden sin ningún esfuerzo, si se conoce; 0 si no.",
                    ),
                ),
                (
                    "estimateNatural",
                    n(
                        "Estimate that share from the data instead; needs units tried at no stress or very low ones.",
                        "Estima esa proporción a partir de los datos; necesita unidades probadas sin esfuerzo o con muy poco.",
                    ),
                ),
                (
                    "percents",
                    n(
                        "The percents of units, between 0 and 100, to give the stresses of: the stress at which 1%, 10%, 50% give way.",
                        "Los porcentajes de unidades, entre 0 y 100, cuyos esfuerzos se dan: el esfuerzo en que cede el 1 %, el 10 %, el 50 %.",
                    ),
                ),
                ("stresses", n("Stresses to give the chance of holding at.", "Esfuerzos cuya probabilidad de aguantar se da.")),
                ("level", means_level()),
            ];
        }
        _ => return None,
    }
    Some(notes)
}

/// The rules of each command's settings.
pub(super) fn rules(id: &str) -> Option<Text> {
    Some(match id {
        "stat.reliability.accelerated-life" => n(
            "Every column is used once; not both \"ends\" and \"status\"; at least two different stresses and one failure; stresses for \"arrhenius\" and \"inverse\" are in °C, above -273.15, and for \"power\" above 0; \"design2\" has as many values as \"design\" and only goes with \"stress2\"; \"given\" is above 0 and not for the exponential; times are above 0 for the Weibull, exponential, lognormal and loglogistic.",
            "Cada columna se usa una sola vez; no \"ends\" y \"status\" a la vez; al menos dos esfuerzos distintos y una falla; los esfuerzos para \"arrhenius\" e \"inverse\" están en °C, por encima de -273.15, y para \"power\" por encima de 0; \"design2\" tiene tantos valores como \"design\" y solo va con \"stress2\"; \"given\" es mayor que 0 y no va con la exponencial; los tiempos son mayores que 0 para la Weibull, exponencial, lognormal y loglogística.",
        ),
        "stat.reliability.life-regression" => n(
            "At least one predictor; every column is used once; not both \"ends\" and \"status\"; at least one failure, and more failures than coefficients for a fit worth reading; \"given\" is above 0 and not for the exponential; times are above 0 for the Weibull, exponential, lognormal and loglogistic.",
            "Al menos un predictor; cada columna se usa una sola vez; no \"ends\" y \"status\" a la vez; al menos una falla, y más fallas que coeficientes para un ajuste que valga la pena leer; \"given\" es mayor que 0 y no va con la exponencial; los tiempos son mayores que 0 para la Weibull, exponencial, lognormal y loglogística.",
        ),
        "stat.reliability.probit" => n(
            "Every column is used once; the units that gave way are no more than those tried, in whole numbers; at least two different stresses, with some units giving way and others holding at the stresses in between; stresses are not below 0 for the lognormal, loglogistic and Weibull.",
            "Cada columna se usa una sola vez; las unidades que cedieron no son más que las probadas, en enteros; al menos dos esfuerzos distintos, con unidades que ceden y otras que aguantan en los esfuerzos intermedios; los esfuerzos no son menores que 0 para la lognormal, la loglogística y la Weibull.",
        ),
        _ => return None,
    })
}
