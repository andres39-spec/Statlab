//! In plain words and The details for gradient boosting (P12), with the words of its tables, charts
//! and readings.

use serde_json::{Value, json};

use super::{join, list, m, num, p, p_shown};

/// The most predictors and predicted rows In plain words names one by one.
const MOST_NAMES: usize = 8;
const MOST_ROWS: usize = 5;
/// The share of the simple guess's miss removed below which the model is only a little better.
const LITTLE: f64 = 0.1;
/// The share of a pair's joint dependence that is their own past which In plain words tells of it.
const JOINT: f64 = 0.05;
/// The one-sided p-value below which the engine calls something more than luck.
const TOLD: f64 = 0.025;
/// The rows below which it says that there are few.
const FEW: f64 = 100.0;

words! {
    // The tables.
    boostModel: "The model", "El modelo";
    boostSetting: "Setting", "Ajuste";
    boostValueHead: "Value", "Valor";
    boostValue: "{v}", "{v}";
    boostCount: "{n}", "{n}";
    boostPercent: "{v}%", "{v}%";
    boostResponse: "Response", "Respuesta";
    boostRows: "Rows learned from", "Filas de las que aprende";
    boostRowsLeft: "{n} ({left} with a response left out)", "{n} ({left} con respuesta se dejaron fuera)";
    boostTrees: "Rounds of trees", "Rondas de árboles";
    boostTreesChosen: "{chosen}, chosen among 0 to {most}", "{chosen}, elegido entre 0 y {most}";
    boostTreesGiven: "{chosen}, given", "{chosen}, dado";
    boostTreesEach: "Trees, one a class in each round", "Árboles, uno por clase en cada ronda";
    boostSize: "Size of each tree", "Tamaño de cada árbol";
    boostSizeDepth: "Depth {k}", "Profundidad {k}";
    boostSizeLeaves: "At most {k} leaves", "Como máximo {k} hojas";
    boostRate: "Learning rate", "Tasa de aprendizaje";
    boostSample: "Rows drawn for each round", "Filas sorteadas en cada ronda";
    boostMinLeaf: "Fewest rows in a leaf", "Mínimo de filas en una hoja";
    boostTries: "Predictors tried at each split", "Predictores probados en cada división";
    boostTriesAll: "All", "Todos";
    boostTriesOf: "{k} of {p}, drawn at random", "{k} de {p}, al azar";
    boostPrior: "Weight of each class", "Peso de cada clase";
    boostPriorData: "As often as it comes in the rows", "Según su frecuencia en las filas";
    boostPriorEqual: "The same for every class", "El mismo para todas las clases";
    boostJudged: "Accuracy judged by", "Exactitud juzgada por";
    boostJudgedFoldsChosen: "{k}-fold cross-validation; each fold's number of trees chosen without it", "Validación cruzada en {k} partes; el número de árboles de cada parte se elige sin ella";
    boostJudgedFolds: "{k}-fold cross-validation", "Validación cruzada en {k} partes";
    boostJudgedHeldChosen: "{n} rows held out; {m} others chose the number of trees", "{n} filas reservadas; otras {m} eligieron el número de árboles";
    boostJudgedHeld: "{n} rows held out", "{n} filas reservadas";
    boostJudgedNone: "Nothing: only the rows it learned from", "Nada: solo las filas de las que aprendió";
    boostGroups: "Rows kept together", "Filas que van juntas";
    boostGroupsKept: "{n} groups of {name}", "{n} grupos de {name}";
    boostEach: "Rounds chosen for each fold", "Rondas elegidas para cada parte";
    boostSeed: "Seed", "Semilla";
    boostMeasure: "Measure", "Medida";
    boostAccuracy: "How well it predicts", "Qué tan bien predice";
    boostHeldHead: "On rows held out", "En filas reservadas";
    boostGuessHead: "Simple guess, same rows", "Respuesta simple, mismas filas";
    boostOwnHead: "On its own rows", "En sus propias filas";
    boostR2: "R² (%)", "R² (%)";
    boostRmse: "Root mean squared error (RMSE)", "Raíz del error cuadrático medio (RMSE)";
    boostMae: "Mean absolute error (MAE)", "Error absoluto medio (MAE)";
    boostWrong: "Misclassified (%)", "Mal clasificadas (%)";
    boostLogLoss: "Log loss", "Pérdida logarítmica";
    boostArea: "Area under the ROC curve", "Área bajo la curva ROC";
    boostNone: "none", "ninguno";
    boostTrue: "True class", "Clase verdadera";
    boostPut: "Predicted", "Predicha";
    boostPutIn: "Predicted {class}", "Predichas {class}";
    boostPercentRight: "% right", "% acertado";
    boostConfusionHeld: "True and predicted classes, on rows held out", "Clases verdaderas y predichas, en filas reservadas";
    boostConfusionOwn: "True and predicted classes, on its own rows", "Clases verdaderas y predichas, en sus propias filas";
    boostImportance: "Importance of the predictors", "Importancia de los predictores";
    boostPredictor: "Predictor", "Predictor";
    boostRelative: "Relative importance (%)", "Importancia relativa (%)";
    boostShuffledRmse: "RMSE with it shuffled", "RMSE al barajarlo";
    boostShuffledLoss: "Log loss with it shuffled", "Pérdida logarítmica al barajarlo";
    boostTells: "More than noise", "Más que ruido";
    boostYes: "yes", "sí";
    boostNotShown: "not shown", "no se muestra";
    boostPerhaps: "perhaps: luck does as much among so many", "quizá: entre tantos, el azar logra lo mismo";
    boostPairs: "How much pairs of predictors work together", "Cuánto actúan juntos los pares de predictores";
    boostPairHead: "Pair", "Par";
    boostPair: "{a} and {b}", "{a} y {b}";
    boostPairSize: "Size of their joint part", "Tamaño de su parte conjunta";
    boostPairSizeOdds: "Size of their joint part (log-odds)", "Tamaño de su parte conjunta (logaritmo de los momios)";
    boostPairShare: "H² (%)", "H² (%)";
    boostRow: "Row", "Fila";
    boostFit: "Prediction", "Predicción";
    boostMiss: "Miss", "Error";
    boostOwnChance: "Chance given to its class", "Probabilidad dada a su clase";
    boostMissesHeld: "Largest misses on rows held out ({shown} of {all})", "Mayores errores en filas reservadas ({shown} de {all})";
    boostMissesOwn: "Largest misses on its own rows ({shown} of {all})", "Mayores errores en sus propias filas ({shown} de {all})";
    boostPredictions: "Predictions for rows with no response", "Predicciones para filas sin respuesta";
    boostPredictionsFirst: "Predictions for rows with no response (the first {shown} of {all})", "Predicciones para filas sin respuesta (las primeras {shown} de {all})";
    boostPredicted: "Predicted {name}", "{name}, predicción";
    boostChanceOf: "Chance of {class}", "Probabilidad de {class}";
    boostBeyond: "Outside the rows learned from in", "Fuera de las filas aprendidas en";
    boostInside: "–", "–";
    boostOutside: "{names}", "{names}";
    // The charts.
    boostLossTitle: "Loss by the number of trees", "Pérdida según el número de árboles";
    boostLossX: "Rounds of trees", "Rondas de árboles";
    boostLossLearned: "Rows learned from", "Filas de las que aprende";
    boostLossHeld: "Rows held out", "Filas reservadas";
    boostLossChosen: "{k} chosen", "{k} elegidas";
    boostLossKey: "The error keeps falling on the rows learned from; on rows held out it falls, levels off and may rise again as the model starts to learn noise. The dashed line marks the number of rounds with the least error on rows held out, the one kept.", "El error sigue bajando en las filas de las que aprende; en las filas reservadas baja, se estabiliza y puede volver a subir cuando el modelo empieza a aprender ruido. La línea discontinua marca el número de rondas con el menor error en filas reservadas, el que se conserva.";
    boostLossKeyGiven: "The error keeps falling on the rows learned from; on rows held out it falls, levels off and may rise again as the model starts to learn noise. The number of rounds was given, not chosen here.", "El error sigue bajando en las filas de las que aprende; en las filas reservadas baja, se estabiliza y puede volver a subir cuando el modelo empieza a aprender ruido. El número de rondas se dio, no se eligió aquí.";
    boostImportanceTitle: "Importance of the predictors", "Importancia de los predictores";
    boostImportanceKey: "Each bar is what a predictor's splits took off the error over all the trees, the largest as 100. Dark bars also tell on rows held out: shuffling that predictor raises the error there by more than the luckiest of as many useless ones would.", "Cada barra es lo que las divisiones de un predictor quitaron al error en todos los árboles, la mayor como 100. Las barras oscuras también cuentan en filas reservadas: barajar ese predictor sube allí el error más de lo que lo haría el más afortunado de otros tantos inútiles.";
    boostImportanceKeyOwn: "Each bar is what a predictor's splits took off the error over all the trees, the largest as 100, on the rows learned from alone.", "Cada barra es lo que las divisiones de un predictor quitaron al error en todos los árboles, la mayor como 100, solo en las filas de las que aprendió.";
    boostDependence: "Average prediction by {name}", "Predicción media según {name}";
    boostDependenceLevels: "Average prediction by each level", "Predicción media según cada nivel";
    boostDependenceWord: "Average prediction by a predictor", "Predicción media según un predictor";
    boostDependenceKey: "The mean prediction over the rows with this predictor set to each value in turn and the others left as they are (partial dependence). It shows what the model learned, not what changing the predictor would cause; the steps are where these trees split, not limits of the process.", "La predicción media de las filas al poner este predictor en cada valor por turno y dejar los demás como están (dependencia parcial). Muestra lo que aprendió el modelo, no lo que causaría cambiar el predictor; los escalones son donde dividen estos árboles, no límites del proceso.";
    boostMeanFit: "Mean predicted {name}", "{name}, predicción media";
    boostMeanChance: "Mean chance of {class}", "Probabilidad media de {class}";
    boostMeanChances: "Mean chance of each class", "Probabilidad media de cada clase";
    boostModelLine: "Model", "Modelo";
    boostJoint: "{a} and {b} together", "{a} y {b} juntos";
    boostJointBy: "By {name}", "Según {name}";
    boostAt: "{name}: {value}", "{name}: {value}";
    boostJointKey: "The mean prediction with both predictors set. Lines that are not parallel mean that, in this model, what one does depends on the other.", "La predicción media con ambos predictores fijados. Las líneas que no son paralelas indican que, en este modelo, lo que hace uno depende del otro.";
    boostFitsHeld: "Response against prediction, rows held out", "Respuesta frente a predicción, filas reservadas";
    boostFitsOwn: "Response against prediction, its own rows", "Respuesta frente a predicción, sus propias filas";
    boostSameLine: "Prediction right", "Predicción exacta";
    boostFitsKey: "Each point is a row; on the dashed line the prediction is right.", "Cada punto es una fila; sobre la línea discontinua la predicción es exacta.";
    boostRocHeld: "ROC curve for {class}, rows held out", "Curva ROC de {class}, filas reservadas";
    boostRocOwn: "ROC curve for {class}, its own rows", "Curva ROC de {class}, sus propias filas";
    boostFalse: "Share of {class} flagged", "Proporción de {class} señalada";
    boostCaught: "Share of {class} caught", "Proporción de {class} detectada";
    boostGuessLine: "Pure guessing", "Puro azar";
    boostRocKey: "As the chance asked for is lowered, more of the event is caught and more of the rest is flagged with it. The nearer the curve comes to the top left corner the better; the dashed line is pure guessing.", "Al bajar la probabilidad exigida se detecta más del evento y se señala con él más del resto. Cuanto más se acerca la curva a la esquina superior izquierda, mejor; la línea discontinua es puro azar.";
    // Glossary.
    glossaryBoostTrees: "the model is a sum of small trees added one round after another, each fitted to what the sum so far still gets wrong.", "el modelo es una suma de árboles pequeños añadidos ronda tras ronda, cada uno ajustado a lo que la suma aún predice mal.";
    glossaryBoostRate: "the share of each tree's correction that is added. A smaller one needs more trees and usually predicts new rows better.", "la parte de la corrección de cada árbol que se suma. Una menor necesita más árboles y suele predecir mejor filas nuevas.";
    glossaryBoostImportance: "what the predictor's splits took off the error over all the trees, as a percentage of the most important one's.", "lo que las divisiones del predictor quitaron al error en todos los árboles, como porcentaje de las del más importante.";
    glossaryBoostR2: "the share of the response's variation the predictions explain; on rows held out it can be below 0, worse than their mean.", "la parte de la variación de la respuesta que explican las predicciones; en filas reservadas puede ser menor que 0, peor que su media.";
    glossaryBoostLogLoss: "the mean of minus the logarithm of the chance given to the class each row turned out to be, a chance too near 0 counted as one row in twice the rows judged: 0 is perfect, and a sure answer that is wrong costs the most.", "la media de menos el logaritmo de la probabilidad dada a la clase que resultó tener cada fila; una probabilidad demasiado cercana a 0 cuenta como una fila entre el doble de las filas juzgadas: 0 es perfecto, y una respuesta segura y equivocada es la que más cuesta.";
    glossaryBoostGuess: "the prediction with no predictors: the mean of the rows learned from, or the classes' shares among them.", "la predicción sin predictores: la media de las filas de las que aprende, o las proporciones de las clases entre ellas.";
    glossaryBoostShuffled: "the error on rows held out when this predictor's values are dealt to other rows, averaged over ten shuffles: the more it rises, the more the model leans on the predictor.", "el error en filas reservadas cuando los valores de este predictor se reparten entre otras filas, promediado en diez barajadas: cuanto más sube, más se apoya el modelo en el predictor.";
    glossaryBoostArea: "the chance that a row with the event is given a higher chance than one without it: 1 is perfect, 0.5 is guessing.", "la probabilidad de que una fila con el evento reciba una probabilidad mayor que una sin él: 1 es perfecto, 0.5 es adivinar.";
    glossaryBoostDependence: "the mean prediction with the predictor set to a value in every row (partial dependence): what the model learned, not what a change would cause.", "la predicción media con el predictor fijado en un valor en todas las filas (dependencia parcial): lo que aprendió el modelo, no lo que causaría un cambio.";
    glossaryBoostPair: "the share of what two predictors do together that neither does on its own (Friedman and Popescu's H²). Trees leave some of it even where effects only add up.", "la parte de lo que dos predictores hacen juntos que ninguno hace por su cuenta (la H² de Friedman y Popescu). Los árboles dejan algo de ella incluso donde los efectos solo se suman.";
    // Readings.
    boostReadNumber: "On rows held out the RMSE is {own}, against {guess} for always predicting the mean (R² {r2}%).", "En filas reservadas el RMSE es {own}, frente a {guess} de predecir siempre la media (R² {r2}%).";
    boostReadClasses: "On rows held out {own}% are misclassified, against {guess}% for always predicting the commonest class; the log loss is {loss} against {base}.", "En filas reservadas se clasifica mal el {own}%, frente al {guess}% de predecir siempre la clase más común; la pérdida logarítmica es {loss} frente a {base}.";
    boostReadClassesEqual: "With every class weighed the same, on rows held out {own}% are misclassified, against {guess}% for always predicting one class; the log loss is {loss} against {base}.", "Con todas las clases con el mismo peso, en filas reservadas se clasifica mal el {own}%, frente al {guess}% de predecir siempre una clase; la pérdida logarítmica es {loss} frente a {base}.";
    boostReadCapped: "In {rows} of the rows held out the class that happened was given a chance below {floor}. Each counts as {floor}; with the chances as they are, the log loss is {loss}.", "En {rows} de las filas reservadas la clase que ocurrió recibió una probabilidad menor que {floor}. Cada una cuenta como {floor}; con las probabilidades tal cual, la pérdida logarítmica es {loss}.";
    boostReadTooSure: "Only that bound makes the chances look better than the simple guess's, so the data do not show that the model beats it.", "Solo ese límite hace que las probabilidades parezcan mejores que las de la respuesta simple, así que los datos no muestran que el modelo la supere.";
    boostReadBeatsP: "The fall in loss is more than luck gives (one-sided p = {p}): the model beats the simple guess.", "La pérdida baja más de lo que da el azar (p unilateral = {p}): el modelo supera a la respuesta simple.";
    boostReadNotP: "The fall in loss is no more than luck gives (one-sided p = {p}), so the data do not show that the model beats the simple guess.", "La pérdida no baja más de lo que da el azar (p unilateral = {p}), así que los datos no muestran que el modelo supere a la respuesta simple.";
    boostReadUnjudged: "No rows were held out, so these figures flatter the model: cross-validate to see how it predicts new rows.", "No se reservaron filas, así que estas cifras favorecen al modelo: usa validación cruzada para ver cómo predice filas nuevas.";
    boostReadChosen: "{chosen} rounds of trees were kept, those with the least loss on rows held out.", "Se conservaron {chosen} rondas de árboles, las de menor pérdida en filas reservadas.";
    boostReadZero: "No number of trees did better than none on rows held out, so the model kept is the simple guess.", "Ningún número de árboles lo hizo mejor que ninguno en filas reservadas, así que el modelo conservado es la respuesta simple.";
    boostReadMost: "The least loss came at the most rounds tried, {most}: allow more, or raise the learning rate.", "La menor pérdida llegó con el máximo de rondas probado, {most}: permite más o sube la tasa de aprendizaje.";
    boostReadTop: "Predictors whose shuffling raises the loss on rows held out by more than noise: {names}.", "Predictores que al barajarse suben la pérdida en filas reservadas más que el ruido: {names}.";
    boostReadNoTop: "No predictor, when shuffled, raises the loss on rows held out by more than noise.", "Ningún predictor, al barajarse, sube la pérdida en filas reservadas más que el ruido.";
    boostReadPerhaps: "Perhaps too, though the luckiest of as many useless predictors does as much: {names}.", "Quizá también, aunque el más afortunado de otros tantos predictores inútiles logra lo mismo: {names}.";
    boostReadTogether: "{a} and {b} work together: trees that can only add effects up do worse on rows held out (one-sided p = {p}).", "{a} y {b} actúan juntos: los árboles que solo pueden sumar efectos aciertan menos en filas reservadas (p unilateral = {p}).";
    boostReadApart: "It is not shown that {a} and {b} work together: trees that can only add effects up do about as well on rows held out (one-sided p = {p}).", "No se muestra que {a} y {b} actúen juntos: los árboles que solo pueden sumar efectos aciertan más o menos lo mismo en filas reservadas (p unilateral = {p}).";
    boostReadOwn: "On the rows it learned from the RMSE is {v}: lower because it has seen them.", "En las filas de las que aprendió el RMSE es {v}: menor porque ya las vio.";
    boostReadOwnClasses: "On the rows it learned from the log loss is {v}: lower because it has seen them.", "En las filas de las que aprendió la pérdida logarítmica es {v}: menor porque ya las vio.";
    boostReadBeyond: "Predictions for rows outside the ones learned from hold the trees' last step, so they are not a trend carried on.", "Las predicciones para filas fuera de las aprendidas mantienen el último escalón de los árboles, así que no prolongan una tendencia.";
    boostReadRepeats: "{n} rows repeat the predictors of another exactly. If they are parts of one batch, name the batch under “Rows that belong together”.", "{n} filas repiten exactamente los predictores de otra. Si son piezas de un mismo lote, indica el lote en «Filas que van juntas».";

    // In plain words.
    plainBoostIntro: "Gradient boosting builds a forecast out of many small charts of yes-or-no questions, one after another, each correcting a little of what the ones before it still get wrong, as a cook tastes a soup and adds a pinch at a time.", "Este método construye un pronóstico con muchos diagramas pequeños de preguntas de sí o no, uno tras otro, cada uno corrigiendo un poco de lo que los anteriores aún fallan, como quien prueba una sopa y añade una pizca cada vez.";
    plainBoostData: "Here it learned to predict {response} from {names}, using {n} rows.", "Aquí aprendió a predecir {response} a partir de {names}, con {n} filas.";
    plainBoostDataMany: "Here it learned to predict {response} from {p} columns, using {n} rows.", "Aquí aprendió a predecir {response} a partir de {p} columnas, con {n} filas.";
    plainBoostMaybe: "First, the verdict: tried on rows it had not learned from, the model did better than {simple}, but by so little, or on so few rows, that it could be luck. So don't count on its forecasts yet, nor on what it says matters.", "Primero, el veredicto: probado en filas de las que no había aprendido, el modelo lo hizo mejor que {simple}, pero por tan poco, o en tan pocas filas, que podría ser suerte. Así que no cuentes aún con sus pronósticos ni con lo que dice que importa.";
    plainBoostNotBetter: "First, the verdict: tried on rows it had not learned from, the model does no better, as far as these data can tell, than {simple}. So don't use its forecasts, and don't trust what it says matters.", "Primero, el veredicto: probado en filas de las que no había aprendido, el modelo no lo hace mejor, hasta donde estos datos permiten saber, que {simple}. Así que no uses sus pronósticos ni te fíes de lo que dice que importa.";
    plainBoostTooSure: "First, the verdict: don't rely on the chances this model gives. Tried on rows it had not learned from, in {rows} of them it called what really happened all but impossible. StatLab limits how much one such miss can count, and only with that limit do its chances look better than {simple}.", "Primero, el veredicto: no te fíes de las probabilidades que da este modelo. Probado en filas de las que no había aprendido, en {rows} de ellas dio por casi imposible lo que de verdad pasó. StatLab limita cuánto puede contar un fallo así, y solo con ese límite sus probabilidades parecen mejores que {simple}.";
    plainBoostSureWrong: "Take care with its chances: in {rows} of those rows it called what really happened all but impossible, so read its “never” as “hardly ever”.", "Ten cuidado con sus probabilidades: en {rows} de esas filas dio por casi imposible lo que de verdad pasó, así que lee su «nunca» como «casi nunca».";
    plainBoostSimpleMean: "always answering the average", "responder siempre el promedio";
    plainBoostSimpleClass: "always giving each class the same chance it has in the data", "dar siempre a cada clase la misma probabilidad que tiene en los datos";
    plainBoostSimpleEqual: "giving every class the same chance", "dar a todas las clases la misma probabilidad";
    plainBoostZero: "It ended up keeping no questions at all: every one it added made the forecasts of new rows worse.", "Acabó sin conservar ninguna pregunta: cada una que añadía empeoraba los pronósticos de filas nuevas.";
    plainBoostMiss: "Tried on rows it had not learned from, its forecasts are off by about {own} on a typical row. Always answering the average would be off by about {guess}.", "Probado en filas de las que no había aprendido, sus pronósticos fallan por alrededor de {own} en una fila típica. Responder siempre el promedio fallaría por alrededor de {guess}.";
    plainBoostHelps: "So the model does help: it takes away about {v} of every 100 parts of that miss.", "Así que el modelo sí ayuda: quita alrededor de {v} de cada 100 partes de ese error.";
    plainBoostLittle: "So the model helps only a little: it takes away about {v} of every 100 parts of that miss.", "Así que el modelo ayuda solo un poco: quita alrededor de {v} de cada 100 partes de ese error.";
    plainBoostWrong: "Tried on rows it had not learned from, it names the wrong class for {own} of every 100. Always naming the same class, {class}, would be wrong for {guess} of every 100.", "Probado en filas de las que no había aprendido, nombra la clase equivocada en {own} de cada 100. Nombrar siempre la misma clase, {class}, fallaría en {guess} de cada 100.";
    plainBoostWrongEqual: "Tried on rows it had not learned from, and counting each class as if all came equally often, it names the wrong class for {own} of every 100. Always naming the same class would be wrong for {guess} of every 100.", "Probado en filas de las que no había aprendido, y contando cada clase como si todas fueran igual de frecuentes, nombra la clase equivocada en {own} de cada 100. Nombrar siempre la misma clase fallaría en {guess} de cada 100.";
    plainBoostClassesHelp: "So the model does help.", "Así que el modelo sí ayuda.";
    plainBoostClassesChances: "So its labels are no better than that, yet the chances it gives do tell risky rows from safe ones better than one chance for all: go by the chances, not the labels.", "Así que sus etiquetas no son mejores que eso, pero las probabilidades que da sí distinguen las filas con más riesgo de las seguras mejor que una misma probabilidad para todas: guíate por las probabilidades, no por las etiquetas.";
    plainBoostUnjudged: "No rows were set aside to test it, so there is no fair figure of how it would do on new ones: the figures here come from the very rows it learned from, and they flatter it. Run it again with cross-validation, which sets each part of the rows aside in turn.", "No se apartaron filas para probarlo, así que no hay una cifra justa de cómo le iría con filas nuevas: las cifras de aquí salen de las mismas filas de las que aprendió, y lo favorecen. Repítelo con validación cruzada, que aparta cada parte de las filas por turno.";
    plainBoostKept: "It kept {chosen} rounds of corrections: after that many, more of them stopped helping on rows it had not seen.", "Conservó {chosen} rondas de correcciones: a partir de ahí, añadir más dejó de ayudar en filas que no había visto.";
    plainBoostKeptMost: "It was still improving at the most rounds allowed, {most}, so allow more and run it again.", "Seguía mejorando al llegar al máximo de rondas permitido, {most}, así que permite más y repítelo.";
    plainBoostTop: "The forecast leans most on {name}: if its values are shuffled among the rows, the forecasts get worse the most.", "El pronóstico se apoya sobre todo en {name}: si sus valores se barajan entre las filas, es cuando más empeoran los pronósticos.";
    plainBoostAlso: "It also uses {names}.", "También usa {names}.";
    plainBoostPerhaps: "Shuffling {names} hurt a little too, but no more than the luckiest of as many useless columns might, so take that as a hint, not a finding.", "Barajar {names} también dañó un poco, pero no más de lo que podría la más afortunada de otras tantas columnas inútiles, así que tómalo como un indicio, no como un hallazgo.";
    plainBoostTopOwn: "On its own rows, the forecast leans most on {name}.", "En sus propias filas, el pronóstico se apoya sobre todo en {name}.";
    plainBoostNoTop: "No single column stands out: shuffling the values of any one of them hardly makes the forecasts worse, perhaps because several of them say the same thing.", "Ninguna columna destaca por sí sola: barajar los valores de cualquiera de ellas apenas empeora los pronósticos, quizá porque varias dicen lo mismo.";
    plainBoostNoise: "The others ({names}) make no difference these data can tell.", "Las demás ({names}) no hacen una diferencia que estos datos permitan ver.";
    plainBoostNoiseOne: "{names} makes no difference these data can tell.", "{names} no hace una diferencia que estos datos permitan ver.";
    plainBoostShape: "On average the forecast is lowest, about {low}, with {name} at {at_low}, and highest, about {high}, with {name} at {at_high}.", "En promedio el pronóstico es más bajo, alrededor de {low}, con {name} en {at_low}, y más alto, alrededor de {high}, con {name} en {at_high}.";
    plainBoostShapeChance: "On average the chance of {class} is lowest, about {low}%, with {name} at {at_low}, and highest, about {high}%, with {name} at {at_high}.", "En promedio la probabilidad de {class} es más baja, alrededor del {low}%, con {name} en {at_low}, y más alta, alrededor del {high}%, con {name} en {at_high}.";
    plainBoostTurns: "The jumps in its chart are where these rows happened to divide best, not exact limits of the process.", "Los saltos de su gráfica son donde estas filas se dividían mejor, no límites exactos del proceso.";
    plainBoostJoint: "What {a} does depends partly on {b}: a model that just adds up the effect of each did worse on rows it had not seen. So set the two together, not one at a time.", "Lo que hace {a} depende en parte de {b}: un modelo que solo suma el efecto de cada uno acertó menos en filas que no había visto. Así que ajusta los dos juntos, no uno por uno.";
    plainBoostApart: "In its forecasts, what {a} does depends a little on {b}. That may be only the way it is built: a model that just adds up the effect of each did about as well on rows it had not seen, so these data do not show that the two work together.", "En sus pronósticos, lo que hace {a} depende un poco de {b}. Puede ser solo por la forma en que está hecho: un modelo que solo suma el efecto de cada uno acertó más o menos lo mismo en filas que no había visto, así que estos datos no muestran que los dos actúen juntos.";
    plainBoostJointMay: "In its forecasts, what {a} does depends partly on {b}. That may be only the way it is built, and it was not put to the test here, so take it as a question to ask in a trial.", "En sus pronósticos, lo que hace {a} depende en parte de {b}. Puede ser solo por la forma en que está hecho, y aquí no se puso a prueba, así que tómalo como una pregunta para un ensayo.";
    plainBoostCause: "All this says what the forecast leans on, not what causes {response}: a column can stand in for another that rises and falls with it.", "Todo esto dice en qué se apoya el pronóstico, no qué causa {response}: una columna puede hacer las veces de otra que sube y baja con ella.";
    plainBoostWorst: "The row it misses most is row {row}: it was {y} and the forecast {fit}. Check that row for a typing slip or something out of the ordinary.", "La fila en la que más falla es la {row}: fue {y} y el pronóstico, {fit}. Revisa si esa fila tiene un error de captura o algo fuera de lo común.";
    plainBoostWorstClass: "The row it misses most surely is row {row}: it was {y}, and the model gave that a chance of only {fit}%. Check that row for a typing slip or something out of the ordinary.", "La fila en la que falla con más seguridad es la {row}: fue {y}, y el modelo le daba una probabilidad de solo {fit}%. Revisa si esa fila tiene un error de captura o algo fuera de lo común.";
    plainBoostNew: "For row {row}, which has no {response} yet, it expects about {fit}.", "Para la fila {row}, que aún no tiene {response}, espera alrededor de {fit}.";
    plainBoostNewClass: "For row {row}, which has no {response} yet, it expects {class}, with a chance of about {fit}%.", "Para la fila {row}, que aún no tiene {response}, espera {class}, con una probabilidad de alrededor del {fit}%.";
    plainBoostNewBeyond: "That row goes past what the model has seen in {names}, so take its forecast as a guess: the model simply repeats what it learned at the edge.", "Esa fila va más allá de lo que el modelo ha visto en {names}, así que toma su pronóstico como una conjetura: el modelo simplemente repite lo que aprendió en el borde.";
    plainBoostNewMore: "The table gives the other {count} rows with no {response}.", "La tabla da las otras {count} filas sin {response}.";
    plainBoostFew: "{n} rows are few for a method like this, whose answer can change a good deal from one set of rows to another; a few hundred would make it steadier.", "{n} filas son pocas para un método como este, cuya respuesta puede cambiar bastante de un conjunto de filas a otro; unos cientos lo harían más firme.";
    plainBoostRepeats: "{n} rows are the same as another in everything the model learns from. Are they pieces of one batch? If they are, tell StatLab which batch each came from, under “Rows that belong together”. Otherwise the rows it is tried on are near copies of those it learned from, and it looks better than it is.", "{n} filas son iguales a otra en todo aquello de lo que aprende el modelo. ¿Son piezas de un mismo lote? Si lo son, dile a StatLab de qué lote viene cada una, en «Filas que van juntas». Si no, las filas en que se prueba son casi copias de las que aprendió, y parece mejor de lo que es.";
    plainBoostLeftOut: "{count} rows with a response were left out, for having no value in any of the columns it learns from or no group.", "{count} filas con respuesta se dejaron fuera, por no tener ningún valor en las columnas de las que aprende o por no tener grupo.";
    plainBoostLeftOutOne: "One row with a response was left out, for having no value in any of the columns it learns from or no group.", "Una fila con respuesta se dejó fuera, por no tener ningún valor en las columnas de las que aprende o por no tener grupo.";
    plainBoostNext: "Next: before changing the process on its word, try the settings it favors on purpose in a small trial, against the current ones, and see whether {response} follows.", "Siguiente paso: antes de cambiar el proceso por lo que dice, prueba a propósito los ajustes que favorece en un ensayo pequeño, frente a los actuales, y mira si {response} responde.";
    plainBoostNextMore: "Next: gather more rows and run it again. If the model still does better on rows it has not seen, its forecasts are worth using.", "Siguiente paso: reúne más filas y repítelo. Si el modelo sigue haciéndolo mejor en filas que no ha visto, vale la pena usar sus pronósticos.";
    plainBoostNextOther: "Next: look for other measurements that might tell {response} apart, or gather more rows, and try again.", "Siguiente paso: busca otras mediciones que puedan distinguir {response}, o reúne más filas, y vuelve a intentarlo.";
    plainBoostNextSure: "Next: make it less sure of itself, with a lower learning rate or more rows in the smallest leaf, or gather more rows, and run it again.", "Siguiente paso: haz que esté menos seguro, con una tasa de aprendizaje menor o más filas en la hoja más pequeña, o reúne más filas, y repítelo.";

    // The details.
    detailsBoostNumber: "Gradient boosting for a number (Friedman, 2001, LS_Boost with trees): the model starts from the mean ȳ of its {n} rows and each round m adds ν times a regression tree fitted by least squares to the residuals y − F of the rounds before, F_m(x) = F_{m−1}(x) + ν·h_m(x), ν = {rate}; a leaf adds ν times the mean residual of its rows.", "Potenciación del gradiente para un número (Friedman, 2001, LS_Boost con árboles): el modelo parte de la media ȳ de sus {n} filas y cada ronda m suma ν veces un árbol de regresión ajustado por mínimos cuadrados a los residuos y − F de las rondas anteriores, F_m(x) = F_{m−1}(x) + ν·h_m(x), ν = {rate}; una hoja suma ν veces el residuo medio de sus filas.";
    detailsBoostTwo: "Gradient boosting of the log loss for two classes (Friedman, 2001, L₂_TreeBoost): F is the log-odds of {event}, started from ln(n₁/n₀) over {n} rows. Each round fits a regression tree by least squares to the gradient y − p, p = 1/(1 + e^(−F)), and each leaf adds ν = {rate} times one Newton step, Σ(y − p)/Σp(1 − p) over its rows.", "Potenciación del gradiente de la pérdida logarítmica para dos clases (Friedman, 2001, L₂_TreeBoost): F es el logaritmo de los momios de {event}, a partir de ln(n₁/n₀) en {n} filas. Cada ronda ajusta un árbol de regresión por mínimos cuadrados al gradiente y − p, p = 1/(1 + e^(−F)), y cada hoja suma ν = {rate} veces un paso de Newton, Σ(y − p)/Σp(1 − p) en sus filas.";
    detailsBoostMany: "Gradient boosting of the multinomial log loss for {k} classes (Friedman, 2001, L_K_TreeBoost): a score F_k for each class, started from ln(n_k/n) over {n} rows, with p_k = e^(F_k)/Σe^(F_j). Each round fits a regression tree for every class to the gradient y_k − p_k, all from the scores the round began with, and each leaf adds ν = {rate} times (K − 1)/K·Σ(y_k − p_k)/Σp_k(1 − p_k) over its rows.", "Potenciación del gradiente de la pérdida logarítmica multinomial para {k} clases (Friedman, 2001, L_K_TreeBoost): una puntuación F_k por clase, a partir de ln(n_k/n) en {n} filas, con p_k = e^(F_k)/Σe^(F_j). Cada ronda ajusta un árbol de regresión por clase al gradiente y_k − p_k, todos desde las puntuaciones con que empezó la ronda, y cada hoja suma ν = {rate} veces (K − 1)/K·Σ(y_k − p_k)/Σp_k(1 − p_k) en sus filas.";
    detailsBoostBound: "In a leaf of one class the log loss has no minimum and Newton's step grows without limit as the chance given falls, so the step is kept within ±4 before ν (the bound Friedman, Hastie and Tibshirani, 2000, set on the working responses, 2 to 4). Other programs that take the raw step differ only where it bites.", "En una hoja de una sola clase la pérdida logarítmica no tiene mínimo y el paso de Newton crece sin límite al bajar la probabilidad dada, así que el paso se mantiene dentro de ±4 antes de ν (la cota que Friedman, Hastie y Tibshirani, 2000, ponen a las respuestas de trabajo, de 2 a 4). Los programas que toman el paso sin cota difieren solo donde esta actúa.";
    detailsBoostEqual: "Each class weighs the same, n/(K·n_k) a row, in the start, the splits, the steps, the losses and the misclassification rate.", "Cada clase pesa lo mismo, n/(K·n_k) por fila, en el inicio, las divisiones, los pasos, las pérdidas y la tasa de mala clasificación.";
    detailsBoostSampled: "Each round learns from a random {v}% of the rows, drawn without replacement (Friedman, 2002, stochastic gradient boosting): it makes the trees less alike and usually predicts new rows better, most of all in small samples.", "Cada ronda aprende de un {v}% de las filas al azar, sorteadas sin reemplazo (Friedman, 2002, potenciación estocástica): hace los árboles menos parecidos y suele predecir mejor filas nuevas, sobre todo en muestras pequeñas.";
    detailsBoostSplits: "A split takes the largest fall in the squared error, S_L²/W_L + S_R²/W_R − S²/W; the levels of a category are cut in the order of their means, which finds the best of all their groupings; rows with a missing value go to the side that fits them best, and a value unseen in the node to its larger side. Splits within 1e−10 of the best are ties, which the predictors' order settles.", "Una división toma la mayor caída del error cuadrático, S_L²/W_L + S_R²/W_R − S²/W; los niveles de una categoría se cortan en el orden de sus medias, lo que halla la mejor de todas sus agrupaciones; las filas con un valor faltante van al lado que mejor les ajusta, y un valor no visto en el nodo a su lado mayor. Las divisiones a menos de 1e−10 de la mejor son empates, que resuelve el orden de los predictores.";
    detailsBoostNested: "The number of rounds kept has the least {k}-fold cross-validated loss, {least} at {chosen} rounds. That least is chosen for being low, so it flatters; the accuracy is nested instead: each fold's rounds are chosen by the losses on the other folds of models that saw neither them nor it, and its rows judged by the model without them at that number.", "El número de rondas conservado tiene la menor pérdida con validación cruzada en {k} partes, {least} con {chosen} rondas. Ese mínimo se elige por ser bajo, así que favorece al modelo; la exactitud es anidada: las rondas de cada parte se eligen por las pérdidas en las demás partes de modelos que no vieron ni unas ni otra, y sus filas se juzgan con el modelo sin ellas y ese número.";
    detailsBoostFolds: "The accuracy is {k}-fold cross-validated: each row is predicted by the model learned from the other folds, at the number of rounds given.", "La exactitud es de validación cruzada en {k} partes: cada fila se predice con el modelo aprendido de las demás partes, con el número de rondas dado.";
    detailsBoostHeldChosen: "The number of rounds has the least loss, {least}, on {m} rows held out for it, and the accuracy comes from {n} other rows that had no say in it. The model kept then learns from every row at that number.", "El número de rondas tiene la menor pérdida, {least}, en {m} filas reservadas para ello, y la exactitud sale de otras {n} filas que no intervinieron. El modelo conservado aprende luego de todas las filas con ese número.";
    detailsBoostHeld: "The accuracy comes from {n} rows held out. The model kept then learns from every row.", "La exactitud sale de {n} filas reservadas. El modelo conservado aprende luego de todas las filas.";
    detailsBoostBeatsRows: "The model is said to beat the simple guess when a one-sided paired t test of the falls in loss of the {m} rows held out, on {df} degrees of freedom, gives p below 0.025: here t = {ratio} and p = {p}.", "Se dice que el modelo supera a la respuesta simple cuando una prueba t pareada unilateral de lo que baja la pérdida en las {m} filas reservadas, con {df} grados de libertad, da p menor que 0.025: aquí t = {ratio} y p = {p}.";
    detailsBoostBeatsGroups: "The model is said to beat the simple guess when a one-sided paired t test of the falls in loss of the {m} rows held out gives p below 0.025: here t = {ratio} and p = {p}. The rows of one group of {name} share their luck, so their departures from the mean are added up within the group before they are squared, and the test has one degree of freedom less than the groups held out.", "Se dice que el modelo supera a la respuesta simple cuando una prueba t pareada unilateral de lo que baja la pérdida en las {m} filas reservadas da p menor que 0.025: aquí t = {ratio} y p = {p}. Las filas de un mismo grupo de {name} comparten su suerte, así que sus desviaciones de la media se suman dentro del grupo antes de elevarlas al cuadrado, y la prueba tiene un grado de libertad menos que los grupos reservados.";
    detailsBoostCap: "In judging, a chance below 1/(2·{m}) = {floor} counts as {floor}, so no miss costs more than {most}.", "Al juzgar, una probabilidad menor que 1/(2·{m}) = {floor} cuenta como {floor}, así que ningún fallo cuesta más de {most}.";
    detailsBoostCapped: "That bound acts on {rows} rows; with the chances as they are the log loss is {loss}, and the model beats the simple guess only if that is lower too.", "Ese límite actúa en {rows} filas; con las probabilidades tal cual la pérdida logarítmica es {loss}, y el modelo supera a la respuesta simple solo si también esa es menor.";
    detailsBoostImportanceHolm: "Relative importance adds the falls in squared error of each predictor's splits over the trees (Friedman, 2001, section 8.1); it favors predictors with many values. The shuffled loss is permutation importance on the held-out rows, the mean of 10 shuffles, called more than noise when the one-sided p-value of the mean rise, by the same t test, stays below 0.025 once adjusted over all the predictors by Holm's method; one below 0.025 only on its own is marked perhaps. Predictors that carry the same information share it, so each may look unimportant.", "La importancia relativa suma las caídas del error cuadrático de las divisiones de cada predictor en los árboles (Friedman, 2001, sección 8.1); favorece a los predictores con muchos valores. La pérdida al barajar es la importancia por permutación en las filas reservadas, la media de 10 barajadas, y se dice mayor que el ruido cuando el valor p unilateral de la subida media, con la misma prueba t, sigue por debajo de 0.025 una vez ajustado entre todos los predictores por el método de Holm; uno que solo por su cuenta queda por debajo de 0.025 se marca quizá. Los predictores con la misma información se la reparten, así que cada uno puede parecer poco importante.";
    detailsBoostImportanceOwn: "Relative importance adds the falls in squared error of each predictor's splits over the trees (Friedman, 2001, section 8.1), on the rows learned from; it favors predictors with many values.", "La importancia relativa suma las caídas del error cuadrático de las divisiones de cada predictor en los árboles (Friedman, 2001, sección 8.1), en las filas de las que aprende; favorece a los predictores con muchos valores.";
    detailsBoostDependence: "Partial dependence averages the predictions over the rows (at most 1,000, evenly spaced) with the predictor set to each value (Friedman, 2001, section 8.2); when predictors move together it averages over combinations that never occur.", "La dependencia parcial promedia las predicciones de las filas (como máximo 1000, espaciadas por igual) con el predictor fijado en cada valor (Friedman, 2001, sección 8.2); cuando los predictores se mueven juntos promedia combinaciones que nunca ocurren.";
    detailsBoostShape: "Along {name} the mean prediction runs from {low}, at {at_low}, to {high}, at {at_high}.", "A lo largo de {name} la predicción media va de {low}, en {at_low}, a {high}, en {at_high}.";
    detailsBoostShapeChance: "Along {name} the mean chance of {class} runs from {low}%, at {at_low}, to {high}%, at {at_high}.", "A lo largo de {name} la probabilidad media de {class} va de {low}%, en {at_low}, a {high}%, en {at_high}.";
    detailsBoostPair: "H² is the share of the variance of a pair's joint partial dependence that is not the sum of their own (Friedman and Popescu, 2008), over at most 200 rows, on the scale of F, for the four most important predictors. Trees leave some of it even where effects only add up.", "H² es la parte de la varianza de la dependencia parcial conjunta de un par que no es la suma de las propias (Friedman y Popescu, 2008), en como máximo 200 filas, en la escala de F, para los cuatro predictores más importantes. Los árboles dejan algo de ella incluso donde los efectos solo se suman.";
    detailsBoostStumps: "So the validation was made again, on the same rows, with trees of one split and up to {most} rounds, which can only add effects up (Hastie, Tibshirani and Friedman, section 10.11): {trees} rounds, loss {loss}, t = {ratio}, one-sided p = {p}. Below 0.025 the pair is said to work together.", "Así que la validación se hizo de nuevo, con las mismas filas, con árboles de una división y hasta {most} rondas, que solo pueden sumar efectos (Hastie, Tibshirani y Friedman, sección 10.11): {trees} rondas, pérdida {loss}, t = {ratio}, p unilateral = {p}. Por debajo de 0.025 se dice que el par actúa junto.";
    detailsBoostUnsettled: "But those trees were still improving at their last round, so they may only have been cut short, and nothing is said of the pair.", "Pero esos árboles aún mejoraban en su última ronda, así que quizá solo les faltaron rondas, y no se dice nada del par.";
    detailsBoostStumpsSimulated: "In StatLab's simulations of effects that only add up, of 100 to 1,000 rows, H² passed 5% in as many as 77% of the data sets, and this test said that the pair works together in at most 1%.", "En las simulaciones de StatLab de efectos que solo se suman, de 100 a 1,000 filas, H² pasó del 5% hasta en el 77% de los conjuntos de datos, y esta prueba dijo que el par actúa junto en a lo más el 1%.";
    detailsBoostUntested: "Whether the pair works together is asked only of a model that beats the simple guess, with its number of trees chosen here, and when the second fit it takes is not too long.", "Si el par actúa junto solo se pregunta a un modelo que supera a la respuesta simple, con su número de árboles elegido aquí, y cuando el segundo ajuste que pide no es demasiado largo.";
    detailsBoostAssumes: "No shape or distribution is assumed, but the rows must be independent: rows of one batch, part or day should be kept together by a group column, or the held-out rows are not new to the model. Trees do not extrapolate.", "No se supone forma ni distribución, pero las filas deben ser independientes: las filas de un mismo lote, pieza o día deben ir juntas mediante una columna de grupos, o las filas reservadas no serán nuevas para el modelo. Los árboles no extrapolan.";
    detailsBoostReference: "Friedman, Annals of Statistics 29, 2001, and Computational Statistics & Data Analysis 38, 2002; Hastie, Tibshirani and Friedman, The Elements of Statistical Learning, 2nd ed., chapter 10. Every draw comes from NumPy's generator with seed {seed}.", "Friedman, Annals of Statistics 29, 2001, y Computational Statistics & Data Analysis 38, 2002; Hastie, Tibshirani y Friedman, The Elements of Statistical Learning, 2.ª ed., capítulo 10. Cada sorteo sale del generador de NumPy con semilla {seed}.";
}

