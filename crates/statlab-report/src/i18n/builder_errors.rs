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
    // correspondence.rs (P11)
    ("No row of the table is called {}.", "Ninguna fila de la tabla se llama {}."),
    ("No column of the table is called {}.", "Ninguna columna de la tabla se llama {}."),
    (
        "Choose a column for the table's rows and another for its columns.",
        "Elige una columna para las filas de la tabla y otra para sus columnas.",
    ),
    // decision_tree.rs (P12)
    ("Choose a response.", "Elige una respuesta."),
    ("Give one chance for each class: there are {} classes.", "Da una probabilidad para cada clase: hay {} clases."),
    (
        "A categorical predictor may have at most {} levels, and {} has {}.",
        "Un predictor categórico puede tener como máximo {} niveles, y {} tiene {}.",
    ),
    // discriminant.rs (P11)
    ("Give one prior probability for each group: there are {} groups.", "Da una probabilidad previa para cada grupo: hay {} grupos."),
    ("The group column is not in the worksheet.", "La columna de grupos no está en la hoja de trabajo."),
    // gradient_boosting.rs (P12)
    (
        "The response has no numbers: choose Classes if it is a category.",
        "La respuesta no tiene números: elige Clases si es una categoría.",
    ),
    ("The response column is not in the worksheet.", "La columna de la respuesta no está en la hoja de trabajo."),
    (
        "The response has {} classes: gradient boosting takes 2 to {}.",
        "La respuesta tiene {} clases: la potenciación del gradiente admite de 2 a {}.",
    ),
    // model_comparison.rs (P12)
    (
        "The response has {} classes: automated model comparison takes 2 to {}.",
        "La respuesta tiene {} clases: la comparación automática de modelos admite de 2 a {}.",
    ),
    ("The event {} is not one of the response's classes.", "El evento {} no es una de las clases de la respuesta."),
    ("A predictor is not in the worksheet.", "Un predictor no está en la hoja de trabajo."),
    (
        "{} has {} levels; a categorical predictor may have at most {}.",
        "{} tiene {} niveles; un predictor categórico puede tener como máximo {}.",
    ),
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
    ("The settings' nested is not a list.", "En los ajustes, «nested» no es una lista."),
    ("The settings' levels are not a list.", "En los ajustes, «levels» no es una lista."),
    ("The settings' levels are not numbers.", "En los ajustes, «levels» no son números."),
    ("The settings' levels are not pairs of numbers.", "En los ajustes, «levels» no son pares de números."),
    ("The settings' responses is not a list.", "En los ajustes, «responses» no es una lista."),
    ("The settings' size is neither a number nor a column.", "En los ajustes, «size» no es un número ni una columna."),
    ("The settings' start is not a list of numbers.", "En los ajustes, «start» no es una lista de números."),
    ("The settings' statistics is not a list.", "En los ajustes, «statistics» no es una lista."),
    ("The settings' terms is not a list.", "En los ajustes, «terms» no es una lista."),
    ("The settings' subgroup is neither a size nor a column.", "En los ajustes, «subgroup» no es un tamaño ni una columna."),
    ("The settings' {} holds something other than numbers.", "En los ajustes, «{}» contiene algo que no son números."),
    ("The settings' {} holds something other than text.", "En los ajustes, «{}» contiene algo que no es texto."),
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
    // anova.rs, fit_regression.rs
    ("Dunnett's comparisons are of one of the factors.", "Las comparaciones de Dunnett son de uno de los factores."),
    (
        "Dunnett's comparisons need a control that is one of the levels; {} is not.",
        "Las comparaciones de Dunnett necesitan un control que sea uno de los niveles; {} no lo es.",
    ),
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
    // category_regression.rs (P11)
    ("The response is not in the worksheet.", "La respuesta no está en la hoja de trabajo."),
    ("The response must have from 2 to {} categories; {} has {}.", "La respuesta debe tener de 2 a {} categorías; {} tiene {}."),
    ("The order of the categories names {} twice.", "El orden de las categorías nombra {} dos veces."),
    ("The order of the categories leaves out {}.", "El orden de las categorías deja fuera {}."),
    ("The reference event, {}, is not a category of the response.", "El evento de referencia, {}, no es una categoría de la respuesta."),
    // fit_regression.rs
    ("A categorical predictor is not in the worksheet.", "Un predictor categórico no está en la hoja de trabajo."),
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
    // P11: partial_least_squares.rs
    ("Choose each column once, as a response or as a predictor.", "Elige cada columna una sola vez, como respuesta o como predictor."),
    (
        "Leave out one row at a time, runs of rows, the groups of a column, or none.",
        "Aparta una fila a la vez, tramos de filas, los grupos de una columna, o ninguna.",
    ),
    ("Choose the column that says which rows are left out together.", "Elige la columna que dice qué filas se apartan juntas."),
    (
        "The column that says which rows are left out together needs at least 2 groups.",
        "La columna que dice qué filas se apartan juntas necesita al menos 2 grupos.",
    ),
    ("No row has a value in every column.", "Ninguna fila tiene valor en todas las columnas."),
    // P11: orthogonal.rs
    ("A column cannot hold the readings of both instruments.", "Una columna no puede tener las lecturas de los dos instrumentos."),
    ("Choose from 1 to {} columns for each instrument.", "Elige de 1 a {} columnas para cada instrumento."),
    ("No row has a reading by both instruments.", "Ninguna fila tiene una lectura con cada instrumento."),
    ("The error variance ratio must be above 0.", "La razón de varianzas del error debe ser mayor que 0."),
    (
        "To estimate the error variance ratio, each instrument needs at least two columns of repeated readings; else give the ratio.",
        "Para estimar la razón de varianzas del error, cada instrumento necesita al menos dos columnas de lecturas repetidas; si no, da la razón.",
    ),
    // P11: nonlinear.rs
    ("A curve takes at most {} parameters; this one has {}.", "Una curva admite como máximo {} parámetros; esta tiene {}."),
    ("A parenthesis of the curve's formula is never closed.", "Un paréntesis de la fórmula de la curva nunca se cierra."),
    ("A quoted name in the curve's formula is never closed.", "Un nombre entre comillas en la fórmula de la curva nunca se cierra."),
    ("Choose from 1 to {} predictors.", "Elige de 1 a {} predictores."),
    ("Give the value {} is locked at.", "Da el valor en el que queda fijo {}."),
    ("In the curve's formula, {} takes one number.", "En la fórmula de la curva, {} toma un solo número."),
    ("No row has the response and every predictor.", "Ninguna fila tiene la respuesta y todos los predictores."),
    (
        "StatLab finds starting values for at most {} parameters of a formula besides those it is linear in; this one leaves {}. Give starting values for some of them.",
        "StatLab encuentra valores iniciales para un máximo de {} parámetros de una fórmula además de aquellos en los que es lineal; esta deja {}. Da valores iniciales para algunos.",
    ),
    (
        "StatLab found no starting values that give the curve a value in every row: check the formula, or give your own.",
        "StatLab no encontró valores iniciales que den a la curva un valor en cada fila: revisa la fórmula, o da los tuyos.",
    ),
    ("The curve has no parameter called {}.", "La curva no tiene un parámetro llamado {}."),
    (
        "The curve's formula calls {}, which is not a function it can use: exp, ln, log10, sqrt, abs, sin, cos, tan, asin, acos, atan, sinh, cosh and tanh are.",
        "La fórmula de la curva llama a {}, que no es una función que pueda usar: sí lo son exp, ln, log10, sqrt, abs, sin, cos, tan, asin, acos, atan, sinh, cosh y tanh.",
    ),
    ("The curve's formula cannot be read at character {}: {}.", "La fórmula de la curva no se puede leer en el carácter {}: {}."),
    (
        "The curve's formula does not use the predictor {}: write it in the formula, or leave it out of the predictors.",
        "La fórmula de la curva no usa el predictor {}: escríbelo en la fórmula, o quítalo de los predictores.",
    ),
    (
        "The curve's formula has no parameter to fit: any name that is not a predictor is one, such as a in a*x.",
        "La fórmula de la curva no tiene ningún parámetro que ajustar: cualquier nombre que no sea un predictor es uno, como a en a*x.",
    ),
    ("The curve's formula is too long.", "La fórmula de la curva es demasiado larga."),
    (
        "The curve's formula names the column {}, which is not one of the predictors: choose it as one, or give the parameter another name.",
        "La fórmula de la curva nombra la columna {}, que no es uno de los predictores: elígela como uno, o dale otro nombre al parámetro.",
    ),
    (
        "The curve's formula names the response, {}: write only what the response equals.",
        "La fórmula de la curva nombra la respuesta, {}: escribe solo a qué es igual la respuesta.",
    ),
    ("The curve's formula stops before it is complete.", "La fórmula de la curva termina antes de estar completa."),
    ("The least value of {} must be below its largest.", "El valor mínimo de {} debe estar por debajo del máximo."),
    ("The response cannot be one of the predictors.", "La respuesta no puede ser uno de los predictores."),
    ("The settings' parameters is not a list.", "En los ajustes, «parameters» no es una lista."),
    (
        "This curve has no value where {} is below 0; row {} has {}.",
        "Esta curva no tiene valor donde {} es menor que 0; la fila {} tiene {}.",
    ),
    ("This curve needs every {} above 0; row {} has {}.", "Esta curva necesita que todo valor de {} sea mayor que 0; la fila {} tiene {}."),
    ("This curve takes exactly one predictor.", "Esta curva toma exactamente un predictor."),
    ("Type the curve's formula, such as a*(1 - exp(-b*x)).", "Escribe la fórmula de la curva, como a*(1 - exp(-b*x))."),
    ("Unknown curve: {}.", "Curva desconocida: {}."),
    (
        "Values to predict at need a single predictor; with several, type them in rows with no response and predict those rows.",
        "Los valores en los que predecir necesitan un solo predictor; con varios, escríbelos en filas sin respuesta y predice esas filas.",
    ),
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
    // screening.rs (P11)
    ("Choose from 2 to {} factors.", "Elige de 2 a {} factores."),
    (
        "The terms or the way to choose them is not one StatLab knows.",
        "Los términos o la forma de elegirlos no son de los que StatLab conoce.",
    ),
    (
        "There would be {} terms to choose among; take fewer factors or leave out the interactions to keep them within {}.",
        "Habría {} términos entre los que elegir; toma menos factores o deja fuera las interacciones para que no pasen de {}.",
    ),
    // split_plot.rs (P11)
    (
        "Choose from 1 to {} factors that are hard to change and at least one that is easy to change, {} in all at most.",
        "Elige de 1 a {} factores difíciles de cambiar y al menos uno fácil de cambiar, {} en total como máximo.",
    ),
    ("A column of the design is not in the worksheet.", "Una columna del diseño no está en la hoja de trabajo."),
    (
        "The design needs at least four runs with a response and every factor.",
        "El diseño necesita al menos cuatro corridas con una respuesta y todos los factores.",
    ),
    ("{} must have from 2 to {} levels among the runs.", "{} debe tener de 2 a {} niveles entre las corridas."),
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
    // P11: mixed_model.rs
    (
        "A mixed effects model needs at least one random factor; with fixed factors alone, use the general linear model.",
        "Un modelo de efectos mixtos necesita al menos un factor aleatorio; con solo factores fijos, usa el modelo lineal general.",
    ),
    (
        "Each nested factor, and the one it is nested in, must be among the factors.",
        "Cada factor anidado, y aquel en el que está anidado, debe estar entre los factores.",
    ),
    (
        "A factor cannot be nested in itself, directly or through another.",
        "Un factor no puede estar anidado en sí mismo, directamente ni a través de otro.",
    ),
    (
        "Each term chosen must be of the model's own factors and covariates.",
        "Cada término elegido debe ser de los factores y covariables del propio modelo.",
    ),
    (
        "A factor and one it is nested in make no interaction: leave that term out.",
        "Un factor y aquel en el que está anidado no forman interacción: deja fuera ese término.",
    ),
    (
        "A covariate cannot cross a random factor here: leave that term out.",
        "Aquí una covariable no puede cruzarse con un factor aleatorio: deja fuera ese término.",
    ),
    (
        "The model must be the main effects, two-way interactions, every interaction or the terms chosen.",
        "El modelo debe ser los efectos principales, las interacciones de dos factores, todas las interacciones o los términos elegidos.",
    ),
    ("Choose at least one term.", "Elige al menos un término."),
    ("{} has {} levels, and here a factor may have at most {}.", "{} tiene {} niveles, y aquí un factor puede tener como máximo {}."),
    (
        "Each level of the random term {} has a single row, so its variance can't be told from the error's: choose the terms and leave it out, or repeat its settings.",
        "Cada nivel del término aleatorio {} tiene una sola fila, así que su varianza no se distingue de la del error: elige los términos y déjalo fuera, o repite sus condiciones.",
    ),
    // P11: gage_expanded.rs
    ("Each term chosen must be of the study's own factors.", "Cada término elegido debe ser de los factores del propio estudio."),
    ("The parts must be among the terms chosen.", "Las piezas deben estar entre los términos elegidos."),
    // P11: Cox regression (cox.rs).
    ("A column of strata is not in the worksheet.", "Una columna de estratos no está en la hoja."),
    ("The column of clusters is not in the worksheet.", "La columna de conglomerados no está en la hoja."),
    (
        "The status column has {} different values; it needs two, one for the units that failed and one for those still running.",
        "La columna de estado tiene {} valores distintos; necesita dos, uno para las unidades que fallaron y otro para las que seguían funcionando.",
    ),
    (
        "Say which value of the status column means that a unit was still running.",
        "Indica qué valor de la columna de estado significa que una unidad seguía funcionando.",
    ),
    ("There may be at most {} strata.", "Puede haber como máximo {} estratos."),
    // P11: Repairable systems (repairable.rs).
    ("The column of systems is not in the worksheet.", "La columna de sistemas no está en la hoja."),
    ("The column of groups is not in the worksheet.", "La columna de grupos no está en la hoja."),
    ("There are no rows to follow.", "No hay filas que seguir."),
    (
        "The status column has {} different values; it needs two, one for a repair and one for the end of a system's watch.",
        "La columna de estado tiene {} valores distintos; necesita dos, uno para una reparación y otro para el fin de la observación de un sistema.",
    ),
    (
        "Say which value of the status column means the end of a system's watch.",
        "Indica qué valor de la columna de estado significa el fin de la observación de un sistema.",
    ),
    ("There may be at most {} groups.", "Puede haber como máximo {} grupos."),
    (
        "There are two ends of watch: with more than one system, choose the column that tells them apart.",
        "Hay dos fines de observación: con más de un sistema, elige la columna que los distingue.",
    ),
    ("System {} has two ends of watch.", "El sistema {} tiene dos fines de observación."),
    ("The cost in row {} is below 0.", "El costo de la fila {} es menor que 0."),
    ("Row {} has a repair without its cost.", "La fila {} tiene una reparación sin su costo."),
    ("A repair comes after the end of the system's watch.", "Una reparación viene después del fin de la observación del sistema."),
    ("System {} has a repair after the end of its watch.", "El sistema {} tiene una reparación después del fin de su observación."),
    // life_distribution.rs (P11)
    ("The settings' distributions is not a list.", "En los ajustes, «distributions» no es una lista."),
    ("The settings' distributions holds something other than text.", "En los ajustes, «distributions» contiene algo que no es texto."),
    (
        "There are no times to analyze; choose the column that holds how long each unit ran.",
        "No hay tiempos por analizar; elige la columna que tiene cuánto funcionó cada unidad.",
    ),
    (
        "Row {} has a time but {} is blank there; write whether the unit failed or was still running.",
        "La fila {} tiene un tiempo pero {} está vacía ahí; escribe si la unidad falló o seguía funcionando.",
    ),
    (
        "StatLab cannot tell which value of {} means a unit was still running; choose it in the dialog.",
        "StatLab no reconoce qué valor de {} significa que una unidad seguía funcionando; elígelo en el diálogo.",
    ),
    (
        "No row of {} says {}; choose the word there that means a unit was still running.",
        "Ninguna fila de {} dice {}; elige ahí la palabra que significa que una unidad seguía funcionando.",
    ),
    (
        "Row {} needs how many units it stands for, a whole number of 0 or more.",
        "La fila {} necesita cuántas unidades representa, un número entero de 0 en adelante.",
    ),
    (
        "In row {}, the unit was found failed before it was last seen running.",
        "En la fila {}, la unidad se encontró con falla antes de haberse visto funcionando por última vez.",
    ),
    (
        "Row {} failed, but what failed is blank; name it, or give all such rows one name.",
        "La fila {} falló, pero lo que falló está vacío; nómbralo, o da un mismo nombre a todas esas filas.",
    ),
    (
        "Every row stands for 0 units, so there is nothing to analyze.",
        "Todas las filas representan 0 unidades, así que no hay nada que analizar.",
    ),
    // P11: accelerated life testing, regression with life data and probit analysis.
    ("Choose the distribution of the lives.", "Elige la distribución de las vidas."),
    ("Choose one or two stresses and how life goes with each.", "Elige uno o dos esfuerzos y cómo va la vida con cada uno."),
    (
        "Give both stresses the same number of conditions of use: the first value of one goes with the first of the other.",
        "Da a ambos esfuerzos el mismo número de condiciones de uso: el primer valor de uno va con el primero del otro.",
    ),
    ("Say which status means that the unit failed.", "Indica qué estado significa que la unidad falló."),
    ("No unit has the status {}, which means failed.", "Ninguna unidad tiene el estado {}, que significa que falló."),
    ("Row {} was seen failed before it was last seen working.", "La fila {} se vio fallada antes de la última vez que se vio funcionando."),
    ("The numbers of units must be whole numbers of at least 0.", "Los números de unidades deben ser enteros de al menos 0."),
    ("Choose the distribution of the strengths.", "Elige la distribución de las resistencias."),
    (
        "The response has {} different values; with one unit a row it needs two, gave way and held (or give the units tried, with the response as how many gave way).",
        "La respuesta tiene {} valores distintos; con una unidad por fila necesita dos, cedió y aguantó (o da las unidades probadas, con la respuesta como cuántas cedieron).",
    ),
    ("The outcome {} is not a value of the response.", "El resultado {} no es un valor de la respuesta."),
    // P11: test plans, warranty analysis and the stability study.
    ("Choose the column of units shipped.", "Elige la columna de unidades enviadas."),
    ("Choose the columns of returns.", "Elige las columnas de devoluciones."),
    ("Choose the column of starting ages.", "Elige la columna de edades iniciales."),
    ("Choose the column of ending ages.", "Elige la columna de edades finales."),
    ("The batch column is not in the worksheet.", "La columna de lotes no está en la hoja."),
    ("A stability study takes at most {} batches; {} has {}.", "Un estudio de estabilidad admite como máximo {} lotes; {} tiene {}."),
];
