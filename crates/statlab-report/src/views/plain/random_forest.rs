//! In plain words and The details for the random forest (P12), with the words of its tables, graphs
//! and readings.

use serde_json::Value;

use super::{join, list, m, num, p};

/// The most predictors, and rows without a response, In plain words names one by one.
const MOST_NAMES: usize = 6;
const MOST_ROWS: usize = 6;
/// A forest whose error at half its trees is more than this share above the last still gains by more.
const STILL_FALLING: f64 = 0.05;

words! {
    // Tables.
    rfAccuracy: "How well the forest predicts", "Qué tan bien predice el bosque";
    rfJudgedOn: "Judged on", "Juzgado con";
    rfOnOut: "Rows the trees asked had not seen (out of bag)", "Filas que los árboles consultados no habían visto (fuera de la muestra)";
    rfOnFolds: "Rows predicted by a forest grown without them (cross-validation)", "Filas predichas por un bosque que creció sin ellas (validación cruzada)";
    rfOnHeld: "Rows held out from the forest that predicts them", "Filas apartadas del bosque que las predice";
    rfOnOwn: "The rows it learned from", "Las filas de las que aprendió";
    rfOnGuess: "The simplest guess: always {guess}", "La suposición más simple: siempre {guess}";
    rfRows: "Rows", "Filas";
    rfWrong: "Wrong", "Erradas";
    rfPercentWrong: "% wrong", "% erradas";
    rfCost: "Cost of the misses", "Costo de los errores";
    rfLogLoss: "Log loss", "Pérdida logarítmica";
    rfArea: "ROC area", "Área ROC";
    rfR2: "R² (%)", "R² (%)";
    rfRmse: "RMSE", "RMSE";
    rfMae: "Mean absolute error", "Error absoluto medio";
    rfConfusion: "What it said of each class's rows, on rows it had not seen", "Qué dijo de las filas de cada clase, con filas que no había visto";
    rfActual: "Actual", "Real";
    rfSaid: "Said {class}", "Dijo {class}";
    rfPercentRight: "% right", "% acertadas";
    rfTotal: "Total", "Total";
    rfImportance: "What each predictor is worth", "Cuánto vale cada predictor";
    rfPredictor: "Predictor", "Predictor";
    rfFallR2: "Fall in R² (points)", "Caída de R² (puntos)";
    rfFallMargin: "Fall in the margin (points)", "Caída del margen (puntos)";
    rfError: "Standard error", "Error estándar";
    rfRelative: "Of the largest (%)", "De la mayor (%)";
    rfWrongTraded: "% wrong when shuffled", "% erradas al barajarlo";
    rfImpurity: "Fall in impurity (%)", "Caída de la impureza (%)";
    rfTells: "Tells something?", "¿Dice algo?";
    rfTellsYes: "yes", "sí";
    rfTellsMaybe: "perhaps: luck does as much among so many", "quizá: entre tantos, el azar logra lo mismo";
    rfTellsNo: "not told from chance", "no se distingue del azar";
    rfMissesAll: "The rows it missed", "Las filas en las que falló";
    rfMissesFirst: "The {shown} largest misses of {all}", "Los {shown} errores más grandes de {all}";
    rfRow: "Row", "Fila";
    rfPrediction: "Prediction", "Predicción";
    rfMiss: "Miss", "Error";
    rfOwnShare: "Share for the actual class (%)", "Parte de la clase real (%)";
    rfSaidShare: "Share for the prediction (%)", "Parte de la predicción (%)";
    rfPredictions: "Rows with no response, predicted", "Filas sin respuesta, con su predicción";
    rfPredictionsFirst: "The first {shown} of {all} rows with no response, predicted", "Las primeras {shown} de {all} filas sin respuesta, con su predicción";
    rfTreesFrom: "Trees, 5th percentile", "Árboles, percentil 5";
    rfTreesTo: "Trees, 95th percentile", "Árboles, percentil 95";
    rfScoreOf: "Score for {class}, out of 100", "Puntuación de {class}, sobre 100";
    rfOwnScore: "Score for the actual class", "Puntuación de la clase real";
    rfSaidScore: "Score for the prediction", "Puntuación de la predicción";
    rfShareOf: "{class} (%)", "{class} (%)";
    rfNote: "Note", "Nota";
    rfBeyond: "beyond the data: {names}", "más allá de los datos: {names}";
    // Graphs.
    rfImportanceTitle: "What each predictor is worth", "Cuánto vale cada predictor";
    rfImportanceAxisR2: "Fall in R² when its values are shuffled (points)", "Caída de R² al barajar sus valores (puntos)";
    rfImportanceAxisMargin: "Fall in the margin when its values are shuffled (points)", "Caída del margen al barajar sus valores (puntos)";
    rfImportanceKey: "How much worse the forest does when a predictor's values are shuffled among the rows. The filled bars stand out from chance; the others do not.", "Cuánto peor lo hace el bosque cuando los valores de un predictor se barajan entre las filas. Las barras llenas sobresalen del azar; las demás, no.";
    rfImportanceKeyFirst: "How much worse the forest does when a predictor's values are shuffled among the rows, for the {shown} largest of {all}. The filled bars stand out from chance; the others do not.", "Cuánto peor lo hace el bosque cuando los valores de un predictor se barajan entre las filas, para los {shown} mayores de {all}. Las barras llenas sobresalen del azar; las demás, no.";
    rfCurveTitle: "Error against the number of trees", "Error según el número de árboles";
    rfCurveX: "Trees", "Árboles";
    rfCurveYNumbers: "Out-of-bag RMSE", "RMSE fuera de la muestra";
    rfCurveYClasses: "Out-of-bag misclassification", "Clasificación errada fuera de la muestra";
    rfCurveYCost: "Out-of-bag cost of the misses", "Costo de los errores fuera de la muestra";
    rfCurveLine: "Forest", "Bosque";
    rfCurveAlone: "One tree alone", "Un solo árbol";
    rfCurveKey: "The error on rows left out of the trees' samples as trees are added. Once it is level, more trees bring nothing.", "El error con las filas que quedaron fuera de las muestras de los árboles, a medida que se añaden árboles. Cuando se aplana, más árboles no aportan nada.";
    rfShapeTitle: "How the prediction moves with {name}", "Cómo se mueve la predicción con {name}";
    rfShapeY: "Mean prediction of {response}", "Predicción media de {response}";
    rfShapeShare: "Mean chance of {class}", "Probabilidad media de {class}";
    rfShapeShares: "Mean chance", "Probabilidad media";
    rfShapeScore: "Mean score for {class}", "Puntuación media de {class}";
    rfShapeScores: "Mean score", "Puntuación media";
    rfShapeLine: "Mean prediction", "Predicción media";
    rfShapeKey: "The forest's mean prediction if every row had the same {name}, the rest of each row left as it was. It shows what the forest learned, not what would happen if you changed it.", "La predicción media del bosque si todas las filas tuvieran el mismo {name}, con el resto de cada fila como estaba. Muestra lo que aprendió el bosque, no lo que pasaría si lo cambiaras.";
    rfFitTitle: "Predictions against what happened, for rows it had not seen", "Predicciones frente a lo que ocurrió, con filas que no había visto";
    rfFitX: "Actual {response}", "{response} real";
    rfFitY: "Predicted {response}", "{response} según la predicción";
    rfFitRows: "Rows", "Filas";
    rfFitKey: "Each point is a row, predicted by trees that never saw it. On the dashed line the prediction is exact.", "Cada punto es una fila, predicha por árboles que nunca la vieron. En la línea discontinua la predicción es exacta.";
    rfRocTitle: "Catching {event} against false alarms (ROC curve)", "Detectar {event} frente a las falsas alarmas (curva ROC)";
    rfRocX: "Share of the others taken for {event}", "Parte de las demás tomadas por {event}";
    rfRocY: "Share of {event} caught", "Parte de {event} detectada";
    rfRocForest: "Forest", "Bosque";
    rfRocLuck: "Guessing", "Al azar";
    rfRocKey: "Each point is a cutoff on the chance of {event}: a lower one catches more and raises more false alarms. The area under the curve is {area}; guessing gives 0.5.", "Cada punto es un umbral para la probabilidad de {event}: uno más bajo detecta más y da más falsas alarmas. El área bajo la curva es {area}; al azar sería 0.5.";
    rfRocKeyScore: "Each point is a cutoff on the score for {event}: a lower one catches more and raises more false alarms. The area under the curve is {area}; guessing gives 0.5.", "Cada punto es un umbral para la puntuación de {event}: uno más bajo detecta más y da más falsas alarmas. El área bajo la curva es {area}; al azar sería 0.5.";
    // Glossary.
    rfOutWord: "Out of bag", "Fuera de la muestra";
    rfHeldWord: "Cross-validation", "Validación cruzada";
    rfHeldOutWord: "Rows held out", "Filas apartadas";
    rfPermutationWord: "Permutation importance", "Importancia por permutación";
    rfImpurityWord: "Fall in impurity", "Caída de la impureza";
    rfDependenceWord: "Partial dependence", "Dependencia parcial";
    rfMarginWord: "Margin", "Margen";
    glossaryRfOut: "a tree's sample leaves some rows out, about 37 in 100 with many rows; each row is then predicted by those trees alone, which never saw it.", "la muestra de un árbol deja filas fuera, unas 37 de cada 100 cuando hay muchas; cada fila se predice entonces solo con esos árboles, que nunca la vieron.";
    glossaryRfHeld: "the rows are dealt into parts, and each part is predicted by a forest grown on the others.", "las filas se reparten en partes, y cada parte se predice con un bosque que creció con las demás.";
    glossaryRfHeldOut: "rows drawn at random and predicted by a forest grown without them.", "filas elegidas al azar y predichas por un bosque que creció sin ellas.";
    glossaryRfPermutation: "how much worse the predictions of rows a tree had not seen become when one predictor's values are shuffled among them. Near 0, the predictor adds nothing the others do not tell.", "cuánto empeoran las predicciones de las filas que un árbol no había visto cuando se barajan entre ellas los valores de un predictor. Cerca de 0, el predictor no añade nada que los demás no digan.";
    glossaryRfImpurity: "what a predictor's splits took off the trees' error on their own rows, as shares that add up to 100%. It favors predictors with many different values, even useless ones.", "lo que las divisiones de un predictor quitaron al error de los árboles con sus propias filas, como partes que suman 100%. Favorece a los predictores con muchos valores distintos, incluso inútiles.";
    glossaryRfDependence: "the forest's mean prediction if every row had the same value of one predictor, the rest of each row left as it was.", "la predicción media del bosque si todas las filas tuvieran el mismo valor de un predictor, con el resto de cada fila como estaba.";
    glossaryRfMargin: "the share the trees give a row's own class less the largest share they give another: 1 is certain and right, below 0 is wrong.", "la parte que los árboles dan a la clase de la fila menos la mayor que dan a otra: 1 es seguro y acertado, por debajo de 0 es errado.";
    glossaryRfLogLoss: "the average of −ln of the chance the forest gave to what turned out to be the class: 0 is perfect, and a sure prediction that is wrong costs most.", "el promedio de −ln de la probabilidad que el bosque dio a la que resultó ser la clase: 0 es perfecto, y una predicción segura y errada es la que más cuesta.";
    glossaryRfArea: "the chance that a row of {event}, taken at random, gets a higher chance of it than one of the others: 0.5 is guessing, 1 is perfect.", "la probabilidad de que una fila de {event}, tomada al azar, reciba más probabilidad de serlo que una de las demás: 0.5 es adivinar, 1 es perfecto.";
    glossaryRfLogLossScore: "the average of −ln of the score the forest gave to what turned out to be the class, each class counted the same: 0 is perfect, and a sure prediction that is wrong costs most.", "el promedio de −ln de la puntuación que el bosque dio a la que resultó ser la clase, con cada clase contada igual: 0 es perfecto, y una predicción segura y errada es la que más cuesta.";
    glossaryRfAreaScore: "the chance that a row of {event}, taken at random, gets a higher score for it than one of the others: 0.5 is guessing, 1 is perfect.", "la probabilidad de que una fila de {event}, tomada al azar, reciba más puntuación que una de las demás: 0.5 es adivinar, 1 es perfecto.";
    glossaryRfRmse: "the root mean squared error, the typical size of a miss with large misses counting more, in the response's units.", "la raíz del error cuadrático medio, el tamaño típico de un error, donde los grandes cuentan más, en las unidades de la respuesta.";
    glossaryRfR2: "the share of the response's scatter the predictions account for. On rows not seen it can fall below 0, worse than guessing the mean.", "la parte de la dispersión de la respuesta que explican las predicciones. Con filas no vistas puede bajar de 0, peor que adivinar la media.";
    // Readings.
    rfReadNumbers: "On rows it had not seen the forest has an R² of {r2}%, an RMSE of {rmse} and a mean absolute error of {mae}; always guessing the mean, an RMSE of {base} and a mean absolute error of {baseMae}.", "Con filas que no había visto el bosque tiene un R² del {r2}%, un RMSE de {rmse} y un error absoluto medio de {mae}; suponer siempre la media, un RMSE de {base} y un error absoluto medio de {baseMae}.";
    rfReadClasses: "On rows it had not seen the forest is wrong on {wrong} of {n} ({percent}%); always answering {guess}, on {base} ({basePercent}%).", "Con filas que no había visto el bosque falla en {wrong} de {n} ({percent}%); responder siempre {guess}, en {base} ({basePercent}%).";
    rfReadNoBetter: "It does no better than that guess.", "No es mejor que esa suposición.";
    rfReadUnsure: "The gain over that guess is within twice its standard error.", "La ventaja sobre esa suposición no llega a dos veces su error estándar.";
    rfReadMost: "The predictors that stand out from chance, the most important first: {names}.", "Los predictores que sobresalen del azar, del más importante al menos: {names}.";
    rfReadNone: "No predictor's importance stands out from chance.", "La importancia de ningún predictor sobresale del azar.";
    rfReadNewMean: "Row {row}: {value} (the trees, {low} to {high}).", "Fila {row}: {value} (los árboles, de {low} a {high}).";
    rfReadNew: "Row {row}: {value}.", "Fila {row}: {value}.";
    rfReadLeft: "{count} rows with a response were left out, with no predictor or group recorded.", "Se dejaron fuera {count} filas con respuesta, sin ningún predictor o sin grupo registrado.";
    rfReadLeftOne: "1 row with a response was left out, with no predictor or group recorded.", "Se dejó fuera 1 fila con respuesta, sin ningún predictor o sin grupo registrado.";

    // In plain words.
    plainRfIntro: "A random forest asks many simple judges and averages their answers, as you might ask a crowd of colleagues who have each seen a different part of the past. Each judge is a decision tree: it learns from its own random draw of the rows and sorts them by one short question after another.", "Un bosque aleatorio pregunta a muchos jueces sencillos y promedia sus respuestas, como si preguntaras a muchos colegas que han visto cada uno una parte distinta del pasado. Cada juez es un árbol de decisión: aprende de su propio sorteo de las filas y las clasifica con una pregunta corta tras otra.";
    plainRfData: "Here {trees} trees learned from {n} rows how to tell {response} from {names}.", "Aquí {trees} árboles aprendieron de {n} filas a decir {response} a partir de {names}.";
    plainRfDataMany: "Here {trees} trees learned from {n} rows how to tell {response} from {count} different columns.", "Aquí {trees} árboles aprendieron de {n} filas a decir {response} a partir de {count} columnas distintas.";
    plainRfNoBetter: "The short answer: do not rely on this forest. On rows it had not seen it did no better than giving every row the same answer, {guess}, so these columns, on these data, do not tell {response}.", "La respuesta corta: no te fíes de este bosque. Con filas que no había visto no fue mejor que dar a todas las filas la misma respuesta, {guess}, así que estas columnas, con estos datos, no dicen {response}.";
    plainRfUnsure: "The short answer: this forest may be no use. On rows it had not seen it did better than giving every row the same answer, {guess}, but by so little that luck could explain it.", "La respuesta corta: puede que este bosque no sirva. Con filas que no había visto fue mejor que dar a todas las filas la misma respuesta, {guess}, pero por tan poco que el azar podría explicarlo.";
    plainRfNoBetterCost: "The short answer: do not rely on this forest. On rows it had not seen, with each class counted the same, it did no better than giving every row the same answer, so these columns, on these data, do not tell {response}.", "La respuesta corta: no te fíes de este bosque. Con filas que no había visto, contando igual cada clase, no fue mejor que dar a todas las filas la misma respuesta, así que estas columnas, con estos datos, no dicen {response}.";
    plainRfUnsureCost: "The short answer: this forest may be no use. On rows it had not seen, with each class counted the same, it did better than giving every row the same answer, but by so little that luck could explain it.", "La respuesta corta: puede que este bosque no sirva. Con filas que no había visto, contando igual cada clase, fue mejor que dar a todas las filas la misma respuesta, pero por tan poco que el azar podría explicarlo.";
    plainRfNoVerdict: "The short answer: this forest almost always says {guess}, and is right no more often than anyone who always does. But it does rank the rows: of one row that was {event} and one that was not, it gives the first the higher chance about {area} times in 100.", "La respuesta corta: este bosque dice casi siempre {guess}, y no acierta más que quien siempre lo diga. Pero sí ordena las filas: de una fila que era {event} y otra que no, da a la primera más probabilidad unas {area} veces de cada 100.";
    plainRfNoVerdictDo: "So use the chances it gives rather than its verdicts, or run it again counting each class the same, so that it looks harder for the rare one.", "Así que usa las probabilidades que da más que sus veredictos, o repítelo contando igual cada clase, para que busque mejor la que es rara.";
    plainRfNoVerdictLeaf: "So use the order it puts rows in more than its verdicts, or run it again counting each class the same and with {leaf} rows or more in the smallest leaf: it then raises more false alarms but catches more of the rare class. Counting the classes the same with leaves of a single row changes next to nothing.", "Así que usa el orden en que pone las filas más que sus veredictos, o repítelo contando igual cada clase y con {leaf} filas o más en la hoja más pequeña: así da más falsas alarmas, pero detecta más de la clase rara. Contar igual las clases con hojas de una sola fila no cambia casi nada.";
    plainRfTestOut: "Each tree's draw leaves out some rows (here {percent} in 100), so every row can be put to the trees that never saw it: that is a fair test of how the forest does on new ones.", "El sorteo de cada árbol deja fuera algunas filas (aquí {percent} de cada 100), así que cada fila se puede preguntar a los árboles que nunca la vieron: es una prueba justa de cómo le va al bosque con filas nuevas.";
    plainRfTestFolds: "To test it fairly, the rows were dealt into {folds} parts, and each part was predicted by a forest that learned only from the others.", "Para probarlo con justicia, las filas se repartieron en {folds} partes, y cada parte la predijo un bosque que aprendió solo de las demás.";
    plainRfTestHeld: "To test it fairly, {n} rows drawn at random were set aside and predicted by a forest that never saw them.", "Para probarlo con justicia, {n} filas elegidas al azar se apartaron y las predijo un bosque que nunca las vio.";
    plainRfOff: "Tested so, its predictions of {response} are off by {mae} on average, where always guessing the average, {guess}, would be off by {base}.", "Probado así, sus predicciones de {response} se alejan {mae} en promedio, mientras que suponer siempre el promedio, {guess}, se alejaría {base}.";
    plainRfAccount: "They account for {r2}% of its ups and downs; the rest these columns cannot tell.", "Explican el {r2}% de sus subidas y bajadas; el resto no lo pueden decir estas columnas.";
    plainRfRight: "Tested so, it is right {right} times in {n} ({percent}%); always answering {guess} would be right {base} times ({basePercent}%).", "Probado así, acierta {right} veces de {n} ({percent}%); responder siempre {guess} acertaría {base} veces ({basePercent}%).";
    plainRfWeighed: "Being right most often is not what it aimed at: each class counted the same here, however many rows it has, so the forest accepts more misses in a common class to catch a rare one.", "Acertar lo más posible no era su meta: aquí cada clase contó igual, tenga las filas que tenga, así que el bosque acepta más errores en una clase común para detectar una rara.";
    plainRfCaught: "Of the {n} rows that were {class}, the rarest answer, it caught {caught}; always answering {guess} catches none.", "De las {n} filas que eran {class}, la respuesta más rara, detectó {caught}; responder siempre {guess} no detecta ninguna.";
    plainRfSmallLeaf: "With {own} in the smallest leaf, counting each class the same changes little: ask for {leaf} rows or more there and it will catch more of the rare class, with more false alarms.", "Con {own} en la hoja más pequeña, contar igual cada clase cambia poco: pide allí {leaf} filas o más y detectará más de la clase rara, con más falsas alarmas.";
    plainRfOneRow: "a single row", "una sola fila";
    plainRfManyRows: "{count} rows", "{count} filas";
    plainRfRightCost: "Tested so, it is right {right} times in {n} ({percent}%). Each class counted the same here, however many rows it has, so the forest accepts more misses in a common class to catch a rare one.", "Probado así, acierta {right} veces de {n} ({percent}%). Aquí cada clase contó igual, tenga las filas que tenga, así que el bosque acepta más errores en una clase común para detectar una rara.";
    plainRfOwn: "Do not be taken in by how well it does on the very rows it learned from: that is an exam whose questions were seen beforehand.", "No te dejes engañar por lo bien que le va con las mismas filas de las que aprendió: es un examen cuyas preguntas ya se conocían.";
    plainRfMissed: "Its commonest mistake is to say {said} of a row that was {actual}: {count} times.", "Su error más común es decir {said} de una fila que era {actual}: {count} veces.";
    plainRfMostHow: "To see what it goes by, one column's values at a time were shuffled among the rows, which hides that column from the trees.", "Para ver en qué se fija, se barajaron entre las filas los valores de una columna cada vez, lo que esconde esa columna a los árboles.";
    plainRfMost: "Hiding {name} hurts the predictions most.", "Esconder {name} es lo que más daña las predicciones.";
    plainRfMostThen: "Hiding {name} hurts the predictions most, followed by {names}.", "Esconder {name} es lo que más daña las predicciones, seguido de {names}.";
    plainRfMostMany: "Hiding {name} hurts the predictions most; {count} other columns matter too, and the table ranks them.", "Esconder {name} es lo que más daña las predicciones; otras {count} columnas también importan, y la tabla las ordena.";
    plainRfUseless: "Hiding {names} made no difference that can be told from luck.", "Esconder {names} no supuso una diferencia que se distinga del azar.";
    plainRfUselessMany: "Hiding any of {count} others made no difference that can be told from luck.", "Esconder cualquiera de otras {count} no supuso una diferencia que se distinga del azar.";
    plainRfMaybe: "Hiding {names} hurt them too, but no more than the luckiest of as many columns that say nothing might, so take that as a hint and not a finding.", "Esconder {names} también las dañó, pero no más de lo que podría la más afortunada de otras tantas columnas que no dicen nada, así que tómalo como un indicio y no como un hallazgo.";
    plainRfNoneMatters: "Hiding any one column made no difference that can be told from luck. When a forest predicts well all the same, several columns say much the same thing, and one stands in for another.", "Esconder una columna cualquiera no supuso una diferencia que se distinga del azar. Cuando un bosque predice bien aun así, es que varias columnas dicen casi lo mismo, y una hace el papel de otra.";
    plainRfRises: "As {name} goes from {from} to {to}, the prediction of {response} rises from about {low} to about {high}.", "Cuando {name} va de {from} a {to}, la predicción de {response} sube de alrededor de {low} a alrededor de {high}.";
    plainRfFalls: "As {name} goes from {from} to {to}, the prediction of {response} falls from about {high} to about {low}.", "Cuando {name} va de {from} a {to}, la predicción de {response} baja de alrededor de {high} a alrededor de {low}.";
    plainRfPeaks: "The prediction of {response} does not simply rise or fall with {name}: it is highest, about {high}, near {at}, and lowest, about {low}, near {least}.", "La predicción de {response} no sube ni baja sin más con {name}: es más alta, alrededor de {high}, cerca de {at}, y más baja, alrededor de {low}, cerca de {least}.";
    plainRfLevels: "The prediction of {response} is highest, about {high}, when {name} is {at}, and lowest, about {low}, when it is {least}.", "La predicción de {response} es más alta, alrededor de {high}, cuando {name} es {at}, y más baja, alrededor de {low}, cuando es {least}.";
    plainRfRisesClass: "As {name} goes from {from} to {to}, the chance of {class} rises from about {low}% to about {high}%.", "Cuando {name} va de {from} a {to}, la probabilidad de {class} sube de alrededor del {low}% a alrededor del {high}%.";
    plainRfFallsClass: "As {name} goes from {from} to {to}, the chance of {class} falls from about {high}% to about {low}%.", "Cuando {name} va de {from} a {to}, la probabilidad de {class} baja de alrededor del {high}% a alrededor del {low}%.";
    plainRfPeaksClass: "The chance of {class} does not simply rise or fall with {name}: it is highest, about {high}%, near {at}, and lowest, about {low}%, near {least}.", "La probabilidad de {class} no sube ni baja sin más con {name}: es más alta, alrededor del {high}%, cerca de {at}, y más baja, alrededor del {low}%, cerca de {least}.";
    plainRfLevelsClass: "The chance of {class} is highest, about {high}%, when {name} is {at}, and lowest, about {low}%, when it is {least}.", "La probabilidad de {class} es más alta, alrededor del {high}%, cuando {name} es {at}, y más baja, alrededor del {low}%, cuando es {least}.";
    plainRfRisesScore: "As {name} goes from {from} to {to}, the trees' score for {class} rises from about {low} to about {high} out of 100.", "Cuando {name} va de {from} a {to}, la puntuación de los árboles para {class} sube de alrededor de {low} a alrededor de {high} sobre 100.";
    plainRfFallsScore: "As {name} goes from {from} to {to}, the trees' score for {class} falls from about {high} to about {low} out of 100.", "Cuando {name} va de {from} a {to}, la puntuación de los árboles para {class} baja de alrededor de {high} a alrededor de {low} sobre 100.";
    plainRfPeaksScore: "The trees' score for {class} does not simply rise or fall with {name}: it is highest, about {high} out of 100, near {at}, and lowest, about {low}, near {least}.", "La puntuación de los árboles para {class} no sube ni baja sin más con {name}: es más alta, alrededor de {high} sobre 100, cerca de {at}, y más baja, alrededor de {low}, cerca de {least}.";
    plainRfLevelsScore: "The trees' score for {class} is highest, about {high} out of 100, when {name} is {at}, and lowest, about {low}, when it is {least}.", "La puntuación de los árboles para {class} es más alta, alrededor de {high} sobre 100, cuando {name} es {at}, y más baja, alrededor de {low}, cuando es {least}.";
    plainRfScores: "A score is not how often that happens: each class counted the same here, so a rare one scores far higher than it turns up. It serves to compare rows.", "Una puntuación no es cuántas veces ocurre: aquí cada clase contó igual, así que una rara puntúa mucho más de lo que aparece. Sirve para comparar filas.";
    plainRfCause: "All this shows what goes along with {response}, not what causes it: two things that rise and fall together look the same to a forest, and they share the credit between them.", "Todo esto muestra qué acompaña a {response}, no qué lo causa: dos cosas que suben y bajan juntas le parecen iguales a un bosque, y se reparten el mérito.";
    plainRfNewMean: "Row {row}, whose answer is not known, is expected to come out at about {mean}; the middle nine in ten of the trees say from {low} to {high}.", "Se espera que la fila {row}, cuya respuesta no se conoce, dé alrededor de {mean}; los nueve de cada diez árboles del medio dicen de {low} a {high}.";
    plainRfNewClass: "Row {row}, whose answer is not known, is expected to be {class}, to which the trees give {share}% of the chance.", "Se espera que la fila {row}, cuya respuesta no se conoce, sea {class}, a la que los árboles dan el {share}% de la probabilidad.";
    plainRfNewClose: "Row {row}, whose answer is not known, is a close call: {class} comes first, but the trees give it only {share}% of the chance.", "La fila {row}, cuya respuesta no se conoce, es dudosa: {class} queda primero, pero los árboles le dan solo el {share}% de la probabilidad.";
    plainRfNewScore: "For row {row}, whose answer is not known, the forest says {class}, with a score of {share} out of 100.", "Para la fila {row}, cuya respuesta no se conoce, el bosque dice {class}, con una puntuación de {share} sobre 100.";
    plainRfNewCloseScore: "Row {row}, whose answer is not known, is a close call: {class} comes first, but with a score of only {share} out of 100.", "La fila {row}, cuya respuesta no se conoce, es dudosa: {class} queda primero, pero con una puntuación de solo {share} sobre 100.";
    plainRfNewBeyond: "But it lies beyond the rows the forest learned from in {names}, where a forest only repeats the answer of the nearest rows it knew: treat it as a guess.", "Pero queda más allá de las filas de las que aprendió el bosque en {names}, donde un bosque solo repite la respuesta de las filas más cercanas que conocía: tómala como una suposición.";
    plainRfNewSpread: "That range is how far the trees disagree with each other, not how far a new one may land from its prediction: for that, go by the average miss of {mae} above, and expect some misses twice as large or more.", "Ese intervalo es cuánto discrepan los árboles entre sí, no cuánto puede alejarse uno nuevo de su predicción: para eso, guíate por el error promedio de {mae} de arriba, y espera algunos errores del doble o más.";
    plainRfNewMore: "The table predicts {count} more rows.", "La tabla predice {count} filas más.";
    plainRfNewPoor: "The table predicts the rows whose answer is not known, but on this evidence those predictions are worth no more than a guess.", "La tabla predice las filas cuya respuesta no se conoce, pero según estos datos esas predicciones no valen más que una suposición.";
    plainRfMoreTrees: "The error was still falling as the last trees were added, so grow more of them.", "El error seguía bajando al añadir los últimos árboles, así que haz crecer más.";
    plainRfFew: "With only {n} rows to learn from, another set of rows could change all this a good deal.", "Con solo {n} filas de las que aprender, otro conjunto de filas podría cambiar bastante todo esto.";
    plainRfNeverOut: "{count} rows were in every tree's draw, so no tree could test them: grow more trees.", "{count} filas estuvieron en el sorteo de todos los árboles, así que ninguno pudo probarlas: haz crecer más árboles.";
    plainRfNeverOutOne: "1 row was in every tree's draw, so no tree could test it: grow more trees.", "1 fila estuvo en el sorteo de todos los árboles, así que ninguno pudo probarla: haz crecer más árboles.";
    plainRfLeftOut: "{count} rows with a known answer could not be used, having nothing recorded that the forest needs.", "{count} filas con respuesta conocida no se pudieron usar, por no tener registrado nada de lo que el bosque necesita.";
    plainRfLeftOutOne: "1 row with a known answer could not be used, having nothing recorded that the forest needs.", "1 fila con respuesta conocida no se pudo usar, por no tener registrado nada de lo que el bosque necesita.";
    plainRfNext: "Next: before you act on a column, change it on purpose, with the rest held as steady as you can, and see whether {response} follows. That tells a cause from a coincidence. To predict a new case, type what you know of it in a row of its own, leave {response} empty and run this again.", "Siguiente paso: antes de actuar sobre una columna, cámbiala a propósito, con lo demás tan estable como puedas, y mira si {response} la sigue. Eso distingue una causa de una coincidencia. Para predecir un caso nuevo, escribe lo que sabes de él en una fila propia, deja {response} vacío y repite el análisis.";
    plainRfNextNone: "Next: look for something else to record that could tell {response}, or gather more rows, and try again.", "Siguiente paso: busca otra cosa que registrar que pueda decir {response}, o reúne más filas, y vuelve a intentarlo.";

    // The details.
    detailsRfNumbers: "Random forest (Breiman, 2001) for a number: {trees} regression trees on {n} rows and {p} predictors, each grown on a bootstrap sample as large as the data, drawn with replacement. At every node {tries} of the predictors that vary there, drawn anew, are tried, and the split that takes most off the sum of squares about the mean is made while each side keeps {leaf} or more rows; the trees are not pruned. The forest's prediction is the mean of its trees'.", "Bosque aleatorio (Breiman, 2001) para un número: {trees} árboles de regresión con {n} filas y {p} predictores, cada uno sobre una muestra bootstrap tan grande como los datos, extraída con reemplazo. En cada nodo se prueban {tries} de los predictores que varían en él, sorteados de nuevo, y se hace la división que más quita a la suma de cuadrados respecto a la media mientras cada lado conserve {leaf} o más filas; los árboles no se podan. La predicción del bosque es la media de las de sus árboles.";
    detailsRfClasses: "Random forest (Breiman, 2001) for {k} classes: {trees} classification trees on {n} rows and {p} predictors, each grown on a bootstrap sample as large as the data, drawn with replacement. At every node {tries} of the predictors that vary there, drawn anew, are tried, and the split that takes most off the Gini impurity is made while each side keeps {leaf} or more rows; the trees are not pruned. A row's chance of a class is the mean over the trees of the class's share in the leaf it reaches, and the prediction the class with the largest. Common quality software lets each tree vote for one class instead and gives the shares of the votes, which are more extreme.", "Bosque aleatorio (Breiman, 2001) para {k} clases: {trees} árboles de clasificación con {n} filas y {p} predictores, cada uno sobre una muestra bootstrap tan grande como los datos, extraída con reemplazo. En cada nodo se prueban {tries} de los predictores que varían en él, sorteados de nuevo, y se hace la división que más quita a la impureza de Gini mientras cada lado conserve {leaf} o más filas; los árboles no se podan. La probabilidad de una clase para una fila es la media entre los árboles de la parte de esa clase en la hoja a la que llega, y la predicción es la clase con la mayor. El software de calidad habitual hace votar a cada árbol por una clase y da las partes de los votos, que son más extremas.";
    detailsRfTriesNumbers: "By default a third of the predictors are tried at each split, Breiman's advice for a number, and a leaf keeps 5 rows; common quality software tries √p of them for a number too.", "Por defecto se prueba un tercio de los predictores en cada división, el consejo de Breiman para un número, y una hoja conserva 5 filas; el software de calidad habitual prueba √p de ellos también para un número.";
    detailsRfTriesClasses: "By default √p predictors are tried at each split and a leaf may hold a single row, Breiman's advice for classes.", "Por defecto se prueban √p predictores en cada división y una hoja puede tener una sola fila, el consejo de Breiman para clases.";
    detailsRfEqual: "Each class counts the same: a row of class k weighs N/(K·Nₖ), in the splits and in the errors alike, so the cost of the misses is the mean over the classes of each one's share wrong.", "Cada clase cuenta igual: una fila de la clase k pesa N/(K·Nₖ), tanto en las divisiones como en los errores, así que el costo de los errores es la media entre las clases de la parte errada de cada una.";
    detailsRfSize: "The trees have {leaves} leaves on average, and the deepest asks {depth} questions in a row. A missing value goes to whichever side takes most off the impurity at that split; a categorical predictor is split by any subset of its levels. The seed, {seed}, fixes every draw.", "Los árboles tienen {leaves} hojas en promedio, y el más profundo hace {depth} preguntas seguidas. Un valor faltante va al lado que más quita a la impureza en esa división; un predictor categórico se divide por cualquier subconjunto de sus niveles. La semilla, {seed}, fija todos los sorteos.";
    detailsRfGroups: "The rows of a group in {name} stay together: the samples draw whole groups ({units} of them), and so do the folds, the rows held out and the standard errors.", "Las filas de un mismo grupo de {name} van juntas: las muestras sortean grupos enteros ({units} en total), y también las partes, las filas apartadas y los errores estándar.";
    detailsRfOutNumbers: "Out of bag, each row predicted by the trees whose sample left it out ({share}% of the trees on average), the RMSE is {rmse} and R² = 1 − SSE/SST = {r2}%. A tree alone has an RMSE of {alone} on such rows, so averaging takes off the rest. On the rows the forest learned from the RMSE is {own}, which says nothing about new ones.", "Fuera de la muestra, con cada fila predicha por los árboles cuya muestra la dejó fuera (el {share}% de los árboles en promedio), el RMSE es {rmse} y R² = 1 − SSE/SST = {r2}%. Un árbol solo tiene un RMSE de {alone} con esas filas, así que promediar quita el resto. Con las filas de las que aprendió el bosque el RMSE es {own}, que no dice nada de las nuevas.";
    detailsRfOutClasses: "Out of bag, each row predicted by the trees whose sample left it out ({share}% of the trees on average), {wrong} of {n} rows are misclassified, an error of {error}, and the log loss is {loss}, where a share of 0 for the class that happened counts as 1/(2n). A tree alone has an error of {alone} on such rows. On the rows the forest learned from the error is {own}, which says nothing about new ones.", "Fuera de la muestra, con cada fila predicha por los árboles cuya muestra la dejó fuera (el {share}% de los árboles en promedio), {wrong} de {n} filas quedan mal clasificadas, un error de {error}, y la pérdida logarítmica es {loss}, donde una parte de 0 para la clase que ocurrió cuenta como 1/(2n). Un árbol solo tiene un error de {alone} con esas filas. Con las filas de las que aprendió el bosque el error es {own}, que no dice nada de las nuevas.";
    detailsRfFolds: "Judged by {folds}-fold cross-validation: the rows are dealt at random, a forest with the same settings is grown without each part and predicts it, and the errors are put together. The predictions, importances and shapes come from the forest grown on every row.", "Juzgado por validación cruzada de {folds} partes: las filas se reparten al azar, un bosque con los mismos ajustes crece sin cada parte y la predice, y se juntan los errores. Las predicciones, las importancias y las formas vienen del bosque que creció con todas las filas.";
    detailsRfFoldsClasses: "Judged by {folds}-fold cross-validation: the rows are dealt at random within each class, a forest with the same settings is grown without each part and predicts it, and the errors are put together. The predictions, importances and shapes come from the forest grown on every row.", "Juzgado por validación cruzada de {folds} partes: las filas se reparten al azar dentro de cada clase, un bosque con los mismos ajustes crece sin cada parte y la predice, y se juntan los errores. Las predicciones, las importancias y las formas vienen del bosque que creció con todas las filas.";
    detailsRfHeld: "Judged on {n} rows held out at random, predicted by a forest with the same settings grown on the rest. The predictions, importances and shapes come from the forest grown on every row.", "Juzgado con {n} filas apartadas al azar, predichas por un bosque con los mismos ajustes que creció con las demás. Las predicciones, las importancias y las formas vienen del bosque que creció con todas las filas.";
    detailsRfGainNumbers: "Against the mean, the squared error falls by {gain}% ± {error}% (one standard error, from the rows' own gains with the forest taken as it is).", "Frente a la media, el error cuadrático baja un {gain}% ± {error}% (un error estándar, según las ganancias de las propias filas con el bosque tal como es).";
    detailsRfGainClasses: "Against always answering {guess}, the error falls by {gain} ± {error} (one standard error, from the rows' own gains with the forest taken as it is). It is right on {right}% of the rows judged, and that answer on {baseRight}%.", "Frente a responder siempre {guess}, el error baja {gain} ± {error} (un error estándar, según las ganancias de las propias filas con el bosque tal como es). Acierta en el {right}% de las filas juzgadas, y esa respuesta en el {baseRight}%.";
    detailsRfGainCost: "Against giving every row one answer, the cost falls by {gain} ± {error} (one standard error, from the rows' own gains with the forest taken as it is). It is right on {right}% of the rows judged, and always answering {guess}, the commonest, on {baseRight}%.", "Frente a dar una sola respuesta a todas las filas, el costo baja {gain} ± {error} (un error estándar, según las ganancias de las propias filas con el bosque tal como es). Acierta en el {right}% de las filas juzgadas, y responder siempre {guess}, la más común, en el {baseRight}%.";
    detailsRfNeverOut: "{count} rows were never out of bag, so they have no out-of-bag prediction and are left out of that error.", "{count} filas nunca quedaron fuera de la muestra, así que no tienen esa predicción y no entran en ese error.";
    detailsRfNeverOutOne: "1 row was never out of bag, so it has no out-of-bag prediction and is left out of that error.", "1 fila nunca quedó fuera de la muestra, así que no tiene esa predicción y no entra en ese error.";
    detailsRfPermutationNumbers: "Permutation importance: in each tree the out-of-bag rows trade a predictor's values at random, the forest's out-of-bag predictions are worked again, and the importance is the fall in R². Its standard error comes from the rows' own losses, and a predictor stands out from chance when its one-sided p-value, from Student's t on one less than the rows (or whole groups) behind it, stays below 0.025 once adjusted over all the predictors by Holm's method. A predictor past twice its standard error alone is marked perhaps: among a dozen useless ones or fewer, up to a third of the simulated forests had one there, and at most 9 in 100 after Holm's.", "Importancia por permutación: en cada árbol las filas fuera de la muestra intercambian al azar los valores de un predictor, se vuelven a calcular las predicciones del bosque fuera de la muestra, y la importancia es la caída de R². Su error estándar viene de las pérdidas de las propias filas, y un predictor sobresale del azar cuando su valor p de una cola, de la t de Student con uno menos que las filas (o grupos enteros) en que se apoya, sigue por debajo de 0.025 una vez ajustado entre todos los predictores por el método de Holm. Un predictor que solo pasa del doble de su error estándar se marca con quizá: entre una docena o menos de inútiles, hasta un tercio de los bosques simulados tuvo alguno ahí, y como mucho 9 de cada 100 tras el de Holm.";
    detailsRfPermutationClasses: "Permutation importance: in each tree the out-of-bag rows trade a predictor's values at random, the forest's out-of-bag shares are worked again, and the importance is the fall in the average margin, the share of a row's own class less the largest other share. Its standard error comes from the rows' own losses, and a predictor stands out from chance when its one-sided p-value, from Student's t on one less than the rows (or whole groups) behind it, stays below 0.025 once adjusted over all the predictors by Holm's method. A predictor past twice its standard error alone is marked perhaps: among a dozen useless ones or fewer, up to a third of the simulated forests had one there, and at most 9 in 100 after Holm's.", "Importancia por permutación: en cada árbol las filas fuera de la muestra intercambian al azar los valores de un predictor, se vuelven a calcular las partes del bosque fuera de la muestra, y la importancia es la caída del margen medio, la parte de la clase de la fila menos la mayor de las demás. Su error estándar viene de las pérdidas de las propias filas, y un predictor sobresale del azar cuando su valor p de una cola, de la t de Student con uno menos que las filas (o grupos enteros) en que se apoya, sigue por debajo de 0.025 una vez ajustado entre todos los predictores por el método de Holm. Un predictor que solo pasa del doble de su error estándar se marca con quizá: entre una docena o menos de inútiles, hasta un tercio de los bosques simulados tuvo alguno ahí, y como mucho 9 de cada 100 tras el de Holm.";
    detailsRfPitfalls: "Each measure has its trap. Correlated predictors stand in for one another, so shuffling one alone understates them both, and it asks the forest about combinations that may never occur. The fall in impurity is worked on the rows the trees learned from and favors predictors with many distinct values, so a column of noise can score well by it: trust the first when they disagree.", "Cada medida tiene su trampa. Los predictores correlacionados hacen uno el papel del otro, así que barajar uno solo subestima a los dos, y pregunta al bosque por combinaciones que quizá nunca ocurran. La caída de la impureza se calcula con las filas de las que aprendieron los árboles y favorece a los predictores con muchos valores distintos, así que una columna de ruido puede puntuar bien en ella: fíate de la primera cuando no coincidan.";
    detailsRfDependence: "Partial dependence (Friedman, 2001): the forest's mean prediction over {rows} rows with one predictor set to each value in turn. With correlated predictors it averages over combinations that may never occur, and it hides interactions, which can cancel out in the mean.", "Dependencia parcial (Friedman, 2001): la predicción media del bosque en {rows} filas con un predictor puesto en cada valor por turno. Con predictores correlacionados promedia combinaciones que quizá nunca ocurran, y oculta las interacciones, que pueden anularse en la media.";
    detailsRfSpread: "For the rows with no response, the 5th and 95th percentiles of the trees' own predictions show how far the trees disagree. That is not a prediction interval: it leaves out the scatter of the response about its mean and depends on the smallest leaf, so new values fall outside it far more often than 1 time in 10.", "Para las filas sin respuesta, los percentiles 5 y 95 de las predicciones de cada árbol muestran cuánto discrepan los árboles. No es un intervalo de predicción: deja fuera la dispersión de la respuesta alrededor de su media y depende de la hoja más pequeña, así que los valores nuevos caen fuera mucho más de 1 vez de cada 10.";
    detailsRfShares: "The shares given for the rows with no response are the trees' averages, not calibrated chances: compare them with the confusion table and the log loss before acting on them.", "Las partes dadas para las filas sin respuesta son los promedios de los árboles, no probabilidades calibradas: compáralas con la tabla de confusión y la pérdida logarítmica antes de actuar según ellas.";
    detailsRfScores: "With each class weighed N/(K·Nₖ), the shares given for the rows with no response, in the curves and among the misses are weighted ones: scores that put rows in order, not chances. Those of a rare class run far above how often it occurs.", "Con cada clase ponderada N/(K·Nₖ), las partes dadas para las filas sin respuesta, en las curvas y entre los errores son ponderadas: puntuaciones que ordenan las filas, no probabilidades. Las de una clase rara quedan muy por encima de cuántas veces ocurre.";
    detailsRfBeyond: "A forest cannot extrapolate: beyond the data its prediction stays level, so a row with a predictor outside the values it learned from is marked.", "Un bosque no puede extrapolar: más allá de los datos su predicción se queda plana, así que se marca la fila con algún predictor fuera de los valores de los que aprendió.";
    detailsRfMoves: "With {name} it is {first} at {from} and {last} at {to}, lowest at {least} ({low}) and highest at {at} ({high}).", "Con {name} es {first} en {from} y {last} en {to}, con su mínimo en {least} ({low}) y su máximo en {at} ({high}).";
    detailsRfMovesClass: "With {name} the chance of {class} is {first}% at {from} and {last}% at {to}, lowest at {least} ({low}%) and highest at {at} ({high}%).", "Con {name} la probabilidad de {class} es {first}% en {from} y {last}% en {to}, con su mínimo en {least} ({low}%) y su máximo en {at} ({high}%).";
    detailsRfMovesLevels: "With {name} it is lowest for {least} ({low}) and highest for {at} ({high}).", "Con {name} es mínima para {least} ({low}) y máxima para {at} ({high}).";
    detailsRfMovesLevelsClass: "With {name} the chance of {class} is lowest for {least} ({low}%) and highest for {at} ({high}%).", "Con {name} la probabilidad de {class} es mínima para {least} ({low}%) y máxima para {at} ({high}%).";
    detailsRfMovesScore: "With {name} the score for {class}, out of 100, is {first} at {from} and {last} at {to}, lowest at {least} ({low}) and highest at {at} ({high}).", "Con {name} la puntuación de {class}, sobre 100, es {first} en {from} y {last} en {to}, con su mínimo en {least} ({low}) y su máximo en {at} ({high}).";
    detailsRfMovesLevelsScore: "With {name} the score for {class}, out of 100, is lowest for {least} ({low}) and highest for {at} ({high}).", "Con {name} la puntuación de {class}, sobre 100, es mínima para {least} ({low}) y máxima para {at} ({high}).";
    detailsRfReference: "Breiman, Machine Learning 45, 2001, pp. 5–32; Friedman, The Annals of Statistics 29, 2001, pp. 1189–1232.", "Breiman, Machine Learning 45, 2001, pp. 5–32; Friedman, The Annals of Statistics 29, 2001, pp. 1189–1232.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn count(n: f64) -> Value {
    num("count", n)
}

