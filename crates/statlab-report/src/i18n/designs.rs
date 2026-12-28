//! The words of P11's designed experiments: Optimal design, the definitive screening designs and
//! the split-plot designs, and the dialogs that analyze them.
#![allow(non_upper_case_globals)]

use super::Localized;

macro_rules! words {
    ($($key:ident: $en:expr, $es:expr;)*) => {
        $(pub const $key: Localized = Localized { en: $en, es: $es };)*
        /// Every string by its name.
        pub const DESIGNS: &[(&str, Localized)] = &[$((stringify!($key), $key)),*];
    };
}

words! {
    // Optimal design.
    optSource: "Where the runs come from", "De dónde salen las corridas";
    optSourceNew: "Factors I describe here", "Factores que describo aquí";
    optSourceDone: "Runs already in the worksheet, and some more", "Corridas que ya están en la hoja, y algunas más";
    optSourceRows: "Rows of the worksheet, choosing among them", "Filas de la hoja, eligiendo entre ellas";
    optFactorsHint: "From 1 to {max}.", "De 1 a {max}.";
    optFactorTableHint: "List the levels each factor may take, separated by semicolons: numbers such as 160; 180; 200, a run of them as 160:200/5 (from, to, step), or words such as North; South.",
        "Enumera los niveles que puede tomar cada factor, separados por punto y coma: números como 160; 180; 200, una serie como 160:200/5 (desde, hasta, paso), o palabras como Norte; Sur.";
    optCategoryN: "Factor {n}: its numbers are categories", "Factor {n}: sus números son categorías";
    optLevelsInvalid: "Factor {n} needs a name no other factor has and at least two different levels (at most {max}), separated by semicolons.",
        "El factor {n} necesita un nombre que ningún otro tenga y al menos dos niveles distintos (como máximo {max}), separados por punto y coma.";
    optColumns: "Factor columns", "Columnas de los factores";
    optColumnsHint: "The columns that hold each run's settings. Rows missing one are left out.",
        "Las columnas con los ajustes de cada corrida. Se dejan fuera las filas a las que les falte uno.";
    optNoColumns: "Choose from 1 to {max} factor columns.", "Elige de 1 a {max} columnas de factores.";
    optCategories: "Take these numbers as categories (optional)", "Tomar estos números como categorías (opcional)";
    optCategoriesHint: "Such as machine 1, 2 and 3. Text columns always are.", "Como máquina 1, 2 y 3. Las columnas de texto siempre lo son.";
    optColumnLevels: "{name} needs at least two different values, and at most {max} categories.",
        "{name} necesita al menos dos valores distintos, y como máximo {max} categorías.";
    optGridLevels: "Levels of each number to choose among", "Niveles de cada número entre los que elegir";
    optGridLevelsHint: "Spaced evenly over the range of the runs done. 3 is enough for a quadratic model; more let the runs sit in between.",
        "Repartidos por igual en el intervalo de las corridas hechas. 3 bastan para un modelo cuadrático; más dejan que las corridas queden en medio.";
    optGridLevelsInvalid: "Give a whole number of levels from 2 to {max}.", "Da un número entero de niveles de 2 a {max}.";
    optKept: "Times each row must be in the design (optional)", "Veces que cada fila debe estar en el diseño (opcional)";
    optKeptHint: "A column of whole numbers: 0 or empty for a row that may be left out.",
        "Una columna de números enteros: 0 o vacío para una fila que se puede dejar fuera.";
    optKeptInvalid: "Row {row}'s times must be a whole number from 0 to {max}.", "Las veces de la fila {row} deben ser un número entero de 0 a {max}.";
    optMixture: "The factors are a mixture's components", "Los factores son los componentes de una mezcla";
    optCondition: "Only settings where (optional)", "Solo ajustes donde (opcional)";
    optConditionHint: "A condition on the factors' names, such as 'Temperature' + 2 * 'Time' <= 240. Settings that break it are never used.",
        "Una condición con los nombres de los factores, como 'Temperatura' + 2 * 'Tiempo' <= 240. Los ajustes que no la cumplen nunca se usan.";
    optModel: "The model the runs must fit", "El modelo que las corridas deben ajustar";
    optLinear: "Linear: each factor's own effect", "Lineal: el efecto propio de cada factor";
    optInteractions: "With the two-factor interactions", "Con las interacciones de dos factores";
    optQuadratic: "Quadratic: with the interactions and the squares", "Cuadrático: con las interacciones y los cuadrados";
    optSpecialCubic: "Special cubic (mixtures): with the products of three components", "Cúbico especial (mezclas): con los productos de tres componentes";
    optChosen: "Only the terms I list", "Solo los términos que enumero";
    optTerms: "Terms", "Términos";
    optTermsHint: "Separated by semicolons, by letter or name: A; B; A*B; A*A. The factors are {letters}.",
        "Separados por punto y coma, por letra o nombre: A; B; A*B; A*A. Los factores son {letters}.";
    optTermsInvalid: "\"{term}\" is no term of these factors. Write terms such as A; B; A*B; A*A, with no category squared. The factors are {letters}.",
        "\"{term}\" no es un término de estos factores. Escribe términos como A; B; A*B; A*A, sin elevar al cuadrado una categoría. Los factores son {letters}.";
    optTermsNone: "List at least one term.", "Enumera al menos un término.";
    optBlock: "Let the runs added be a block of their own", "Dejar que las corridas agregadas sean un bloque aparte";
    optCriterion: "Choose the runs that", "Elegir las corridas que";
    optCriterionD: "Pin the model down best (D-optimal)", "Mejor fijen el modelo (D-óptimo)";
    optCriterionDistance: "Spread out most over the settings (distance-based)", "Más se repartan entre los ajustes (por distancia)";
    optRuns: "Runs to choose", "Corridas por elegir";
    optRunsHint: "At least {least} for this model; a few more leave something to judge the error by.",
        "Al menos {least} para este modelo; unas pocas más dejan con qué juzgar el error.";
    optRunsInvalid: "Give a whole number of runs from {least} to {max}: the model has {coefficients} coefficients.",
        "Da un número entero de corridas de {least} a {max}: el modelo tiene {coefficients} coeficientes.";
    optStarts: "Random starts", "Inicios al azar";
    optStartsHint: "The search is repeated from each and the best design is kept. From 1 to {max}.",
        "La búsqueda se repite desde cada uno y se conserva el mejor diseño. De 1 a {max}.";
    optStartsInvalid: "Give a whole number of starts from 1 to {max}.", "Da un número entero de inicios de 1 a {max}.";
    optRandomize: "Shuffle the runs to do", "Mezclar las corridas por hacer";
    optTooManyPoints: "These levels make {count} settings, more than {max}. List fewer levels.",
        "Estos niveles forman {count} ajustes, más de {max}. Enumera menos niveles.";
    optTooManyRows: "Choose among at most {max} rows; there are {count}.", "Elige entre {max} filas como máximo; hay {count}.";
    optNoPoints: "No setting meets the condition.", "Ningún ajuste cumple la condición.";
    optNoRows: "No row has a value in every factor column.", "Ninguna fila tiene un valor en cada columna de factor.";
    optNoMixtureRows: "No row has an amount of every component, none below 0.",
        "Ninguna fila tiene una cantidad de cada componente, ninguna por debajo de 0.";
    optTooManyCoefficients: "The model has {count} coefficients, more than {max}. Ask for fewer terms.",
        "El modelo tiene {count} coeficientes, más de {max}. Pide menos términos.";
    optAliased: "The settings to choose from cannot estimate {term} apart from the terms before it. Give its factors more levels, or leave the term out.",
        "Los ajustes por elegir no pueden estimar {term} aparte de los términos anteriores. Da más niveles a sus factores o deja fuera el término.";
    optAliasedConstant: "The settings to choose from cannot fix the model's constant or the block.",
        "Los ajustes por elegir no pueden fijar la constante del modelo o el bloque.";
    optTooFewRuns: "Choose at least {least} runs: fewer cannot fix every coefficient of the model.",
        "Elige al menos {least} corridas: con menos no se puede fijar cada coeficiente del modelo.";
    optTooFewPoints: "There are only {count} different settings to spread the runs over.",
        "Solo hay {count} ajustes distintos entre los que repartir las corridas.";
    optNoDesign: "No start found runs that fix every coefficient. Add runs or starts, or ask for fewer terms.",
        "Ningún inicio halló corridas que fijen cada coeficiente. Agrega corridas o inicios, o pide menos términos.";
    optSummary: "{points} settings to choose from. The model has {coefficients} coefficients: {terms}.",
        "{points} ajustes por elegir. El modelo tiene {coefficients} coeficientes: {terms}.";
    optSummaryKept: "{kept} runs are kept.", "Se conservan {kept} corridas.";
    optSummaryMixture: "Each row is taken as proportions of its own total.", "Cada fila se toma como proporciones de su propio total.";
    optSummaryAnalyze: "When the runs are done, analyze them with Stat › Regression › Fit regression model.",
        "Cuando termines las corridas, analízalas con Estadísticas › Regresión › Ajustar modelo de regresión.";
    optSummaryAnalyzeMixture: "When the runs are done, analyze them with Stat › DOE › Mixture design › Analyze mixture design.",
        "Cuando termines las corridas, analízalas con Estadísticas › DOE › Diseño de mezclas › Analizar diseño de mezclas.";
    optLogD: "Created a D-optimal design: {runs} runs for {coefficients} coefficients ({terms}), in columns {first} to {last}{order}. {measures} {reached} of {starts} random starts reached this design's |X′X|.",
        "Se creó un diseño D-óptimo: {runs} corridas para {coefficients} coeficientes ({terms}), en las columnas {first} a {last}{order}. {measures} {reached} de {starts} inicios al azar llegaron al |X′X| de este diseño.";
    optLogDistance: "Created a design spread over its settings: {runs} runs, in columns {first} to {last}{order}. {measures}",
        "Se creó un diseño repartido entre sus ajustes: {runs} corridas, en las columnas {first} a {last}{order}. {measures}";
    optLogRandom: ", the runs to do shuffled (seed {seed})", ", con las corridas por hacer mezcladas (semilla {seed})";
    optMeasures: "On the coded scale |X′X| = {determinant}, D-efficiency {d}%, A-efficiency {a}%, G-efficiency {g}%, condition number {condition}, average leverage {average} (largest {largest}), mean prediction variance {prediction}.",
        "En la escala codificada |X′X| = {determinant}, eficiencia D {d}%, eficiencia A {a}%, eficiencia G {g}%, número de condición {condition}, apalancamiento medio {average} (el mayor {largest}), varianza media de predicción {prediction}.";
    optNoMeasures: "These runs do not fix every coefficient of the model.", "Estas corridas no fijan cada coeficiente del modelo.";
    optColumnChosen: "Times chosen", "Veces elegida";

    // Create definitive screening design.
    dsdFactorsHint: "From {least} to {max}, at least {numeric} of them with three levels.",
        "De {least} a {max}, al menos {numeric} de ellos con tres niveles.";
    dsdFactorsInvalid: "Give a whole number of factors from {least} to {max}.", "Da un número entero de factores de {least} a {max}.";
    dsdFactorTableHint: "Name each factor and give its low and high levels in numbers, wide enough apart for its effect to show; the design also runs it halfway between. Words, such as two suppliers, make a factor of two levels only.",
        "Nombra cada factor y da sus niveles bajo y alto en números, con la distancia suficiente para que se note su efecto; el diseño también lo corre a la mitad. Las palabras, como dos proveedores, hacen un factor de solo dos niveles.";
    dsdTwoN: "Factor {n}: only its two levels, nothing in between", "Factor {n}: solo sus dos niveles, nada intermedio";
    dsdTooFewNumeric: "At least {least} factors must be numbers that can also run halfway between their levels. With fewer, a 2-level design does as much in fewer runs.",
        "Al menos {least} factores deben ser números que también puedan correrse a la mitad de sus niveles. Con menos, un diseño de 2 niveles logra lo mismo con menos corridas.";
    dsdExtra: "Extra runs to judge the error by", "Corridas extra para juzgar el error";
    dsdExtraNone: "None", "Ninguna";
    dsdExtraRuns: "{runs} more runs", "{runs} corridas más";
    dsdExtraHint: "The design is built for more factors than you have and leaves the extra ones out, which adds degrees of freedom for the error. With none, few are left once several effects are in the model.",
        "El diseño se construye para más factores de los que tienes y deja fuera los que sobran, lo que agrega grados de libertad para el error. Sin ellas, quedan pocos cuando el modelo tiene varios efectos.";
    dsdCenters: "Center runs in each block", "Corridas centrales en cada bloque";
    dsdCentersPairs: "Pairs of center runs in each block", "Pares de corridas centrales en cada bloque";
    dsdCentersHint: "Runs with every number halfway between its levels. One is enough; more give repeated runs to judge the error by.",
        "Corridas con cada número a la mitad de sus niveles. Una basta; más dan corridas repetidas para juzgar el error.";
    dsdCentersPairsHint: "With a factor of two levels, the center runs come in pairs with that factor at opposite levels, so its effect stays apart from the bends.",
        "Con un factor de dos niveles, las corridas centrales van en pares con ese factor en niveles opuestos, para que su efecto quede separado de las curvaturas.";
    dsdCentersInvalid: "Give a whole number from 1 to {max} for the center runs.", "Da un número entero de 1 a {max} para las corridas centrales.";
    dsdSummary: "{runs} runs, in {blocks}: {pairs} pairs of opposite runs, and {centers} with every number halfway. The constant, the blocks and the main effects leave {left} degrees of freedom for the error and the terms chosen after them.",
        "{runs} corridas, en {blocks}: {pairs} pares de corridas opuestas y {centers} con cada número a la mitad. La constante, los bloques y los efectos principales dejan {left} grados de libertad para el error y los términos elegidos después.";
    dsdSummaryClear: "No main effect is mixed with another or with any two-factor interaction or square; the interactions and squares are partly mixed with each other.",
        "Ningún efecto principal se mezcla con otro ni con ninguna interacción de dos factores o cuadrado; las interacciones y los cuadrados se mezclan en parte entre sí.";
    dsdSummaryTwo: "With factors of two levels, a main effect can be slightly mixed with another main effect, but still not with any interaction or square.",
        "Con factores de dos niveles, un efecto principal puede mezclarse un poco con otro efecto principal, pero no con ninguna interacción o cuadrado.";
    dsdSummaryAnalyze: "When the runs are done, analyze them with Stat › DOE › Screening design › Analyze screening design.",
        "Cuando termines las corridas, analízalas con Estadísticas › DOE › Diseño de cribado › Analizar diseño de cribado.";
    dsdLog: "Created a definitive screening design: {factors} factors, {runs} runs, {blocks}, in columns {first} to {last}{order}.",
        "Se creó un diseño de cribado definitivo: {factors} factores, {runs} corridas, {blocks}, en las columnas {first} a {last}{order}.";

    // Create split-plot design.
    splHard: "Factors that are hard to change", "Factores difíciles de cambiar";
    splHardHint: "The first ones in the table below. Each of their settings is set once for a whole plot, a group of runs done together, such as an oven load.",
        "Los primeros de la tabla de abajo. Cada uno de sus ajustes se fija una vez para una parcela completa, un grupo de corridas hechas juntas, como una carga de horno.";
    splTableHint: "Hard to change: {hard}. Easy to change, set anew for each run: {easy}. Give each its low and high levels: two numbers, or two words.",
        "Difíciles de cambiar: {hard}. Fáciles de cambiar, que se fijan en cada corrida: {easy}. Da a cada uno sus niveles bajo y alto: dos números o dos palabras.";
    splRuns: "Runs of the base design", "Corridas del diseño base";
    splPlots: "Times each whole plot is set up", "Veces que se prepara cada parcela completa";
    splPlotsHint: "Set the hard factors anew every time, even to the same setting: how far those repeats differ is what judges the hard factors.",
        "Fija de nuevo los factores difíciles cada vez, aunque sea en el mismo ajuste: cuánto difieren esas repeticiones es lo que juzga a los factores difíciles.";
    splSubplots: "Times each run is repeated within its whole plot", "Veces que se repite cada corrida dentro de su parcela completa";
    splBlocked: "Make each repetition of the whole plots a block", "Hacer de cada repetición de las parcelas completas un bloque";
    splRandomize: "Shuffle the whole plots, then the runs within each", "Aleatorizar las parcelas completas y luego las corridas dentro de cada una";
    splReplicatesInvalid: "Give a whole number of times from 1 to {max}.", "Da un número entero de veces de 1 a {max}.";
    splNoRuns: "No design in the catalog changes every easy factor within the whole plots with this many hard ones.",
        "Ningún diseño del catálogo cambia todos los factores fáciles dentro de las parcelas completas con tantos difíciles.";
    splSummary: "{runs} runs in {plots} whole plots of {each}, in {blocks}. Set {hard} once for each whole plot and do its {each} runs before setting it again.",
        "{runs} corridas en {plots} parcelas completas de {each}, en {blocks}. Fija {hard} una vez por parcela completa y haz sus {each} corridas antes de volver a fijarlo.";
    splSummaryLeft: "The whole plots leave {left} degrees of freedom to judge the hard factors by, with a model up to two-factor interactions.",
        "Las parcelas completas dejan {left} grados de libertad para juzgar los factores difíciles, con un modelo hasta interacciones de dos factores.";
    splSummaryNone: "The whole plots leave nothing to judge the hard factors by, with a model up to two-factor interactions: set each up more times if you need to know whether they matter.",
        "Las parcelas completas no dejan nada para juzgar los factores difíciles, con un modelo hasta interacciones de dos factores: prepara cada una más veces si necesitas saber si importan.";
    splSummaryGenerators: "Generators: {generators}.", "Generadores: {generators}.";
    splSummaryConfounded: "These effects of easy factors stay the same within each whole plot, so the whole plots judge them: {effects}.",
        "Estos efectos de factores fáciles no cambian dentro de cada parcela completa, así que los juzgan las parcelas completas: {effects}.";
    splSummaryAnalyze: "When the runs are done, analyze them with Stat › DOE › Factorial design › Analyze split-plot design.",
        "Cuando termines las corridas, analízalas con Estadísticas › DOE › Diseño factorial › Analizar diseño de parcelas divididas.";
    splLog: "Created a split-plot design: {factors} factors, {hard} hard to change, {runs} runs in {plots} whole plots, {blocks}, in columns {first} to {last}{order}.",
        "Se creó un diseño de parcelas divididas: {factors} factores, {hard} difíciles de cambiar, {runs} corridas en {plots} parcelas completas, {blocks}, en las columnas {first} a {last}{order}.";
    splLogRandom: ", the whole plots and the runs within them shuffled (seed {seed})", ", con las parcelas completas y sus corridas aleatorizadas (semilla {seed})";
    splColumnPlots: "Whole plot", "Parcela completa";

    // Analyze screening design.
    scrTerms: "Terms to choose among", "Términos entre los que elegir";
    scrTermsLinear: "Main effects only", "Solo efectos principales";
    scrTermsInteractions: "Main effects and two-factor interactions", "Efectos principales e interacciones de dos factores";
    scrTermsSquares: "Main effects and squares", "Efectos principales y cuadrados";
    scrTermsQuadratic: "Main effects, two-factor interactions and squares", "Efectos principales, interacciones de dos factores y cuadrados";
    scrTermsHint: "A factor has a square only when some of its runs are halfway between its levels, as in a definitive screening design.",
        "Un factor tiene cuadrado solo cuando algunas de sus corridas están a la mitad de sus niveles, como en un diseño de cribado definitivo.";
    scrMethod: "Choose the terms", "Elegir los términos";
    scrFactorsHint: "The columns of the factors, numbers or words. Hold Ctrl (⌘ on a Mac) to choose several.",
        "Las columnas de los factores, números o palabras. Mantén Ctrl (⌘ en Mac) para elegir varias.";
    scrTwoFactors: "Choose from 2 to {max} factors.", "Elige de 2 a {max} factores.";
    scrHierarchical: "Keep the model hierarchical (an interaction or square only with its main effects)",
        "Mantener el modelo jerárquico (una interacción o cuadrado solo con sus efectos principales)";

    // Analyze split-plot design.
    splaHard: "Hard-to-change factors", "Factores difíciles de cambiar";
    splaHardHint: "Up to {max} factors set once for each whole plot, such as an oven's temperature. Hold Ctrl (⌘ on a Mac) to choose several.",
        "Hasta {max} factores que se fijan una vez por parcela completa, como la temperatura de un horno. Mantén Ctrl (⌘ en Mac) para elegir varios.";
    splaEasy: "Easy-to-change factors", "Factores fáciles de cambiar";
    splaEasyHint: "The factors set anew for each run within its whole plot.", "Los factores que se fijan en cada corrida dentro de su parcela completa.";
    splaHardInvalid: "Choose from 1 to {max} hard-to-change factors.", "Elige de 1 a {max} factores difíciles de cambiar.";
    splaEasyInvalid: "Choose at least one easy-to-change factor, and at most {max} factors in all.",
        "Elige al menos un factor fácil de cambiar, y como máximo {max} factores en total.";
    splaLevelsInvalid: "{name} has {count} different values; a factor needs from 2 to {max}.", "{name} tiene {count} valores distintos; un factor necesita de 2 a {max}.";
    splaPlots: "Whole plots (optional)", "Parcelas completas (opcional)";
    splaPlotsHint: "The column that says which whole plot each run was done in. Without it, the runs that share a block and the hard factors' levels are one whole plot.",
        "La columna que dice en qué parcela completa se hizo cada corrida. Sin ella, las corridas que comparten bloque y niveles de los factores difíciles son una parcela completa.";
}
