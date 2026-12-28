//! In plain words and The details for the decision tree (P12), with the words of its tables, its
//! outline, its graphs and its readings, and the tree's rules as sentences.

use serde_json::{Value, json};

use super::{join, list, m, num, p};

/// The most predictors, new rows and leaves In plain words names one by one.
const MOST_NAMES: usize = 6;
const MOST_ROWS: usize = 6;
const MOST_LEAVES: usize = 4;
/// The levels the outline names before it counts the rest.
const MOST_LEVELS: usize = 4;
/// The most digits a split point is shown with, when that many tell its two sides apart.
const DIGITS: usize = 6;
/// The leaves past which a tree stops being a picture a person can use.
const LARGE: usize = 12;

words! {
    // Tables.
    treAccuracy: "How well the tree predicts", "Qué tan bien predice el árbol";
    treJudgedOn: "Judged on", "Juzgado con";
    treOnOthers: "Rows it had not seen", "Filas que no había visto";
    treOnOwn: "The rows it learned from", "Las filas de las que aprendió";
    treOnCommonest: "Always answering {class}, on the first line's rows", "Responder siempre {class}, con las filas de la primera línea";
    treRows: "Rows", "Filas";
    treWrong: "Wrong", "Erradas";
    trePercentWrong: "% wrong", "% erradas";
    treCost: "Cost of the misses", "Costo de los errores";
    treLogLoss: "Log loss", "Pérdida logarítmica";
    treArea: "ROC area", "Área ROC";
    treR2: "R² (%)", "R² (%)";
    treR2Word: "R²", "R²";
    treRmse: "RMSE", "RMSE";
    treMae: "Mean absolute error", "Error absoluto medio";
    treConfusionOthers: "What it said of each class's rows, on rows it had not seen", "Qué dijo de las filas de cada clase, con filas que no había visto";
    treConfusionOwn: "What it said of each class's rows, on the rows it learned from", "Qué dijo de las filas de cada clase, con las filas de las que aprendió";
    treActual: "Actual class", "Clase real";
    trePredicted: "Said {class}", "Dijo {class}";
    trePercentRight: "% right", "% acertadas";
    treLeaves: "The leaves, each a rule", "Las hojas, cada una una regla";
    treLeaf: "Leaf", "Hoja";
    treRule: "When", "Cuando";
    trePrediction: "Prediction", "Predicción";
    treShare: "Share of the leaf (%)", "Parte de la hoja (%)";
    treSd: "SD of its rows", "Desv. est. de sus filas";
    treImportance: "What the tree asks about most", "Por qué pregunta más el árbol";
    trePredictor: "Predictor", "Predictor";
    treImportanceShare: "Importance (%)", "Importancia (%)";
    treImportanceName: "Importance", "Importancia";
    treSizes: "The sizes of tree compared", "Los tamaños de árbol comparados";
    treSizesFrom: "The {shown} smallest of the {all} sizes of tree compared", "Los {shown} tamaños de árbol más pequeños de los {all} comparados";
    treLeafCount: "Leaves", "Hojas";
    trePrice: "Price of a leaf", "Precio de una hoja";
    treOwnError: "Error on its own rows", "Error con sus propias filas";
    treCrossError: "Cross-validated error", "Error por validación cruzada";
    treHeldError: "Error on the rows held out", "Error con las filas apartadas";
    treErrorSe: "Standard error", "Error estándar";
    treMark: "Note", "Nota";
    treMarkBoth: "chosen, and the least error", "elegido, y el menor error";
    treMarkChosen: "chosen", "elegido";
    treMarkLeast: "least error", "menor error";
    treRow: "Row", "Fila";
    trePredictions: "Rows with no response, predicted", "Filas sin respuesta, con su predicción";
    trePredictionsFirst: "The first {shown} of {all} rows with no response, predicted", "Las primeras {shown} de {all} filas sin respuesta, con su predicción";
    treNote: "Note", "Nota";
    treBeyond: "beyond the data: {names}", "más allá de los datos: {names}";

    // The rules.
    treAll: "All rows", "Todas las filas";
    treAnyRow: "any row", "cualquier fila";
    treAtMost: "{name} is at most {at}", "{name} es como mucho {at}";
    treAbove: "{name} is above {at}", "{name} es mayor que {at}";
    treBetween: "{name} is above {low} and at most {high}", "{name} es mayor que {low} y como mucho {high}";
    treIs: "{name} is {levels}", "{name} es {levels}";
    treOneOf: "{name} is one of {levels}", "{name} es uno de {levels}";
    treMissing: "{name} is not recorded", "falta el dato de {name}";
    treRecorded: "{name} is recorded", "hay dato de {name}";
    treOrMissing: "{test} (or not recorded)", "{test} (o falta el dato)";
    treShortAtMost: "{name} ≤ {at}", "{name} ≤ {at}";
    treShortAbove: "{name} > {at}", "{name} > {at}";
    treShortIs: "{name}: {levels}", "{name}: {levels}";
    treShortMore: "{name}: {levels} and {more} more", "{name}: {levels} y {more} más";
    treShortOr: "{test} or none", "{test} o sin dato";
    treNodeClass: "{n} rows: {class}, {share}%", "{n} filas: {class}, {share}%";
    treNodeClassOne: "1 row: {class}, {share}%", "1 fila: {class}, {share}%";
    treNodeCounts: "{n} rows: {class}, {count} of them", "{n} filas: {class}, {count} de ellas";
    treNodeMean: "{n} rows: mean {mean}", "{n} filas: media {mean}";
    treNodeMeanOne: "1 row: mean {mean}", "1 fila: media {mean}";
    treNodeFolded: "+ {leaves} leaves", "+ {leaves} hojas";

    // Graphs.
    treTitle: "Decision tree for {response}", "Árbol de decisión para {response}";
    treKeyClasses: "Read it from the top: each row is the answer that leads to it from the row it hangs from. A square is a leaf, where the asking ends; the bar shows the share of each class among its rows.", "Léelo desde arriba: cada renglón es la respuesta que lleva a él desde el renglón del que cuelga. Un cuadrado es una hoja, donde acaban las preguntas; la barra muestra la parte de cada clase entre sus filas.";
    treKeyNumbers: "Read it from the top: each row is the answer that leads to it from the row it hangs from. A square is a leaf, where the asking ends; the dot shows where its mean lies between the lowest and the highest drawn.", "Léelo desde arriba: cada renglón es la respuesta que lleva a él desde el renglón del que cuelga. Un cuadrado es una hoja, donde acaban las preguntas; el punto muestra dónde queda su media entre la más baja y la más alta dibujadas.";
    treKeyClassesFolded: "Read it from the top: each row is the answer that leads to it from the row it hangs from, and the bar shows the share of each class among its rows. A square is a leaf. The {leaves} branches that tell most are drawn; the table lists all {all} leaves.", "Léelo desde arriba: cada renglón es la respuesta que lleva a él desde el renglón del que cuelga, y la barra muestra la parte de cada clase entre sus filas. Un cuadrado es una hoja. Se dibujan las {leaves} ramas que más dicen; la tabla da las {all} hojas.";
    treKeyNumbersFolded: "Read it from the top: each row is the answer that leads to it from the row it hangs from, and the dot shows where its mean lies between the lowest and the highest drawn. A square is a leaf. The {leaves} branches that tell most are drawn; the table lists all {all} leaves.", "Léelo desde arriba: cada renglón es la respuesta que lleva a él desde el renglón del que cuelga, y el punto muestra dónde queda su media entre la más baja y la más alta dibujadas. Un cuadrado es una hoja. Se dibujan las {leaves} ramas que más dicen; la tabla da las {all} hojas.";
    treSizeTitle: "Error against the size of the tree", "Error según el tamaño del árbol";
    treSizeAxis: "Leaves", "Hojas";
    treErrorAxisNumbers: "Error, as a share of guessing the mean's", "Error, como parte del de adivinar la media";
    treErrorAxisClasses: "Share of the rows wrong", "Parte de las filas erradas";
    treErrorAxisCost: "Cost of the misses", "Costo de los errores";
    treLineCross: "Cross-validated", "Validación cruzada";
    treLineHeld: "On the rows held out", "Con las filas apartadas";
    treLineOwn: "On its own rows", "Con sus propias filas";
    treLimitName: "Least + 1 SE", "Menor + 1 EE";
    treSizeKey: "The error on its own rows only falls as a tree grows; on rows it has not seen it falls and then rises again. The point is the size chosen, {leaves} leaves.", "El error con sus propias filas solo baja cuando el árbol crece; con filas que no ha visto baja y luego vuelve a subir. El punto es el tamaño elegido, {leaves} hojas.";
    treRocTitle: "ROC curve", "Curva ROC";
    treRocX: "False alarms: the others called {event}", "Falsas alarmas: las demás llamadas {event}";
    treRocY: "Caught: the {event} called {event}", "Detectadas: las {event} llamadas {event}";
    treRocTree: "The tree", "El árbol";
    treRocLuck: "Guessing", "Al azar";
    treRocKey: "Each bend is a stricter or looser cutoff on the share of {event} in a row's leaf. The area under the curve is {area}: 1 would tell every pair apart, 0.5 is guessing.", "Cada quiebre es un corte más o menos estricto en la parte de {event} en la hoja de la fila. El área bajo la curva es {area}: 1 distinguiría todos los pares, 0.5 es adivinar.";
    treFitTitle: "Prediction against value, on rows the tree had not seen", "Predicción frente al valor, con filas que el árbol no había visto";
    treFitOwnTitle: "Prediction against value, on the rows the tree learned from", "Predicción frente al valor, con las filas de las que aprendió el árbol";
    treFitX: "{response}", "{response}";
    treFitY: "Predicted {response}", "{response}, predicción";
    treFitRows: "Rows", "Filas";
    treFitKey: "Each point is a row; on the dashed line the prediction is exact. The points lie in levels, since a tree gives every row of a leaf the same prediction.", "Cada punto es una fila; en la línea discontinua la predicción es exacta. Los puntos quedan en niveles, porque el árbol da la misma predicción a todas las filas de una hoja.";

    // Glossary.
    treLeafWord: "Leaf", "Hoja";
    trePriceWord: "Price of a leaf", "Precio de una hoja";
    treCrossWord: "Cross-validated error", "Error por validación cruzada";
    treHeldWord: "Rows held out", "Filas apartadas";
    glossaryTreLeaf: "an end of the tree, where no more is asked: every row that reaches it gets the same prediction.", "un extremo del árbol, donde ya no se pregunta más: todas las filas que llegan a ella reciben la misma predicción.";
    glossaryTrePrice: "the complexity parameter: how much error a tree must save for each leaf it adds. At a higher price only the questions that earn it stay, so the tree is smaller.", "el parámetro de complejidad: cuánto error debe ahorrar un árbol por cada hoja que añade. A un precio más alto solo quedan las preguntas que lo valen, así que el árbol es más pequeño.";
    glossaryTreCross: "the rows are dealt into parts, each part is predicted by trees grown on the others, and the errors are put together: how the tree does on rows it has not seen.", "las filas se reparten en partes, cada parte se predice con árboles que crecieron con las demás, y se juntan los errores: cómo le va al árbol con filas que no ha visto.";
    glossaryTreHeld: "rows drawn at random and set aside before the tree grew and its size was chosen, used only to judge it.", "filas elegidas al azar y apartadas antes de que creciera el árbol y se eligiera su tamaño, usadas solo para juzgarlo.";
    glossaryTreLogLoss: "the average of −ln of the chance the tree gave to what turned out to be the class: 0 is perfect, and a sure prediction that is wrong costs most.", "el promedio de −ln de la probabilidad que el árbol dio a la que resultó ser la clase: 0 es perfecto, y una predicción segura y errada es la que más cuesta.";
    glossaryTreArea: "the chance that a row of the second class, taken at random, gets a higher chance of it than a row of the first: 0.5 is guessing, 1 is perfect.", "la probabilidad de que una fila de la segunda clase, tomada al azar, reciba más probabilidad de ella que una de la primera: 0.5 es adivinar, 1 es perfecto.";
    glossaryTreR2: "the share of the response's scatter the predictions account for. On rows held back it can fall below 0, worse than guessing the mean.", "la parte de la dispersión de la respuesta que explican las predicciones. Con filas apartadas puede bajar de 0, peor que adivinar la media.";
    glossaryTreRmse: "the root mean squared error, the typical size of a miss with large misses counting more, in the response's units.", "la raíz del error cuadrático medio, el tamaño típico de un error, donde los grandes cuentan más, en las unidades de la respuesta.";
    glossaryTreMae: "the average size of a miss, in the response's units.", "el tamaño promedio de un error, en las unidades de la respuesta.";
    glossaryTreImportance: "what each predictor's questions take off the tree's impurity, as shares that add up to 100%. Of two predictors that say the same, one can take all the credit.", "lo que las preguntas de cada predictor quitan a la impureza del árbol, como partes que suman 100%. De dos predictores que dicen lo mismo, uno puede llevarse todo el mérito.";

    // Readings.
    treReadTree: "The tree has {leaves} leaves and its first question is about {name}.", "El árbol tiene {leaves} hojas y su primera pregunta es sobre {name}.";
    treReadNone: "The tree asks nothing: no size with a question did better on rows held back.", "El árbol no pregunta nada: ningún tamaño con preguntas fue mejor con filas apartadas.";
    treReadNoneOwn: "The tree asks nothing: no question told the rows apart under the limits set.", "El árbol no pregunta nada: ninguna pregunta distinguió las filas con los límites dados.";
    treReadWrong: "On rows it had not seen it misses {wrong} of {n} ({percent}%).", "Con filas que no había visto falla {wrong} de {n} ({percent}%).";
    treReadWrongOwn: "On the rows it learned from it misses {wrong} of {n} ({percent}%), which flatters it.", "Con las filas de las que aprendió falla {wrong} de {n} ({percent}%), lo que lo favorece.";
    treReadR2: "On rows it had not seen R² is {r2}% and the typical miss {rmse}.", "Con filas que no había visto R² es {r2}% y el error típico {rmse}.";
    treReadR2Own: "On the rows it learned from R² is {r2}% and the typical miss {rmse}, which flatters it.", "Con las filas de las que aprendió R² es {r2}% y el error típico {rmse}, lo que lo favorece.";
    treReadGain: "That beats giving every row {guess} by {gain} ± {error} points, more than twice its standard error.", "Eso supera a dar {guess} a todas las filas por {gain} ± {error} puntos, más del doble de su error estándar.";
    treReadLuck: "That beats giving every row {guess} by {gain} ± {error} points, within twice its standard error: luck could explain it.", "Eso supera a dar {guess} a todas las filas por {gain} ± {error} puntos, menos del doble de su error estándar: el azar podría explicarlo.";
    treReadGainNumbers: "That takes {gain}% ± {error}% off the squared error of giving every row {guess}, more than twice its standard error.", "Eso quita un {gain}% ± {error}% al error cuadrático de dar {guess} a todas las filas, más del doble de su error estándar.";
    treReadLuckNumbers: "That takes {gain}% ± {error}% off the squared error of giving every row {guess}, within twice its standard error: luck could explain it.", "Eso quita un {gain}% ± {error}% al error cuadrático de dar {guess} a todas las filas, menos del doble de su error estándar: el azar podría explicarlo.";
    treReadGainCost: "Each counted by the classes' chances, its misses cost {gain} ± {error} points less than those of one answer for every row, more than twice its standard error.", "Contados según las probabilidades de las clases, sus errores cuestan {gain} ± {error} puntos menos que los de una sola respuesta para todas las filas, más del doble de su error estándar.";
    treReadLuckCost: "Each counted by the classes' chances, its misses cost {gain} ± {error} points less than those of one answer for every row, within twice its standard error: luck could explain it.", "Contados según las probabilidades de las clases, sus errores cuestan {gain} ± {error} puntos menos que los de una sola respuesta para todas las filas, menos del doble de su error estándar: el azar podría explicarlo.";
    treReadNoBetterCost: "Each counted by the classes' chances, its misses cost no less than those of one answer for every row.", "Contados según las probabilidades de las clases, sus errores no cuestan menos que los de una sola respuesta para todas las filas.";
    treReadNoBetter: "That is no better than giving every row {guess}.", "Eso no es mejor que dar {guess} a todas las filas.";
    treReadSe: "Its size is the smallest within one standard error of the least error.", "Su tamaño es el menor a no más de un error estándar del menor error.";
    treReadLeft: "{count} rows with a response were left out.", "Se dejaron fuera {count} filas con respuesta.";
    treReadLeftOne: "1 row with a response was left out.", "Se dejó fuera 1 fila con respuesta.";

    // In plain words.
    plainTreIntro: "A decision tree sorts rows by asking one short question after another, the way a mechanic tracks down a fault: each answer decides the next question, and where the asking stops, at a leaf, stands the prediction.", "Un árbol de decisión clasifica las filas haciendo una pregunta corta tras otra, como un mecánico que busca una falla: cada respuesta decide la siguiente pregunta, y donde acaban las preguntas, en una hoja, está la predicción.";
    plainTreData: "Here it learned from {n} rows how to predict {response}, and it could ask about {names}.", "Aquí aprendió de {n} filas a predecir {response}, y podía preguntar por {names}.";
    plainTreDataMany: "Here it learned from {n} rows how to predict {response}, and it could ask about {count} different columns.", "Aquí aprendió de {n} filas a predecir {response}, y podía preguntar por {count} columnas distintas.";
    plainTreNothing: "The short answer: nothing it could ask about helped. On rows it had not seen, trees with questions did no better, or too little better to trust, than giving every row the same answer, {guess}, so this tree asks nothing. These columns, on these data, do not tell {response}.", "La respuesta corta: nada de lo que podía preguntar ayudó. Con filas que no había visto, los árboles con preguntas no fueron mejores, o lo fueron muy poco para fiarse, que dar a todas las filas la misma respuesta, {guess}, así que este árbol no pregunta nada. Estas columnas, con estos datos, no dicen {response}.";
    plainTreNothingOwn: "The short answer: no question told the rows apart within the limits you set, so the tree gives every row the same answer, {guess}.", "La respuesta corta: ninguna pregunta distinguió las filas dentro de los límites que pusiste, así que el árbol da a todas las filas la misma respuesta, {guess}.";
    plainTreNoBetter: "The short answer: do not rely on this tree. On rows it had not seen it did no better than giving every row the same answer, {guess}.", "La respuesta corta: no te fíes de este árbol. Con filas que no había visto no fue mejor que dar a todas las filas la misma respuesta, {guess}.";
    plainTreNoBetterCost: "The short answer: do not rely on this tree. On rows it had not seen, its misses, each counted by the chances you chose for the classes, cost no less than those of giving every row the same answer.", "La respuesta corta: no te fíes de este árbol. Con filas que no había visto, sus errores, cada uno contado según las probabilidades que elegiste para las clases, no cuestan menos que los de dar a todas las filas la misma respuesta.";
    plainTreLuck: "The short answer: luck could explain this tree, so do not act on it yet. On rows it had not seen it did better than giving every row the same answer, {guess}, but by no more than trees grown on columns that say nothing do now and then.", "La respuesta corta: el azar podría explicar este árbol, así que no actúes todavía según él. Con filas que no había visto fue mejor que dar a todas las filas la misma respuesta, {guess}, pero no por más de lo que lo son de vez en cuando árboles que crecen con columnas que no dicen nada.";
    plainTreLuckCost: "The short answer: luck could explain this tree, so do not act on it yet. On rows it had not seen, its misses, each counted by the chances you chose for the classes, cost less than those of giving every row the same answer, but by no more than those of trees grown on columns that say nothing do now and then.", "La respuesta corta: el azar podría explicar este árbol, así que no actúes todavía según él. Con filas que no había visto, sus errores, cada uno contado según las probabilidades que elegiste para las clases, cuestan menos que los de dar a todas las filas la misma respuesta, pero no por más que los de árboles que crecen con columnas que no dicen nada, de vez en cuando.";
    plainTreOneGroup: "The short answer: do not act on this tree yet. It did better than giving every row the same answer, but the rows set aside to judge it all belong together, so nothing shows whether that was luck.", "La respuesta corta: no actúes todavía según este árbol. Fue mejor que dar a todas las filas la misma respuesta, pero las filas apartadas para juzgarlo son todas de un mismo grupo, así que nada muestra si fue por azar.";
    plainTreFairFolds: "To judge it fairly, the rows were dealt into {folds} parts, and each part was put to a tree that learned, and settled how many questions to keep, from the other parts alone.", "Para juzgarlo con justicia, las filas se repartieron en {folds} partes, y cada parte se probó con un árbol que aprendió, y decidió cuántas preguntas conservar, solo con las demás.";
    plainTreFairHeld: "To judge it fairly, {n} rows drawn at random were set aside, and played no part in the tree nor in how many questions it keeps.", "Para juzgarlo con justicia, se apartaron {n} filas elegidas al azar, que no intervinieron en el árbol ni en cuántas preguntas conserva.";
    plainTreWeighed: "Being right most often is not what it aimed at: each miss was counted by the chances you chose for the classes, so it accepts more misses in a common class to catch a rare one.", "Acertar lo más posible no era su meta: cada error se contó según las probabilidades que elegiste para las clases, así que acepta más errores en una clase común para detectar una rara.";
    plainTreCaught: "Of the {n} rows that were {class}, the rarest answer, it caught {caught}; always answering {guess} catches none.", "De las {n} filas que eran {class}, la respuesta más rara, detectó {caught}; responder siempre {guess} no detecta ninguna.";
    plainTreBarely: "On rows it had not seen it did only a little better than giving every row the same answer, {guess}: so little that luck could explain it.", "Con filas que no había visto fue solo un poco mejor que dar a todas las filas la misma respuesta, {guess}: tan poco que el azar podría explicarlo.";
    plainTreRight: "Judged on rows it had not seen, it is right {right} times in {n} ({percent}%); always answering {guess} would be right {base} times ({basePercent}%).", "Juzgado con filas que no había visto, acierta {right} veces de {n} ({percent}%); responder siempre {guess} acertaría {base} veces ({basePercent}%).";
    plainTreRightCost: "Judged on rows it had not seen, it is right {right} times in {n} ({percent}%). A miss was not counted the same in every class, but by the chances you chose for them, so it may accept more misses in a common class to catch a rare one.", "Juzgado con filas que no había visto, acierta {right} veces de {n} ({percent}%). Un error no se contó igual en todas las clases, sino según las probabilidades que elegiste para ellas, así que puede aceptar más errores en una clase común para detectar una rara.";
    plainTreOff: "Judged on rows it had not seen, its predictions of {response} are off by {mae} on average, and they account for {r2}% of its ups and downs; the rest it cannot tell.", "Juzgado con filas que no había visto, sus predicciones de {response} se alejan {mae} en promedio, y explican el {r2}% de sus subidas y bajadas; el resto no lo sabe decir.";
    plainTreOffNone: "Judged on rows it had not seen, its predictions of {response} are off by {mae} on average.", "Juzgado con filas que no había visto, sus predicciones de {response} se alejan {mae} en promedio.";
    plainTreRightOwn: "On the very rows it learned from, it is right {right} times in {n} ({percent}%). That flatters it, as an exam does whose questions were seen beforehand: judge it on rows held back before you use it.", "Con las mismas filas de las que aprendió, acierta {right} veces de {n} ({percent}%). Eso lo favorece, como un examen cuyas preguntas ya se conocían: júzgalo con filas apartadas antes de usarlo.";
    plainTreOffOwn: "On the very rows it learned from, its predictions of {response} are off by {mae} on average. That flatters it, as an exam does whose questions were seen beforehand: judge it on rows held back before you use it.", "Con las mismas filas de las que aprendió, sus predicciones de {response} se alejan {mae} en promedio. Eso lo favorece, como un examen cuyas preguntas ya se conocían: júzgalo con filas apartadas antes de usarlo.";
    plainTreSized: "The same rows also chose how many questions to keep, so expect new ones to go a shade worse.", "Las mismas filas eligieron también cuántas preguntas conservar, así que espera que con filas nuevas vaya un poco peor.";
    plainTreRulesAll: "These are the rules it found, for you to use. {rules}", "Estas son las reglas que encontró, para que las uses. {rules}";
    plainTreRulesSome: "It has {leaves} leaves, and these are the rules that say most. {rules} The table gives them all.", "Tiene {leaves} hojas, y estas son las reglas que más dicen. {rules} La tabla las da todas.";
    plainTreRulesLuck: "This is what it saw in the rows it learned from, and not yet anything to act on. {rules}", "Esto es lo que vio en las filas de las que aprendió, y todavía no es nada según lo que actuar. {rules}";
    plainTreRulesLuckSome: "It has {leaves} leaves. These say most of what it saw in the rows it learned from, and are not yet anything to act on. {rules} The table gives them all.", "Tiene {leaves} hojas. Estas son las que más dicen de lo que vio en las filas de las que aprendió, y todavía no son nada según lo que actuar. {rules} La tabla las da todas.";
    plainTreRuleCounts: "When {rule}, its answer is {class}: {count} of the {n} rows like that were.", "Cuando {rule}, su respuesta es {class}: lo eran {count} de las {n} filas así.";
    plainTreRuleFew: "When {rule}, its answer is {class}, though only {count} of the {n} rows like that were.", "Cuando {rule}, su respuesta es {class}, aunque solo lo eran {count} de las {n} filas así.";
    plainTreWhyFew: "It can answer with a class that few of a leaf's rows were because each class was counted by the chance you chose for it, however many rows it has: what makes the answer is being more frequent there than usual.", "Puede responder con una clase que pocas filas de la hoja eran porque cada clase se contó según la probabilidad que elegiste para ella, tenga las filas que tenga: lo que decide la respuesta es ser allí más frecuente que de costumbre.";
    plainTreRuleClass: "When {rule}, expect {class} ({share}% of the {n} rows like that).", "Cuando {rule}, espera {class} ({share}% de las {n} filas así).";
    plainTreRuleClassOne: "When {rule}, expect {class} (a single row was like that).", "Cuando {rule}, espera {class} (solo una fila era así).";
    plainTreRuleMean: "When {rule}, expect about {mean} ({n} rows like that).", "Cuando {rule}, espera alrededor de {mean} ({n} filas así).";
    plainTreRuleMeanOne: "When {rule}, expect about {mean} (a single row was like that).", "Cuando {rule}, espera alrededor de {mean} (solo una fila era así).";
    plainTreNever: "It never answers {class}: only {count} of the rows were that, too few for any leaf to hold mostly them. To make it look for them, run it again with equal chances for the classes.", "Nunca responde {class}: solo {count} de las filas lo eran, muy pocas para ser la mayoría en alguna hoja. Para que las busque, repítelo con probabilidades iguales para las clases.";
    plainTreMost: "What it asks about most is {name} ({share}% of what its questions achieve).", "Por lo que más pregunta es {name} ({share}% de lo que logran sus preguntas).";
    plainTreMostThen: "What it asks about most is {name} ({share}% of what its questions achieve), then {next} ({nextShare}%).", "Por lo que más pregunta es {name} ({share}% de lo que logran sus preguntas), y después {next} ({nextShare}%).";
    plainTreUnused: "It never asks about {names}, which added nothing it could use.", "Nunca pregunta por {names}, que no aportaron nada que pudiera usar.";
    plainTreUnusedOne: "It never asks about {names}, which added nothing it could use.", "Nunca pregunta por {names}, que no aportó nada que pudiera usar.";
    plainTreCause: "That shows what goes along with {response}, not what causes it: two things that rise and fall together look the same to a tree.", "Eso muestra qué acompaña a {response}, no qué lo causa: dos cosas que suben y bajan juntas le parecen iguales a un árbol.";
    plainTreCut: "Nor is a split point such as {at} a law of nature: it is where these rows divide best, and other rows would move it a little.", "Tampoco un punto de corte como {at} es una ley de la naturaleza: es donde estas filas se dividen mejor, y con otras filas se movería un poco.";
    plainTreLarge: "With {leaves} leaves this is no longer a picture to keep in your head: a random forest, which averages many trees, often predicts better, and fewer leaves would be easier to follow.", "Con {leaves} hojas esto ya no es un dibujo que quepa en la cabeza: un bosque aleatorio, que promedia muchos árboles, suele predecir mejor, y con menos hojas sería más fácil de seguir.";
    plainTreNew: "Some rows have no answer yet, and this is what the tree expects of them.", "Algunas filas todavía no tienen respuesta, y esto es lo que el árbol espera de ellas.";
    plainTreNewClass: "Row {row} is expected to be {class} ({share}% of the rows in its leaf were).", "Se espera que la fila {row} sea {class} (lo era el {share}% de las filas de su hoja).";
    plainTreNewCounts: "For row {row} its answer is {class} ({count} of the {n} rows in its leaf were).", "Para la fila {row} su respuesta es {class} (lo eran {count} de las {n} filas de su hoja).";
    plainTreNewPoor: "The table predicts the rows whose answer is not known, but on this evidence those predictions are worth no more than a guess.", "La tabla predice las filas cuya respuesta no se conoce, pero según estos datos esas predicciones no valen más que una suposición.";
    plainTreNewMean: "Row {row} is expected to come out at about {mean}.", "Se espera que la fila {row} dé alrededor de {mean}.";
    plainTreNewBeyond: "But it lies beyond the rows the tree learned from in {names}, where a tree only repeats the answer of the nearest rows it knew: treat it as a guess.", "Pero queda más allá de las filas de las que aprendió el árbol en {names}, donde un árbol solo repite la respuesta de las filas más cercanas que conocía: tómala como una suposición.";
    plainTreNewMore: "The table predicts {count} more rows.", "La tabla predice {count} filas más.";
    plainTreLeftOut: "{count} rows with a known answer could not be used, having nothing recorded that the tree needs.", "{count} filas con respuesta conocida no se pudieron usar, por no tener registrado nada de lo que el árbol necesita.";
    plainTreLeftOutOne: "1 row with a known answer could not be used, having nothing recorded that the tree needs.", "1 fila con respuesta conocida no se pudo usar, por no tener registrado nada de lo que el árbol necesita.";
    plainTreNext: "Next: take the rule that matters most to you, set the process on each side of its split point on purpose, and see whether {response} follows. That tells a cause from a coincidence.", "Siguiente paso: toma la regla que más te importe, ajusta el proceso a propósito a cada lado de su punto de corte y mira si {response} lo sigue. Eso distingue una causa de una coincidencia.";
    plainTreNextNone: "Next: look for something else to record that could tell {response}, or gather more rows, and try again.", "Siguiente paso: busca otra cosa que registrar que pueda decir {response}, o reúne más filas, y vuelve a intentarlo.";
    plainTreNextLuck: "Next: gather more rows, or look for something else to record that could tell {response}, and run this again. If the same questions come back and the tree then clearly beats the simple guess, they are worth trying out.", "Siguiente paso: reúne más filas, o busca otra cosa que registrar que pueda decir {response}, y repite el análisis. Si vuelven las mismas preguntas y el árbol supera entonces con claridad a la suposición simple, valdrá la pena probarlas.";

    // The details.
    detailsTreClasses: "Classification tree for {response} on {n} rows in {g} classes. Each node takes, of every split of every predictor (each threshold between two values of a number, each set of levels of a category), the one that lowers Gini's impurity w·Σ p_k(1 − p_k) most; a split needs {minSplit} rows and leaves {minLeaf} or more on each side. The full tree had {full} leaves.", "Árbol de clasificación para {response} con {n} filas en {g} clases. Cada nodo toma, de todas las divisiones de todos los predictores (cada umbral entre dos valores de un número, cada conjunto de niveles de una categoría), la que más baja la impureza de Gini w·Σ p_k(1 − p_k); una división necesita {minSplit} filas y deja {minLeaf} o más a cada lado. El árbol completo tenía {full} hojas.";
    detailsTreNumbers: "Regression tree for {response} on {n} rows. Each node takes, of every split of every predictor (each threshold between two values of a number, each cut along a category's levels in order of their means), the one that lowers the sum of squares about the mean most; a split needs {minSplit} rows and leaves {minLeaf} or more on each side. The full tree had {full} leaves.", "Árbol de regresión para {response} con {n} filas. Cada nodo toma, de todas las divisiones de todos los predictores (cada umbral entre dos valores de un número, cada corte de los niveles de una categoría ordenados por sus medias), la que más baja la suma de cuadrados alrededor de la media; una división necesita {minSplit} filas y deja {minLeaf} o más a cada lado. El árbol completo tenía {full} hojas.";
    detailsTreDepth: "At most {depth} questions in a row were allowed.", "Se permitieron como mucho {depth} preguntas seguidas.";
    detailsTreManyLevels: "With three classes or more, a category of up to 10 levels has every subset of them tried, and a longer one the cuts along each class's share.", "Con tres clases o más, a una categoría de hasta 10 niveles se le prueban todos los subconjuntos, y a una más larga los cortes a lo largo de la parte de cada clase.";
    detailsTrePriorData: "Every row weighs the same, so the classes' chances are their shares of the rows ({chances}).", "Todas las filas pesan lo mismo, así que las probabilidades de las clases son sus partes de las filas ({chances}).";
    detailsTrePrior: "The classes' prior chances were set to {chances}: a row of class k weighs π_k·N/N_k in the impurities, the errors, the pruning and each leaf's shares.", "Las probabilidades previas de las clases se fijaron en {chances}: una fila de la clase k pesa π_k·N/N_k en las impurezas, los errores, la poda y las partes de cada hoja.";
    detailsTreMissing: "A row missing the value a node asks about goes to whichever side lowers the impurity more, as learned at that node, and to the larger side where no row there missed it; \"recorded or missing\" is itself a split tried. Common quality software uses surrogate splits instead (a second predictor standing in for the missing one), so its trees can part from these where values are missing.", "Una fila a la que le falta el valor por el que pregunta un nodo va al lado que más baja la impureza, según lo aprendido en ese nodo, y al lado mayor si allí no le faltaba a ninguna; «con dato o sin dato» es en sí una división que se prueba. El software de calidad habitual usa en su lugar divisiones sustitutas (un segundo predictor en lugar del que falta), así que sus árboles pueden diferir de estos donde faltan valores.";
    detailsTrePruneClasses: "Cost-complexity pruning (Breiman, Friedman, Olshen and Stone, Classification and Regression Trees, 1984, chapter 3) cuts the weakest link, the branch that saves the least R(t) per leaf, one price α after another, with R the weighted share misclassified: {sizes} nested trees.", "La poda por costo-complejidad (Breiman, Friedman, Olshen y Stone, Classification and Regression Trees, 1984, capítulo 3) corta el eslabón más débil, la rama que menos R(t) ahorra por hoja, un precio α tras otro, con R la parte ponderada mal clasificada: {sizes} árboles anidados.";
    detailsTrePruneNumbers: "Cost-complexity pruning (Breiman, Friedman, Olshen and Stone, Classification and Regression Trees, 1984, chapter 3) cuts the weakest link, the branch that saves the least R(t) per leaf, one price α after another, with R the sum of squares as a share of the total: {sizes} nested trees.", "La poda por costo-complejidad (Breiman, Friedman, Olshen y Stone, Classification and Regression Trees, 1984, capítulo 3) corta el eslabón más débil, la rama que menos R(t) ahorra por hoja, un precio α tras otro, con R la suma de cuadrados como parte del total: {sizes} árboles anidados.";
    detailsTreMostLeaves: "Trees of more than {most} leaves were not judged.", "Los árboles de más de {most} hojas no se juzgaron.";
    detailsTreFolds: "Each size was judged by {folds}-fold cross-validation from seed {seed}: a tree grown and pruned without the fold predicts it at the price √(α_k·α_k₊₁), as chapter 3 has it, and the standard error is that of the mean loss over the rows.", "Cada tamaño se juzgó con validación cruzada de {folds} partes desde la semilla {seed}: un árbol crecido y podado sin la parte la predice al precio √(α_k·α_k₊₁), como lo da el capítulo 3, y el error estándar es el de la pérdida media de las filas.";
    detailsTreHeld: "Each size was judged on {judged} rows held out at random (seed {seed}), which took no part in growing or pruning; the tree grew on the other {grown}, and the standard error is that of the mean loss over the rows held out.", "Cada tamaño se juzgó con {judged} filas apartadas al azar (semilla {seed}), que no participaron en el crecimiento ni en la poda; el árbol creció con las otras {grown}, y el error estándar es el de la pérdida media de las filas apartadas.";
    detailsTreFoldsGroups: "Each size was judged by {folds}-fold cross-validation from seed {seed}: a tree grown and pruned without the fold predicts it at the price √(α_k·α_k₊₁), as chapter 3 has it. The standard error is that of the mean loss over whole groups, each one's departures added up before they are squared, since the rows of one vary together and counting them as rows would take more questions than the data support.", "Cada tamaño se juzgó con validación cruzada de {folds} partes desde la semilla {seed}: un árbol crecido y podado sin la parte la predice al precio √(α_k·α_k₊₁), como lo da el capítulo 3. El error estándar es el de la pérdida media sobre grupos enteros, con las desviaciones de cada uno sumadas antes de elevarlas al cuadrado, porque las filas de un grupo varían juntas y contarlas como filas admitiría más preguntas de las que los datos sostienen.";
    detailsTreHeldFolds: "{judged} rows held out at random (seed {seed}) judge the tree and took no part in growing, pruning or sizing it; it grew on the other {grown}.", "{judged} filas apartadas al azar (semilla {seed}) juzgan el árbol y no participaron en su crecimiento, su poda ni su tamaño; creció con las otras {grown}.";
    detailsTreNested: "What judges the tree is not the error of the table at the size kept, {error}, since the rows that chose that size also measured it, which flatters it: each fold is set aside in turn while a tree is grown on the others and its size chosen among them by the same rule (nested cross-validation), and that tree judges the fold. So judged the error is {tested}.", "Lo que juzga el árbol no es el error de la tabla para el tamaño conservado, {error}, porque las filas que eligieron ese tamaño también lo midieron, lo que lo favorece: cada parte se aparta por turno mientras un árbol crece con las demás y su tamaño se elige entre ellas con la misma regla (validación cruzada anidada), y ese árbol juzga la parte. Juzgado así, el error es {tested}.";
    detailsTreNestedGiven: "Each fold is judged by the largest tree with no more leaves than asked that grows on the others, so the error is that of the table's sizes but for each fold's own pruning: {tested}, against {error} at the size kept.", "Cada parte la juzga el árbol más grande que, sin pasar de las hojas pedidas, crece con las demás, así que el error es el de los tamaños de la tabla salvo por la poda propia de cada parte: {tested}, frente a {error} para el tamaño conservado.";
    detailsTreApart: "On the rows held out the error is {tested}, against {error} in the table for the size kept, which the rows that chose it also measured.", "Con las filas apartadas el error es {tested}, frente a {error} en la tabla para el tamaño conservado, que midieron las mismas filas que lo eligieron.";
    detailsTreGainClasses: "Against giving every row the root's answer the error falls by {gain} ± {error} (the mean of the rows' paired differences and its standard error).", "Frente a dar a todas las filas la respuesta de la raíz, el error baja {gain} ± {error} (la media de las diferencias pareadas de las filas y su error estándar).";
    detailsTreGainNumbers: "Against giving every row the mean of the rows learned from the squared error falls by {gain}% ± {error}% (the mean of the rows' paired differences and its standard error).", "Frente a dar a todas las filas la media de las filas de las que se aprendió, el error cuadrático baja un {gain}% ± {error}% (la media de las diferencias pareadas de las filas y su error estándar).";
    detailsTreRule: "StatLab takes a gain as more than luck past twice its standard error; of 300 simulated sets of predictors that say nothing, at every size and kind of response tried, at most 4 in 100 got there.", "StatLab toma la mejora como algo más que azar cuando pasa del doble de su error estándar; de 300 conjuntos simulados de predictores que no dicen nada, con cada tamaño y tipo de respuesta probados, llegaron ahí como mucho 4 de cada 100.";
    detailsTreRight: "On the rows it is judged on, the tree is right for {percent}%, where answering {guess} every time would be right for {base}%.", "En las filas con que se juzga, el árbol acierta el {percent}%, cuando responder siempre {guess} acertaría el {base}%.";
    detailsTreStratified: "The rows are dealt class by class, so each part has its share of every class.", "Las filas se reparten clase por clase, así que cada parte tiene su parte de cada clase.";
    detailsTreGroups: "The rows of one {groups} stay together, so the tree is judged on whole new ones.", "Las filas de un mismo valor de {groups} quedan juntas, así que el árbol se juzga con valores nuevos completos.";
    detailsTreNone: "Nothing was held back, so there is no honest measure of the tree and its size was not chosen by one: the accuracy is on its own rows.", "No se apartó nada, así que no hay una medida honesta del árbol ni se eligió con ella su tamaño: la exactitud es con sus propias filas.";
    detailsTreOneSe: "The size is the smallest whose error is within one standard error of the least, {limit}. That rule, the usual default, is StatLab's too: sizes that close cannot be told apart on these rows, and the smaller tree is easier to read and steadier.", "El tamaño es el menor cuyo error está a no más de un error estándar del menor, {limit}. Esa regla, la habitual por defecto, es también la de StatLab: tamaños tan cercanos no se distinguen con estas filas, y el árbol más pequeño se lee mejor y es más estable.";
    detailsTreSmallest: "The size is the one with the least error, the smaller of any alike.", "El tamaño es el del menor error, y el más pequeño si hay iguales.";
    detailsTreGiven: "The size was given: the largest tree of the sequence with no more leaves than asked.", "El tamaño se dio: el árbol más grande de la sucesión que no pasa de las hojas pedidas.";
    detailsTreFlatters: "The errors that chose the size also judge the tree chosen, so its figure is slightly optimistic; rows kept apart from both would settle it.", "Los errores que eligieron el tamaño también juzgan el árbol elegido, así que su cifra es ligeramente optimista; lo resolverían filas ajenas a ambas cosas.";
    detailsTreRelative: "Errors are relative to guessing the mean of the rows learned from: 1 is no better, and R² on the same rows is 1 less about that.", "Los errores son relativos a adivinar la media de las filas de las que se aprendió: 1 no es mejor, y R² con las mismas filas es 1 menos aproximadamente eso.";
    detailsTreChance: "A row's chance of each class is the class's share of its leaf; in the log loss a chance of 0 counts as 1/(2n), with n the rows judged.", "La probabilidad de cada clase para una fila es la parte de la clase en su hoja; en la pérdida logarítmica una probabilidad de 0 cuenta como 1/(2n), con n las filas juzgadas.";
    detailsTreScore: "With the classes weighed, the share of a leaf that the log loss and the ROC curve use is π_k·N/N_k times the class's rows there over the sum of the same for every class: a score that puts rows in order, not a chance. The outline, the rules and the tables give the rows' own counts. In the log loss a score of 0 counts as 1/(2n), with n the rows judged.", "Con las clases ponderadas, la parte de la hoja que usan la pérdida logarítmica y la curva ROC es π_k·N/N_k por las filas de la clase en ella, sobre la suma de lo mismo en todas las clases: una puntuación que ordena las filas, no una probabilidad. El dibujo, las reglas y las tablas dan las cuentas de las propias filas. En la pérdida logarítmica una puntuación de 0 cuenta como 1/(2n), con n las filas juzgadas.";
    detailsTreImportance: "A predictor's importance is the total its own splits take off the impurity, over all splits' total. It favours predictors with many values or levels, which offer more splits to choose from, and it is shared arbitrarily between predictors that say the same.", "La importancia de un predictor es el total que sus divisiones quitan a la impureza, sobre el total de todas. Favorece a los predictores con muchos valores o niveles, que ofrecen más divisiones donde elegir, y se reparte de forma arbitraria entre predictores que dicen lo mismo.";
    detailsTreUnstable: "A tree is unstable: a few other rows can change an early split and everything under it. Trust the accuracy measured before the exact questions.", "Un árbol es inestable: unas pocas filas distintas pueden cambiar una división temprana y todo lo que cuelga de ella. Fíate de la exactitud medida antes que de las preguntas exactas.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn size(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}

fn count(n: f64) -> Value {
    num("count", n)
}

fn percent(share: f64) -> Value {
    num("fixed1", 100.0 * share)
}

/// What a path through the tree says of one predictor.
#[derive(Default, Clone)]
struct Said {
    above: Option<Value>,
    at_most: Option<Value>,
    levels: Option<Vec<usize>>,
    /// Whether a row missing the predictor follows the path, and whether any did.
    missing: bool,
    any: bool,
    /// Only rows missing it do; only rows that have it do, with nothing more asked.
    only: bool,
    recorded: bool,
}

/// What a tree's gain over the simple guess comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    /// Not judged on rows it had not seen.
    Unknown,
    Poor,
    Luck,
    /// The rows that judge it are one group, whose scatter cannot be told.
    OneGroup,
    Better,
}