/// A number, or `other` for anything else.
pub fn value_of(value: &Value, other: f64) -> f64 {
    value.as_f64().unwrap_or(other)
}

fn f(value: &Value) -> f64 {
    value_of(value, f64::NAN)
}

fn count(n: f64) -> Value {
    num("count", n)
}

struct Study<'a> {
    meta: &'a Value,
    value: &'a Value,
    classes: &'a [Value],
    predictors: &'a [Value],
    n: f64,
    response: Value,
}

impl<'a> Study<'a> {
    fn new(meta: &'a Value, value: &'a Value) -> Self {
        let of = |key: &str| meta[key].as_array().map_or(&[][..], Vec::as_slice);
        Study { meta, value, classes: of("classes"), predictors: of("predictors"), n: f(&value["n"]), response: meta["response"].clone() }
    }

    fn is_number(&self) -> bool {
        self.classes.is_empty()
    }

    fn judged(&self) -> bool {
        self.value["held"].is_object()
    }

    fn beats(&self) -> bool {
        self.value["held"]["beats"] == json!(true)
    }

    /// Where the bound on the log loss acts: the rows, and the loss without it.
    fn capped(&self) -> Option<(f64, f64)> {
        let capped = &self.value["held"]["capped"];
        capped.is_object().then(|| (f(&capped["rows"]), f(&capped["loss"])))
    }