fn percent(share: f64) -> Value {
    num("fixed1", 100.0 * share)
}

/// The builder's meta and the engine's output, read together.
pub struct Forest<'a> {
    pub meta: &'a Value,
    pub value: &'a Value,
    /// The response's classes; none for a number.
    pub classes: Option<&'a [Value]>,
    pub names: &'a [Value],
    /// Each predictor's levels; null for a number.
    pub levels: &'a [Value],
}

impl<'a> Forest<'a> {
    /// None when the two do not belong together.
    pub fn new(meta: &'a Value, value: &'a Value) -> Option<Self> {
        let names = meta["names"].as_array()?.as_slice();
        let levels = meta["levels"].as_array()?.as_slice();
        let classes = meta["classes"].as_array().map(Vec::as_slice);
        let importance = value["importance"].as_array()?;
        let whole = names.len() == importance.len()
            && names.len() == levels.len()
            && value["judged"].is_object()
            && value["simple"].is_object()
            && value["own"].is_object()
            && value["outOfBag"].is_object()
            && classes.is_none_or(|classes| {
                value["confusion"].as_array().is_some_and(|counts| counts.len() == classes.len() * classes.len())
                    && value["classRows"].as_array().is_some_and(|counts| counts.len() == classes.len())
            });
        whole.then_some(Forest { meta, value, classes, names, levels })
    }

