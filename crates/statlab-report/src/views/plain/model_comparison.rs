//! In plain words and The details for automated model comparison (P12), with the words of its tables,
//! charts and readings.

use serde_json::{Value, json};

use super::gradient_boosting::value_of;
use super::{join, list, m, num, p, p_shown};

/// The most predictors and predicted rows In plain words names one by one.
const MOST_NAMES: usize = 8;
const MOST_ROWS: usize = 5;
/// The rows below which it says that there are few.
const FEW: f64 = 100.0;

words! {
    // The candidates, in tables and charts and then in a sentence.
    cmpGuess: "Guessing the average", "Suponer el promedio";
    cmpGuessClass: "Guessing the usual shares", "Suponer las proporciones de siempre";
    cmpLinear: "Regression", "Regresión";
    cmpInteractions: "Regression with pairs", "Regresión con pares";
    cmpQuadratic: "Regression with pairs and curves", "Regresión con pares y curvas";
    cmpTree: "Decision tree", "Árbol de decisión";
    cmpForest: "Random forest", "Bosque aleatorio";
    cmpBoosting: "Gradient boosting", "Potenciación del gradiente";
    plainCmpGuess: "guessing", "suponer sin mirar";
    plainCmpLinear: "the regression", "la regresión";
    plainCmpInteractions: "the regression with pairs", "la regresión con pares";
    plainCmpQuadratic: "the regression with pairs and curves", "la regresión con pares y curvas";
    plainCmpTree: "the decision tree", "el árbol de decisión";
    plainCmpForest: "the random forest", "el bosque aleatorio";
    plainCmpBoosting: "gradient boosting", "la potenciación del gradiente";

    // The tables.
    cmpStudy: "The comparison", "La comparación";
    cmpSetting: "Setting", "Ajuste";
    cmpValueHead: "Value", "Valor";
    cmpCount: "{n}", "{n}";
    cmpValue: "{v}", "{v}";
    cmpResponse: "Response", "Respuesta";
    cmpRows: "Rows compared on", "Filas con que se compara";
    cmpRowsLeft: "{n} ({left} with a response left out)", "{n} ({left} con respuesta se dejaron fuera)";
    cmpJudged: "Rows that judge the models", "Filas que juzgan los modelos";
    cmpJudgedLess: "{n} ({left} set aside, with a level found in one fold only)", "{n} ({left} aparte, con un nivel que solo está en una parte)";
    cmpFolds: "Folds, the same for every model", "Partes, las mismas para todos los modelos";
    cmpGroups: "Rows kept together", "Filas que van juntas";
    cmpGroupsKept: "{n} groups of {name}", "{n} grupos de {name}";
    cmpMeasure: "Ranked by", "Ordenados por";
    cmpMeasureError: "Root mean squared error (RMSE)", "Raíz del error cuadrático medio (RMSE)";
    cmpMeasureLossFrom: "Log loss, a chance below {floor} counted as {floor}", "Pérdida logarítmica; una probabilidad menor que {floor} cuenta como {floor}";
    cmpMeasureWrong: "Share misclassified", "Proporción mal clasificada";
    cmpAlpha: "Two models are told apart below", "Dos modelos se distinguen por debajo de";
    cmpAlphaP: "an adjusted p-value of {v}", "un valor p ajustado de {v}";
    cmpSeed: "Seed", "Semilla";
    cmpPicked: "The suggestion itself, made anew without each fold", "La propia sugerencia, hecha de nuevo sin cada parte";
    cmpRanking: "The models on rows they had not seen, best first", "Los modelos con filas que no habían visto, el mejor primero";
    cmpModel: "Model", "Modelo";
    cmpR2: "R² (%)", "R² (%)";
    cmpRmse: "RMSE", "RMSE";
    cmpMae: "MAE", "MAE";
    cmpWrong: "Misclassified (%)", "Mal clasificadas (%)";
    cmpLogLoss: "Log loss", "Pérdida logarítmica";
    cmpArea: "Area under the ROC curve", "Área bajo la curva ROC";
    cmpOwnRmse: "RMSE on its own rows", "RMSE en sus propias filas";
    cmpOwnWrong: "Misclassified on its own rows (%)", "Mal clasificadas en sus propias filas (%)";
    cmpOwnLoss: "Log loss on its own rows", "Pérdida logarítmica en sus propias filas";
    cmpNote: "Verdict", "Veredicto";
    cmpNoteSuggested: "Suggested", "Sugerido";
    cmpNoteBoth: "Best, and suggested", "El mejor, y sugerido";
    cmpNoteBest: "Best", "El mejor";
    cmpNoteAlike: "Not told from the best", "No se distingue del mejor";
    cmpNoteWorse: "Worse than the best", "Peor que el mejor";
    cmpTests: "Fold by fold, and the tests on the rows held out", "Parte por parte, y las pruebas con las filas reservadas";
    cmpTestsGroups: "Fold by fold, and the tests on the groups held out", "Parte por parte, y las pruebas con los grupos reservados";
    cmpLow: "Best fold", "Mejor parte";
    cmpHigh: "Worst fold", "Peor parte";
    cmpGuessWins: "Folds better than guessing", "Partes mejor que suponer";
    cmpOf: "{k} of {n}", "{k} de {n}";
    cmpGuessP: "Adjusted p, better than guessing", "p ajustado, mejor que suponer";
    cmpBestP: "Adjusted p, different from the best", "p ajustado, distinto del mejor";
    cmpUnranked: "Models not ranked", "Modelos sin lugar";
    cmpWhy: "Why", "Por qué";
    cmpWhySame: "Adds nothing to {other}: with these data they are the same model", "No añade nada a {other}: con estos datos son el mismo modelo";
    cmpWhyColumns: "Would need {n} coefficients, more than 300", "Necesitaría {n} coeficientes, más de 300";
    cmpWhyAll: "On all the rows: {why}", "Con todas las filas: {why}";
    cmpWhyFolds: "Could not be fitted in {n} of {k} folds: {why}", "No se pudo ajustar en {n} de {k} partes: {why}";
    cmpWhyLevels: "all the rows of a level are in one fold ({levels}), so no regression learned without that fold has an answer for it", "todas las filas de un nivel están en una sola parte ({levels}), así que ninguna regresión que aprendió sin esa parte tiene respuesta para él";
    cmpLevelOf: "{predictor} = {level}", "{predictor} = {level}";
    cmpLevelsMore: "{n} more", "{n} más";
    cmpWhySeparated: "the predictors separate the classes completely or nearly, so its coefficients run off without bound", "los predictores separan las clases por completo o casi, así que sus coeficientes crecen sin límite";
    cmpWhyRows: "fewer rows than its coefficients need", "menos filas de las que piden sus coeficientes";
    cmpWhyClass: "no row of some class was left to learn from", "no quedó ninguna fila de alguna clase de la cual aprender";
    cmpWhyFlat: "no predictor changes among the rows learned from", "ningún predictor cambia entre las filas de las que aprende";
    cmpWhySettle: "the calculation did not settle", "el cálculo no se estabilizó";
    cmpConfusion: "True and predicted classes on rows held out: {name}", "Clases verdaderas y predichas en filas reservadas: {name}";
    cmpTrue: "True class", "Clase verdadera";
    cmpPutIn: "Predicted {class}", "Predichas {class}";
    cmpPercentRight: "% right", "% acertado";
    cmpPredictions: "Predictions for the rows without a response", "Predicciones para las filas sin respuesta";
    cmpPredictionsFirst: "Predictions for the rows without a response (the first {shown} of {all})", "Predicciones para las filas sin respuesta (las primeras {shown} de {all})";
    cmpRow: "Row", "Fila";
    cmpBySuggested: "Suggested: {name}", "Sugerido: {name}";
    cmpByBest: "Best: {name}", "Mejor: {name}";
    cmpChanceSuggested: "Its chance of {class} (%)", "Su probabilidad de {class} (%)";
    cmpChanceBest: "The best’s chance of {class} (%)", "Probabilidad de {class} del mejor (%)";
    cmpChanceOwn: "that class", "esa clase";
    cmpBeyond: "Beyond the data", "Fuera de los datos";
    cmpInside: "no", "no";
    cmpOutside: "{names}", "{names}";

    // The charts.
    cmpFoldsTitle: "Each fold’s error, model by model", "El error de cada parte, modelo por modelo";
    cmpFoldsRmse: "RMSE of the fold", "RMSE de la parte";
    cmpFoldsLoss: "Log loss of the fold", "Pérdida logarítmica de la parte";
    cmpFoldsWrong: "Share misclassified in the fold", "Proporción mal clasificada en la parte";
    cmpFoldsKey: "Each dot is one fold: how far off the model was on rows it had not learned from. Lower is better.", "Cada punto es una parte: cuánto falló el modelo con filas de las que no aprendió. Más abajo es mejor.";
    cmpFitsTitle: "What happened against what was predicted: {name}", "Lo que pasó frente a lo predicho: {name}";
    cmpPredicted: "Predicted {name}", "{name}, predicho";
    cmpSameLine: "Exactly right", "Exacto";
    cmpFitsKey: "Each dot is a row, predicted by a model that had not seen it. The closer to the dashed line, the better.", "Cada punto es una fila, predicha por un modelo que no la había visto. Cuanto más cerca de la línea discontinua, mejor.";
    cmpRocTitle: "ROC curve on rows held out: {name}, for {class}", "Curva ROC en filas reservadas: {name}, para {class}";
    cmpFalse: "Share of {class} flagged by mistake", "Proporción de {class} señalada por error";
    cmpCaught: "Share of {class} caught", "Proporción de {class} detectada";
    cmpRocLine: "The model", "El modelo";
    cmpGuessLine: "Guessing", "Suponer";
    cmpRocKey: "The further the curve rises above the dashed line, the better the model tells the classes apart.", "Cuanto más se eleva la curva sobre la línea discontinua, mejor distingue el modelo las clases.";

    // Where to go with the model chosen.
    cmpOpenFit: "Stat › Regression › Fit regression model", "Estadísticas › Regresión › Ajustar modelo de regresión";
    cmpOpenBinary: "Stat › Regression › Binary logistic regression", "Estadísticas › Regresión › Regresión logística binaria";
    cmpOpenNominal: "Stat › Regression › Nominal logistic regression", "Estadísticas › Regresión › Regresión logística nominal";
    cmpOpenTree: "Stat › Predictive Analytics › Decision tree", "Estadísticas › Análisis predictivo › Árbol de decisión";
    cmpOpenForest: "Stat › Predictive Analytics › Random forest", "Estadísticas › Análisis predictivo › Bosque aleatorio";
    cmpOpenBoosting: "Stat › Predictive Analytics › Gradient boosting", "Estadísticas › Análisis predictivo › Potenciación del gradiente";
    cmpTermsLinear: "Linear", "Lineal";
    cmpTermsInteractions: "With interactions", "Con interacciones";
    cmpTermsQuadratic: "Quadratic", "Cuadrático";

    // The readings.
    cmpReadSuggested: "Suggested: {name}. On rows it had not seen, {figure}.", "Sugerido: {name}. Con filas que no había visto, {figure}.";
    cmpReadBest: "The best by the numbers: {name}, {figure}. The suggested model is simpler, and the data do not tell the two apart (adjusted p = {p}).", "El mejor según los números: {name}, {figure}. El modelo sugerido es más sencillo, y los datos no distinguen entre los dos (p ajustado = {p}).";
    cmpReadNone: "No model is shown to beat guessing at the {alpha} level, so none is suggested.", "No se muestra que ningún modelo supere a suponer al nivel {alpha}, así que no se sugiere ninguno.";
    cmpReadByClass: "By the class each names, though, {name} does beat guessing: it misclassifies {own}% against {guess}%. Ranked by the share misclassified, it is the one suggested.", "Por la clase que nombra cada uno, en cambio, {name} sí supera a suponer: clasifica mal el {own}% frente al {guess}%. Ordenando por la proporción mal clasificada, es el sugerido.";
    cmpReadCapped: "{name} gave {rows} rows a chance below {floor} for the class they turned out to be. Each counts as {floor}; with its chances as they are, its log loss is {loss}, not {v}.", "{name} dio a {rows} filas una probabilidad menor que {floor} para la clase que resultaron ser. Cada una cuenta como {floor}; con sus probabilidades tal cual, su pérdida logarítmica es {loss}, no {v}.";
    cmpReadCappedOne: "{name} gave one row a chance below {floor} for the class it turned out to be. It counts as {floor}; with its chances as they are, its log loss is {loss}, not {v}.", "{name} dio a una fila una probabilidad menor que {floor} para la clase que resultó ser. Cuenta como {floor}; con sus probabilidades tal cual, su pérdida logarítmica es {loss}, no {v}.";
    cmpReadAside: "{rows} rows judge no model, since a regression has no answer for a level that only one fold has: {levels}. The models still learned from them.", "{rows} filas no juzgan ningún modelo, pues una regresión no tiene respuesta para un nivel que solo está en una parte: {levels}. Los modelos sí aprendieron de ellas.";
    cmpReadAsideOne: "One row judges no model, since a regression has no answer for a level that only one fold has: {levels}. The models still learned from it.", "Una fila no juzga ningún modelo, pues una regresión no tiene respuesta para un nivel que solo está en una parte: {levels}. Los modelos sí aprendieron de ella.";
    cmpReadRepeats: "{n} rows repeat the predictors of another exactly. If they are parts of one batch, name the batch under “Rows that belong together”.", "{n} filas repiten exactamente los predictores de otra. Si son piezas de un mismo lote, indica el lote en «Filas que van juntas».";
    cmpReadGuess: "Guessing: {figure}.", "Suponer: {figure}.";
    cmpFigureNumber: "its RMSE is {v} and its R² {r2}%", "su RMSE es {v} y su R² {r2}%";
    cmpFigureClasses: "it misclassifies {wrong}% and its log loss is {v}", "clasifica mal el {wrong}% y su pérdida logarítmica es {v}";
    cmpFigureWrong: "it misclassifies {wrong}%", "clasifica mal el {wrong}%";
    cmpReadAlike: "Not told from the best: {names}.", "No se distinguen del mejor: {names}.";
    cmpReadWorse: "Worse than the best by more than chance explains: {names}.", "Peores que el mejor por más de lo que explica el azar: {names}.";
    cmpReadUnranked: "Not ranked, since some fold left them without an answer: {names}.", "Sin lugar, pues alguna parte los dejó sin respuesta: {names}.";
    cmpReadPickedRule: "The best of several flatters itself a little. Making this very suggestion anew without each fold, and judging it there, gives {v}: the honest figure for the choice.", "El mejor de varios se favorece un poco. Hacer esta misma sugerencia de nuevo sin cada parte, y juzgarla en ella, da {v}: la cifra honesta de la elección.";
    cmpReadOpenRegression: "To use it, open {command} with the same columns and the terms “{terms}”.", "Para usarlo, abre {command} con las mismas columnas y los términos «{terms}».";
    cmpReadOpenTrees: "To use it, open {command} with the same columns, judged by {k} folds with the seed {seed}.", "Para usarlo, abre {command} con las mismas columnas, juzgado con {k} partes y la semilla {seed}.";
    cmpReadBeyond: "Some rows predicted lie beyond the data (see the table): take their predictions as guesses.", "Algunas filas predichas quedan fuera de los datos (ver la tabla): toma sus predicciones como conjeturas.";

    // In plain words.
    plainCmpIntro: "Several kinds of model can predict the same thing, and the fair question is which one does best with rows it has never seen. So StatLab split the rows into {k} parts. Each model learned from all the parts but one and was scored on that one, in turn, until every part had been the exam once.", "Varios tipos de modelo pueden predecir lo mismo, y la pregunta justa es cuál acierta más con filas que nunca ha visto. Por eso StatLab dividió las filas en {k} partes. Cada modelo aprendió de todas las partes menos una y se calificó con esa, por turnos, hasta que cada parte fue el examen una vez.";
    plainCmpData: "Here they predict {response} from {names}, with {n} rows.", "Aquí predicen {response} a partir de {names}, con {n} filas.";
    plainCmpDataMany: "Here they predict {response} from {p} predictors, with {n} rows.", "Aquí predicen {response} a partir de {p} predictores, con {n} filas.";
    plainCmpWhatLinear: "The regression is a formula that adds up an effect for each predictor.", "La regresión es una fórmula que suma un efecto por cada predictor.";
    plainCmpWhatPairs: "With pairs, one predictor may also change what another does.", "Con pares, un predictor también puede cambiar lo que hace otro.";
    plainCmpWhatCurves: "With curves, an effect may bend.", "Con curvas, un efecto puede doblarse.";
    plainCmpWhatTree: "The decision tree asks a few yes-or-no questions, one after another.", "El árbol de decisión hace unas pocas preguntas de sí o no, una tras otra.";
    plainCmpWhatForest: "The random forest averages hundreds of trees of such questions.", "El bosque aleatorio promedia cientos de árboles de preguntas de sí o no.";
    plainCmpWhatBoosting: "Gradient boosting adds up many small trees, each mending a little of what the ones before still got wrong.", "La potenciación del gradiente suma muchos árboles pequeños, y cada uno corrige un poco de lo que los anteriores aún fallaban.";
    plainCmpSuggest: "StatLab suggests {name}, which did best.", "StatLab sugiere {name}, que dio el mejor resultado.";
    plainCmpSuggestSimpler: "StatLab suggests {name}.", "StatLab sugiere {name}.";
    plainCmpMiss: "On rows it had not seen it is typically off by {own}, where guessing the average every time is off by {guess}.", "Con filas que no había visto suele fallar por {own}, mientras que suponer siempre el promedio falla por {guess}.";
    plainCmpWrong: "It put {own}% of the rows it had not seen in the wrong class, where always naming the commonest one, {class}, gets {guess}% wrong.", "Puso en la clase equivocada el {own}% de las filas que no había visto, mientras que nombrar siempre la más común, {class}, falla en el {guess}%.";
    plainCmpChancesHelp: "It names the right class no more often than that, but the chances it gives come closer to what really happens.", "No acierta la clase más veces que eso, pero las probabilidades que da se acercan más a lo que de verdad pasa.";
    plainCmpAhead: "By the numbers alone {best} came out ahead, with {own}, but a gap that size could be luck, and the simpler model is easier to understand and to check.", "Solo por los números, {best} quedó adelante, con {own}, pero una diferencia así puede ser azar, y el modelo más sencillo es más fácil de entender y de revisar.";
    plainCmpAheadWrong: "By the numbers alone {best} came out ahead, but a gap that size could be luck, and the simpler model is easier to understand and to check.", "Solo por los números, {best} quedó adelante, pero una diferencia así puede ser azar, y el modelo más sencillo es más fácil de entender y de revisar.";
    plainCmpUnsure: "Its lead over guessing is so uneven from row to row that on its own it could be luck, though another model here does beat guessing.", "Su ventaja sobre suponer es tan desigual de una fila a otra que por sí sola podría ser azar, aunque otro modelo aquí sí supera a suponer.";
    plainCmpChances: "The models are ranked by how much chance they gave to what really happened, so one that knows when it is unsure does better than one that is sure and wrong.", "Los modelos se ordenan por cuánta probabilidad dieron a lo que de verdad pasó, así que uno que sabe cuándo duda queda mejor que uno que está seguro y falla.";
    plainCmpNone: "None of these models is shown to do better than guessing, so StatLab suggests none of them.", "No se muestra que alguno de estos modelos acierte más que suponer, así que StatLab no sugiere ninguno.";
    plainCmpNoneFitted: "None of the models asked for could be fitted in every part, so there is nothing to set against guessing.", "Ninguno de los modelos pedidos se pudo ajustar en todas las partes, así que no hay nada que comparar con suponer.";
    plainCmpNoneGuess: "Guessing came out best: what the models learned did not hold in rows they had not seen.", "Suponer dio el mejor resultado: lo que aprendieron los modelos no se cumplió en filas que no habían visto.";
    plainCmpNoneBest: "The closest was {name}, but its lead over guessing is so small or so uneven that it could be luck.", "El que más se acercó fue {name}, pero su ventaja sobre suponer es tan pequeña o tan desigual que podría ser azar.";
    plainCmpTooSure: "One caution about {name}: in {rows} of the rows it called what really happened all but impossible. StatLab limits how much one such miss can count, and only with that limit does it look better than guessing, so StatLab does not count it as better.", "Un cuidado con {name}: en {rows} de las filas dio por casi imposible lo que de verdad pasó. StatLab limita cuánto puede contar un fallo así, y solo con ese límite parece mejor que suponer, así que StatLab no lo cuenta como mejor.";
    plainCmpSureWrong: "Take care with its chances: in {rows} of the rows it called what really happened all but impossible, so read its “never” as “hardly ever”.", "Ten cuidado con sus probabilidades: en {rows} de las filas dio por casi imposible lo que de verdad pasó, así que lee su «nunca» como «casi nunca».";
    plainCmpWorse: "Worse than the best one by more than chance would explain: {names}.", "Peores que el mejor por más de lo que explicaría el azar: {names}.";
    plainCmpWorseOne: "Worse than the best one by more than chance would explain: {names}.", "Peor que el mejor por más de lo que explicaría el azar: {names}.";
    plainCmpAlike: "The test does not settle whether these do worse than the best one: {names}.", "La prueba no resuelve si estos aciertan menos que el mejor: {names}.";
    plainCmpAlikeOne: "The test does not settle whether this one does worse than the best one: {names}.", "La prueba no resuelve si este acierta menos que el mejor: {names}.";
    plainCmpSame: "With these data {name} is the same model as {other}, so it is not listed twice.", "Con estos datos {name} es el mismo modelo que {other}, así que no aparece dos veces.";
    plainCmpColumns: "There was no place in the ranking for {name}: it would need {n} pieces, more than StatLab takes.", "No hubo lugar en la lista para {name}: necesitaría {n} piezas, más de las que StatLab admite.";
    plainCmpFailed: "There is no place in the ranking for {name}, since it could not be fitted in {n} of the {k} parts: {why}.", "No hay lugar en la lista para {name}, porque no se pudo ajustar en {n} de las {k} partes: {why}.";
    plainCmpFailedAll: "There is no place in the ranking for {name}, since it could not be fitted at all: {why}.", "No hay lugar en la lista para {name}, porque no se pudo ajustar: {why}.";
    plainCmpWhyLevels: "{levels} came in only one of the parts, and a formula says nothing about a category it has never met. To give the regression its turn, join that category with one like it or gather more of its rows", "solo en una de las partes hay filas con {levels}, y una fórmula no dice nada de una categoría que nunca vio. Para que la regresión tenga su turno, une esa categoría con otra parecida o reúne más filas de ella";
    plainCmpLevelOf: "{predictor} “{level}”", "{predictor} «{level}»";
    plainCmpFailedLevel: "There is no place in the ranking for {names}: {why}.", "No hay lugar en la lista para {names}: {why}.";
    plainCmpAside: "{levels} came in only one of the parts, and a formula says nothing about a category it has never met. So the {rows} rows with it were left out of every model’s exam, to keep the exam the same for all, though the models did learn from them. If that category matters to you, join it with one like it or gather more of its rows.", "Solo en una de las partes hay filas con {levels}, y una fórmula no dice nada de una categoría que nunca vio. Por eso las {rows} filas que la tienen quedaron fuera del examen de todos los modelos, para que el examen sea igual para todos, aunque los modelos sí aprendieron de ellas. Si esa categoría te importa, únela con otra parecida o reúne más filas de ella.";
    plainCmpAsideOne: "{levels} came in one row only, and a formula says nothing about a category it has never met. So that row was left out of every model’s exam, to keep the exam the same for all, though the models did learn from it. If that category matters to you, join it with one like it or gather more of its rows.", "Solo una fila tiene {levels}, y una fórmula no dice nada de una categoría que nunca vio. Por eso esa fila quedó fuera del examen de todos los modelos, para que el examen sea igual para todos, aunque los modelos sí aprendieron de ella. Si esa categoría te importa, únela con otra parecida o reúne más filas de ella.";
    plainCmpWhySeparated: "the predictors part the classes perfectly or nearly, and then no formula of this kind is the best one. That can be good news: look at the tree, which only needs a cutoff", "los predictores separan las clases por completo o casi, y entonces ninguna fórmula de este tipo es la mejor. Puede ser buena noticia: mira el árbol, que solo necesita un corte";
    plainCmpWhyRows: "there are too few rows for the many pieces of its formula", "hay muy pocas filas para tantas piezas de su fórmula";
    plainCmpWhyClass: "no row of some class was left to learn from", "no quedó ninguna fila de alguna clase de la cual aprender";
    plainCmpWhyFlat: "nothing in the predictors changes from one row to the next", "nada en los predictores cambia de una fila a otra";
    plainCmpWhySettle: "the calculation did not settle on an answer", "el cálculo no llegó a una respuesta estable";
    plainCmpFlatter: "The best of several always looks a little better than it is, since it was picked for its score. When StatLab makes this same choice again without each part, guessing included, and then scores it on that part, the choice is typically off by {v}: expect that with new rows.", "El mejor de varios siempre parece un poco mejor de lo que es, pues se eligió por su calificación. Cuando StatLab hace esta misma elección de nuevo sin cada parte, con suponer entre las opciones, y luego la califica con esa parte, la elección suele fallar por {v}: espera eso con filas nuevas.";
    plainCmpFlatterWrong: "The best of several always looks a little better than it is, since it was picked for its score. When StatLab makes this same choice again without each part, guessing included, and then scores it on that part, the choice gets {v}% wrong: expect that with new rows.", "El mejor de varios siempre parece un poco mejor de lo que es, pues se eligió por su calificación. Cuando StatLab hace esta misma elección de nuevo sin cada parte, con suponer entre las opciones, y luego la califica con esa parte, la elección falla en el {v}%: espera eso con filas nuevas.";
    plainCmpFlatterGuess: "Made that way the choice did no better than guessing, so do not lean on it until more rows confirm it.", "Hecha así, la elección no acertó más que suponer, así que no te apoyes en ella hasta que más filas la confirmen.";
    plainCmpRepeats: "{n} rows are the same as another in everything the models predict from. Are they pieces of one batch? If they are, tell StatLab which batch each came from, under “Rows that belong together”. Otherwise the exam holds near copies of what was learned, and every model looks better than it is.", "{n} filas son iguales a otra en todo aquello con que predicen los modelos. ¿Son piezas de un mismo lote? Si lo son, dile a StatLab de qué lote viene cada una, en «Filas que van juntas». Si no, el examen tiene casi copias de lo aprendido, y todo modelo parece mejor de lo que es.";
    plainCmpFlatterChances: "The best of several always looks a little better than it is, since it was picked for its score, so expect a little less with new rows.", "El mejor de varios siempre parece un poco mejor de lo que es, pues se eligió por su calificación, así que espera un poco menos con filas nuevas.";
    plainCmpNew: "Row {row}: {response} should come out near {fit}.", "Fila {row}: {response} debería quedar cerca de {fit}.";
    plainCmpNewEvent: "Row {row}: most likely {class}, and the chance of {event} is {fit}%.", "Fila {row}: lo más probable es {class}, y la probabilidad de {event} es del {fit}%.";
    plainCmpNewClass: "Row {row}: most likely {class}, with a chance of {fit}%.", "Fila {row}: lo más probable es {class}, con una probabilidad del {fit}%.";
    plainCmpNewNone: "Row {row}: the model suggested has no answer for it, since something it needs is missing.", "Fila {row}: el modelo sugerido no tiene respuesta para ella, pues falta algo que necesita.";
    plainCmpNewBeyond: "That row lies outside anything the models have seen ({names}), so take it as a guess.", "Esa fila queda fuera de todo lo que han visto los modelos ({names}), así que tómalo como una conjetura.";
    plainCmpNewMore: "The table has {count} more.", "La tabla tiene {count} más.";
    plainCmpLeftOutOne: "One row with an answer was left out, since it had no predictor or no group.", "Una fila con respuesta se dejó fuera, pues no tenía ningún predictor o ningún grupo.";
    plainCmpLeftOut: "{count} rows with an answer were left out, since they had no predictor or no group.", "{count} filas con respuesta se dejaron fuera, pues no tenían ningún predictor o ningún grupo.";
    plainCmpGapsOne: "One row was left out because it lacks some predictor and a regression needs them all. Without the regressions, the trees could use it.", "Una fila se dejó fuera porque le falta algún predictor y una regresión los necesita todos. Sin las regresiones, los árboles podrían usarla.";
    plainCmpGaps: "{count} rows were left out because they lack some predictor and a regression needs them all. Without the regressions, the trees could use them.", "{count} filas se dejaron fuera porque les falta algún predictor y una regresión los necesita todos. Sin las regresiones, los árboles podrían usarlas.";
    plainCmpFew: "{n} rows are few for choosing between models, so another batch of rows could change the order.", "{n} filas son pocas para elegir entre modelos, así que otro lote de filas podría cambiar el orden.";
    plainCmpNext: "Next, open {command} with the same columns to see what the model leans on, and check it with rows from new production before relying on it. A model that predicts well does not show what causes what. The choice stays yours: a formula or a tree that people can read may be worth more than a small gain.", "Lo que sigue: abre {command} con las mismas columnas para ver en qué se apoya el modelo, y revísalo con filas de producción nueva antes de confiar en él. Un modelo que predice bien no muestra qué causa qué. La decisión sigue siendo tuya: una fórmula o un árbol que la gente pueda leer puede valer más que una pequeña mejora.";
    plainCmpNextNone: "Next, look for better data rather than a fancier model: record what else could drive {response}, measure it more finely, or gather more rows.", "Lo que sigue: busca mejores datos en vez de un modelo más elaborado. Registra qué más podría mover {response}, mídelo con más detalle o reúne más filas.";
    plainCmpNextByClass: "But in naming the class, more than luck is at work: {name} put {own}% of the rows in the wrong one, where always naming the commonest gets {guess}% wrong. It can name the class and still be too sure of itself when it is wrong, and that is what this ranking punishes. Next, if you need only the class and not how likely it is, compare them again, ranked by the share of rows put in the wrong class.", "Pero al nombrar la clase hay algo más que azar: {name} puso en la equivocada el {own}% de las filas, mientras que nombrar siempre la más común falla en el {guess}%. Puede acertar la clase y aun así estar demasiado seguro cuando falla, y eso es lo que castiga este orden. Lo que sigue: si solo necesitas la clase y no qué tan probable es, compáralos otra vez, ordenados por la proporción de filas puestas en la clase equivocada.";

    // The details.
    detailsCmpFolds: "The {n} rows were dealt once into {k} folds, and every candidate learned from the same {k} sets of the other folds and predicted the same rows left out.", "Las {n} filas se repartieron una sola vez en {k} partes, y cada candidato aprendió de los mismos {k} conjuntos de las demás partes y predijo las mismas filas apartadas.";
    detailsCmpStratified: "Each fold got its share of every class.", "Cada parte recibió su proporción de cada clase.";
    detailsCmpGrouped: "Whole groups of {name} stayed in one fold.", "Los grupos completos de {name} quedaron en una sola parte.";
    detailsCmpNested: "Whatever a model tunes, it tuned without the rows that judge it (nested cross-validation): the tree’s size by the one-standard-error rule, and the number of boosted trees by the least loss, each on the other folds among those it learned from. The forest has 300 trees, and the rest are each command’s defaults.", "Lo que un modelo ajusta lo ajustó sin las filas que lo juzgan (validación cruzada anidada): el tamaño del árbol con la regla de un error estándar, y el número de árboles potenciados con la menor pérdida, cada uno con las demás partes de las que aprendió. El bosque tiene 300 árboles, y lo demás son los valores por omisión de cada comando.";
    detailsCmpLeast: "The regressions are least-squares fits of each predictor’s own effect; of those and every two-way interaction; and of those and the squares of the continuous predictors. Aliased terms are left out.", "Las regresiones son ajustes por mínimos cuadrados del efecto propio de cada predictor; de esos y toda interacción de dos factores; y de esos y los cuadrados de los predictores continuos. Los términos confundidos se dejan fuera.";
    detailsCmpLogistic: "The regressions are maximum-likelihood logistic fits (logit link) of each predictor’s own effect; of those and every two-way interaction; and of those and the squares of the continuous predictors. Aliased terms are left out.", "Las regresiones son ajustes logísticos de máxima verosimilitud (enlace logit) del efecto propio de cada predictor; de esos y toda interacción de dos factores; y de esos y los cuadrados de los predictores continuos. Los términos confundidos se dejan fuera.";
    detailsCmpRankError: "The ranking is by the mean squared error of the {n} predictions, shown as its root.", "El orden es por el error cuadrático medio de las {n} predicciones, mostrado como su raíz.";
    detailsCmpRankLossFrom: "The ranking is by the log loss, −(1/n)Σ ln p̂ of each row’s own class over the {n} rows. A chance below 1/(2n) = {floor} counts as {floor}, so no miss costs more than {most}.", "El orden es por la pérdida logarítmica, −(1/n)Σ ln p̂ de la clase de cada fila, con las {n} filas. Una probabilidad menor que 1/(2n) = {floor} cuenta como {floor}, así que ningún fallo cuesta más de {most}.";
    detailsCmpCapped: "That bound acts on {rows} rows of {name}: with its chances as they are its log loss is {loss}, not {v}.", "Ese límite actúa en {rows} filas de {name}: con sus probabilidades tal cual su pérdida logarítmica es {loss}, no {v}.";
    detailsCmpCappedRule: "A model beats guessing only when it does so with its chances as they are too.", "Un modelo supera a suponer solo si también lo hace con sus probabilidades tal cual.";
    detailsCmpRankWrongClass: "The ranking is by the share of the {n} rows put in the wrong class, each in the class of its largest chance; guessing names the commonest class of them all, {class}.", "El orden es por la proporción de las {n} filas puestas en la clase equivocada, cada una en la clase de mayor probabilidad; suponer nombra la clase más común de todas ellas, {class}.";
    detailsCmpTestRows: "Each candidate is told from the best by the paired t test of the {m} rows’ differences in loss, d, with Nadeau and Bengio’s correction for models that learned from nearly the same rows: t = d̄/√((1 + K/(K − 1))·s²/m), with K = {k} folds, on m − 1 = {df} degrees of freedom, two-sided.", "Cada candidato se distingue del mejor con la prueba t pareada de las diferencias de pérdida, d, de las {m} filas, con la corrección de Nadeau y Bengio para modelos que aprendieron de casi las mismas filas: t = d̄/√((1 + K/(K − 1))·s²/m), con K = {k} partes y m − 1 = {df} grados de libertad, bilateral.";
    detailsCmpTestGroups: "Each candidate is told from the best by a paired t test of the rows’ differences in loss, d, over whole groups, since rows of one group share their luck: their departures from d̄ are added up within each of the {m} groups, SE² = (1 + K/(K − 1))·m/(m − 1)·Σ(Σ(d − d̄))²/n², with Nadeau and Bengio’s correction for models that learned from nearly the same rows and K = {k} folds, on m − 1 = {df} degrees of freedom, two-sided.", "Cada candidato se distingue del mejor con una prueba t pareada de las diferencias de pérdida, d, de las filas por grupos completos, pues las filas de un grupo comparten su suerte: sus desviaciones de d̄ se suman dentro de cada uno de los {m} grupos, SE² = (1 + K/(K − 1))·m/(m − 1)·Σ(Σ(d − d̄))²/n², con la corrección de Nadeau y Bengio para modelos que aprendieron de casi las mismas filas y K = {k} partes, con m − 1 = {df} grados de libertad, bilateral.";
    detailsCmpHolm: "The p-values are adjusted by Holm’s method, and none is below what as many differences all on one side would give, 2·½ᵐ of the m that are not 0.", "Los valores p se ajustan por el método de Holm, y ninguno baja de lo que darían tantas diferencias todas del mismo lado, 2·½ᵐ con las m que no son 0.";
    detailsCmpTestShown: "Here, {name} less {best}: d̄ = {d}, standard error {se}, t = {t}, p = {p}, adjusted {adjusted}.", "Aquí, {name} menos {best}: d̄ = {d}, error estándar {se}, t = {t}, p = {p}, ajustado {adjusted}.";
    detailsCmpLearnedHere: "The test speaks of the models as learned from these rows. Two kinds of model as good as each other on average, trees above all, can still be told apart when one of them learned better here: it says which to use now, not which kind is better in general.", "La prueba habla de los modelos tal como aprendieron de estas filas. Dos tipos de modelo igual de buenos en promedio, sobre todo los árboles, aún pueden distinguirse cuando uno de ellos aprendió mejor aquí: dice cuál usar ahora, no qué tipo es mejor en general.";
    detailsCmpBeats: "Whether a model beats guessing is asked by the one-sided t test without that correction, adjusted by Holm’s method too: where there is nothing to find a model does worse than guessing, since it learns the noise, so the plain test keeps its level.", "Si un modelo supera a suponer se pregunta con la prueba t unilateral sin esa corrección, también ajustada por el método de Holm: donde no hay nada que hallar un modelo acierta menos que suponer, pues aprende el ruido, así que la prueba simple conserva su nivel.";
    detailsCmpBeatsShown: "Here, {name} less guessing: d̄ = {d}, t = {t}, adjusted p = {adjusted}.", "Aquí, {name} menos suponer: d̄ = {d}, t = {t}, p ajustado = {adjusted}.";
    detailsCmpByClass: "Since no model’s chances beat guessing’s, the same rule was applied to the share misclassified as well, and suggests {name}.", "Como las probabilidades de ningún modelo superan a las de suponer, la misma regla se aplicó también a la proporción mal clasificada, y sugiere {name}.";
    detailsCmpSimulatedNumber: "In StatLab’s simulations of 30 to 300 rows in 3 to 10 folds, at a level of 5%, some model was said to beat guessing in at most 1% of the data sets with nothing to find, and one of several straight lines equally good was told from the best in at most 1%.", "En las simulaciones de StatLab de 30 a 300 filas en 3 a 10 partes, a un nivel del 5%, se dijo que algún modelo superaba a suponer en a lo más el 1% de los conjuntos de datos sin nada que hallar, y una de varias rectas igual de buenas se distinguió de la mejor en a lo más el 1%.";
    detailsCmpSimulatedClasses: "In StatLab’s simulations of 30 to 300 rows of two or three classes with nothing to find, in 3 to 10 folds and at a level of 5%, some model was said to beat guessing in at most 1% of the data sets by the log loss and 3% by the share misclassified.", "En las simulaciones de StatLab de 30 a 300 filas de dos o tres clases sin nada que hallar, en 3 a 10 partes y a un nivel del 5%, se dijo que algún modelo superaba a suponer en a lo más el 1% de los conjuntos de datos con la pérdida logarítmica y el 3% con la proporción mal clasificada.";
    detailsCmpSimulatedGroups: "In StatLab’s simulations of 20 to 60 groups of rows that share their luck, with nothing to find, in 3 to 10 folds and at a level of 5%, some model was said to beat guessing in at most 2.3% of the data sets.", "En las simulaciones de StatLab de 20 a 60 grupos de filas que comparten su suerte, sin nada que hallar, en 3 a 10 partes y a un nivel del 5%, se dijo que algún modelo superaba a suponer en a lo más el 2.3% de los conjuntos de datos.";
    detailsCmpRule: "The one suggested is the simplest candidate that beats guessing and is not told from the best, in the order guessing, regression by its number of terms, decision tree, random forest, gradient boosting. Not being told apart is not proof of being as good.", "El sugerido es el candidato más sencillo que supera a suponer y no se distingue del mejor, en el orden suponer, regresión por su número de términos, árbol de decisión, bosque aleatorio, potenciación del gradiente. No distinguirse no demuestra ser igual de bueno.";
    detailsCmpPickedRule: "The best figure of several is biased toward good luck (Varma and Simon, 2006). Judging each fold by what this very rule suggests on the others, guessing when it suggests nothing, gives {v}, against {own} for {name}.", "La mejor cifra de varias está sesgada hacia la buena suerte (Varma y Simon, 2006). Juzgar cada parte con lo que esta misma regla sugiere en las demás, suponer cuando no sugiere nada, da {v}, frente a {own} de {name}.";
    detailsCmpAside: "The {rows} rows of levels that a single fold holds ({levels}) judge no candidate, since a regression learned without that fold has no answer for them; every candidate is judged on the other {n}, and learned from them all.", "Las {rows} filas de niveles que tiene una sola parte ({levels}) no juzgan a ningún candidato, pues una regresión que aprendió sin esa parte no tiene respuesta para ellas; todos los candidatos se juzgan con las otras {n}, y aprendieron de todas.";
    detailsCmpAssumes: "This assumes rows (or groups) independent of one another and new rows drawn as these were; if the process drifts, judge the model on later rows. The folds share most of their learning rows, so the tests are approximate. Every figure is that of a model learned from {share}% of the rows; the predictions are from the model of all of them.", "Esto supone filas (o grupos) independientes entre sí y filas nuevas como estas; si el proceso se desplaza, juzga el modelo con filas posteriores. Las partes comparten casi todas sus filas de aprendizaje, así que las pruebas son aproximadas. Cada cifra es la de un modelo que aprendió del {share}% de las filas; las predicciones son del modelo de todas.";
    detailsCmpReference: "References: Stone, “Cross-validatory choice and assessment of statistical predictions”, Journal of the Royal Statistical Society B 36 (1974); Nadeau and Bengio, “Inference for the generalization error”, Machine Learning 52 (2003); Varma and Simon, “Bias in error estimation when using cross-validation for model selection”, BMC Bioinformatics 7 (2006). The folds and every draw come from NumPy’s generator with the seed {seed}, so the same seed gives the same numbers.", "Referencias: Stone, “Cross-validatory choice and assessment of statistical predictions”, Journal of the Royal Statistical Society B 36 (1974); Nadeau y Bengio, “Inference for the generalization error”, Machine Learning 52 (2003); Varma y Simon, “Bias in error estimation when using cross-validation for model selection”, BMC Bioinformatics 7 (2006). Las partes y cada sorteo vienen del generador de NumPy con la semilla {seed}, así que la misma semilla da los mismos números.";

    // The glossary.
    glossaryCmpGuess: "the simplest prediction, the same for every row: the average of the rows learned from, or each class’s share of them. A model worth having does better", "la predicción más simple, igual para todas las filas: el promedio de las filas de las que se aprende, o la proporción de cada clase. Un modelo que valga la pena acierta más";
    glossaryCmpFolds: "the parts the rows are split into; each is predicted once by models that learned from the others", "las partes en que se dividen las filas; cada una se predice una vez con modelos que aprendieron de las demás";
    glossaryCmpRmse: "the root of the mean squared error: how far off a prediction typically is, in the response’s units, large misses counting more", "la raíz del error cuadrático medio: cuánto suele fallar una predicción, en las unidades de la respuesta; los errores grandes cuentan más";
    glossaryCmpR2: "the share of the response’s spread that the predictions account for; 0 is no better than the average, and below 0 is worse", "la parte de la dispersión de la respuesta que explican las predicciones; 0 no es mejor que el promedio, y menos de 0 es peor";
    glossaryCmpLogLoss: "minus the mean logarithm of the chance given to what happened, a chance too near 0 counted as one row in twice the rows; lower is better, and being sure and wrong costs most", "menos el promedio del logaritmo de la probabilidad dada a lo que ocurrió; una probabilidad demasiado cercana a 0 cuenta como una fila entre el doble de las filas; menor es mejor, y estar seguro y fallar es lo que más cuesta";
    glossaryCmpArea: "the chance that a row of one class is given a higher chance of it than a row of the other; 0.5 is guessing and 1 is perfect", "la probabilidad de que una fila de una clase reciba una probabilidad mayor de serlo que una fila de la otra; 0.5 es suponer y 1 es perfecto";
    glossaryCmpGuessP: "how often a model that finds nothing would seem this much better than guessing, counting all the models tried", "con qué frecuencia un modelo que no halla nada parecería superar tanto a suponer, contando todos los modelos probados";
    glossaryCmpBestP: "how often two equally good models would differ this much by the luck of these rows alone, counting all the models tried", "con qué frecuencia dos modelos igual de buenos diferirían tanto solo por la suerte de estas filas, contando todos los modelos probados";
}