    /// Whether the model would have beaten the simple guess but for that bound.
    fn too_sure(&self) -> bool {
        self.capped().is_some() && !self.beats() && f(&self.value["held"]["p"]) < TOLD
    }

    /// The rows that judge, and the least chance counted there.
    fn judging(&self) -> f64 {
        f(&self.value["validation"]["judging"])
    }

    fn floor(&self) -> Value {
        num("sig3", 0.5 / self.judging())
    }

    fn chosen(&self) -> f64 {
        f(&self.value["trees"]["chosen"])
    }

    fn choose(&self) -> bool {
        self.meta["choose"] == json!(true)
    }

    fn equal(&self) -> bool {
        self.meta["prior"] == json!("equal")
    }

    fn name(&self, j: usize) -> Value {
        self.predictors.get(j).map_or(json!(""), |p| p["name"].clone())
    }

    fn names(&self, of: &[usize]) -> Value {
        list(of.iter().map(|&j| self.name(j)).collect())
    }

    /// The predictors from the one the model leans on most: by the rise in loss when shuffled when
    /// there are rows held out, else by relative importance.
    fn ranked(&self) -> Vec<usize> {
        let weight = |j: usize| {
            let one = &self.value["importance"][j];
            if self.judged() { f(&one["shuffled"]["loss"]) } else { f(&one["relative"]) }
        };
        let mut order: Vec<usize> = (0..self.predictors.len()).collect();
        order.sort_by(|&a, &b| weight(b).total_cmp(&weight(a)));
        order
    }