/// A decision tree as its words need it.
pub struct Study<'a> {
    pub meta: &'a Value,
    pub value: &'a Value,
    pub nodes: &'a [Value],
    pub names: &'a [Value],
    pub classes: Option<&'a Vec<Value>>,
}

impl<'a> Study<'a> {
    /// The study, if its parts fit together.
    pub fn new(meta: &'a Value, value: &'a Value) -> Option<Self> {
        let nodes = value["nodes"].as_array()?;
        let names = meta["names"].as_array()?;
        let classes = meta["classes"].as_array();
        let within = nodes.iter().enumerate().all(|(k, node)| {
            let asked = &node["question"];
            (asked.is_null() || {
                let left = size(&asked["left"]);
                left > k && left + 1 < nodes.len() && size(&asked["predictor"]) < names.len()
            }) && match classes {
                Some(classes) => {
                    node["shares"].as_array().is_some_and(|shares| shares.len() == classes.len()) && size(&node["class"]) < classes.len()
                }
                None => node["mean"].is_number(),
            }
        });
        let whole =
            !nodes.is_empty() && value["fitted"].is_object() && value["importance"].as_array().is_some_and(|all| all.len() == names.len());
        (within && whole).then_some(Study { meta, value, nodes, names, classes })
    }

    pub fn response(&self) -> Value {
        self.meta["response"].clone()
    }