fn f(value: &Value) -> f64 {
    value_of(value, f64::NAN)
}

fn count(n: f64) -> Value {
    num("count", n)
}

/// A result as the builder's meta and the engine's output give it.
pub struct Study<'a> {
    pub meta: &'a Value,
    pub value: &'a Value,
    pub classes: &'a [Value],
    predictors: &'a [Value],
    pub candidates: &'a [Value],
    pub n: f64,
}

impl<'a> Study<'a> {
    pub fn new(meta: &'a Value, value: &'a Value) -> Self {
        let of = |from: &'a Value, key: &str| from[key].as_array().map_or(&[][..], Vec::as_slice);
        Study {
            meta,
            value,
            classes: of(meta, "classes"),
            predictors: of(meta, "predictors"),
            candidates: of(value, "candidates"),
            n: f(&value["n"]),
        }
    }

    pub fn is_number(&self) -> bool {
        self.classes.is_empty()
    }

    pub fn by_wrong(&self) -> bool {
        self.meta["measure"] == json!("wrong")
    }

    pub fn folds(&self) -> f64 {
        self.value["folds"].as_array().map_or(0.0, |folds| folds.len() as f64)
    }

    pub fn best(&self) -> usize {
        f(&self.value["best"]) as usize
    }

    pub fn suggested(&self) -> Option<usize> {
        self.value["suggested"].as_u64().map(|c| c as usize)
    }