    fn tells(&self, j: usize) -> bool {
        self.value["importance"][j]["shuffled"]["tells"] == json!(true)
    }

    /// Whether shuffling it tells on its own, though not once every predictor is weighed.
    fn perhaps(&self, j: usize) -> bool {
        !self.tells(j) && self.value["importance"][j]["shuffled"]["alone"] == json!(true)
    }

    /// A value of a predictor as it is read.
    fn place(&self, j: usize, at: &Value) -> Value {
        match self.predictors[j]["levels"].as_array() {
            Some(levels) => levels.get(f(at) as usize).cloned().unwrap_or(json!("")),
            None => num("sig4", f(at)),
        }
    }

    /// The commonest class of the rows, whose share the simple guess names.
    fn commonest(&self) -> usize {
        let count = |k: usize| f(&self.value["counts"][k]);
        (0..self.classes.len()).fold(0, |best, k| if count(k) > count(best) { k } else { best })
    }

    /// The rows' answers and their predictions: of rows held out, or the model's own.
    fn fits(&self) -> impl Iterator<Item = (usize, &'a Value, &'a Value)> {
        let (rows, fits) = if self.judged() {
            (&self.value["held"]["rows"], &self.value["held"]["fits"])
        } else {
            (&self.value["rows"], &self.value["fits"])
        };
        let rows = rows.as_array().map_or(&[][..], Vec::as_slice);
        let fits = fits.as_array().map_or(&[][..], Vec::as_slice);
        let answers = &self.meta["answers"];
        rows.iter().zip(fits).map(move |(row, fit)| {
            let row = f(row) as usize;
            (row, &answers[row], fit)
        })
    }
}