    pub fn response(&self) -> Value {
        self.meta["response"].clone()
    }

    pub fn class(&self, k: usize) -> Value {
        self.classes.and_then(|classes| classes.get(k)).cloned().unwrap_or_else(|| p("plainEmpty"))
    }

    pub fn weighted(&self) -> bool {
        self.classes.is_some() && self.meta["prior"] == "equal"
    }

    /// "oob", "folds" or "held".
    pub fn validation(&self) -> &str {
        self.meta["validation"].as_str().unwrap_or("oob")
    }

    pub fn event(&self) -> Option<usize> {
        self.meta["event"].as_u64().map(|k| k as usize)
    }

    /// The simplest guess: the commonest class, or the mean.
    pub fn guess(&self) -> Value {
        match self.classes {
            Some(_) => self.class(self.value["guess"].as_u64().unwrap_or(0) as usize),
            None => num("sig4", f(&self.value["guess"])),
        }
    }

    pub fn useful(&self, j: usize) -> bool {
        self.value["importance"][j]["useful"] == true
    }

    /// Whether a predictor's loss passes twice its standard error, though not once every predictor is weighed.
    pub fn perhaps(&self, j: usize) -> bool {
        !self.useful(j) && self.value["importance"][j]["alone"] == true
    }

    /// How many of the rows judged were of class `k`, and how many of them the forest says are.
    fn caught(&self, k: usize) -> (f64, f64) {
        let classes = self.classes.map_or(0, <[Value]>::len);
        let count = |j: usize| f(&self.value["confusion"][k * classes + j]);
        ((0..classes).map(count).sum(), count(k))
    }