    pub fn class(&self, k: usize) -> Value {
        self.classes.and_then(|classes| classes.get(k)).cloned().unwrap_or(json!(""))
    }

    pub fn class_of(&self, node: usize) -> usize {
        size(&self.nodes[node]["class"])
    }

    /// Whether a miss weighs more in one class than in another.
    pub fn weighted(&self) -> bool {
        self.classes.is_some() && self.meta["prior"] != json!("data")
    }

    /// The share each class has of a node's own rows, counted one by one whatever the chances.
    pub fn shares_of_rows(&self, k: usize) -> Vec<f64> {
        let node = &self.nodes[k];
        match node["counts"].as_array() {
            Some(counts) => counts.iter().map(|own| f(own) / f(&node["count"])).collect(),
            None => node["shares"].as_array().map_or(Vec::new(), |shares| shares.iter().map(f).collect()),
        }
    }

    fn rows_in(&self, k: usize) -> f64 {
        f(&self.nodes[k]["counts"][self.class_of(k)])
    }

    /// How many of the rows judged were of a class.
    pub fn rows_of(&self, judged: &Value, class: usize) -> f64 {
        judged["table"][class].as_array().map_or(0.0, |line| line.iter().map(f).sum())
    }

    /// The commonest class of the rows judged, how many they are and of how many; the tree's own first
    /// answer when it is as common.
    pub fn commonest(&self, judged: &Value) -> (usize, f64, f64) {
        let rows: Vec<f64> = (0..self.classes.map_or(0, Vec::len)).map(|k| self.rows_of(judged, k)).collect();
        let first = self.class_of(0);
        let most = (0..rows.len()).fold(first, |best, k| if rows[k] > rows[best] { k } else { best });
        (most, rows[most], rows.iter().sum())
    }