/// The class with the best chance, and that chance.
fn likeliest(chances: &Value) -> (usize, f64) {
    let chances: Vec<f64> = chances.as_array().map_or(Vec::new(), |list| list.iter().map(f).collect());
    let most = chances.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (chances.iter().position(|c| *c >= most - 1e-12).unwrap_or(0), most)
}

/// A share in percent, never rounded to 0 or 100 unless it is.
fn percent(share: f64) -> Value {
    let v = 100.0 * share;
    num(if (v > 0.0 && v < 1.0) || (v > 99.0 && v < 100.0) { "sig3" } else { "fixed0" }, v)
}

/// The readings of a gradient boosting.
pub fn boosting_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let study = Study::new(meta, value);
    let mut out = Vec::new();
    let held = &value["held"];
    if study.judged() {
        let (own, guess) = (&held["model"], &held["guess"]);
        out.push(if study.is_number() {
            m(
                "boostReadNumber",
                &[
                    ("own", num("sig5", f(&own["rmse"]))),
                    ("guess", num("sig5", f(&guess["rmse"]))),
                    ("r2", num("fixed2", 100.0 * f(&own["r2"]))),
                ],
            )
        } else {
            m(
                if study.equal() { "boostReadClassesEqual" } else { "boostReadClasses" },
                &[
                    ("own", num("fixed2", 100.0 * f(&own["wrong"]))),
                    ("guess", num("fixed2", 100.0 * f(&guess["wrong"]))),
                    ("loss", num("fixed4", f(&own["logLoss"]))),
                    ("base", num("fixed4", f(&guess["logLoss"]))),
                ],
            )
        });
        if let Some((rows, loss)) = study.capped() {
            out.push(m("boostReadCapped", &[("rows", count(rows)), ("floor", study.floor()), ("loss", num("fixed4", loss))]));
        }
        out.push(if study.too_sure() {
            p("boostReadTooSure")
        } else {
            m(if study.beats() { "boostReadBeatsP" } else { "boostReadNotP" }, &[("p", p_shown(f(&held["p"])))])
        });
        if study.choose() {
            let most = f(&value["trees"]["most"]);
            out.push(match study.chosen() {
                0.0 => p("boostReadZero"),
                chosen if chosen >= most => m("boostReadMost", &[("most", count(most))]),
                chosen => m("boostReadChosen", &[("chosen", count(chosen))]),
            });
        }
        let telling: Vec<usize> = study.ranked().into_iter().filter(|&j| study.tells(j)).collect();
        out.push(if telling.is_empty() {
            p("boostReadNoTop")
        } else {
            m("boostReadTop", &[("names", study.names(&telling[..telling.len().min(MOST_NAMES)]))])
        });
        let perhaps: Vec<usize> = study.ranked().into_iter().filter(|&j| study.perhaps(j)).take(MOST_NAMES).collect();
        if !perhaps.is_empty() {
            out.push(m("boostReadPerhaps", &[("names", study.names(&perhaps))]));
        }
        if let (Some((a, b)), Some(together)) = (joint(value), together(value)) {
            let slots = [("a", study.name(a)), ("b", study.name(b)), ("p", p_shown(f(&value["pair"]["alone"]["p"])))];
            out.push(m(if together { "boostReadTogether" } else { "boostReadApart" }, &slots));
        }
        if study.chosen() > 0.0 {
            out.push(if study.is_number() {
                m("boostReadOwn", &[("v", num("sig5", f(&value["own"]["rmse"])))])
            } else {
                m("boostReadOwnClasses", &[("v", num("fixed4", f(&value["own"]["logLoss"])))])
            });
        }
    } else {
        out.push(p("boostReadUnjudged"));
    }
    if value["predicted"].as_array().is_some_and(|rows| rows.iter().any(|row| row["beyond"].as_array().is_some_and(|b| !b.is_empty()))) {
        out.push(p("boostReadBeyond"));
    }
    if let Some(repeats) = value["repeats"].as_f64().filter(|n| *n > 0.0) {
        out.push(m("boostReadRepeats", &[("n", count(repeats))]));
    }
    out
}