    pub fn judged(&self, c: usize) -> bool {
        self.candidates[c]["status"] == json!("ok")
    }

    /// The candidates ranked, the best first.
    pub fn order(&self) -> Vec<usize> {
        self.value["order"].as_array().into_iter().flatten().map(|c| f(c) as usize).filter(|&c| c < self.candidates.len()).collect()
    }

    pub fn told(&self, c: usize) -> bool {
        self.candidates[c]["told"] == json!(true)
    }

    pub fn beats(&self, c: usize) -> bool {
        self.candidates[c]["beats"] == json!(true)
    }

    fn kind(&self, c: usize) -> &str {
        self.candidates[c]["kind"].as_str().unwrap_or_default()
    }

    /// A candidate's name in tables and charts.
    pub fn name(&self, c: usize) -> Value {
        p(match self.kind(c) {
            "linear" => "cmpLinear",
            "interactions" => "cmpInteractions",
            "quadratic" => "cmpQuadratic",
            "tree" => "cmpTree",
            "forest" => "cmpForest",
            "boosting" => "cmpBoosting",
            _ if self.is_number() => "cmpGuess",
            _ => "cmpGuessClass",
        })
    }

    /// Its name within a sentence.
    fn said(&self, c: usize) -> Value {
        p(said(self.kind(c)))
    }