    /// Whether the tree does better than one guess for every row, on rows that had no part in it nor in
    /// its size: what it takes off the guess's error, against twice the standard error.
    pub fn verdict(&self) -> Verdict {
        let gain = &self.value["gain"];
        match (gain["value"].as_f64(), gain["error"].as_f64()) {
            _ if !gain.is_object() => Verdict::Unknown,
            (None, _) => Verdict::Poor,
            (Some(value), _) if value <= 1e-9 => Verdict::Poor,
            (_, None) => Verdict::OneGroup,
            (Some(value), Some(error)) if value <= 2.0 * error => Verdict::Luck,
            _ => Verdict::Better,
        }
    }

    pub fn folded(&self) -> bool {
        self.meta["validation"] == json!("folds")
    }

    pub fn question(&self, node: usize) -> Option<&'a Value> {
        Some(&self.nodes[node]["question"]).filter(|asked| asked.is_object())
    }

    pub fn children(&self, node: usize) -> [usize; 2] {
        let left = self.question(node).map_or(0, |asked| size(&asked["left"]));
        [left, left + 1]
    }

    pub fn gain(&self, node: usize) -> f64 {
        self.question(node).map_or(0.0, |asked| f(&asked["gain"]))
    }

    pub fn mean(&self, node: usize) -> f64 {
        f(&self.nodes[node]["mean"])
    }

    pub fn leaves_under(&self, node: usize) -> usize {
        let mut waiting = vec![node];
        let mut leaves = 0;
        while let Some(k) = waiting.pop() {
            if self.question(k).is_some() { waiting.extend(self.children(k)) } else { leaves += 1 }
        }
        leaves
    }

    /// The leaves from the top of the outline to its foot.
    pub fn leaves(&self) -> Vec<usize> {
        let mut waiting = vec![0];
        let mut leaves = Vec::new();
        while let Some(k) = waiting.pop() {
            if self.question(k).is_some() {
                let [left, right] = self.children(k);
                waiting.extend([right, left]);
            } else {
                leaves.push(k);
            }
        }
        leaves
    }

    /// The predictors the tree asks about with their importance, the largest first.
    pub fn ranked(&self) -> Vec<(usize, f64)> {
        let shares = self.value["importance"].as_array().map_or(&[][..], Vec::as_slice);
        let mut ranked: Vec<(usize, f64)> = shares.iter().map(f).enumerate().filter(|(_, share)| *share > 0.0).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        ranked
    }

    /// A split point, in the fewest digits up to nine that keep its two sides apart.
    fn threshold(asked: &Value) -> Value {
        let (at, below, above) = (f(&asked["at"]), f(&asked["below"]), f(&asked["above"]));
        for digits in DIGITS..=9 {
            let shown = statlab_data::js::number(&statlab_data::js::to_precision(at, digits));
            if shown >= below && shown < above {
                return num(&format!("sig{digits}"), at);
            }
        }
        num("typed", at)
    }

    /// What the questions from node `from` down to node `to` say of each predictor, in the order
    /// they are first asked.
    fn path(&self, to: usize, from: usize) -> Vec<(usize, Said)> {
        let mut steps = Vec::new();
        let mut k = to;
        while k > from {
            let parent = size(&self.nodes[k]["parent"]);
            if parent >= k {
                break;
            }
            steps.push((parent, k == self.children(parent)[0]));
            k = parent;
        }
        let mut said: Vec<(usize, Said)> = Vec::new();
        for &(node, left) in steps.iter().rev() {
            let Some(asked) = self.question(node) else { continue };
            let j = size(&asked["predictor"]);
            let place = said.iter().position(|(own, _)| *own == j).unwrap_or_else(|| {
                said.push((j, Said { missing: true, any: size(&asked["missing"]) > 0, ..Said::default() }));
                said.len() - 1
            });
            let one = &mut said[place].1;
            one.missing &= (asked["missingLeft"] == json!(true)) == left;
            if asked["recorded"] == json!(true) {
                (one.only, one.recorded) = (!left, left);
            } else if asked["at"].is_number() {
                *(if left { &mut one.at_most } else { &mut one.above }) = Some(Self::threshold(asked));
            } else {
                let list = |key: &str| asked[key].as_array().map_or(Vec::new(), |all| all.iter().map(size).collect::<Vec<_>>());
                let (inside, present) = (list("in"), list("present"));
                let before = one.levels.take().unwrap_or(present);
                one.levels = Some(before.into_iter().filter(|level| inside.contains(level) == left).collect());
            }
        }
        said
    }

    /// Levels as a list of their names.
    fn level_names(&self, j: usize, levels: &[usize]) -> Vec<String> {
        levels.iter().map(|&level| self.meta["levels"][j][level].as_str().unwrap_or_default().to_owned()).collect()
    }

    /// What is said of one predictor, as a clause.
    fn clause(&self, j: usize, said: &Said) -> Value {
        let name = ("name", self.names[j].clone());
        if said.only || said.levels.as_ref().is_some_and(Vec::is_empty) {
            return m("treMissing", &[name]);
        }
        let test = match (&said.above, &said.at_most, &said.levels) {
            (Some(low), Some(high), _) => m("treBetween", &[name, ("low", low.clone()), ("high", high.clone())]),
            (Some(low), None, _) => m("treAbove", &[name, ("at", low.clone())]),
            (None, Some(high), _) => m("treAtMost", &[name, ("at", high.clone())]),
            (None, None, Some(levels)) => {
                let key = if levels.len() == 1 { "treIs" } else { "treOneOf" };
                m(key, &[name, ("levels", json!(self.level_names(j, levels).join(", ")))])
            }
            _ => return m("treRecorded", &[name]),
        };
        if said.missing && said.any { m("treOrMissing", &[("test", test)]) } else { test }
    }

    /// The questions that lead to a node, as one rule.
    pub fn rule(&self, node: usize) -> Value {
        let clauses: Vec<Value> = self.path(node, 0).iter().map(|(j, said)| self.clause(*j, said)).collect();
        if clauses.is_empty() { p("treAnyRow") } else { list(clauses) }
    }

    /// The last answer that leads to a node, short, for the outline.
    pub fn short_test(&self, node: usize) -> Value {
        if node == 0 {
            return p("treAll");
        }
        let parent = size(&self.nodes[node]["parent"]);
        let path = self.path(node, parent);
        let Some((j, said)) = path.first() else { return p("treAll") };
        let name = ("name", self.names[*j].clone());
        let test = match (&said.above, &said.at_most, &said.levels) {
            (Some(low), ..) => m("treShortAbove", &[name, ("at", low.clone())]),
            (_, Some(high), _) => m("treShortAtMost", &[name, ("at", high.clone())]),
            (.., Some(levels)) if !levels.is_empty() => {
                let names = self.level_names(*j, levels);
                if names.len() > MOST_LEVELS + 1 {
                    let more = count((names.len() - MOST_LEVELS) as f64);
                    m("treShortMore", &[name, ("levels", json!(names[..MOST_LEVELS].join(", "))), ("more", more)])
                } else {
                    m("treShortIs", &[name, ("levels", json!(names.join(", ")))])
                }
            }
            _ => return self.clause(*j, said),
        };
        if said.missing && said.any { m("treShortOr", &[("test", test)]) } else { test }
    }

    /// How a mean is written: as many decimals as tell the leaves apart, three digits of the spread of
    /// all the rows, so a response of 1000000123.4 keeps the digits that differ.
    pub fn digits(&self) -> String {
        let spread = f(&self.nodes[0]["sd"]);
        let places = 2.0 - spread.log10().floor();
        if spread < 1e12 && places <= 9.0 { format!("fixed{}", places.max(0.0)) } else { "sig6".to_owned() }
    }

    fn average(&self, k: usize) -> Value {
        num(&self.digits(), self.mean(k))
    }

    /// A node's rows and prediction.
    pub fn says(&self, k: usize) -> Value {
        let node = &self.nodes[k];
        let n = f(&node["count"]);
        let one = n == 1.0;
        if self.classes.is_some() {
            let class = self.class_of(k);
            if self.weighted() && !one {
                return m("treNodeCounts", &[("n", count(n)), ("class", self.class(class)), ("count", count(self.rows_in(k)))]);
            }
            let mut values = vec![("class", self.class(class)), ("share", percent(self.shares_of_rows(k)[class]))];
            values.extend((!one).then(|| ("n", count(n))));
            m(if one { "treNodeClassOne" } else { "treNodeClass" }, &values)
        } else {
            let mut values = vec![("mean", self.average(k))];
            values.extend((!one).then(|| ("n", count(n))));
            m(if one { "treNodeMeanOne" } else { "treNodeMean" }, &values)
        }
    }

    /// The predictors in which a new row lies beyond the data.
    pub fn beyond(&self, row: &Value) -> Option<Value> {
        let all: Vec<Value> = row["beyond"].as_array()?.iter().filter_map(|j| self.names.get(size(j)).cloned()).collect();
        (!all.is_empty()).then(|| list(all))
    }

    /// The answer that asks nothing: the first class in weight, or the mean.
    fn guess(&self) -> Value {
        if self.classes.is_some() { self.class(self.class_of(0)) } else { self.average(0) }
    }

    fn tested(&self) -> bool {
        self.value["tested"].is_object()
    }

    fn left_out(&self, one: &str, many: &str) -> Option<Value> {
        match f(&self.value["leftOut"]) {
            left if left >= 2.0 => Some(m(many, &[("count", count(left))])),
            1.0 => Some(p(one)),
            _ => None,
        }
    }
}