/// In plain words and The details of a gradient boosting.
pub fn boosting_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let study = Study::new(meta, value);
    let p_count = study.predictors.len();
    let response = || ("response", study.response.clone());
    let everything: Vec<usize> = (0..p_count).collect();
    let what = if p_count <= MOST_NAMES {
        m("plainBoostData", &[response(), ("names", study.names(&everything)), ("n", count(study.n))])
    } else {
        m("plainBoostDataMany", &[response(), ("p", count(p_count as f64)), ("n", count(study.n))])
    };
    let mut plain = vec![join(vec![p("plainBoostIntro"), what])];

    // Whether it beats the simple guess, first of all.
    let held = &value["held"];
    let useful = study.beats() || !study.judged();
    let (own, guess) = (&held["model"], &held["guess"]);
    // Better on the rows held out, though not by enough to rule luck out.
    let loss = if study.is_number() { "rmse" } else { "logLoss" };
    let maybe = !useful && !study.too_sure() && study.chosen() > 0.0 && f(&own[loss]) < f(&guess[loss]);
    let mut verdict = Vec::new();
    if !study.judged() {
        verdict.push(p("plainBoostUnjudged"));
    } else {
        let simple = p(if study.is_number() {
            "plainBoostSimpleMean"
        } else if study.equal() {
            "plainBoostSimpleEqual"
        } else {
            "plainBoostSimpleClass"
        });
        if !useful {
            verdict.push(match study.capped().filter(|_| study.too_sure()) {
                Some((rows, _)) => m("plainBoostTooSure", &[("rows", count(rows)), ("simple", simple)]),
                None => m(if maybe { "plainBoostMaybe" } else { "plainBoostNotBetter" }, &[("simple", simple)]),
            });
        }
        if study.choose() && study.chosen() == 0.0 {
            verdict.push(p("plainBoostZero"));
        } else if study.is_number() {
            let (own, guess) = (f(&own["rmse"]), f(&guess["rmse"]));
            verdict.push(m("plainBoostMiss", &[("own", num("sig5", own)), ("guess", num("sig5", guess))]));
            if useful {
                let share = 1.0 - own / guess;
                verdict.push(m(if share < LITTLE { "plainBoostLittle" } else { "plainBoostHelps" }, &[("v", percent(share))]));
            }
        } else {
            let (own, guess) = (f(&own["wrong"]), f(&guess["wrong"]));
            verdict.push(if study.equal() {
                m("plainBoostWrongEqual", &[("own", percent(own)), ("guess", percent(guess))])
            } else {
                m(
                    "plainBoostWrong",
                    &[("own", percent(own)), ("guess", percent(guess)), ("class", study.classes[study.commonest()].clone())],
                )
            });
            if useful {
                verdict.push(p(if own < guess { "plainBoostClassesHelp" } else { "plainBoostClassesChances" }));
                if let Some((rows, _)) = study.capped() {
                    verdict.push(m("plainBoostSureWrong", &[("rows", count(rows))]));
                }
            }
        }
        if study.choose() && study.chosen() > 0.0 && useful {
            let most = f(&value["trees"]["most"]);
            verdict.push(if study.chosen() >= most {
                m("plainBoostKeptMost", &[("most", count(most))])
            } else {
                m("plainBoostKept", &[("chosen", count(study.chosen()))])
            });
        }
    }
    plain.push(join(verdict));

    // What it leans on.
    let used: Vec<usize> = study.ranked().into_iter().filter(|&j| f(&value["importance"][j]["relative"]) > 0.0).collect();
    if useful && !used.is_empty() {
        let mut leans = Vec::new();
        let telling: Vec<usize> = if study.judged() { used.iter().copied().filter(|&j| study.tells(j)).collect() } else { used.clone() };
        if let Some(&top) = telling.first() {
            leans.push(m(if study.judged() { "plainBoostTop" } else { "plainBoostTopOwn" }, &[("name", study.name(top))]));
            leans.extend(shape(&study, top, true));
            if study.classes.len() <= 2 && study.predictors[top]["levels"].is_null() {
                leans.push(p("plainBoostTurns"));
            }
            if telling.len() > 1 {
                leans.push(m("plainBoostAlso", &[("names", study.names(&telling[1..telling.len().min(MOST_NAMES + 1)]))]));
            }
            let perhaps: Vec<usize> = used.iter().copied().filter(|&j| study.judged() && study.perhaps(j)).take(MOST_NAMES).collect();
            if !perhaps.is_empty() {
                leans.push(m("plainBoostPerhaps", &[("names", study.names(&perhaps))]));
            }
            let quiet: Vec<usize> = everything.iter().copied().filter(|j| !telling.contains(j) && !study.perhaps(*j)).collect();
            if study.judged() && !quiet.is_empty() && quiet.len() <= MOST_NAMES {
                leans.push(m(if quiet.len() == 1 { "plainBoostNoiseOne" } else { "plainBoostNoise" }, &[("names", study.names(&quiet))]));
            }
        } else {
            leans.push(p("plainBoostNoTop"));
        }
        if let Some((a, b)) = joint(value) {
            let key = match together(value) {
                Some(true) => "plainBoostJoint",
                Some(false) => "plainBoostApart",
                None => "plainBoostJointMay",
            };
            leans.push(m(key, &[("a", study.name(a)), ("b", study.name(b))]));
        }
        leans.push(m("plainBoostCause", &[response()]));
        plain.push(join(leans));
    }

    // The largest miss, when the model is worth using.
    if useful && study.judged() {
        let miss = study
            .fits()
            .map(|(row, y, fit)| {
                let off = if study.is_number() {
                    (f(y) - f(fit)).abs()
                } else {
                    let own = f(y) as usize;
                    if likeliest(fit).0 == own { 0.0 } else { 1.0 - f(&fit[own]) }
                };
                (off, row, y, fit)
            })
            .fold(None::<(f64, usize, &Value, &Value)>, |worst, one| if worst.is_none_or(|w| one.0 > w.0) { Some(one) } else { worst });
        if let Some((off, row, y, fit)) = miss
            && off > 0.0
        {
            let row = ("row", count(row as f64 + 1.0));
            plain.push(if study.is_number() {
                m("plainBoostWorst", &[row, ("y", num("data", f(y))), ("fit", num("data", f(fit)))])
            } else {
                let own = f(y) as usize;
                m("plainBoostWorstClass", &[row, ("y", study.classes[own].clone()), ("fit", percent(f(&fit[own])))])
            });
        }
    }

    // The rows without a response.
    let predicted = value["predicted"].as_array().map_or(&[][..], Vec::as_slice);
    if useful && !predicted.is_empty() {
        let mut rows = Vec::new();
        // One more row than those shown is shown too, rather than told of.
        let shown = if predicted.len() == MOST_ROWS + 1 { predicted.len() } else { MOST_ROWS };
        for one in predicted.iter().take(shown) {
            let row = ("row", count(f(&one["row"]) + 1.0));
            rows.push(if study.is_number() {
                m("plainBoostNew", &[row, response(), ("fit", num("data", f(&one["fit"])))])
            } else {
                let (class, chance) = likeliest(&one["fit"]);
                m("plainBoostNewClass", &[row, response(), ("class", study.classes[class].clone()), ("fit", percent(chance))])
            });
            let outside: Vec<usize> = one["beyond"].as_array().map_or(Vec::new(), |list| list.iter().map(|j| f(j) as usize).collect());
            if !outside.is_empty() {
                rows.push(m("plainBoostNewBeyond", &[("names", study.names(&outside))]));
            }
        }
        if predicted.len() > shown {
            rows.push(m("plainBoostNewMore", &[("count", count((predicted.len() - shown) as f64)), response()]));
        }
        plain.push(join(rows));
    }

    let mut odd = Vec::new();
    match f(&value["leftOut"]) {
        1.0 => odd.push(p("plainBoostLeftOutOne")),
        left if left > 1.0 => odd.push(m("plainBoostLeftOut", &[("count", count(left))])),
        _ => {}
    }
    if let Some(repeats) = value["repeats"].as_f64().filter(|n| *n > 0.0) {
        odd.push(m("plainBoostRepeats", &[("n", count(repeats))]));
    }
    if study.n < FEW {
        odd.push(m("plainBoostFew", &[("n", count(study.n))]));
    }
    if !odd.is_empty() {
        plain.push(join(odd));
    }
    let next = match (useful, maybe) {
        (true, _) => "plainBoostNext",
        (_, true) => "plainBoostNextMore",
        _ if study.too_sure() => "plainBoostNextSure",
        _ => "plainBoostNextOther",
    };
    plain.push(m(next, &[response()]));
    (plain, details(&study))
}

