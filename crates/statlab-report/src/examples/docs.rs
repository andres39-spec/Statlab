//! What each command's settings mean, in words (v1's `src/recipes/docs.ts`): a short note per
//! setting and the rules a command's settings must keep together (the checks `commands.ts` makes
//! beyond their shapes). The file for AI assistants lists them beside each setting's type and
//! default; Run recipe shows a command's rules when a step breaks them. Notes give values as they
//! are written in a recipe, so they stay in JSON.

use crate::i18n::Lang;

/// A note in English and Spanish. Some are put together from shared pieces, so they are owned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub es: String,
}

impl Text {
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::En => &self.en,
            Lang::Es => &self.es,
        }
    }
}

/// A note for every setting of a command, by setting.
pub type Notes = Vec<(&'static str, Text)>;

fn n(en: &str, es: &str) -> Text {
    Text { en: en.to_owned(), es: es.to_owned() }
}

impl Text {
    fn owned(en: String, es: String) -> Text {
        Text { en, es }
    }
}

// ---- Notes shared by several commands ----

fn group() -> Text {
    n(
        "A column of group labels, for one set per group; null for none.",
        "Una columna con etiquetas de grupo, para un conjunto por grupo; null para ninguno.",
    )
}
fn numeric_columns(en: &str, es: &str) -> Text {
    n(&format!("Numeric columns, {en}."), &format!("Columnas numéricas, {es}."))
}
fn show_mean() -> Text {
    n("Mark each mean with a symbol.", "Marca cada media con un símbolo.")
}
fn tests() -> Text {
    n(
        "The tests for special causes to run, by number (see “Tests for special causes”).",
        "Las pruebas de causas especiales que se aplican, por número (ver “Pruebas de causas especiales”).",
    )
}
fn stage() -> Text {
    n(
        "A column whose value changes where a new stage starts (before and after a change, say), each stage with its own limits; null for one stage.",
        "Una columna cuyo valor cambia donde empieza una nueva etapa (antes y después de un cambio, por ejemplo), cada etapa con sus propios límites; null para una sola etapa.",
    )
}
fn column_layout() -> Text {
    n("Always \"column\": one value per row.", "Siempre \"column\": un valor por fila.")
}
fn ignored_subgroup() -> Text {
    n("Ignored: one value per row.", "No se usa: un valor por fila.")
}
fn ignored_sigma() -> Text {
    n("Ignored by this chart.", "Esta gráfica no lo usa.")
}
fn historical(mean: Text, sigma: bool) -> Text {
    Text {
        en: format!(
            "Known values to use instead of estimates from the data: \"mean\", {}{}; one value for all stages or one per stage (null to estimate that stage’s). [] estimates them all.",
            mean.en,
            if sigma { ", and \"sigma\", the standard deviation" } else { " (\"sigma\" is not used)" }
        ),
        es: format!(
            "Valores conocidos en lugar de estimarlos con los datos: \"mean\", {}{}; un valor para todas las etapas o uno por etapa (null estima el de esa etapa). [] los estima todos.",
            mean.es,
            if sigma { ", y \"sigma\", la desviación estándar" } else { " (\"sigma\" no se usa)" }
        ),
    }
}
fn subgroup_layout() -> Text {
    n(
        "\"column\": the subgroups follow each other down each column; \"rows\": one subgroup per row, across the columns.",
        "\"column\": los subgrupos se siguen hacia abajo en cada columna; \"rows\": un subgrupo por fila, a lo largo de las columnas.",
    )
}
fn subgroup_size() -> Text {
    n(
        "{ \"kind\": \"number\", \"value\": n } for subgroups of n consecutive rows; { \"kind\": \"column\", \"column\": name } to start a new subgroup wherever that column’s value changes. Ignored with \"rows\".",
        "{ \"kind\": \"number\", \"value\": n } para subgrupos de n filas seguidas; { \"kind\": \"column\", \"column\": nombre } para empezar un subgrupo nuevo donde cambia el valor de esa columna. No se usa con \"rows\".",
    )
}
fn sample_sizes() -> Text {
    n(
        "The subgroup (sample) sizes: { \"kind\": \"number\", \"value\": n } when every subgroup has n items, or { \"kind\": \"column\", \"column\": name } for a column with each subgroup’s size.",
        "Los tamaños de subgrupo (muestra): { \"kind\": \"number\", \"value\": n } si cada subgrupo tiene n piezas, o { \"kind\": \"column\", \"column\": nombre } para una columna con el tamaño de cada subgrupo.",
    )
}
fn subgroup_sigma() -> Text {
    n(
        "How σ within subgroups is estimated: \"rbar\" from the average range, \"sbar\" from the average standard deviation, \"pooled\" from the pooled standard deviation.",
        "Cómo se estima σ dentro de los subgrupos: \"rbar\" con el rango promedio, \"sbar\" con la desviación estándar promedio, \"pooled\" con la desviación estándar combinada.",
    )
}
fn order() -> Text {
    n(
        "The order of the categories: \"alphabetical\", \"worksheet\" (as they first appear), \"increasing\" or \"decreasing\" (by value).",
        "El orden de las categorías: \"alphabetical\" (alfabético), \"worksheet\" (como aparecen en la hoja), \"increasing\" o \"decreasing\" (por valor).",
    )
}

fn heatmap_order() -> Text {
    n(
        "\"data\" for the categories as they first appear, \"natural\" for numbers rising and text in order, \"mean\" for the highest mean first, or \"cluster\" to put lines alike side by side.",
        "\"data\" para las categorías como aparecen por primera vez, \"natural\" para los números de menor a mayor y el texto en orden, \"mean\" para la media más alta primero, o \"cluster\" para poner juntas las líneas parecidas.",
    )
}
fn subgroup_chart() -> Notes {
    vec![
        (
            "columns",
            numeric_columns(
                "one chart each; with \"rows\", the columns that together hold one subgroup per row",
                "una gráfica por columna; con \"rows\", las columnas que juntas tienen un subgrupo por fila",
            ),
        ),
        ("layout", subgroup_layout()),
        ("subgroup", subgroup_size()),
        ("stage", stage()),
        ("tests", tests()),
        ("sigma", subgroup_sigma()),
        ("historical", historical(n("the center line", "la línea central"), true)),
    ]
}

/// The time-weighted charts' notes, with each chart's own two numbers.
fn time_weighted_chart(own: [(&'static str, Text); 2]) -> Notes {
    let mut notes = vec![
        (
            "columns",
            numeric_columns(
                "one column of values in time order; with \"rows\", the columns that together hold one subgroup per row",
                "una columna de valores en orden de tiempo; con \"rows\", las columnas que juntas tienen un subgrupo por fila",
            ),
        ),
        ("layout", subgroup_layout()),
        (
            "subgroup",
            n(
                "With \"column\": the subgroup size ({\"kind\": \"number\", \"value\": n}, 1 for individual values, the default) or a column of subgroup IDs ({\"kind\": \"column\", \"column\": i}).",
                "Con \"column\": el tamaño del subgrupo ({\"kind\": \"number\", \"value\": n}, 1 para valores individuales, por omisión) o una columna de identificadores de subgrupo ({\"kind\": \"column\", \"column\": i}).",
            ),
        ),
        (
            "target",
            n(
                "The value the process should run at, μ₀, or null (the default) for the mean of every value.",
                "El valor en que debe operar el proceso, μ₀, o null (por omisión) para la media de todos los valores.",
            ),
        ),
        (
            "sigma",
            n(
                "The process's standard deviation σ if known, above 0, or null (the default) to estimate it: within subgroups, or by the average moving range for individual values.",
                "La desviación estándar σ del proceso si se conoce, mayor que 0, o null (por omisión) para estimarla: dentro de subgrupos, o por el rango móvil promedio para valores individuales.",
            ),
        ),
        (
            "sigmaMethod",
            n(
                "How σ is estimated within subgroups: \"pooled\" (the default), \"sbar\" or \"rbar\"; individual values always take the average moving range.",
                "Cómo se estima σ dentro de subgrupos: \"pooled\" (por omisión), \"sbar\" o \"rbar\"; los valores individuales siempre usan el rango móvil promedio.",
            ),
        ),
    ];
    notes.extend(own);
    notes
}

fn individuals_chart() -> Notes {
    vec![
        ("columns", numeric_columns("one chart each, values in time order", "una gráfica por columna, valores en orden de tiempo")),
        ("layout", column_layout()),
        ("subgroup", ignored_subgroup()),
        ("stage", stage()),
        ("tests", tests()),
        ("sigma", ignored_sigma()),
        ("historical", historical(n("the center line", "la línea central"), true)),
    ]
}

fn attributes_chart(counts: Text, sizes: bool, mean: Text) -> Notes {
    vec![
        ("columns", counts),
        ("layout", column_layout()),
        ("subgroup", if sizes { sample_sizes() } else { ignored_subgroup() }),
        ("stage", stage()),
        ("tests", tests()),
        ("sigma", ignored_sigma()),
        ("historical", historical(mean, false)),
    ]
}
fn defectives() -> Text {
    n(
        "Columns of counts of defective items in each subgroup, one chart each.",
        "Columnas con la cantidad de piezas defectuosas de cada subgrupo, una gráfica por columna.",
    )
}
fn defects() -> Text {
    n(
        "Columns of counts of defects in each subgroup, one chart each.",
        "Columnas con la cantidad de defectos de cada subgrupo, una gráfica por columna.",
    )
}
fn proportion() -> Text {
    n("the proportion defective, between 0 and 1", "la proporción de defectuosas, entre 0 y 1")
}

fn capability() -> Notes {
    vec![
        (
            "layout",
            n(
                "\"column\": one column holds the data, in subgroups; \"rows\": one subgroup per row, across 2 or more columns.",
                "\"column\": una columna tiene los datos, en subgrupos; \"rows\": un subgrupo por fila, a lo largo de 2 o más columnas.",
            ),
        ),
        (
            "columns",
            n(
                "One numeric column (with \"rows\", the columns of each subgroup).",
                "Una columna numérica (con \"rows\", las columnas de cada subgrupo).",
            ),
        ),
        (
            "subgroup",
            n(
                "{ \"kind\": \"number\", \"value\": n } for subgroups of n consecutive values (1 for single values); { \"kind\": \"column\", \"column\": name } for a column of subgroup IDs. Ignored with \"rows\".",
                "{ \"kind\": \"number\", \"value\": n } para subgrupos de n valores seguidos (1 para valores individuales); { \"kind\": \"column\", \"column\": nombre } para una columna de identificadores de subgrupo. No se usa con \"rows\".",
            ),
        ),
        ("lsl", n("The lower specification limit; null for none.", "El límite inferior de especificación; null si no hay.")),
        ("usl", n("The upper specification limit; null for none.", "El límite superior de especificación; null si no hay.")),
        ("target", n("The target, for Cpm; null for none.", "El valor objetivo, para Cpm; null si no hay.")),
        (
            "subgroupMethod",
            n(
                "How σ within is estimated from subgroups: \"pooled\" standard deviation, \"rbar\" average range or \"sbar\" average standard deviation.",
                "Cómo se estima σ dentro con subgrupos: \"pooled\" desviación estándar combinada, \"rbar\" rango promedio o \"sbar\" desviación estándar promedio.",
            ),
        ),
        (
            "individualMethod",
            n(
                "How σ within is estimated from single values: \"average-mr\" average moving range, \"median-mr\" median moving range, \"mssd\" square root of half the mean squared successive difference.",
                "Cómo se estima σ dentro con valores individuales: \"average-mr\" rango móvil promedio, \"median-mr\" rango móvil mediano, \"mssd\" raíz cuadrada de la mitad de la media de las diferencias sucesivas al cuadrado.",
            ),
        ),
        (
            "unbiased",
            n(
                "Use the unbiasing constants (c4, d2) in the estimates of σ.",
                "Usa las constantes de corrección de sesgo (c4, d2) en las estimaciones de σ.",
            ),
        ),
        (
            "historical",
            n(
                "A known \"mean\" and \"sigma\" to use instead of estimates from the data; null to estimate each.",
                "Una media (\"mean\") y una σ (\"sigma\") conocidas en lugar de estimarlas con los datos; null estima cada una.",
            ),
        ),
        (
            "tolerance",
            n(
                "The process spread in standard deviations for Cp and Pp (6 for ±3σ).",
                "La dispersión del proceso en desviaciones estándar para Cp y Pp (6 para ±3σ).",
            ),
        ),
        (
            "confidence",
            n(
                "Confidence intervals: { \"level\": percent, \"sides\": \"two\" for intervals or \"lower\" for lower bounds }; null for none.",
                "Intervalos de confianza: { \"level\": porcentaje, \"sides\": \"two\" para intervalos o \"lower\" para límites inferiores }; null para ninguno.",
            ),
        ),
        ("zValues", n("Also give the benchmark Z values.", "Da también los valores Z de referencia.")),
        (
            "tests",
            n(
                "Tests for special causes on the capability summary’s control chart (see “Tests for special causes”); the normal capability analysis has no chart.",
                "Pruebas de causas especiales en la gráfica de control del resumen de capacidad (ver “Pruebas de causas especiales”); el análisis de capacidad normal no tiene gráfica.",
            ),
        ),
    ]
}

fn subgrouped_values() -> Notes {
    vec![
        (
            "layout",
            n(
                "\"column\": subgroups down one column; \"rows\": one subgroup per row, across 2 or more columns.",
                "\"column\": subgrupos hacia abajo en una columna; \"rows\": un subgrupo por fila, a lo largo de 2 o más columnas.",
            ),
        ),
        (
            "subgroup",
            n(
                "{ \"kind\": \"number\", \"value\": n } for subgroups of n consecutive rows (1 for single values); { \"kind\": \"column\", \"column\": name } to start a subgroup wherever that column’s value changes.",
                "{ \"kind\": \"number\", \"value\": n } para subgrupos de n filas seguidas (1 para valores individuales); { \"kind\": \"column\", \"column\": nombre } para empezar un subgrupo donde cambia el valor de esa columna.",
            ),
        ),
    ]
}

fn alternative() -> Text {
    n(
        "\"not-equal\" for a two-sided test, \"less\" or \"greater\" for a one-sided one: what the mean (or difference) is suspected to be against the hypothesized value. A one-sided test gives a confidence bound rather than an interval.",
        "\"not-equal\" para una prueba bilateral, \"less\" o \"greater\" para una unilateral: lo que se sospecha de la media (o la diferencia) frente al valor hipotético. Una prueba unilateral da una cota de confianza en vez de un intervalo.",
    )
}
fn nonparametric_alternative() -> Text {
    n(
        "\"not-equal\" for a two-sided test, \"less\" or \"greater\" for a one-sided one: what the median (or difference) is suspected to be against the hypothesized value. The confidence interval is two-sided either way.",
        "\"not-equal\" para una prueba bilateral, \"less\" o \"greater\" para una unilateral: lo que se sospecha de la mediana (o la diferencia) frente al valor hipotético. El intervalo de confianza es bilateral en ambos casos.",
    )
}
fn nonparametric_level() -> Text {
    n(
        "The confidence level of the interval, in percent; the achieved confidence is shown beside it.",
        "El nivel de confianza del intervalo, en porcentaje; la confianza alcanzada se muestra junto a él.",
    )
}
fn equivalence_fields(ratio: bool) -> Vec<(&'static str, Text)> {
    let limit = if ratio { " For a ratio, a ratio above 0 (0.8 for 80%)." } else { "" };
    let limite = if ratio { " Para un cociente, un cociente mayor que 0 (0.8 para 80%)." } else { "" };
    vec![
        (
            "hypothesis",
            n(
                "\"between\" to show equivalence (the true value between the limits), \"greater\" to show it above the lower limit (noninferiority), \"less\" to show it below the upper limit.",
                "\"between\" para mostrar equivalencia (el valor verdadero entre los límites), \"greater\" para mostrarlo arriba del límite inferior (no inferioridad), \"less\" para mostrarlo debajo del límite superior.",
            ),
        ),
        (
            "lower",
            Text::owned(
                format!("The lower equivalence limit, for \"between\" and \"greater\"; null for \"less\".{limit}"),
                format!("El límite de equivalencia inferior, para \"between\" y \"greater\"; null para \"less\".{limite}"),
            ),
        ),
        (
            "upper",
            Text::owned(
                format!("The upper equivalence limit, for \"between\" and \"less\"; null for \"greater\".{limit}"),
                format!("El límite de equivalencia superior, para \"between\" y \"less\"; null para \"greater\".{limite}"),
            ),
        ),
        (
            "level",
            n(
                "The confidence level, in percent, from 60 to 99.99; each one-sided test is at α = 1 − level, and the interval for equivalence has this level.",
                "El nivel de confianza, en porcentaje, de 60 a 99.99; cada prueba unilateral es a α = 1 − nivel, y el intervalo para equivalencia tiene este nivel.",
            ),
        ),
    ]
}
fn equivalence_form(crossover: bool) -> Text {
    if crossover {
        n(
            "\"difference\" (test minus reference) or \"log\" (the ratio of the geometric means, tested on the logarithms; the data must be above 0).",
            "\"difference\" (prueba menos referencia) o \"log\" (el cociente de las medias geométricas, probado sobre los logaritmos; los datos deben ser mayores que 0).",
        )
    } else {
        n(
            "\"difference\" (test minus reference), \"ratio\" (test over reference, by Fieller's method; both means above 0) or \"log\" (the ratio of the geometric means, tested on the logarithms; the data must be above 0).",
            "\"difference\" (prueba menos referencia), \"ratio\" (prueba entre referencia, por el método de Fieller; ambas medias mayores que 0) o \"log\" (el cociente de las medias geométricas, probado sobre los logaritmos; los datos deben ser mayores que 0).",
        )
    }
}
fn means_level() -> Text {
    n("The confidence level of the interval or bound, in percent.", "El nivel de confianza del intervalo o la cota, en porcentaje.")
}
fn hypothesized_difference() -> Text {
    n(
        "The difference between the means the test assumes (0 for “no difference”).",
        "La diferencia entre las medias que supone la prueba (0 para “sin diferencia”).",
    )
}
fn paired_summary() -> Text {
    n(
        "The differences summarized, { \"n\": size, \"mean\": mean, \"stdev\": standard deviation }, in place of the columns (then null); null to use the columns.",
        "Las diferencias resumidas, { \"n\": tamaño, \"mean\": media, \"stdev\": desviación estándar }, en lugar de las columnas (entonces null); null para usar las columnas.",
    )
}
fn means_rules() -> Text {
    n(
        "The data come from columns (for a 2-sample t, two columns or \"samples\" with \"groups\") or from \"summary\", not both. Standard deviations and a known sigma are positive; the two columns are different; the level is from 1 to 99.99.",
        "Los datos vienen de columnas (en la t de 2 muestras, dos columnas o \"samples\" con \"groups\") o de \"summary\", no de ambos. Las desviaciones estándar y una sigma conocida son positivas; las dos columnas son distintas; el nivel va de 1 a 99.99.",
    )
}

fn basic_rules() -> Text {
    n(
        "The data come from columns or from \"summary\", not both; the two columns are different. Events are no more than trials, a standard deviation and a length are positive, and the level is from 1 to 99.99. A hypothesized proportion is between 0 and 1, a rate, standard deviation or ratio positive; the pooled estimates go with a difference of 0.",
        "Los datos vienen de columnas o de \"summary\", no de ambos; las dos columnas son distintas. Los eventos no superan a los ensayos, una desviación estándar y una longitud son positivas, y el nivel va de 1 a 99.99. Una proporción hipotética está entre 0 y 1, y una tasa, desviación estándar o razón es positiva; las estimaciones combinadas van con una diferencia de 0.",
    )
}
fn basic_summary(id: &str) -> Text {
    let two = id.contains(".two-");
    let (en, es) = if id.contains("proportion") {
        (
            "{ \"events\": number of events, \"trials\": number of trials }",
            "{ \"events\": número de eventos, \"trials\": número de ensayos }",
        )
    } else if id.contains("poisson") {
        ("{ \"total\": total of the counts, \"n\": number of counts }", "{ \"total\": total de los conteos, \"n\": número de conteos }")
    } else {
        ("{ \"n\": size, \"stdev\": standard deviation }", "{ \"n\": tamaño, \"stdev\": desviación estándar }")
    };
    if two {
        Text::owned(
            format!(
                "Both samples summarized, {{ \"first\": {en}, \"second\": {{ … }} }}, in place of the columns (then null); null to use the columns."
            ),
            format!(
                "Ambas muestras resumidas, {{ \"first\": {es}, \"second\": {{ … }} }}, en lugar de las columnas (entonces null); null para usar las columnas."
            ),
        )
    } else {
        Text::owned(
            format!("A sample summarized, {en}, in place of columns (then []); null to use the columns."),
            format!("Una muestra resumida, {es}, en lugar de columnas (entonces []); null para usar las columnas."),
        )
    }
}
fn basic_notes(id: &str) -> Notes {
    let one = id.contains(".one-");
    let proportion = id.contains("proportion");
    let poisson = id.contains("poisson");
    let mut notes = if one {
        let what = if proportion {
            n(
                "Columns of units, each value one unit (an event or not); one test each; [] with \"summary\".",
                "Columnas de unidades, cada valor una unidad (evento o no); una prueba por columna; [] con \"summary\".",
            )
        } else if poisson {
            n(
                "Numeric columns of counts (whole numbers, 0 or more); one test each; [] with \"summary\".",
                "Columnas numéricas de conteos (enteros, 0 o más); una prueba por columna; [] con \"summary\".",
            )
        } else {
            numeric_columns("one test each; [] with \"summary\"", "una prueba por columna; [] con \"summary\"")
        };
        vec![("columns", what)]
    } else {
        let what = if proportion {
            ("units, each value an event or not", "unidades, cada valor un evento o no")
        } else if poisson {
            ("counts", "conteos")
        } else {
            ("measurements", "mediciones")
        };
        vec![
            (
                "first",
                Text::owned(
                    format!("The first sample’s column of {}; null with \"summary\".", what.0),
                    format!("La columna de {} de la primera muestra; null con \"summary\".", what.1),
                ),
            ),
            (
                "second",
                Text::owned(
                    format!(
                        "The second sample’s column of {}; null with \"summary\". The difference or ratio is first against second.",
                        what.0
                    ),
                    format!(
                        "La columna de {} de la segunda muestra; null con \"summary\". La diferencia o razón es la primera frente a la segunda.",
                        what.1
                    ),
                ),
            ),
        ]
    };
    notes.push(("summary", basic_summary(id)));
    if proportion {
        notes.push((
            "event",
            n(
                "The value that counts as an event, as the cells show it; null for the largest number, or else the last text in alphabetical order. A column holds at most two different values.",
                "El valor que cuenta como evento, como lo muestran las celdas; null para el número mayor, o si no el último texto en orden alfabético. Una columna tiene como máximo dos valores distintos.",
            ),
        ));
    }
    if poisson {
        notes.push((
            "length",
            n(
                "The time or area each count covers, so the rate is per one unit of it (1 when each count is one month, one meter, one shift).",
                "El tiempo o el área que cubre cada conteo, para que la tasa sea por una unidad (1 cuando cada conteo es un mes, un metro, un turno).",
            ),
        ));
    }
    notes.push((
        "hypothesized",
        match id {
            "stat.basic.one-proportion" => n(
                "The proportion the test assumes, between 0 and 1; null for the confidence interval alone.",
                "La proporción que supone la prueba, entre 0 y 1; null para solo el intervalo de confianza.",
            ),
            "stat.basic.one-poisson" => n(
                "The rate the test assumes, per unit of \"length\"; null for the confidence interval alone.",
                "La tasa que supone la prueba, por unidad de \"length\"; null para solo el intervalo de confianza.",
            ),
            "stat.basic.one-variance" => n(
                "The standard deviation the test assumes; null for the confidence intervals alone.",
                "La desviación estándar que supone la prueba; null para solo los intervalos de confianza.",
            ),
            "stat.basic.two-variances" => n(
                "The ratio of standard deviations (first over second) the test assumes (1 for “equal”).",
                "La razón de desviaciones estándar (primera entre segunda) que supone la prueba (1 para “iguales”).",
            ),
            "stat.basic.two-proportions" => n(
                "The difference between the proportions the test assumes (0 for “no difference”).",
                "La diferencia entre las proporciones que supone la prueba (0 para “sin diferencia”).",
            ),
            _ => n(
                "The difference between the rates the test assumes (0 for “no difference”).",
                "La diferencia entre las tasas que supone la prueba (0 para “sin diferencia”).",
            ),
        },
    ));
    notes.push(("alternative", alternative()));
    notes.push(("level", means_level()));
    match id {
        "stat.basic.one-proportion" => notes.push((
            "method",
            n(
                "\"exact\" (Clopper-Pearson’s interval, and the adjusted Blaker interval when two-sided, with the exact binomial test), \"wilson\", \"agresti-coull\" or \"normal\" (the normal approximation’s interval, with the score test).",
                "\"exact\" (el intervalo de Clopper-Pearson, y el de Blaker ajustado si es bilateral, con la prueba binomial exacta), \"wilson\", \"agresti-coull\" o \"normal\" (el intervalo de la aproximación normal, con la prueba de puntaje).",
            ),
        )),
        "stat.basic.one-poisson" => notes.push((
            "method",
            n("\"exact\" (Garwood’s interval and the exact test) or \"normal\" (the normal approximation).", "\"exact\" (el intervalo de Garwood y la prueba exacta) o \"normal\" (la aproximación normal)."),
        )),
        "stat.basic.two-proportions" => notes.push((
            "pooled",
            n("Use the pooled proportion for the test (true, only for a difference of 0), or each sample’s own (false).", "Usar la proporción combinada en la prueba (true, solo con una diferencia de 0), o la de cada muestra (false)."),
        )),
        "stat.basic.two-poisson" => notes.push((
            "pooled",
            n("Use the pooled rate for the test (true, only for a difference of 0), or each sample’s own (false).", "Usar la tasa combinada en la prueba (true, solo con una diferencia de 0), o la de cada muestra (false)."),
        )),
        "stat.basic.two-variances" => notes.push((
            "normal",
            n(
                "The data are normal: the F test (true); otherwise Bonett’s and Levene’s tests, which need no normality (false).",
                "Los datos son normales: la prueba F (true); si no, las pruebas de Bonett y de Levene, que no necesitan normalidad (false).",
            ),
        )),
        _ => {}
    }
    notes
}

fn with(mut notes: Notes, more: Notes) -> Notes {
    notes.extend(more);
    notes
}

/// `NOTES[id]`: a note for every setting of a command (none for an id that is not a command).
/// The notes of a power and sample size calculation.
fn power_notes(id: &str) -> Notes {
    let test = &id["stat.power.".len()..];
    let mut notes = vec![(
        "sizes",
        match test {
            "two-t" | "two-proportions" | "two-variances" => n(
                "Sample sizes of each group, whole numbers; [] to find them.",
                "Tamaños de muestra de cada grupo, números enteros; [] para encontrarlos.",
            ),
            "one-way" => n(
                "Sample sizes of each level, whole numbers from 2; [] to find them.",
                "Tamaños de muestra de cada nivel, números enteros desde 2; [] para encontrarlos.",
            ),
            "one-z" | "one-proportion" => {
                n("Sample sizes, whole numbers; [] to find them.", "Tamaños de muestra, números enteros; [] para encontrarlos.")
            }
            _ => n(
                "Sample sizes, whole numbers from 2; [] to find them.",
                "Tamaños de muestra, números enteros desde 2; [] para encontrarlos.",
            ),
        },
    )];
    notes.push(match test {
        "one-proportion" => (
            "proportions",
            n(
                "The true proportions to detect, between 0 and 1, such as 0.035; [] to find them.",
                "Las proporciones verdaderas que se quieren detectar, entre 0 y 1, como 0.035; [] para encontrarlas.",
            ),
        ),
        "two-proportions" => (
            "proportions",
            n(
                "The first group's proportions to detect against the baseline, between 0 and 1; [] to find them.",
                "Las proporciones del primer grupo que se quieren detectar frente a la base, entre 0 y 1; [] para encontrarlas.",
            ),
        ),
        "one-variance" => (
            "ratios",
            n(
                "Ratios of the true standard deviation to the hypothesized one (of variances with \"scale\": \"variance\"), above 0; [] to find them.",
                "Cocientes de la desviación estándar verdadera entre la hipotética (de varianzas con \"scale\": \"variance\"), mayores que 0; [] para encontrarlos.",
            ),
        ),
        "two-variances" => (
            "ratios",
            n(
                "Ratios of the first group's standard deviation to the second's (of variances with \"scale\": \"variance\"), above 0; [] to find them.",
                "Cocientes de la desviación estándar del primer grupo entre la del segundo (de varianzas con \"scale\": \"variance\"), mayores que 0; [] para encontrarlos.",
            ),
        ),
        "one-way" => (
            "differences",
            n(
                "The largest differences between two level means to detect, 0 or more; [] to find them.",
                "Las mayores diferencias entre dos medias de nivel que se quieren detectar, 0 o más; [] para encontrarlas.",
            ),
        ),
        "two-t" => (
            "differences",
            n(
                "Differences between the two means to detect (first minus second); [] to find them.",
                "Diferencias entre las dos medias que se quieren detectar (primera menos segunda); [] para encontrarlas.",
            ),
        ),
        "paired-t" => (
            "differences",
            n(
                "Mean differences to detect, against 0; [] to find them.",
                "Diferencias medias que se quieren detectar, frente a 0; [] para encontrarlas.",
            ),
        ),
        _ => (
            "differences",
            n(
                "Differences between the true mean and the hypothesized one to detect; [] to find them.",
                "Diferencias entre la media verdadera y la hipotética que se quieren detectar; [] para encontrarlas.",
            ),
        ),
    });
    notes.push((
        "powers",
        n(
            "Power values, the chance of finding the effect, between 0 and 1, such as 0.9; [] to find them. Give two of the three lists.",
            "Valores de potencia, la probabilidad de encontrar el efecto, entre 0 y 1, como 0.9; [] para encontrarlos. Da dos de las tres listas.",
        ),
    ));
    match test {
        "one-proportion" => notes.push((
            "hypothesized",
            n("The proportion the test assumes, between 0 and 1.", "La proporción que supone la prueba, entre 0 y 1."),
        )),
        "two-proportions" => {
            notes.push(("baseline", n("The second group's proportion, between 0 and 1.", "La proporción del segundo grupo, entre 0 y 1.")))
        }
        "one-variance" | "two-variances" => {
            notes.push((
                "scale",
                n(
                    "\"stdev\" when the ratios are of standard deviations, \"variance\" when they are of variances.",
                    "\"stdev\" cuando los cocientes son de desviaciones estándar, \"variance\" cuando son de varianzas.",
                ),
            ));
            if test == "two-variances" {
                notes.push((
                    "method",
                    n(
                        "\"f\" for the F test (normal data), \"levene\" for Levene's test.",
                        "\"f\" para la prueba F (datos normales), \"levene\" para la prueba de Levene.",
                    ),
                ));
            }
        }
        "one-way" => {
            notes.push(("levels", n("The number of levels (groups), from 2 to 1000.", "El número de niveles (grupos), de 2 a 1000.")))
        }
        _ => {}
    }
    if matches!(test, "one-z" | "one-t" | "two-t" | "paired-t" | "one-way") {
        notes.push((
            "sigma",
            if test == "paired-t" {
                n(
                    "The standard deviation of the paired differences, above 0.",
                    "La desviación estándar de las diferencias pareadas, mayor que 0.",
                )
            } else if test == "one-z" {
                n("The known standard deviation, above 0.", "La desviación estándar conocida, mayor que 0.")
            } else {
                n(
                    "The standard deviation expected within each group, above 0.",
                    "La desviación estándar que se espera dentro de cada grupo, mayor que 0.",
                )
            },
        ));
    }
    if test != "one-way" {
        notes.push((
            "alternative",
            n(
                "\"not-equal\" for a two-sided test, \"less\" or \"greater\" for a one-sided one; a one-sided test's effects lie on its side.",
                "\"not-equal\" para una prueba bilateral, \"less\" o \"greater\" para una unilateral; los efectos de una prueba unilateral quedan de su lado.",
            ),
        ));
    }
    notes
        .push(("alpha", n("The significance level, between 0 and 1, such as 0.05.", "El nivel de significancia, entre 0 y 1, como 0.05.")));
    notes
}

/// The notes of a resampling command's settings.
fn resampling_notes(id: &str) -> Notes {
    let mut notes = if id == "stat.resampling.bootstrap-one" {
        vec![
            ("columns", n("Columns of numbers, each bootstrapped on its own.", "Columnas de números, cada una con su propio bootstrap.")),
            (
                "statistic",
                n(
                    "The statistic to bootstrap: \"mean\", \"median\", \"stdev\", \"variance\", \"sum\", \"minimum\" or \"maximum\".",
                    "El estadístico del bootstrap: \"mean\", \"median\", \"stdev\", \"variance\", \"sum\", \"minimum\" o \"maximum\".",
                ),
            ),
        ]
    } else {
        vec![
            ("first", n("The first sample's column of numbers.", "La columna de números de la primera muestra.")),
            (
                "second",
                n("The second sample's column of numbers, another column.", "La columna de números de la segunda muestra, otra columna."),
            ),
            (
                "statistic",
                n(
                    "\"mean\" or \"median\": the difference compared is the first sample's minus the second's.",
                    "\"mean\" o \"median\": la diferencia que se compara es la de la primera muestra menos la de la segunda.",
                ),
            ),
        ]
    };
    if id == "stat.resampling.randomization" {
        notes.extend([
            (
                "alternative",
                n(
                    "\"not-equal\", \"less\" (the first's statistic below the second's) or \"greater\".",
                    "\"not-equal\", \"less\" (el estadístico de la primera debajo del de la segunda) o \"greater\".",
                ),
            ),
            (
                "method",
                n(
                    "\"auto\" tries every split of the values when there are few enough (an exact p-value), else shuffles; \"sampled\" always shuffles.",
                    "\"auto\" prueba todas las divisiones de los valores cuando son pocas (un valor p exacto); si no, mezcla al azar; \"sampled\" siempre mezcla.",
                ),
            ),
        ]);
    }
    notes.extend([
        (
            "resamples",
            n(
                "How many resamples or shuffles, a whole number from 1 to 1000000 (10000 by default).",
                "Cuántas remuestras o mezclas, un número entero de 1 a 1000000 (10000 de forma predeterminada).",
            ),
        ),
        (
            "seed",
            n(
                "The random seed, a whole number from 0 (2026 by default); the same seed gives the same result.",
                "La semilla aleatoria, un número entero desde 0 (2026 de forma predeterminada); la misma semilla da el mismo resultado.",
            ),
        ),
    ]);
    if id != "stat.resampling.randomization" {
        notes.extend([
            (
                "interval",
                n(
                    "\"two-sided\", \"lower\" (a lower bound) or \"upper\" (an upper bound).",
                    "\"two-sided\", \"lower\" (un límite inferior) o \"upper\" (un límite superior).",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the percentile interval, in percent, from 50 to 99.99 (95 by default).",
                    "El nivel de confianza del intervalo percentil, en porcentaje, de 50 a 99.99 (95 de forma predeterminada).",
                ),
            ),
        ]);
    }
    notes
}

pub fn notes(id: &str) -> Notes {
    match id {
        id if id.starts_with("stat.resampling.") => resampling_notes(id),
        "stat.power.estimation" => vec![
            (
                "parameter",
                n(
                    "What to estimate: \"mean\", \"proportion\", \"rate\" (Poisson), \"stdev\" or \"variance\".",
                    "Qué estimar: \"mean\", \"proportion\", \"rate\" (Poisson), \"stdev\" o \"variance\".",
                ),
            ),
            (
                "planning",
                n(
                    "The planning value: the standard deviation for a mean, else the proportion (between 0 and 1), rate, standard deviation or variance expected.",
                    "El valor de planeación: la desviación estándar para una media; si no, la proporción (entre 0 y 1), tasa, desviación estándar o varianza esperada.",
                ),
            ),
            (
                "known",
                n(
                    "For a mean, whether σ is known (z) or estimated from the data (t).",
                    "Para una media, si σ es conocida (z) o se estima de los datos (t).",
                ),
            ),
            (
                "length",
                n(
                    "For a rate, the length (time, area or amount) each unit is observed for.",
                    "Para una tasa, la longitud (tiempo, área o cantidad) que se observa cada unidad.",
                ),
            ),
            ("margins", n("Margins of error, above 0; [] to find them.", "Márgenes de error, mayores que 0; [] para encontrarlos.")),
            (
                "sizes",
                n(
                    "Sample sizes, whole numbers (from 2 for a t interval, a standard deviation or a variance); [] to find them.",
                    "Tamaños de muestra, números enteros (desde 2 para un intervalo t, una desviación estándar o una varianza); [] para encontrarlos.",
                ),
            ),
            (
                "interval",
                n(
                    "\"two-sided\", \"lower\" (a lower bound) or \"upper\" (an upper bound).",
                    "\"two-sided\", \"lower\" (un límite inferior) o \"upper\" (un límite superior).",
                ),
            ),
            ("level", n("Confidence level, in percent.", "Nivel de confianza, en porcentaje.")),
        ],
        "stat.power.tolerance-intervals" => vec![
            (
                "coverage",
                n(
                    "The minimum percentage of the population the interval covers, such as 95.",
                    "El porcentaje mínimo de la población que cubre el intervalo, como 95.",
                ),
            ),
            (
                "targets",
                n(
                    "Maximum acceptable percentages, above the minimum and below 100; [] to find them.",
                    "Porcentajes máximos aceptables, mayores que el mínimo y menores que 100; [] para encontrarlos.",
                ),
            ),
            (
                "sizes",
                n(
                    "Sample sizes, whole numbers from 2; [] to find them.",
                    "Tamaños de muestra, números enteros desde 2; [] para encontrarlos.",
                ),
            ),
            ("interval", n("\"two-sided\" or \"one-sided\" (a bound).", "\"two-sided\" o \"one-sided\" (un límite).")),
            ("level", n("Confidence level, in percent.", "Nivel de confianza, en porcentaje.")),
            (
                "probability",
                n(
                    "The chance at most of covering more than the maximum percentage, such as 0.05.",
                    "La probabilidad máxima de cubrir más que el porcentaje máximo, como 0.05.",
                ),
            ),
        ],
        "stat.power.factorial" | "stat.power.plackett-burman" => {
            let factorial = id == "stat.power.factorial";
            let mut notes = vec![
                if factorial {
                    ("factors", n("The number of factors, 2 to 15.", "El número de factores, de 2 a 15."))
                } else {
                    (
                        "factors",
                        n(
                            "The number of factors, 2 to 47, fewer than the runs.",
                            "El número de factores, de 2 a 47, menos que las corridas.",
                        ),
                    )
                },
                if factorial {
                    (
                        "corners",
                        n(
                            "The corner points of one replicate: 2^k for the full factorial, or a fraction's runs (such as 8 for a 2^(4-1) or 16 for a 2^(6-2)).",
                            "Los puntos de esquina de una réplica: 2^k para el factorial completo, o las corridas de una fracción (como 8 para un 2^(4-1) o 16 para un 2^(6-2)).",
                        ),
                    )
                } else {
                    (
                        "corners",
                        n(
                            "The runs of one replicate: 12, 20, 24, 28, 36, 40, 44 or 48.",
                            "Las corridas de una réplica: 12, 20, 24, 28, 36, 40, 44 o 48.",
                        ),
                    )
                },
            ];
            if factorial {
                notes.push((
                    "order",
                    n(
                        "The model's highest order: 1 for main effects, 2 (the default) to add the two-factor interactions; aliased terms count once.",
                        "El orden más alto del modelo: 1 para efectos principales, 2 (por omisión) para agregar las interacciones de dos factores; los términos con alias cuentan una vez.",
                    ),
                ));
            }
            notes.extend([
                ("replicates", n("Numbers of replicates, whole numbers from 1; [] to find them.", "Números de réplicas, enteros desde 1; [] para encontrarlos.")),
                (
                    "effects",
                    n(
                        "Effects to detect, above 0, in the response's units: a factor's mean at its high level less its mean at its low level; [] to find them.",
                        "Efectos por detectar, mayores que 0, en las unidades de la respuesta: la media de un factor en su nivel alto menos su media en su nivel bajo; [] para encontrarlos.",
                    ),
                ),
                ("powers", n("Power values, between 0 and 1; [] to find them.", "Valores de potencia, entre 0 y 1; [] para encontrarlos.")),
                (
                    "centers",
                    n(
                        "Center points in each block (in the whole design when \"blocks\" is false); 0 for none.",
                        "Puntos centrales en cada bloque (en todo el diseño cuando \"blocks\" es false); 0 para ninguno.",
                    ),
                ),
                ("blocks", n("Whether each replicate is a block of its own.", "Si cada réplica es un bloque propio.")),
                (
                    "curvature",
                    n(
                        "Whether the model has the center points' term (true by default); it takes one degree of freedom when there are center points.",
                        "Si el modelo lleva el término de los puntos centrales (true por omisión); toma un grado de libertad cuando hay puntos centrales.",
                    ),
                ),
                (
                    "sigma",
                    n(
                        "The standard deviation of runs at the same settings, from past runs or a previous experiment's residuals.",
                        "La desviación estándar de corridas con los mismos ajustes, de corridas pasadas o de los residuos de un experimento anterior.",
                    ),
                ),
                ("alpha", n("The significance level, such as 0.05.", "El nivel de significancia, como 0.05.")),
            ]);
            notes
        }
        id if id.starts_with("stat.power.") => power_notes(id),
        "stat.basic.descriptive" => vec![("columns", numeric_columns("each summarized on its own", "cada una resumida por separado"))],
        "stat.basic.graphical-summary" => vec![
            ("columns", numeric_columns("one summary each", "un resumen por columna")),
            (
                "confidence",
                n(
                    "The confidence level of the intervals for the mean, median and standard deviation, in percent.",
                    "El nivel de confianza de los intervalos de la media, la mediana y la desviación estándar, en porcentaje.",
                ),
            ),
        ],
        "stat.basic.normality" => vec![
            ("column", n("The numeric column to test.", "La columna numérica que se prueba.")),
            (
                "test",
                n(
                    "\"ad\" Anderson-Darling, \"rj\" Ryan-Joiner (similar to Shapiro-Wilk), \"ks\" Kolmogorov-Smirnov.",
                    "\"ad\" Anderson-Darling, \"rj\" Ryan-Joiner (parecida a Shapiro-Wilk), \"ks\" Kolmogorov-Smirnov.",
                ),
            ),
        ],
        "stat.basic.one-z" | "stat.basic.one-t" => {
            let z = id == "stat.basic.one-z";
            let mut notes = vec![
                ("columns", numeric_columns("one test each; [] with \"summary\"", "una prueba por columna; [] con \"summary\"")),
                (
                    "summary",
                    if z {
                        n(
                            "A sample summarized, { \"n\": size, \"mean\": mean }, in place of columns; null to use the columns.",
                            "Una muestra resumida, { \"n\": tamaño, \"mean\": media }, en lugar de columnas; null para usar las columnas.",
                        )
                    } else {
                        n(
                            "A sample summarized, { \"n\": size, \"mean\": mean, \"stdev\": standard deviation }, in place of columns; null to use the columns.",
                            "Una muestra resumida, { \"n\": tamaño, \"mean\": media, \"stdev\": desviación estándar }, en lugar de columnas; null para usar las columnas.",
                        )
                    },
                ),
                (
                    "hypothesized",
                    n(
                        "The mean the test assumes; null for the confidence interval alone.",
                        "La media que supone la prueba; null para solo el intervalo de confianza.",
                    ),
                ),
                ("alternative", alternative()),
                ("level", means_level()),
            ];
            if z {
                notes.push((
                    "sigma",
                    n(
                        "The process’s known standard deviation, from long experience rather than these data.",
                        "La desviación estándar conocida del proceso, por larga experiencia y no por estos datos.",
                    ),
                ));
            }
            notes
        }
        "stat.basic.two-t" => vec![
            (
                "first",
                n(
                    "The first sample’s numeric column; null with \"summary\".",
                    "La columna numérica de la primera muestra; null con \"summary\".",
                ),
            ),
            (
                "second",
                n(
                    "The second sample’s numeric column; null with \"summary\".",
                    "La columna numérica de la segunda muestra; null con \"summary\".",
                ),
            ),
            (
                "samples",
                n(
                    "Both samples in one numeric column, told apart by \"groups\", in place of \"first\" and \"second\"; null otherwise.",
                    "Ambas muestras en una columna numérica, distinguidas por \"groups\", en lugar de \"first\" y \"second\"; null si no.",
                ),
            ),
            (
                "groups",
                n(
                    "With \"samples\": the column of exactly two groups (text or numbers) that tells the samples apart; the test is of the first group, in sorted order, minus the second. null otherwise.",
                    "Con \"samples\": la columna de exactamente dos grupos (texto o números) que distingue las muestras; la prueba es del primer grupo, en orden, menos el segundo. null si no.",
                ),
            ),
            (
                "summary",
                n(
                    "Both samples summarized, { \"first\": { \"n\", \"mean\", \"stdev\" }, \"second\": { … } }, in place of the columns; null to use the columns.",
                    "Ambas muestras resumidas, { \"first\": { \"n\", \"mean\", \"stdev\" }, \"second\": { … } }, en lugar de las columnas; null para usar las columnas.",
                ),
            ),
            ("hypothesized", hypothesized_difference()),
            ("alternative", alternative()),
            ("level", means_level()),
            (
                "pooled",
                n(
                    "Assume equal variances and pool them (true), or Welch’s test with its own degrees of freedom (false).",
                    "Suponer varianzas iguales y combinarlas (true), o la prueba de Welch con sus propios grados de libertad (false).",
                ),
            ),
        ],
        "stat.basic.paired-t" => vec![
            (
                "first",
                n(
                    "The first measurement of each item, a numeric column; null with \"summary\".",
                    "La primera medición de cada pieza, una columna numérica; null con \"summary\".",
                ),
            ),
            (
                "second",
                n(
                    "The second measurement of the same items, row by row; the differences are first minus second.",
                    "La segunda medición de las mismas piezas, fila por fila; las diferencias son la primera menos la segunda.",
                ),
            ),
            ("summary", paired_summary()),
            ("hypothesized", hypothesized_difference()),
            ("alternative", alternative()),
            ("level", means_level()),
        ],
        "stat.basic.one-proportion"
        | "stat.basic.two-proportions"
        | "stat.basic.one-poisson"
        | "stat.basic.two-poisson"
        | "stat.basic.one-variance"
        | "stat.basic.two-variances" => basic_notes(id),
        "stat.basic.correlation" => vec![
            ("columns", numeric_columns("two or more; every pair is correlated", "dos o más; se correlaciona cada par")),
            (
                "method",
                n(
                    "\"pearson\" for a straight-line relationship, or \"spearman\" (on the ranks) for any rising or falling one, and for data with outliers.",
                    "\"pearson\" para una relación en línea recta, o \"spearman\" (sobre los rangos) para cualquiera que suba o baje, y para datos con valores atípicos.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of each correlation’s interval, in percent.",
                    "El nivel de confianza del intervalo de cada correlación, en porcentaje.",
                ),
            ),
        ],
        "stat.basic.covariance" => {
            vec![("columns", numeric_columns("one or more; every pair’s covariance", "una o más; la covarianza de cada par"))]
        }
        "stat.basic.outlier" => vec![
            ("columns", numeric_columns("one test each", "una prueba por columna")),
            (
                "method",
                n(
                    "\"grubbs\": Grubbs’ test; \"r10\", \"r11\", \"r12\", \"r20\", \"r21\" or \"r22\": Dixon’s ratio test with that ratio (r10 for 3 to 7 values, r11 for 8 to 10, r21 for 11 to 13, r22 for 14 to 25).",
                    "\"grubbs\": la prueba de Grubbs; \"r10\", \"r11\", \"r12\", \"r20\", \"r21\" o \"r22\": la prueba de Dixon con esa razón (r10 para 3 a 7 valores, r11 para 8 a 10, r21 para 11 a 13, r22 para 14 a 25).",
                ),
            ),
            (
                "alternative",
                n(
                    "\"either\" tests the smallest or the largest value, whichever is farther from the mean; \"smallest\" or \"largest\" tests that one.",
                    "\"either\" prueba el valor menor o el mayor, el que esté más lejos de la media; \"smallest\" o \"largest\" prueba ese.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level, in percent: a value is an outlier when the p-value is below 1 minus it (95 for α = 0.05).",
                    "El nivel de confianza, en porcentaje: un valor es atípico cuando el valor p es menor que 1 menos él (95 para α = 0.05).",
                ),
            ),
        ],
        "stat.basic.poisson-fit" => vec![
            ("column", n("The column of counts: whole numbers 0 or more.", "La columna de conteos: números enteros 0 o mayores.")),
            (
                "frequencies",
                n(
                    "A column of how many units had each count, row by row; null when each row is one unit.",
                    "Una columna con cuántas unidades tuvieron cada conteo, fila por fila; null cuando cada fila es una unidad.",
                ),
            ),
            (
                "historical",
                n(
                    "A known Poisson mean to test against, above 0; null to use the data’s own mean.",
                    "Una media de Poisson conocida contra la cual probar, mayor que 0; null para usar la media de los datos.",
                ),
            ),
        ],
        "stat.anova.one-way" => vec![
            (
                "columns",
                numeric_columns(
                    "with \"factor\", the one response column; without it, two or more, one level each (up to 30 levels)",
                    "con \"factor\", la única columna de respuesta; sin él, dos o más, un nivel cada una (hasta 30 niveles)",
                ),
            ),
            (
                "factor",
                n(
                    "A column of level labels for the response's rows; null when each column is a level.",
                    "Una columna con las etiquetas de nivel de las filas de la respuesta; null cuando cada columna es un nivel.",
                ),
            ),
            (
                "equalVariances",
                n(
                    "true for the F test with the pooled standard deviation; false for Welch's test, each level with its own spread.",
                    "true para la prueba F con la desviación estándar agrupada; false para la prueba de Welch, cada nivel con su propia dispersión.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the means' intervals and the comparisons, in percent.",
                    "El nivel de confianza de los intervalos de las medias y de las comparaciones, en porcentaje.",
                ),
            ),
            (
                "comparisons",
                n(
                    "The comparisons of the means, pair by pair: \"tukey\" and \"fisher\" with equal variances, \"games-howell\" without; [] for none.",
                    "Las comparaciones de las medias, par por par: \"tukey\" y \"fisher\" con varianzas iguales, \"games-howell\" sin ellas; [] para ninguna.",
                ),
            ),
        ],
        "stat.anova.equal-variances" => vec![
            (
                "columns",
                numeric_columns(
                    "with \"factor\", the one response column; without it, two or more, one level each (up to 30 levels)",
                    "con \"factor\", la única columna de respuesta; sin él, dos o más, un nivel cada una (hasta 30 niveles)",
                ),
            ),
            (
                "factor",
                n(
                    "A column of level labels for the response's rows; null when each column is a level.",
                    "Una columna con las etiquetas de nivel de las filas de la respuesta; null cuando cada columna es un nivel.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the standard deviations' intervals, taken together (Bonferroni), and of the multiple comparisons test, in percent.",
                    "El nivel de confianza de los intervalos de las desviaciones estándar, en conjunto (Bonferroni), y de la prueba de comparaciones múltiples, en porcentaje.",
                ),
            ),
            (
                "normal",
                n(
                    "false for the multiple comparisons test and Levene's, for any shape; true for Bartlett's test (the F test for two levels) and Levene's, for normal data.",
                    "false para la prueba de comparaciones múltiples y la de Levene, para cualquier forma; true para la prueba de Bartlett (la prueba F para dos niveles) y la de Levene, para datos normales.",
                ),
            ),
        ],
        "stat.anova.main-effects" | "stat.anova.interaction" => {
            let pairs = id == "stat.anova.interaction";
            let mut notes: Notes = vec![
                ("columns", numeric_columns("the responses, one plot each", "las respuestas, una gráfica cada una")),
                (
                    "factors",
                    if pairs {
                        n(
                            "2 to 9 columns of levels (numbers or text, up to 50 levels each), none of them a response; each pair gets a panel, a line for each level of the second.",
                            "De 2 a 9 columnas de niveles (números o texto, hasta 50 niveles cada una), ninguna de ellas una respuesta; cada par tiene un panel, con una línea por cada nivel del segundo.",
                        )
                    } else {
                        n(
                            "1 to 9 columns of levels (numbers or text, up to 50 levels each), none of them a response; each gets a panel.",
                            "De 1 a 9 columnas de niveles (números o texto, hasta 50 niveles cada una), ninguna de ellas una respuesta; cada una tiene un panel.",
                        )
                    },
                ),
            ];
            if pairs {
                notes.push((
                    "full",
                    n(
                        "true to draw each pair both ways round, each factor's levels once along the axis and once as lines; false to draw each pair once.",
                        "true para dibujar cada par en los dos sentidos, los niveles de cada factor una vez en el eje y otra como líneas; false para dibujar cada par una vez.",
                    ),
                ));
            }
            notes
        }
        "stat.tables.tally" => vec![
            (
                "columns",
                n(
                    "One or more columns of levels, numbers, text or dates; each gets its own table.",
                    "Una o más columnas de niveles, números, texto o fechas; cada una tiene su propia tabla.",
                ),
            ),
            ("percents", n("true to show each level's percent of N.", "true para mostrar el porcentaje de N de cada nivel.")),
            (
                "cumulative",
                n(
                    "true to show the cumulative counts (and percents, with \"percents\") from the first level down.",
                    "true para mostrar los conteos acumulados (y los porcentajes, con \"percents\") desde el primer nivel.",
                ),
            ),
        ],
        "stat.tables.cross-tabulation" => vec![
            ("rowVariable", n("The column whose levels are the table's rows.", "La columna cuyos niveles son las filas de la tabla.")),
            (
                "columnVariable",
                n("The column whose levels are the table's columns.", "La columna cuyos niveles son las columnas de la tabla."),
            ),
            (
                "frequencies",
                n(
                    "A column of how many times each row was seen (whole numbers 0 or more); null when each row is one item.",
                    "Una columna con cuántas veces se vio cada fila (números enteros 0 o mayores); null cuando cada fila es un artículo.",
                ),
            ),
            (
                "percents",
                n(
                    "\"none\", or a table of the percents of each \"row\", each \"column\" or the \"total\".",
                    "\"none\", o una tabla de los porcentajes de cada fila (\"row\"), cada columna (\"column\") o del total (\"total\").",
                ),
            ),
            ("expected", n("true to show the expected counts.", "true para mostrar los conteos esperados.")),
            (
                "contributions",
                n(
                    "true to show each cell's contribution to chi-square.",
                    "true para mostrar la contribución de cada celda a chi-cuadrada.",
                ),
            ),
            (
                "residuals",
                n("true to show the standardized and adjusted residuals.", "true para mostrar los residuos estandarizados y ajustados."),
            ),
        ],
        "stat.tables.tabulated" => vec![
            ("rowVariable", n("The column whose levels are the tables' rows.", "La columna cuyos niveles son las filas de las tablas.")),
            (
                "columnVariable",
                n(
                    "A column whose levels are the tables' columns; null for one table with a column for each statistic.",
                    "Una columna cuyos niveles son las columnas de las tablas; null para una tabla con una columna por estadístico.",
                ),
            ),
            (
                "layerVariable",
                n(
                    "A third factor, with a table for each of its levels and one for all of them; null for none.",
                    "Un tercer factor, con una tabla por cada uno de sus niveles y otra para todos; null para ninguno.",
                ),
            ),
            ("columns", numeric_columns("one to 20", "de una a 20")),
            (
                "statistics",
                n(
                    "One or more of \"count\", \"missing\", \"sum\", \"mean\", \"stdev\", \"variance\", \"minimum\", \"q1\", \"median\", \"q3\", \"maximum\", and the counts' percents \"rowPercent\", \"columnPercent\" and \"totalPercent\".",
                    "Uno o más de \"count\", \"missing\", \"sum\", \"mean\", \"stdev\", \"variance\", \"minimum\", \"q1\", \"median\", \"q3\", \"maximum\", y los porcentajes de los conteos \"rowPercent\" (fila), \"columnPercent\" (columna) y \"totalPercent\" (total).",
                ),
            ),
        ],
        "stat.tables.chi-square-fit" => vec![
            (
                "column",
                n(
                    "The observed count of each category, one per row, with \"summarized\": true; or each item's category, with false.",
                    "El conteo observado de cada categoría, uno por fila, con \"summarized\": true; o la categoría de cada artículo, con false.",
                ),
            ),
            (
                "summarized",
                n(
                    "true when \"column\" holds counts; false when it holds one category per row, which the test counts.",
                    "true cuando \"column\" tiene conteos; false cuando tiene una categoría por fila, que la prueba cuenta.",
                ),
            ),
            (
                "names",
                n(
                    "Beside summarized counts, a column naming each category, row by row; null to number them by row.",
                    "Junto a conteos resumidos, una columna que nombra cada categoría, fila por fila; null para numerarlas por fila.",
                ),
            ),
            (
                "test",
                n(
                    "\"equal\" proportions; \"specific\" proportions that add up to 1; or \"historical\" counts, in proportion.",
                    "Proporciones iguales (\"equal\"); proporciones específicas (\"specific\") que suman 1; o conteos históricos (\"historical\"), en proporción.",
                ),
            ),
            (
                "proportions",
                n(
                    "For \"specific\" or \"historical\", a column of the proportions or past counts: beside the counts, row by row, or in the categories' sorted order for counted categories; null for \"equal\".",
                    "Para \"specific\" o \"historical\", una columna de las proporciones o los conteos pasados: junto a los conteos, fila por fila, o en el orden de las categorías contadas; null para \"equal\".",
                ),
            ),
        ],
        "stat.equivalence.one-sample" => {
            let mut fields = vec![
                (
                    "column",
                    n("The sample, a numeric column; null with \"summary\".", "La muestra, una columna numérica; null con \"summary\"."),
                ),
                (
                    "summary",
                    n(
                        "The sample summarized, { \"n\", \"mean\", \"stdev\" }, in place of the column; null to use the column.",
                        "La muestra resumida, { \"n\", \"mean\", \"stdev\" }, en lugar de la columna; null para usar la columna.",
                    ),
                ),
                (
                    "target",
                    n(
                        "The target or reference value; the limits are on the mean minus the target.",
                        "El valor objetivo o de referencia; los límites son sobre la media menos el objetivo.",
                    ),
                ),
                (
                    "multiply",
                    n(
                        "Whether the limits are multiples of the target (-0.05 and 0.05 for ±5%); the target must then be above 0.",
                        "Si los límites son múltiplos del objetivo (-0.05 y 0.05 para ±5%); el objetivo debe ser entonces mayor que 0.",
                    ),
                ),
            ];
            fields.extend(equivalence_fields(false));
            fields
        }
        "stat.equivalence.two-sample" => {
            let mut fields = vec![
                (
                    "test",
                    n(
                        "The test sample's numeric column; null with \"summary\".",
                        "La columna numérica de la muestra de prueba; null con \"summary\".",
                    ),
                ),
                (
                    "reference",
                    n(
                        "The reference sample's numeric column, another column; null with \"summary\".",
                        "La columna numérica de la muestra de referencia, otra columna; null con \"summary\".",
                    ),
                ),
                (
                    "summary",
                    n(
                        "Both samples summarized, { \"test\": { \"n\", \"mean\", \"stdev\" }, \"reference\": { … } }, in place of the columns; null to use the columns. Not with \"log\".",
                        "Ambas muestras resumidas, { \"test\": { \"n\", \"mean\", \"stdev\" }, \"reference\": { … } }, en lugar de las columnas; null para usar las columnas. No con \"log\".",
                    ),
                ),
                ("form", equivalence_form(false)),
                (
                    "pooled",
                    n(
                        "Assume equal variances and pool them (true), or Welch's degrees of freedom (false).",
                        "Suponer varianzas iguales y combinarlas (true), o los grados de libertad de Welch (false).",
                    ),
                ),
            ];
            fields.extend(equivalence_fields(true));
            fields
        }
        "stat.equivalence.paired" => {
            let mut fields = vec![
                (
                    "test",
                    n("The test measurement of each item, a numeric column.", "La medición de prueba de cada pieza, una columna numérica."),
                ),
                (
                    "reference",
                    n(
                        "The reference measurement of the same items, row by row, another column.",
                        "La medición de referencia de las mismas piezas, fila por fila, otra columna.",
                    ),
                ),
                ("form", equivalence_form(false)),
            ];
            fields.extend(equivalence_fields(true));
            fields
        }
        "stat.equivalence.crossover" => {
            let mut fields = vec![
                (
                    "column",
                    n(
                        "The response, a column of numbers, one row per subject and period.",
                        "La respuesta, una columna de números, una fila por sujeto y periodo.",
                    ),
                ),
                ("subject", n("A column naming each row's subject.", "Una columna con el sujeto de cada fila.")),
                ("period", n("A column naming each row's period, two values.", "Una columna con el periodo de cada fila, dos valores.")),
                (
                    "treatment",
                    n("A column naming each row's treatment, two values.", "Una columna con el tratamiento de cada fila, dos valores."),
                ),
                (
                    "testLevel",
                    n(
                        "The test treatment's value in the treatment column, as shown; the other is the reference.",
                        "El valor del tratamiento de prueba en la columna de tratamientos, como se muestra; el otro es la referencia.",
                    ),
                ),
                ("form", equivalence_form(true)),
            ];
            fields.extend(equivalence_fields(true));
            fields
        }
        "stat.nonparametrics.sign" | "stat.nonparametrics.wilcoxon" => vec![
            ("columns", numeric_columns("one test each", "una prueba por columna")),
            (
                "hypothesized",
                n(
                    "The median the test assumes; null for the confidence interval alone.",
                    "La mediana que supone la prueba; null para solo el intervalo de confianza.",
                ),
            ),
            ("alternative", nonparametric_alternative()),
            ("level", nonparametric_level()),
        ],
        "stat.nonparametrics.mann-whitney" => vec![
            ("first", n("The first sample's column of numbers.", "La columna de números de la primera muestra.")),
            (
                "second",
                n("The second sample's column of numbers, another column.", "La columna de números de la segunda muestra, otra columna."),
            ),
            (
                "hypothesized",
                n(
                    "The difference between the medians (first minus second) the test assumes (0 for “no difference”).",
                    "La diferencia entre las medianas (primera menos segunda) que supone la prueba (0 para “sin diferencia”).",
                ),
            ),
            ("alternative", nonparametric_alternative()),
            ("level", nonparametric_level()),
        ],
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" => vec![
            ("column", n("The response, a column of numbers.", "La respuesta, una columna de números.")),
            (
                "factor",
                n(
                    "A column of level labels for the response's rows, numbers or text.",
                    "Una columna con las etiquetas de nivel de las filas de la respuesta, números o texto.",
                ),
            ),
        ],
        "stat.nonparametrics.friedman" => vec![
            ("column", n("The response, a column of numbers.", "La respuesta, una columna de números.")),
            (
                "treatment",
                n(
                    "A column naming each row's treatment, the levels compared.",
                    "Una columna con el tratamiento de cada fila, los niveles que se comparan.",
                ),
            ),
            (
                "block",
                n(
                    "A column naming each row's block; each block holds one value of each treatment, and incomplete blocks are left out.",
                    "Una columna con el bloque de cada fila; cada bloque tiene un valor de cada tratamiento, y los bloques incompletos se dejan fuera.",
                ),
            ),
        ],
        "stat.nonparametrics.runs" => vec![
            ("columns", numeric_columns("one test each, values in time order", "una prueba por columna, valores en orden de tiempo")),
            (
                "above",
                n(
                    "The value to count runs above and below; null for each column's mean.",
                    "El valor para contar corridas arriba y abajo; null para la media de cada columna.",
                ),
            ),
        ],
        "stat.anova.means" => vec![
            (
                "column",
                n(
                    "The response: measurements for \"normal\", the defectives of each sample for \"binomial\", the defects of each sample for \"poisson\".",
                    "La respuesta: mediciones para \"normal\", los defectuosos de cada muestra para \"binomial\", los defectos de cada muestra para \"poisson\".",
                ),
            ),
            (
                "distribution",
                n(
                    "\"normal\" compares the means of a factor's levels; \"binomial\" the proportions of samples of one size; \"poisson\" the counts of samples of one size, each row a sample.",
                    "\"normal\" compara las medias de los niveles de un factor; \"binomial\" las proporciones de muestras de un mismo tamaño; \"poisson\" los conteos de muestras de un mismo tamaño, cada fila una muestra.",
                ),
            ),
            (
                "factor",
                n(
                    "For \"normal\", the factor column whose levels are compared; null for \"binomial\" and \"poisson\".",
                    "Para \"normal\", la columna del factor cuyos niveles se comparan; null para \"binomial\" y \"poisson\".",
                ),
            ),
            (
                "factor2",
                n(
                    "For \"normal\", a second factor: one chart for each factor and one for their interaction, with every combination the same size; null for one factor.",
                    "Para \"normal\", un segundo factor: una gráfica para cada factor y otra para su interacción, con todas las combinaciones del mismo tamaño; null para un factor.",
                ),
            ),
            (
                "size",
                n(
                    "For \"binomial\", the size of every sample, a whole number 1 or more; null otherwise.",
                    "Para \"binomial\", el tamaño de cada muestra, un número entero 1 o mayor; null en otro caso.",
                ),
            ),
            (
                "alpha",
                n(
                    "The level of significance for the chart as a whole, from 0.000001 to 0.5.",
                    "El nivel de significancia para la gráfica completa, de 0.000001 a 0.5.",
                ),
            ),
        ],
        "graph.histogram" => vec![
            ("columns", numeric_columns("one histogram each", "un histograma por columna")),
            (
                "fit",
                n(
                    "Draw the normal curve with the data’s mean and standard deviation.",
                    "Dibuja la curva normal con la media y la desviación estándar de los datos.",
                ),
            ),
        ],
        "graph.boxplot" => vec![
            (
                "columns",
                numeric_columns("one box each (one per group with \"group\")", "una caja por columna (una por grupo con \"group\")"),
            ),
            ("group", group()),
            ("showMean", show_mean()),
        ],
        "graph.individual-value" => vec![
            (
                "columns",
                numeric_columns("one plot each (one per group with \"group\")", "una gráfica por columna (una por grupo con \"group\")"),
            ),
            ("group", group()),
            ("showMean", show_mean()),
        ],
        "graph.time-series" => vec![
            ("columns", numeric_columns("values in time order", "valores en orden de tiempo")),
            (
                "stamp",
                n(
                    "A date or time column for the x axis; null to number the points 1, 2, 3…",
                    "Una columna de fecha u hora para el eje x; null para numerar los puntos 1, 2, 3…",
                ),
            ),
            (
                "overlay",
                n(
                    "Draw every column on one graph (true) or each on its own (false).",
                    "Dibuja todas las columnas en una gráfica (true) o cada una aparte (false).",
                ),
            ),
        ],
        "graph.probability" => vec![
            ("columns", numeric_columns("one plot each", "una gráfica por columna")),
            (
                "distribution",
                n("The distribution fitted, by maximum likelihood.", "La distribución que se ajusta, por máxima verosimilitud."),
            ),
            (
                "level",
                n(
                    "The confidence level of the band around the fitted line, in percent; null for no band.",
                    "El nivel de confianza de la banda alrededor de la línea ajustada, en porcentaje; null para no dibujarla.",
                ),
            ),
        ],
        "graph.distribution" => vec![
            (
                "distributions",
                n(
                    "One to four distributions drawn together, each { \"id\": a distribution id, \"values\": its parameters in order } (see “Distributions”).",
                    "De una a cuatro distribuciones dibujadas juntas, cada una { \"id\": el identificador de la distribución, \"values\": sus parámetros en orden } (ver “Distribuciones”).",
                ),
            ),
            (
                "shade",
                n(
                    "A shaded area under a single distribution: { \"by\": \"x\" or \"probability\", \"area\": \"right\", \"left\", \"both\" (both tails) or \"middle\", \"values\": the cut value, or two values, lower first, for \"both\" or \"middle\" by x }; null for none.",
                    "Un área sombreada bajo una sola distribución: { \"by\": \"x\" o \"probability\", \"area\": \"right\", \"left\", \"both\" (las dos colas) o \"middle\", \"values\": el valor de corte, o dos valores, el menor primero, para \"both\" o \"middle\" por x }; null para ninguna.",
                ),
            ),
        ],
        "graph.dotplot" => vec![
            (
                "columns",
                numeric_columns(
                    "one row of dots each (one per group with \"group\")",
                    "una fila de puntos por columna (una por grupo con \"group\")",
                ),
            ),
            ("group", group()),
        ],
        "graph.interval" => vec![
            (
                "columns",
                numeric_columns(
                    "one interval each (one per group with \"group\")",
                    "un intervalo por columna (uno por grupo con \"group\")",
                ),
            ),
            ("group", group()),
            (
                "bars",
                n(
                    "\"ci\" confidence intervals for the mean, \"se\" the mean ±1 standard error.",
                    "\"ci\" intervalos de confianza de la media, \"se\" la media ±1 error estándar.",
                ),
            ),
            ("level", n("The confidence level in percent, for \"ci\".", "El nivel de confianza en porcentaje, para \"ci\".")),
            (
                "pooled",
                n(
                    "Use the pooled standard deviation of all groups, as one-way ANOVA does.",
                    "Usa la desviación estándar combinada de todos los grupos, como el ANOVA de un factor.",
                ),
            ),
            ("showData", n("Show the values beside each interval.", "Muestra los valores junto a cada intervalo.")),
        ],
        "graph.scatterplot" => vec![
            ("ys", n("Columns for the vertical axis, one graph each.", "Columnas para el eje vertical, una gráfica por columna.")),
            ("x", n("The column for the horizontal axis.", "La columna del eje horizontal.")),
            (
                "group",
                n(
                    "A column of group labels, each group in its own color and symbol; null for none.",
                    "Una columna con etiquetas de grupo, cada grupo con su color y símbolo; null para ninguno.",
                ),
            ),
            (
                "line",
                n(
                    "\"none\", \"linear\" (a least-squares line, with r and R-sq) or \"connect\" (join the points in worksheet order).",
                    "\"none\", \"linear\" (una recta de mínimos cuadrados, con r y R-cuad.) o \"connect\" (une los puntos en el orden de la hoja).",
                ),
            ),
        ],
        "graph.matrix" => vec![
            ("columns", numeric_columns("2 to 10, plotted pair by pair", "de 2 a 10, graficadas por pares")),
            (
                "group",
                n(
                    "A column of group labels, each group in its own color and symbol; null for none.",
                    "Una columna con etiquetas de grupo, cada grupo con su color y símbolo; null para ninguno.",
                ),
            ),
            ("layout", n("\"full\" grid or \"lower\" triangle.", "\"full\" la cuadrícula completa o \"lower\" el triángulo inferior.")),
            ("line", n("Add a least-squares line to each plot.", "Agrega una recta de mínimos cuadrados a cada gráfica.")),
        ],
        "graph.bubble" => vec![
            ("y", n("The column for the vertical axis.", "La columna del eje vertical.")),
            ("x", n("The column for the horizontal axis.", "La columna del eje horizontal.")),
            (
                "size",
                n(
                    "A numeric column whose values set each bubble’s area.",
                    "Una columna numérica cuyos valores fijan el área de cada burbuja.",
                ),
            ),
            (
                "group",
                n(
                    "A column of group labels, each group in its own color; null for none.",
                    "Una columna con etiquetas de grupo, cada grupo con su color; null para ninguno.",
                ),
            ),
            (
                "label",
                n(
                    "A column whose values label the bubbles; null for none.",
                    "Una columna cuyos valores rotulan las burbujas; null para ninguna.",
                ),
            ),
        ],
        "graph.bar" => vec![
            (
                "bars",
                n(
                    "\"counts\": count the rows in each category; \"function\": a statistic of each variable in each category; \"table\": values already summarized, one row per category.",
                    "\"counts\": cuenta las filas de cada categoría; \"function\": una estadística de cada variable en cada categoría; \"table\": valores ya resumidos, una fila por categoría.",
                ),
            ),
            (
                "ys",
                n(
                    "The variables, up to 7, for \"function\" or \"table\" bars; [] for \"counts\".",
                    "Las variables, hasta 7, para barras \"function\" o \"table\"; [] para \"counts\".",
                ),
            ),
            ("stat", n("The statistic of \"function\" bars.", "La estadística de las barras \"function\".")),
            (
                "categories",
                n(
                    "One or two category columns; a second one splits each bar of the first. For \"table\", the column naming each row’s category.",
                    "Una o dos columnas de categorías; la segunda divide cada barra de la primera. Para \"table\", la columna que nombra la categoría de cada fila.",
                ),
            ),
            ("layout", n("\"cluster\" bars side by side or \"stack\" them.", "\"cluster\" barras lado a lado o \"stack\" apiladas.")),
            (
                "percent",
                n(
                    "\"none\", \"total\" (percent of all bars) or \"category\" (percent within each category).",
                    "\"none\", \"total\" (porcentaje de todas las barras) o \"category\" (porcentaje dentro de cada categoría).",
                ),
            ),
            ("order", order()),
            ("labels", n("Write each bar’s value on it.", "Escribe el valor de cada barra sobre ella.")),
        ],
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => vec![
            (
                "z",
                n("The numeric column drawn as the height over X and Y.", "La columna numérica que se dibuja como la altura sobre X y Y."),
            ),
            ("y", n("The numeric column for the second setting.", "La columna numérica del segundo valor.")),
            ("x", n("The numeric column for the first setting.", "La columna numérica del primer valor.")),
            (
                "mesh",
                n(
                    "2 to 100 nodes along each side of the mesh (25 by default), used only when the rows do not form a full grid of X and Y; then each node is the inverse-distance average of the rows (Shepard's method).",
                    "2 a 100 nodos en cada lado de la malla (25 por omisión), que solo se usan cuando las filas no forman una cuadrícula completa de X y Y; entonces cada nodo es el promedio de las filas ponderado por el inverso de la distancia (método de Shepard).",
                ),
            ),
            (
                "levels",
                n(
                    "0 (the default) for round contour levels chosen by themselves, or 1 to 6 levels spaced evenly between the lowest and highest Z; the wireframe draws none.",
                    "0 (por omisión) para niveles de contorno redondos elegidos solos, o de 1 a 6 niveles repartidos por igual entre la Z más baja y la más alta; la malla no dibuja ninguno.",
                ),
            ),
        ],
        "graph.advanced.heatmap" => vec![
            (
                "rowVariable",
                n(
                    "The column whose categories go down the side, numbers, text or dates, at most 200.",
                    "La columna cuyas categorías van a un lado, números, texto o fechas, 200 como máximo.",
                ),
            ),
            (
                "columnVariable",
                n("The column whose categories go across, at most 200.", "La columna cuyas categorías van a lo ancho, 200 como máximo."),
            ),
            (
                "value",
                n(
                    "The numeric column the cells summarize; null to count the rows of each pairing.",
                    "La columna numérica que resumen las celdas; null para contar las filas de cada combinación.",
                ),
            ),
            (
                "statistic",
                n(
                    "What each cell holds: \"mean\", \"median\", \"sum\", \"count\", \"minimum\", \"maximum\" or \"stdev\".",
                    "Lo que lleva cada celda: \"mean\" (media), \"median\" (mediana), \"sum\" (suma), \"count\" (conteo), \"minimum\", \"maximum\" o \"stdev\" (desviación estándar).",
                ),
            ),
            ("rowOrder", heatmap_order()),
            ("columnOrder", heatmap_order()),
            (
                "scale",
                n(
                    "\"sequential\", one color, or \"diverging\", two colors either side of \"center\", for values with a natural middle such as a target or 0.",
                    "\"sequential\", un solo color, o \"diverging\", dos colores a cada lado de \"center\", para valores con un medio natural como un objetivo o 0.",
                ),
            ),
            (
                "center",
                n(
                    "The diverging scale's middle; null with a sequential one.",
                    "El medio de la escala divergente; null con una secuencial.",
                ),
            ),
            (
                "low",
                n(
                    "The scale's low end, so one extreme cell does not wash out the rest; null for the lowest cell.",
                    "El extremo bajo de la escala, para que una celda extrema no apague las demás; null para la celda más baja.",
                ),
            ),
            ("high", n("The scale's high end; null for the highest cell.", "El extremo alto de la escala; null para la celda más alta.")),
            (
                "show",
                n("true to write the values in the cells where they fit.", "true para escribir los valores en las celdas donde quepan."),
            ),
        ],
        "graph.builder" => vec![
            (
                "type",
                n(
                    "The picture: \"histogram\", \"dotplot\", \"boxplot\", \"individual\" (every value), \"interval\" (means with 95% intervals), \"bar\", \"scatter\", \"series\" (in row order), \"means\" (points of a statistic, joined with \"connect\") or \"map\" (a heat map of two factors).",
                    "La gráfica: \"histogram\", \"dotplot\" (puntos apilados), \"boxplot\", \"individual\" (cada valor), \"interval\" (medias con intervalos del 95%), \"bar\", \"scatter\" (dispersión), \"series\" (en el orden de las filas), \"means\" (puntos de un estadístico, unidos con \"connect\") o \"map\" (un mapa de calor de dos factores).",
                ),
            ),
            (
                "ys",
                n(
                    "The numeric columns for Y, up to 12, each in panels of its own; none to count the rows with \"bar\", \"means\" or \"map\".",
                    "Las columnas numéricas para Y, hasta 12, cada una en sus propios paneles; ninguna para contar las filas con \"bar\", \"means\" o \"map\".",
                ),
            ),
            (
                "x",
                n(
                    "The column across: groups, or numbers with \"scatter\"; with \"series\", what the axis shows under the rows. Null for none; \"histogram\" takes none.",
                    "La columna a lo ancho: grupos, o números con \"scatter\"; con \"series\", lo que muestra el eje bajo las filas. Null para ninguna; \"histogram\" no lleva.",
                ),
            ),
            (
                "color",
                n(
                    "The column whose groups take a color each, at most 7 for filled marks; the rows of a \"map\". Null for none.",
                    "La columna cuyos grupos llevan un color cada uno, 7 como máximo en marcas rellenas; las filas de un \"map\". Null para ninguna.",
                ),
            ),
            (
                "panel",
                n(
                    "The column whose groups get a panel each, at most 24 panels in all. Null for none.",
                    "La columna cuyos grupos llevan un panel cada uno, 24 paneles como máximo en total. Null para ninguna.",
                ),
            ),
            (
                "size",
                n(
                    "With \"scatter\", a numeric column that sets each point's size; null for none.",
                    "Con \"scatter\", una columna numérica que fija el tamaño de cada punto; null para ninguna.",
                ),
            ),
            (
                "statistic",
                n(
                    "What \"bar\", \"means\" and \"map\" show of each group: \"mean\", \"median\", \"sum\", \"count\", \"minimum\", \"maximum\" or \"stdev\".",
                    "Lo que \"bar\", \"means\" y \"map\" muestran de cada grupo: \"mean\" (media), \"median\" (mediana), \"sum\" (suma), \"count\" (conteo), \"minimum\", \"maximum\" o \"stdev\" (desviación estándar).",
                ),
            ),
            (
                "overlay",
                n(
                    "true to draw several Y columns on the same axes, a color each, for columns in the same units.",
                    "true para dibujar varias columnas Y en los mismos ejes, un color cada una, para columnas en las mismas unidades.",
                ),
            ),
            (
                "connect",
                n(
                    "true to join the groups' means (or what \"means\" shows) across X, or a scatterplot's points in the order of X.",
                    "true para unir las medias de los grupos (o lo que muestra \"means\") a lo largo de X, o los puntos de una dispersión en el orden de X.",
                ),
            ),
            ("means", show_mean()),
            (
                "fit",
                n(
                    "With \"scatter\", true to draw each group's least-squares line.",
                    "Con \"scatter\", true para dibujar la línea de mínimos cuadrados de cada grupo.",
                ),
            ),
            (
                "shared",
                n(
                    "true (the default) for the same scales in every panel, so heights compare; false for scales of their own.",
                    "true (por omisión) para las mismas escalas en cada panel, así las alturas se comparan; false para escalas propias.",
                ),
            ),
            (
                "filter",
                n(
                    "The rows to draw: {\"column\", \"levels\", \"low\", \"high\"} with \"levels\" a list of the column's values as text, or \"low\" and \"high\" a range of numbers (either null); null for every row.",
                    "Las filas por dibujar: {\"column\", \"levels\", \"low\", \"high\"} con \"levels\" una lista de valores de la columna como texto, o \"low\" y \"high\" un rango de números (cualquiera null); null para todas las filas.",
                ),
            ),
            (
                "title",
                n("The title, or \"\" for one from the columns' names.", "El título, o \"\" para uno con los nombres de las columnas."),
            ),
        ],
        "graph.advanced.correlogram" => vec![
            ("columns", numeric_columns("2 to 50; every pair is correlated", "de 2 a 50; se correlaciona cada par")),
            (
                "method",
                n(
                    "\"pearson\" for straight-line relationships, or \"spearman\" (on the ranks) for any rising or falling one, and for data with outliers.",
                    "\"pearson\" para relaciones en línea recta, o \"spearman\" (sobre los rangos) para cualquiera que suba o baje, y para datos con valores atípicos.",
                ),
            ),
            ("level", means_level()),
            (
                "order",
                n(
                    "\"given\" for the columns as listed, or \"cluster\" to put those that rise together side by side.",
                    "\"given\" para las columnas como se listan, o \"cluster\" para poner juntas las que suben a la vez.",
                ),
            ),
            (
                "shape",
                n(
                    "\"triangle\", each pair once, or \"square\", each pair both ways.",
                    "\"triangle\", cada par una vez, o \"square\", cada par en los dos sentidos.",
                ),
            ),
        ],
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => vec![
            (
                "columns",
                n(
                    "2 to 20 numeric columns, one axis each, in the order drawn. Only neighbours are easy to compare, so put side by side the ones you want to compare.",
                    "De 2 a 20 columnas numéricas, un eje cada una, en el orden en que se dibujan. Solo los vecinos se comparan con facilidad, así que pon juntos los que quieras comparar.",
                ),
            ),
            (
                "scale",
                n(
                    "\"range\" (default): each axis from its column's smallest value to its largest; \"z\": each in standard deviations from its mean; \"common\": all on one scale, only for columns in the same units.",
                    "\"range\" (por omisión): cada eje del valor más pequeño de su columna al más grande; \"z\": cada uno en desviaciones estándar desde su media; \"common\": todos en una misma escala, solo para columnas en las mismas unidades.",
                ),
            ),
            (
                "flipped",
                n(
                    "Those of \"columns\" drawn upside down, their largest value at the bottom, which turns crossing lines into parallel ones; [] for none.",
                    "Las de \"columns\" que se dibujan al revés, con su valor más grande abajo, lo que convierte líneas que se cruzan en paralelas; [] para ninguna.",
                ),
            ),
            ("group", n("A column whose groups (up to 7) color the lines.", "Una columna cuyos grupos (hasta 7) dan color a las líneas.")),
            (
                "top",
                n(
                    "The group drawn last, over the others, as its text (\"No\"); null for the last one. Put the group being looked for on top.",
                    "El grupo que se dibuja al final, sobre los demás, como su texto (\"No\"); null para el último. Pon encima el grupo que se busca.",
                ),
            ),
        ],
        "graph.advanced.binned-scatterplot" => vec![
            ("y", n("The numeric column for the vertical axis.", "La columna numérica del eje vertical.")),
            ("x", n("The numeric column for the horizontal axis.", "La columna numérica del eje horizontal.")),
            ("shape", n("\"rectangles\" (default) or \"hexagons\".", "\"rectangles\" (por omisión) o \"hexagons\" (hexágonos).")),
            (
                "rule",
                n(
                    "\"auto\" (default) picks round bin widths from the spread and the number of rows; \"count\" takes \"xBins\" and \"yBins\", 1 to 100 each; \"width\" takes \"xWidth\" and \"yWidth\".",
                    "\"auto\" (por omisión) elige anchos redondos según la dispersión y el número de filas; \"count\" toma \"xBins\" y \"yBins\", de 1 a 100 cada uno; \"width\" toma \"xWidth\" y \"yWidth\".",
                ),
            ),
            ("xBins", n("With \"count\", the bins along X.", "Con \"count\", las celdas a lo largo de X.")),
            ("yBins", n("With \"count\", the bins along Y.", "Con \"count\", las celdas a lo largo de Y.")),
            ("xWidth", n("With \"width\", each bin's width along X.", "Con \"width\", el ancho de cada celda en X.")),
            ("yWidth", n("With \"width\", each bin's height along Y.", "Con \"width\", el alto de cada celda en Y.")),
            (
                "xStart",
                n(
                    "With \"width\", a value of X where a bin starts; null for multiples of the width.",
                    "Con \"width\", un valor de X donde empieza una celda; null para múltiplos del ancho.",
                ),
            ),
            (
                "yStart",
                n(
                    "With \"width\", a value of Y where a bin starts; null for multiples of the height.",
                    "Con \"width\", un valor de Y donde empieza una celda; null para múltiplos del alto.",
                ),
            ),
            (
                "means",
                n(
                    "Also draw the mean of Y in each strip of X, with its standard error.",
                    "Dibuja también la media de Y en cada franja de X, con su error estándar.",
                ),
            ),
            (
                "scale",
                n(
                    "Color by the count, \"linear\" (default), or by its logarithm, \"log\", which shows the thin bins beside very full ones.",
                    "El color según el conteo, \"linear\" (por omisión), o según su logaritmo, \"log\", que deja ver las celdas con pocas filas junto a otras muy llenas.",
                ),
            ),
        ],
        "graph.advanced.wafer" => vec![
            (
                "x",
                n(
                    "The numeric column of each site's position in mm to the right of the wafer's center.",
                    "La columna numérica con la posición de cada sitio en mm a la derecha del centro de la oblea.",
                ),
            ),
            (
                "y",
                n(
                    "The numeric column of each site's position in mm above the wafer's center.",
                    "La columna numérica con la posición de cada sitio en mm por encima del centro de la oblea.",
                ),
            ),
            (
                "measure",
                n(
                    "\"value\" (default) for a measurement such as a thickness; \"code\" for pass or fail, or a bin code, of each die.",
                    "\"value\" (por omisión) para una medición como un espesor; \"code\" para pasa o falla, o un código, de cada dado.",
                ),
            ),
            ("value", n("The column of values or codes.", "La columna de valores o de códigos.")),
            (
                "pass",
                n(
                    "With \"code\", the codes that mean the die passes, separated by semicolons (\"1; 2\"); null for the first code in order.",
                    "Con \"code\", los códigos que significan que el dado pasa, separados por punto y coma (\"1; 2\"); null para el primer código en orden.",
                ),
            ),
            ("wafer", n("A column that names each row's wafer.", "Una columna que nombra la oblea de cada fila.")),
            (
                "layout",
                n(
                    "With \"wafer\", \"each\" (default) draws a map for each wafer, up to 25; \"stack\" one map with each site's mean, or its percent passing, over the wafers.",
                    "Con \"wafer\", \"each\" (por omisión) dibuja un mapa por oblea, hasta 25; \"stack\" un solo mapa con la media de cada sitio, o su porcentaje que pasa, entre las obleas.",
                ),
            ),
            (
                "diameter",
                n(
                    "The wafer's diameter in mm; null for the smallest of 100, 125, 150, 200 and 300 that holds every site. Better given.",
                    "El diámetro de la oblea en mm; null para el menor de 100, 125, 150, 200 y 300 que contiene todos los sitios. Mejor darlo.",
                ),
            ),
            (
                "notch",
                n(
                    "Where the notch is: \"bottom\" (default), \"top\", \"left\" or \"right\".",
                    "Dónde está la muesca: \"bottom\" (abajo, por omisión), \"top\" (arriba), \"left\" (izquierda) o \"right\" (derecha).",
                ),
            ),
            (
                "exclusion",
                n(
                    "The width in mm of the edge left out of the numbers; its sites are still drawn, hollow.",
                    "El ancho en mm del borde que queda fuera de los números; sus sitios se dibujan de todos modos, huecos.",
                ),
            ),
            (
                "rings",
                n(
                    "1 to 10 rings of equal width for the profile from center to edge (3 by default).",
                    "De 1 a 10 anillos de igual ancho para el perfil del centro al borde (3 por omisión).",
                ),
            ),
            (
                "scale",
                n(
                    "\"sequential\" (default), one color growing stronger with the value; \"diverging\", two colors on either side of \"target\".",
                    "\"sequential\" (por omisión), un color cada vez más intenso con el valor; \"diverging\", dos colores a cada lado de \"target\".",
                ),
            ),
            ("target", n("The value aimed at.", "El valor que se busca.")),
            (
                "smooth",
                n(
                    "Shade between the sites by the inverse-distance mean of their values; the sites are always drawn.",
                    "Sombrea entre los sitios con la media de sus valores ponderada por el inverso de la distancia; los sitios siempre se dibujan.",
                ),
            ),
        ],
        "graph.pie" => vec![
            (
                "pies",
                n(
                    "\"counts\": count the rows in each category; \"table\": values already summarized, with a column naming the categories.",
                    "\"counts\": cuenta las filas de cada categoría; \"table\": valores ya resumidos, con una columna que nombra las categorías.",
                ),
            ),
            (
                "columns",
                n(
                    "For \"counts\", category columns; for \"table\", numeric columns of values. One pie each, up to 10.",
                    "Para \"counts\", columnas de categorías; para \"table\", columnas numéricas de valores. Un pastel por columna, hasta 10.",
                ),
            ),
            (
                "categories",
                n(
                    "For \"table\", the column naming each row’s category; null for \"counts\".",
                    "Para \"table\", la columna que nombra la categoría de cada fila; null para \"counts\".",
                ),
            ),
            (
                "by",
                n("A column to draw one pie per value; null for none.", "Una columna para dibujar un pastel por valor; null para ninguna."),
            ),
            ("order", order()),
            (
                "combine",
                n(
                    "Put slices smaller than this percent into Other; null to keep them.",
                    "Junta en Otros las rebanadas menores que este porcentaje; null para conservarlas.",
                ),
            ),
            (
                "labels",
                n(
                    "What each slice’s label shows besides its name: \"percent\", \"count\" or \"both\".",
                    "Qué muestra la etiqueta de cada rebanada además del nombre: \"percent\", \"count\" o \"both\".",
                ),
            ),
        ],
        "stat.control-charts.subgroups.xbar-r"
        | "stat.control-charts.subgroups.xbar-s"
        | "stat.control-charts.subgroups.xbar"
        | "stat.control-charts.subgroups.r"
        | "stat.control-charts.subgroups.s" => subgroup_chart(),
        "stat.control-charts.individuals.i-mr" | "stat.control-charts.individuals.i" | "stat.control-charts.individuals.mr" => {
            individuals_chart()
        }
        "stat.control-charts.attributes.p" | "stat.control-charts.attributes.np" => attributes_chart(defectives(), true, proportion()),
        "stat.control-charts.attributes.laney-p" | "stat.control-charts.attributes.laney-u" => {
            let laney_p = id.ends_with("laney-p");
            vec![
                (
                    "columns",
                    if laney_p {
                        n(
                            "One column of counts of defective items in each subgroup, in time order.",
                            "Una columna con la cantidad de piezas defectuosas de cada subgrupo, en orden de tiempo.",
                        )
                    } else {
                        n(
                            "One column of counts of defects in each subgroup, in time order.",
                            "Una columna con la cantidad de defectos de cada subgrupo, en orden de tiempo.",
                        )
                    },
                ),
                ("subgroup", sample_sizes()),
                (
                    "tests",
                    n(
                        "The tests for special causes to run, by number (see “Tests for special causes”); tests 1 to 4 apply.",
                        "Las pruebas de causas especiales que se aplican, por número (ver “Pruebas de causas especiales”); se aplican las pruebas 1 a 4.",
                    ),
                ),
                (
                    "mean",
                    if laney_p {
                        n(
                            "A known proportion defective p̄, above 0 and below 1, or null (the default) for the data's total defectives over total items.",
                            "Una proporción de defectuosas p̄ conocida, mayor que 0 y menor que 1, o null (por omisión) para el total de defectuosas entre el total de piezas.",
                        )
                    } else {
                        n(
                            "A known number of defects per unit ū, above 0, or null (the default) for the data's total defects over total units.",
                            "Un número de defectos por unidad ū conocido, mayor que 0, o null (por omisión) para el total de defectos entre el total de unidades.",
                        )
                    },
                ),
                (
                    "sigma",
                    n(
                        "A known σ_z, above 0, or null (the default) for the z-scores' average moving range over 1.128.",
                        "Una σ_z conocida, mayor que 0, o null (por omisión) para el rango móvil promedio de las puntuaciones z entre 1.128.",
                    ),
                ),
            ]
        }
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => {
            let g = id.ends_with(".g");
            vec![
                (
                    "columns",
                    if g {
                        numeric_columns(
                            "one column of the opportunities between events (counts of 0 or more), in order",
                            "una columna con las oportunidades entre eventos (conteos de 0 o más), en orden",
                        )
                    } else {
                        numeric_columns(
                            "one column of the times between events, in order",
                            "una columna con los tiempos entre eventos, en orden",
                        )
                    },
                ),
                (
                    "baseline",
                    n(
                        "How many of the first points set the parameters, at least 2, or null (the default) for every point.",
                        "Cuántos de los primeros puntos fijan los parámetros, al menos 2, o null (por omisión) para todos los puntos.",
                    ),
                ),
                (
                    "distribution",
                    n(
                        "The T chart's distribution of the times: \"weibull\" (the default, fitted by maximum likelihood) or \"exponential\"; the G chart ignores it.",
                        "La distribución de los tiempos de la gráfica T: \"weibull\" (por omisión, ajustada por máxima verosimilitud) o \"exponential\"; la gráfica G no la usa.",
                    ),
                ),
                (
                    "p",
                    n(
                        "The G chart's known chance of an event at each opportunity, above 0 and below 1, or null (the default) for 1/(mean gap + 1).",
                        "La probabilidad conocida de un evento por oportunidad de la gráfica G, mayor que 0 y menor que 1, o null (por omisión) para 1/(intervalo medio + 1).",
                    ),
                ),
                (
                    "scale",
                    n(
                        "The T chart's known mean time (exponential) or Weibull scale, above 0, or null (the default) to estimate it.",
                        "El tiempo medio conocido (exponencial) o la escala de Weibull de la gráfica T, mayor que 0, o null (por omisión) para estimarlo.",
                    ),
                ),
                (
                    "shape",
                    n(
                        "The T chart's known Weibull shape, above 0, given with the scale, or null (the default).",
                        "La forma de Weibull conocida de la gráfica T, mayor que 0, dada con la escala, o null (por omisión).",
                    ),
                ),
                (
                    "k",
                    n(
                        "The limits' width K: each tail beyond them is a normal chart's beyond K standard deviations, Φ(−K); 3 by default.",
                        "El ancho de los límites K: cada cola más allá de ellos es la de una gráfica normal más allá de K desviaciones estándar, Φ(−K); 3 por omisión.",
                    ),
                ),
                (
                    "tests",
                    n(
                        "The tests to run: 1, a point beyond a limit, and 2, a run of points on one side of the center line; [1, 2] by default.",
                        "Las pruebas que se aplican: 1, un punto más allá de un límite, y 2, una racha de puntos de un lado de la línea central; [1, 2] por omisión.",
                    ),
                ),
                (
                    "run",
                    n("Test 2's run length, 2 to 100; 9 by default.", "La longitud de la racha de la prueba 2, de 2 a 100; 9 por omisión."),
                ),
            ]
        }
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => {
            let mut fields = vec![
                ("columns", numeric_columns("2 to 10 columns, one per variable", "de 2 a 10 columnas, una por variable")),
                (
                    "size",
                    n(
                        "The subgroup size: 1 for individual observations, or consecutive rows in subgroups of that size (at least one more than the variables on a generalized variance chart).",
                        "El tamaño del subgrupo: 1 para observaciones individuales, o filas seguidas en subgrupos de ese tamaño (al menos uno más que las variables en una gráfica de varianza generalizada).",
                    ),
                ),
                (
                    "baseline",
                    n(
                        "How many of the first points (or subgroups) estimate the mean and covariance, or null (the default) for every point.",
                        "Cuántos de los primeros puntos (o subgrupos) estiman la media y la covarianza, o null (por omisión) para todos los puntos.",
                    ),
                ),
                (
                    "mean",
                    n(
                        "A known mean vector, one number per variable, given with the covariance, or null (the default) to estimate it.",
                        "Un vector de medias conocido, un número por variable, dado con la covarianza, o null (por omisión) para estimarlo.",
                    ),
                ),
                (
                    "covariance",
                    n(
                        "A known covariance matrix, row by row (p × p numbers, symmetric), given with the mean, or null (the default).",
                        "Una matriz de covarianzas conocida, fila por fila (p × p números, simétrica), dada con la media, o null (por omisión).",
                    ),
                ),
            ];
            match id {
                "stat.control-charts.multivariate.t-squared" => {
                    fields.push((
                        "estimatedFrom",
                        n(
                            "When the given mean and covariance were estimated from earlier observations, how many (at least 2), for the Phase II limit; null (the default) when they are known exactly.",
                            "Cuando la media y la covarianza dadas se estimaron con observaciones anteriores, cuántas (al menos 2), para el límite de fase II; null (por omisión) cuando se conocen exactamente.",
                        ),
                    ));
                    fields.push((
                        "alpha",
                        n(
                            "The false-alarm rate above the limit, above 0 and below 0.5; 0.0027 by default.",
                            "La tasa de falsas alarmas por encima del límite, mayor que 0 y menor que 0.5; 0.0027 por omisión.",
                        ),
                    ));
                }
                "stat.control-charts.multivariate.generalized-variance" => {
                    fields.push((
                        "determinant",
                        n(
                            "A known generalized variance |Σ|, above 0, or null (the default) for the given covariance's or the subgroups' estimate.",
                            "Una varianza generalizada |Σ| conocida, mayor que 0, o null (por omisión) para la de la covarianza dada o la estimada de los subgrupos.",
                        ),
                    ));
                    fields.push((
                        "k",
                        n(
                            "The limits' width in standard deviations of |S|; 3 by default.",
                            "El ancho de los límites en desviaciones estándar de |S|; 3 por omisión.",
                        ),
                    ));
                }
                _ => {
                    fields.push((
                        "lambda",
                        n(
                            "The weight λ of the newest point, above 0 and at most 1; 0.1 by default.",
                            "El peso λ del punto más nuevo, mayor que 0 y como mucho 1; 0.1 por omisión.",
                        ),
                    ));
                    fields.push((
                        "h",
                        n(
                            "The limit h, above 0, or null (the default) to find it for the in-control average run length.",
                            "El límite h, mayor que 0, o null (por omisión) para hallarlo con la longitud promedio de racha bajo control.",
                        ),
                    ));
                    fields.push((
                        "arl",
                        n(
                            "The in-control average run length h is found for, 2 to 100000; 200 by default.",
                            "La longitud promedio de racha bajo control para la que se halla h, de 2 a 100000; 200 por omisión.",
                        ),
                    ));
                }
            }
            fields
        }
        "stat.control-charts.individuals.z-mr" => vec![
            ("columns", numeric_columns("one column of values in time order", "una columna de valores en orden de tiempo")),
            (
                "part",
                n(
                    "The column naming each row's part; a run is a stretch of consecutive rows of one part.",
                    "La columna con la parte de cada fila; una corrida es un tramo de filas seguidas de una parte.",
                ),
            ),
            (
                "means",
                n(
                    "A column holding each row's part's known mean (the first value given for a part counts), or null (the default) to take each part's mean of the data.",
                    "Una columna con la media conocida de la parte de cada fila (cuenta el primer valor dado de una parte), o null (por omisión) para tomar la media de cada parte en los datos.",
                ),
            ),
            (
                "sigmas",
                n(
                    "A column holding each row's part's known standard deviation, or null (the default) to estimate it.",
                    "Una columna con la desviación estándar conocida de la parte de cada fila, o null (por omisión) para estimarla.",
                ),
            ),
            (
                "sigmaBy",
                n(
                    "How σ is estimated from the moving ranges within runs: \"constant\" (one σ for every part, the default), \"relative\" (one σ of ln(x), so σ grows with the size; values above 0, no known values), \"parts\" (each part its own) or \"runs\" (each run its own).",
                    "Cómo se estima σ con los rangos móviles dentro de las corridas: \"constant\" (una σ para todas las partes, por omisión), \"relative\" (una σ de ln(x), así que σ crece con el tamaño; valores mayores que 0, sin valores conocidos), \"parts\" (cada parte la suya) o \"runs\" (cada corrida la suya).",
                ),
            ),
            (
                "tests",
                n(
                    "The tests for special causes to run on the Z chart, by number (see “Tests for special causes”); the moving range chart takes test 1.",
                    "Las pruebas de causas especiales que se aplican a la gráfica Z, por número (ver “Pruebas de causas especiales”); la de rangos móviles toma la prueba 1.",
                ),
            ),
        ],
        "stat.control-charts.subgroups.i-mr-r-s" => vec![
            (
                "columns",
                numeric_columns(
                    "one column of values in time order; with \"rows\", the columns that together hold one subgroup per row",
                    "una columna de valores en orden de tiempo; con \"rows\", las columnas que juntas tienen un subgrupo por fila",
                ),
            ),
            ("layout", subgroup_layout()),
            ("subgroup", subgroup_size()),
            (
                "sigmaMethod",
                n(
                    "How σ within subgroups is estimated for the R or S chart: \"rbar\" (the default), \"sbar\" or \"pooled\".",
                    "Cómo se estima σ dentro de subgrupos para la gráfica R o S: \"rbar\" (por omisión), \"sbar\" o \"pooled\".",
                ),
            ),
            (
                "within",
                n(
                    "The chart within subgroups: \"r\" for ranges (the default) or \"s\" for standard deviations.",
                    "La gráfica dentro de subgrupos: \"r\" para rangos (por omisión) o \"s\" para desviaciones estándar.",
                ),
            ),
            (
                "tests",
                n(
                    "The tests for special causes to run, by number (see “Tests for special causes”): all on the I chart of the means, 1 to 4 on the R or S chart, 1 on the moving range chart.",
                    "Las pruebas de causas especiales que se aplican, por número (ver “Pruebas de causas especiales”): todas en la gráfica I de las medias, 1 a 4 en la R o S, 1 en la de rangos móviles.",
                ),
            ),
        ],
        "stat.control-charts.subgroups.zone" => vec![
            (
                "columns",
                numeric_columns(
                    "one column of values in time order; with \"rows\", the columns that together hold one subgroup per row",
                    "una columna de valores en orden de tiempo; con \"rows\", las columnas que juntas tienen un subgrupo por fila",
                ),
            ),
            ("layout", subgroup_layout()),
            (
                "subgroup",
                n(
                    "With \"column\": the subgroup size ({\"kind\": \"number\", \"value\": n}, 1 for individual values) or a column of subgroup IDs ({\"kind\": \"column\", \"column\": i}).",
                    "Con \"column\": el tamaño del subgrupo ({\"kind\": \"number\", \"value\": n}, 1 para valores individuales) o una columna de identificadores de subgrupo ({\"kind\": \"column\", \"column\": i}).",
                ),
            ),
            (
                "sigmaMethod",
                n(
                    "How σ is estimated within subgroups: \"pooled\" (the default), \"sbar\" or \"rbar\"; individual values always take the average moving range.",
                    "Cómo se estima σ dentro de subgrupos: \"pooled\" (por omisión), \"sbar\" o \"rbar\"; los valores individuales siempre usan el rango móvil promedio.",
                ),
            ),
            (
                "mean",
                n(
                    "The center line μ if known, or null (the default) for the mean of every value.",
                    "La línea central μ si se conoce, o null (por omisión) para la media de todos los valores.",
                ),
            ),
            (
                "sigma",
                n(
                    "The process's standard deviation σ if known, above 0, or null (the default) to estimate it.",
                    "La desviación estándar σ del proceso si se conoce, mayor que 0, o null (por omisión) para estimarla.",
                ),
            ),
            (
                "weights",
                n(
                    "The scores of zones 1 to 4, four numbers that do not fall, the last above 0 ([0, 2, 4, 8] by default); a cumulative score of the fourth or more signals.",
                    "Los puntajes de las zonas 1 a 4, cuatro números que no bajan, el último mayor que 0 ([0, 2, 4, 8] por omisión); un puntaje acumulado igual al cuarto o mayor señala.",
                ),
            ),
            (
                "reset",
                n(
                    "Whether the score starts afresh after a signal (true, the default).",
                    "Si el puntaje vuelve a empezar después de una señal (true, por omisión).",
                ),
            ),
        ],
        "stat.control-charts.time-weighted.moving-average" => time_weighted_chart([
            (
                "span",
                n(
                    "How many subgroup means each point averages, a whole number from 2 to 100 (3 by default).",
                    "Cuántas medias de subgrupo promedia cada punto, un entero de 2 a 100 (3 por omisión).",
                ),
            ),
            (
                "width",
                n(
                    "How many standard deviations of a point the limits sit from the target, above 0 (3 by default).",
                    "A cuántas desviaciones estándar de un punto quedan los límites del objetivo, mayor que 0 (3 por omisión).",
                ),
            ),
        ]),
        "stat.control-charts.time-weighted.ewma" => time_weighted_chart([
            (
                "lambda",
                n(
                    "The weight λ of the newest subgroup mean, above 0 and at most 1 (0.2 by default); 1 charts the means themselves.",
                    "El peso λ de la media de subgrupo más reciente, mayor que 0 y a lo sumo 1 (0.2 por omisión); 1 grafica las medias mismas.",
                ),
            ),
            (
                "width",
                n(
                    "How many standard deviations of a point the limits sit from the target, above 0 (3 by default).",
                    "A cuántas desviaciones estándar de un punto quedan los límites del objetivo, mayor que 0 (3 por omisión).",
                ),
            ),
        ]),
        "stat.control-charts.time-weighted.cusum" => time_weighted_chart([
            (
                "k",
                n(
                    "The reference value k, the allowance in standard deviations of a subgroup mean, from 0 to 10 (0.5 by default, half the shift to detect).",
                    "El valor de referencia k, la holgura en desviaciones estándar de una media de subgrupo, de 0 a 10 (0.5 por omisión, la mitad del cambio a detectar).",
                ),
            ),
            (
                "h",
                n(
                    "The decision interval h, in standard deviations of a subgroup mean, above 0 (4 by default; 5 for fewer false alarms).",
                    "El intervalo de decisión h, en desviaciones estándar de una media de subgrupo, mayor que 0 (4 por omisión; 5 para menos falsas alarmas).",
                ),
            ),
        ]),
        "stat.control-charts.attributes.c" => {
            attributes_chart(defects(), false, n("the average count of defects per subgroup", "el promedio de defectos por subgrupo"))
        }
        "stat.control-charts.attributes.u" => {
            attributes_chart(defects(), true, n("the average count of defects per unit", "el promedio de defectos por unidad"))
        }
        "stat.quality.run-chart" => with(
            subgrouped_values(),
            vec![
                ("columns", numeric_columns("one chart each, in time order", "una gráfica por columna, en orden de tiempo")),
                (
                    "plot",
                    n(
                        "Plot each subgroup’s \"mean\" or \"median\".",
                        "Grafica la media (\"mean\") o la mediana (\"median\") de cada subgrupo.",
                    ),
                ),
            ],
        ),
        "stat.quality.pareto" => vec![
            (
                "defects",
                n("The column naming the defect (or cause) of each row.", "La columna que nombra el defecto (o la causa) de cada fila."),
            ),
            (
                "frequencies",
                n(
                    "A column of counts or weights (such as cost) for each row; null to count rows.",
                    "Una columna de conteos o pesos (como el costo) de cada fila; null para contar filas.",
                ),
            ),
            (
                "by",
                n(
                    "A column to draw one chart per value; null for none.",
                    "Una columna para dibujar una gráfica por valor; null para ninguna.",
                ),
            ),
            (
                "combine",
                n(
                    "Put the defects beyond this cumulative percent into Other; null to keep them all.",
                    "Junta en Otros los defectos después de este porcentaje acumulado; null para conservarlos todos.",
                ),
            ),
        ],
        "stat.quality.cause-effect" => vec![
            (
                "effect",
                n(
                    "The effect (the problem), written at the head of the diagram.",
                    "El efecto (el problema), escrito en la cabeza del diagrama.",
                ),
            ),
            (
                "branches",
                n(
                    "Up to 20 branches, each { \"label\": its name, \"column\": a column whose values are the causes on it, or null }.",
                    "Hasta 20 ramas, cada una { \"label\": su nombre, \"column\": una columna cuyos valores son sus causas, o null }.",
                ),
            ),
            ("dropEmpty", n("Leave out branches that have no causes.", "Omite las ramas sin causas.")),
        ],
        "stat.quality.chunky-data" => with(
            subgrouped_values(),
            vec![
                ("columns", numeric_columns("one check each", "una revisión por columna")),
                (
                    "increment",
                    n(
                        "The measurement increment, such as 0.01; null to find it from the data.",
                        "El incremento de medición, como 0.01; null para encontrarlo en los datos.",
                    ),
                ),
            ],
        ),
        "stat.quality.gage.crossed" => vec![
            (
                "part",
                n(
                    "The column naming the part each reading is of; 2 to 500 parts, each measured by every operator the same number of times.",
                    "La columna que nombra la pieza de cada lectura; de 2 a 500 piezas, cada una medida por cada operador el mismo número de veces.",
                ),
            ),
            (
                "operator",
                n(
                    "The column naming who measured; null when one person took every reading (then only the ANOVA method).",
                    "La columna que nombra quién midió; null cuando una sola persona tomó todas las lecturas (entonces solo el método ANOVA).",
                ),
            ),
            ("column", n("The numeric column of readings.", "La columna numérica de lecturas.")),
            (
                "method",
                n(
                    "\"anova\" (the two-way ANOVA with the part × operator interaction) or \"xbarR\" (from the ranges of the repeated readings).",
                    "\"anova\" (el ANOVA de dos factores con la interacción pieza × operador) o \"xbarR\" (de los rangos de las lecturas repetidas).",
                ),
            ),
            (
                "alpha",
                n(
                    "The significance level for removing the interaction, such as 0.05 (ANOVA only).",
                    "El nivel de significancia para quitar la interacción, como 0.05 (solo ANOVA).",
                ),
            ),
            (
                "multiplier",
                n(
                    "How many standard deviations the study variation spans: 6 (99.73%) or 5.15 (99%).",
                    "Cuántas desviaciones estándar abarca la variación del estudio: 6 (99.73%) o 5.15 (99%).",
                ),
            ),
            (
                "lower",
                n(
                    "The lower specification limit, or null; with one limit the tolerance is twice its distance from the mean.",
                    "El límite inferior de especificación, o null; con un solo límite la tolerancia es el doble de su distancia a la media.",
                ),
            ),
            ("upper", n("The upper specification limit, or null.", "El límite superior de especificación, o null.")),
            (
                "tolerance",
                n(
                    "The tolerance's width (upper minus lower), in place of the limits; null for none.",
                    "El ancho de la tolerancia (superior menos inferior), en lugar de los límites; null para ninguno.",
                ),
            ),
            (
                "historical",
                n(
                    "The process's standard deviation from past data, for %Process; null for none.",
                    "La desviación estándar del proceso según datos pasados, para %Proceso; null para ninguna.",
                ),
            ),
        ],
        "stat.regression.fitted-line" => vec![
            (
                "response",
                n("The numeric column to predict (on the vertical axis).", "La columna numérica que se predice (en el eje vertical)."),
            ),
            (
                "predictor",
                n(
                    "The numeric column it is predicted from (on the horizontal axis).",
                    "La columna numérica a partir de la cual se predice (en el eje horizontal).",
                ),
            ),
            (
                "model",
                n(
                    "\"linear\" for a straight line, \"quadratic\" for a curve with one bend, \"cubic\" for one that can bend twice.",
                    "\"linear\" para una línea recta, \"quadratic\" para una curva con una vuelta, \"cubic\" para una que puede dar dos.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the bands and of the predictions' intervals, in percent.",
                    "El nivel de confianza de las bandas y de los intervalos de las predicciones, en porcentaje.",
                ),
            ),
            (
                "predict",
                n(
                    "Values of the predictor to predict the response at, with their intervals; [] for none.",
                    "Valores del predictor en los que se predice la respuesta, con sus intervalos; [] para ninguno.",
                ),
            ),
            ("showCi", n("Draw the confidence band of the fitted line.", "Dibuja la banda de confianza de la línea ajustada.")),
            (
                "showPi",
                n("Draw the prediction band for single new observations.", "Dibuja la banda de predicción para observaciones nuevas."),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
        ],
        "stat.anova.glm" => vec![
            ("response", n("The numeric column whose levels are compared.", "La columna numérica cuyos niveles se comparan.")),
            (
                "factors",
                n(
                    "The columns whose values are groups (text or numbers), each coded (1, 0, −1) with its last level −1; at least one.",
                    "Las columnas cuyos valores son grupos (texto o números), cada una codificada (1, 0, −1) con su último nivel −1; al menos una.",
                ),
            ),
            (
                "covariates",
                n(
                    "Numeric columns whose effect is taken out before the factors are compared; [] for none.",
                    "Columnas numéricas cuyo efecto se quita antes de comparar los factores; [] para ninguna.",
                ),
            ),
            (
                "model",
                n(
                    "\"main\" for each factor and covariate alone, \"twoWay\" adds every pair of factors, \"full\" every interaction of up to four factors.",
                    "\"main\" para cada factor y covariable por sí solo, \"twoWay\" agrega cada par de factores, \"full\" todas las interacciones de hasta cuatro factores.",
                ),
            ),
            (
                "means",
                n(
                    "Give the fitted means of each term of factors alone, the other factors' levels weighed alike and each covariate at its mean.",
                    "Da las medias ajustadas de cada término de solo factores, con los niveles de los demás factores pesados igual y cada covariable en su media.",
                ),
            ),
            (
                "comparisons",
                n(
                    "Compare every pair of each factor's fitted means by Tukey's method, with simultaneous intervals and grouping letters.",
                    "Compara cada par de medias ajustadas de cada factor por el método de Tukey, con intervalos simultáneos y letras de agrupación.",
                ),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
            (
                "predict",
                n(
                    "Predict the response at the rows that have every factor and covariate but no response: the fit with its confidence and prediction intervals.",
                    "Predice la respuesta en las filas que tienen todos los factores y covariables pero no la respuesta: el ajuste con sus intervalos de confianza y de predicción.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the means, the comparisons and the predictions, in percent (95 by default).",
                    "El nivel de confianza de las medias, las comparaciones y las predicciones, en porcentaje (95 por omisión).",
                ),
            ),
        ],
        "stat.doe.factorial.analyze" => vec![
            ("response", n("The numeric column measured at each run.", "La columna numérica medida en cada corrida.")),
            (
                "factors",
                n(
                    "1 to 15 columns, each with two levels (numbers or text; numbers may add center points at their midpoint), the low level the first in order.",
                    "1 a 15 columnas, cada una con dos niveles (números o texto; los números pueden agregar puntos centrales en su punto medio), el nivel bajo el primero en orden.",
                ),
            ),
            (
                "levels",
                n(
                    "Each factor's planned low and high levels, [low, high], or null to take them from the data; null (the default) for all of them. Give them when runs missed their settings: each run is then coded as it was set, (x − m)/h, m the levels' midpoint and h half their distance.",
                    "Los niveles bajo y alto planeados de cada factor, [bajo, alto], o null para tomarlos de los datos; null (por omisión) para todos. Dalos cuando hubo corridas que no quedaron en sus ajustes: cada corrida se codifica entonces como se puso, (x − m)/h, m el punto medio de los niveles y h la mitad de su distancia.",
                ),
            ),
            ("blocks", n("The column of blocks, or null for none.", "La columna de bloques, o null para ninguna.")),
            (
                "order",
                n(
                    "The highest order of the terms: 1 for the main effects, 2 adds the two-factor interactions (the default), up to the number of factors.",
                    "El orden más alto de los términos: 1 para los efectos principales, 2 agrega las interacciones de dos factores (por omisión), hasta el número de factores.",
                ),
            ),
            (
                "curvature",
                n(
                    "Test the center points against the corner runs' mean (a term of its own in the model).",
                    "Prueba los puntos centrales contra la media de las corridas de las esquinas (un término propio en el modelo).",
                ),
            ),
            (
                "alpha",
                n(
                    "The significance level of the tests and of Lenth's margin, above 0.",
                    "El nivel de significancia de las pruebas y del margen de Lenth, mayor que 0.",
                ),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
        ],
        "stat.doe.factorial.binary" => vec![
            (
                "response",
                n(
                    "Each run's outcome, one a row with two values (text or numbers), or each run's count of events when \"trials\" is given.",
                    "El resultado de cada corrida, uno por fila con dos valores (texto o números), o el conteo de eventos de cada corrida cuando se da \"trials\".",
                ),
            ),
            (
                "trials",
                n(
                    "A column of each run's trials (whole numbers of at least 1, at least the events), or null for one outcome a row.",
                    "Una columna con los ensayos de cada corrida (enteros de al menos 1, al menos los eventos), o null para un resultado por fila.",
                ),
            ),
            (
                "event",
                n(
                    "The response's value that counts as the event, one a row, or null for the second value in sorted order.",
                    "El valor de la respuesta que cuenta como evento, uno por fila, o null para el segundo valor en orden.",
                ),
            ),
            (
                "factors",
                n(
                    "1 to 15 columns, each with two levels (numbers or text; numbers may add center points at their midpoint), the low level the first in order.",
                    "1 a 15 columnas, cada una con dos niveles (números o texto; los números pueden agregar puntos centrales en su punto medio), el nivel bajo el primero en orden.",
                ),
            ),
            (
                "levels",
                n(
                    "Each factor's planned low and high levels, [low, high], or null to take them from the data; null (the default) for all of them. Give them when runs missed their settings: each run is then coded as it was set, (x − m)/h, m the levels' midpoint and h half their distance.",
                    "Los niveles bajo y alto planeados de cada factor, [bajo, alto], o null para tomarlos de los datos; null (por omisión) para todos. Dalos cuando hubo corridas que no quedaron en sus ajustes: cada corrida se codifica entonces como se puso, (x − m)/h, m el punto medio de los niveles y h la mitad de su distancia.",
                ),
            ),
            ("blocks", n("The column of blocks, or null for none.", "La columna de bloques, o null para ninguna.")),
            (
                "order",
                n(
                    "The highest order of the terms: 1 for the main effects, 2 adds the two-factor interactions (the default), up to the number of factors.",
                    "El orden más alto de los términos: 1 para los efectos principales, 2 agrega las interacciones de dos factores (por omisión), hasta el número de factores.",
                ),
            ),
            (
                "curvature",
                n(
                    "Test the center points against the corner runs' mean (a term of its own in the model).",
                    "Prueba los puntos centrales contra la media de las corridas de las esquinas (un término propio en el modelo).",
                ),
            ),
            (
                "link",
                n(
                    "How the chance of the event is tied to the terms: \"logit\" (the default, with odds ratios), \"normit\" or \"gompit\".",
                    "Cómo se liga la probabilidad del evento a los términos: \"logit\" (por omisión, con razones de probabilidades), \"normit\" o \"gompit\".",
                ),
            ),
            ("alpha", n("The significance level of the tests, above 0.", "El nivel de significancia de las pruebas, mayor que 0.")),
            (
                "residuals",
                n(
                    "Draw the four plots of the deviance residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos de desviación (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
        ],
        "stat.doe.response-surface.analyze" => vec![
            ("response", n("The numeric column measured at each run.", "La columna numérica medida en cada corrida.")),
            (
                "factors",
                n(
                    "2 to 10 numeric columns of settings; a factor with five values set evenly about its middle (a central composite design's) is coded −1 and +1 at its second and fourth values, any other at its lowest and highest.",
                    "2 a 10 columnas numéricas de valores; un factor con cinco valores repartidos por igual alrededor del central (los de un diseño central compuesto) se codifica −1 y +1 en su segundo y cuarto valores, cualquier otro en el menor y el mayor.",
                ),
            ),
            (
                "levels",
                n(
                    "Each factor's levels to code −1 and +1, [low, high], or null to take them from the data; null (the default) for all of them. Give them when runs missed their settings, so the coding stays the design's.",
                    "Los niveles de cada factor que se codifican −1 y +1, [bajo, alto], o null para tomarlos de los datos; null (por omisión) para todos. Dalos cuando hubo corridas que no quedaron en sus ajustes, para que la codificación siga siendo la del diseño.",
                ),
            ),
            ("blocks", n("The column of blocks, or null for none.", "La columna de bloques, o null para ninguna.")),
            (
                "model",
                n(
                    "The terms: \"full\" (the default) for the linear terms, the squares and the two-factor interactions; \"linear\"; \"squares\" for the linear terms and the squares; \"interactions\" for the linear terms and the interactions.",
                    "Los términos: \"full\" (por omisión) para los términos lineales, los cuadrados y las interacciones de dos factores; \"linear\"; \"squares\" para los lineales y los cuadrados; \"interactions\" para los lineales y las interacciones.",
                ),
            ),
            ("alpha", n("The significance level of the tests, above 0.", "El nivel de significancia de las pruebas, mayor que 0.")),
            (
                "residuals",
                n(
                    "Draw the four plots of the residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
        ],
        "stat.doe.taguchi.analyze" => vec![
            (
                "responses",
                n(
                    "1 to 50 numeric columns, one for each noise condition, each run's results across them; the nominal-is-best ratios need at least 2.",
                    "1 a 50 columnas numéricas, una por cada condición de ruido, con los resultados de cada corrida en ellas; las razones nominal es mejor necesitan al menos 2.",
                ),
            ),
            (
                "factors",
                n(
                    "1 to 50 columns of the control factors' levels (numbers or text), 2 to 50 levels each.",
                    "1 a 50 columnas con los niveles de los factores de control (números o texto), de 2 a 50 niveles cada una.",
                ),
            ),
            (
                "signal",
                n(
                    "The signal-to-noise ratio: \"larger\" (the default) for larger is better, \"smaller\" for smaller is better, \"nominal\" for nominal is best as 10·log₁₀(ȳ²/s²), \"nominalSd\" for nominal is best as −10·log₁₀(s²).",
                    "La razón señal/ruido: \"larger\" (por omisión) para más grande es mejor, \"smaller\" para más pequeño es mejor, \"nominal\" para nominal es mejor como 10·log₁₀(ȳ²/s²), \"nominalSd\" para nominal es mejor como −10·log₁₀(s²).",
                ),
            ),
            (
                "alpha",
                n(
                    "The significance level of the linear models' tests, above 0.",
                    "El nivel de significancia de las pruebas de los modelos lineales, mayor que 0.",
                ),
            ),
        ],
        "stat.doe.mixture.analyze" => vec![
            ("response", n("The numeric column measured at each run.", "La columna numérica medida en cada corrida.")),
            (
                "components",
                n(
                    "2 to 10 numeric columns of each component's amount; each run's amounts are divided by the run's total, and every run must add up to about the same total.",
                    "2 a 10 columnas numéricas con la cantidad de cada componente; las cantidades de cada corrida se dividen entre su total, y todas las corridas deben sumar casi el mismo total.",
                ),
            ),
            ("blocks", n("The column of blocks, or null for none.", "La columna de bloques, o null para ninguna.")),
            (
                "model",
                n(
                    "Scheffé's model: \"quadratic\" (the default) for the linear terms and each pair's blending; \"linear\"; \"specialCubic\", the quadratic and each three's blending (3 components or more); \"fullCubic\", the special cubic and each pair's lopsided blending.",
                    "El modelo de Scheffé: \"quadratic\" (por omisión) para los términos lineales y la mezcla de cada par; \"linear\"; \"specialCubic\", el cuadrático y la mezcla de cada trío (3 componentes o más); \"fullCubic\", el cúbico especial y la mezcla dispareja de cada par.",
                ),
            ),
            (
                "pseudo",
                n(
                    "Fit on pseudo-components, each component less the least of it in the runs, rescaled to add up to 1 (for a design with lower limits).",
                    "Ajusta sobre pseudocomponentes, cada componente menos lo mínimo de él en las corridas, reescalados para sumar 1 (para un diseño con límites inferiores).",
                ),
            ),
            ("alpha", n("The significance level of the tests, above 0.", "El nivel de significancia de las pruebas, mayor que 0.")),
            (
                "trace",
                n(
                    "Draw Cox's response trace from the average blend run.",
                    "Dibuja la traza de respuesta de Cox desde la mezcla promedio corrida.",
                ),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
        ],
        "stat.regression.fit" => vec![
            ("response", n("The numeric column to predict.", "La columna numérica que se predice.")),
            (
                "continuous",
                n(
                    "The numeric columns it is predicted from, taken as measured; [] for none.",
                    "Las columnas numéricas a partir de las cuales se predice, tomadas como se midieron; [] para ninguna.",
                ),
            ),
            (
                "categorical",
                n(
                    "Columns whose values are groups (text or numbers), each coded against its first level; [] for none. At least one predictor is needed.",
                    "Columnas cuyos valores son grupos (texto o números), cada una codificada contra su primer nivel; [] para ninguna. Se necesita al menos un predictor.",
                ),
            ),
            (
                "model",
                n(
                    "\"linear\" for the predictors' main effects, \"interactions\" adds every product of two predictors, \"quadratic\" adds those and the squares of the continuous ones.",
                    "\"linear\" para los efectos principales de los predictores, \"interactions\" agrega cada producto de dos predictores, \"quadratic\" agrega esos y los cuadrados de los continuos.",
                ),
            ),
            (
                "weights",
                n(
                    "A column of weights of at least 0 for weighted least squares, or null.",
                    "Una columna de pesos de al menos 0 para mínimos cuadrados ponderados, o null.",
                ),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
            (
                "selection",
                n(
                    "\"none\" fits every term; \"stepwise\", \"forward\" and \"backward\" choose the terms by their p-values; \"forwardAicc\" and \"forwardBic\" add terms one at a time and keep the step with the lowest AICc or BIC.",
                    "\"none\" ajusta todos los términos; \"stepwise\", \"forward\" y \"backward\" eligen los términos por sus valores p; \"forwardAicc\" y \"forwardBic\" agregan términos de uno en uno y se quedan con el paso de menor AICc o BIC.",
                ),
            ),
            (
                "alphaEnter",
                n(
                    "The p-value at or below which a term enters (stepwise and forward), or null for the default: 0.15 stepwise, 0.25 forward.",
                    "El valor p en o por debajo del cual entra un término (por pasos y hacia adelante), o null para el predeterminado: 0.15 por pasos, 0.25 hacia adelante.",
                ),
            ),
            (
                "alphaRemove",
                n(
                    "The p-value above which a term leaves (stepwise and backward), or null for the default: 0.15 stepwise, 0.1 backward. Stepwise needs it at least \"alphaEnter\".",
                    "El valor p por encima del cual sale un término (por pasos y hacia atrás), o null para el predeterminado: 0.15 por pasos, 0.1 hacia atrás. Por pasos necesita que sea al menos \"alphaEnter\".",
                ),
            ),
            (
                "hierarchical",
                n(
                    "Keep the model hierarchical: a square or product enters only after its predictors, and a predictor leaves only after its squares and products.",
                    "Mantiene el modelo jerárquico: un cuadrado o producto entra solo después de sus predictores, y un predictor sale solo después de sus cuadrados y productos.",
                ),
            ),
            (
                "predict",
                n(
                    "Predict the response at the rows that have every predictor but no response (a blank, or past the end of the response column): the fit with its confidence and prediction intervals, marked when the row lies beyond the data.",
                    "Predice la respuesta en las filas que tienen todos los predictores pero no la respuesta (en blanco, o después del final de la columna de respuesta): el ajuste con sus intervalos de confianza y de predicción, marcado cuando la fila queda fuera de los datos.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the predictions' intervals, in percent (95 by default).",
                    "El nivel de confianza de los intervalos de las predicciones, en porcentaje (95 por defecto).",
                ),
            ),
        ],
        "stat.regression.binary-logistic" => vec![
            (
                "response",
                n(
                    "The outcome: one a row with two values (text or numbers), or each row's count of events when \"trials\" is given.",
                    "El resultado: uno por fila con dos valores (texto o números), o el conteo de eventos de cada fila cuando se da \"trials\".",
                ),
            ),
            (
                "trials",
                n(
                    "A column of each row's trials (whole numbers of at least 1, at least the events), or null for one outcome a row.",
                    "Una columna con los ensayos de cada fila (enteros de al menos 1, al menos los eventos), o null para un resultado por fila.",
                ),
            ),
            (
                "event",
                n(
                    "The response's value that counts as the event, one a row, or null for the second value in sorted order.",
                    "El valor de la respuesta que cuenta como evento, uno por fila, o null para el segundo valor en orden.",
                ),
            ),
            (
                "continuous",
                n(
                    "The numeric predictors, taken as measured; [] for none.",
                    "Los predictores numéricos, tomados como se midieron; [] para ninguno.",
                ),
            ),
            (
                "categorical",
                n(
                    "Columns whose values are groups (text or numbers), each coded against its first level; [] for none. At least one predictor is needed.",
                    "Columnas cuyos valores son grupos (texto o números), cada una codificada contra su primer nivel; [] para ninguna. Se necesita al menos un predictor.",
                ),
            ),
            (
                "model",
                n(
                    "\"linear\" for the predictors' main effects, \"interactions\" adds every product of two predictors, \"quadratic\" adds those and the squares of the continuous ones.",
                    "\"linear\" para los efectos principales de los predictores, \"interactions\" agrega cada producto de dos predictores, \"quadratic\" agrega esos y los cuadrados de los continuos.",
                ),
            ),
            (
                "link",
                n(
                    "\"logit\" (odds ratios), \"normit\" (the normal distribution) or \"gompit\" (1 − exp(−exp(Y′))).",
                    "\"logit\" (razones de probabilidades), \"normit\" (la distribución normal) o \"gompit\" (1 − exp(−exp(Y′))).",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the odds or rate ratios' and the predictions' intervals, in percent (95 by default).",
                    "El nivel de confianza de los intervalos de las razones de probabilidades o de tasas y de las predicciones, en porcentaje (95 por defecto).",
                ),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the deviance residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos de devianza (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
            (
                "predict",
                n(
                    "Work out the chance of the event at the rows that have every predictor but no response (a blank, or past the end of the response column), with its interval, marked when the row lies beyond the data.",
                    "Calcula la probabilidad del evento en las filas que tienen todos los predictores pero no la respuesta (en blanco, o después del final de la columna de respuesta), con su intervalo, marcada cuando la fila queda fuera de los datos.",
                ),
            ),
        ],
        "stat.regression.optimizer" => vec![
            (
                "responses",
                n(
                    "1 to 25 responses, each { \"response\": a numeric column, \"goal\": \"maximize\", \"minimize\" or \"target\", \"lower\": the value at or below which it is no good (null to minimize), \"target\": the value that meets the goal in full, \"upper\": the value at or above which it is no good (null to maximize), \"weight\": the shape of its desirability between them, 0.1 to 10 (1 a straight line), \"importance\": how much it counts in the composite, 0.1 to 10 }.",
                    "De 1 a 25 respuestas, cada una { \"response\": una columna numérica, \"goal\": \"maximize\", \"minimize\" o \"target\", \"lower\": el valor en o por debajo del cual no sirve (null para minimizar), \"target\": el valor que cumple la meta del todo, \"upper\": el valor en o por encima del cual no sirve (null para maximizar), \"weight\": la forma de su deseabilidad entre ellos, de 0.1 a 10 (1 una recta), \"importance\": cuánto cuenta en la compuesta, de 0.1 a 10 }.",
                ),
            ),
            (
                "continuous",
                n(
                    "Up to 10 numeric predictors, searched over their range in the data; [] for none.",
                    "Hasta 10 predictores numéricos, buscados en su rango en los datos; [] para ninguno.",
                ),
            ),
            (
                "categorical",
                n(
                    "Columns whose values are groups (text or numbers), every level tried; [] for none. At least one predictor is needed.",
                    "Columnas cuyos valores son grupos (texto o números), probando cada nivel; [] para ninguna. Se necesita al menos un predictor.",
                ),
            ),
            (
                "model",
                n(
                    "Every response's model: \"linear\" for the predictors' main effects, \"interactions\" adds every product of two predictors, \"quadratic\" (the default) adds those and the squares of the continuous ones.",
                    "El modelo de cada respuesta: \"linear\" para los efectos principales de los predictores, \"interactions\" agrega cada producto de dos predictores, \"quadratic\" (por defecto) agrega esos y los cuadrados de los continuos.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the intervals of each response at the solution, in percent (95 by default).",
                    "El nivel de confianza de los intervalos de cada respuesta en la solución, en porcentaje (95 por defecto).",
                ),
            ),
        ],
        "stat.regression.poisson" => vec![
            ("response", n("The counts: whole numbers of at least 0.", "Los conteos: enteros de al menos 0.")),
            (
                "exposure",
                n(
                    "A column of the positive area, length, time or units each count was taken over, or null for 1.",
                    "Una columna con el área, la longitud, el tiempo o las unidades positivas sobre las que se tomó cada conteo, o null para 1.",
                ),
            ),
            (
                "continuous",
                n(
                    "The numeric predictors, taken as measured; [] for none.",
                    "Los predictores numéricos, tomados como se midieron; [] para ninguno.",
                ),
            ),
            (
                "categorical",
                n(
                    "Columns whose values are groups (text or numbers), each coded against its first level; [] for none. At least one predictor is needed.",
                    "Columnas cuyos valores son grupos (texto o números), cada una codificada contra su primer nivel; [] para ninguna. Se necesita al menos un predictor.",
                ),
            ),
            (
                "model",
                n(
                    "\"linear\" for the predictors' main effects, \"interactions\" adds every product of two predictors, \"quadratic\" adds those and the squares of the continuous ones.",
                    "\"linear\" para los efectos principales de los predictores, \"interactions\" agrega cada producto de dos predictores, \"quadratic\" agrega esos y los cuadrados de los continuos.",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the odds or rate ratios' and the predictions' intervals, in percent (95 by default).",
                    "El nivel de confianza de los intervalos de las razones de probabilidades o de tasas y de las predicciones, en porcentaje (95 por defecto).",
                ),
            ),
            (
                "residuals",
                n(
                    "Draw the four plots of the deviance residuals (normal probability, against the fits, histogram, in order).",
                    "Dibuja las cuatro gráficas de los residuos de devianza (probabilidad normal, contra los ajustes, histograma, en orden).",
                ),
            ),
            (
                "predict",
                n(
                    "Work out the expected count at the rows that have every predictor (and their exposure, when the counts have one) but no count, with its interval, marked when the row lies beyond the data.",
                    "Calcula el conteo esperado en las filas que tienen todos los predictores (y su exposición, cuando los conteos la tienen) pero no el conteo, con su intervalo, marcado cuando la fila queda fuera de los datos.",
                ),
            ),
        ],
        "stat.regression.best-subsets" => vec![
            ("response", n("The numeric column to predict.", "La columna numérica que se predice.")),
            (
                "free",
                n(
                    "The numeric columns whose every combination is fitted, 1 to 15.",
                    "Las columnas numéricas de las que se ajusta cada combinación, de 1 a 15.",
                ),
            ),
            (
                "always",
                n("Numeric columns in every model; [] for none.", "Columnas numéricas que están en todos los modelos; [] para ninguna."),
            ),
            (
                "best",
                n(
                    "How many of the best models of each size to list, 1 to 10.",
                    "Cuántos de los mejores modelos de cada tamaño se listan, de 1 a 10.",
                ),
            ),
        ],
        "stat.quality.gage.emp" => vec![
            (
                "part",
                n(
                    "The column naming the part each reading is of; 2 or more parts, each measured by every operator the same number of times.",
                    "La columna que nombra la pieza de cada lectura; 2 o más piezas, cada una medida por cada operador el mismo número de veces.",
                ),
            ),
            (
                "operator",
                n("The column naming who measured; 2 or more operators.", "La columna que nombra quién midió; 2 o más operadores."),
            ),
            (
                "column",
                n(
                    "The numeric column of readings, each part read 2 or more times by each operator.",
                    "La columna numérica de lecturas, cada pieza leída 2 o más veces por cada operador.",
                ),
            ),
            (
                "method",
                n(
                    "\"anova\" (the variance components of the two-way ANOVA) or \"xbarR\" (from the ranges of the repeated readings).",
                    "\"anova\" (los componentes de varianza del ANOVA de dos factores) o \"xbarR\" (de los rangos de las lecturas repetidas).",
                ),
            ),
            (
                "alpha",
                n(
                    "The significance level for removing the part × operator interaction, such as 0.05 (ANOVA only).",
                    "El nivel de significancia para quitar la interacción pieza × operador, como 0.05 (solo ANOVA).",
                ),
            ),
            (
                "decision",
                n(
                    "The chance of a false alarm on the analysis of main effects and of mean ranges, such as 0.05.",
                    "La probabilidad de una falsa alarma en el análisis de efectos principales y de rangos medios, como 0.05.",
                ),
            ),
            (
                "increment",
                n(
                    "The measurement increment, such as 0.001; null to find it from the data's decimals.",
                    "El incremento de medición, como 0.001; null para encontrarlo en los decimales de los datos.",
                ),
            ),
        ],
        "stat.quality.gage.nested" => vec![
            (
                "part",
                n(
                    "The column naming the part each reading is of; each operator measures 2 or more parts of their own (500 in all at most), the same number each, each the same number of times. A part name under two operators counts as two parts.",
                    "La columna que nombra la pieza de cada lectura; cada operador mide 2 o más piezas propias (500 en total como máximo), el mismo número cada uno, cada una el mismo número de veces. Un nombre de pieza con dos operadores cuenta como dos piezas.",
                ),
            ),
            (
                "operator",
                n("The column naming who measured; 2 or more operators.", "La columna que nombra quién midió; 2 o más operadores."),
            ),
            ("column", n("The numeric column of readings.", "La columna numérica de lecturas.")),
            (
                "multiplier",
                n(
                    "How many standard deviations the study variation spans: 6 (99.73%) or 5.15 (99%).",
                    "Cuántas desviaciones estándar abarca la variación del estudio: 6 (99.73%) o 5.15 (99%).",
                ),
            ),
            (
                "lower",
                n(
                    "The lower specification limit, or null; with one limit the tolerance is twice its distance from the mean.",
                    "El límite inferior de especificación, o null; con un solo límite la tolerancia es el doble de su distancia a la media.",
                ),
            ),
            ("upper", n("The upper specification limit, or null.", "El límite superior de especificación, o null.")),
            (
                "tolerance",
                n(
                    "The tolerance's width (upper minus lower), in place of the limits; null for none.",
                    "El ancho de la tolerancia (superior menos inferior), en lugar de los límites; null para ninguno.",
                ),
            ),
            (
                "historical",
                n(
                    "The process's standard deviation from past data, for %Process; null for none.",
                    "La desviación estándar del proceso según datos pasados, para %Proceso; null para ninguna.",
                ),
            ),
        ],
        "stat.quality.gage.run-chart" => vec![
            (
                "part",
                n(
                    "The column naming the part each reading is of (500 parts at most).",
                    "La columna que nombra la pieza de cada lectura (500 piezas como máximo).",
                ),
            ),
            (
                "operator",
                n(
                    "The column naming who measured, or null when one person took every reading.",
                    "La columna que nombra quién midió, o null cuando una sola persona tomó todas las lecturas.",
                ),
            ),
            (
                "column",
                n(
                    "The numeric column of readings, each operator's in the order taken (10,000 at most).",
                    "La columna numérica de lecturas, las de cada operador en el orden en que se tomaron (10,000 como máximo).",
                ),
            ),
        ],
        "stat.quality.gage.linearity-bias" => vec![
            (
                "reference",
                n(
                    "The numeric column of each reading's reference value: the part's true value, from a more precise measurement (2 values at least, ideally 5 or more across the gauge's range).",
                    "La columna numérica con el valor de referencia de cada lectura: el valor verdadero de la pieza, de una medición más precisa (2 valores al menos, idealmente 5 o más a lo largo del rango del instrumento).",
                ),
            ),
            (
                "column",
                n(
                    "The numeric column of readings, beside their reference values (rows missing either are left out).",
                    "La columna numérica de lecturas, junto a sus valores de referencia (se omiten las filas a las que les falte alguno).",
                ),
            ),
            (
                "variation",
                n(
                    "The process variation, 6 standard deviations of the process, for %linearity and %bias; null for none.",
                    "La variación del proceso, 6 desviaciones estándar del proceso, para %linealidad y %sesgo; null para ninguna.",
                ),
            ),
            (
                "method",
                n(
                    "How the repeatability behind the bias tests is estimated: \"range\" (each reference's range over d2*, as the AIAG manual does; the default) or \"sd\" (each reference's standard deviation).",
                    "Cómo se estima la repetibilidad de las pruebas del sesgo: \"range\" (el rango de cada referencia entre d2*, como el manual de AIAG; por omisión) o \"sd\" (la desviación estándar de cada referencia).",
                ),
            ),
        ],
        "stat.quality.gage.type-1" => vec![
            (
                "column",
                n(
                    "The numeric column of readings of the one reference part, in the order taken (25 to 50 is usual).",
                    "La columna numérica de lecturas de la única pieza de referencia, en el orden en que se tomaron (25 a 50 es lo usual).",
                ),
            ),
            ("reference", n("The reference part's true value.", "El valor verdadero de la pieza de referencia.")),
            (
                "lower",
                n(
                    "The lower specification limit, with the upper; or null.",
                    "El límite inferior de especificación, con el superior; o null.",
                ),
            ),
            (
                "upper",
                n(
                    "The upper specification limit, with the lower; or null.",
                    "El límite superior de especificación, con el inferior; o null.",
                ),
            ),
            (
                "tolerance",
                n(
                    "The tolerance's width, when the limits are not given; or null.",
                    "El ancho de la tolerancia, cuando no se dan los límites; o null.",
                ),
            ),
            (
                "percent",
                n(
                    "K, the share of the tolerance the gauge may take, in percent (20 by default).",
                    "K, la parte de la tolerancia que puede ocupar el instrumento, en porcentaje (20 por omisión).",
                ),
            ),
            (
                "multiplier",
                n(
                    "L, the standard deviations the gauge's spread spans (6 by default).",
                    "L, las desviaciones estándar que abarca la dispersión del instrumento (6 por omisión).",
                ),
            ),
            (
                "resolution",
                n(
                    "The gauge's smallest step, for %resolution; null for none.",
                    "El paso más pequeño del instrumento, para %resolución; null para ninguno.",
                ),
            ),
        ],
        "stat.quality.attribute-agreement" => vec![
            (
                "rating",
                n(
                    "Each rating, one row a rating: text or numbers, such as pass and fail or a grade from 1 to 5.",
                    "Cada calificación, una fila por calificación: texto o números, como pasa y rechaza o un grado de 1 a 5.",
                ),
            ),
            (
                "sample",
                n("The column naming each sample (part, item) rated.", "La columna que nombra cada muestra (pieza, artículo) calificada."),
            ),
            (
                "appraiser",
                n(
                    "The column naming each appraiser (inspector); every appraiser rates every sample the same number of times.",
                    "La columna que nombra a cada evaluador (inspector); cada evaluador califica cada muestra el mismo número de veces.",
                ),
            ),
            (
                "standard",
                n(
                    "The column of each sample's known, correct rating (the same on every row of a sample), or null for none.",
                    "La columna de la calificación conocida y correcta de cada muestra (la misma en cada fila de una muestra), o null para ninguna.",
                ),
            ),
            (
                "ordered",
                n(
                    "true when the categories have an order (grades 1 to 5), which adds Kendall's coefficients; false (the default) otherwise.",
                    "true cuando las categorías tienen un orden (grados 1 a 5), lo que agrega los coeficientes de Kendall; false (por omisión) si no.",
                ),
            ),
            ("level", n("The confidence level in percent (95 by default).", "El nivel de confianza en porcentaje (95 por omisión).")),
        ],
        "stat.quality.gage.attribute" => vec![
            ("part", n("The column naming each part.", "La columna que nombra cada pieza.")),
            (
                "reference",
                n(
                    "The numeric column of each part's true value, from a more precise measurement (the same on every row of a part).",
                    "La columna numérica del valor verdadero de cada pieza, de una medición más precisa (el mismo en cada fila de una pieza).",
                ),
            ),
            (
                "column",
                n(
                    "With \"data\": \"summarized\", the numeric column of how many times each part was accepted, one row a part; with \"raw\", each check's answer, one row a check, two values in all.",
                    "Con \"data\": \"summarized\", la columna numérica de cuántas veces se aceptó cada pieza, una fila por pieza; con \"raw\", la respuesta de cada revisión, una fila por revisión, dos valores en total.",
                ),
            ),
            ("data", n("\"summarized\" (the default) or \"raw\".", "\"summarized\" (por omisión) o \"raw\".")),
            (
                "trials",
                n(
                    "How many times each part was checked, for summarized data (20 by default, as the AIAG test needs).",
                    "Cuántas veces se revisó cada pieza, para datos resumidos (20 por omisión, como lo necesita la prueba AIAG).",
                ),
            ),
            (
                "accept",
                n(
                    "For raw data, the answer that means accepted, as written in the column (capitals do not matter).",
                    "Para datos sin resumir, la respuesta que significa aceptada, como está escrita en la columna (las mayúsculas no importan).",
                ),
            ),
            (
                "side",
                n(
                    "\"lower\" (the default) when the gauge checks a lower limit, parts below it rejected; \"upper\" for an upper one.",
                    "\"lower\" (por omisión) cuando el calibre revisa un límite inferior, las piezas debajo de él rechazadas; \"upper\" para uno superior.",
                ),
            ),
            ("limit", n("The specification limit the gauge checks.", "El límite de especificación que revisa el calibre.")),
            (
                "method",
                n(
                    "The bias test: \"aiag\" (the default, the manual's t test, for 8 parts of 20 checks with 6 accepted 1 to 19 times) or \"regression\" (the fitted line's own test, for any layout).",
                    "La prueba del sesgo: \"aiag\" (por omisión, la prueba t del manual, para 8 piezas de 20 revisiones con 6 aceptadas de 1 a 19 veces) o \"regression\" (la prueba de la propia recta ajustada, para cualquier diseño).",
                ),
            ),
        ],
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => capability(),
        "stat.quality.capability.nonnormal"
        | "stat.quality.capability.nonparametric"
        | "stat.quality.capability.between-within"
        | "stat.quality.capability.batch"
        | "stat.quality.capability.binomial"
        | "stat.quality.capability.poisson"
        | "stat.quality.box-cox" => capability_more_notes(id),
        "stat.quality.tolerance-intervals" => vec![
            (
                "columns",
                n(
                    "Numeric columns, each a sample with an interval of its own; [] with a summary.",
                    "Columnas numéricas, cada una una muestra con su propio intervalo; [] con un resumen.",
                ),
            ),
            (
                "summary",
                n(
                    "Summarized data in place of columns: { \"n\": size (2 or more), \"mean\": mean, \"stdev\": standard deviation }; null (the default) for columns. A summary gives only the normal method's interval.",
                    "Datos resumidos en lugar de columnas: { \"n\": tamaño (2 o más), \"mean\": media, \"stdev\": desviación estándar }; null (por omisión) para columnas. Un resumen da solo el intervalo del método normal.",
                ),
            ),
            (
                "coverage",
                n(
                    "The minimum percentage of the population the interval covers, 50 to 99.999; 95 by default.",
                    "El porcentaje mínimo de la población que cubre el intervalo, de 50 a 99.999; 95 por omisión.",
                ),
            ),
            (
                "confidence",
                n(
                    "The confidence level, in percent, 50 to 99.999; 95 by default.",
                    "El nivel de confianza, en porcentaje, de 50 a 99.999; 95 por omisión.",
                ),
            ),
            (
                "interval",
                n(
                    "\"two-sided\" (the default), \"lower\" for a lower bound or \"upper\" for an upper bound.",
                    "\"two-sided\" (por omisión), \"lower\" para un límite inferior o \"upper\" para un límite superior.",
                ),
            ),
        ],
        "stat.quality.acceptance-sampling" => vec![
            (
                "kind",
                n(
                    "\"attributes\" (the default: count defectives or defects in the sample) or \"variables\" (measure each item against one specification limit).",
                    "\"attributes\" (por omisión: contar defectuosos o defectos en la muestra) o \"variables\" (medir cada artículo contra un límite de especificación).",
                ),
            ),
            (
                "mode",
                n(
                    "\"create\" (the default) finds the smallest plan that meets both risks; \"compare\" works out the plans in \"sizes\" and \"acceptance\".",
                    "\"create\" (por omisión) encuentra el plan más pequeño que cumple ambos riesgos; \"compare\" calcula los planes de \"sizes\" y \"acceptance\".",
                ),
            ),
            (
                "distribution",
                n(
                    "For attributes: \"binomial\" (the default, defectives in a large lot), \"hypergeometric\" (defectives in a lot of the given size) or \"poisson\" (defects per unit).",
                    "Para atributos: \"binomial\" (por omisión, defectuosos en un lote grande), \"hypergeometric\" (defectuosos en un lote del tamaño dado) o \"poisson\" (defectos por unidad).",
                ),
            ),
            (
                "sigma",
                n(
                    "For variables: \"unknown\" (the default, estimated by the sample's standard deviation) or \"known\".",
                    "Para variables: \"unknown\" (por omisión, estimada con la desviación estándar de la muestra) o \"known\".",
                ),
            ),
            (
                "aql",
                n(
                    "The acceptable quality level, in percent defective (defects per 100 units for Poisson), 0.0001 to 99.9.",
                    "El nivel de calidad aceptable, en porcentaje de defectuosos (defectos por 100 unidades para Poisson), de 0.0001 a 99.9.",
                ),
            ),
            (
                "rql",
                n(
                    "The rejectable quality level (LTPD), in the same units, above the AQL.",
                    "El nivel de calidad rechazable (LTPD), en las mismas unidades, mayor que el NCA.",
                ),
            ),
            (
                "alpha",
                n(
                    "The producer's risk, the chance of rejecting a lot at the AQL, from 0 to 0.5; 0.05 by default.",
                    "El riesgo del productor, la probabilidad de rechazar un lote en el NCA, de 0 a 0.5; 0.05 por omisión.",
                ),
            ),
            (
                "beta",
                n(
                    "The consumer's risk, the chance of accepting a lot at the RQL, from 0 to 0.5; 0.1 by default.",
                    "El riesgo del consumidor, la probabilidad de aceptar un lote en el NCR, de 0 a 0.5; 0.1 por omisión.",
                ),
            ),
            (
                "lot",
                n(
                    "The lot size, for the hypergeometric distribution and the outgoing quality (AOQ, ATI, AOQL); null (the default) for none.",
                    "El tamaño del lote, para la distribución hipergeométrica y la calidad de salida (AOQ, ATI, AOQL); null (por omisión) para ninguno.",
                ),
            ),
            (
                "sizes",
                n(
                    "With \"compare\", up to 10 sample sizes; [] to create a plan.",
                    "Con \"compare\", hasta 10 tamaños de muestra; [] para crear un plan.",
                ),
            ),
            (
                "acceptance",
                n(
                    "With \"compare\", each plan's acceptance number c (attributes) or critical distance k (variables), one for each size.",
                    "Con \"compare\", el número de aceptación c (atributos) o la distancia crítica k (variables) de cada plan, uno por tamaño.",
                ),
            ),
        ],
        "stat.quality.gage.vda-5" => vec![
            (
                "components",
                n(
                    "The uncertainty budget, up to 50 components: { \"name\": text, \"stage\": \"ms\" (the measurement system: calibration, resolution, repeatability and bias on a reference) or \"mp\" (the measurement process: repeatability on parts, operators, the parts' form, temperature, …), \"kind\": \"standard\" (a standard deviation), \"expanded\" (an expanded uncertainty U, divided by its \"k\", 2 if null), \"rectangular\" (the half-width a of limits, divided by √3), \"resolution\" (divided by √12) or \"repeatability\" (a standard deviation; of the resolution and repeatability components only the largest counts), \"value\": 0 or more, \"k\": null or above 0 }.",
                    "El presupuesto de incertidumbre, hasta 50 componentes: { \"name\": texto, \"stage\": \"ms\" (el sistema de medición: calibración, resolución, repetibilidad y sesgo en un patrón) o \"mp\" (el proceso de medición: repetibilidad en piezas, operadores, forma de las piezas, temperatura, …), \"kind\": \"standard\" (una desviación estándar), \"expanded\" (una incertidumbre expandida U, dividida entre su \"k\", 2 si es null), \"rectangular\" (el semiancho a de unos límites, dividido entre √3), \"resolution\" (dividida entre √12) o \"repeatability\" (una desviación estándar; de los componentes de resolución y repetibilidad solo cuenta el mayor), \"value\": 0 o más, \"k\": null o mayor que 0 }.",
                ),
            ),
            (
                "readings",
                n(
                    "A column of repeated readings of a reference standard, which adds the system's repeatability (their standard deviation) and bias (|mean − reference|/√3); null (the default) for none.",
                    "Una columna de lecturas repetidas de un patrón, que agrega la repetibilidad del sistema (su desviación estándar) y el sesgo (|media − referencia|/√3); null (por omisión) para ninguna.",
                ),
            ),
            (
                "reference",
                n(
                    "The reference standard's value, with \"readings\"; null otherwise.",
                    "El valor del patrón, con \"readings\"; null si no.",
                ),
            ),
            ("lsl", n("The lower specification limit, or null.", "El límite inferior de especificación, o null.")),
            ("usl", n("The upper specification limit, or null.", "El límite superior de especificación, o null.")),
            (
                "tolerance",
                n(
                    "The tolerance's width, when the two limits are not both given; null (the default) to take USL − LSL.",
                    "El ancho de la tolerancia, cuando no se dan ambos límites; null (por omisión) para tomar LIE − LSE.",
                ),
            ),
            (
                "k",
                n(
                    "The coverage factor of U = k·u, 0.5 to 10; 2 by default (about 95%).",
                    "El factor de cobertura de U = k·u, de 0.5 a 10; 2 por omisión (cerca de 95%).",
                ),
            ),
            (
                "qMsLimit",
                n("The largest Q_MS that passes, in percent; 15 by default.", "El Q_MS máximo que pasa, en porcentaje; 15 por omisión."),
            ),
            (
                "qMpLimit",
                n("The largest Q_MP that passes, in percent; 30 by default.", "El Q_MP máximo que pasa, en porcentaje; 30 por omisión."),
            ),
            (
                "resolutionLimit",
                n(
                    "The largest resolution that passes, in percent of the tolerance; 5 by default.",
                    "La resolución máxima que pasa, en porcentaje de la tolerancia; 5 por omisión.",
                ),
            ),
        ],
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" => vec![
            (
                "column",
                n(
                    "The numeric column of readings in time order, at even intervals; empty cells at its ends are left out, a gap inside is refused.",
                    "La columna numérica de lecturas en orden de tiempo, a intervalos regulares; las celdas vacías en sus extremos se dejan fuera y un hueco intermedio se rechaza.",
                ),
            ),
            (
                "lags",
                n(
                    "The number of lags, a whole number from 1 to half the values, at most 1000; null (the default) for n/4 with up to 240 values, √n + 45 above.",
                    "El número de rezagos, un entero de 1 a la mitad de los valores, a lo más 1000; null (por omisión) para n/4 con hasta 240 valores, √n + 45 por encima.",
                ),
            ),
            (
                "difference",
                n(
                    "Difference the series at this lag first (xₜ − xₜ₋d): 0 (the default) for none, 1 for a trend, 12 for a monthly season.",
                    "Diferenciar primero la serie en este rezago (xₜ − xₜ₋d): 0 (por omisión) para ninguno, 1 para una tendencia, 12 para una temporada mensual.",
                ),
            ),
        ],
        "stat.time-series.cross-correlation" => vec![
            (
                "x",
                n(
                    "The first series: at lag k it is taken at time t + k against the second at time t, so a peak at a negative lag means it leads.",
                    "La primera serie: en el rezago k se toma en el tiempo t + k contra la segunda en el tiempo t, así que un pico en un rezago negativo indica que se adelanta.",
                ),
            ),
            ("y", n("The second series, as long as the first.", "La segunda serie, tan larga como la primera.")),
            (
                "lags",
                n(
                    "The lags each way, a whole number from 1 to half the values, at most 1000; null (the default) for √n + 10.",
                    "Los rezagos en cada sentido, un entero de 1 a la mitad de los valores, a lo más 1000; null (por omisión) para √n + 10.",
                ),
            ),
            (
                "difference",
                n(
                    "Difference the series at this lag first (xₜ − xₜ₋d): 0 (the default) for none, 1 for a trend, 12 for a monthly season.",
                    "Diferenciar primero la serie en este rezago (xₜ − xₜ₋d): 0 (por omisión) para ninguno, 1 para una tendencia, 12 para una temporada mensual.",
                ),
            ),
        ],
        "stat.time-series.moving-average" | "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => {
            let mut notes = vec![(
                "column",
                n(
                    "The numeric column of the series, one value a period in time order, with no missing value before the last.",
                    "La columna numérica de la serie, un valor por periodo en orden de tiempo, sin valores faltantes antes del último.",
                ),
            )];
            match id {
                "stat.time-series.moving-average" => notes.extend([
                    ("length", n("How many values each average takes, from 1; 3 by default.", "Cuántos valores toma cada promedio, desde 1; 3 por omisión.")),
                    (
                        "centered",
                        n(
                            "Whether the averages shown sit at the middle of their periods (an even length averaging two neighbours); the fits and forecasts stay uncentered. False by default.",
                            "Si los promedios mostrados se ubican en medio de sus periodos (una longitud par promedia dos vecinos); los ajustes y pronósticos siguen sin centrar. False por omisión.",
                        ),
                    ),
                ]),
                _ => {
                    notes.push((
                        "optimal",
                        n(
                            "True (the default) to choose the weights that make the squared one-step errors smallest; false to use \"alpha\" (and \"gamma\").",
                            "True (por omisión) para elegir las ponderaciones que hacen mínimos los errores al cuadrado un paso adelante; false para usar \"alpha\" (y \"gamma\").",
                        ),
                    ));
                    notes.push(("alpha", n("The level's weight, above 0 and at most 1; 0.2 by default.", "La ponderación del nivel, mayor que 0 y como máximo 1; 0.2 por omisión.")));
                    if id == "stat.time-series.double-exponential" {
                        notes.push(("gamma", n("The trend's weight, above 0 and at most 1; 0.2 by default.", "La ponderación de la tendencia, mayor que 0 y como máximo 1; 0.2 por omisión.")));
                    }
                }
            }
            notes.extend([
                ("forecasts", n("How many forecasts, from 0 (the default) to 1000.", "Cuántos pronósticos, de 0 (por omisión) a 1000.")),
                (
                    "origin",
                    n(
                        "The period the forecasts start from, or null for the last.",
                        "El periodo desde el que parten los pronósticos, o null para el último.",
                    ),
                ),
            ]);
            notes
        }
        "stat.dominant-cause.pre-control" => vec![
            (
                "column",
                n(
                    "The numeric column of readings in production order: single readings while qualifying, then two consecutive pieces at each sample.",
                    "La columna numérica de lecturas en orden de producción: lecturas sueltas al calificar, luego dos piezas consecutivas en cada muestra.",
                ),
            ),
            ("lsl", n("The lower specification limit, or null.", "El límite inferior de especificación, o null.")),
            ("usl", n("The upper specification limit, or null.", "El límite superior de especificación, o null.")),
            (
                "target",
                n(
                    "With one limit only, the best value: the green zone runs from it to halfway to the limit (an upper limit alone takes 0 when null). Null with both limits.",
                    "Con un solo límite, el mejor valor: la zona verde va de él hasta medio camino al límite (un límite superior solo toma 0 si es null). Null con ambos límites.",
                ),
            ),
        ],
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => vec![
            (
                "column",
                n(
                    "The numeric column of the series in time order, one period a row.",
                    "La columna numérica de la serie en orden de tiempo, un periodo por fila.",
                ),
            ),
            (
                "model",
                n(
                    "\"linear\" (the default), \"quadratic\", \"exponential\" (growth by the same share each period) or \"scurve\" (Pearl-Reed logistic, rising or falling toward a level).",
                    "\"linear\" (por omisión), \"quadratic\", \"exponential\" (crecimiento en la misma proporción cada periodo) o \"scurve\" (logística de Pearl-Reed, que sube o baja hacia un nivel).",
                ),
            ),
            (
                "forecasts",
                n(
                    "How many periods to forecast after the origin, 0 to 1000; 0 by default.",
                    "Cuántos periodos pronosticar después del origen, de 0 a 1000; 0 por omisión.",
                ),
            ),
            (
                "origin",
                n(
                    "The last row fitted, so the rows after it check the forecasts; null (the default) fits every row.",
                    "La última fila ajustada, para que las filas después de ella comprueben los pronósticos; null (por omisión) ajusta todas las filas.",
                ),
            ),
        ],
        "stat.time-series.decomposition" => vec![
            (
                "column",
                n(
                    "The numeric column of the series in time order, one period a row, with no gaps.",
                    "La columna numérica de la serie en orden de tiempo, un periodo por fila, sin huecos.",
                ),
            ),
            (
                "length",
                n(
                    "The periods in one season: 12 for months in a year, 4 for quarters, 7 for days in a week.",
                    "Los periodos de una estación: 12 para meses de un año, 4 para trimestres, 7 para días de una semana.",
                ),
            ),
            (
                "model",
                n(
                    "\"multiplicative\" (the default: seasons as ratios, swings that grow with the level) or \"additive\" (seasons as differences, swings of a fixed size).",
                    "\"multiplicative\" (por omisión: estaciones como cocientes, oscilaciones que crecen con el nivel) o \"additive\" (estaciones como diferencias, oscilaciones de tamaño fijo).",
                ),
            ),
            (
                "components",
                n(
                    "\"trend\" (the default): a trend line and the seasons; \"seasonal\": the seasons about a constant level.",
                    "\"trend\" (por omisión): una recta de tendencia y las estaciones; \"seasonal\": las estaciones alrededor de un nivel constante.",
                ),
            ),
            (
                "first",
                n(
                    "The first value's place in the season, 1 (the default) to \"length\".",
                    "El lugar del primer valor en la estación, de 1 (por omisión) a \"length\".",
                ),
            ),
            (
                "forecasts",
                n(
                    "How many periods to forecast after the origin, 0 to 1000; 0 by default.",
                    "Cuántos periodos pronosticar después del origen, de 0 a 1000; 0 por omisión.",
                ),
            ),
            (
                "origin",
                n(
                    "The last row decomposed; null (the default) uses every row.",
                    "La última fila descompuesta; null (por omisión) usa todas las filas.",
                ),
            ),
        ],
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" => vec![
            (
                "columns",
                n(
                    "2 to 50 numeric columns, one measurement each; a row with a missing value is left out.",
                    "De 2 a 50 columnas numéricas, una medición cada una; una fila con un valor faltante se deja fuera.",
                ),
            ),
            (
                "labels",
                n(
                    "A column naming each observation (a part, a lot), or null for row numbers.",
                    "Una columna que nombra cada observación (una pieza, un lote), o null para los números de fila.",
                ),
            ),
            (
                "standardize",
                n(
                    "true to put each column on the same footing, (x − mean)/s, before measuring distances; false (the default) uses the data's own units.",
                    "true para poner cada columna en igualdad de condiciones, (x − media)/s, antes de medir distancias; false (por omisión) usa las unidades de los datos.",
                ),
            ),
            (
                "distance",
                n(
                    "\"euclidean\" (the default), \"squaredEuclidean\", \"manhattan\", \"pearson\" (each squared difference over its column's variance) or \"squaredPearson\".",
                    "\"euclidean\" (por omisión), \"squaredEuclidean\", \"manhattan\", \"pearson\" (cada diferencia al cuadrado entre la varianza de su columna) o \"squaredPearson\".",
                ),
            ),
            (
                "linkage",
                n(
                    "How the distance between two clusters is found: \"single\" (the closest pair, the default), \"complete\" (the farthest pair), \"average\", \"centroid\", \"median\", \"mcquitty\" or \"ward\".",
                    "Cómo se halla la distancia entre dos conglomerados: \"single\" (el par más cercano, por omisión), \"complete\" (el par más lejano), \"average\", \"centroid\", \"median\", \"mcquitty\" o \"ward\".",
                ),
            ),
            (
                "partition",
                n(
                    "The final partition: \"clusters\" (stop at a number of clusters) or \"similarity\" (stop at a similarity level).",
                    "La partición final: \"clusters\" (parar en un número de conglomerados) o \"similarity\" (parar en un nivel de similitud).",
                ),
            ),
            (
                "clusters",
                n(
                    "With \"clusters\", how many clusters to keep (1 by default).",
                    "Con \"clusters\", cuántos conglomerados conservar (1 por omisión).",
                ),
            ),
            (
                "similarity",
                n(
                    "With \"similarity\", the level from 0 to 100: the joins are carried out in order while their similarity is at least this; null otherwise.",
                    "Con \"similarity\", el nivel de 0 a 100: las uniones se hacen en orden mientras su similitud sea al menos esta; null si no.",
                ),
            ),
        ],
        "stat.multivariate.cluster-variables" => vec![
            (
                "columns",
                n(
                    "2 to 50 numeric columns, the variables to group; a row with a missing value is left out.",
                    "De 2 a 50 columnas numéricas, las variables que agrupar; una fila con un valor faltante se deja fuera.",
                ),
            ),
            (
                "distance",
                n(
                    "\"correlation\" (1 − r, the default: variables that rise together are close) or \"absolute\" (1 − |r|: opposite variables are close too).",
                    "\"correlation\" (1 − r, por omisión: las variables que suben juntas quedan cerca) o \"absolute\" (1 − |r|: las opuestas también quedan cerca).",
                ),
            ),
            (
                "linkage",
                n(
                    "How the distance between two clusters is found: \"single\" (the closest pair, the default), \"complete\" (the farthest pair), \"average\", \"centroid\", \"median\", \"mcquitty\" or \"ward\".",
                    "Cómo se halla la distancia entre dos conglomerados: \"single\" (el par más cercano, por omisión), \"complete\" (el par más lejano), \"average\", \"centroid\", \"median\", \"mcquitty\" o \"ward\".",
                ),
            ),
            (
                "partition",
                n(
                    "The final partition: \"clusters\" (stop at a number of clusters) or \"similarity\" (stop at a similarity level).",
                    "La partición final: \"clusters\" (parar en un número de conglomerados) o \"similarity\" (parar en un nivel de similitud).",
                ),
            ),
            (
                "clusters",
                n(
                    "With \"clusters\", how many clusters to keep (1 by default).",
                    "Con \"clusters\", cuántos conglomerados conservar (1 por omisión).",
                ),
            ),
            (
                "similarity",
                n(
                    "With \"similarity\", the level from 0 to 100: the joins are carried out in order while their similarity is at least this; null otherwise.",
                    "Con \"similarity\", el nivel de 0 a 100: las uniones se hacen en orden mientras su similitud sea al menos esta; null si no.",
                ),
            ),
        ],
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => vec![
            (
                "columns",
                numeric_columns(
                    "2 to 50; rows with a missing value in any of them are left out",
                    "de 2 a 50; las filas con un valor faltante en cualquiera se dejan fuera",
                ),
            ),
            (
                "matrix",
                n(
                    "\"correlation\" (the default) puts every column on the same footing; \"covariance\" keeps their units, for columns measured alike.",
                    "\"correlation\" (por omisión) pone todas las columnas en pie de igualdad; \"covariance\" conserva sus unidades, para columnas medidas igual.",
                ),
            ),
            (
                "components",
                n(
                    "How many components to give eigenvectors for, from 1 to the number of columns, or null for all.",
                    "Cuántos componentes dar con sus vectores propios, de 1 al número de columnas, o null para todos.",
                ),
            ),
            (
                "scores",
                n(
                    "true to list every row's scores on those components; the score plot shows the first two either way.",
                    "true para listar las puntuaciones de cada fila en esos componentes; la gráfica de puntuaciones muestra las dos primeras de todos modos.",
                ),
            ),
        ],
        "stat.multivariate.item" => vec![
            (
                "columns",
                numeric_columns(
                    "2 to 50 items, one row per person or part; rows with a missing answer are left out",
                    "de 2 a 50 ítems, una fila por persona o pieza; las filas con una respuesta faltante se dejan fuera",
                ),
            ),
            (
                "standardize",
                n(
                    "true to standardize each item first, for items on different scales (alpha is then the standardized alpha).",
                    "true para estandarizar cada ítem primero, para ítems en escalas distintas (el alfa es entonces el alfa estandarizado).",
                ),
            ),
        ],
        "stat.quality.oee" => vec![
            (
                "entry",
                n(
                    "\"columns\" (the default): one row per shift, day or line; \"numbers\": one set of numbers typed in \"numbers\".",
                    "\"columns\" (por omisión): una fila por turno, día o línea; \"numbers\": un juego de números escritos en \"numbers\".",
                ),
            ),
            (
                "labels",
                n("A column naming each row (a shift, a day), or null.", "Una columna que nombra cada fila (un turno, un día), o null."),
            ),
            ("planned", n("The column of planned production time.", "La columna del tiempo de producción planificado.")),
            (
                "downtime",
                n(
                    "The column of downtime (the availability losses), or null to give \"breakdowns\" and \"setups\" instead, or neither.",
                    "La columna del tiempo de paro (las pérdidas de disponibilidad), o null para dar \"breakdowns\" y \"setups\" en su lugar, o ninguno.",
                ),
            ),
            ("breakdowns", n("The column of breakdown time, or null.", "La columna del tiempo de averías, o null.")),
            ("setups", n("The column of setup and adjustment time, or null.", "La columna del tiempo de preparación y ajuste, o null.")),
            (
                "smallStops",
                n(
                    "The column of time lost to small stops and idling, or null; the rest of the speed loss is reduced speed.",
                    "La columna del tiempo perdido en paradas menores y en vacío, o null; el resto de la pérdida de velocidad es velocidad reducida.",
                ),
            ),
            (
                "cycle",
                n(
                    "The column of ideal cycle times, or null to give \"cycleValue\".",
                    "La columna de tiempos de ciclo ideales, o null para dar \"cycleValue\".",
                ),
            ),
            (
                "cycleValue",
                n(
                    "One ideal cycle time for every row, above 0, or null.",
                    "Un tiempo de ciclo ideal para todas las filas, mayor que 0, o null.",
                ),
            ),
            ("total", n("The column of total counts (good and rejected).", "La columna de cantidades totales (buenas y rechazadas).")),
            ("good", n("The column of good counts.", "La columna de cantidades buenas.")),
            (
                "startupRejects",
                n(
                    "The column of rejects made while starting up, or null; the rest of the rejects are production rejects.",
                    "La columna de rechazos hechos durante el arranque, o null; el resto de los rechazos son rechazos de producción.",
                ),
            ),
            (
                "numbers",
                n(
                    "With \"numbers\": {\"planned\", \"downtime\", \"breakdowns\", \"setups\", \"smallStops\", \"total\", \"good\", \"startupRejects\"}, each a number or null.",
                    "Con \"numbers\": {\"planned\", \"downtime\", \"breakdowns\", \"setups\", \"smallStops\", \"total\", \"good\", \"startupRejects\"}, cada uno un número o null.",
                ),
            ),
            (
                "timeUnit",
                n(
                    "The unit of the times: \"minutes\" (the default), \"hours\" or \"seconds\".",
                    "La unidad de los tiempos: \"minutes\" (por omisión), \"hours\" o \"seconds\".",
                ),
            ),
            (
                "cycleUnit",
                n(
                    "The unit of the ideal cycle time: \"seconds\" (the default), \"minutes\" or \"hours\".",
                    "La unidad del tiempo de ciclo ideal: \"seconds\" (por omisión), \"minutes\" o \"hours\".",
                ),
            ),
        ],
        "stat.quality.multi-vari" | "stat.quality.variability" => {
            let mut notes = vec![
                ("response", n("The numeric column measured, one value a row.", "La columna numérica medida, un valor por fila.")),
                (
                    "factors",
                    n(
                        "1 to 4 columns that sort the values (text or numbers, up to 100 levels each), the largest grouping first: a nested chart takes each factor within the one before it, such as hour, then shaft, then position on the shaft.",
                        "De 1 a 4 columnas que ordenan los valores (texto o números, hasta 100 niveles cada una), la agrupación más grande primero: una gráfica anidada toma cada factor dentro del anterior, como hora, luego eje, luego posición en el eje.",
                    ),
                ),
            ];
            if id == "stat.quality.multi-vari" {
                notes.push((
                    "center",
                    n(
                        "What the lines join at each level: \"mean\" (the default) or \"median\".",
                        "Lo que unen las líneas en cada nivel: \"mean\" (por omisión) o \"median\".",
                    ),
                ));
            } else {
                notes.push((
                    "model",
                    n(
                        "How the factors relate for the variance components: \"nested\" (the default; each factor's levels within the one before it) or \"crossed\" (every level of each factor with every level of the others).",
                        "Cómo se relacionan los factores para los componentes de varianza: \"nested\" (por omisión; los niveles de cada factor dentro del anterior) o \"crossed\" (cada nivel de cada factor con cada nivel de los otros).",
                    ),
                ));
                notes.push((
                    "sdChart",
                    n(
                        "true (the default) to draw each cell's standard deviation in a panel under the chart.",
                        "true (por omisión) para dibujar la desviación estándar de cada celda en un panel bajo la gráfica.",
                    ),
                ));
            }
            notes
        }
        "stat.dominant-cause.measurement-agreement" => vec![
            ("first", n("The column of each part's first reading.", "La columna con la primera lectura de cada pieza.")),
            (
                "second",
                n(
                    "The column of each part's second reading, on the same row: the same gauge again, or a second gauge or operator.",
                    "La columna con la segunda lectura de cada pieza, en la misma fila: el mismo instrumento otra vez, o un segundo instrumento u operador.",
                ),
            ),
            (
                "band",
                n(
                    "The band about the line of agreement: \"range\" (the default; the box enclosing every point, as Bhote draws it) or \"sd\" (±3 standard deviations along and across).",
                    "La banda alrededor de la línea de concordancia: \"range\" (por omisión; la caja que encierra todos los puntos, como la dibuja Bhote) o \"sd\" (±3 desviaciones estándar a lo largo y a lo ancho).",
                ),
            ),
            (
                "level",
                n(
                    "The confidence level of the bias's interval, in percent from 50 to 99.99; 95 by default.",
                    "El nivel de confianza del intervalo del sesgo, en porcentaje de 50 a 99.99; 95 por omisión.",
                ),
            ),
            (
                "guide",
                n(
                    "The least ratio of the band's length to its width that passes, 1 to 100; 6 by default, Bhote's guide.",
                    "El cociente mínimo entre el largo y el ancho de la banda que pasa, de 1 a 100; 6 por omisión, la guía de Bhote.",
                ),
            ),
        ],
        "stat.dominant-cause.tolerance-parallelogram" => vec![
            (
                "x",
                n(
                    "The column of the cause, the setting whose tolerance is wanted (such as a temperature).",
                    "La columna de la causa, el ajuste cuya tolerancia se busca (como una temperatura).",
                ),
            ),
            ("y", n("The column of the output, measured on the same rows.", "La columna de la salida, medida en las mismas filas.")),
            ("lsl", n("The output's lower specification limit, or null.", "El límite inferior de especificación de la salida, o null.")),
            ("usl", n("The output's upper specification limit, or null.", "El límite superior de especificación de la salida, o null.")),
            (
                "band",
                n(
                    "The band's half-width about the fitted line: \"sigma\" (the default; k residual standard deviations), \"enclose\" (the largest residual, so every point lies inside, as Bhote draws it) or \"prediction\" (the prediction interval's half-width at the mean of the cause).",
                    "El semiancho de la banda alrededor de la recta ajustada: \"sigma\" (por omisión; k desviaciones estándar de los residuos), \"enclose\" (el residuo más grande, así que todos los puntos quedan dentro, como la dibuja Bhote) o \"prediction\" (el semiancho del intervalo de predicción en la media de la causa).",
                ),
            ),
            (
                "k",
                n(
                    "With \"sigma\", how many residual standard deviations, 0.1 to 10; 3 by default.",
                    "Con \"sigma\", cuántas desviaciones estándar de los residuos, de 0.1 a 10; 3 por omisión.",
                ),
            ),
            (
                "level",
                n(
                    "With \"prediction\", the prediction interval's level in percent from 50 to 99.99; 95 by default.",
                    "Con \"prediction\", el nivel del intervalo de predicción en porcentaje de 50 a 99.99; 95 por omisión.",
                ),
            ),
        ],
        "stat.control-charts.acceptance" => vec![
            (
                "columns",
                numeric_columns(
                    "one column of values in time order; with \"rows\", the columns that together hold one subgroup per row",
                    "una columna de valores en orden de tiempo; con \"rows\", las columnas que juntas tienen un subgrupo por fila",
                ),
            ),
            ("layout", subgroup_layout()),
            (
                "subgroup",
                n(
                    "With \"column\": the subgroup size ({\"kind\": \"number\", \"value\": n}, 1 for individual values, the default) or a column of subgroup IDs ({\"kind\": \"column\", \"column\": i}).",
                    "Con \"column\": el tamaño del subgrupo ({\"kind\": \"number\", \"value\": n}, 1 para valores individuales, por omisión) o una columna de identificadores de subgrupo ({\"kind\": \"column\", \"column\": i}).",
                ),
            ),
            ("lsl", n("The lower specification limit, or null.", "El límite inferior de especificación, o null.")),
            ("usl", n("The upper specification limit, or null.", "El límite superior de especificación, o null.")),
            (
                "sigma",
                n(
                    "The process's standard deviation σ if known, above 0, or null (the default) to estimate it: within subgroups, or by the average moving range for individual values.",
                    "La desviación estándar σ del proceso si se conoce, mayor que 0, o null (por omisión) para estimarla: dentro de subgrupos, o por el rango móvil promedio para valores individuales.",
                ),
            ),
            (
                "sigmaMethod",
                n(
                    "How σ is estimated within subgroups: \"pooled\" (the default), \"sbar\" or \"rbar\"; individual values always take the average moving range.",
                    "Cómo se estima σ dentro de subgrupos: \"pooled\" (por omisión), \"sbar\" o \"rbar\"; los valores individuales siempre usan el rango móvil promedio.",
                ),
            ),
            (
                "p1",
                n(
                    "The acceptable fraction beyond a limit p₁, in percent, 0.0001 to 49.9; 0.1 by default. It sets the acceptable process levels USL − z(p₁)σ and LSL + z(p₁)σ.",
                    "La fracción aceptable fuera de un límite p₁, en porcentaje, de 0.0001 a 49.9; 0.1 por omisión. Fija los niveles aceptables del proceso USL − z(p₁)σ y LSL + z(p₁)σ.",
                ),
            ),
            (
                "alpha",
                n(
                    "The risk of a signal when the mean is at an acceptable level, from 0 to 0.5; 0.05 by default.",
                    "El riesgo de una señal cuando la media está en un nivel aceptable, de 0 a 0.5; 0.05 por omisión.",
                ),
            ),
            (
                "p2",
                n(
                    "The rejectable fraction beyond a limit p₂, in percent, above p₁; null (the default) for none. With it, the subgroup size that meets both risks.",
                    "La fracción rechazable fuera de un límite p₂, en porcentaje, mayor que p₁; null (por omisión) para ninguna. Con ella, el tamaño de subgrupo que cumple ambos riesgos.",
                ),
            ),
            (
                "beta",
                n(
                    "The risk of missing a mean at a rejectable level, from 0 to 0.5; 0.1 by default.",
                    "El riesgo de no detectar una media en un nivel rechazable, de 0 a 0.5; 0.1 por omisión.",
                ),
            ),
        ],
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => {
            let parts = id == "stat.dominant-cause.components-search";
            vec![
                (
                    "stage",
                    n(
                        "The column of each run's stage: 1 for the first stage (the best and worst units, or the best and marginal settings, run again and again; 2 to 10 runs, usually 3), 2 for each swap, 3 for a capping run.",
                        "La columna de la etapa de cada corrida: 1 para la primera etapa (las unidades mejor y peor, o los ajustes mejores y marginales, corridos una y otra vez; de 2 a 10 corridas, normalmente 3), 2 para cada intercambio, 3 para una corrida de confirmación.",
                    ),
                ),
                if parts {
                    (
                        "name",
                        n(
                            "The column naming the part swapped in each run of stage 2 or 3 (several parts joined with +, a comma, a semicolon or &, as in a capping run).",
                            "La columna que nombra la pieza intercambiada en cada corrida de la etapa 2 o 3 (varias piezas unidas con +, una coma, un punto y coma o &, como en una corrida de confirmación).",
                        ),
                    )
                } else {
                    (
                        "name",
                        n(
                            "The column naming the setting swapped in each run of stage 2 or 3 (several settings joined with +, a comma, a semicolon or &, as in a capping run).",
                            "La columna que nombra el ajuste intercambiado en cada corrida de la etapa 2 o 3 (varios ajustes unidos con +, una coma, un punto y coma o &, como en una corrida de confirmación).",
                        ),
                    )
                },
                (
                    "best",
                    n(
                        "The numeric column of the result of the best unit or settings (with the swapped part or setting from the worst).",
                        "La columna numérica del resultado de la unidad o los ajustes mejores (con la pieza o el ajuste intercambiado de los peores).",
                    ),
                ),
                (
                    "worst",
                    n(
                        "The numeric column of the result of the worst unit or marginal settings (with the swapped part or setting from the best).",
                        "La columna numérica del resultado de la unidad peor o los ajustes marginales (con la pieza o el ajuste intercambiado de los mejores).",
                    ),
                ),
            ]
        }
        "stat.dominant-cause.concentration" => vec![
            (
                "layout",
                n(
                    "\"zones\" (each defect's zone named in a column) or \"grid\" (each defect's x and y position, counted on a grid of equal cells).",
                    "\"zones\" (la zona de cada defecto nombrada en una columna) o \"grid\" (la posición x e y de cada defecto, contada en una cuadrícula de celdas iguales).",
                ),
            ),
            (
                "zones",
                n("With \"zones\", the column naming each defect's zone.", "Con \"zones\", la columna que nombra la zona de cada defecto."),
            ),
            (
                "x",
                n(
                    "With \"grid\", the numeric column of each defect's x position.",
                    "Con \"grid\", la columna numérica de la posición x de cada defecto.",
                ),
            ),
            (
                "y",
                n(
                    "With \"grid\", the numeric column of each defect's y position.",
                    "Con \"grid\", la columna numérica de la posición y de cada defecto.",
                ),
            ),
            (
                "counts",
                n(
                    "The numeric column of how many defects each row stands for, or null for one defect a row.",
                    "La columna numérica de cuántos defectos representa cada fila, o null para un defecto por fila.",
                ),
            ),
            (
                "areas",
                n(
                    "With \"zones\", the numeric column of each zone's area (the same on every row of the zone that gives one), or null when the zones are the same size.",
                    "Con \"zones\", la columna numérica del área de cada zona (la misma en cada fila de la zona que la dé), o null cuando las zonas son del mismo tamaño.",
                ),
            ),
            (
                "columns",
                n(
                    "With \"grid\", the grid's columns across, 1 to 100.",
                    "Con \"grid\", las columnas de la cuadrícula a lo ancho, de 1 a 100.",
                ),
            ),
            ("rows", n("With \"grid\", the grid's rows up, 1 to 100.", "Con \"grid\", las filas de la cuadrícula a lo alto, de 1 a 100.")),
            (
                "xFrom",
                n(
                    "The part's left edge, or null to take the data's range (with \"xTo\").",
                    "El borde izquierdo de la pieza, o null para tomar el rango de los datos (con \"xTo\").",
                ),
            ),
            ("xTo", n("The part's right edge, or null.", "El borde derecho de la pieza, o null.")),
            (
                "yFrom",
                n(
                    "The part's bottom edge, or null to take the data's range (with \"yTo\").",
                    "El borde inferior de la pieza, o null para tomar el rango de los datos (con \"yTo\").",
                ),
            ),
            ("yTo", n("The part's top edge, or null.", "El borde superior de la pieza, o null.")),
            (
                "seed",
                n(
                    "The seed of the simulated p-value, used when the expected counts are small and the exact one would take too long.",
                    "La semilla del valor p simulado, usado cuando los conteos esperados son pequeños y el exacto tardaría demasiado.",
                ),
            ),
            ("simulations", n("How many simulated layouts, 100 to 1,000,000.", "Cuántas distribuciones simuladas, de 100 a 1,000,000.")),
        ],
        "stat.dominant-cause.end-count" => vec![
            (
                "first",
                n(
                    "The first group's numeric column; null with \"samples\".",
                    "La columna numérica del primer grupo; null con \"samples\".",
                ),
            ),
            (
                "second",
                n(
                    "The second group's numeric column; null with \"samples\".",
                    "La columna numérica del segundo grupo; null con \"samples\".",
                ),
            ),
            (
                "samples",
                n(
                    "Both groups in one numeric column, told apart by \"groups\", in place of \"first\" and \"second\"; null otherwise.",
                    "Ambos grupos en una columna numérica, distinguidos por \"groups\", en lugar de \"first\" y \"second\"; null si no.",
                ),
            ),
            (
                "groups",
                n(
                    "With \"samples\": the column of exactly two groups (text or numbers), the first in sorted order taken as the first group; null otherwise.",
                    "Con \"samples\": la columna de exactamente dos grupos (texto o números), el primero en orden tomado como primer grupo; null si no.",
                ),
            ),
        ],
        "stat.dominant-cause.b-vs-c" => vec![
            (
                "better",
                n(
                    "The numeric column of the units made the better way (B), usually 3.",
                    "La columna numérica de las unidades hechas de la forma mejor (B), normalmente 3.",
                ),
            ),
            (
                "current",
                n(
                    "The numeric column of the units made the current way (C), usually 3.",
                    "La columna numérica de las unidades hechas de la forma actual (C), normalmente 3.",
                ),
            ),
            (
                "direction",
                n(
                    "\"higher\" (the default) when a higher value is better, \"lower\" when a lower one is.",
                    "\"higher\" (por omisión) cuando un valor más alto es mejor, \"lower\" cuando lo es uno más bajo.",
                ),
            ),
        ],
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => vec![
            (
                "columns",
                numeric_columns(
                    "the characteristics (or, for product/process search, the process parameters) to compare, one row per unit",
                    "las características (o, en la búsqueda de producto/proceso, los parámetros del proceso) a comparar, una fila por unidad",
                ),
            ),
            (
                "status",
                n(
                    "The column with two values that marks each unit good or bad; rows without one are left out.",
                    "La columna con dos valores que marca cada unidad como buena o mala; las filas sin valor se omiten.",
                ),
            ),
            (
                "good",
                n(
                    "The status column's value that means good, as written there (capitals and spaces at the ends do not matter); the other value means bad.",
                    "El valor de la columna de estado que significa bueno, como está escrito ahí (no importan las mayúsculas ni los espacios en los extremos); el otro valor significa malo.",
                ),
            ),
        ],
        // P10: the Assistant's report cards.
        id if id.starts_with("assistant.") => {
            let commands = statlab_data::assistant::commands_of(id).unwrap_or_default().iter().map(|command| format!("\"{command}\""));
            let commands = commands.collect::<Vec<_>>().join(", ");
            let mut notes = vec![(
                "analysis",
                Text {
                    en: format!(
                        "The analysis whose data the card checks, as a step of its own: {{ \"command\", \"settings\" }}, with the same settings as the step before it. The command is one of {commands}."
                    ),
                    es: format!(
                        "El análisis cuyos datos revisa la boleta, como un paso propio: {{ \"command\", \"settings\" }}, con los mismos ajustes que el paso anterior. El comando es uno de {commands}."
                    ),
                },
            )];
            if matches!(id, "assistant.tests" | "assistant.doe") {
                notes.push((
                    "difference",
                    n(
                        "The smallest difference that would matter to the person, in the data's units (a share, such as 0.05, for proportions), so the card says how likely these data were to notice it; null (the default) leaves that out. Ask for it; never make it up.",
                        "La diferencia más chica que le importaría a la persona, en las unidades de los datos (una proporción, como 0.05, para proporciones), para que la boleta diga qué tan probable era que estos datos la notaran; null (por omisión) la omite. Pregúntala; nunca la inventes.",
                    ),
                ));
            }
            if matches!(id, "assistant.tests" | "assistant.regression" | "assistant.capability") {
                notes.push((
                    "inOrder",
                    n(
                        "true if the rows are in the order the values were taken, so the card checks that nothing drifted; true by default for capability, false for the others.",
                        "true si las filas están en el orden en que se tomaron los valores, para que la boleta revise que nada se movió; true por omisión para la capacidad, false para los demás.",
                    ),
                ));
            }
            notes
        }
        // P9: Winters' method.
        "stat.time-series.winters" => vec![
            (
                "column",
                n(
                    "The series, one value a row in time order; empty rows may follow its last value, but not come before it.",
                    "La serie, un valor por fila en orden de tiempo; puede haber filas vacías después de su último valor, pero no antes.",
                ),
            ),
            (
                "length",
                n(
                    "The seasonal length: periods in one cycle (12 for months in a year, 4 for quarters).",
                    "La longitud estacional: periodos en un ciclo (12 para meses de un año, 4 para trimestres).",
                ),
            ),
            (
                "model",
                n(
                    "\"multiplicative\" (the default): the seasonal swings grow with the level, every value above 0; \"additive\": they keep the same size.",
                    "\"multiplicative\" (por omisión): las oscilaciones estacionales crecen con el nivel, todos los valores mayores que 0; \"additive\": conservan su tamaño.",
                ),
            ),
            ("level", n("The level's weight, from 0 to 1; 0.2 by default.", "La ponderación del nivel, de 0 a 1; 0.2 por omisión.")),
            ("trend", n("The trend's weight, from 0 to 1; 0.2 by default.", "La ponderación de la tendencia, de 0 a 1; 0.2 por omisión.")),
            ("seasonal", n("The seasonal weight, from 0 to 1; 0.2 by default.", "La ponderación estacional, de 0 a 1; 0.2 por omisión.")),
            (
                "optimize",
                n(
                    "true to search for the three weights with the least squared one-step errors instead of taking those given; false by default.",
                    "true para buscar las tres ponderaciones con los menores errores cuadrados a un paso en lugar de tomar las dadas; false por omisión.",
                ),
            ),
            (
                "forecasts",
                n(
                    "How many periods to forecast, up to 10,000; 0 by default.",
                    "Cuántos periodos pronosticar, hasta 10,000; 0 por omisión.",
                ),
            ),
            (
                "origin",
                n(
                    "The row the forecasts start from, or null (the default) for the last value; an earlier row lets the later values check the forecasts.",
                    "La fila desde la que empiezan los pronósticos, o null (por omisión) para el último valor; una fila anterior deja que los valores posteriores pongan a prueba los pronósticos.",
                ),
            ),
            (
                "confidence",
                n(
                    "The confidence level of the prediction limits, in percent; 95 by default.",
                    "El nivel de confianza de los límites de predicción, en porcentaje; 95 por omisión.",
                ),
            ),
        ],
        _ => Vec::new(),
    }
}

/// The capability analyses beyond the normal and the Box-Cox transformation (P8d).
fn capability_more_notes(id: &str) -> Notes {
    let analysis = id.rsplit('.').next().unwrap_or_default();
    let limit = |en: &str, es: &str| n(en, es);
    let mut fields = Vec::new();
    match analysis {
        "between-within" | "batch" => {
            fields.push((
                "layout",
                n(
                    "\"column\": one column holds the data, in subgroups (batches); \"rows\": one subgroup per row, across 2 or more columns.",
                    "\"column\": una columna tiene los datos, en subgrupos (lotes); \"rows\": un subgrupo por fila, a lo largo de 2 o más columnas.",
                ),
            ));
            fields.push((
                "columns",
                n(
                    "One numeric column (with \"rows\", the columns of each subgroup).",
                    "Una columna numérica (con \"rows\", las columnas de cada subgrupo).",
                ),
            ));
            fields.push((
                "subgroup",
                n(
                    "{ \"kind\": \"number\", \"value\": n } for subgroups of n consecutive values (2 or more); { \"kind\": \"column\", \"column\": name } for a column of subgroup or batch IDs. Ignored with \"rows\".",
                    "{ \"kind\": \"number\", \"value\": n } para subgrupos de n valores seguidos (2 o más); { \"kind\": \"column\", \"column\": nombre } para una columna de identificadores de subgrupo o lote. No se usa con \"rows\".",
                ),
            ));
        }
        "binomial" | "poisson" => {
            let (en, es) = if analysis == "binomial" {
                ("One numeric column of defectives, one sample a row.", "Una columna numérica de defectuosos, una muestra por fila.")
            } else {
                ("One numeric column of defects, one sample a row.", "Una columna numérica de defectos, una muestra por fila.")
            };
            fields.push(("columns", n(en, es)));
            fields.push((
                "size",
                n(
                    "Each sample's size (units inspected for Poisson): { \"kind\": \"number\", \"value\": n } for the same size every time (a whole number of 1 or more for binomial, above 0 for Poisson), or { \"kind\": \"column\", \"column\": name } for a column of sizes apart from the counts.",
                    "El tamaño de cada muestra (unidades inspeccionadas para Poisson): { \"kind\": \"number\", \"value\": n } para el mismo tamaño siempre (un entero de 1 o más para binomial, mayor que 0 para Poisson), o { \"kind\": \"column\", \"column\": nombre } para una columna de tamaños distinta de los conteos.",
                ),
            ));
        }
        _ => fields.push(("columns", numeric_columns("one column", "una columna"))),
    }
    if !matches!(analysis, "binomial" | "poisson") {
        let optional = if analysis == "box-cox" { (" (optional)", " (opcional)") } else { ("", "") };
        fields.push((
            "lsl",
            limit(
                &format!("The lower specification limit{}, or null.", optional.0),
                &format!("El límite inferior de especificación{}, o null.", optional.1),
            ),
        ));
        fields.push((
            "usl",
            limit(
                &format!("The upper specification limit{}, or null.", optional.0),
                &format!("El límite superior de especificación{}, o null.", optional.1),
            ),
        ));
    }
    match analysis {
        "nonnormal" => fields.push((
            "distribution",
            n(
                "The distribution fitted by maximum likelihood: \"lognormal\" (the default), \"weibull\", \"gamma\", \"exponential\", \"smallest-extreme\" or \"largest-extreme\".",
                "La distribución ajustada por máxima verosimilitud: \"lognormal\" (por omisión), \"weibull\", \"gamma\", \"exponential\", \"smallest-extreme\" o \"largest-extreme\".",
            ),
        )),
        "box-cox" => {
            fields.push((
                "lambdaChoice",
                n(
                    "Which λ transforms the data: \"optimal\" (the best by maximum likelihood), \"rounded\" (the default: the best rounded to 0, ±0.5, ±1, ±2 or ±3 when that lies in its 95% interval) or \"given\".",
                    "Qué λ transforma los datos: \"optimal\" (la mejor por máxima verosimilitud), \"rounded\" (por omisión: la mejor redondeada a 0, ±0.5, ±1, ±2 o ±3 cuando cae en su intervalo de 95%) o \"given\".",
                ),
            ));
            fields.push(("lambda", n("With \"given\", the λ to use, from −5 to 5; else null.", "Con \"given\", la λ por usar, de −5 a 5; si no, null.")));
        }
        "between-within" => {
            fields.push((
                "method",
                n(
                    "The standard deviation within subgroups: \"pooled\" (the default), \"rbar\" or \"sbar\".",
                    "La desviación estándar dentro de los subgrupos: \"pooled\" (por omisión), \"rbar\" o \"sbar\".",
                ),
            ));
            fields.push((
                "unbiased",
                n("Whether the pooled standard deviation is divided by c4; true by default.", "Si la desviación estándar combinada se divide entre c4; true por omisión."),
            ));
        }
        _ => {}
    }
    if matches!(analysis, "nonparametric" | "binomial" | "poisson") {
        fields.push((
            "confidence",
            n(
                "The confidence level in percent, 50 to 99.99; 95 by default.",
                "El nivel de confianza en porcentaje, de 50 a 99.99; 95 por omisión.",
            ),
        ));
    }
    if analysis == "poisson" {
        fields.push((
            "opportunities",
            n(
                "Opportunities for a defect on each unit, above 0, for defects per million opportunities; null (the default) to skip them.",
                "Oportunidades de defecto en cada unidad, mayor que 0, para defectos por millón de oportunidades; null (por omisión) para omitirlos.",
            ),
        ));
    }
    fields
}

/// A command's note for a setting.
pub fn note(id: &str, key: &str) -> Option<Text> {
    notes(id).into_iter().find(|(known, _)| *known == key).map(|(_, text)| text)
}

// ---- Rules beyond the shapes ----

fn subgroup_rules() -> Text {
    n(
        "Subgroups have at least 2 values each; \"rows\" needs 2 or more columns. A known sigma is positive.",
        "Los subgrupos tienen al menos 2 valores; \"rows\" necesita 2 o más columnas. Una sigma conocida es positiva.",
    )
}
fn individuals_rules() -> Text {
    n("The layout is \"column\". A known sigma is positive.", "La disposición es \"column\". Una sigma conocida es positiva.")
}
fn proportion_rules() -> Text {
    n(
        "The layout is \"column\"; subgroup sizes are whole numbers, 1 or more; a known mean is a proportion between 0 and 1.",
        "La disposición es \"column\"; los tamaños de subgrupo son enteros, 1 o más; una media conocida es una proporción entre 0 y 1.",
    )
}
fn subgrouped_values_rules() -> Text {
    n(
        "Subgroup sizes are whole numbers, 1 or more; \"rows\" needs 2 or more columns.",
        "Los tamaños de subgrupo son enteros, 1 o más; \"rows\" necesita 2 o más columnas.",
    )
}
fn capability_rules() -> Text {
    n(
        "Give \"lsl\", \"usl\" or both, the lower one smaller. With \"column\", one column and a whole subgroup size, 1 or more; with \"rows\", 2 or more columns. A known sigma is positive.",
        "Da \"lsl\", \"usl\" o ambos, el inferior menor. Con \"column\", una columna y un tamaño de subgrupo entero, 1 o más; con \"rows\", 2 o más columnas. Una sigma conocida es positiva.",
    )
}

/// `RULES[id]`: the rules a command with checks beyond its shape keeps (`commands.ts`, `valid`).
pub fn rules(id: &str) -> Option<Text> {
    Some(match id {
        "graph.distribution" => n(
            "Each distribution’s parameters are within their ranges (see “Distributions”). A shaded area goes with a single distribution: by \"x\", one value, or two in increasing order for \"both\" and \"middle\"; by \"probability\", one value between 0 and 1.",
            "Los parámetros de cada distribución están dentro de sus rangos (ver “Distribuciones”). Un área sombreada va con una sola distribución: por \"x\", un valor, o dos en orden creciente para \"both\" y \"middle\"; por \"probability\", un valor entre 0 y 1.",
        ),
        "stat.basic.one-z" | "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" => means_rules(),
        "stat.basic.one-proportion"
        | "stat.basic.two-proportions"
        | "stat.basic.one-poisson"
        | "stat.basic.two-poisson"
        | "stat.basic.one-variance"
        | "stat.basic.two-variances" => basic_rules(),
        "stat.basic.poisson-fit" => n(
            "The frequency column is not the column of counts, and a historical mean is above 0.",
            "La columna de frecuencias no es la de conteos, y una media histórica es mayor que 0.",
        ),
        "stat.anova.one-way" => n(
            "With \"factor\", one response column that is not the factor; without it, two or more columns. Tukey and Fisher go with equal variances, Games-Howell without; each comparison at most once.",
            "Con \"factor\", una columna de respuesta que no sea el factor; sin él, dos o más columnas. Tukey y Fisher van con varianzas iguales, Games-Howell sin ellas; cada comparación una vez como máximo.",
        ),
        "stat.anova.equal-variances" => n(
            "With \"factor\", one response column that is not the factor; without it, two or more columns.",
            "Con \"factor\", una columna de respuesta que no sea el factor; sin él, dos o más columnas.",
        ),
        "stat.anova.main-effects" | "stat.anova.interaction" => n(
            "The factors are different columns, and none of them is a response.",
            "Los factores son columnas distintas, y ninguno es una respuesta.",
        ),
        "stat.tables.cross-tabulation" => n(
            "The row, column and frequency columns are all different.",
            "Las columnas de filas, de columnas y de frecuencias son todas distintas.",
        ),
        "stat.tables.tabulated" => n(
            "The row, column and layer columns are all different, a layer goes only with a column variable, and each statistic is given once.",
            "Las columnas de filas, de columnas y de capas son todas distintas, una capa va solo con una variable de columnas, y cada estadístico se da una vez.",
        ),
        "graph.advanced.heatmap" => n(
            "The row, column and value columns are all different. \"diverging\" needs \"center\", and \"low\" is below \"high\" when both are given.",
            "Las columnas de filas, de columnas y de valores son todas distintas. \"diverging\" necesita \"center\", y \"low\" es menor que \"high\" cuando se dan los dos.",
        ),
        "graph.builder" => n(
            "A column has one role. \"scatter\" needs numbers for \"x\", \"bar\", \"means\" and \"map\" need \"x\", and \"map\" \"color\" too. \"overlay\" with several \"ys\" takes no \"color\". A filter gives \"levels\" or a range, not both.",
            "Una columna tiene un solo papel. \"scatter\" necesita números en \"x\"; \"bar\", \"means\" y \"map\" necesitan \"x\", y \"map\" también \"color\". \"overlay\" con varias \"ys\" no lleva \"color\". Un filtro da \"levels\" o un rango, no ambos.",
        ),
        "stat.tables.chi-square-fit" => n(
            "\"specific\" and \"historical\" need \"proportions\", a column other than \"column\"; \"names\" goes only with summarized counts and is neither of them. Specific proportions add up to 1.",
            "\"specific\" e \"historical\" necesitan \"proportions\", una columna distinta de \"column\"; \"names\" va solo con conteos resumidos y no es ninguna de las dos. Las proporciones específicas suman 1.",
        ),
        "stat.anova.means" => n(
            "\"normal\" needs \"factor\", not the response, and \"factor2\", if given, is neither; \"binomial\" needs \"size\"; \"binomial\" and \"poisson\" take no factor.",
            "\"normal\" necesita \"factor\", que no sea la respuesta, y \"factor2\", si se da, no es ninguna de las dos; \"binomial\" necesita \"size\"; \"binomial\" y \"poisson\" no llevan factor.",
        ),
        "stat.equivalence.one-sample" | "stat.equivalence.two-sample" | "stat.equivalence.paired" | "stat.equivalence.crossover" => n(
            "The data come from columns or from \"summary\", not both, and the columns are different. \"between\" needs both limits, the lower below the upper; \"greater\" the lower and \"less\" the upper. A ratio's limits are above 0, and multiples of the target need a target above 0. A crossover's test level is one of the treatment column's values.",
            "Los datos vienen de columnas o de \"summary\", no de ambos, y las columnas son distintas. \"between\" necesita ambos límites, el inferior debajo del superior; \"greater\" el inferior y \"less\" el superior. Los límites de un cociente son mayores que 0, y los múltiplos del objetivo necesitan un objetivo mayor que 0. El nivel de prueba de un diseño cruzado es uno de los valores de la columna de tratamientos.",
        ),
        "stat.power.estimation" => n(
            "Margins or sizes is given, and the other is []. A proportion's planning value is between 0 and 1; sizes start at 2 for a mean with σ estimated, a standard deviation or a variance.",
            "Se dan márgenes o tamaños, y el otro es []. El valor de planeación de una proporción está entre 0 y 1; los tamaños empiezan en 2 para una media con σ estimada, una desviación estándar o una varianza.",
        ),
        "stat.power.tolerance-intervals" => n(
            "Targets or sizes is given, and the other is []. The coverage is between 0 and 100, each target above it and below 100, and the probability above 0 and below the confidence level.",
            "Se dan porcentajes máximos o tamaños, y el otro es []. La cobertura está entre 0 y 100, cada porcentaje máximo encima de ella y debajo de 100, y la probabilidad mayor que 0 y menor que el nivel de confianza.",
        ),
        "stat.power.factorial" | "stat.power.plackett-burman" => n(
            "Exactly two of the replicates, the effects and the power values are given, and the third is []. The design exists: a factorial's corner points are 2^k or one of its fractions' runs and the order is at most its factors; a Plackett-Burman design has more runs than factors.",
            "Se dan exactamente dos de las réplicas, los efectos y los valores de potencia, y el tercero es []. El diseño existe: los puntos de esquina de un factorial son 2^k o las corridas de una de sus fracciones y el orden es a lo sumo sus factores; un diseño de Plackett-Burman tiene más corridas que factores.",
        ),
        id if id.starts_with("stat.power.") => n(
            "Exactly two of the sizes, the effects and the power values are given, and the third is []; StatLab finds it for each pair.",
            "Se dan exactamente dos de los tamaños, los efectos y los valores de potencia, y el tercero es []; StatLab lo encuentra para cada par.",
        ),
        "stat.nonparametrics.mann-whitney" => n("The two samples are different columns.", "Las dos muestras son columnas distintas."),
        "stat.resampling.bootstrap-two" | "stat.resampling.randomization" => {
            n("The two samples are different columns.", "Las dos muestras son columnas distintas.")
        }
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" => {
            n("The response and the factor are different columns.", "La respuesta y el factor son columnas distintas.")
        }
        "stat.nonparametrics.friedman" => n(
            "The response, the treatment and the block are three different columns.",
            "La respuesta, el tratamiento y el bloque son tres columnas distintas.",
        ),
        "graph.interval" => n("With \"ci\" bars, the level is from 50 to 99.9.", "Con barras \"ci\", el nivel va de 50 a 99.9."),
        "graph.bar" => n(
            "\"counts\" takes one or two category columns and no variables; \"function\" and \"table\" take variables, and several variables go with one category column at most. Percents only of values that add up (counts, tables, or the \"sum\", \"count\" or \"missing\" statistic); \"category\" percents need two levels: two category columns, or several variables.",
            "\"counts\" lleva una o dos columnas de categorías y ninguna variable; \"function\" y \"table\" llevan variables, y varias variables van con una columna de categorías como máximo. Porcentajes solo de valores que se suman (conteos, tablas o las estadísticas \"sum\", \"count\" o \"missing\"); los porcentajes \"category\" necesitan dos niveles: dos columnas de categorías o varias variables.",
        ),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => n(
            "\"z\", \"y\" and \"x\" are three different columns; at least 3 rows have all three, with at least 2 values of X and 2 of Y.",
            "\"z\", \"y\" y \"x\" son tres columnas distintas; al menos 3 filas tienen las tres, con al menos 2 valores de X y 2 de Y.",
        ),
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => n(
            "Each column is given once, \"group\" is not one of them, \"flipped\" names some of \"columns\", and \"top\" goes with a \"group\".",
            "Cada columna se da una sola vez, \"group\" no es una de ellas, \"flipped\" nombra algunas de \"columns\" y \"top\" va con un \"group\".",
        ),
        "graph.advanced.binned-scatterplot" => n(
            "\"x\" and \"y\" are different columns with at least 2 rows that have both. \"count\" needs both numbers of bins, and \"width\" both widths, above 0 and wide enough for at most 100 bins along an axis.",
            "\"x\" y \"y\" son columnas distintas con al menos 2 filas que tienen las dos. \"count\" necesita los dos números de celdas, y \"width\" los dos anchos, mayores que 0 y suficientes para como máximo 100 celdas por eje.",
        ),
        "graph.advanced.wafer" => n(
            "\"x\", \"y\", \"value\" and \"wafer\" are different columns; the positions are in mm from the wafer's center and at least 3 rows have a position and a value. \"diverging\" needs a \"target\", and the diameter holds every site and is more than twice \"exclusion\".",
            "\"x\", \"y\", \"value\" y \"wafer\" son columnas distintas; las posiciones van en mm desde el centro de la oblea y al menos 3 filas tienen posición y valor. \"diverging\" necesita un \"target\", y el diámetro contiene todos los sitios y es más del doble de \"exclusion\".",
        ),
        "graph.pie" => n(
            "\"table\" pies need the \"categories\" column, and \"counts\" pies take none. \"combine\" is between 0 and 100.",
            "Los pasteles \"table\" necesitan la columna \"categories\" y los \"counts\" no llevan ninguna. \"combine\" está entre 0 y 100.",
        ),
        "stat.control-charts.subgroups.xbar-r"
        | "stat.control-charts.subgroups.xbar-s"
        | "stat.control-charts.subgroups.xbar"
        | "stat.control-charts.subgroups.r"
        | "stat.control-charts.subgroups.s" => subgroup_rules(),
        "stat.control-charts.individuals.i-mr" | "stat.control-charts.individuals.i" | "stat.control-charts.individuals.mr" => {
            individuals_rules()
        }
        "stat.control-charts.attributes.p" | "stat.control-charts.attributes.np" => proportion_rules(),
        "stat.control-charts.attributes.laney-p" | "stat.control-charts.attributes.laney-u" => n(
            "One column of counts with sizes above 0 (a number or a column apart from the counts); at least two subgroups with a count and a size, no count above its size on a Laney P′ chart, and at least one defective or defect; a given p̄ is between 0 and 1, a given ū and σ_z above 0.",
            "Una columna de conteos con tamaños mayores que 0 (un número o una columna distinta de los conteos); al menos dos subgrupos con conteo y tamaño, ningún conteo mayor que su tamaño en una gráfica P′ de Laney, y al menos una defectuosa o un defecto; p̄ dada está entre 0 y 1, ū y σ_z dadas son mayores que 0.",
        ),
        "stat.quality.capability.nonnormal" | "stat.quality.capability.nonparametric" => n(
            "Give \"lsl\", \"usl\" or both, the lower one smaller. The nonnormal fits need values above 0 (but the extreme value distributions).",
            "Da \"lsl\", \"usl\" o ambos, el inferior menor. Los ajustes no normales necesitan valores mayores que 0 (salvo las distribuciones de valor extremo).",
        ),
        "stat.quality.box-cox" => n(
            "Values above 0, at least 2 of them not all equal; limits, if given, above 0 with the lower one smaller; with \"given\", a λ from −5 to 5.",
            "Valores mayores que 0, al menos 2 y no todos iguales; límites, si se dan, mayores que 0 con el inferior menor; con \"given\", una λ de −5 a 5.",
        ),
        "stat.quality.capability.between-within" | "stat.quality.capability.batch" => n(
            "Give \"lsl\", \"usl\" or both, the lower one smaller. With \"column\", one column and a whole subgroup size of at least 2 or an ID column apart from it; with \"rows\", 2 or more columns. At least two subgroups, and some of two or more values.",
            "Da \"lsl\", \"usl\" o ambos, el inferior menor. Con \"column\", una columna y un tamaño de subgrupo entero de al menos 2 o una columna de identificadores distinta; con \"rows\", 2 o más columnas. Al menos dos subgrupos, y algunos de dos o más valores.",
        ),
        "stat.quality.gage.vda-5" => n(
            "At least one component of the measurement system, or readings of a reference with its value; both limits with the lower one smaller, or a tolerance above 0; each expanded uncertainty's k above 0.",
            "Al menos un componente del sistema de medición, o lecturas de un patrón con su valor; ambos límites con el inferior menor, o una tolerancia mayor que 0; el k de cada incertidumbre expandida mayor que 0.",
        ),
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" => n(
            "At least 3 values after the differences, not all the same, with no gap inside the series; at most 100,000 values.",
            "Al menos 3 valores después de las diferencias, no todos iguales, sin huecos dentro de la serie; como máximo 100,000 valores.",
        ),
        "stat.time-series.cross-correlation" => n(
            "Two different columns of the same length once the empty cells at their ends are left out, each with at least 3 values after the differences, not all the same, and no gap inside.",
            "Dos columnas distintas del mismo largo una vez quitadas las celdas vacías de sus extremos, cada una con al menos 3 valores después de las diferencias, no todos iguales, y sin huecos intermedios.",
        ),
        "stat.time-series.moving-average" => n(
            "A value in every period up to the last, more of them than the length; an origin from the length to the last period.",
            "Un valor en cada periodo hasta el último, más que la longitud; un origen desde la longitud hasta el último periodo.",
        ),
        "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => n(
            "A value in every period up to the last, at least 3 (4 for double smoothing); given weights above 0; optimal weights need values that are not all equal (not on one straight line for double smoothing).",
            "Un valor en cada periodo hasta el último, al menos 3 (4 para la suavización doble); ponderaciones dadas mayores que 0; las ponderaciones óptimas necesitan valores no todos iguales (que no estén sobre una recta para la suavización doble).",
        ),
        "stat.dominant-cause.pre-control" => n(
            "Give \"lsl\", \"usl\" or both, the lower one smaller and no target with both; an upper limit alone above the target (0 if null); a lower limit alone with a target above it. At least one reading.",
            "Da \"lsl\", \"usl\" o ambos, el inferior menor y sin objetivo con ambos; un límite superior solo mayor que el objetivo (0 si es null); un límite inferior solo con un objetivo mayor. Al menos una lectura.",
        ),
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => n(
            "At least 3 values before the origin (4 for the quadratic and the S-curve); exponential growth and the S-curve need every value above 0.",
            "Al menos 3 valores antes del origen (4 para la cuadrática y la curva S); el crecimiento exponencial y la curva S necesitan todos los valores mayores que 0.",
        ),
        "stat.time-series.decomposition" => n(
            "At least two full seasons with no missing value before the origin; the multiplicative model needs every value above 0; \"first\" from 1 to \"length\".",
            "Al menos dos estaciones completas sin valores faltantes antes del origen; el modelo multiplicativo necesita todos los valores mayores que 0; \"first\" de 1 a \"length\".",
        ),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" | "stat.multivariate.cluster-variables" => n(
            "2 to 50 different columns (the labels not among them) and at least 2 rows with a value in each; standardizing or Pearson distance needs every column to vary, and so do variables; a similarity level when the partition is by one, and no more clusters than items.",
            "De 2 a 50 columnas distintas (las etiquetas no entre ellas) y al menos 2 filas con un valor en cada una; estandarizar o la distancia de Pearson necesitan que cada columna varíe, igual que las variables; un nivel de similitud si la partición es por uno, y no más conglomerados que elementos.",
        ),
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => n(
            "2 to 50 different columns, each with some spread, and at least two rows with a value in all of them; \"components\" no more than the columns.",
            "De 2 a 50 columnas distintas, cada una con algo de dispersión, y al menos dos filas con un valor en todas; \"components\" no más que las columnas.",
        ),
        "stat.multivariate.item" => n(
            "2 to 50 different item columns, each with some spread, and at least two rows with a value in all of them; items that cancel each other out are refused.",
            "De 2 a 50 columnas de ítems distintas, cada una con algo de dispersión, y al menos dos filas con un valor en todas; se rechazan los ítems que se anulan entre sí.",
        ),
        "stat.quality.oee" => n(
            "With \"columns\", the planned time, total and good counts as columns and the ideal cycle time as a column or \"cycleValue\"; with \"numbers\", those numbers and \"cycleValue\". Downtime or its breakdowns and setups, not both. Each row: planned time above 0, downtime below it, a cycle time and total above 0, good from 0 to the total.",
            "Con \"columns\", el tiempo planificado y las cantidades total y buena como columnas y el tiempo de ciclo ideal como columna o \"cycleValue\"; con \"numbers\", esos números y \"cycleValue\". El tiempo de paro o sus averías y preparaciones, no ambos. Cada fila: tiempo planificado mayor que 0, paro menor que él, tiempo de ciclo y total mayores que 0, buenas de 0 al total.",
        ),
        "stat.quality.multi-vari" | "stat.quality.variability" => n(
            "1 to 4 factor columns, none of them the response nor given twice; at least one row with a value and every factor's level. Variance components need balanced data, and the crossed model every combination of the levels.",
            "De 1 a 4 columnas de factores, ninguna la respuesta ni repetida; al menos una fila con un valor y el nivel de cada factor. Los componentes de varianza necesitan datos balanceados, y el modelo cruzado todas las combinaciones de niveles.",
        ),
        "stat.dominant-cause.measurement-agreement" => n(
            "Two different columns with at least 3 parts read in both, up to 10,000.",
            "Dos columnas distintas con al menos 3 piezas leídas en ambas, hasta 10,000.",
        ),
        "stat.dominant-cause.tolerance-parallelogram" => n(
            "Two different columns with at least 3 pairs in which the cause takes more than one value; \"lsl\", \"usl\" or both, the lower one smaller.",
            "Dos columnas distintas con al menos 3 pares en los que la causa toma más de un valor; \"lsl\", \"usl\" o ambos, el inferior menor.",
        ),
        "stat.control-charts.acceptance" => n(
            "Give \"lsl\", \"usl\" or both, the lower one smaller. With \"column\", one column and a whole subgroup size of at least 1 or an ID column apart from it; with \"rows\", at least two columns. A given σ is above 0; p₂, if given, is above p₁; without a given σ, the subgroups must vary within (or the individual values from one to the next), and with both limits the acceptable levels must not cross.",
            "Da \"lsl\", \"usl\" o ambos, el inferior menor. Con \"column\", una columna y un tamaño de subgrupo entero de al menos 1 o una columna de identificadores distinta; con \"rows\", al menos dos columnas. σ dada es mayor que 0; p₂, si se da, es mayor que p₁; sin σ dada, los subgrupos deben variar por dentro (o los valores individuales de uno al siguiente), y con ambos límites los niveles aceptables no deben cruzarse.",
        ),
        "stat.dominant-cause.end-count" => n(
            "Two different columns, or \"samples\" with a \"groups\" column of exactly two groups apart from it; each group has at least one value; at most 100,000 values.",
            "Dos columnas distintas, o \"samples\" con una columna \"groups\" de exactamente dos grupos distinta de ella; cada grupo tiene al menos un valor; a lo sumo 100,000 valores.",
        ),
        "stat.dominant-cause.b-vs-c" => n(
            "Two different columns, each with at least one value; at most 100 units in all.",
            "Dos columnas distintas, cada una con al menos un valor; a lo sumo 100 unidades en total.",
        ),
        // P10: the Assistant's report cards.
        id if id.starts_with("assistant.") => n(
            "An analysis that could run on these data; \"difference\" above 0, and only for the means, the proportions and the 2-level factorial. Put the card right after the step it checks.",
            "Un análisis que se pueda correr con estos datos; \"difference\" mayor que 0, y solo para las medias, las proporciones y el factorial de 2 niveles. Pon la boleta justo después del paso que revisa.",
        ),
        // P9: Winters' method.
        "stat.time-series.winters" => n(
            "A value in every row up to the last one, at least two full seasons of them and at most 100,000; every value above 0 for the multiplicative model; the origin a row of the series.",
            "Un valor en cada fila hasta la última, al menos dos temporadas completas y como máximo 100,000; todos los valores mayores que 0 para el modelo multiplicativo; el origen una fila de la serie.",
        ),
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => n(
            "1 to 200 columns, the status column not among them; the status column holds exactly two values, one of them \"good\"; every column has a value for at least one good unit and one bad unit.",
            "De 1 a 200 columnas, sin la columna de estado entre ellas; la columna de estado tiene exactamente dos valores, uno de ellos \"good\"; cada columna tiene un valor para al menos una unidad buena y una mala.",
        ),
        "stat.quality.tolerance-intervals" => n(
            "Columns or a summary, not both; each column has at least 2 values, not all equal; the coverage and confidence are percents below 100.",
            "Columnas o un resumen, no ambos; cada columna tiene al menos 2 valores, no todos iguales; la cobertura y la confianza son porcentajes menores que 100.",
        ),
        "stat.quality.acceptance-sampling" => n(
            "The AQL below the RQL; risks between 0 and 0.5; the hypergeometric distribution needs a lot size. To compare, as many acceptance numbers as sizes: whole numbers below their size (and sizes within the lot) for attributes, sizes of 2 or more for variables.",
            "El NCA menor que el NCR; riesgos entre 0 y 0.5; la distribución hipergeométrica necesita un tamaño de lote. Para comparar, tantos números de aceptación como tamaños: enteros menores que su tamaño (y tamaños dentro del lote) para atributos, tamaños de 2 o más para variables.",
        ),
        "stat.quality.capability.binomial" | "stat.quality.capability.poisson" => n(
            "One column of counts of 0 or more and sizes above 0 (a number or a column apart from the counts); no count of defectives above its size; at least one sample with both.",
            "Una columna de conteos de 0 o más y tamaños mayores que 0 (un número o una columna distinta de los conteos); ningún conteo de defectuosos mayor que su tamaño; al menos una muestra con ambos.",
        ),
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => n(
            "One column of values of 0 or more (above 0 for a fitted Weibull), at least two in the baseline and not all 0 (not all equal for a fitted Weibull); a given chance is between 0 and 1, a given scale and shape above 0, a Weibull's given together.",
            "Una columna de valores de 0 o más (mayores que 0 para una Weibull ajustada), al menos dos en la base y no todos 0 (no todos iguales para una Weibull ajustada); una probabilidad dada está entre 0 y 1, una escala y forma dadas son mayores que 0, las de una Weibull se dan juntas.",
        ),
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => n(
            "2 to 10 columns of the same length, which split into whole subgroups; a given mean and covariance together, p and p × p numbers, the covariance symmetric and positive definite; enough complete points in the baseline to estimate them, with no variable tied to the others; subgroups with every value when the size is above 1.",
            "De 2 a 10 columnas del mismo largo, que se dividen en subgrupos enteros; media y covarianza dadas juntas, p y p × p números, la covarianza simétrica y definida positiva; suficientes puntos completos en la base para estimarlas, sin variables atadas a las otras; subgrupos con todos sus valores cuando el tamaño es mayor que 1.",
        ),
        "stat.control-charts.individuals.z-mr" => n(
            "One column of values and a part column apart from it; each part needs a moving range within its runs to estimate its σ (or a known one), and \"relative\" takes values above 0 and no known values.",
            "Una columna de valores y una columna de partes distinta; cada parte necesita un rango móvil dentro de sus corridas para estimar su σ (o una conocida), y \"relative\" toma valores mayores que 0 y ningún valor conocido.",
        ),
        "stat.control-charts.subgroups.i-mr-r-s" => n(
            "With \"column\", one column and a whole subgroup size of at least 2 or an ID column apart from it; with \"rows\", at least two columns. At least two subgroups with values, and some subgroups of two or more values that vary within.",
            "Con \"column\", una columna y un tamaño de subgrupo entero de al menos 2 o una columna de identificadores distinta; con \"rows\", al menos dos columnas. Al menos dos subgrupos con valores, y algunos subgrupos de dos o más valores que varíen por dentro.",
        ),
        "stat.control-charts.subgroups.zone" => n(
            "With \"column\", one column and a whole subgroup size of at least 1 or an ID column apart from it; with \"rows\", at least two columns. A given σ is above 0; the four zone scores do not fall and the last is above 0; without a given σ, the subgroups must vary within (or the individual values from one to the next).",
            "Con \"column\", una columna y un tamaño de subgrupo entero de al menos 1 o una columna de identificadores distinta; con \"rows\", al menos dos columnas. σ dada es mayor que 0; los cuatro puntajes de zona no bajan y el último es mayor que 0; sin σ dada, los subgrupos deben variar por dentro (o los valores individuales de uno al siguiente).",
        ),
        "stat.control-charts.time-weighted.moving-average"
        | "stat.control-charts.time-weighted.ewma"
        | "stat.control-charts.time-weighted.cusum" => n(
            "With \"column\", one column and a whole subgroup size of at least 1 or an ID column apart from it; with \"rows\", at least two columns. At least two subgroups with values; a given σ, λ, the limits' width and h are above 0; without a given σ, the subgroups must vary within (or the individual values from one to the next).",
            "Con \"column\", una columna y un tamaño de subgrupo entero de al menos 1 o una columna de identificadores distinta; con \"rows\", al menos dos columnas. Al menos dos subgrupos con valores; σ dada, λ, el ancho de los límites y h son mayores que 0; sin σ dada, los subgrupos deben variar por dentro (o los valores individuales de uno al siguiente).",
        ),
        "stat.control-charts.attributes.c" => {
            n("The layout is \"column\"; a known mean is positive.", "La disposición es \"column\"; una media conocida es positiva.")
        }
        "stat.control-charts.attributes.u" => n(
            "The layout is \"column\"; subgroup sizes are positive; a known mean is positive.",
            "La disposición es \"column\"; los tamaños de subgrupo son positivos; una media conocida es positiva.",
        ),
        "stat.quality.run-chart" | "stat.quality.chunky-data" => subgrouped_values_rules(),
        "stat.quality.pareto" => n("\"combine\" is between 0 and 100.", "\"combine\" está entre 0 y 100."),
        "stat.quality.cause-effect" => {
            n("The effect, or at least one branch, has words or a column.", "El efecto, o al menos una rama, tiene palabras o una columna.")
        }
        "stat.quality.gage.crossed" => n(
            "The part, operator and readings are different columns; \"xbarR\" needs an operator column; the upper limit is above the lower; a tolerance is positive and given without limits; \"alpha\", \"multiplier\" and \"historical\" are positive.",
            "La pieza, el operador y las lecturas son columnas distintas; \"xbarR\" necesita una columna de operador; el límite superior está por encima del inferior; una tolerancia es positiva y se da sin límites; \"alpha\", \"multiplier\" e \"historical\" son positivos.",
        ),
        "stat.regression.fitted-line" => {
            n("The response and the predictor are different columns.", "La respuesta y el predictor son columnas distintas.")
        }
        "stat.regression.fit" => n(
            "At least one predictor; no column is a predictor twice; the response and the weights are not predictors, and differ; \"alphaEnter\" and \"alphaRemove\" are above 0 and at most 1, and stepwise needs \"alphaEnter\" at most \"alphaRemove\".",
            "Al menos un predictor; ninguna columna es predictor dos veces; la respuesta y los pesos no son predictores, y son distintos; \"alphaEnter\" y \"alphaRemove\" están por encima de 0 y son a lo sumo 1, y por pasos necesita \"alphaEnter\" a lo sumo \"alphaRemove\".",
        ),
        "stat.doe.factorial.analyze" => n(
            "At least one factor; no column is a factor twice; the response and the blocks are not factors; each factor has two levels, numbers with at most a center point at their midpoint, unless its planned levels are given; \"levels\", when given, has an entry for each factor, each low below high and null for a text factor; \"alpha\" is above 0.",
            "Al menos un factor; ninguna columna es factor dos veces; la respuesta y los bloques no son factores; cada factor tiene dos niveles, números con a lo sumo un punto central en su punto medio, salvo que se den sus niveles planeados; \"levels\", si se da, tiene una entrada por factor, cada bajo menor que alto y null para un factor de texto; \"alpha\" es mayor que 0.",
        ),
        "stat.doe.factorial.binary" => n(
            "At least one factor; no column is a factor twice; the response, the trials and the blocks are not factors, and differ; each factor has two levels, numbers with at most a center point at their midpoint, unless its planned levels are given; \"levels\", when given, has an entry for each factor, each low below high and null for a text factor; \"alpha\" is above 0; the terms must not separate the events from the nonevents completely.",
            "Al menos un factor; ninguna columna es factor dos veces; la respuesta, los ensayos y los bloques no son factores, y son distintos; cada factor tiene dos niveles, números con a lo sumo un punto central en su punto medio, salvo que se den sus niveles planeados; \"levels\", si se da, tiene una entrada por factor, cada bajo menor que alto y null para un factor de texto; \"alpha\" es mayor que 0; los términos no deben separar por completo los eventos de los no eventos.",
        ),
        "stat.doe.response-surface.analyze" => n(
            "2 to 10 factors; no column is a factor twice; the response and the blocks are not factors; each factor takes at least two values; \"levels\", when given, has an entry for each factor, each low below high; the runs outnumber the model's coefficients; \"alpha\" is above 0.",
            "2 a 10 factores; ninguna columna es factor dos veces; la respuesta y los bloques no son factores; cada factor toma al menos dos valores; \"levels\", si se da, tiene una entrada por factor, cada bajo menor que alto; las corridas superan a los coeficientes del modelo; \"alpha\" es mayor que 0.",
        ),
        "stat.doe.taguchi.analyze" => n(
            "At least one response and one factor; no column is a response or a factor twice; the nominal-is-best ratios need at least 2 responses; \"alpha\" is above 0.",
            "Al menos una respuesta y un factor; ninguna columna es respuesta o factor dos veces; las razones nominal es mejor necesitan al menos 2 respuestas; \"alpha\" es mayor que 0.",
        ),
        "stat.doe.mixture.analyze" => n(
            "2 to 10 components (3 or more for the special cubic); no column is a component twice; the response and the blocks are not components; every run's amounts add up to within 0.5% of the same total; the runs outnumber the model's coefficients; \"alpha\" is above 0.",
            "2 a 10 componentes (3 o más para el cúbico especial); ninguna columna es componente dos veces; la respuesta y los bloques no son componentes; las cantidades de cada corrida suman el mismo total con un margen de 0.5%; las corridas superan a los coeficientes del modelo; \"alpha\" es mayor que 0.",
        ),
        "stat.anova.glm" => n(
            "At least one factor; no column is a factor or covariate twice; the response is not among them.",
            "Al menos un factor; ninguna columna es factor o covariable dos veces; la respuesta no está entre ellos.",
        ),
        "stat.regression.binary-logistic" => n(
            "At least one predictor; no column is a predictor twice; the response and the trials are not predictors, and differ; the predictors must not separate the events from the nonevents completely.",
            "Al menos un predictor; ninguna columna es predictor dos veces; la respuesta y los ensayos no son predictores, y son distintos; los predictores no deben separar por completo los eventos de los no eventos.",
        ),
        "stat.regression.poisson" => n(
            "At least one predictor; no column is a predictor twice; the response and the exposure are not predictors, and differ.",
            "Al menos un predictor; ninguna columna es predictor dos veces; la respuesta y la exposición no son predictores, y son distintas.",
        ),
        "stat.regression.optimizer" => n(
            "At least one response and one predictor; no column is a response or a predictor twice; to maximize, \"lower\" is below \"target\"; to minimize, \"target\" is below \"upper\"; for a target, \"lower\" < \"target\" < \"upper\".",
            "Al menos una respuesta y un predictor; ninguna columna es respuesta o predictor dos veces; para maximizar, \"lower\" está por debajo de \"target\"; para minimizar, \"target\" está por debajo de \"upper\"; para un objetivo, \"lower\" < \"target\" < \"upper\".",
        ),
        "stat.regression.best-subsets" => n(
            "No column is a predictor twice, and the response is not a predictor.",
            "Ninguna columna es predictor dos veces, y la respuesta no es predictor.",
        ),
        "stat.quality.gage.emp" => n(
            "The part, operator and readings are different columns; \"alpha\" is positive; \"decision\" is between 0 and 1; \"increment\" is positive.",
            "La pieza, el operador y las lecturas son columnas distintas; \"alpha\" es positivo; \"decision\" está entre 0 y 1; \"increment\" es positivo.",
        ),
        "stat.quality.gage.nested" => n(
            "The part, operator and readings are different columns; the upper limit is above the lower; a tolerance is positive and given without limits; \"multiplier\" and \"historical\" are positive.",
            "La pieza, el operador y las lecturas son columnas distintas; el límite superior está por encima del inferior; una tolerancia es positiva y se da sin límites; \"multiplier\" e \"historical\" son positivos.",
        ),
        "stat.quality.gage.run-chart" => {
            n("The part, operator and readings are different columns.", "La pieza, el operador y las lecturas son columnas distintas.")
        }
        "stat.quality.gage.linearity-bias" => n(
            "The reference values and readings are different columns; \"variation\" is positive.",
            "Los valores de referencia y las lecturas son columnas distintas; \"variation\" es positiva.",
        ),
        "stat.quality.gage.type-1" => n(
            "Either a positive tolerance or both limits, the upper above the lower; \"percent\", \"multiplier\" and \"resolution\" are positive.",
            "Una tolerancia positiva o ambos límites, el superior por encima del inferior; \"percent\", \"multiplier\" y \"resolution\" son positivos.",
        ),
        "stat.quality.attribute-agreement" => n(
            "The rating, sample, appraiser and standard columns are different.",
            "Las columnas de calificación, muestra, evaluador y estándar son distintas.",
        ),
        "stat.quality.gage.attribute" => n(
            "The part, reference and acceptance columns are different; summarized data need \"trials\" of 1 or more, raw data an \"accept\" answer.",
            "Las columnas de pieza, referencia y aceptaciones son distintas; los datos resumidos necesitan \"trials\" de 1 o más, y los datos sin resumir una respuesta \"accept\".",
        ),
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => n(
            "The stage, name and two result columns are different; 2 to 10 runs of stage 1, each with both results; each swap names what was swapped.",
            "Las columnas de etapa, nombre y los dos resultados son distintas; de 2 a 10 corridas de la etapa 1, cada una con ambos resultados; cada intercambio nombra lo intercambiado.",
        ),
        "stat.dominant-cause.concentration" => n(
            "With \"zones\", a zones column apart from the counts and areas; with \"grid\", different x and y columns apart from the counts, at least 2 cells, and each edge pair given together with the lower one smaller.",
            "Con \"zones\", una columna de zonas distinta de los conteos y las áreas; con \"grid\", columnas x e y distintas y distintas de los conteos, al menos 2 celdas, y cada par de bordes dado junto con el menor primero.",
        ),
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => capability_rules(),
        _ => return None,
    })
}

/// `NO_RULES`: a general description of what a command's settings must keep together, for one without rules of its own.
pub fn no_rules() -> Text {
    n("Check the settings against the command’s description.", "Revisa las opciones con la descripción del comando.")
}