/// The readings of a decision tree.
pub fn decision_tree_readings(study: &Study) -> Vec<Value> {
    let tested = study.tested();
    let mut out = vec![match study.question(0) {
        Some(asked) => {
            m("treReadTree", &[("leaves", count(study.leaves_under(0) as f64)), ("name", study.names[size(&asked["predictor"])].clone())])
        }
        None if tested => p("treReadNone"),
        None => p("treReadNoneOwn"),
    }];
    let (judged, n) =
        if tested { (&study.value["tested"], &study.value["judgedOn"]) } else { (&study.value["fitted"], &study.value["grownOn"]) };
    if study.classes.is_some() {
        let (wrong, n) = (f(&judged["wrong"]), f(n));
        let key = if tested { "treReadWrong" } else { "treReadWrongOwn" };
        out.push(m(key, &[("wrong", count(wrong)), ("n", count(n)), ("percent", percent(wrong / n))]));
    } else if judged["r2"].is_number() {
        let key = if tested { "treReadR2" } else { "treReadR2Own" };
        out.push(m(key, &[("r2", percent(f(&judged["r2"]))), ("rmse", num("sig4", f(&judged["rmse"])))]));
    }
    if study.question(0).is_some() {
        let (value, error) = (f(&study.value["gain"]["value"]), f(&study.value["gain"]["error"]));
        let values = [("guess", study.guess()), ("gain", percent(value)), ("error", percent(error))];
        let keys = match (study.classes.is_some(), study.weighted()) {
            (false, _) => ["treReadGainNumbers", "treReadLuckNumbers", "treReadNoBetter"],
            (_, false) => ["treReadGain", "treReadLuck", "treReadNoBetter"],
            (_, true) => ["treReadGainCost", "treReadLuckCost", "treReadNoBetterCost"],
        };
        match study.verdict() {
            Verdict::Better => out.push(m(keys[0], &values)),
            Verdict::Luck => out.push(m(keys[1], &values)),
            Verdict::Poor => out.push(m(keys[2], &values[..1])),
            Verdict::Unknown | Verdict::OneGroup => {}
        }
    }
    if tested && study.meta["size"] == json!("one-se") {
        out.push(p("treReadSe"));
    }
    out.extend(study.left_out("treReadLeftOne", "treReadLeft"));
    out
}