/// Where the average prediction is lowest and highest along a predictor, for a number or two classes:
/// in plain words, or as The details give it.
fn shape(study: &Study, j: usize, plainly: bool) -> Option<Value> {
    if study.classes.len() > 2 {
        return None;
    }
    let one = study.value["dependence"].as_array()?.iter().find(|one| f(&one["predictor"]) as usize == j)?;
    let line: Vec<f64> = one["mean"][usize::from(!study.is_number())].as_array()?.iter().map(f).collect();
    let (mut low, mut high) = (0, 0);
    for (i, v) in line.iter().enumerate() {
        if *v < line[low] {
            low = i;
        }
        if *v > line[high] {
            high = i;
        }
    }
    if low == high {
        return None;
    }
    // A flat stretch at the top end is told by its end, as the first is at the bottom.
    let last = |at: usize| (at..line.len()).take_while(|&i| line[i] == line[at]).last().unwrap_or(at);
    let end = |at: usize| if last(at) + 1 == line.len() { last(at) } else { at };
    let (low, high) = (end(low), end(high));
    let mut slots =
        vec![("name", study.name(j)), ("at_low", study.place(j, &one["at"][low])), ("at_high", study.place(j, &one["at"][high]))];
    Some(if study.is_number() {
        slots.extend([("low", num("sig4", line[low])), ("high", num("sig4", line[high]))]);
        m(if plainly { "plainBoostShape" } else { "detailsBoostShape" }, &slots)
    } else {
        slots.extend([("class", study.classes[1].clone()), ("low", percent(line[low])), ("high", percent(line[high]))]);
        m(if plainly { "plainBoostShapeChance" } else { "detailsBoostShapeChance" }, &slots)
    })
}