    pub fn predictor(&self, j: &Value) -> Value {
        self.predictors.get(f(j) as usize).map_or(json!(""), |one| one["name"].clone())
    }

    /// The commonest class of the rows.
    fn commonest(&self) -> usize {
        let count = |k: usize| f(&self.value["counts"][k]);
        (0..self.classes.len()).fold(0, |best, k| if count(k) > count(best) { k } else { best })
    }

    /// A candidate's figures on the rows held out, as a clause.
    fn figure(&self, c: usize) -> Value {
        let held = &self.candidates[c]["held"];
        if self.is_number() {
            return m("cmpFigureNumber", &[("v", num("sig4", f(&held["rmse"]))), ("r2", num("fixed2", 100.0 * f(&held["r2"])))]);
        }
        let wrong = ("wrong", num("fixed2", 100.0 * f(&held["error"])));
        if self.by_wrong() {
            m("cmpFigureWrong", &[wrong])
        } else {
            m("cmpFigureClasses", &[wrong, ("v", num("fixed4", f(&held["logLoss"])))])
        }
    }

    /// The choice's own figure, in the measure the ranking takes.
    pub fn picked(&self) -> Value {
        self.measured(f(&self.value["picked"]["loss"]))
    }

    fn measured(&self, loss: f64) -> Value {
        if self.is_number() {
            num("sig4", loss)
        } else if self.by_wrong() {
            num("fixed2", 100.0 * loss)
        } else {
            num("fixed4", loss)
        }
    }