/// A leaf as a sentence a person can use.
fn rule_sentence(study: &Study, k: usize) -> Value {
    let node = &study.nodes[k];
    let n = f(&node["count"]);
    let rule = ("rule", study.rule(k));
    if study.classes.is_some() {
        let class = study.class_of(k);
        if n == 1.0 {
            return m("plainTreRuleClassOne", &[rule, ("class", study.class(class))]);
        }
        let own = study.rows_in(k);
        if study.weighted() {
            let key = if 2.0 * own > n { "plainTreRuleCounts" } else { "plainTreRuleFew" };
            return m(key, &[rule, ("class", study.class(class)), ("count", count(own)), ("n", count(n))]);
        }
        m("plainTreRuleClass", &[rule, ("class", study.class(class)), ("share", percent(own / n)), ("n", count(n))])
    } else if n == 1.0 {
        m("plainTreRuleMeanOne", &[rule, ("mean", study.average(k))])
    } else {
        m("plainTreRuleMean", &[rule, ("mean", study.average(k)), ("n", count(n))])
    }
}

/// The leaves that say most: for classes, the largest that answers each class; for numbers, the
/// lowest and the highest.
fn telling(study: &Study) -> Vec<usize> {
    let leaves = study.leaves();
    if leaves.len() <= MOST_LEAVES {
        return leaves;
    }
    if let Some(classes) = study.classes {
        // The rarest classes first when there are more than can be told.
        let mut order: Vec<usize> = (0..classes.len()).collect();
        order.sort_by(|&a, &b| f(&study.value["classCounts"][a]).total_cmp(&f(&study.value["classCounts"][b])));
        let rows = |k: usize| f(&study.nodes[k]["counts"][study.class_of(k)]);
        order
            .into_iter()
            .filter_map(|class| {
                leaves.iter().copied().filter(|&k| study.class_of(k) == class).max_by(|&a, &b| rows(a).total_cmp(&rows(b)).then(b.cmp(&a)))
            })
            .take(MOST_LEAVES)
            .collect()
    } else {
        let by = |a: &usize, b: &usize| study.mean(*a).total_cmp(&study.mean(*b));
        let low = leaves.iter().copied().min_by(by);
        let high = leaves.iter().copied().max_by(by);
        low.into_iter().chain(high).collect()
    }
}