    /// The commonest class of the rows judged, the guess when it is as common, and how many they are.
    pub fn commonest(&self) -> (usize, f64) {
        let rows: Vec<f64> = (0..self.classes.map_or(0, <[Value]>::len)).map(|k| self.caught(k).0).collect();
        let first = self.value["guess"].as_u64().map_or(0, |k| k as usize).min(rows.len().saturating_sub(1));
        let most = (0..rows.len()).fold(first, |best, k| if rows[k] > rows[best] { k } else { best });
        (most, rows[most])
    }

    /// The fewest rows in a leaf for counting each class the same to change what a forest catches.
    fn wide_leaf(&self) -> f64 {
        (f(&self.value["n"]) / 20.0).ceil().max(5.0)
    }

    pub fn importance(&self, j: usize) -> f64 {
        f(&self.value["importance"][j]["value"])
    }

    /// The predictors, the most important first.
    pub fn ranked(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.names.len()).collect();
        order.sort_by(|&a, &b| self.importance(b).total_cmp(&self.importance(a)).then(a.cmp(&b)));
        order
    }

    /// The gain over the simplest guess and its standard error.
    pub fn gain(&self) -> (f64, f64) {
        (f(&self.value["gain"]["value"]), self.value["gain"]["error"].as_f64().unwrap_or(0.0))
    }

    /// No better than the simplest guess.
    pub fn poor(&self) -> bool {
        let gain = self.gain().0;
        gain.is_nan() || gain <= 0.0
    }

    /// Better, but by less than twice the gain's standard error.
    pub fn unsure(&self) -> bool {
        let (gain, error) = self.gain();
        !self.poor() && gain < 2.0 * error
    }

    /// Whether the forest ranks an event's rows above the others though its verdicts are no better
    /// than the guess: an ROC area past 0.6, and past 0.5 by twice Hanley and McNeil's standard error.
    pub fn ranks(&self) -> Option<(usize, f64)> {
        let event = self.event()?;
        let area = self.value["judged"]["area"].as_f64()?;
        let rows = |k: usize| (0..2).map(|j| f(&self.value["confusion"][2 * k + j])).sum::<f64>();
        let (own, other) = (rows(event), rows(1 - event));
        let (q1, q2) = (area / (2.0 - area), 2.0 * area * area / (1.0 + area));
        let error =
            ((area * (1.0 - area) + (own - 1.0) * (q1 - area * area) + (other - 1.0) * (q2 - area * area)) / (own * other)).max(0.0).sqrt();
        (area > 0.6 && area - 2.0 * error > 0.5).then_some((event, area))
    }

    /// The names of the predictors a new row lies beyond, if any.
    pub fn beyond(&self, row: &Value) -> Option<Value> {
        let past: Vec<Value> = row["beyond"].as_array()?.iter().filter_map(|j| self.names.get(j.as_u64()? as usize)).cloned().collect();
        (!past.is_empty()).then(|| list(past))
    }

    pub fn predictions(&self) -> &'a [Value] {
        self.value["predictions"].as_array().map_or(&[], Vec::as_slice)
    }

    /// Whether the error at half the trees was still well above the last.
    fn still_falling(&self) -> bool {
        let curve = &self.value["curve"];
        let (Some(trees), Some(errors)) = (curve["trees"].as_array(), curve["errors"].as_array()) else { return false };
        let last = errors.last().map_or(f64::NAN, f);
        let half = trees.iter().zip(errors).rfind(|(t, _)| 2.0 * f(t) <= f(&self.value["trees"])).map(|(_, e)| f(e));
        match half {
            // A few rows that change sides are luck: with classes, more must than their count's own scatter.
            Some(half) => {
                let luck = if self.classes.is_some() { (last / f(&self.value["outOfBag"]["n"])).sqrt() } else { 0.0 };
                half - last > (STILL_FALLING * last).max(luck) && last > 0.0
            }
            // Too few trees to have a half.
            None => f(&self.value["trees"]) < 10.0,
        }
    }
}

