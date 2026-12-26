//! The engine's refusals in Spanish. `statlab-engine` refuses an input with a message in English
//! (`EngineError`), which a failed Output entry keeps as it is (`steps.rs`), so a project saved in
//! one language reads in the other; the message is translated where it is shown, by
//! [`engine_error`], against [`ENGINE_ERRORS`] (and
//! the builders' own refusals, `builder_errors.rs`): one pair of templates for each message the engine
//! can give, each `{}` a slot that takes any text (a column's name, a number), filled into the
//! Spanish in the same order. A message no template matches, such as one the engine gains after
//! this table, comes back as it is. `tests/engine_errors.rs` reads the engine's source and fails
//! for any message the table lacks.

use std::sync::OnceLock;

use super::Lang;
use super::builder_errors::{BUILDER_ERRORS, BUILDER_WORDS};

/// The engine's message in `lang`: its Spanish template filled with what the English message
/// holds in its slots, the most specific template (the most literal text) winning where several
/// match; a message that matches none comes back unchanged.
pub fn engine_error(message: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return message.to_owned();
    }
    for template in templates() {
        if let Some(pieces) = slots(message, &template.segments) {
            return fill(template.es, &pieces);
        }
    }
    message.to_owned()
}

/// A template's English split at its slots, and its Spanish.
struct Template {
    segments: Vec<&'static str>,
    es: &'static str,
}

/// The templates, the most literal text first, so that the first to match is the most specific.
fn templates() -> &'static [Template] {
    static TEMPLATES: OnceLock<Vec<Template>> = OnceLock::new();
    TEMPLATES.get_or_init(|| {
        let mut templates: Vec<Template> =
            ENGINE_ERRORS.iter().chain(BUILDER_ERRORS).map(|&(en, es)| Template { segments: en.split("{}").collect(), es }).collect();
        templates.sort_by_key(|template| std::cmp::Reverse(template.segments.iter().map(|segment| segment.len()).sum::<usize>()));
        templates
    })
}

/// What `message` holds in each slot of a template split into `segments`, if it matches: it starts
/// with the first segment and ends with the last, each segment between found at its first place.
pub fn slots<'m>(message: &'m str, segments: &[&str]) -> Option<Vec<&'m str>> {
    let (first, rest) = segments.split_first()?;
    let mut tail = message.strip_prefix(first)?;
    let Some((last, middle)) = rest.split_last() else {
        return tail.is_empty().then(Vec::new);
    };
    let mut pieces = Vec::with_capacity(rest.len());
    for segment in middle {
        let at = tail.find(segment)?;
        pieces.push(&tail[..at]);
        tail = &tail[at + segment.len()..];
    }
    pieces.push(tail.strip_suffix(last)?);
    Some(pieces)
}

/// The Spanish template with its slots filled in order, each piece translated when it is one of
/// [`WORDS`].
fn fill(es: &str, pieces: &[&str]) -> String {
    let mut out = String::with_capacity(es.len() + pieces.iter().map(|piece| piece.len()).sum::<usize>());
    let mut pieces = pieces.iter();
    let mut parts = es.split("{}");
    out.push_str(parts.next().unwrap_or(""));
    for part in parts {
        out.push_str(pieces.next().map_or("", |piece| word(piece)));
        out.push_str(part);
    }
    out
}

/// A word the engine puts in a slot (a distribution's name) in Spanish, or the piece as it is.
fn word(piece: &str) -> &str {
    WORDS.iter().chain(BUILDER_WORDS).find(|(en, _)| *en == piece).map_or(piece, |(_, es)| es)
}

/// The words the engine fills into its messages that read differently in Spanish: the
/// distributions' names, as Calc and the Distribution plot spell them.
pub const WORDS: &[(&str, &str)] = &[
    ("exponential", "exponencial"),
    ("weibull", "Weibull"),
    ("uniform", "uniforme"),
    ("chisquare", "chi-cuadrada"),
    ("f", "F"),
    ("poisson", "Poisson"),
    ("integer", "entera"),
];