/// In plain words and The details of a decision tree.
pub fn decision_tree_story(study: &Study) -> (Vec<Value>, Vec<Value>) {
    (plain(study), details(study))
}

fn plain(study: &Study) -> Vec<Value> {
    let value = study.value;
    let tested = study.tested();
    let asks = study.question(0).is_some();
    let response = || ("response", study.response());
    let guess = || ("guess", study.guess());
    let n = count(f(&value["n"]));
    let what = if study.names.len() <= MOST_NAMES {
        m("plainTreData", &[("n", n), response(), ("names", list(study.names.to_vec()))])
    } else {
        m("plainTreDataMany", &[("n", n), response(), ("count", count(study.names.len() as f64))])
    };
    let mut out = vec![join(vec![p("plainTreIntro"), what])];

    // How well it does, against giving every row the same answer; what luck could explain is said first.
    let verdict = study.verdict();
    // Whether anything here is to be acted on.
    let doubtful = matches!(verdict, Verdict::Poor | Verdict::Luck | Verdict::OneGroup);
    let mut score = Vec::new();
    if !asks {
        score.push(if tested { m("plainTreNothing", &[guess(), response()]) } else { m("plainTreNothingOwn", &[guess()]) });
    } else {
        match (verdict, study.weighted()) {
            (Verdict::Poor, false) => out.insert(0, m("plainTreNoBetter", &[guess()])),
            (Verdict::Poor, true) => out.insert(0, p("plainTreNoBetterCost")),
            (Verdict::Luck, false) => out.insert(0, m("plainTreLuck", &[guess()])),
            (Verdict::Luck, true) => out.insert(0, p("plainTreLuckCost")),
            (Verdict::OneGroup, _) => out.insert(0, p("plainTreOneGroup")),
            (Verdict::Better | Verdict::Unknown, _) => {}
        }
    }
    let judged = if tested { &value["tested"] } else { &value["fitted"] };
    let of = f(if tested { &value["judgedOn"] } else { &value["grownOn"] });
    if asks {
        if tested {
            score.push(if study.folded() {
                m("plainTreFairFolds", &[("folds", count(f(&study.meta["folds"])))])
            } else {
                m("plainTreFairHeld", &[("n", count(of))])
            });
        }
        if let Some(classes) = study.classes {
            let right = of - f(&judged["wrong"]);
            let mut values = vec![("right", count(right)), ("n", count(of)), ("percent", percent(right / of))];
            // What the commonest class alone would get right among the rows judged.
            let (common, base, _) = study.commonest(judged);
            if tested {
                let guess = ("guess", study.class(common));
                values.extend([guess.clone(), ("base", count(base)), ("basePercent", percent(base / of))]);
                score.push(m("plainTreRight", &values));
                if study.weighted() {
                    score.push(p("plainTreWeighed"));
                }
                // And of the rarest class, which it misses altogether.
                let rarest =
                    (0..classes.len()).fold(0, |best, k| if study.rows_of(judged, k) < study.rows_of(judged, best) { k } else { best });
                let rows = study.rows_of(judged, rarest);
                if rows > 1.0 && rows < base {
                    let caught = count(f(&judged["table"][rarest][rarest]));
                    score.push(m("plainTreCaught", &[("n", count(rows)), ("class", study.class(rarest)), ("caught", caught), guess]));
                }
            } else {
                score.push(m("plainTreRightOwn", &values));
            }
        } else {
            let mae = ("mae", num("sig4", f(&judged["mae"])));
            let r2 = f(&judged["r2"]);
            score.push(if !tested {
                m("plainTreOffOwn", &[response(), mae])
            } else if r2 > 0.0 {
                m("plainTreOff", &[response(), mae, ("r2", num("fixed0", 100.0 * r2))])
            } else {
                m("plainTreOffNone", &[response(), mae])
            });
        }
    }
    out.push(join(score));

    // The rules, and the classes the tree never names.
    let leaves = study.leaves();
    if asks {
        let shown = telling(study);
        let mut said: Vec<Value> = shown.iter().map(|&k| rule_sentence(study, k)).collect();
        if study.weighted() && shown.iter().any(|&k| 2.0 * study.rows_in(k) <= f(&study.nodes[k]["count"])) {
            said.push(p("plainTreWhyFew"));
        }
        let rules = join(said);
        out.push(if shown.len() == leaves.len() {
            m(if doubtful { "plainTreRulesLuck" } else { "plainTreRulesAll" }, &[("rules", rules)])
        } else {
            let key = if doubtful { "plainTreRulesLuckSome" } else { "plainTreRulesSome" };
            m(key, &[("leaves", count(leaves.len() as f64)), ("rules", rules)])
        });
    }
    if let Some(classes) = study.classes.filter(|_| !study.weighted()) {
        let never = (0..classes.len())
            .filter(|&class| leaves.iter().all(|&k| study.class_of(k) != class))
            .min_by(|&a, &b| f(&value["classCounts"][a]).total_cmp(&f(&value["classCounts"][b])));
        if let Some(class) = never {
            out.push(m("plainTreNever", &[("class", study.class(class)), ("count", count(f(&value["classCounts"][class])))]));
        }
    }

    // What it asks about, and what that does not show.
    let ranked = study.ranked();
    if let Some(&(first, share)) = ranked.first().filter(|_| !doubtful) {
        let mut told = vec![match ranked.get(1) {
            Some(&(next, next_share)) => m(
                "plainTreMostThen",
                &[
                    ("name", study.names[first].clone()),
                    ("share", num("fixed0", 100.0 * share)),
                    ("next", study.names[next].clone()),
                    ("nextShare", num("fixed0", 100.0 * next_share)),
                ],
            ),
            None => m("plainTreMost", &[("name", study.names[first].clone()), ("share", num("fixed0", 100.0 * share))]),
        }];
        let unused: Vec<Value> =
            (0..study.names.len()).filter(|j| ranked.iter().all(|(own, _)| own != j)).map(|j| study.names[j].clone()).collect();
        if (1..=MOST_NAMES).contains(&unused.len()) {
            told.push(m(if unused.len() == 1 { "plainTreUnusedOne" } else { "plainTreUnused" }, &[("names", list(unused))]));
        }
        told.push(m("plainTreCause", &[response()]));
        if let Some(asked) = (0..study.nodes.len()).filter_map(|k| study.question(k)).find(|asked| asked["at"].is_number()) {
            told.push(m("plainTreCut", &[("at", Study::threshold(asked))]));
        }
        out.push(join(told));
    }
    if leaves.len() > LARGE && !doubtful {
        out.push(m("plainTreLarge", &[("leaves", count(leaves.len() as f64))]));
    }

    // The rows with no response.
    let predicted = value["predicted"].as_array().map_or(&[][..], Vec::as_slice);
    if asks && doubtful && !predicted.is_empty() {
        out.push(p("plainTreNewPoor"));
    } else if asks && !predicted.is_empty() {
        let mut told = vec![p("plainTreNew")];
        for row in predicted.iter().take(MOST_ROWS) {
            let k = size(&row["leaf"]).min(study.nodes.len() - 1);
            let at = ("row", count(f(&row["row"]) + 1.0));
            told.push(if study.classes.is_some() {
                let class = study.class_of(k);
                if study.weighted() {
                    let n = ("n", count(f(&study.nodes[k]["count"])));
                    m("plainTreNewCounts", &[at, ("class", study.class(class)), ("count", count(study.rows_in(k))), n])
                } else {
                    m("plainTreNewClass", &[at, ("class", study.class(class)), ("share", percent(study.shares_of_rows(k)[class]))])
                }
            } else {
                m("plainTreNewMean", &[at, ("mean", study.average(k))])
            });
            told.extend(study.beyond(row).map(|names| m("plainTreNewBeyond", &[("names", names)])));
        }
        if f(&value["predictedOf"]) > MOST_ROWS as f64 {
            told.push(m("plainTreNewMore", &[("count", count(f(&value["predictedOf"]) - MOST_ROWS as f64))]));
        }
        out.push(join(told));
    }
    out.extend(study.left_out("plainTreLeftOutOne", "plainTreLeftOut"));
    let next = match verdict {
        _ if !asks => "plainTreNextNone",
        Verdict::Poor => "plainTreNextNone",
        Verdict::Luck | Verdict::OneGroup => "plainTreNextLuck",
        Verdict::Better | Verdict::Unknown => "plainTreNext",
    };
    out.push(m(next, &[response()]));
    out
}