/// How the prediction moves with the predictor of a dependence, in a sentence of In plain words or, with
/// `details`, of The details.
fn shape(forest: &Forest, dependence: &Value, details: bool) -> Option<Value> {
    let j = dependence["predictor"].as_u64()? as usize;
    let lines: Vec<Vec<f64>> =
        dependence["lines"].as_array()?.iter().map(|line| line.as_array().map(|v| v.iter().map(f).collect())).collect::<Option<_>>()?;
    let span = |line: &[f64]| line.iter().copied().fold(f64::NEG_INFINITY, f64::max) - line.iter().copied().fold(f64::INFINITY, f64::min);
    // The event's chance, the number, or the class whose chance moves most.
    let k = match forest.classes {
        None => 0,
        Some(_) => forest
            .event()
            .unwrap_or_else(|| (0..lines.len()).fold(0, |best, k| if span(&lines[k]) > span(&lines[best]) + 1e-9 { k } else { best })),
    };
    let line = lines.get(k)?;
    let at = dependence["at"].as_array()?;
    if line.len() < 2 || line.len() != at.len() || line.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let first_of = |better: fn(f64, f64) -> bool| (1..line.len()).fold(0, |best, i| if better(line[i], line[best]) { i } else { best });
    let (top, bottom) = (first_of(|a, b| a > b), first_of(|a, b| a < b));
    let step = span(line);
    if step <= 0.0 {
        return None;
    }
    let place = |i: usize| match forest.levels[j].as_array() {
        Some(levels) => levels.get(at[i].as_u64().unwrap_or(0) as usize).cloned().unwrap_or_else(|| p("plainEmpty")),
        None => num("sig4", f(&at[i])),
    };
    let shown = |v: f64| if forest.classes.is_some() { num("fixed0", 100.0 * v) } else { num("sig4", v) };
    // One way, for all a forest's own wiggles, so that a step whose sides waver is a rise or a fall and
    // not a peak: the most it goes back is under two fifths of its span, its two ends aside, which rest on
    // the fewest rows. Of 60 simulated steps 58 read so, and of 60 true peaks none.
    let inner = if line.len() >= 10 { &line[1..line.len() - 1] } else { &line[..] };
    let one_way = |sign: f64| {
        let (mut top, mut back) = (f64::NEG_INFINITY, 0.0_f64);
        for v in inner {
            top = top.max(sign * v);
            back = back.max(top - sign * v);
        }
        back < 0.4 * span(inner) && sign * line[line.len() - 1] > sign * line[0]
    };
    let kind = if forest.levels[j].is_array() {
        "Levels"
    } else if one_way(1.0) {
        "Rises"
    } else if one_way(-1.0) {
        "Falls"
    } else {
        "Peaks"
    };
    let suffix = match (forest.classes.is_some(), forest.weighted()) {
        (false, _) => "",
        (true, false) => "Class",
        (true, true) => "Score",
    };
    let mut values = vec![("name", forest.names[j].clone())];
    values.push(if forest.classes.is_some() { ("class", forest.class(k)) } else { ("response", forest.response()) });
    if details {
        let kind = if kind == "Levels" { kind } else { "" };
        values.extend([("at", place(top)), ("least", place(bottom)), ("low", shown(line[bottom])), ("high", shown(line[top]))]);
        values.extend([
            ("from", place(0)),
            ("to", place(line.len() - 1)),
            ("first", shown(line[0])),
            ("last", shown(line[line.len() - 1])),
        ]);
        return Some(m(&format!("detailsRfMoves{kind}{suffix}"), &values));
    }
    if matches!(kind, "Rises" | "Falls") {
        let (first, last) = (line[0], line[line.len() - 1]);
        values.extend([
            ("from", place(0)),
            ("to", place(line.len() - 1)),
            ("low", shown(first.min(last))),
            ("high", shown(first.max(last))),
        ]);
    } else {
        values.extend([("at", place(top)), ("least", place(bottom)), ("low", shown(line[bottom])), ("high", shown(line[top]))]);
    }
    Some(m(&format!("plainRf{kind}{suffix}"), &values))
}

