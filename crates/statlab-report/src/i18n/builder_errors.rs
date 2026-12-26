//! The builders' refusals in Spanish (P10). A command's builder (`scripts/`) may refuse a dialog's
//! or a recipe's settings before the engine runs, in English, as the engine refuses an input; the
//! message is translated where it is shown, by `engine_errors::engine_error`, against this table
//! too. `tests/engine_errors.rs` reads the builders' source and fails for any message it lacks.

/// Words the builders fill into their messages that read differently in Spanish.
pub const BUILDER_WORDS: &[(&str, &str)] = &[
    ("Cluster observations", "Agrupar observaciones"),
    ("Cluster variables", "Agrupar variables"),
    ("A product/process search", "Una búsqueda de producto y proceso"),
    ("Paired comparisons", "La comparación por parejas"),
    ("A variability chart", "Una gráfica de variabilidad"),
    ("A multi-vari chart", "Una gráfica multi-vari"),
    ("The main effects plot", "La gráfica de efectos principales"),
    ("The interaction plot", "La gráfica de interacción"),
    ("planned time", "tiempo planeado"),
    ("total counts", "conteos totales"),
    ("good counts", "conteos de piezas buenas"),
];

/// Every message a builder gives, in English as `format!` writes it with each placeholder a `{}`,
/// and in Spanish with the same slots in the same order; by the builder's module. Those shared
/// with the engine are in `ENGINE_ERRORS`.
pub const BUILDER_ERRORS: &[(&str, &str)] = &[
    // assistant.rs
    (
        "The report card checks the values themselves, so it needs them in columns rather than summarized.",
        "La boleta revisa los valores mismos, así que los necesita en columnas y no resumidos.",
    ),
    ("The report card checks one column at a time for this test.", "Para esta prueba, la boleta revisa una columna a la vez."),
    ("The report card needs at least one value.", "La boleta necesita al menos un valor."),
    ("The report card needs the analysis it checks.", "La boleta necesita el análisis que revisa."),
    ("The Python of {} has no {}.", "El Python de {} no tiene {}."),
    ("The report card could not set up {}: {}", "La boleta no pudo preparar {}: {}"),
    // acceptance_chart.rs
    (
        "An acceptance control chart takes at most {} subgroups; this one has {}.",
        "Una gráfica de control de aceptación admite como máximo {} subgrupos; esta tiene {}.",
    ),
    ("Choose a column to chart.", "Elige una columna para graficar."),
    // analyses.rs
    (
        "A 2-sample t with a column of groups needs exactly 2 groups; {} has {}.",
        "Una t de 2 muestras con una columna de grupos necesita exactamente 2 grupos; {} tiene {}.",
    ),
    ("Choose a column.", "Elige una columna."),
    ("Give both ends of the part's extent, or neither.", "Indica los dos extremos de la pieza, o ninguno."),
    ("The settings lack {}.", "A los ajustes les falta {}."),
    ("The settings' branches is not a list.", "En los ajustes, «branches» no es una lista."),
    ("The settings' comparisons holds something other than text.", "En los ajustes, «comparisons» contiene algo que no es texto."),
    ("The settings' comparisons is not a list.", "En los ajustes, «comparisons» no es una lista."),
    ("The settings' levels are not a list.", "En los ajustes, «levels» no es una lista."),
    ("The settings' levels are not numbers.", "En los ajustes, «levels» no son números."),
    ("The settings' levels are not pairs of numbers.", "En los ajustes, «levels» no son pares de números."),
    ("The settings' responses is not a list.", "En los ajustes, «responses» no es una lista."),
    ("The settings' size is neither a number nor a column.", "En los ajustes, «size» no es un número ni una columna."),
    ("The settings' statistics is not a list.", "En los ajustes, «statistics» no es una lista."),
    ("The settings' subgroup is neither a size nor a column.", "En los ajustes, «subgroup» no es un tamaño ni una columna."),
    ("The settings' {} holds something other than numbers.", "En los ajustes, «{}» contiene algo que no son números."),
    ("The settings' {} is not a column.", "En los ajustes, «{}» no es una columna."),
    ("The settings' {} is not a list.", "En los ajustes, «{}» no es una lista."),
    ("The settings' {} is not a number.", "En los ajustes, «{}» no es un número."),
    ("The settings' {} is not a whole number.", "En los ajustes, «{}» no es un número entero."),
    ("The settings' {} is not text.", "En los ajustes, «{}» no es texto."),
    ("The settings' {} is not true or false.", "En los ajustes, «{}» no es verdadero ni falso."),
    ("Unknown analysis: {}", "Análisis desconocido: {}"),
    ("Unknown model: {}.", "Modelo desconocido: {}."),
    ("Unknown plot.", "Gráfica desconocida."),
    ("components must be a list", "«components» debe ser una lista"),
    // anom.rs
    (
        "Analysis of means with two factors needs both factor columns.",
        "El análisis de medias con dos factores necesita las dos columnas de factores.",
    ),
    // anova.rs
    (
        "One-way ANOVA takes at most {} levels; the factor has {}.",
        "El ANOVA de un factor admite como máximo {} niveles; el factor tiene {}.",
    ),
    // attribute_agreement.rs
    (
        "An attribute agreement analysis needs its appraiser column.",
        "Un análisis de concordancia de atributos necesita su columna de evaluadores.",
    ),
    ("An attribute agreement analysis needs its columns.", "Un análisis de concordancia de atributos necesita sus columnas."),
    (
        "An attribute agreement analysis needs its sample column.",
        "Un análisis de concordancia de atributos necesita su columna de muestras.",
    ),
    (
        "An attribute agreement analysis takes at most {} categories.",
        "Un análisis de concordancia de atributos admite como máximo {} categorías.",
    ),
    (
        "An attribute agreement analysis takes at most {} ratings of each sample.",
        "Un análisis de concordancia de atributos admite como máximo {} calificaciones de cada muestra.",
    ),
    ("Sample {} has more than one standard rating.", "La muestra {} tiene más de una calificación patrón."),
    ("Sample {} has no standard rating.", "La muestra {} no tiene calificación patrón."),
    ("The ratings must take at least 2 values; {} has {}.", "Las calificaciones deben tomar al menos 2 valores; {} tiene {}."),
    // attribute_gage.rs
    ("An attribute gage study needs its answers' column.", "Un estudio de medición por atributos necesita su columna de respuestas."),
    ("An attribute gage study needs its part column.", "Un estudio de medición por atributos necesita su columna de piezas."),
    (
        "An attribute gage study takes at most {} parts; {} has {}.",
        "Un estudio de medición por atributos admite como máximo {} piezas; {} tiene {}.",
    ),
    ("No answer in {} reads \"{}\".", "Ninguna respuesta de {} dice \"{}\"."),
    ("Part {} has more than one reference value.", "La pieza {} tiene más de un valor de referencia."),
    ("Summarized counts need the number of trials.", "Los conteos resumidos necesitan el número de ensayos."),
    (
        "The answers must take two values, accepted or not; {} has {}.",
        "Las respuestas deben tomar dos valores, aceptada o no; {} tiene {}.",
    ),
    // binary_factorial.rs
    ("Choose from 1 to {} factors.", "Elige de 1 a {} factores."),
    ("The blocks column is not in the worksheet.", "La columna de bloques no está en la hoja de trabajo."),
    (
        "The design needs at least two runs with a response and every factor.",
        "El diseño necesita al menos dos corridas con respuesta y con todos los factores.",
    ),
    ("The event, {}, is not a value of the response.", "El evento, {}, no es un valor de la respuesta."),
    ("The highest order of the terms must be at least 1.", "El orden más alto de los términos debe ser al menos 1."),
    (
        "The model would have {} terms; lower the highest order to keep it within {}.",
        "El modelo tendría {} términos; baja el orden más alto para que no pase de {}.",
    ),
    (
        "The response has {} different values; each run needs one of two outcomes, the event and the other (or give the trials, with the response as each run's events).",
        "La respuesta tiene {} valores distintos; cada corrida necesita uno de dos resultados, el evento y el otro (o indica los ensayos, con la respuesta como los eventos de cada corrida).",
    ),
    ("There are no runs to fit.", "No hay corridas que ajustar."),
    ("Unknown link: {}.", "Función de enlace desconocida: {}."),
    // binned_scatter.rs
    ("Choose two different columns for Y and X.", "Elige dos columnas distintas para Y y X."),
    ("Give from 1 to 100 bins along each axis.", "Indica de 1 a 100 intervalos en cada eje."),
    // capability_more.rs
    ("The analysis takes at most {} values; this one has {}.", "El análisis admite como máximo {} valores; este tiene {}."),
    // cluster.rs
    ("{} takes 2 to {} columns.", "{} admite de 2 a {} columnas."),
    ("{} takes at most 100000 rows.", "{} admite como máximo 100000 filas."),
    // design_power.rs
    (
        "The model's order must be a whole number from 1 to the number of factors.",
        "El orden del modelo debe ser un número entero de 1 al número de factores.",
    ),
    (
        "There is no 2-level factorial design of {} factors in {} runs.",
        "No hay un diseño factorial de 2 niveles de {} factores en {} corridas.",
    ),
    ("There is no Plackett-Burman design of {} factors in {} runs.", "No hay un diseño de Plackett-Burman de {} factores en {} corridas."),
    // end_count.rs
    (
        "An end-count test with a column of groups needs exactly 2 groups; {} has {}.",
        "Una prueba de conteo en los extremos con una columna de grupos necesita exactamente 2 grupos; {} tiene {}.",
    ),
    ("Choose the first group's column.", "Elige la columna del primer grupo."),
    ("Choose the second group's column.", "Elige la columna del segundo grupo."),
    ("No row of {} reads \"{}\"; its values are {} and {}.", "Ninguna fila de {} dice \"{}\"; sus valores son {} y {}."),
    (
        "The good/bad column, {}, must hold exactly two values; it has {}.",
        "La columna de buenas y malas, {}, debe tener exactamente dos valores; tiene {}.",
    ),
    ("{} need a good/bad column.", "{} necesita una columna de buenas y malas."),
    // equal_variances.rs
    (
        "The test for equal variances takes at most {} levels; the factor has {}.",
        "La prueba de igualdad de varianzas admite como máximo {} niveles; el factor tiene {}.",
    ),
    // equivalence.rs
    ("The command needs its columns.", "El comando necesita sus columnas."),
    ("The treatment column has no value {}.", "La columna de tratamientos no tiene el valor {}."),
    ("There is no equivalence test {}.", "No hay una prueba de equivalencia {}."),
    // factor_plots.rs
    ("A factor may have at most {} levels; {} has {}.", "Un factor puede tener como máximo {} niveles; {} tiene {}."),
    ("{} has no values.", "{} no tiene valores."),
    ("{} needs its factor columns.", "{} necesita sus columnas de factores."),
    ("{} takes {} to {} factors.", "{} admite de {} a {} factores."),
    // factorial.rs
    ("A factor is not in the worksheet.", "Un factor no está en la hoja de trabajo."),
    (
        "{} has {} different settings: give its low and high levels, so runs set off them are coded as they were run, or keep two levels and center points at their midpoint.",
        "{} tiene {} ajustes distintos: indica sus niveles bajo y alto, para codificar como se corrieron las corridas que se apartaron de ellos, o deja dos niveles y puntos centrales a la mitad.",
    ),
    ("{} is text: its levels come from its two values.", "{} es texto: sus niveles salen de sus dos valores."),
    (
        "{} must have exactly two levels: a text factor has no center points.",
        "{} debe tener exactamente dos niveles: un factor de texto no tiene puntos centrales.",
    ),
    ("{}'s low level must be below its high level.", "En {}, el nivel bajo debe estar por debajo del alto."),
    // fit_regression.rs
    ("A categorical predictor is not in the worksheet.", "Un predictor categórico no está en la hoja de trabajo."),
    ("A categorical predictor may have at most {} levels.", "Un predictor categórico puede tener como máximo {} niveles."),
    (
        "Row {} has {} = {}, a level not in the rows fitted, so the model cannot predict there.",
        "La fila {} tiene {} = {}, un nivel que no está en las filas ajustadas, así que el modelo no puede predecir ahí.",
    ),
    ("The model must be linear, with interactions or quadratic.", "El modelo debe ser lineal, con interacciones o cuadrático."),
    (
        "The model must be the main effects, two-way interactions or a full factorial.",
        "El modelo debe ser de efectos principales, de interacciones dobles o factorial completo.",
    ),
    // gage.rs
    ("A gage R&R study needs its part column.", "Un estudio R&R necesita su columna de piezas."),
    ("A gage R&R study takes at most {} operators; {} has {}.", "Un estudio R&R admite como máximo {} operadores; {} tiene {}."),
    ("A gage R&R study takes at most {} parts; {} has {}.", "Un estudio R&R admite como máximo {} piezas; {} tiene {}."),
    ("A gage study needs its part column.", "Un estudio de medición necesita su columna de piezas."),
    ("A gage study takes at most {} operators; {} has {}.", "Un estudio de medición admite como máximo {} operadores; {} tiene {}."),
    ("A gage study takes at most {} parts; {} has {}.", "Un estudio de medición admite como máximo {} piezas; {} tiene {}."),
    ("A nested gage R&R study needs its operator column.", "Un estudio R&R anidado necesita su columna de operadores."),
    ("The operator column is missing.", "Falta la columna de operadores."),
    // gage_accuracy.rs
    (
        "A type 1 gage study needs a tolerance or both specification limits.",
        "Un estudio de medición tipo 1 necesita una tolerancia o los dos límites de especificación.",
    ),
    // gage_run.rs
    (
        "A gage run chart takes at most {} readings; this one has {}.",
        "Una gráfica de corridas del estudio de medición admite como máximo {} lecturas; esta tiene {}.",
    ),
    // glm.rs
    ("The model needs at least one predictor.", "El modelo necesita al menos un predictor."),
    (
        "The response has {} different values; binary logistic regression needs two, the event and the other (or give the trials, with the response as each row's events).",
        "La respuesta tiene {} valores distintos; la regresión logística binaria necesita dos, el evento y el otro (o indica los ensayos, con la respuesta como los eventos de cada fila).",
    ),
    // mixture.rs
    ("A component is not in the worksheet.", "Un componente no está en la hoja de trabajo."),
    ("Choose from {} to {} components.", "Elige de {} a {} componentes."),
    ("Every run needs some of its components.", "Cada corrida necesita algo de sus componentes."),
    (
        "The model has {} terms, so the design needs at least {} runs with a response and every component.",
        "El modelo tiene {} términos, así que el diseño necesita al menos {} corridas con respuesta y con todos los componentes.",
    ),
    (
        "{} must hold numbers: each component's amount in each blend.",
        "{} debe tener números: la cantidad de cada componente en cada mezcla.",
    ),
    // multi_vari.rs
    (
        "{} needs at least one row with a value and every factor's level.",
        "{} necesita al menos una fila con un valor y el nivel de cada factor.",
    ),
    // multivariate.rs
    ("Choose at least two variables.", "Elige al menos dos variables."),
    // nonparametrics.rs
    ("There is no nonparametric test {}.", "No hay una prueba no paramétrica {}."),
    // oee.rs
    ("Choose the column of {}.", "Elige la columna de {}."),
    // parallel_plot.rs
    ("Choose each column once.", "Elige cada columna una sola vez."),
    ("{} has no {}.", "{} no tiene {}."),
    ("{} has {} different values: at most {} can be colored.", "{} tiene {} valores distintos: se pueden colorear como máximo {}."),
    // rare_events.rs
    ("A chart takes at most {} points; this one has {}.", "Una gráfica admite como máximo {} puntos; esta tiene {}."),
    // regression.rs
    ("The model must be linear, quadratic or cubic.", "El modelo debe ser lineal, cuadrático o cúbico."),
    // response_surface.rs
    ("Choose from {} to {} factors.", "Elige de {} a {} factores."),
    (
        "The model has {} coefficients, so the design needs at least {} runs with a response and every factor.",
        "El modelo tiene {} coeficientes, así que el diseño necesita al menos {} corridas con respuesta y con todos los factores.",
    ),
    (
        "{} must hold numbers: a response surface design's factors are settings on a scale.",
        "{} debe tener números: los factores de un diseño de superficie de respuesta son ajustes en una escala.",
    ),
    ("{} must take at least two different values.", "{} debe tomar al menos dos valores distintos."),
    // special_charts.rs
    ("A Laney chart takes at most {} subgroups; this one has {}.", "Una gráfica de Laney admite como máximo {} subgrupos; esta tiene {}."),
    ("A Z-MR chart takes at most {} values; this one has {}.", "Una gráfica Z-MR admite como máximo {} valores; esta tiene {}."),
    ("A chart takes at most {} subgroups; this one has {}.", "Una gráfica admite como máximo {} subgrupos; esta tiene {}."),
    ("Choose the part column.", "Elige la columna de piezas."),
    // surface_grid.rs
    ("Choose three different columns for Z, Y and X.", "Elige tres columnas distintas para Z, Y y X."),
    ("{} has no numbers.", "{} no tiene números."),
    // tables.rs
    ("A variable may have at most {} levels; {} has {}.", "Una variable puede tener como máximo {} niveles; {} tiene {}."),
    // taguchi.rs
    ("A factor needs from 2 to {} levels; {} has {}.", "Un factor necesita de 2 a {} niveles; {} tiene {}."),
    (
        "A nominal-is-best ratio needs at least two response columns, one for each noise condition.",
        "Una razón «nominal es mejor» necesita al menos dos columnas de respuesta, una por cada condición de ruido.",
    ),
    ("A response is not in the worksheet.", "Una respuesta no está en la hoja de trabajo."),
    ("Choose from 1 to {} response columns.", "Elige de 1 a {} columnas de respuesta."),
    ("Choose the goal of the signal-to-noise ratio.", "Elige la meta de la razón señal a ruido."),
    ("{} must hold numbers.", "{} debe tener números."),
    // time_weighted.rs
    (
        "A time-weighted chart takes at most {} subgroups; this one has {}.",
        "Una gráfica ponderada en el tiempo admite como máximo {} subgrupos; esta tiene {}.",
    ),
    // tolerance_sampling.rs
    ("A sample takes at most {} values.", "Una muestra admite como máximo {} valores."),
    (
        "Choose a column, or give the sample size, mean and standard deviation.",
        "Elige una columna, o indica el tamaño de la muestra, la media y la desviación estándar.",
    ),
    ("Give each plan's sample size and acceptance number.", "Indica el tamaño de muestra y el número de aceptación de cada plan."),
    // vda5.rs
    ("The readings of the reference take at most {} values.", "Las lecturas de la referencia admiten como máximo {} valores."),
    // wafer.rs
    (
        "Choose a different column for each: X, Y, the value and the wafer.",
        "Elige una columna distinta para cada cosa: X, Y, el valor y la oblea.",
    ),
    ("Give from 1 to 10 rings.", "Indica de 1 a 10 anillos."),
    ("Give the target the colors part from.", "Indica el objetivo desde el que se separan los colores."),
    ("Name the codes of {} that pass.", "Escribe los códigos de {} que pasan."),
    ("{} has {} different codes: at most {} can be drawn.", "{} tiene {} códigos distintos: se pueden dibujar como máximo {}."),
];