    /// The command that fits a candidate, and its terms if it is a regression.
    fn command(&self, c: usize) -> (Value, Option<Value>) {
        let terms = match self.kind(c) {
            "linear" => "cmpTermsLinear",
            "interactions" => "cmpTermsInteractions",
            "quadratic" => "cmpTermsQuadratic",
            "tree" => return (p("cmpOpenTree"), None),
            "forest" => return (p("cmpOpenForest"), None),
            _ => return (p("cmpOpenBoosting"), None),
        };
        let command = match self.classes.len() {
            0 => "cmpOpenFit",
            2 => "cmpOpenBinary",
            _ => "cmpOpenNominal",
        };
        (p(command), Some(p(terms)))
    }

    /// The candidates besides guessing that are not told from the best (or are), other than it and the
    /// one suggested.
    fn others(&self, told: bool) -> Vec<usize> {
        self.order().into_iter().filter(|&c| c != 0 && c != self.best() && Some(c) != self.suggested() && self.told(c) == told).collect()
    }

    fn list_said(&self, of: &[usize]) -> Value {
        list(of.iter().map(|&c| self.said(c)).collect())
    }

    /// When no model's chances beat guessing's: the one the same rule suggests by the classes they name,
    /// with the share it puts in the wrong one and guessing's.
    fn by_class(&self) -> Option<(usize, f64, f64)> {
        let c = self.value["byClass"].as_u64()? as usize;
        let error = |c: usize| f(&self.candidates[c]["held"]["error"]);
        (c < self.candidates.len()).then(|| (c, error(c), error(0)))
    }