fn details(study: &Study) -> Vec<Value> {
    let (meta, value) = (study.meta, study.value);
    let n = ("n", count(f(&value["n"])));
    let limits = [
        ("minSplit", count(f(&meta["minSplit"]))),
        ("minLeaf", count(f(&meta["minLeaf"]))),
        ("full", count(f(&value["full"]["leaves"]))),
        ("response", study.response()),
        n,
    ];
    let mut grown = vec![if let Some(classes) = study.classes {
        let mut values = limits.to_vec();
        values.push(("g", count(classes.len() as f64)));
        m("detailsTreClasses", &values)
    } else {
        m("detailsTreNumbers", &limits)
    }];
    if meta["maxDepth"].is_number() {
        grown.push(m("detailsTreDepth", &[("depth", count(f(&meta["maxDepth"])))]));
    }
    let leveled = meta["levels"].as_array().is_some_and(|all| all.iter().any(Value::is_array));
    if let Some(classes) = study.classes {
        if classes.len() > 2 && leveled {
            grown.push(p("detailsTreManyLevels"));
        }
        let chances = value["chances"].as_array().map_or(Vec::new(), |all| all.iter().map(|chance| num("sig4", f(chance))).collect());
        let key = if study.weighted() { "detailsTrePrior" } else { "detailsTrePriorData" };
        grown.push(m(key, &[("chances", list(chances))]));
    }
    let mut out = vec![join(grown), p("detailsTreMissing")];

    let sizes = ("sizes", count(f(&value["full"]["sizes"])));
    let mut pruned = vec![m(if study.classes.is_some() { "detailsTrePruneClasses" } else { "detailsTrePruneNumbers" }, &[sizes])];
    if value["sizes"].as_array().is_some_and(|all| (all.len() as f64) < f(&value["full"]["sizes"])) {
        pruned.push(m("detailsTreMostLeaves", &[("most", count(200.0))]));
    }
    out.push(join(pruned));
    let seed = ("seed", num("number", f(&meta["seed"])));
    let folds = value["folds"].as_f64().unwrap_or(f(&meta["folds"]));
    let sized = |key: &str| m(key, &[("folds", count(folds)), seed.clone()]);
    let sized = || sized(if meta["groups"].is_string() { "detailsTreFoldsGroups" } else { "detailsTreFolds" });
    let mut judged = match meta["validation"].as_str() {
        Some("folds") => vec![sized()],
        Some("held") => vec![
            m("detailsTreHeldFolds", &[("judged", count(f(&value["judgedOn"]))), seed.clone(), ("grown", count(f(&value["grownOn"])))]),
            sized(),
        ],
        _ => vec![p("detailsTreNone")],
    };
    if study.tested() {
        if meta["groups"].is_string() {
            judged.push(m("detailsTreGroups", &[("groups", meta["groups"].clone())]));
        } else if study.classes.is_some() {
            judged.push(p("detailsTreStratified"));
        }
    }
    match (meta["size"].as_str(), value["limit"].as_f64()) {
        (Some("one-se"), Some(limit)) => judged.push(m("detailsTreOneSe", &[("limit", num("fixed4", limit))])),
        (Some("smallest"), Some(_)) => judged.push(p("detailsTreSmallest")),
        (Some("leaves"), _) => judged.push(p("detailsTreGiven")),
        _ => {}
    }
    out.push(join(judged));

    // The figure that judges it: not the table's, which the choice of size touched.
    let gain = &value["gain"];
    let mut score = Vec::new();
    if gain.is_object() {
        let tested = if study.classes.is_some() { f(&value["tested"]["error"]) } else { 1.0 - f(&gain["value"]) };
        let table = f(&value["sizes"][size(&value["chosen"])]["error"]);
        let key = match (study.folded(), meta["size"] == json!("leaves")) {
            (true, false) => "detailsTreNested",
            (true, true) => "detailsTreNestedGiven",
            _ => "detailsTreApart",
        };
        score.push(m(key, &[("error", num("fixed4", table)), ("tested", num("fixed4", tested))]));
        if gain["error"].is_number() {
            let (value, error) = (f(&gain["value"]), f(&gain["error"]));
            score.push(if study.classes.is_some() {
                m("detailsTreGainClasses", &[("gain", num("fixed4", value)), ("error", num("fixed4", error))])
            } else {
                m("detailsTreGainNumbers", &[("gain", percent(value)), ("error", percent(error))])
            });
            score.push(p("detailsTreRule"));
        }
    }
    if study.classes.is_some() {
        let on = if study.tested() { &value["tested"] } else { &value["fitted"] };
        let (common, base, of) = study.commonest(on);
        let guess = ("guess", study.class(common));
        score.push(m("detailsTreRight", &[("percent", percent(1.0 - f(&on["wrong"]) / of)), guess, ("base", percent(base / of))]));
    }
    if !score.is_empty() {
        out.push(join(score));
    }
    out.push(p(match (study.classes.is_some(), study.weighted()) {
        (true, true) => "detailsTreScore",
        (true, false) => "detailsTreChance",
        _ => "detailsTreRelative",
    }));
    out.push(p("detailsTreImportance"));
    out.push(p("detailsTreUnstable"));
    out
}