/// How many rows a "one" or "many" message counts, if any.
fn counted(n: &Value, one: &str, many: &str) -> Option<Value> {
    match n.as_u64().unwrap_or(0) {
        0 => None,
        1 => Some(p(one)),
        n => Some(m(many, &[("count", count(n as f64))])),
    }
}

/// The readings of a random forest.
pub fn forest_readings(forest: &Forest) -> Vec<Value> {
    let (judged, simple) = (&forest.value["judged"], &forest.value["simple"]);
    let n = f(&judged["n"]);
    let mut out = vec![if forest.classes.is_some() {
        let (common, rows) = forest.commonest();
        let (wrong, base) = (f(&judged["wrong"]), n - rows);
        m(
            "rfReadClasses",
            &[
                ("wrong", count(wrong)),
                ("n", count(n)),
                ("percent", percent(wrong / n)),
                ("guess", forest.class(common)),
                ("base", count(base)),
                ("basePercent", percent(base / n)),
            ],
        )
    } else {
        let r2 = percent(f(&judged["r2"]));
        let (rmse, mae) = (|of: &Value| num("sig5", f(&of["rmse"])), |of: &Value| num("sig3", f(&of["mae"])));
        m("rfReadNumbers", &[("r2", r2), ("rmse", rmse(judged)), ("mae", mae(judged)), ("base", rmse(simple)), ("baseMae", mae(simple))])
    }];
    if forest.poor() {
        out.push(p("rfReadNoBetter"));
    } else if forest.unsure() {
        out.push(p("rfReadUnsure"));
    }
    let useful: Vec<Value> =
        forest.ranked().into_iter().filter(|&j| forest.useful(j)).take(MOST_NAMES).map(|j| forest.names[j].clone()).collect();
    out.push(if useful.is_empty() { p("rfReadNone") } else { m("rfReadMost", &[("names", list(useful))]) });
    for row in forest.predictions().iter().take(MOST_ROWS) {
        let at = ("row", count(f(&row["row"]) + 1.0));
        let shown = |key: &str| num("sig4", f(&row[key]));
        out.push(match forest.classes {
            Some(_) => m("rfReadNew", &[at, ("value", forest.class(row["predicted"].as_u64().unwrap_or(0) as usize))]),
            None => m("rfReadNewMean", &[at, ("value", shown("predicted")), ("low", shown("low")), ("high", shown("high"))]),
        });
    }
    out.extend(counted(&forest.value["left"], "rfReadLeftOne", "rfReadLeft"));
    out
}