    /// The rows that judge the models: all but those of a level a single fold has.
    pub fn judging(&self) -> f64 {
        self.value["judged"].as_f64().unwrap_or(self.n)
    }

    /// The least chance counted in the log loss.
    pub fn floor(&self) -> Value {
        num("sig3", 0.5 / self.judging())
    }

    /// Whether whole groups, rather than rows, carry the tests.
    pub fn grouped(&self) -> bool {
        !self.meta["group"].is_null()
    }

    /// The levels whose rows are all in one fold, each as the message says it.
    pub fn alone(&self, key: &str) -> Value {
        let of = self.value["unseen"]["of"].as_array().map_or(&[][..], Vec::as_slice);
        let mut said: Vec<Value> = of
            .iter()
            .take(MOST_NAMES)
            .map(|one| {
                let level = self
                    .predictors
                    .get(f(&one["predictor"]) as usize)
                    .map_or(json!(""), |j| j["levels"][f(&one["level"]) as usize].clone());
                m(key, &[("predictor", self.predictor(&one["predictor"])), ("level", level)])
            })
            .collect();
        if of.len() > MOST_NAMES {
            said.push(m("cmpLevelsMore", &[("n", count((of.len() - MOST_NAMES) as f64))]));
        }
        list(said)
    }

    /// The rows set aside from judging for such levels.
    pub fn aside(&self) -> f64 {
        if self.value["unseen"]["aside"] == json!(true) { f(&self.value["unseen"]["rows"]) } else { 0.0 }
    }

    /// Where the bound on the log loss acts on a candidate: the rows, and the loss without it.
    fn capped(&self, c: usize) -> Option<(f64, f64)> {
        let capped = &self.candidates[c]["capped"];
        capped.is_object().then(|| (f(&capped["rows"]), f(&capped["loss"])))
    }

    /// Whether a candidate would have beaten guessing but for that bound.
    fn too_sure(&self, c: usize) -> bool {
        self.capped(c).is_some()
            && !self.by_wrong()
            && !self.beats(c)
            && f(&self.candidates[c]["guess"]["adjusted"]) < f(&self.meta["alpha"])
    }

    /// Whether some model besides guessing was judged.
    fn some(&self) -> bool {
        (1..self.candidates.len()).any(|c| self.judged(c))
    }
}

/// A share as the tables' percent, without the zeros at its end.
fn percent(share: f64, places: i32) -> Value {
    let unit = 10f64.powi(places);
    num("number", (100.0 * share * unit).round() / unit)
}

fn said(kind: &str) -> &'static str {
    match kind {
        "linear" => "plainCmpLinear",
        "interactions" => "plainCmpInteractions",
        "quadratic" => "plainCmpQuadratic",
        "tree" => "plainCmpTree",
        "forest" => "plainCmpForest",
        "boosting" => "plainCmpBoosting",
        _ => "plainCmpGuess",
    }
}