/// The pair with the largest joint part, when that is a fair share of what they do.
fn joint(value: &Value) -> Option<(usize, usize)> {
    let pairs = value["pair"]["pairs"].as_array()?;
    let most = pairs.iter().max_by(|a, b| f(&a["size"]).total_cmp(&f(&b["size"])))?;
    (f(&most["share"]) >= JOINT).then(|| (f(&most["first"]) as usize, f(&most["second"]) as usize))
}

/// Whether that pair did work together on rows held out, where trees that only add effects up were tried
/// with rounds enough.
fn together(value: &Value) -> Option<bool> {
    let alone = &value["pair"]["alone"];
    alone["together"].as_bool().filter(|together| *together || f(&alone["p"]) >= TOLD)
}

fn details(study: &Study) -> Vec<Value> {
    let (meta, value) = (study.meta, study.value);
    let rate = ("rate", num("number", f(&meta["rate"])));
    let n = ("n", count(study.n));
    let k = study.classes.len();
    let mut method = vec![match k {
        0 => m("detailsBoostNumber", &[n, rate]),
        2 => m("detailsBoostTwo", &[n, rate, ("event", study.classes[1].clone())]),
        _ => m("detailsBoostMany", &[n, rate, ("k", count(k as f64))]),
    }];
    if k > 0 {
        method.push(p("detailsBoostBound"));
        if study.equal() {
            method.push(p("detailsBoostEqual"));
        }
    }
    let mut out = vec![join(method)];
    let mut grown = vec![p("detailsBoostSplits")];
    let sample = f(&meta["sample"]);
    if sample < 1.0 {
        grown.push(m("detailsBoostSampled", &[("v", num("sig3", 100.0 * sample))]));
    }
    out.push(join(grown));
    let validation = &value["validation"];
    let (judging, choosing) = (count(f(&validation["judging"])), count(f(&validation["choosing"])));
    let least = num("sig5", f(&value["curve"]["held"][study.chosen() as usize]));
    let mut judged = match (validation["kind"].as_str(), study.choose()) {
        (Some("folds"), true) => {
            vec![m("detailsBoostNested", &[("k", count(f(&validation["folds"]))), ("least", least), ("chosen", count(study.chosen()))])]
        }
        (Some("folds"), false) => vec![m("detailsBoostFolds", &[("k", count(f(&validation["folds"])))])],
        (Some("held"), true) => vec![m("detailsBoostHeldChosen", &[("n", judging), ("m", choosing), ("least", least)])],
        (Some("held"), false) => vec![m("detailsBoostHeld", &[("n", judging)])],
        _ => Vec::new(),
    };
    if study.judged() {
        let held = &value["held"];
        let rows = study.judging();
        let slots = |more: (&'static str, Value)| {
            let t = if held["ratio"].is_number() { num("sig3", f(&held["ratio"])) } else { json!("–") };
            [("m", count(rows)), ("ratio", t), ("p", p_shown(f(&held["p"]))), more]
        };
        judged.push(if meta["group"].is_null() {
            m("detailsBoostBeatsRows", &slots(("df", count(rows - 1.0))))
        } else {
            m("detailsBoostBeatsGroups", &slots(("name", meta["group"].clone())))
        });
        if k > 0 {
            let most = num("sig4", (2.0 * rows).ln());
            judged.push(m("detailsBoostCap", &[("m", count(rows)), ("floor", study.floor()), ("most", most)]));
        }
        if let Some((rows, loss)) = study.capped() {
            judged.push(m("detailsBoostCapped", &[("rows", count(rows)), ("loss", num("fixed4", loss))]));
        }
    }
    if !judged.is_empty() {
        out.push(join(judged));
    }
    out.push(p(if study.judged() { "detailsBoostImportanceHolm" } else { "detailsBoostImportanceOwn" }));
    let mut shown = vec![p("detailsBoostDependence")];
    let along = value["dependence"].as_array().into_iter().flatten().map(|one| f(&one["predictor"]) as usize);
    shown.extend(along.filter_map(|j| shape(study, j, false)));
    if value["pair"].is_object() {
        shown.push(p("detailsBoostPair"));
        let alone = &value["pair"]["alone"];
        if alone.is_object() {
            let t = if alone["ratio"].is_number() { num("sig3", f(&alone["ratio"])) } else { json!("–") };
            let most = count((3.0 * f(&value["trees"]["most"])).min(5000.0));
            let slots = [
                ("most", most),
                ("trees", count(f(&alone["trees"]))),
                ("loss", num("sig4", f(&alone["loss"]))),
                ("ratio", t),
                ("p", p_shown(f(&alone["p"]))),
            ];
            shown.push(m("detailsBoostStumps", &slots));
            if together(value).is_none() {
                shown.push(p("detailsBoostUnsettled"));
            } else if meta["group"].is_null() && (100.0..=1000.0).contains(&study.n) {
                shown.push(p("detailsBoostStumpsSimulated"));
            }
        } else {
            shown.push(p("detailsBoostUntested"));
        }
    }
    out.push(join(shown));
    out.push(p("detailsBoostAssumes"));
    out.push(m("detailsBoostReference", &[("seed", count(f(&meta["seed"])))]));
    out
}