/// Every message the engine gives, in English as `format!` writes it with each placeholder a
/// `{}`, and in Spanish with the same slots in the same order; by the engine's module.
pub const ENGINE_ERRORS: &[(&str, &str)] = &[
    // acceptance_chart.rs
    ("A chart takes at most {} subgroups.", "Una gráfica admite como máximo {} subgrupos."),
    ("A value is too large to chart.", "Un valor es demasiado grande para graficarlo."),
    ("Give a lower or an upper specification limit, or both.", "Indica un límite de especificación inferior o uno superior, o ambos."),
    ("The acceptable fraction and α must lie between 0 and 0.5.", "La fracción aceptable y α deben estar entre 0 y 0.5."),
    (
        "The acceptable process levels cross: the process is not capable enough for an acceptance control chart at this fraction.",
        "Los niveles de proceso aceptables se cruzan: el proceso no es lo bastante capaz para una gráfica de control de aceptación con esta fracción.",
    ),
    ("The chart needs at least one subgroup with values.", "La gráfica necesita al menos un subgrupo con valores."),
    (
        "The data show no variation within subgroups to set the limits by; give the process standard deviation.",
        "Los datos no muestran variación dentro de los subgrupos para fijar los límites; indica la desviación estándar del proceso.",
    ),
    (
        "The lower specification limit must be below the upper one.",
        "El límite de especificación inferior debe estar por debajo del superior.",
    ),
    (
        "The moving ranges need two values in a row; give the process standard deviation.",
        "Los rangos móviles necesitan dos valores seguidos; indica la desviación estándar del proceso.",
    ),
    (
        "The rejectable fraction must lie above the acceptable one and below 0.5, and β between 0 and 0.5.",
        "La fracción rechazable debe estar por encima de la aceptable y por debajo de 0.5, y β entre 0 y 0.5.",
    ),
    ("The specification limits must be numbers.", "Los límites de especificación deben ser números."),
    ("The standard deviation must be above 0.", "La desviación estándar debe ser mayor que 0."),
    (
        "σ is estimated by the pooled standard deviation, Sbar or Rbar.",
        "σ se estima con la desviación estándar combinada, Sbarra o Rbarra.",
    ),
    // anom.rs
    ("A count is larger than the sample size.", "Un conteo es mayor que el tamaño de la muestra."),
    ("A value is too large to analyze.", "Un valor es demasiado grande para analizarlo."),
    (
        "Analysis of means needs a level with at least two values, to estimate the spread.",
        "El análisis de medias necesita un nivel con al menos dos valores, para estimar la dispersión.",
    ),
    ("Analysis of means needs at least two levels with values.", "El análisis de medias necesita al menos dos niveles con valores."),
    ("Analysis of means needs at least two samples.", "El análisis de medias necesita al menos dos muestras."),
    ("Analysis of means takes at most {} combinations of levels.", "El análisis de medias admite como máximo {} combinaciones de niveles."),
    ("Analysis of means takes at most {} levels.", "El análisis de medias admite como máximo {} niveles."),
    ("Analysis of means takes at most {} samples.", "El análisis de medias admite como máximo {} muestras."),
    (
        "Analysis of means with two factors needs at least two levels of each.",
        "El análisis de medias con dos factores necesita al menos dos niveles de cada uno.",
    ),
    (
        "Analysis of means with two factors needs at least two values in each combination of levels.",
        "El análisis de medias con dos factores necesita al menos dos valores en cada combinación de niveles.",
    ),
    (
        "Analysis of means with two factors needs the same number of values in every combination of their levels.",
        "El análisis de medias con dos factores necesita el mismo número de valores en cada combinación de sus niveles.",
    ),
    ("Counts must be whole numbers, at least 0.", "Los conteos deben ser números enteros, de 0 en adelante."),
    ("Normal data come as levels or as cells of two factors.", "Los datos normales vienen como niveles o como celdas de dos factores."),
    ("The input has no counts.", "La entrada no tiene conteos."),
    ("The sample size must be a whole number, at least 1.", "El tamaño de la muestra debe ser un número entero, de 1 en adelante."),
    ("The significance level must be between 0 and 1.", "El nivel de significancia debe estar entre 0 y 1."),
    // anova.rs
    (
        "Games-Howell's comparisons are for variances not assumed equal.",
        "Las comparaciones de Games-Howell son para varianzas que no se suponen iguales.",
    ),
    ("One-way ANOVA needs at least two levels with values.", "El ANOVA de un factor necesita al menos dos niveles con valores."),
    ("The confidence level must be between 0 and 1.", "El nivel de confianza debe estar entre 0 y 1."),
    ("Tukey's and Fisher's comparisons assume equal variances.", "Las comparaciones de Tukey y de Fisher suponen varianzas iguales."),
    // association.rs
    ("Correlation takes at least two columns.", "La correlación necesita al menos dos columnas."),
    ("Covariance takes at least one column.", "La covarianza necesita al menos una columna."),
    ("The Poisson mean must be above 0.", "La media de Poisson debe ser mayor que 0."),
    ("The counts must be whole numbers from 0 to 10,000,000.", "Los conteos deben ser números enteros de 0 a 10,000,000."),
    ("The frequencies must be whole numbers 0 or more.", "Las frecuencias deben ser números enteros de 0 en adelante."),
    ("The frequencies need one value for each count.", "Las frecuencias necesitan un valor por cada conteo."),
    ("The outlier test takes at least one column.", "La prueba de valores atípicos necesita al menos una columna."),
    ("The test needs at least one count.", "La prueba necesita al menos un conteo."),
    // attribute_agreement.rs
    (
        "An attribute agreement analysis needs 2 to {} categories.",
        "Un análisis de concordancia de atributos necesita de 2 a {} categorías.",
    ),
    (
        "An attribute agreement analysis needs at least one appraiser and one sample.",
        "Un análisis de concordancia de atributos necesita al menos un evaluador y una muestra.",
    ),
    (
        "An attribute agreement analysis takes at most {} samples.",
        "Un análisis de concordancia de atributos admite como máximo {} muestras.",
    ),
    (
        "Each appraiser must rate every sample the same number of times.",
        "Cada evaluador debe calificar cada muestra el mismo número de veces.",
    ),
    ("Each rating must be one of the categories.", "Cada calificación debe ser una de las categorías."),
    (
        "Each sample needs at least one rating, and at most {} from all the appraisers together.",
        "Cada muestra necesita al menos una calificación, y como máximo {} entre todos los evaluadores.",
    ),
    (
        "Each sample needs one standard rating, one of the categories.",
        "Cada muestra necesita una calificación estándar, que sea una de las categorías.",
    ),
    ("The confidence level must be between 0% and 100%.", "El nivel de confianza debe estar entre 0% y 100%."),
    (
        "With one appraiser rating each sample once and no standard, there is nothing to compare: add a second trial, another appraiser or the standard.",
        "Con un solo evaluador que califica cada muestra una vez y sin estándar, no hay nada que comparar: agrega un segundo ensayo, otro evaluador o el estándar.",
    ),
    // attribute_gage.rs
    (
        "An attribute gage study needs at least 2 parts that were accepted some of the time but not every time.",
        "Un estudio del sistema de medición por atributos necesita al menos 2 piezas que se hayan aceptado algunas veces, pero no siempre.",
    ),
    (
        "An attribute gage study needs at least 3 parts with different reference values on its line.",
        "Un estudio del sistema de medición por atributos necesita al menos 3 piezas con valores de referencia distintos en su recta.",
    ),
    (
        "An attribute gage study needs finite reference values and a finite limit.",
        "Un estudio del sistema de medición por atributos necesita valores de referencia finitos y un límite finito.",
    ),
    ("An attribute gage study takes at most {} parts.", "Un estudio del sistema de medición por atributos admite como máximo {} piezas."),
    (
        "Each part needs at least 1 trial, and no more acceptances than trials.",
        "Cada pieza necesita al menos 1 ensayo, y no más aceptaciones que ensayos.",
    ),
    ("Each {} must be a whole number of 0 or more.", "Cada {} debe ser un número entero de 0 en adelante."),
    (
        "Every part needs its reference value, acceptances and trials.",
        "Cada pieza necesita su valor de referencia, sus aceptaciones y sus ensayos.",
    ),
    (
        "The acceptances do not change with the reference value, so no curve can be fitted.",
        "Las aceptaciones no cambian con el valor de referencia, así que no se puede ajustar ninguna curva.",
    ),
    // basic_tests.rs
    (
        "A Poisson sample's counts are whole numbers, 0 or more.",
        "Los conteos de una muestra de Poisson son números enteros, de 0 en adelante.",
    ),
    ("A pooled estimate tests a difference of 0 only.", "Una estimación combinada solo prueba una diferencia de 0."),
    ("A pooled rate tests a difference of 0 only.", "Una tasa combinada solo prueba una diferencia de 0."),
    (
        "A sample needs at least one count, and a total of 0 or more, in whole numbers.",
        "Una muestra necesita al menos un conteo, y un total de 0 en adelante, en números enteros.",
    ),
    (
        "A sample needs at least one trial, and as many events as trials or fewer, in whole numbers.",
        "Una muestra necesita al menos un ensayo, y tantos eventos como ensayos o menos, en números enteros.",
    ),
    (
        "A sample needs at least two values, and a standard deviation above 0.",
        "Una muestra necesita al menos dos valores, y una desviación estándar mayor que 0.",
    ),
    (
        "A sample takes either its values and its event, or its events and trials.",
        "Una muestra lleva sus valores y su evento, o bien sus eventos y ensayos.",
    ),
    (
        "A sample takes either its values, or its size and standard deviation.",
        "Una muestra lleva sus valores, o bien su tamaño y su desviación estándar.",
    ),
    ("A sample takes either its values, or its total and size.", "Una muestra lleva sus valores, o bien su total y su tamaño."),
    (
        "A sample's column holds more than two different values; each value is either the event or not.",
        "La columna de una muestra tiene más de dos valores distintos; cada valor es el evento o no lo es.",
    ),
    ("The confidence level is not between 0 and 1.", "El nivel de confianza no está entre 0 y 1."),
    ("The hypothesized difference is not between -1 and 1.", "La diferencia hipotética no está entre -1 y 1."),
    ("The hypothesized proportion is not between 0 and 1.", "La proporción hipotética no está entre 0 y 1."),
    ("The hypothesized rate is not above 0.", "La tasa hipotética no es mayor que 0."),
    ("The hypothesized {} is not above 0.", "El valor hipotético ({}) no es mayor que 0."),
    ("The length of observation is not above 0.", "La longitud de observación no es mayor que 0."),
    // binary_factorial.rs
    ("A term of the design cannot be estimated from these runs.", "Un término del diseño no se puede estimar con estas corridas."),
    ("None of the terms can be estimated from this design.", "Ninguno de los términos se puede estimar con este diseño."),
    ("The events and the trials must have the same number of values.", "Los eventos y los ensayos deben tener el mismo número de valores."),
    // calc.rs
    ("At most {} values can be made in one go.", "Se pueden generar como máximo {} valores de una vez."),
    ("The seed must be a whole number from 1 to 4,294,967,295.", "La semilla debe ser un número entero de 1 a 4,294,967,295."),
    ("The {} distribution takes {} parameters, not {}.", "La distribución {} lleva {} parámetros, no {}."),
    ("There is no distribution named {}.", "No hay ninguna distribución llamada {}."),
    // capability.rs
    (
        "Cpm needs a lower or an upper specification limit beside the target.",
        "Cpm necesita un límite de especificación inferior o superior además del objetivo.",
    ),
    ("Give a lower or an upper specification limit.", "Indica un límite de especificación inferior o uno superior."),
    (
        "The target, {}, lies outside the specification limits: Cpm measures how close the process stays to a target between them.",
        "El objetivo, {}, está fuera de los límites de especificación: Cpm mide qué tan cerca se mantiene el proceso de un objetivo entre ellos.",
    ),
    // capability_more.rs
    ("A sample has more defectives than items.", "Una muestra tiene más defectuosos que artículos."),
    ("A specification limit is too large.", "Un límite de especificación es demasiado grande."),
    (
        "At least one batch needs two or more values to show the variation within.",
        "Al menos un lote necesita dos o más valores para mostrar la variación dentro.",
    ),
    (
        "At least one subgroup needs two or more values to show the variation within.",
        "Al menos un subgrupo necesita dos o más valores para mostrar la variación dentro.",
    ),
    ("Batch capability needs at least two batches.", "La capacidad por lotes necesita al menos dos lotes."),
    (
        "Between/within capability needs at least two subgroups in a row.",
        "La capacidad entre/dentro necesita al menos dos subgrupos seguidos.",
    ),
    ("Between/within capability needs at least two subgroups.", "La capacidad entre/dentro necesita al menos dos subgrupos."),
    (
        "Choose the lognormal, Weibull, gamma, exponential or an extreme value distribution.",
        "Elige la distribución lognormal, Weibull, gamma, exponencial o una de valor extremo.",
    ),
    ("Give a count and a size for each sample.", "Indica un conteo y un tamaño para cada muestra."),
    ("Give a lower specification limit, an upper one or both.", "Indica un límite de especificación inferior, uno superior o ambos."),
    ("Give a λ between −5 and 5.", "Indica una λ entre −5 y 5."),
    ("No λ maximizes the likelihood.", "Ninguna λ maximiza la verosimilitud."),
    (
        "The Box-Cox transformation takes values and limits above 0.",
        "La transformación de Box-Cox necesita valores y límites mayores que 0.",
    ),
    ("The analysis takes at most 1,000,000 samples.", "El análisis admite como máximo 1,000,000 de muestras."),
    ("The analysis takes at most 1,000,000 values.", "El análisis admite como máximo 1,000,000 de valores."),
    ("The confidence level is between 0 and 1.", "El nivel de confianza está entre 0 y 1."),
    ("The counts are whole numbers, 0 or more.", "Los conteos son números enteros, de 0 en adelante."),
    ("The extreme value fit found no scale.", "El ajuste de valor extremo no encontró una escala."),
    ("The fit needs at least two values.", "El ajuste necesita al menos dos valores."),
    ("The gamma fit found no shape.", "El ajuste gamma no encontró una forma."),
    ("The input is not what this command takes.", "La entrada no es la que este comando recibe."),
    ("The lower specification limit is below the upper one.", "El límite de especificación inferior está por debajo del superior."),
    ("The opportunities for a defect on each unit are above 0.", "Las oportunidades de defecto en cada unidad son mayores que 0."),
    ("The percentiles need at least two values.", "Los percentiles necesitan al menos dos valores."),
    ("The sample sizes are whole numbers above 0.", "Los tamaños de muestra son números enteros mayores que 0."),
    ("The transformation needs at least three values.", "La transformación necesita al menos tres valores."),
    ("The units inspected are above 0.", "Las unidades inspeccionadas son mayores que 0."),
    (
        "The values are too far apart to fit an extreme value distribution.",
        "Los valores están demasiado separados para ajustar una distribución de valor extremo.",
    ),
    ("The values do not vary, so no Weibull fits them.", "Los valores no varían, así que ninguna Weibull se ajusta a ellos."),
    (
        "The values do not vary, so no extreme value distribution fits them.",
        "Los valores no varían, así que ninguna distribución de valor extremo se ajusta a ellos.",
    ),
    ("The values do not vary, so no gamma fits them.", "Los valores no varían, así que ninguna gamma se ajusta a ellos."),
    ("The values do not vary, so no lognormal fits them.", "Los valores no varían, así que ninguna lognormal se ajusta a ellos."),
    ("The values do not vary, so no λ can be chosen.", "Los valores no varían, así que no se puede elegir ninguna λ."),
    (
        "The values do not vary, so their percentiles set no spread.",
        "Los valores no varían, así que sus percentiles no fijan ninguna dispersión.",
    ),
    (
        "The values within every batch are equal, so the variation within cannot be estimated.",
        "Los valores dentro de cada lote son iguales, así que no se puede estimar la variación dentro.",
    ),
    (
        "This distribution takes values above 0; choose an extreme value distribution, or the nonparametric method.",
        "Esta distribución necesita valores mayores que 0; elige una distribución de valor extremo o el método no paramétrico.",
    ),
    (
        "This λ takes the values out of the range of numbers; choose a λ nearer 0.",
        "Esta λ lleva los valores fuera del intervalo de los números; elige una λ más cercana a 0.",
    ),
    // category_graphs.rs
    ("A bar chart needs a variable or a category.", "Una gráfica de barras necesita una variable o una categoría."),
    (
        "A bar chart of a function or a table needs a variable.",
        "Una gráfica de barras de una función o de una tabla necesita una variable.",
    ),
    ("A bar chart of counts needs a category.", "Una gráfica de barras de conteos necesita una categoría."),
    ("A pie chart of a table needs a column of labels.", "Una gráfica de pastel de una tabla necesita una columna de etiquetas."),
    // control_charts.rs
    (
        "Subgroup {} counts {} defectives out of {} items: a P or NP chart's count can't be larger than its subgroup size.",
        "El subgrupo {} cuenta {} defectuosos de {} artículos: el conteo de una gráfica P o NP no puede ser mayor que el tamaño de su subgrupo.",
    ),
    (
        "Subgroup {} has a count of {}, below 0: a count of defectives or defects can't be negative.",
        "El subgrupo {} tiene un conteo de {}, menor que 0: un conteo de defectuosos o de defectos no puede ser negativo.",
    ),
    (
        "The control limits cannot be worked out from these values: check that no count is negative or larger than its subgroup.",
        "Los límites de control no se pueden calcular con estos valores: revisa que ningún conteo sea negativo ni mayor que su subgrupo.",
    ),
    (
        "The input is not what this command takes: a chart has no data of its kind.",
        "La entrada no es la que este comando recibe: una gráfica no tiene datos de su tipo.",
    ),
    (
        "The input is not what this command takes: the stages must start in order, within the data.",
        "La entrada no es la que este comando recibe: las etapas deben empezar en orden, dentro de los datos.",
    ),
    (
        "The input is not what this command takes: there are fewer subgroup sizes than counts.",
        "La entrada no es la que este comando recibe: hay menos tamaños de subgrupo que conteos.",
    ),
    (
        "There are more stages than historical values: give one value for all stages, or one for each.",
        "Hay más etapas que valores históricos: indica un valor para todas las etapas o uno para cada una.",
    ),
    ("There is no control chart named {}.", "No hay ninguna gráfica de control llamada {}."),
    // design_power.rs
    ("Each effect must be above 0.", "Cada efecto debe ser mayor que 0."),
    (
        "Each number of replicates must be a whole number from 1 to 1,000,000.",
        "Cada número de réplicas debe ser un número entero de 1 a 1,000,000.",
    ),
    ("Each power value must be between 0 and 1.", "Cada valor de potencia debe estar entre 0 y 1."),
    (
        "Give values for two of replicates, effects and power values, and leave the third empty.",
        "Indica valores para dos de réplicas, efectos y valores de potencia, y deja vacío el tercero.",
    ),
    ("The center points must be a whole number from 0 to 1,000,000.", "Los puntos centrales deben ser un número entero de 0 a 1,000,000."),
    ("The corner points must be a whole number from 2 to 1,000,000.", "Los puntos de esquina deben ser un número entero de 2 a 1,000,000."),
    (
        "The model's terms must be a whole number from 1 to one less than the corner points.",
        "Los términos del modelo deben ser un número entero desde 1 hasta uno menos que los puntos de esquina.",
    ),
    // distribution_plot.rs
    ("A cut is not finite.", "Un corte no es finito."),
    ("A whole-number parameter is not finite.", "Un parámetro entero no es finito."),
    (
        "OverflowError: Boost's beta density overflows at a subnormal x.",
        "OverflowError: la densidad beta de Boost se desborda en una x subnormal.",
    ),
    ("The integer distribution's ends are too large.", "Los extremos de la distribución entera son demasiado grandes."),
    ("The plot's range is not finite (math.floor raises).", "El rango de la gráfica no es finito (math.floor falla)."),
    ("The shaded area needs more values.", "El área sombreada necesita más valores."),
    ("The variance is negative (math.sqrt raises).", "La varianza es negativa (math.sqrt falla)."),
    ("The {} distribution takes {} parameters.", "La distribución {} lleva {} parámetros."),
    ("There is no distribution to plot.", "No hay ninguna distribución que graficar."),
    ("There is no {} area.", "No hay ninguna área {}."),
    ("There is no {} distribution.", "No hay ninguna distribución {}."),
    // emp.rs
    ("An EMP study needs at least 2 operators.", "Un estudio EMP necesita al menos 2 operadores."),
    (
        "The chance of a false alarm for the decision limits must be above 0 and below 1.",
        "La probabilidad de una falsa alarma para los límites de decisión debe ser mayor que 0 y menor que 1.",
    ),
    ("The measurement increment must be a positive number.", "El incremento de medición debe ser un número positivo."),
    // end_count.rs
    ("Each group needs at least one value.", "Cada grupo necesita al menos un valor."),
    ("Every value must be a finite number.", "Cada valor debe ser un número finito."),
    ("The end-count test takes at most {} values.", "La prueba de conteo de extremos admite como máximo {} valores."),
    ("B and C each need at least one unit.", "B y C necesitan al menos una unidad cada uno."),
    (
        "A B vs C test takes at most {} units; for more, use the Mann-Whitney test.",
        "Una prueba B vs C admite como máximo {} unidades; para más, usa la prueba de Mann-Whitney.",
    ),
    ("Choose at least one characteristic to compare.", "Elige al menos una característica para comparar."),
    ("At most {} characteristics can be compared at once.", "Se pueden comparar como máximo {} características a la vez."),
    (
        "Every characteristic needs one value a unit, as the good/bad column has.",
        "Cada característica necesita un valor por unidad, como la columna de bueno/malo.",
    ),
    ("The comparison needs at least one good unit and one bad unit.", "La comparación necesita al menos una unidad buena y una mala."),
    ("The comparison takes at most {} units.", "La comparación admite como máximo {} unidades."),
    (
        "Characteristic {} needs a value for at least one good unit and one bad unit.",
        "La característica {} necesita un valor de al menos una unidad buena y una mala.",
    ),
    // equal_variances.rs
    (
        "Each level needs at least two values, to estimate its spread.",
        "Cada nivel necesita al menos dos valores, para estimar su dispersión.",
    ),
    (
        "The test for equal variances needs at least two levels with values.",
        "La prueba de varianzas iguales necesita al menos dos niveles con valores.",
    ),
    ("The test for equal variances takes at most {} levels.", "La prueba de varianzas iguales admite como máximo {} niveles."),
    // equivalence.rs
    (
        "A 2×2 crossover needs a period column with two values and a treatment column with two.",
        "Un diseño cruzado 2×2 necesita una columna de periodo con dos valores y una columna de tratamiento con dos.",
    ),
    (
        "A crossover needs subjects in both sequences, and at least three in all.",
        "Un diseño cruzado necesita sujetos en ambas secuencias, y al menos tres en total.",
    ),
    (
        "A crossover tests a difference or a ratio by log transformation.",
        "Un diseño cruzado prueba una diferencia o un cociente por transformación logarítmica.",
    ),
    (
        "A ratio by log transformation needs every value above 0.",
        "Un cociente por transformación logarítmica necesita que cada valor sea mayor que 0.",
    ),
    (
        "A ratio by log transformation needs the data, not their summary.",
        "Un cociente por transformación logarítmica necesita los datos, no su resumen.",
    ),
    ("A ratio needs both means above 0.", "Un cociente necesita ambas medias mayores que 0."),
    ("A row names a level its column does not have.", "Una fila nombra un nivel que su columna no tiene."),
    ("Each subject may have only one value in each period.", "Cada sujeto puede tener solo un valor en cada periodo."),
    ("Each subject must receive both treatments, one in each period.", "Cada sujeto debe recibir ambos tratamientos, uno en cada periodo."),
    ("Every value must be finite.", "Cada valor debe ser finito."),
    (
        "Limits as multiples of the target need a target above 0.",
        "Los límites como múltiplos del objetivo necesitan un objetivo mayor que 0.",
    ),
    ("The confidence level must be between 50% and 100%.", "El nivel de confianza debe estar entre 50% y 100%."),
    ("The hypothesis needs its equivalence limits.", "La hipótesis necesita sus límites de equivalencia."),
    ("The limits of a ratio must be above 0.", "Los límites de un cociente deben ser mayores que 0."),
    ("The lower limit must be below the upper limit.", "El límite inferior debe estar por debajo del límite superior."),
    ("The target must be a number.", "El objetivo debe ser un número."),
    // factor_plots.rs
    ("A factor may have 1 to {} levels.", "Un factor puede tener de 1 a {} niveles."),
    ("A row names a level the factor does not have.", "Una fila nombra un nivel que el factor no tiene."),
    ("The interaction plot takes 2 to {} factors.", "La gráfica de interacción admite de 2 a {} factores."),
    ("The main effects plot takes 1 to {} factors.", "La gráfica de efectos principales admite de 1 a {} factores."),
    ("There is no response.", "No hay ninguna respuesta."),
    // factorial.rs
    ("A term is given twice.", "Un término aparece dos veces."),
    ("Each term must name different factors, in order.", "Cada término debe nombrar factores distintos, en orden."),
    ("Every block from the first to the last must have a run.", "Cada bloque, del primero al último, debe tener una corrida."),
    ("Every factor needs a value in every row.", "Cada factor necesita un valor en cada fila."),
    ("Every response must be a finite number.", "Cada respuesta debe ser un número finito."),
    ("Every row needs a block.", "Cada fila necesita un bloque."),
    (
        "Factor {} must be coded as a finite number within {} of its center (−1 low, +1 high).",
        "El factor {} debe estar codificado como un número finito a no más de {} de su centro (−1 bajo, +1 alto).",
    ),
    (
        "Factor {} needs runs at both its low and its high level.",
        "El factor {} necesita corridas tanto en su nivel bajo como en su nivel alto.",
    ),
    ("Give each factor's levels, or none.", "Indica los niveles de cada factor, o ninguno."),
    ("Give from 1 to {} factors.", "Indica de 1 a {} factores."),
    ("Give from 1 to {} terms.", "Indica de 1 a {} términos."),
    (
        "Row {} has some factors at their center and others not: a 2-level design has corner runs and center points only.",
        "La fila {} tiene algunos factores en su centro y otros no: un diseño de 2 niveles solo tiene corridas de esquina y puntos centrales.",
    ),
    // fit_regression.rs
    ("A categorical predictor needs at least two levels.", "Un predictor categórico necesita al menos dos niveles."),
    ("A categorical predictor's value is not one of its levels.", "Un valor de un predictor categórico no es uno de sus niveles."),
    ("A model with {} coefficients needs at least {} rows.", "Un modelo con {} coeficientes necesita al menos {} filas."),
    (
        "A new setting's level is not one of the levels fitted.",
        "El nivel de una fila nueva por predecir no es uno de los niveles ajustados.",
    ),
    ("A term is in the model twice.", "Un término aparece dos veces en el modelo."),
    (
        "Backward elimination needs the model of every term to leave an error to test them against.",
        "La eliminación hacia atrás necesita que el modelo con todos los términos deje un error contra el cual probarlos.",
    ),
    ("Best subsets needs at least one free predictor.", "Mejores subconjuntos necesita al menos un predictor libre."),
    ("Best subsets takes at most {} free predictors.", "Mejores subconjuntos admite como máximo {} predictores libres."),
    ("Each new setting needs a value of every predictor.", "Cada fila nueva por predecir necesita un valor de cada predictor."),
    ("Each new setting's exposure must be above 0.", "La exposición de cada fila nueva por predecir debe ser mayor que 0."),
    ("Each term crosses one to {} different predictors.", "Cada término cruza de uno a {} predictores distintos."),
    (
        "Each term is a predictor, a continuous predictor's square or a product of two predictors.",
        "Cada término es un predictor, el cuadrado de un predictor continuo o el producto de dos predictores.",
    ),
    (
        "Each weight above 0 must lie between 1e-150 and 1e150: multiply them all by the same number to bring them there.",
        "Cada peso mayor que 0 debe estar entre 1e-150 y 1e150: multiplícalos todos por el mismo número para llevarlos ahí.",
    ),
    ("Keep at least one model of each size.", "Conserva al menos un modelo de cada tamaño."),
    ("No step's model leaves an error for BIC.", "El modelo de ningún paso deja un error para el BIC."),
    ("No step's model leaves enough rows for AICc.", "El modelo de ningún paso deja suficientes filas para el AICc."),
    (
        "No subset of the predictors leaves enough rows to fit it.",
        "Ningún subconjunto de los predictores deja suficientes filas para ajustarlo.",
    ),
    ("None of the terms can be estimated from these data.", "Ninguno de los términos se puede estimar con estos datos."),
    ("The alpha to enter must be at most the alpha to remove.", "El alfa para entrar debe ser como máximo el alfa para salir."),
    (
        "The alphas to enter and to remove must be above 0 and at most 1.",
        "Los alfas para entrar y para salir deben ser mayores que 0 y como máximo 1.",
    ),
    ("The confidence level must be between 0 and 100%.", "El nivel de confianza debe estar entre 0 y 100%."),
    (
        "The general linear model fits the terms given; it does not choose among them.",
        "El modelo lineal general ajusta los términos indicados; no elige entre ellos.",
    ),
    ("The model has more than {} coefficients.", "El modelo tiene más de {} coeficientes."),
    ("The model needs at least one term.", "El modelo necesita al menos un término."),
    ("The new settings must be numbers.", "Los valores de las filas nuevas por predecir deben ser números."),
    (
        "The response and the predictors must have the same number of values.",
        "La respuesta y los predictores deben tener el mismo número de valores.",
    ),
    (
        "The selection must be stepwise, forward, backward or forward by AICc or BIC.",
        "La selección debe ser por pasos, hacia adelante, hacia atrás o hacia adelante por AICc o BIC.",
    ),
    ("The values must be numbers.", "Los valores deben ser números."),
    ("The weights must be numbers of at least 0.", "Los pesos deben ser números de 0 en adelante."),
    // gage.rs
    ("A gage R&R study needs at least 2 parts.", "Un estudio R&R del sistema de medición necesita al menos 2 piezas."),
    (
        "A gage R&R study needs each part measured at least twice by each operator.",
        "Un estudio R&R del sistema de medición necesita que cada operador mida cada pieza al menos dos veces.",
    ),
    (
        "A gage R&R study needs every operator to measure every part the same number of times.",
        "Un estudio R&R del sistema de medición necesita que cada operador mida cada pieza el mismo número de veces.",
    ),
    ("A gage R&R study takes at most {} measurements.", "Un estudio R&R del sistema de medición admite como máximo {} mediciones."),
    ("A nested gage R&R study needs at least 2 operators.", "Un estudio R&R anidado necesita al menos 2 operadores."),
    (
        "A nested gage R&R study needs at least 2 parts for each operator.",
        "Un estudio R&R anidado necesita al menos 2 piezas por operador.",
    ),
    (
        "A nested gage R&R study needs each part measured at least twice.",
        "Un estudio R&R anidado necesita que cada pieza se mida al menos dos veces.",
    ),
    (
        "A nested gage R&R study needs every operator to measure the same number of parts, each the same number of times.",
        "Un estudio R&R anidado necesita que cada operador mida el mismo número de piezas, cada una el mismo número de veces.",
    ),
    ("Every measurement must be a number.", "Cada medición debe ser un número."),
    (
        "The Xbar and R method needs at least 2 operators; with one, use the ANOVA method.",
        "El método de Xbarra y R necesita al menos 2 operadores; con uno, usa el método ANOVA.",
    ),
    ("The historical standard deviation must be a positive number.", "La desviación estándar histórica debe ser un número positivo."),
    (
        "The significance level to remove the interaction must be above 0 and at most 1.",
        "El nivel de significancia para quitar la interacción debe ser mayor que 0 y como máximo 1.",
    ),
    (
        "The study variation's multiplier must be a positive number.",
        "El multiplicador de la variación del estudio debe ser un número positivo.",
    ),
    ("The tolerance must be a positive number.", "La tolerancia debe ser un número positivo."),
    (
        "The upper specification limit must be above the lower one.",
        "El límite de especificación superior debe estar por encima del inferior.",
    ),
    // gage_accuracy.rs
    (
        "A gage linearity study needs at least 2 reference values and 3 readings.",
        "Un estudio de linealidad del sistema de medición necesita al menos 2 valores de referencia y 3 lecturas.",
    ),
    (
        "A gage linearity study needs finite reference values and readings.",
        "Un estudio de linealidad del sistema de medición necesita valores de referencia y lecturas finitos.",
    ),
    (
        "A gage linearity study takes at most {} measurements.",
        "Un estudio de linealidad del sistema de medición admite como máximo {} mediciones.",
    ),
    (
        "A measurement less the reference value is past the largest number.",
        "Una medición menos el valor de referencia rebasa el número más grande.",
    ),
    (
        "A reading less its reference value is past the largest number.",
        "Una lectura menos su valor de referencia rebasa el número más grande.",
    ),
    ("A type 1 gage study needs at least 2 measurements.", "Un estudio tipo 1 del sistema de medición necesita al menos 2 mediciones."),
    (
        "A type 1 gage study needs finite measurements and a finite reference value.",
        "Un estudio tipo 1 del sistema de medición necesita mediciones finitas y un valor de referencia finito.",
    ),
    ("A type 1 gage study takes at most {} measurements.", "Un estudio tipo 1 del sistema de medición admite como máximo {} mediciones."),
    ("Every reading needs its reference value.", "Cada lectura necesita su valor de referencia."),
    ("The method must be \"range\" or \"sd\".", "El método debe ser \"range\" o \"sd\"."),
    ("The number of standard deviations must be a number above 0.", "El número de desviaciones estándar debe ser un número mayor que 0."),
    (
        "The percentage of the tolerance must be above 0 and at most 100.",
        "El porcentaje de la tolerancia debe ser mayor que 0 y como máximo 100.",
    ),
    ("The process variation must be a number above 0.", "La variación del proceso debe ser un número mayor que 0."),
    ("The resolution must be a number above 0.", "La resolución debe ser un número mayor que 0."),
    ("The tolerance must be a number above 0.", "La tolerancia debe ser un número mayor que 0."),
    // gage_run.rs
    ("A gage run chart needs at least one measurement.", "Una gráfica de corridas del sistema de medición necesita al menos una medición."),
    ("A gage run chart needs finite measurements.", "Una gráfica de corridas del sistema de medición necesita mediciones finitas."),
    (
        "A gage run chart takes at most {} measurements.",
        "Una gráfica de corridas del sistema de medición admite como máximo {} mediciones.",
    ),
    ("Every part needs a list of readings for each operator.", "Cada pieza necesita una lista de lecturas para cada operador."),
    // glm.rs
    (
        "A model with {} coefficients needs at least {} different settings of the predictors.",
        "Un modelo con {} coeficientes necesita al menos {} combinaciones distintas de valores de los predictores.",
    ),
    ("Binary logistic regression takes no exposure.", "La regresión logística binaria no lleva exposición."),
    (
        "Each continuous predictor's step for its ratio must be a number other than 0.",
        "El paso de cada predictor continuo para su cociente debe ser un número distinto de 0.",
    ),
    ("Poisson regression takes no trials.", "La regresión de Poisson no lleva ensayos."),
    (
        "Some fitted means run to 0 where the counts are all 0, so the coefficients run off without bound and the model cannot be fitted.",
        "Algunas medias ajustadas tienden a 0 donde todos los conteos son 0, así que los coeficientes crecen sin límite y el modelo no se puede ajustar.",
    ),
    ("The confidence level must be above 0 and below 1.", "El nivel de confianza debe ser mayor que 0 y menor que 1."),
    ("The counts are all 0.", "Todos los conteos son 0."),
    ("The counts must be whole numbers of at least 0.", "Los conteos deben ser números enteros de 0 en adelante."),
    ("The events must be whole numbers from 0 to the trials.", "Los eventos deben ser números enteros de 0 al número de ensayos."),
    ("The exposure must be above 0.", "La exposición debe ser mayor que 0."),
    ("The fit did not converge.", "El ajuste no convergió."),
    ("The link must be log.", "El enlace debe ser log."),
    ("The link must be logit, normit or gompit.", "El enlace debe ser logit, normit o gompit."),
    (
        "The new settings need an exposure when the counts have one, and only then.",
        "Las filas nuevas por predecir necesitan una exposición cuando los conteos la tienen, y solo entonces.",
    ),
    (
        "The predictors separate the events from the nonevents (completely or nearly), so the coefficients run off without bound and the model cannot be fitted.",
        "Los predictores separan los eventos de los no eventos (por completo o casi), así que los coeficientes crecen sin límite y el modelo no se puede ajustar.",
    ),
    ("The response needs both events and nonevents.", "La respuesta necesita tanto eventos como no eventos."),
    ("The trials must be whole numbers of at least 1.", "Los ensayos deben ser números enteros de 1 en adelante."),
    ("There are no rows to fit.", "No hay filas que ajustar."),
    ("There are too many trials.", "Hay demasiados ensayos."),
    // lib.rs
    ("The Rust engine has no command named {}.", "El motor de Rust no tiene ningún comando llamado {}."),
    ("The input is for a {} chart, not {}.", "La entrada es para una gráfica {}, no para {}."),
    ("The input is not what this command takes: {}.", "La entrada no es la que este comando recibe: {}."),
    ("The input is not what {} takes.", "La entrada no es la que {} recibe."),
    ("The input's analysis is not the one this command runs.", "El análisis de la entrada no es el que este comando ejecuta."),
    ("The input's chart is not the one this command draws.", "La gráfica de la entrada no es la que este comando dibuja."),
    ("This command draws a {} chart.", "Este comando dibuja una gráfica {}."),
    // means_tests.rs
    ("A 1-sample Z needs the known standard deviation.", "Una Z de 1 muestra necesita la desviación estándar conocida."),
    ("A 1-sample t takes no known standard deviation.", "Una t de 1 muestra no lleva desviación estándar conocida."),
    (
        "A paired t takes either two columns or the differences' summary.",
        "Una t pareada lleva dos columnas o el resumen de las diferencias.",
    ),
    (
        "A sample takes either its values or its n, mean and standard deviation.",
        "Una muestra lleva sus valores, o bien su n, su media y su desviación estándar.",
    ),
    // measurement_agreement.rs
    (
        "A measurement agreement plot needs two readings of each part.",
        "Una gráfica de concordancia de mediciones necesita dos lecturas de cada pieza.",
    ),
    (
        "A measurement agreement plot needs at least 3 parts read twice.",
        "Una gráfica de concordancia de mediciones necesita al menos 3 piezas leídas dos veces.",
    ),
    ("A measurement agreement plot takes at most {} parts.", "Una gráfica de concordancia de mediciones admite como máximo {} piezas."),
    (
        "A measurement agreement plot needs finite readings no larger than 1e150 in size.",
        "Una gráfica de concordancia de mediciones necesita lecturas finitas no mayores que 1e150 en tamaño.",
    ),
    (
        "A measurement agreement plot's band encloses every point or spans 6 standard deviations.",
        "La banda de una gráfica de concordancia de mediciones encierra todos los puntos o abarca 6 desviaciones estándar.",
    ),
    ("The guide for the ratio must be a number above 0.", "La guía para el cociente debe ser un número mayor que 0."),
    // mixture.rs
    ("An amount cannot be below 0.", "Una cantidad no puede ser menor que 0."),
    (
        "Component {} takes the same share of every blend, so the runs cannot tell what it does.",
        "El componente {} tiene la misma proporción en cada mezcla, así que las corridas no pueden decir qué efecto tiene.",
    ),
    ("Every component needs an amount in every run.", "Cada componente necesita una cantidad en cada corrida."),
    ("Every response and amount must be a finite number.", "Cada respuesta y cada cantidad deben ser números finitos."),
    ("Every run needs a block.", "Cada corrida necesita un bloque."),
    (
        "Every run's components must add up to the same total: run {} adds up to {} where run {} adds up to {}.",
        "Los componentes de cada corrida deben sumar el mismo total: la corrida {} suma {} donde la corrida {} suma {}.",
    ),
    ("Give from {} to {} components.", "Indica de {} a {} componentes."),
    (
        "The components of run {} add up to more than the largest number there is.",
        "Los componentes de la corrida {} suman más que el número más grande que existe.",
    ),
    (
        "The components of run {} add up to {}: every run needs some of them.",
        "Los componentes de la corrida {} suman {}: cada corrida necesita algo de ellos.",
    ),
    (
        "The components' smallest shares add up to the whole blend, so there is nothing left to vary.",
        "Las proporciones mínimas de los componentes suman la mezcla completa, así que no queda nada que variar.",
    ),
    (
        "The model has {} terms, so the design needs at least {} runs.",
        "El modelo tiene {} términos, así que el diseño necesita al menos {} corridas.",
    ),
    ("The special cubic model needs at least three components.", "El modelo cúbico especial necesita al menos tres componentes."),
    // multi_vari.rs
    ("A multi-vari chart joins each group's mean or median.", "Una gráfica multi-vari une la media o la mediana de cada grupo."),
    ("A variability chart's model is nested or crossed.", "El modelo de una gráfica de variabilidad es anidado o cruzado."),
    ("{} takes 1 to {} factors.", "{} admite de 1 a {} factores."),
    ("{} takes 1 to {} levels a factor.", "{} admite de 1 a {} niveles por factor."),
    ("{} needs each value's level of every factor.", "{} necesita el nivel de cada valor en cada factor."),
    ("{} needs at least one value.", "{} necesita al menos un valor."),
    ("{} takes at most {} values.", "{} admite como máximo {} valores."),
    ("{} needs finite values.", "{} necesita valores finitos."),
    ("{} draws at most {} cells; these data have {}.", "{} dibuja como máximo {} celdas; estos datos tienen {}."),
    // The same messages with each chart's name spelled out, so that the name reads in Spanish too.
    ("A multi-vari chart takes 1 to {} factors.", "Una gráfica multi-vari admite de 1 a {} factores."),
    ("A variability chart takes 1 to {} factors.", "Una gráfica de variabilidad admite de 1 a {} factores."),
    ("A multi-vari chart takes 1 to {} levels a factor.", "Una gráfica multi-vari admite de 1 a {} niveles por factor."),
    ("A variability chart takes 1 to {} levels a factor.", "Una gráfica de variabilidad admite de 1 a {} niveles por factor."),
    (
        "A multi-vari chart needs each value's level of every factor.",
        "Una gráfica multi-vari necesita el nivel de cada valor en cada factor.",
    ),
    (
        "A variability chart needs each value's level of every factor.",
        "Una gráfica de variabilidad necesita el nivel de cada valor en cada factor.",
    ),
    ("A multi-vari chart needs at least one value.", "Una gráfica multi-vari necesita al menos un valor."),
    ("A variability chart needs at least one value.", "Una gráfica de variabilidad necesita al menos un valor."),
    ("A multi-vari chart takes at most {} values.", "Una gráfica multi-vari admite como máximo {} valores."),
    ("A variability chart takes at most {} values.", "Una gráfica de variabilidad admite como máximo {} valores."),
    ("A multi-vari chart needs finite values.", "Una gráfica multi-vari necesita valores finitos."),
    ("A variability chart needs finite values.", "Una gráfica de variabilidad necesita valores finitos."),
    (
        "A multi-vari chart draws at most {} cells; these data have {}.",
        "Una gráfica multi-vari dibuja como máximo {} celdas; estos datos tienen {}.",
    ),
    (
        "A variability chart draws at most {} cells; these data have {}.",
        "Una gráfica de variabilidad dibuja como máximo {} celdas; estos datos tienen {}.",
    ),
    // multivariate.rs
    ("A chart takes at most {} points.", "Una gráfica admite como máximo {} puntos."),
    ("A given covariance matrix is symmetric.", "Una matriz de covarianza dada es simétrica."),
    (
        "A given mean has {} values and a given covariance {} ({} rows of {}).",
        "Una media dada tiene {} valores y una covarianza dada {} ({} filas de {}).",
    ),
    ("A given |Σ| is above 0.", "Un |Σ| dado es mayor que 0."),
    ("A multivariate chart takes 2 to {} variables.", "Una gráfica multivariada admite de 2 a {} variables."),
    (
        "A subgroup's generalized variance is too large to chart.",
        "La varianza generalizada de un subgrupo es demasiado grande para graficarla.",
    ),
    (
        "A subgroup's generalized variance is too small to chart; record the variables in larger units.",
        "La varianza generalizada de un subgrupo es demasiado pequeña para graficarla; registra las variables en unidades más grandes.",
    ),
    ("A variable does not vary, so the covariance has no inverse.", "Una variable no varía, así que la covarianza no tiene inversa."),
    (
        "Each subgroup needs every variable in every row; remove or fill the missing values.",
        "Cada subgrupo necesita cada variable en cada fila; quita o completa los valores faltantes.",
    ),
    ("Each subgroup needs every variable.", "Cada subgrupo necesita cada variable."),
    ("For λ below 0.05, give the limit h.", "Para λ menor que 0.05, indica el límite h."),
    ("Give both the mean and the covariance, or neither.", "Indica tanto la media como la covarianza, o ninguna."),
    ("No limit h reaches that average run length.", "Ningún límite h alcanza esa longitud promedio de racha."),
    ("No limit h was found ({}).", "No se encontró ningún límite h ({})."),
    ("Parameters estimated from m observations need m above {}.", "Los parámetros estimados con m observaciones necesitan m mayor que {}."),
    (
        "That average run length is too short for any limit h; choose a longer one.",
        "Esa longitud promedio de racha es demasiado corta para cualquier límite h; elige una más larga.",
    ),
    (
        "The baseline is at least 1 point and at most every point.",
        "La base de referencia tiene al menos 1 punto y como máximo todos los puntos.",
    ),
    ("The baseline needs at least 2 subgroups.", "La base de referencia necesita al menos 2 subgrupos."),
    ("The baseline needs more subgroups for that many variables.", "La base de referencia necesita más subgrupos para tantas variables."),
    (
        "The baseline's generalized variance is 0: the variables are tied together in every subgroup.",
        "La varianza generalizada de la base de referencia es 0: las variables están ligadas entre sí en cada subgrupo.",
    ),
    ("The chart is a T², generalized variance or MEWMA chart.", "La gráfica es una gráfica T², de varianza generalizada o MEWMA."),
    ("The false-alarm rate α is above 0 and below 0.5.", "La tasa de falsas alarmas α es mayor que 0 y menor que 0.5."),
    ("The in-control average run length is 2 to 100000.", "La longitud promedio de racha bajo control va de 2 a 100000."),
    ("The limit h is above 0.", "El límite h es mayor que 0."),
    ("The limits' width K is above 0 and at most 10.", "El ancho K de los límites es mayor que 0 y como máximo 10."),
    (
        "The number of observations behind the parameters goes with a given mean and covariance.",
        "El número de observaciones detrás de los parámetros va con una media y una covarianza dadas.",
    ),
    (
        "The parameters need at least {} complete observations in the baseline.",
        "Los parámetros necesitan al menos {} observaciones completas en la base de referencia.",
    ),
    ("The parameters need more subgroups in the baseline.", "Los parámetros necesitan más subgrupos en la base de referencia."),
    ("The rows do not split into whole subgroups of that size.", "Las filas no se dividen en subgrupos completos de ese tamaño."),
    ("The subgroup size is at least {}.", "El tamaño del subgrupo es al menos {}."),
    (
        "The variables are tied together (one follows from the others), so the covariance has no inverse.",
        "Las variables están ligadas entre sí (una se deduce de las otras), así que la covarianza no tiene inversa.",
    ),
    ("The variables' columns have different lengths.", "Las columnas de las variables tienen longitudes distintas."),
    ("The weight λ is above 0 and at most 1.", "El peso λ es mayor que 0 y como máximo 1."),
    (
        "Too few subgroups estimated the parameters for that many variables.",
        "Muy pocos subgrupos estimaron los parámetros para tantas variables.",
    ),
    // nonparametrics.rs
    ("A row names a level the treatment or block does not have.", "Una fila nombra un nivel que el tratamiento o el bloque no tiene."),
    ("Choose at least one column.", "Elige al menos una columna."),
    ("Each block may have only one value for each treatment.", "Cada bloque puede tener solo un valor por tratamiento."),
    (
        "Each column needs at least one value, and every value must be finite.",
        "Cada columna necesita al menos un valor, y cada valor debe ser finito.",
    ),
    (
        "Each sample needs at least one value, and every value must be finite.",
        "Cada muestra necesita al menos un valor, y cada valor debe ser finito.",
    ),
    ("The confidence level must be from 50% to below 100%.", "El nivel de confianza debe ir de 50% a menos de 100%."),
    (
        "The differences between the samples are too large to work out.",
        "Las diferencias entre las muestras son demasiado grandes para calcularlas.",
    ),
    ("The hypothesized difference must be a number.", "La diferencia hipotética debe ser un número."),
    ("The hypothesized median must be a number.", "La mediana hipotética debe ser un número."),
    ("The test needs at least two levels with values.", "La prueba necesita al menos dos niveles con valores."),
    (
        "The test needs at least two treatments and two blocks with a value for every treatment.",
        "La prueba necesita al menos dos tratamientos y dos bloques con un valor para cada tratamiento.",
    ),
    ("The value to count runs about must be a number.", "El valor alrededor del cual contar las rachas debe ser un número."),
    // optimizer.rs
    ("A goal must be to maximize, minimize or hit a target.", "Una meta debe ser maximizar, minimizar o alcanzar un objetivo."),
    (
        "A model has too many combinations of its groups to optimize.",
        "Un modelo tiene demasiadas combinaciones de sus grupos para optimizarlo.",
    ),
    ("A model's coefficients are too large to optimize.", "Los coeficientes de un modelo son demasiado grandes para optimizarlo."),
    ("Choose at least one predictor.", "Elige al menos un predictor."),
    ("Choose at least one response.", "Elige al menos una respuesta."),
    (
        "Each continuous predictor must take at least two values, within the doubles' range.",
        "Cada predictor continuo debe tomar al menos dos valores, dentro del intervalo de los números de doble precisión.",
    ),
    (
        "Each goal needs its limits in order: lower below the target to maximize, the target below upper to minimize, and both for a target.",
        "Cada meta necesita sus límites en orden: el inferior por debajo del objetivo para maximizar, el objetivo por debajo del superior para minimizar, y ambos para un objetivo.",
    ),
    ("Each predictor must be in a term of the model.", "Cada predictor debe estar en un término del modelo."),
    ("Each term may hold at most two continuous predictors.", "Cada término puede tener como máximo dos predictores continuos."),
    ("Each weight and importance must be from 0.1 to 10.", "Cada peso e importancia debe ir de 0.1 a 10."),
    (
        "The categorical predictors may have at most {} combinations of their levels.",
        "Los predictores categóricos pueden tener como máximo {} combinaciones de sus niveles.",
    ),
    ("The confidence level must be between 0 and 100.", "El nivel de confianza debe estar entre 0 y 100."),
    ("The optimizer takes at most {} continuous predictors.", "El optimizador admite como máximo {} predictores continuos."),
    ("The optimizer takes at most {} responses.", "El optimizador admite como máximo {} respuestas."),
    ("The predictors must be numbers.", "Los predictores deben ser números."),
    // parts.rs
    (
        "The values add up to more than the largest number there is (about 1.8e308).",
        "Los valores suman más que el número más grande que existe (alrededor de 1.8e308).",
    ),
    (
        "These values are too close to 0 or too far apart to divide into intervals of equal width.",
        "Estos valores están demasiado cerca de 0 o demasiado separados para dividirlos en intervalos del mismo ancho.",
    ),
    (
        "Values beyond 1e150 in size are too large to work with here: record them in larger units (divide them all by the same power of ten).",
        "Los valores de magnitud mayor que 1e150 son demasiado grandes para trabajar con ellos aquí: regístralos en unidades más grandes (divídelos todos entre la misma potencia de diez).",
    ),
    (
        "Values that differ by less than 1e-150 are too close to work with here: record them in smaller units (multiply them all by the same power of ten).",
        "Los valores que difieren en menos de 1e-150 están demasiado cerca para trabajar con ellos aquí: regístralos en unidades más pequeñas (multiplícalos todos por la misma potencia de diez).",
    ),
    // power.rs
    ("Each comparison proportion must be between 0 and 1.", "Cada proporción de comparación debe estar entre 0 y 1."),
    ("Each difference must be a number.", "Cada diferencia debe ser un número."),
    ("Each largest difference between means must be 0 or more.", "Cada diferencia máxima entre medias debe ser de 0 en adelante."),
    ("Each ratio must be above 0.", "Cada cociente debe ser mayor que 0."),
    (
        "Each sample size must be a whole number from {} to 1,000,000,000.",
        "Cada tamaño de muestra debe ser un número entero de {} a 1,000,000,000.",
    ),
    (
        "Give values for two of sample sizes, effects and power values, and leave the third empty.",
        "Indica valores para dos de tamaños de muestra, efectos y valores de potencia, y deja vacío el tercero.",
    ),
    ("The number of levels must be a whole number from 2 to 1000.", "El número de niveles debe ser un número entero de 2 a 1000."),
    ("The test needs its alternative hypothesis.", "La prueba necesita su hipótesis alternativa."),
    ("The {} must be between 0 and 1.", "El valor ({}) debe estar entre 0 y 1."),
    ("There is no power calculation {}.", "No hay ningún cálculo de potencia {}."),
    // probability_plot.rs
    ("The Weibull fit did not converge.", "El ajuste de Weibull no convergió."),
    (
        "The Weibull fit found no shape: the values spread over too many powers of ten to fit one.",
        "El ajuste de Weibull no encontró una forma: los valores abarcan demasiadas potencias de diez para ajustar una.",
    ),
    ("There is no {} probability plot.", "No hay ninguna gráfica de probabilidad {}."),
    // quality_tools.rs
    (
        "The input is not what this command takes: a chart has neither values nor subgroups.",
        "La entrada no es la que este comando recibe: una gráfica no tiene ni valores ni subgrupos.",
    ),
    (
        "The range chart's limits are too large to count the possible values within them.",
        "Los límites de la gráfica de rangos son demasiado grandes para contar los valores posibles dentro de ellos.",
    ),
    // rare_events.rs
    (
        "A G or T chart takes test 1 and test 2, its run of 2 to 100 points.",
        "Una gráfica G o T lleva la prueba 1 y la prueba 2, su racha de 2 a 100 puntos.",
    ),
    (
        "A Weibull fit takes times above 0; a time of 0 needs the exponential distribution or a given shape and scale.",
        "Un ajuste de Weibull necesita tiempos mayores que 0; un tiempo de 0 necesita la distribución exponencial o una forma y escala dadas.",
    ),
    ("A given Weibull distribution needs both its shape and its scale.", "Una distribución de Weibull dada necesita su forma y su escala."),
    (
        "Every gap in the baseline is 0: there is no rate to chart.",
        "Cada intervalo de la base de referencia es 0: no hay ninguna tasa que graficar.",
    ),
    (
        "Every time in the baseline is 0: there is no rate to chart.",
        "Cada tiempo de la base de referencia es 0: no hay ninguna tasa que graficar.",
    ),
    ("The T chart's distribution is Weibull or exponential.", "La distribución de la gráfica T es Weibull o exponencial."),
    ("The Weibull shape and scale are above 0.", "La forma y la escala de Weibull son mayores que 0."),
    (
        "The baseline is at least 2 points and at most every point.",
        "La base de referencia tiene al menos 2 puntos y como máximo todos los puntos.",
    ),
    ("The chance of an event is above 0 and below 1.", "La probabilidad de un evento es mayor que 0 y menor que 1."),
    ("The chart is a G or a T chart.", "La gráfica es una gráfica G o T."),
    ("The limits are too large to chart.", "Los límites son demasiado grandes para graficarlos."),
    ("The mean time between events is above 0.", "El tiempo medio entre eventos es mayor que 0."),
    ("The opportunities between events are counts of 0 or more.", "Las oportunidades entre eventos son conteos de 0 en adelante."),
    ("The parameters need at least two values in the baseline.", "Los parámetros necesitan al menos dos valores en la base de referencia."),
    ("The times between events are 0 or more.", "Los tiempos entre eventos son de 0 en adelante."),
    (
        "The times do not vary, so no Weibull shape fits them; give the shape and scale.",
        "Los tiempos no varían, así que ninguna forma de Weibull se ajusta a ellos; indica la forma y la escala.",
    ),
    // regression.rs
    (
        "A fit of degree {} needs at least {} different values of the predictor.",
        "Un ajuste de grado {} necesita al menos {} valores distintos del predictor.",
    ),
    ("A fit of degree {} needs at least {} observations.", "Un ajuste de grado {} necesita al menos {} observaciones."),
    ("The confidence level must be between 0 and 100 percent.", "El nivel de confianza debe estar entre 0 y 100 por ciento."),
    ("The fitted line must be linear, quadratic or cubic.", "La línea ajustada debe ser lineal, cuadrática o cúbica."),
    (
        "The response and the predictor must have the same number of values.",
        "La respuesta y el predictor deben tener el mismo número de valores.",
    ),
    // resampling.rs
    (
        "That many resamples of these values is too much to work out here: keep the resamples times the values within 100,000,000.",
        "Tantas remuestras de estos valores son demasiado para calcularlas aquí: mantén las remuestras por los valores dentro de 100,000,000.",
    ),
    (
        "The number of resamples must be a whole number from 1 to 1,000,000.",
        "El número de remuestras debe ser un número entero de 1 a 1,000,000.",
    ),
    ("The seed must be a whole number from 0 to 9007199254740991.", "La semilla debe ser un número entero de 0 a 9007199254740991."),
    (
        "The standard deviation and variance need at least two values in each sample.",
        "La desviación estándar y la varianza necesitan al menos dos valores en cada muestra.",
    ),
    ("The values are too large to resample.", "Los valores son demasiado grandes para remuestrearlos."),
    ("Two samples are compared by their means or their medians.", "Dos muestras se comparan por sus medias o por sus medianas."),
    // response_surface.rs
    (
        "Each term must be a factor, a factor's square or two factors' interaction.",
        "Cada término debe ser un factor, el cuadrado de un factor o la interacción de dos factores.",
    ),
    ("Every response and factor setting must be a finite number.", "Cada respuesta y cada valor de factor deben ser números finitos."),
    ("Factor {} needs a low level below its high level.", "El factor {} necesita un nivel bajo por debajo de su nivel alto."),
    ("Give at least one term.", "Indica al menos un término."),
    ("Give each factor's low and high levels.", "Indica los niveles bajo y alto de cada factor."),
    ("The design needs at least two runs with a response.", "El diseño necesita al menos dos corridas con respuesta."),
    // sample_size.rs
    ("A one-sided bound needs a confidence level above 50%.", "Un límite unilateral necesita un nivel de confianza mayor que 50%."),
    ("Each margin of error must be above 0.", "Cada margen de error debe ser mayor que 0."),
    (
        "Each maximum acceptable percentage must be above the minimum and below 100.",
        "Cada porcentaje máximo aceptable debe estar por encima del mínimo y por debajo de 100.",
    ),
    (
        "Each sample size must be a whole number from 2 to 10,000,000.",
        "Cada tamaño de muestra debe ser un número entero de 2 a 10,000,000.",
    ),
    ("Give at most 100 values.", "Indica como máximo 100 valores."),
    (
        "The defects add up to more than 1,000,000,000,000,000, too many to work with.",
        "Los defectos suman más de 1,000,000,000,000,000, demasiados para trabajar con ellos.",
    ),
    (
        "Give margins of error or sample sizes, and leave the other empty.",
        "Indica márgenes de error o tamaños de muestra, y deja vacío lo otro.",
    ),
    (
        "Give maximum acceptable percentages or sample sizes, and leave the other empty.",
        "Indica porcentajes máximos aceptables o tamaños de muestra, y deja vacío lo otro.",
    ),
    (
        "The chance of covering more than the maximum must be below the confidence level.",
        "La probabilidad de cubrir más que el máximo debe estar por debajo del nivel de confianza.",
    ),
    (
        "The chance of covering more than the maximum must be between 0 and 1.",
        "La probabilidad de cubrir más que el máximo debe estar entre 0 y 1.",
    ),
    ("The length of observation must be above 0.", "La longitud de observación debe ser mayor que 0."),
    ("The minimum percentage must be between 0 and 100.", "El porcentaje mínimo debe estar entre 0 y 100."),
    ("The planning proportion must be between 0 and 1.", "La proporción de planeación debe estar entre 0 y 1."),
    ("The planning value must be above 0.", "El valor de planeación debe ser mayor que 0."),
    // special_charts.rs
    (
        "A Laney chart needs at least two subgroups with a count and a size.",
        "Una gráfica de Laney necesita al menos dos subgrupos con un conteo y un tamaño.",
    ),
    ("A Laney chart needs its counts.", "Una gráfica de Laney necesita sus conteos."),
    ("A Laney chart needs its subgroup sizes.", "Una gráfica de Laney necesita los tamaños de sus subgrupos."),
    ("A Z-MR chart needs a part for each value.", "Una gráfica Z-MR necesita una pieza para cada valor."),
    ("A Z-MR chart needs at least two values with a part.", "Una gráfica Z-MR necesita al menos dos valores con pieza."),
    ("A Z-MR chart needs its values.", "Una gráfica Z-MR necesita sus valores."),
    ("A chart takes at most {} values.", "Una gráfica admite como máximo {} valores."),
    ("A count of defectives is larger than its subgroup.", "Un conteo de defectuosos es mayor que su subgrupo."),
    ("A count or size is too large to chart.", "Un conteo o un tamaño es demasiado grande para graficarlo."),
    ("A known mean is not a number.", "Una media conocida no es un número."),
    ("A known standard deviation must be above 0.", "Una desviación estándar conocida debe ser mayor que 0."),
    ("A value is too far from its part's mean to chart.", "Un valor está demasiado lejos de la media de su pieza para graficarlo."),
    ("A zone chart needs at least two subgroups with values.", "Una gráfica de zonas necesita al menos dos subgrupos con valores."),
    ("An I-MR-R/S chart needs at least two subgroups with values.", "Una gráfica I-MR-R/S necesita al menos dos subgrupos con valores."),
    (
        "An I-MR-R/S chart needs subgroups of two or more values to see the variation within them.",
        "Una gráfica I-MR-R/S necesita subgrupos de dos o más valores para ver la variación dentro de ellos.",
    ),
    (
        "Counts must be 0 or more and subgroup sizes above 0.",
        "Los conteos deben ser de 0 en adelante y los tamaños de subgrupo mayores que 0.",
    ),
    (
        "Every subgroup has no defectives, or all are defective: there is no variation to chart.",
        "Ningún subgrupo tiene defectuosos, o todos son defectuosos: no hay variación que graficar.",
    ),
    (
        "Part {} has no two values in a row to estimate its standard deviation.",
        "La pieza {} no tiene dos valores seguidos para estimar su desviación estándar.",
    ),
    ("Part {} has two different known {}s.", "La pieza {} tiene dos valores conocidos distintos de {}."),
    (
        "Part {} shows no variation from one value to the next: give its standard deviation.",
        "La pieza {} no muestra variación de un valor al siguiente: indica su desviación estándar.",
    ),
    (
        "Relative to size takes the logarithm of each value, so every value must be above 0.",
        "Relativa al tamaño toma el logaritmo de cada valor, así que cada valor debe ser mayor que 0.",
    ),
    (
        "Relative to size works on the logarithms of the data, so it takes no known means or standard deviations.",
        "Relativa al tamaño trabaja con los logaritmos de los datos, así que no lleva medias ni desviaciones estándar conocidas.",
    ),
    (
        "The chart is a Laney P′, Laney U′, Z-MR, I-MR-R/S or zone chart.",
        "La gráfica es una gráfica P′ de Laney, U′ de Laney, Z-MR, I-MR-R/S o de zonas.",
    ),
    ("The chart needs its subgroups.", "La gráfica necesita sus subgrupos."),
    ("The chart within subgroups is an R or an S chart.", "La gráfica dentro de los subgrupos es una gráfica R o S."),
    (
        "The data show no variation to set the zones by; give the process standard deviation.",
        "Los datos no muestran variación para fijar las zonas; indica la desviación estándar del proceso.",
    ),
    ("The data show no variation within subgroups.", "Los datos no muestran variación dentro de los subgrupos."),
    (
        "The four weights are 0 or more, each at least the one before, and the last above 0.",
        "Los cuatro pesos son de 0 en adelante, cada uno al menos igual al anterior, y el último mayor que 0.",
    ),
    ("The mean is not a number.", "La media no es un número."),
    ("The moving ranges need two subgroups in a row with values.", "Los rangos móviles necesitan dos subgrupos seguidos con valores."),
    ("The moving ranges need two values in a row.", "Los rangos móviles necesitan dos valores seguidos."),
    ("The proportion must be above 0 and below 1.", "La proporción debe ser mayor que 0 y menor que 1."),
    ("The rate must be above 0.", "La tasa debe ser mayor que 0."),
    (
        "The run of part {} starting at row {} has no two values in a row to estimate its standard deviation.",
        "La racha de la pieza {} que empieza en la fila {} no tiene dos valores seguidos para estimar su desviación estándar.",
    ),
    (
        "The standard deviation needs two values of one part in a row.",
        "La desviación estándar necesita dos valores seguidos de una misma pieza.",
    ),
    ("The tests are numbered 1 to 8, each with a K from 1 to 100.", "Las pruebas van numeradas del 1 al 8, cada una con una K de 1 a 100."),
    (
        "The z-scores do not vary from one subgroup to the next: give σ_z.",
        "Las puntuaciones z no varían de un subgrupo al siguiente: indica σ_z.",
    ),
    ("There are no defects in the data: there is no variation to chart.", "No hay defectos en los datos: no hay variación que graficar."),
    ("There must be one part for each value.", "Debe haber una pieza para cada valor."),
    ("There must be one subgroup size for each count.", "Debe haber un tamaño de subgrupo para cada conteo."),
    (
        "σ is estimated as a constant, relative to size, by parts or by runs.",
        "σ se estima como constante, relativa al tamaño, por piezas o por corridas.",
    ),
    ("σ_z must be above 0.", "σ_z debe ser mayor que 0."),
    ("σ_z needs two subgroups in a row with counts.", "σ_z necesita dos subgrupos seguidos con conteos."),
    // graph_builder.rs, and the filter's refusal by its builder.
    ("This graph needs a column of numbers for Y.", "Esta gráfica necesita una columna de números para Y."),
    ("The graph builder takes at most {} columns for Y.", "El generador de gráficas toma como máximo {} columnas para Y."),
    ("A scatterplot needs a column of numbers for X.", "Una gráfica de dispersión necesita una columna de números para X."),
    ("A heat map needs a column for X and one for the color.", "Un mapa de calor necesita una columna para X y otra para el color."),
    ("This graph needs a column for X.", "Esta gráfica necesita una columna para X."),
    ("No row has a value for every column chosen.", "Ninguna fila tiene un valor en cada columna elegida."),
    (
        "X has {} different values, and this graph takes at most {} along its axis.",
        "X tiene {} valores distintos, y esta gráfica admite como máximo {} a lo largo de su eje.",
    ),
    (
        "The color column has {} different values, and this graph takes at most {}.",
        "La columna del color tiene {} valores distintos, y esta gráfica admite como máximo {}.",
    ),
    (
        "An individual value plot takes at most {} values: draw a boxplot or a histogram of so many.",
        "Una gráfica de valores individuales admite como máximo {} valores: para tantos, dibuja una gráfica de caja o un histograma.",
    ),
    (
        "Points with a size of their own are readable up to {}: take the size away.",
        "Los puntos con tamaño propio se leen bien hasta {}: quita el tamaño.",
    ),
    ("The filter leaves no rows to draw.", "El filtro no deja filas para dibujar."),
    // heatmap.rs
    (
        "A heatmap takes at most {} categories on each axis; these data have {}.",
        "Un mapa de calor toma como máximo {} categorías en cada eje; estos datos tienen {}.",
    ),
    ("The scale's center and ends must be finite numbers.", "El centro y los extremos de la escala deben ser números finitos."),
    ("The low end of the scale must be below the high end.", "El extremo bajo de la escala debe ser menor que el alto."),
    ("No row has a row category, a column category and a value.", "Ninguna fila tiene categoría de fila, categoría de columna y valor."),
    (
        "A standard deviation needs at least two values in a cell, and no cell has two.",
        "Una desviación estándar necesita al menos dos valores en una celda, y ninguna tiene dos.",
    ),
    ("The values are too large to work out.", "Los valores son demasiado grandes para calcularlos."),
    // correlation_map.rs
    ("A correlogram takes 2 to {} columns.", "Un correlograma toma de 2 a {} columnas."),
    (
        "No pair of columns has two rows with different values in both.",
        "Ningún par de columnas tiene dos filas con valores distintos en ambas.",
    ),
    // tabulated.rs
    ("Tabulated statistics take one to three factors.", "Las estadísticas tabuladas toman de uno a tres factores."),
    ("Choose at least one variable and one statistic.", "Elige al menos una variable y un estadístico."),
    ("No row has a level of every factor.", "Ninguna fila tiene un nivel de cada factor."),
    (
        "Tabulated statistics take at most {} rows, {} columns and {} layers.",
        "Las estadísticas tabuladas toman como máximo {} filas, {} columnas y {} capas.",
    ),
    (
        "The tables would have more than {} cells; choose fewer factors or variables.",
        "Las tablas tendrían más de {} celdas; elige menos factores o variables.",
    ),
    (
        "These choices make {} tables, and a result holds at most {}; choose fewer.",
        "Estas opciones hacen {} tablas, y un resultado lleva {} como máximo; elige menos.",
    ),
    ("The values are too large to add up.", "Los valores son demasiado grandes para sumarlos."),
    // surface_grid.rs
    ("Give at least 3 rows with X, Y and Z.", "Indica al menos 3 filas con X, Y y Z."),
    ("Give at most {} contour levels.", "Indica como máximo {} niveles de contorno."),
    ("The mesh must have from {} to {} nodes a side.", "La malla debe tener de {} a {} nodos por lado."),
    ("X and Y each need at least two different values.", "X y Y necesitan cada una al menos dos valores distintos."),
    ("X, Y and Z must be finite numbers.", "X, Y y Z deben ser números finitos."),
    ("X, Y or Z spans too wide a range to draw.", "X, Y o Z abarca un intervalo demasiado amplio para dibujarlo."),
    // tables.rs
    ("A row names a level the variable does not have.", "Una fila nombra un nivel que la variable no tiene."),
    ("A variable may have at most {} levels.", "Una variable puede tener como máximo {} niveles."),
    ("Choose at least one column to tally.", "Elige al menos una columna para contar."),
    ("Each count needs its test proportion.", "Cada conteo necesita su proporción de prueba."),
    ("Give either the counts or a column of categories.", "Indica los conteos o bien una columna de categorías."),
    ("Give one test proportion for each of the {} categories.", "Indica una proporción de prueba para cada una de las {} categorías."),
    ("Give the test proportions.", "Indica las proporciones de prueba."),
    ("The counts add up to more than 9,007,199,254,740,992.", "Los conteos suman más de 9,007,199,254,740,992."),
    ("The historical counts must be above 0.", "Los conteos históricos deben ser mayores que 0."),
    ("The table has no counts.", "La tabla no tiene conteos."),
    ("The table may have at most {} cells.", "La tabla puede tener como máximo {} celdas."),
    ("The test needs at least one category.", "La prueba necesita al menos una categoría."),
    ("Every count is 0, so there is nothing to test.", "Todos los conteos son 0, así que no hay nada que probar."),
    ("The test proportions must add up to 1.", "Las proporciones de prueba deben sumar 1."),
    ("The test proportions must be above 0.", "Las proporciones de prueba deben ser mayores que 0."),
    (
        "The {} must be whole numbers from 0 to 1,000,000,000,000,000.",
        "Los valores ({}) deben ser números enteros de 0 a 1,000,000,000,000,000.",
    ),
    // taguchi.rs
    (
        "A nominal-is-best ratio needs at least two response columns, to see the spread.",
        "Una razón nominal es mejor necesita al menos dos columnas de respuesta, para ver la dispersión.",
    ),
    ("A row's level is past its factor's levels.", "El nivel de una fila rebasa los niveles de su factor."),
    ("At least two rows need every factor and every response.", "Al menos dos filas necesitan cada factor y cada respuesta."),
    ("Each factor needs from 2 to {} levels.", "Cada factor necesita de 2 a {} niveles."),
    ("Every column needs the same number of rows.", "Cada columna necesita el mismo número de filas."),
    ("Give from 1 to {} response columns.", "Indica de 1 a {} columnas de respuesta."),
    ("The significance level must lie between 0 and 1.", "El nivel de significancia debe estar entre 0 y 1."),
    // time_weighted.rs
    (
        "A time-weighted chart needs at least two subgroups with values.",
        "Una gráfica ponderada en el tiempo necesita al menos dos subgrupos con valores.",
    ),
    ("The chart is a moving average, EWMA or CUSUM chart.", "La gráfica es una gráfica de promedio móvil, EWMA o CUSUM."),
    (
        "The reference value is 0 or more, and the decision interval above 0.",
        "El valor de referencia es de 0 en adelante, y el intervalo de decisión mayor que 0.",
    ),
    (
        "The span is 2 to 100 subgroups, and the limits' width above 0.",
        "La amplitud es de 2 a 100 subgrupos, y el ancho de los límites mayor que 0.",
    ),
    ("The target is not a number.", "El objetivo no es un número."),
    (
        "The weight is above 0 and at most 1, and the limits' width above 0.",
        "El peso es mayor que 0 y como máximo 1, y el ancho de los límites mayor que 0.",
    ),
    // tolerance_parallelogram.rs
    (
        "A realistic tolerance parallelogram needs an output for each value of the cause.",
        "Un paralelogramo de tolerancia realista necesita una salida para cada valor de la causa.",
    ),
    ("A realistic tolerance parallelogram needs at least 3 pairs.", "Un paralelogramo de tolerancia realista necesita al menos 3 pares."),
    ("A realistic tolerance parallelogram takes at most {} pairs.", "Un paralelogramo de tolerancia realista admite como máximo {} pares."),
    (
        "A realistic tolerance parallelogram needs finite values no larger than 1e150 in size.",
        "Un paralelogramo de tolerancia realista necesita valores finitos no mayores que 1e150 en tamaño.",
    ),
    (
        "A realistic tolerance parallelogram needs the output's lower or upper specification limit.",
        "Un paralelogramo de tolerancia realista necesita el límite de especificación inferior o superior de la salida.",
    ),
    ("The band's number of standard deviations must be above 0.", "El número de desviaciones estándar de la banda debe ser mayor que 0."),
    (
        "A realistic tolerance parallelogram's band is k standard deviations, the largest residual or a prediction interval.",
        "La banda de un paralelogramo de tolerancia realista es de k desviaciones estándar, el residuo más grande o un intervalo de predicción.",
    ),
    (
        "A realistic tolerance parallelogram needs the cause to take more than one value.",
        "Un paralelogramo de tolerancia realista necesita que la causa tome más de un valor.",
    ),
    // tolerance_sampling.rs
    ("A sample is no larger than the lot.", "Una muestra no es mayor que el lote."),
    ("A sample takes at most 1,000,000 values.", "Una muestra admite como máximo 1,000,000 de valores."),
    (
        "Each plan is a sample size of 1 or more and an acceptance number below it.",
        "Cada plan es un tamaño de muestra de 1 en adelante y un número de aceptación menor que él.",
    ),
    (
        "Each plan is a sample size of 2 or more and a critical distance k.",
        "Cada plan es un tamaño de muestra de 2 en adelante y una distancia crítica k.",
    ),
    ("Every value is a finite number.", "Cada valor es un número finito."),
    ("Give 1 to 10 plans to compare.", "Indica de 1 a 10 planes para comparar."),
    (
        "Give the samples, or the sample size, mean and standard deviation.",
        "Indica las muestras, o bien el tamaño de muestra, la media y la desviación estándar.",
    ),
    ("No critical distance k was found for this plan.", "No se encontró ninguna distancia crítica k para este plan."),
    (
        "No plan meets both risks; widen the gap between the AQL and the RQL, or raise a risk.",
        "Ningún plan cumple ambos riesgos; amplía la distancia entre el NCA y el NCR, o sube un riesgo.",
    ),
    ("The AQL is above 0 and below the RQL, and the RQL below 100%.", "El NCA es mayor que 0 y menor que el NCR, y el NCR menor que 100%."),
    ("The confidence level is between 0 and 100.", "El nivel de confianza está entre 0 y 100."),
    ("The hypergeometric distribution needs the lot size.", "La distribución hipergeométrica necesita el tamaño del lote."),
    ("The lot size is a whole number of at least 2.", "El tamaño del lote es un número entero de 2 en adelante."),
    (
        "The percentage of the population to cover is at least 1 and below 100.",
        "El porcentaje de la población por cubrir es al menos 1 y menor que 100.",
    ),
    ("The producer's and consumer's risks are between 0 and 0.5.", "Los riesgos del productor y del consumidor están entre 0 y 0.5."),
    ("The sample size is a whole number of at least 2.", "El tamaño de muestra es un número entero de 2 en adelante."),
    ("The standard deviation is 0 or more.", "La desviación estándar es de 0 en adelante."),
    (
        "These levels are too close for a plan by variables; widen the gap between the AQL and the RQL.",
        "Estos niveles están demasiado cerca para un plan por variables; amplía la distancia entre el NCA y el NCR.",
    ),
    ("{} needs at least 2 values.", "{} necesita al menos 2 valores."),
    // vda5.rs
    ("A budget takes at most {} components.", "Un presupuesto admite como máximo {} componentes."),
    (
        "A component is a standard deviation, an expanded uncertainty, limits, a resolution or a repeatability.",
        "Un componente es una desviación estándar, una incertidumbre expandida, límites, una resolución o una repetibilidad.",
    ),
    ("A component is too large to work with.", "Un componente es demasiado grande para trabajar con él."),
    (
        "An expanded uncertainty's coverage factor must be above 0.",
        "El factor de cobertura de una incertidumbre expandida debe ser mayor que 0.",
    ),
    (
        "Each component belongs to the measurement system (ms) or the measurement process (mp).",
        "Cada componente pertenece al sistema de medición (ms) o al proceso de medición (mp).",
    ),
    ("Each component's value must be a number of 0 or more.", "El valor de cada componente debe ser un número de 0 en adelante."),
    (
        "Give at least one component of the measurement system, or readings of a reference standard.",
        "Indica al menos un componente del sistema de medición, o lecturas de un patrón de referencia.",
    ),
    ("Give both specification limits or the tolerance's width.", "Indica ambos límites de especificación o el ancho de la tolerancia."),
    ("Give the reference standard's value for its readings.", "Indica el valor del patrón de referencia para sus lecturas."),
    ("The coverage factor must be above 0.", "El factor de cobertura debe ser mayor que 0."),
    ("The largest {} must lie between 0% and 100%.", "El {} máximo debe estar entre 0% y 100%."),
    ("The reference needs at least two readings, each a number.", "La referencia necesita al menos dos lecturas, cada una un número."),
    ("The study takes at most {} readings.", "El estudio admite como máximo {} lecturas."),
    ("The tolerance is too large to work with.", "La tolerancia es demasiado grande para trabajar con ella."),
    // pre_control.rs
    ("Give at least one specification limit.", "Indica al menos un límite de especificación."),
    (
        "With both limits the zones come from the tolerance; leave the target out.",
        "Con ambos límites las zonas salen de la tolerancia; deja fuera el objetivo.",
    ),
    (
        "With only an upper limit, the target (0 if none is given) must be below it.",
        "Con solo un límite superior, el objetivo (0 si no se indica) debe estar por debajo de él.",
    ),
    ("With only a lower limit, give a target above it.", "Con solo un límite inferior, indica un objetivo por encima de él."),
    (
        "The tolerance is too wide or too narrow to work with.",
        "La tolerancia es demasiado ancha o demasiado estrecha para trabajar con ella.",
    ),
    ("Pre-Control takes at most {} readings.", "El precontrol admite como máximo {} lecturas."),
    ("Give at least one reading.", "Indica al menos una lectura."),
    // oee.rs
    ("The time units are seconds, minutes or hours.", "Las unidades de tiempo son segundos, minutos u horas."),
    ("Give the downtime or its breakdowns and setups, not both.", "Indica el tiempo de paro o sus averías y preparaciones, no ambos."),
    ("The columns must have the same number of rows.", "Las columnas deben tener el mismo número de filas."),
    ("The calculator takes at most {} rows.", "La calculadora admite como máximo {} filas."),
    ("In row {}, the planned time must be above 0.", "En la fila {}, el tiempo planificado debe ser mayor que 0."),
    ("In row {}, a loss must be 0 or more.", "En la fila {}, una pérdida debe ser de 0 en adelante."),
    (
        "In row {}, the downtime takes the whole planned time or more.",
        "En la fila {}, el tiempo de paro ocupa todo el tiempo planificado o más.",
    ),
    ("In row {}, the ideal cycle time must be above 0.", "En la fila {}, el tiempo de ciclo ideal debe ser mayor que 0."),
    ("In row {}, the total count must be above 0.", "En la fila {}, la cantidad total debe ser mayor que 0."),
    (
        "In row {}, the good count must lie between 0 and the total count.",
        "En la fila {}, la cantidad buena debe estar entre 0 y la cantidad total.",
    ),
    (
        "In row {}, the startup rejects are more than all the rejects.",
        "En la fila {}, los rechazos de arranque son más que todos los rechazos.",
    ),
    (
        "In row {}, the small stops take more than the run time.",
        "En la fila {}, las paradas menores ocupan más que el tiempo de operación.",
    ),
    ("In row {}, the numbers are too large to work with.", "En la fila {}, los números son demasiado grandes para trabajar con ellos."),
    (
        "Give at least one row with the planned time, the ideal cycle time and the total and good counts.",
        "Indica al menos una fila con el tiempo planificado, el tiempo de ciclo ideal y las cantidades total y buena.",
    ),
    // cluster.rs
    (
        "The final partition's number of clusters is a whole number, 1 or more.",
        "El número de conglomerados de la partición final es un número entero, de 1 en adelante.",
    ),
    (
        "The final partition asks for {} clusters, but only {} items have every value.",
        "La partición final pide {} conglomerados, pero solo {} elementos tienen todos los valores.",
    ),
    ("Give the final partition's similarity level.", "Indica el nivel de similitud de la partición final."),
    (
        "The final partition is by a number of clusters or a similarity level.",
        "La partición final es por un número de conglomerados o por un nivel de similitud.",
    ),
    (
        "The linkage is single, complete, average, centroid, median, McQuitty or Ward.",
        "El enlace es simple, completo, promedio, centroide, mediana, McQuitty o Ward.",
    ),
    ("Clustering takes 2 to {} columns.", "El análisis de conglomerados admite de 2 a {} columnas."),
    ("Clustering needs finite values.", "El análisis de conglomerados necesita valores finitos."),
    (
        "The distance is Euclidean, squared Euclidean, Manhattan, Pearson or squared Pearson.",
        "La distancia es euclidiana, euclidiana al cuadrado, Manhattan, Pearson o Pearson al cuadrado.",
    ),
    (
        "Cluster observations needs at least 2 rows with a value in every column.",
        "El conglomerado de observaciones necesita al menos 2 filas con un valor en cada columna.",
    ),
    (
        "Cluster observations takes at most {} observations; these data have {}.",
        "El conglomerado de observaciones admite como máximo {} observaciones; estos datos tienen {}.",
    ),
    (
        "Standardizing needs every column to vary; column {} has one value in every row used.",
        "Estandarizar necesita que cada columna varíe; la columna {} tiene un solo valor en todas las filas usadas.",
    ),
    (
        "Pearson distance needs every column to vary; column {} has one value in every row used.",
        "La distancia de Pearson necesita que cada columna varíe; la columna {} tiene un solo valor en todas las filas usadas.",
    ),
    (
        "The values are too far apart to measure distances between them; record them in other units.",
        "Los valores están demasiado alejados para medir distancias entre ellos; regístralos en otras unidades.",
    ),
    (
        "The distance between variables is 1 − r (correlation) or 1 − |r| (absolute correlation).",
        "La distancia entre variables es 1 − r (correlación) o 1 − |r| (correlación absoluta).",
    ),
    (
        "Cluster variables needs at least 2 rows with a value in every column.",
        "El conglomerado de variables necesita al menos 2 filas con un valor en cada columna.",
    ),
    (
        "Cluster variables takes at most {} rows; these data have {}.",
        "El conglomerado de variables admite como máximo {} filas; estos datos tienen {}.",
    ),
    (
        "A correlation needs every column to vary; column {} has one value in every row used.",
        "Una correlación necesita que cada columna varíe; la columna {} tiene un solo valor en todas las filas usadas.",
    ),
    // smoothing.rs
    ("The method is moving-average, single or double.", "El método es moving-average, single o double."),
    ("A series takes at most {} values.", "Una serie admite como máximo {} valores."),
    (
        "A time series needs a value in every period: fill in or remove the missing values.",
        "Una serie de tiempo necesita un valor en cada periodo: completa o quita los valores faltantes.",
    ),
    ("A moving average needs more values than its length.", "Un promedio móvil necesita más valores que su longitud."),
    ("Single exponential smoothing needs at least 3 values.", "La suavización exponencial simple necesita al menos 3 valores."),
    ("Double exponential smoothing needs at least 4 values.", "La suavización exponencial doble necesita al menos 4 valores."),
    ("Ask for at most {} forecasts.", "Pide como máximo {} pronósticos."),
    (
        "The values are too far apart, or too close together, to work with: record them in other units.",
        "Los valores están demasiado separados, o demasiado juntos, para trabajar con ellos: regístralos en otras unidades.",
    ),
    (
        "The length of the moving average must be a whole number of 1 or more.",
        "La longitud del promedio móvil debe ser un número entero de 1 en adelante.",
    ),
    (
        "Every value is the same, so every weight fits them exactly: give a weight.",
        "Todos los valores son iguales, así que cualquier ponderación los ajusta exactamente: indica una ponderación.",
    ),
    ("The weight must lie between 0 and 1.", "La ponderación debe estar entre 0 y 1."),
    (
        "The values lie on a straight line, so every pair of weights fits them exactly: give the weights.",
        "Los valores están sobre una línea recta, así que cualquier par de ponderaciones los ajusta exactamente: indica las ponderaciones.",
    ),
    ("The weights must lie between 0 and 1.", "Las ponderaciones deben estar entre 0 y 1."),
    (
        "The forecasts' origin must be a period from the moving average's length to the last.",
        "El origen de los pronósticos debe ser un periodo desde la longitud del promedio móvil hasta el último.",
    ),
    (
        "The forecasts' origin must be a period from 1 to the last.",
        "El origen de los pronósticos debe ser un periodo desde 1 hasta el último.",
    ),
    ("The input's method is not the one this command runs.", "El método de la entrada no es el que ejecuta este comando."),
    // Messages a helper fills with a word of its own, spelled out so that the word reads in Spanish too.
    ("The hypothesized standard deviation is not above 0.", "La desviación estándar hipotética no es mayor que 0."),
    ("The hypothesized ratio is not above 0.", "El cociente hipotético no es mayor que 0."),
    (
        "Each number of acceptances must be a whole number of 0 or more.",
        "Cada número de aceptaciones debe ser un número entero de 0 en adelante.",
    ),
    ("Each number of trials must be a whole number of 0 or more.", "Cada número de ensayos debe ser un número entero de 0 en adelante."),
    ("The hypothesized proportion must be between 0 and 1.", "La proporción hipotética debe estar entre 0 y 1."),
    ("The baseline proportion must be between 0 and 1.", "La proporción de referencia debe estar entre 0 y 1."),
    ("Part {} has two different known means.", "La pieza {} tiene dos medias conocidas distintas."),
    ("Part {} has two different known standard deviations.", "La pieza {} tiene dos desviaciones estándar conocidas distintas."),
    (
        "The frequencies must be whole numbers from 0 to 1,000,000,000,000,000.",
        "Las frecuencias deben ser números enteros de 0 a 1,000,000,000,000,000.",
    ),
    (
        "The counts must be whole numbers from 0 to 1,000,000,000,000,000.",
        "Los conteos deben ser números enteros de 0 a 1,000,000,000,000,000.",
    ),
    ("The largest resolution must lie between 0% and 100%.", "La resolución máxima debe estar entre 0% y 100%."),
    // EMP crossed runs the crossed gage R&R study's checks and names itself in their messages (emp.rs).
    ("An EMP study needs at least 2 parts.", "Un estudio EMP necesita al menos 2 piezas."),
    (
        "An EMP study needs each part measured at least twice by each operator.",
        "Un estudio EMP necesita que cada operador mida cada pieza al menos dos veces.",
    ),
    (
        "An EMP study needs every operator to measure every part the same number of times.",
        "Un estudio EMP necesita que cada operador mida cada pieza el mismo número de veces.",
    ),
    ("An EMP study takes at most {} measurements.", "Un estudio EMP admite como máximo {} mediciones."),
    // P5: components search and variables search (dominant_search.rs).
    ("The search is a components search or a variables search.", "La búsqueda es una búsqueda de componentes o una búsqueda de variables."),
    ("The input's search is not the one this command runs.", "La búsqueda de la entrada no es la que ejecuta este comando."),
    ("A search takes at most {} runs.", "Una búsqueda admite como máximo {} corridas."),
    (
        "Each run's stage must be 1 (the best and worst as built and rebuilt), 2 (a swap) or 3 (the capping run).",
        "La etapa de cada corrida debe ser 1 (la mejor y la peor tal como se armaron y rearmaron), 2 (un intercambio) o 3 (la corrida de confirmación).",
    ),
    ("A result is too large to work with.", "Un resultado es demasiado grande para trabajar con él."),
    (
        "Each stage 1 run needs both results, the best one's and the worst one's.",
        "Cada corrida de la etapa 1 necesita los dos resultados, el de la mejor y el de la peor.",
    ),
    (
        "Stage 1 needs from 2 to {} runs, each with the best one's and the worst one's result (usually 3).",
        "La etapa 1 necesita de 2 a {} corridas, cada una con el resultado de la mejor y el de la peor (normalmente 3).",
    ),
    (
        "Each swap (stage 2 or 3) needs the name of what was swapped.",
        "Cada intercambio (etapa 2 o 3) necesita el nombre de lo que se intercambió.",
    ),
    ("A search takes at most 100 different things swapped.", "Una búsqueda admite como máximo 100 cosas distintas intercambiadas."),
    // P5: the concentration chart (concentration.rs).
    ("The counts must be whole numbers of 0 or more.", "Los conteos deben ser números enteros de 0 en adelante."),
    ("Choose the column of zones.", "Elige la columna de zonas."),
    ("A row names a zone the column does not have.", "Una fila nombra una zona que la columna no tiene."),
    ("A concentration chart needs at least 2 zones.", "Una gráfica de concentración necesita al menos 2 zonas."),
    ("A concentration chart takes at most {} zones.", "Una gráfica de concentración admite como máximo {} zonas."),
    ("Each zone's area must be above 0.", "El área de cada zona debe ser mayor que 0."),
    ("A zone is given two different areas.", "Una zona tiene dos áreas distintas."),
    ("Give every zone its area, or no areas at all.", "Indica el área de cada zona, o ninguna."),
    ("Choose the x and y columns.", "Elige las columnas x e y."),
    (
        "The grid takes from 1 to {} columns and rows, at least 2 cells in all.",
        "La cuadrícula admite de 1 a {} columnas y filas, al menos 2 celdas en total.",
    ),
    ("A position is too large to work with.", "Una posición es demasiado grande para trabajar con ella."),
    ("No defect has both its x and its y.", "Ningún defecto tiene a la vez su x y su y."),
    (
        "The part's extent must run from a lower to a higher number on each side; give it when every defect sits on one line.",
        "La extensión de la pieza debe ir de un número menor a uno mayor en cada lado; indícala cuando todos los defectos estén en una línea.",
    ),
    ("The defects are given by zone or on a grid.", "Los defectos se dan por zona o en una cuadrícula."),
    (
        "A concentration chart takes at most 1,000,000,000 defects.",
        "Una gráfica de concentración admite como máximo 1,000,000,000 defectos.",
    ),
    ("There are no defects to chart.", "No hay defectos que graficar."),
    ("The simulations must be a whole number from 100 to 1,000,000.", "Las simulaciones deben ser un número entero de 100 a 1,000,000."),
    // trend_analysis.rs and decomposition.rs (P9)
    (
        "The model is linear, quadratic, exponential growth or an S-curve.",
        "El modelo es lineal, cuadrático, de crecimiento exponencial o una curva S.",
    ),
    ("The number of forecasts is a whole number, 0 or more.", "El número de pronósticos es un número entero, 0 o más."),
    ("Trend analysis takes at most {} values.", "El análisis de tendencia admite como máximo {} valores."),
    ("The forecast origin is a row from 1 to {}, the last value.", "El origen del pronóstico es una fila de 1 a {}, el último valor."),
    (
        "This model needs at least {} values before the forecast origin.",
        "Este modelo necesita al menos {} valores antes del origen del pronóstico.",
    ),
    (
        "Exponential growth and the S-curve need every value above 0.",
        "El crecimiento exponencial y la curva S necesitan todos los valores mayores que 0.",
    ),
    ("The fitted trend is too large to work with.", "La tendencia ajustada es demasiado grande para trabajar con ella."),
    ("The values are too far apart to work with.", "Los valores están demasiado separados para trabajar con ellos."),
    (
        "The values fitted fall at too few distinct times for this model.",
        "Los valores ajustados caen en muy pocos tiempos distintos para este modelo.",
    ),
    ("The exponential growth has no best fit to these data.", "El crecimiento exponencial no tiene un mejor ajuste para estos datos."),
    (
        "The S-curve has no best fit to these data: they do not rise or fall toward a level. Try the exponential growth or the quadratic model.",
        "La curva S no tiene un mejor ajuste para estos datos: no suben ni bajan hacia un nivel. Prueba el crecimiento exponencial o el modelo cuadrático.",
    ),
    (
        "The S-curve has no best fit to these data: they do not rise or fall toward a level.",
        "La curva S no tiene un mejor ajuste para estos datos: no suben ni bajan hacia un nivel.",
    ),
    ("The model is multiplicative or additive.", "El modelo es multiplicativo o aditivo."),
    (
        "The components are the trend and the seasonal pattern, or the seasonal pattern only.",
        "Los componentes son la tendencia y el patrón estacional, o solo el patrón estacional.",
    ),
    ("The seasonal length is a whole number from 2 to {}.", "La longitud estacional es un número entero de 2 a {}."),
    (
        "The first value's place in the season is a whole number from 1 to {}.",
        "El lugar del primer valor en la estación es un número entero de 1 a {}.",
    ),
    ("Decomposition takes at most {} values.", "La descomposición admite como máximo {} valores."),
    (
        "Decomposition needs every value of the series; row {} is missing. Fill it in or start the series after it.",
        "La descomposición necesita todos los valores de la serie; falta la fila {}. Complétala o empieza la serie después de ella.",
    ),
    (
        "Decomposition needs at least two full seasons, {} values.",
        "La descomposición necesita al menos dos estaciones completas, {} valores.",
    ),
    (
        "A multiplicative decomposition needs every value above 0; use the additive model.",
        "Una descomposición multiplicativa necesita todos los valores mayores que 0; usa el modelo aditivo.",
    ),
    (
        "The seasonal medians add up to 0 or less, so they cannot be scaled to average 1.",
        "Las medianas estacionales suman 0 o menos, así que no se pueden escalar para promediar 1.",
    ),
    // P9: autocorrelation, partial autocorrelation and cross correlation (correlogram.rs).
    ("The {} must be a whole number.", "El {} debe ser un número entero."),
    ("The number of lags must be a whole number.", "El número de rezagos debe ser un número entero."),
    ("The lag of the differences must be a whole number.", "El rezago de las diferencias debe ser un número entero."),
    ("A series may hold at most {} values.", "Una serie admite como máximo {} valores."),
    ("The series has no values.", "La serie no tiene valores."),
    (
        "The series has a missing value in row {}; the readings must be evenly spaced, so fill the gap or shorten the series.",
        "La serie tiene un valor faltante en la fila {}; las lecturas deben estar igualmente espaciadas, así que llena el hueco o acorta la serie.",
    ),
    ("Differences at lag {} need at least {} values.", "Las diferencias en el rezago {} necesitan al menos {} valores."),
    ("The differences are too large to work with.", "Las diferencias son demasiado grandes para trabajar con ellas."),
    ("A series needs at least {} values.", "Una serie necesita al menos {} valores."),
    (
        "Every difference is the same, so the series has no pattern to measure.",
        "Todas las diferencias son iguales, así que la serie no tiene un patrón que medir.",
    ),
    (
        "Every value is the same, so the series has no pattern to measure.",
        "Todos los valores son iguales, así que la serie no tiene un patrón que medir.",
    ),
    ("With {} values, ask for 1 to {} lags.", "Con {} valores, pide de 1 a {} rezagos."),
    (
        "The two series must have the same number of values (the first has {}, the second {}).",
        "Las dos series deben tener el mismo número de valores (la primera tiene {}, la segunda {}).",
    ),
    (
        "Every value of a series is the same, so it cannot move with the other.",
        "Todos los valores de una serie son iguales, así que no puede moverse con la otra.",
    ),
    // principal_components.rs (P9)
    ("Principal components take 2 to {} columns.", "Los componentes principales admiten de 2 a {} columnas."),
    ("The matrix is the correlation or the covariance matrix.", "La matriz es la de correlación o la de covarianza."),
    ("Principal components take at most {} rows.", "Los componentes principales admiten como máximo {} filas."),
    ("The number of components is from 1 to the number of columns.", "El número de componentes va de 1 al número de columnas."),
    (
        "Principal components need at least two rows with a value in every column.",
        "Los componentes principales necesitan al menos dos filas con un valor en cada columna.",
    ),
    (
        "Every column needs some spread: column {} has the same value in every row used.",
        "Cada columna necesita algo de dispersión: la columna {} tiene el mismo valor en todas las filas usadas.",
    ),
    (
        "The values are too large or too small for their variances to be worked out: record them in other units, or use the correlation matrix.",
        "Los valores son demasiado grandes o demasiado pequeños para calcular sus varianzas: regístralos en otras unidades, o usa la matriz de correlación.",
    ),
    // item_analysis.rs (P9)
    ("Item analysis takes 2 to {} items.", "El análisis de ítems admite de 2 a {} ítems."),
    ("Item analysis takes at most {} rows.", "El análisis de ítems admite como máximo {} filas."),
    (
        "Item analysis needs at least two rows with a value in every item.",
        "El análisis de ítems necesita al menos dos filas con un valor en cada ítem.",
    ),
    (
        "Every item needs some spread: item {} has the same value in every row used.",
        "Cada ítem necesita algo de dispersión: el ítem {} tiene el mismo valor en todas las filas usadas.",
    ),
    (
        "The values are too large or too small for their variances to be worked out: record them in other units, or standardize them.",
        "Los valores son demasiado grandes o demasiado pequeños para calcular sus varianzas: regístralos en otras unidades, o estandarízalos.",
    ),
    (
        "The total of the items has no spread, so alpha cannot be worked out: some items cancel others (check for items scored the other way round).",
        "El total de los ítems no tiene dispersión, así que no se puede calcular el alfa: algunos ítems anulan a otros (revisa si hay ítems puntuados al revés).",
    ),
    // P9: Winters' method (winters.rs).
    ("The seasonal length must be a whole number of 2 or more.", "La longitud estacional debe ser un número entero de 2 en adelante."),
    ("Each weight must lie between 0 and 1.", "Cada ponderación debe estar entre 0 y 1."),
    ("The confidence level must lie between 0 and 100%.", "El nivel de confianza debe estar entre 0 y 100%."),
    ("Give at most {} forecasts.", "Indica como máximo {} pronósticos."),
    (
        "Winters' method needs a value in every row up to the last one; row {} is empty.",
        "El método de Winters necesita un valor en cada fila hasta la última; la fila {} está vacía.",
    ),
    ("Winters' method takes at most {} values.", "El método de Winters admite como máximo {} valores."),
    (
        "Winters' method needs at least two full seasons: {} values for a seasonal length of {}, and the column has {}.",
        "El método de Winters necesita al menos dos temporadas completas: {} valores para una longitud estacional de {}, y la columna tiene {}.",
    ),
    (
        "The multiplicative model needs every value above 0, and row {} is not; use the additive model.",
        "El modelo multiplicativo necesita que todos los valores sean mayores que 0, y la fila {} no lo es; usa el modelo aditivo.",
    ),
    ("The origin must be a row from 1 to {}.", "El origen debe ser una fila de 1 a {}."),
    (
        "The trend line through the data falls to 0 or below, so the multiplicative model has no seasonal ratios; use the additive model.",
        "La recta de tendencia de los datos baja a 0 o menos, así que el modelo multiplicativo no tiene razones estacionales; usa el modelo aditivo.",
    ),
    (
        "The smoothing ran past the numbers a computer can hold; check the data or use the additive model.",
        "El suavizado se salió de los números que una computadora puede guardar; revisa los datos o usa el modelo aditivo.",
    ),
    // P10: the parallel coordinates, binned scatter and wafer plots.
    ("Choose from {} to {} columns.", "Elige de {} a {} columnas."),
    ("The group column must have at most {} different values.", "La columna de grupos debe tener como máximo {} valores distintos."),
    ("Each column needs at least one number.", "Cada columna necesita al menos un número."),
    ("Give at least 2 rows with both X and Y.", "Da al menos 2 filas con X y Y."),
    ("Give from 1 to {} bins along each axis.", "Indica de 1 a {} celdas en cada eje."),
    ("Each bin width must be a number above 0.", "Cada ancho de celda debe ser un número mayor que 0."),
    (
        "These widths make more than {} bins along an axis: give wider ones.",
        "Estos anchos dan más de {} celdas en un eje: da unos más grandes.",
    ),
    ("Give a column of values or a column of codes.", "Da una columna de valores o una columna de códigos."),
    ("Give from 1 to {} rings.", "Indica de 1 a {} anillos."),
    ("Give at least 3 rows with a position and a value.", "Da al menos 3 filas con posición y valor."),
    ("The diameter must be a number above 0, in mm.", "El diámetro debe ser un número mayor que 0, en mm."),
    (
        "A site lies outside the wafer: give a larger diameter, with positions in mm from the wafer's center.",
        "Un sitio queda fuera de la oblea: da un diámetro mayor, con las posiciones en mm desde el centro de la oblea.",
    ),
    (
        "A site lies past the edge of a 300 mm wafer: give the diameter, with positions in mm from the wafer's center.",
        "Un sitio queda más allá del borde de una oblea de 300 mm: da el diámetro, con las posiciones en mm desde el centro de la oblea.",
    ),
    (
        "The edge exclusion must be from 0 to less than the wafer's radius.",
        "La exclusión del borde debe ir de 0 a menos que el radio de la oblea.",
    ),
    (
        "Draw at most {} wafers one by one, or stack them on one map.",
        "Dibuja como máximo {} obleas una por una, o apílalas en un solo mapa.",
    ),
    (
        "Too many different sites to draw: at most {} on a wafer and {} on all of them.",
        "Demasiados sitios distintos para dibujar: como máximo {} en una oblea y {} entre todas.",
    ),
    ("The edge exclusion leaves no site on a wafer.", "La exclusión del borde no deja ningún sitio en una oblea."),
    // P10: the Assistant's report cards (assistant.rs).
    ("The report card needs its {} section.", "La boleta de revisión necesita su sección {}."),
    ("A report card cannot check another report card.", "Una boleta de revisión no puede revisar otra boleta."),
];