/// The readings of a comparison.
pub fn comparison_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let study = Study::new(meta, value);
    let best = study.best();
    let mut out = Vec::new();
    if let Some(c) = study.suggested() {
        out.push(m("cmpReadSuggested", &[("name", study.name(c)), ("figure", study.figure(c))]));
        if c != best {
            let adjusted = f(&study.candidates[c]["best"]["adjusted"]);
            out.push(m("cmpReadBest", &[("name", study.name(best)), ("figure", study.figure(best)), ("p", p_shown(adjusted))]));
        }
    } else {
        out.push(m("cmpReadNone", &[("alpha", num("number", f(&meta["alpha"])))]));
        if let Some((c, own, guess)) = study.by_class() {
            let share = |v: f64| num("fixed2", 100.0 * v);
            out.push(m("cmpReadByClass", &[("name", study.name(c)), ("own", share(own)), ("guess", share(guess))]));
        }
    }
    out.push(m("cmpReadGuess", &[("figure", study.figure(0))]));
    if study.suggested().is_some() {
        for (told, key) in [(false, "cmpReadAlike"), (true, "cmpReadWorse")] {
            let names = study.others(told);
            if !names.is_empty() {
                out.push(m(key, &[("names", list(names.iter().map(|&c| study.name(c)).collect()))]));
            }
        }
    }
    for c in study.order() {
        if let Some((rows, loss)) = study.capped(c) {
            let slots = [
                ("name", study.name(c)),
                ("rows", count(rows)),
                ("floor", study.floor()),
                ("loss", num("fixed4", loss)),
                ("v", num("fixed4", f(&study.candidates[c]["held"]["logLoss"]))),
            ];
            out.push(m(if rows == 1.0 { "cmpReadCappedOne" } else { "cmpReadCapped" }, &slots));
        }
    }
    match study.aside() {
        0.0 => {}
        1.0 => out.push(m("cmpReadAsideOne", &[("levels", study.alone("cmpLevelOf"))])),
        rows => out.push(m("cmpReadAside", &[("rows", count(rows)), ("levels", study.alone("cmpLevelOf"))])),
    }
    let failed: Vec<Value> =
        (0..study.candidates.len()).filter(|&c| study.candidates[c]["status"] == json!("failed")).map(|c| study.name(c)).collect();
    if !failed.is_empty() {
        out.push(m("cmpReadUnranked", &[("names", list(failed))]));
    }
    if let Some(c) = study.suggested() {
        if best != 0 && study.order().len() > 2 {
            out.push(m(
                "cmpReadPickedRule",
                &[("v", if study.by_wrong() { m("boostPercent", &[("v", study.picked())]) } else { study.picked() })],
            ));
        }
        out.push(match study.command(c) {
            (command, Some(terms)) => m("cmpReadOpenRegression", &[("command", command), ("terms", terms)]),
            (command, None) => {
                m("cmpReadOpenTrees", &[("command", command), ("k", count(study.folds())), ("seed", count(f(&meta["seed"])))])
            }
        });
    }
    if value["predicted"].as_array().is_some_and(|rows| rows.iter().any(|row| row["beyond"].as_array().is_some_and(|b| !b.is_empty()))) {
        out.push(p("cmpReadBeyond"));
    }
    if let Some(repeats) = value["repeats"].as_f64().filter(|n| *n > 0.0) {
        out.push(m("cmpReadRepeats", &[("n", count(repeats))]));
    }
    out
}

/// The class of the largest chance, and that chance.
pub fn likeliest(chances: &Value) -> (usize, f64) {
    let chances: Vec<f64> = chances.as_array().map_or(Vec::new(), |list| list.iter().map(f).collect());
    let most = chances.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (chances.iter().position(|c| *c >= most - 1e-9).unwrap_or(0), most)
}

/// In plain words and The details of a comparison.
pub fn comparison_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let study = Study::new(meta, value);
    (plain(&study), details(&study))
}

fn plain(study: &Study) -> Vec<Value> {
    let value = study.value;
    let response = || ("response", study.meta["response"].clone());
    let k = ("k", count(study.folds()));
    let predictors = study.predictors.len();
    let what = if predictors <= MOST_NAMES {
        let names = list(study.predictors.iter().map(|one| one["name"].clone()).collect());
        m("plainCmpData", &[response(), ("names", names), ("n", count(study.n))])
    } else {
        m("plainCmpDataMany", &[response(), ("p", count(predictors as f64)), ("n", count(study.n))])
    };
    let mut out = vec![join(vec![m("plainCmpIntro", std::slice::from_ref(&k)), what])];
    let mut kinds = Vec::new();
    let has = |kind: &str| (0..study.candidates.len()).any(|c| study.kind(c) == kind);
    if has("linear") || has("interactions") || has("quadratic") {
        kinds.push(p("plainCmpWhatLinear"));
    }
    for (there, key) in [
        (has("interactions") || has("quadratic"), "plainCmpWhatPairs"),
        (has("quadratic"), "plainCmpWhatCurves"),
        (has("tree"), "plainCmpWhatTree"),
        (has("forest"), "plainCmpWhatForest"),
        (has("boosting"), "plainCmpWhatBoosting"),
    ] {
        if there {
            kinds.push(p(key));
        }
    }
    out.push(join(kinds));

    // What came out, the lack of anything useful first of all.
    let best = study.best();
    let mut verdict = Vec::new();
    let shown = |c: usize| -> Vec<Value> {
        let (own, guess) = (&study.candidates[c]["held"], &study.candidates[0]["held"]);
        if study.is_number() {
            return vec![m("plainCmpMiss", &[("own", num("sig4", f(&own["rmse"]))), ("guess", num("sig4", f(&guess["rmse"])))])];
        }
        let (own, guess) = (f(&own["error"]), f(&guess["error"]));
        let mut out = vec![m(
            "plainCmpWrong",
            &[("own", percent(own, 2)), ("guess", percent(guess, 2)), ("class", study.classes[study.commonest()].clone())],
        )];
        if own >= guess && !study.by_wrong() {
            out.push(p("plainCmpChancesHelp"));
        }
        out
    };
    match study.suggested() {
        Some(c) if c == best => {
            verdict.push(m("plainCmpSuggest", &[("name", study.said(c))]));
            verdict.extend(shown(c));
            if !study.beats(c) && !study.too_sure(c) {
                verdict.push(p("plainCmpUnsure"));
            }
        }
        Some(c) => {
            verdict.push(m("plainCmpSuggestSimpler", &[("name", study.said(c))]));
            verdict.extend(shown(c));
            let ahead = ("best", study.said(best));
            verdict.push(if study.is_number() {
                m("plainCmpAhead", &[ahead, ("own", num("sig4", f(&study.candidates[best]["held"]["rmse"])))])
            } else {
                m("plainCmpAheadWrong", &[ahead])
            });
        }
        None if !study.some() => verdict.push(p("plainCmpNoneFitted")),
        None => {
            verdict.push(p("plainCmpNone"));
            verdict.push(if best == 0 { p("plainCmpNoneGuess") } else { m("plainCmpNoneBest", &[("name", study.said(best))]) });
        }
    }
    if !study.is_number() && !study.by_wrong() && study.some() {
        verdict.push(p("plainCmpChances"));
        for c in study.order() {
            let (Some((rows, _)), true) = (study.capped(c), study.too_sure(c) || study.suggested() == Some(c)) else { continue };
            let rows = ("rows", count(rows));
            verdict.push(if study.too_sure(c) {
                m("plainCmpTooSure", &[("name", study.said(c)), rows])
            } else {
                m("plainCmpSureWrong", &[rows])
            });
        }
    }
    out.push(join(verdict));

    // The rest of them, and those with no place.
    let mut rest = Vec::new();
    if study.suggested().is_some() {
        for (told, one, many) in [(false, "plainCmpAlikeOne", "plainCmpAlike"), (true, "plainCmpWorseOne", "plainCmpWorse")] {
            let names = study.others(told);
            if !names.is_empty() {
                rest.push(m(if names.len() == 1 { one } else { many }, &[("names", study.list_said(&names))]));
            }
        }
    }
    // The regressions a level stopped are named once, with the level and what to do.
    let of_level = |candidate: &Value| candidate["failed"].as_array().is_some_and(|all| all.iter().any(|one| one["why"] == json!("level")));
    let stopped: Vec<usize> = (0..study.candidates.len()).filter(|&c| of_level(&study.candidates[c])).collect();
    if !stopped.is_empty() {
        let why = m("plainCmpWhyLevels", &[("levels", study.alone("plainCmpLevelOf"))]);
        rest.push(m("plainCmpFailedLevel", &[("names", study.list_said(&stopped)), ("why", why)]));
    }
    match study.aside() {
        0.0 => {}
        1.0 => rest.push(m("plainCmpAsideOne", &[("levels", study.alone("plainCmpLevelOf"))])),
        rows => rest.push(m("plainCmpAside", &[("levels", study.alone("plainCmpLevelOf")), ("rows", count(rows))])),
    }
    for (c, candidate) in study.candidates.iter().enumerate() {
        let name = ("name", study.said(c));
        match candidate["status"].as_str() {
            Some("same") => {
                rest.push(m("plainCmpSame", &[name, ("other", p(said(candidate["same"].as_str().unwrap_or_default())))]));
            }
            Some("columns") => rest.push(m("plainCmpColumns", &[name, ("n", count(f(&candidate["size"])))])),
            Some("failed") if !of_level(candidate) => {
                let first = &candidate["failed"][0];
                let why = p(match first["why"].as_str() {
                    Some("separated") => "plainCmpWhySeparated",
                    Some("rows") => "plainCmpWhyRows",
                    Some("class") => "plainCmpWhyClass",
                    Some("flat") => "plainCmpWhyFlat",
                    _ => "plainCmpWhySettle",
                });
                let folds: f64 = candidate["failed"].as_array().into_iter().flatten().map(|one| f(&one["folds"])).sum();
                rest.push(if folds == 0.0 {
                    m("plainCmpFailedAll", &[name, ("why", why)])
                } else {
                    m("plainCmpFailed", &[name, ("n", count(folds)), k.clone(), ("why", why)])
                });
            }
            _ => {}
        }
    }
    if !rest.is_empty() {
        out.push(join(rest));
    }

    // Rows to predict, by the one suggested.
    let predicted = value["predicted"].as_array().map_or(&[][..], Vec::as_slice);
    if study.suggested().is_some() && !predicted.is_empty() {
        let mut rows = Vec::new();
        let most = if predicted.len() == MOST_ROWS + 1 { predicted.len() } else { MOST_ROWS };
        for one in predicted.iter().take(most) {
            let row = ("row", count(f(&one["row"]) + 1.0));
            let fit = &one["suggested"];
            rows.push(if fit.is_null() {
                m("plainCmpNewNone", &[row])
            } else if study.is_number() {
                m("plainCmpNew", &[row, response(), ("fit", num("data", f(fit)))])
            } else {
                let (class, chance) = likeliest(fit);
                let class = ("class", study.classes[class].clone());
                // With two classes, the chance of the second, as the table has it.
                match (study.classes, fit) {
                    ([_, event], Value::Array(chances)) => {
                        m("plainCmpNewEvent", &[row, class, ("event", event.clone()), ("fit", percent(f(&chances[1]), 1))])
                    }
                    _ => m("plainCmpNewClass", &[row, class, ("fit", percent(chance, 1))]),
                }
            });
            let outside = one["beyond"].as_array().map_or(&[][..], Vec::as_slice);
            if !fit.is_null() && !outside.is_empty() {
                rows.push(m("plainCmpNewBeyond", &[("names", list(outside.iter().map(|j| study.predictor(j)).collect()))]));
            }
        }
        if predicted.len() > most {
            rows.push(m("plainCmpNewMore", &[("count", count((predicted.len() - most) as f64))]));
        }
        out.push(join(rows));
    }

    // What to keep in mind.
    let mut mind = Vec::new();
    if study.suggested().is_some() && study.order().len() > 2 {
        mind.push(if study.is_number() {
            m("plainCmpFlatter", &[("v", num("sig4", f(&value["picked"]["loss"])))])
        } else if study.by_wrong() {
            m("plainCmpFlatterWrong", &[("v", percent(f(&value["picked"]["loss"]), 2))])
        } else {
            p("plainCmpFlatterChances")
        });
        if f(&value["picked"]["loss"]) >= f(&study.candidates[0]["loss"]) {
            mind.push(p("plainCmpFlatterGuess"));
        }
    }
    if let Some(repeats) = value["repeats"].as_f64().filter(|n| *n > 0.0) {
        mind.push(m("plainCmpRepeats", &[("n", count(repeats))]));
    }
    for (key, one, many) in [("leftOut", "plainCmpLeftOutOne", "plainCmpLeftOut"), ("gaps", "plainCmpGapsOne", "plainCmpGaps")] {
        match f(&value[key]) {
            1.0 => mind.push(p(one)),
            left if left > 1.0 => mind.push(m(many, &[("count", count(left))])),
            _ => {}
        }
    }
    if study.n < FEW {
        mind.push(m("plainCmpFew", &[("n", count(study.n))]));
    }
    if !mind.is_empty() {
        out.push(join(mind));
    }
    out.push(match study.suggested() {
        Some(c) => m("plainCmpNext", &[("command", study.command(c).0)]),
        None => match study.by_class() {
            Some((c, own, guess)) => {
                m("plainCmpNextByClass", &[("name", study.said(c)), ("own", percent(own, 2)), ("guess", percent(guess, 2))])
            }
            None => m("plainCmpNextNone", &[response()]),
        },
    });
    out
}