/// In plain words of a random forest.
pub fn forest_plain(forest: &Forest) -> Vec<Value> {
    let value = forest.value;
    let (judged, simple) = (&value["judged"], &value["simple"]);
    let n = f(&judged["n"]);
    let response = || ("response", forest.response());
    let guess = || ("guess", forest.guess());
    let weak = forest.poor() || forest.unsure();
    let ranks = (weak && !forest.weighted()).then(|| forest.ranks()).flatten();
    let mut out = Vec::new();

    // A forest no better than a guess is said first.
    if let Some((event, area)) = ranks {
        let said = m("plainRfNoVerdict", &[guess(), ("event", forest.class(event)), ("area", num("fixed0", 100.0 * area))]);
        out.push(join(vec![said, m("plainRfNoVerdictLeaf", &[("leaf", count(forest.wide_leaf()))])]));
    } else if forest.poor() {
        out.push(if forest.weighted() { m("plainRfNoBetterCost", &[response()]) } else { m("plainRfNoBetter", &[guess(), response()]) });
    } else if forest.unsure() {
        out.push(if forest.weighted() { p("plainRfUnsureCost") } else { m("plainRfUnsure", &[guess()]) });
    }

    let trees = ("trees", count(f(&value["trees"])));
    let rows = ("n", count(f(&value["n"])));
    out.push(join(vec![
        p("plainRfIntro"),
        if forest.names.len() <= MOST_NAMES {
            m("plainRfData", &[trees, rows, response(), ("names", list(forest.names.to_vec()))])
        } else {
            m("plainRfDataMany", &[trees, rows, response(), ("count", count(forest.names.len() as f64))])
        },
    ]));

    // How well it does.
    let mut score = vec![match forest.validation() {
        "folds" => m("plainRfTestFolds", &[("folds", count(f(&forest.meta["folds"])))]),
        "held" => m("plainRfTestHeld", &[("n", count(n))]),
        _ => m("plainRfTestOut", &[("percent", num("fixed0", 100.0 * f(&value["outShare"])))]),
    }];
    if forest.classes.is_some() {
        let (common, base) = forest.commonest();
        let right = n - f(&judged["wrong"]);
        let always = ("guess", forest.class(common));
        score.push(m(
            "plainRfRight",
            &[
                ("right", count(right)),
                ("n", count(n)),
                ("percent", percent(right / n)),
                always.clone(),
                ("base", count(base)),
                ("basePercent", percent(base / n)),
            ],
        ));
        if forest.weighted() {
            score.push(p("plainRfWeighed"));
        }
        let k = forest.classes.map_or(0, <[Value]>::len);
        // The rarest class, which that answer misses altogether.
        let rarest = (0..k).fold(0, |best, j| if forest.caught(j).0 < forest.caught(best).0 { j } else { best });
        let (rows, caught) = forest.caught(rarest);
        if rows > 1.0 && rows < base {
            score.push(m("plainRfCaught", &[("n", count(rows)), ("class", forest.class(rarest)), ("caught", count(caught)), always]));
            let leaf = f(&value["minLeaf"]);
            if forest.weighted() && leaf < 5.0 && 2.0 * caught < rows {
                let own = match leaf {
                    1.0 => p("plainRfOneRow"),
                    _ => m("plainRfManyRows", &[("count", count(leaf))]),
                };
                score.push(m("plainRfSmallLeaf", &[("own", own), ("leaf", count(forest.wide_leaf()))]));
            }
        }
        let worst = (0..k * k)
            .filter(|at| at / k != at % k)
            .max_by(|&a, &b| f(&value["confusion"][a]).total_cmp(&f(&value["confusion"][b])).then(b.cmp(&a)));
        if let Some(at) = worst.filter(|&at| k > 2 && f(&value["confusion"][at]) > 1.0) {
            let times = count(f(&value["confusion"][at]));
            score.push(m("plainRfMissed", &[("actual", forest.class(at / k)), ("said", forest.class(at % k)), ("count", times)]));
        }
    } else {
        let mae = |of: &Value| num("sig3", f(&of["mae"]));
        score.push(m("plainRfOff", &[response(), ("mae", mae(judged)), guess(), ("base", mae(simple))]));
        if let Some(r2) = judged["r2"].as_f64().filter(|r2| *r2 > 0.0) {
            score.push(m("plainRfAccount", &[("r2", num("fixed0", 100.0 * r2))]));
        }
    }
    score.push(p("plainRfOwn"));
    out.push(join(score));

    // What it goes by: nothing to tell when the forest itself is no use.
    let useful: Vec<usize> = forest.ranked().into_iter().filter(|&j| forest.useful(j)).collect();
    if !forest.poor() || ranks.is_some() {
        let mut told = vec![p("plainRfMostHow")];
        if forest.names.len() == 1 && useful.len() == 1 {
            told.clear();
        } else if let Some((&first, others)) = useful.split_first() {
            let name = ("name", forest.names[first].clone());
            told.push(match others.len() {
                0 => m("plainRfMost", &[name]),
                1..=MOST_NAMES => m("plainRfMostThen", &[name, ("names", list(others.iter().map(|&j| forest.names[j].clone()).collect()))]),
                more => m("plainRfMostMany", &[name, ("count", count(more as f64))]),
            });
            let named = |of: &dyn Fn(usize) -> bool| -> Vec<Value> {
                forest.ranked().into_iter().filter(|&j| of(j)).map(|j| forest.names[j].clone()).collect()
            };
            let perhaps = named(&|j| forest.perhaps(j));
            if (1..=MOST_NAMES).contains(&perhaps.len()) {
                told.push(m("plainRfMaybe", &[("names", list(perhaps))]));
            }
            let useless: Vec<Value> =
                (0..forest.names.len()).filter(|&j| !forest.useful(j) && !forest.perhaps(j)).map(|j| forest.names[j].clone()).collect();
            if useless.len() > MOST_NAMES {
                told.push(m("plainRfUselessMany", &[("count", count(useless.len() as f64))]));
            } else if !useless.is_empty() {
                told.push(m("plainRfUseless", &[("names", list(useless))]));
            }
        } else {
            told.push(p("plainRfNoneMatters"));
        }
        let shapes: Vec<Value> =
            value["dependence"].as_array().into_iter().flatten().take(2).filter_map(|own| shape(forest, own, false)).collect();
        let scored = forest.weighted() && !shapes.is_empty();
        told.extend(shapes);
        told.extend(scored.then(|| p("plainRfScores")));
        told.push(m("plainRfCause", &[response()]));
        out.push(join(told));
    }

    // The rows with no response.
    let new = forest.predictions();
    if !new.is_empty() && forest.poor() && ranks.is_none() {
        out.push(p("plainRfNewPoor"));
    } else if !new.is_empty() {
        let mut told = Vec::new();
        for row in new.iter().take(MOST_ROWS) {
            let at = ("row", count(f(&row["row"]) + 1.0));
            if forest.classes.is_some() {
                let k = row["predicted"].as_u64().unwrap_or(0) as usize;
                let share = f(&row["shares"][k]);
                let key = match (share < 0.6, forest.weighted()) {
                    (true, false) => "plainRfNewClose",
                    (false, false) => "plainRfNewClass",
                    (true, true) => "plainRfNewCloseScore",
                    (false, true) => "plainRfNewScore",
                };
                told.push(m(key, &[at, ("class", forest.class(k)), ("share", num("fixed0", 100.0 * share))]));
            } else {
                let shown = |key: &str| num("sig4", f(&row[key]));
                told.push(m("plainRfNewMean", &[at, ("mean", shown("predicted")), ("low", shown("low")), ("high", shown("high"))]));
            }
            told.extend(forest.beyond(row).map(|names| m("plainRfNewBeyond", &[("names", names)])));
        }
        // Said once, with the shapes when there are any.
        if forest.weighted() && value["dependence"].as_array().is_none_or(Vec::is_empty) {
            told.push(p("plainRfScores"));
        }
        if forest.classes.is_none() {
            told.push(m("plainRfNewSpread", &[("mae", num("sig3", f(&judged["mae"])))]));
        }
        if new.len() > MOST_ROWS {
            told.push(m("plainRfNewMore", &[("count", count((new.len() - MOST_ROWS) as f64))]));
        }
        out.push(join(told));
    }

    // What to mind about the data and the settings.
    let mut mind = Vec::new();
    if f(&value["n"]) < 50.0 {
        mind.push(m("plainRfFew", &[("n", count(f(&value["n"])))]));
    }
    if forest.still_falling() {
        mind.push(p("plainRfMoreTrees"));
    }
    mind.extend(counted(&value["neverOut"], "plainRfNeverOutOne", "plainRfNeverOut"));
    mind.extend(counted(&value["left"], "plainRfLeftOutOne", "plainRfLeftOut"));
    if !mind.is_empty() {
        out.push(join(mind));
    }
    out.push(m(if forest.poor() && ranks.is_none() { "plainRfNextNone" } else { "plainRfNext" }, &[response()]));
    out
}

/// The details of a random forest.
pub fn forest_details(forest: &Forest) -> Vec<Value> {
    let value = forest.value;
    let own = |key: &str| count(f(&value[key]));
    let mut values =
        vec![("trees", own("trees")), ("n", own("n")), ("p", own("predictors")), ("tries", own("tries")), ("leaf", own("minLeaf"))];
    let mut method = vec![match forest.classes {
        Some(classes) => {
            values.push(("k", count(classes.len() as f64)));
            m("detailsRfClasses", &values)
        }
        None => m("detailsRfNumbers", &values),
    }];
    method.push(p(if forest.classes.is_some() { "detailsRfTriesClasses" } else { "detailsRfTriesNumbers" }));
    if forest.weighted() {
        method.push(p("detailsRfEqual"));
    }
    method.push(m(
        "detailsRfSize",
        &[("leaves", num("fixed1", f(&value["leaves"]))), ("depth", own("depth")), ("seed", count(f(&forest.meta["seed"])))],
    ));
    if value["groups"].is_number() {
        method.push(m("detailsRfGroups", &[("name", forest.meta["group"].clone()), ("units", own("groups"))]));
    }
    let mut out = vec![join(method)];

    let bag = &value["outOfBag"];
    let share = ("share", num("fixed1", 100.0 * f(&value["outShare"])));
    let mut score = Vec::new();
    if forest.classes.is_some() {
        let error = |v: &Value| num("fixed4", f(v));
        score.push(m(
            "detailsRfOutClasses",
            &[
                share,
                ("wrong", count(f(&bag["wrong"]))),
                ("n", count(f(&bag["n"]))),
                ("error", error(&bag["error"])),
                ("loss", error(&bag["logLoss"])),
                ("alone", error(&value["alone"])),
                ("own", error(&value["own"]["error"])),
            ],
        ));
    } else {
        let size = |v: &Value| num("sig5", f(v));
        score.push(m(
            "detailsRfOutNumbers",
            &[
                share,
                ("rmse", size(&bag["rmse"])),
                ("r2", percent(f(&bag["r2"]))),
                ("alone", size(&value["alone"])),
                ("own", size(&value["own"]["rmse"])),
            ],
        ));
    }
    score.extend(counted(&value["neverOut"], "detailsRfNeverOutOne", "detailsRfNeverOut"));
    match forest.validation() {
        "folds" => score.push(m(
            if forest.classes.is_some() && !value["groups"].is_number() { "detailsRfFoldsClasses" } else { "detailsRfFolds" },
            &[("folds", count(f(&forest.meta["folds"])))],
        )),
        "held" => score.push(m("detailsRfHeld", &[("n", count(f(&value["judged"]["n"])))])),
        _ => {}
    }
    if value["gain"]["error"].is_number() {
        let (gain, error) = forest.gain();
        score.push(if forest.classes.is_some() {
            let n = f(&value["judged"]["n"]);
            let (common, rows) = forest.commonest();
            m(
                if forest.weighted() { "detailsRfGainCost" } else { "detailsRfGainClasses" },
                &[
                    ("guess", forest.class(common)),
                    ("gain", num("fixed4", gain)),
                    ("error", num("fixed4", error)),
                    ("right", percent(1.0 - f(&value["judged"]["wrong"]) / n)),
                    ("baseRight", percent(rows / n)),
                ],
            )
        } else {
            m("detailsRfGainNumbers", &[("gain", percent(gain)), ("error", percent(error))])
        });
    }
    out.push(join(score));

    out.push(join(vec![
        p(if forest.classes.is_some() { "detailsRfPermutationClasses" } else { "detailsRfPermutationNumbers" }),
        p("detailsRfPitfalls"),
    ]));
    if value["dependence"].as_array().is_some_and(|own| !own.is_empty()) {
        let mut told = vec![m("detailsRfDependence", &[("rows", own("averaged"))])];
        told.extend(value["dependence"].as_array().into_iter().flatten().filter_map(|own| shape(forest, own, true)));
        out.push(join(told));
    }
    let mut shares = Vec::new();
    if forest.weighted() {
        shares.push(p("detailsRfScores"));
    }
    if !forest.predictions().is_empty() {
        if !forest.weighted() {
            shares.push(p(if forest.classes.is_some() { "detailsRfShares" } else { "detailsRfSpread" }));
        }
        shares.push(p("detailsRfBeyond"));
    }
    if !shares.is_empty() {
        out.push(join(shares));
    }
    out.push(p("detailsRfReference"));
    out
}