fn details(study: &Study) -> Vec<Value> {
    let (meta, value) = (study.meta, study.value);
    let (n, k) = (("n", count(study.n)), ("k", count(study.folds())));
    let mut method = vec![m("detailsCmpFolds", &[n.clone(), k])];
    if !meta["group"].is_null() {
        method.push(m("detailsCmpGrouped", &[("name", meta["group"].clone())]));
    } else if !study.is_number() {
        method.push(p("detailsCmpStratified"));
    }
    let has = |kinds: &[&str]| (0..study.candidates.len()).any(|c| kinds.contains(&study.kind(c)));
    if has(&["tree", "forest", "boosting"]) {
        method.push(p("detailsCmpNested"));
    }
    if has(&["linear", "interactions", "quadratic"]) {
        method.push(p(if study.is_number() { "detailsCmpLeast" } else { "detailsCmpLogistic" }));
    }
    let judging = ("n", count(study.judging()));
    if study.aside() > 0.0 {
        let levels = ("levels", study.alone("cmpLevelOf"));
        method.push(m("detailsCmpAside", &[("rows", count(study.aside())), levels, judging.clone()]));
    }
    let mut out = vec![join(method)];
    out.push(if study.is_number() {
        m("detailsCmpRankError", &[judging])
    } else if study.by_wrong() {
        m("detailsCmpRankWrongClass", &[judging, ("class", study.classes[study.commonest()].clone())])
    } else {
        let most = num("sig4", (2.0 * study.judging()).ln());
        let mut said = vec![m("detailsCmpRankLossFrom", &[judging, ("floor", study.floor()), ("most", most)])];
        for c in study.order() {
            if let Some((rows, loss)) = study.capped(c) {
                let v = num("fixed4", f(&study.candidates[c]["held"]["logLoss"]));
                said.push(m(
                    "detailsCmpCapped",
                    &[("rows", count(rows)), ("name", study.said(c)), ("loss", num("fixed4", loss)), ("v", v)],
                ));
            }
        }
        if said.len() > 1 {
            said.push(p("detailsCmpCappedRule"));
        }
        join(said)
    });
    let best = study.best();
    let shown = study.suggested().filter(|&c| c != 0);
    // The one compared: the suggested, or the runner-up when it is the best itself.
    let other = shown.filter(|&c| c != best).or_else(|| study.order().get(1).copied());
    let t = |test: &Value| if test["t"].is_null() { json!("–") } else { num("fixed2", f(&test["t"])) };
    let units = value["units"].as_f64().unwrap_or(study.judging());
    let test = if study.grouped() { "detailsCmpTestGroups" } else { "detailsCmpTestRows" };
    let mut tests = vec![m(test, &[("m", count(units)), ("k", count(study.folds())), ("df", count(units - 1.0))]), p("detailsCmpHolm")];
    if let Some(c) = other {
        let test = &study.candidates[c]["best"];
        if test.is_object() {
            tests.push(m(
                "detailsCmpTestShown",
                &[
                    ("name", study.said(c)),
                    ("best", study.said(best)),
                    ("d", num("sig4", f(&test["mean"]))),
                    ("se", num("sig4", f(&test["se"]))),
                    ("t", t(test)),
                    ("p", p_shown(f(&test["p"]))),
                    ("adjusted", p_shown(f(&test["adjusted"]))),
                ],
            ));
        }
    }
    tests.push(p("detailsCmpLearnedHere"));
    tests.push(p("detailsCmpBeats"));
    if let Some(c) = shown.or(Some(best).filter(|&c| c != 0)) {
        let test = &study.candidates[c]["guess"];
        tests.push(m(
            "detailsCmpBeatsShown",
            &[("name", study.said(c)), ("d", num("sig4", f(&test["mean"]))), ("t", t(test)), ("adjusted", p_shown(f(&test["adjusted"])))],
        ));
    }
    if let Some((c, ..)) = study.by_class() {
        tests.push(m("detailsCmpByClass", &[("name", study.said(c))]));
    }
    // Only the simulations of cases like this one are told of.
    let tried = (3.0..=10.0).contains(&study.folds());
    if study.grouped() {
        if tried && (20.0..=60.0).contains(&units) {
            tests.push(p("detailsCmpSimulatedGroups"));
        }
    } else if tried && (30.0..=300.0).contains(&units) {
        tests.push(p(if study.is_number() { "detailsCmpSimulatedNumber" } else { "detailsCmpSimulatedClasses" }));
    }
    out.push(join(tests));
    let mut rule = vec![p("detailsCmpRule")];
    if study.order().len() > 2 {
        let in_words = |v: Value| if study.by_wrong() { m("boostPercent", &[("v", v)]) } else { v };
        let one = study.suggested().unwrap_or(best);
        let own = study.measured(f(&study.candidates[one]["loss"]));
        rule.push(m("detailsCmpPickedRule", &[("v", in_words(study.picked())), ("own", in_words(own)), ("name", study.said(one))]));
    }
    out.push(join(rule));
    let share = 100.0 * (1.0 - 1.0 / study.folds());
    out.push(m("detailsCmpAssumes", &[("share", num("sig3", share))]));
    out.push(m("detailsCmpReference", &[("seed", count(f(&meta["seed"])))]));
    out
}
