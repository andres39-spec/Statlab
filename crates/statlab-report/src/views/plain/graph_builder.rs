//! In plain words and The details for the Graph builder (P10), with the words of its picture, its
//! tables and its readings.
//!
//! A picture of groups always shows some highest and some lowest, so the story says that a group
//! stands out only where the engine's check of it (`checks`) is rarer than luck allows once every
//! check of the picture is counted: a p-value below 0.05 over their number.

use serde_json::{Value, json};

use super::{chance, join, list, m, num, p, p_shown};
use crate::scripts::graph_builder::{is_counted, mean_of, named, y_name};

words! {
    // The picture's titles and axes.
    gbTitleBy: "{y} by {x}", "{y} por {x}";
    gbTitleAgainst: "{y} against {x}", "{y} contra {x}";
    gbTitleOrder: "{y} in the order of the rows", "{y} en el orden de las filas";
    gbTitleOf: "{y}", "{y}";
    gbMeanOf: "Mean of {name}", "Media de {name}";
    gbCount: "Count of rows", "Conteo de filas";
    gbValues: "Count of values", "Conteo de valores";
    gbRows: "Rows", "Filas";
    gbOrder: "Row", "Fila";
    gbLevel: "{name} {level}", "{name} {level}";
    // Under the picture: how to read it.
    gbKeyHistogram: "Each bar counts the values that fall in its range.", "Cada barra cuenta los valores que caen en su rango.";
    gbKeyDotplot: "Each dot is a value, stacked where values repeat; in a tall stack a dot stands for several.",
        "Cada punto es un valor, apilado donde los valores se repiten; en una pila alta un punto representa varios.";
    gbKeyBoxplot: "Each box holds the middle half of the values, with the line at the median; the whiskers reach the farthest values within 1.5 boxes, and dots lie beyond them.",
        "Cada caja abarca la mitad central de los valores, con la línea en la mediana; los bigotes llegan a los valores más lejanos dentro de 1.5 cajas, y los puntos quedan más allá.";
    gbKeyIndividual: "Each dot is a value, moved sideways where values repeat.", "Cada punto es un valor, corrido a un lado donde los valores se repiten.";
    gbKeyInterval: "Each dot is a mean, with its 95% confidence interval.", "Cada punto es una media, con su intervalo de confianza del 95%.";
    gbKeyBar: "Each bar's height is the number the axis names, from 0.", "La altura de cada barra es el número que nombra el eje, desde 0.";
    gbKeyScatter: "Each point is a row.", "Cada punto es una fila.";
    gbKeySeries: "The values in the order of the rows; a gap is a missing value.", "Los valores en el orden de las filas; un hueco es un valor faltante.";
    gbKeyMeans: "Each point is the number the axis names for one group.", "Cada punto es el número que nombra el eje para un grupo.";
    gbKeyMap: "Each cell takes the shade of the band its value falls in, as the key shows; an empty cell has no data.",
        "Cada celda toma el tono de la banda en que cae su valor, como muestra la clave; una celda vacía no tiene datos.";
    gbMeanMark: "The crossed diamond marks a group's mean.", "El rombo con cruz marca la media de un grupo.";
    gbSizeKey: "A larger point has a larger {name}.", "Un punto más grande tiene mayor {name}.";
    // Tips on the marks.
    gbTipCount: "{group}: {n}", "{group}: {n}";
    gbTipBar: "{group}: {n} from {from} to {to}", "{group}: {n} de {from} a {to}";
    gbTipN: "{group}: {value} (N = {n})", "{group}: {value} (N = {n})";
    gbTipBox: "{group}: Q1 {q1}, median {median}, Q3 {q3} (N = {n})", "{group}: Q1 {q1}, mediana {median}, Q3 {q3} (N = {n})";
    gbTipInterval: "{group}: mean {mean}, 95% CI {low} to {high} (N = {n})", "{group}: media {mean}, IC del 95% {low} a {high} (N = {n})";
    gbTipLine: "{group}: {y} = {intercept} {sign} {slope}·{x}", "{group}: {y} = {intercept} {sign} {slope}·{x}";
    // Tables.
    gbCaption: "The numbers behind each group", "Los números detrás de cada grupo";
    gbCaptionAll: "The numbers behind the picture", "Los números detrás de la gráfica";
    gbColumnY: "Column", "Columna";
    gbLinesCaption: "Fitted lines", "Líneas ajustadas";
    gbGroup: "Group", "Grupo";
    gbIntercept: "Intercept", "Ordenada";
    gbSlope: "Slope", "Pendiente";
    gbCorrelation: "Correlation, r", "Correlación, r";
    gbPanel: "Panel", "Panel";
    glossaryGbSlope: "how much the fitted line rises for each unit along the axis.", "cuánto sube la línea ajustada por cada unidad a lo largo del eje.";
    glossaryGbCorrelation: "how closely the points follow the line, from −1 through 0 (no line) to 1.",
        "qué tan de cerca siguen los puntos la línea, de −1 pasando por 0 (ninguna línea) a 1.";
    glossaryGbPanel: "a small copy of the picture for one part of the data, drawn like its neighbors so they compare.",
        "una copia pequeña de la gráfica para una parte de los datos, dibujada como sus vecinas para compararlas.";
    // Readings: what is drawn and what is not.
    gbReadRows: "Rows drawn: {n}.", "Filas dibujadas: {n}.";
    gbReadMissingOne: "1 row was left out: a column the picture uses has no value there.", "1 fila quedó fuera: una columna que usa la gráfica no tiene valor ahí.";
    gbReadMissing: "{k} rows were left out: a column the picture uses has no value there.", "{k} filas quedaron fuera: una columna que usa la gráfica no tiene valor ahí.";
    gbReadFilter: "Filter: {what}; rows it leaves out: {out}.", "Filtro: {what}; filas que deja fuera: {out}.";
    gbReadFilterOne: "Filter: {what}; it leaves out 1 row.", "Filtro: {what}; deja fuera 1 fila.";
    gbFilterLevels: "{name} is {levels}", "{name} es {levels}";
    gbFilterBetween: "{name} from {low} to {high}", "{name} de {low} a {high}";
    gbFilterFrom: "{name} at {low} or above", "{name} de {low} en adelante";
    gbFilterTo: "{name} at {high} or below", "{name} hasta {high}";
    gbMorePanels: "{k} more", "{k} más";
    gbReadOver: "A picture holds at most {most} panels, so these values of {name} are not drawn: {levels}. A filter can bring them in.",
        "Una gráfica admite a lo más {most} paneles, así que no se dibujan estos valores de {name}: {levels}. Un filtro puede traerlos.";
    gbReadThinned: "Many of the {all} points fall on one another, so {kept} are drawn; the lines and the numbers use them all.",
        "Muchos de los {all} puntos caen unos sobre otros, así que se dibujan {kept}; las líneas y los números los usan todos.";
    gbReadStretches: "The rows are too many to draw one by one: each stretch of them keeps its first, lowest, highest and last value, so no peak is lost.",
        "Las filas son demasiadas para dibujarlas una por una: cada tramo conserva su primer valor, el más bajo, el más alto y el último, así que no se pierde ningún pico.";
    gbReadCut: "The table shows the first {most} of {all} groups.", "La tabla muestra los primeros {most} de {all} grupos.";
    // In plain words: what the picture is.
    gbRowsWord: "the rows", "las filas";
    gbColumnWord: "column", "la columna";
    plainGbHistogram: "This picture shows how the values of {y} are spread. Each bar counts the values in its range, so the tall bars are where most of them lie.",
        "Esta gráfica muestra cómo se reparten los valores de {y}. Cada barra cuenta los valores de su rango, así que las barras altas están donde queda la mayoría.";
    plainGbDotplot: "This picture shows every value of {y} as a dot, stacked where values repeat, so the tall stacks are where most of them lie.",
        "Esta gráfica muestra cada valor de {y} como un punto, apilado donde los valores se repiten, así que las pilas altas están donde queda la mayoría.";
    plainGbBoxplot: "This picture sums up the values of {y} as boxes. Each box holds the middle half of a group's values and the line in it is the median, the value in the middle; dots on their own lie far from the rest.",
        "Esta gráfica resume los valores de {y} con cajas. Cada caja abarca la mitad central de los valores de un grupo y su línea es la mediana, el valor de en medio; los puntos sueltos quedan lejos del resto.";
    plainGbIndividual: "This picture shows every value of {y} as a dot, group by group, so nothing is hidden behind an average.",
        "Esta gráfica muestra cada valor de {y} como un punto, grupo por grupo, así que nada queda escondido detrás de un promedio.";
    plainGbInterval: "This picture shows the average of {y} in each group as a dot, with a bar for the range where the group's true average most likely lies: a way of drawing it that catches the true one about 95 times in 100. A long bar means few values or widely scattered ones.",
        "Esta gráfica muestra el promedio de {y} en cada grupo como un punto, con una barra para el rango donde más probablemente está el promedio verdadero del grupo: una forma de trazarla que atrapa al verdadero unas 95 veces de cada 100. Una barra larga significa pocos valores o valores muy dispersos.";
    plainGbBar: "This picture shows {what}, one bar for each group. The bars start at zero, so a bar twice as tall stands for twice as much.",
        "Esta gráfica muestra {what}, una barra para cada grupo. Las barras empiezan en cero, así que una barra del doble de alto representa el doble.";
    plainGbMeans: "This picture shows {what}, one point for each group. The axis covers only the range of the points, so read how far apart they are from its numbers, not from the look of the picture.",
        "Esta gráfica muestra {what}, un punto para cada grupo. El eje cubre solo el rango de los puntos, así que lee en sus números qué tan separados están, no en el aspecto de la gráfica.";
    plainGbMap: "This map shows {what} for every pairing of {x}, across, with {color}, down the side. Each cell's shade tells how high its number is, and the key says what range each shade covers.",
        "Este mapa muestra {what} para cada combinación de {x}, a lo ancho, con {color}, a un lado. El tono de cada celda dice qué tan alto es su número, y la clave dice qué rango cubre cada tono.";
    plainGbScatter: "This picture sets {y} against {x}, one point for each row, to see whether the two go together.",
        "Esta gráfica pone {y} contra {x}, un punto por fila, para ver si van juntos.";
    plainGbSeries: "This picture shows {y} in the order of the rows, to see whether the values drift, jump or swing over time.",
        "Esta gráfica muestra {y} en el orden de las filas, para ver si los valores se van, saltan u oscilan con el tiempo.";
    plainGbColor: "Each color is one {color}.", "Cada color es un valor de {color}.";
    plainGbColumns: "Each color is one column.", "Cada color es una columna.";
    plainGbPanels: "Each panel holds one {panel}, all drawn on the same scales, so heights compare from panel to panel.",
        "Cada panel tiene un valor de {panel}, todos con las mismas escalas, así que las alturas se comparan de panel a panel.";
    plainGbPanelsFree: "Each panel holds one {panel} on scales of its own, so compare the shapes from panel to panel, not the heights.",
        "Cada panel tiene un valor de {panel} con sus propias escalas, así que compara las formas de panel a panel, no las alturas.";
    // In plain words: what stands out.
    plainGbYes: "{y} by {factor}: {high} averages highest, {top}, and {low} lowest, {bottom}. If {factor} made no difference, averages this far apart would turn up {chance}, so the data give good reason to conclude that they really differ.",
        "{y} por {factor}: {high} tiene el promedio más alto, {top}, y {low} el más bajo, {bottom}. Si {factor} no hiciera diferencia, promedios así de separados aparecerían {chance}, así que los datos dan buenas razones para concluir que de verdad difieren.";
    plainGbNo: "{y} by {factor}: the averages run from {bottom} ({low}) to {top} ({high}). Even if {factor} made no difference, averages this far apart would turn up {chance}, so do not read anything into them yet; that is not proof that they are equal.",
        "{y} por {factor}: los promedios van de {bottom} ({low}) a {top} ({high}). Aunque {factor} no hiciera diferencia, promedios así de separados aparecerían {chance}, así que todavía no saques nada de ellos; eso no prueba que sean iguales.";
    plainGbUp: "{y} tends to rise as {x} rises{inside}. If the two had nothing to do with each other, points lined up this well would turn up {chance}, so the data give good reason to conclude that they go together.",
        "{y} tiende a subir cuando sube {x}{inside}. Si no tuvieran nada que ver, puntos así de alineados aparecerían {chance}, así que los datos dan buenas razones para concluir que van juntos.";
    plainGbDown: "{y} tends to fall as {x} rises{inside}. If the two had nothing to do with each other, points lined up this well would turn up {chance}, so the data give good reason to conclude that they go together.",
        "{y} tiende a bajar cuando sube {x}{inside}. Si no tuvieran nada que ver, puntos así de alineados aparecerían {chance}, así que los datos dan buenas razones para concluir que van juntos.";
    plainGbNoLine: "{y} shows no clear rise or fall with {x}{inside}: points lined up at least this well would turn up {chance} by luck alone. A curve could still be there, so look at the shape of the cloud.",
        "{y} no sube ni baja con claridad con {x}{inside}: puntos al menos así de alineados aparecerían {chance} por puro azar. Aun así podría haber una curva, así que mira la forma de la nube.";
    gbInside: ", looking inside each group on its own", ", mirando dentro de cada grupo por separado";
    plainGbEvenYes: "Of {x}, {high} turns up most, {top}, and {low} least, {bottom}. If each were as common as the rest, counts this uneven would turn up {chance}, so the data give good reason to conclude that some really are more common.",
        "De {x}, {high} aparece más, {top}, y {low} menos, {bottom}. Si todos fueran igual de comunes, conteos así de disparejos aparecerían {chance}, así que los datos dan buenas razones para concluir que algunos de verdad son más comunes.";
    plainGbEvenNo: "Of {x}, {high} turns up most, {top}, and {low} least, {bottom}. Even if each were as common as the rest, counts this uneven would turn up {chance}, so do not read a favorite into them yet.",
        "De {x}, {high} aparece más, {top}, y {low} menos, {bottom}. Aunque todos fueran igual de comunes, conteos así de disparejos aparecerían {chance}, así que todavía no veas un favorito en ellos.";
    plainGbLinkedYes: "The mix of {color} changes with {x}. If the two had nothing to do with each other, mixes this different would turn up {chance}, so the data give good reason to conclude that they are linked.",
        "La mezcla de {color} cambia con {x}. Si no tuvieran nada que ver, mezclas así de distintas aparecerían {chance}, así que los datos dan buenas razones para concluir que están ligados.";
    plainGbLinkedNo: "The mix of {color} looks much alike for every {x}: differences like these would turn up {chance} by luck alone, so there is no clear sign that the two are linked.",
        "La mezcla de {color} se ve muy parecida para cada {x}: diferencias como estas aparecerían {chance} por puro azar, así que no hay una señal clara de que estén ligados.";
    plainGbCannot: "There is too little data, or too little spread in it, to weigh {what} against luck.",
        "Hay muy pocos datos, o muy poca variación en ellos, para comparar {what} con el azar.";
    gbBy: "{y} by {factor}", "{y} por {factor}";
    plainGbOthers: "The other comparisons, {k} of them, show no difference that luck does not often bring.",
        "Las otras comparaciones, {k} en total, no muestran ninguna diferencia que el azar no traiga a menudo.";
    plainGbNone: "None of the picture's {k} comparisons shows a difference that luck does not often bring, which is not proof that the groups are equal.",
        "Ninguna de las {k} comparaciones de la gráfica muestra una diferencia que el azar no traiga a menudo, lo que no prueba que los grupos sean iguales.";
    plainGbMoreYes: "Comparisons that stand out as clearly but are not told here: {k}. The table has their averages.",
        "Comparaciones que sobresalen con la misma claridad y no se cuentan aquí: {k}. La tabla tiene sus promedios.";
    plainGbTries: "The picture makes {k} comparisons at once, and luck gets a try at each, so one counts here only when it is rarer than usual.",
        "La gráfica hace {k} comparaciones a la vez, y el azar tiene una oportunidad en cada una, así que aquí una cuenta solo cuando es más rara de lo usual.";
    plainGbTangled: "Each comparison looks at one column by itself. If the groups were not run under like conditions, a difference seen under one name may belong to another, so check how the groups were run before you name a cause.",
        "Cada comparación mira una sola columna. Si los grupos no se corrieron en condiciones parecidas, una diferencia vista bajo un nombre puede ser de otro, así que revisa cómo se corrieron los grupos antes de nombrar una causa.";
    plainGbSameUnits: "Comparing the columns only makes sense if they measure the same thing in the same units.",
        "Comparar las columnas solo tiene sentido si miden lo mismo en las mismas unidades.";
    plainGbNoCheck: "The picture alone does not say whether the differences are more than luck: some group is always highest.",
        "La gráfica por sí sola no dice si las diferencias son más que azar: siempre hay un grupo más alto.";
    plainGbSeriesLook: "Runs of values on one side, steady climbs and sudden jumps are worth a look, but ordinary scatter makes small ones too. A control chart, which draws the values in time order with the limits expected of ordinary scatter, tells the two apart.",
        "Las rachas de valores de un mismo lado, las subidas constantes y los saltos merecen una mirada, pero la variación ordinaria también hace pequeños. Una gráfica de control, que dibuja los valores en orden de tiempo con los límites esperados de la variación ordinaria, distingue unos de otros.";
    plainGbFew: "Some groups have fewer than 5 values: one odd value can move their picture, so trust them less.",
        "Algunos grupos tienen menos de 5 valores: un valor raro puede mover su gráfica, así que confía menos en ellos.";
    plainGbLeftOut: "Not everything is drawn: the notes with this picture say what was left out and why.",
        "No todo está dibujado: las notas de esta gráfica dicen qué quedó fuera y por qué.";
    plainGbNextYes: "Next: look at the values behind what stands out, and check it on new data or with the test made for it before you act on it.",
        "Siguiente paso: mira los valores detrás de lo que sobresale, y compruébalo con datos nuevos o con la prueba hecha para eso antes de actuar.";
    plainGbNextNo: "Next: if a difference matters to you, take more data where the picture is thin, or run the test made for it on the same columns.",
        "Siguiente paso: si una diferencia te importa, toma más datos donde la gráfica tiene pocos, o haz la prueba hecha para eso con las mismas columnas.";
    plainGbNextLook: "Next: look at the picture for groups, gaps and odd values, and add a column for color or panels to see what goes with them.",
        "Siguiente paso: busca en la gráfica grupos, huecos y valores raros, y agrega una columna para color o paneles para ver con qué van.";
    // The details.
    detailsGbHistogram: "Histogram: bars of equal width centered on round numbers, about √n of them (5 to 25) and never narrower than the data's resolution, the same edges for every group that shares a scale; a value on an edge counts in the bar to its right.",
        "Histograma: barras de igual ancho centradas en números redondos, unas √n (de 5 a 25) y nunca más angostas que la resolución de los datos, con los mismos bordes para cada grupo que comparte escala; un valor sobre un borde cuenta en la barra de su derecha.";
    detailsGbDotplot: "Dotplot: values stack in intervals as wide as the data's resolution, or the smallest of 1, 2 or 5 times a power of 10 that is at least 1/60 of the range, the same for every group that shares a scale.",
        "Gráfica de puntos: los valores se apilan en intervalos del ancho de la resolución de los datos, o del menor de 1, 2 o 5 por una potencia de 10 que sea al menos 1/60 del rango, el mismo para cada grupo que comparte escala.";
    detailsGbBoxplot: "Boxplot: quartiles at rank (n + 1)p; whiskers to the farthest values within 1.5 × IQR of the box (Tukey, 1977), the values beyond them drawn on their own.",
        "Gráfica de caja: cuartiles en el rango (n + 1)p; bigotes a los valores más lejanos dentro de 1.5 × RIC de la caja (Tukey, 1977), y los valores más allá dibujados por separado.";
    detailsGbIndividual: "Individual values: every value drawn; the sideways shift only keeps ties apart and carries no number.",
        "Valores individuales: se dibuja cada valor; el corrimiento a los lados solo separa los empates y no lleva ningún número.";
    detailsGbInterval: "Intervals: x̄ ± t(0.975, n − 1)·s/√n for each group from its own s, not pooled; two intervals may overlap a little and the means still differ.",
        "Intervalos: x̄ ± t(0.975, n − 1)·s/√n para cada grupo con su propia s, sin combinar; dos intervalos pueden traslaparse un poco y aun así diferir las medias.";
    detailsGbSummary: "Each mark is one statistic of its group's values: {what}.", "Cada marca es un estadístico de los valores de su grupo: {what}.";
    detailsGbCounts: "Each mark counts the rows that hold its categories.", "Cada marca cuenta las filas que tienen sus categorías.";
    detailsGbBands: "The map's bands part at the multiples of the smallest round step (1, 2, 2.5 or 5 times a power of 10) that leaves at most 6 breaks inside the range; a value on a break belongs to the band above it.",
        "Las bandas del mapa se separan en los múltiplos del menor paso redondo (1, 2, 2.5 o 5 por una potencia de 10) que deja a lo más 6 cortes dentro del rango; un valor sobre un corte pertenece a la banda de arriba.";
    detailsGbScatter: "Scatterplot: one point a row with both values; the fitted lines are least squares of {y} on {x} within each group.",
        "Gráfica de dispersión: un punto por fila con ambos valores; las líneas ajustadas son mínimos cuadrados de {y} sobre {x} dentro de cada grupo.";
    detailsGbSeries: "Series: each row's place among the rows drawn, from 1; a missing value breaks the line. No test is made: neighboring values are seldom independent, which the comparisons of means below other graphs assume.",
        "Serie: el lugar de cada fila entre las dibujadas, desde 1; un valor faltante corta la línea. No se hace ninguna prueba: los valores vecinos rara vez son independientes, como suponen las comparaciones de medias de otras gráficas.";
    detailsGbNumbers: "The table's means take a second pass that corrects rounding, the medians stand at rank (n + 1)/2 and the standard deviations have n − 1 in the denominator.",
        "Las medias de la tabla llevan una segunda pasada que corrige el redondeo, las medianas están en el rango (n + 1)/2 y las desviaciones estándar llevan n − 1 en el denominador.";
    detailsGbWelch: "Comparisons of means: Welch's analysis of variance on one factor at a time, every row taken whatever its other factors, groups of one value left out and no equal variances assumed. It takes the values as independent and roughly normal; it does not separate factors that go together, which General linear model does.",
        "Comparaciones de medias: análisis de varianza de Welch con un factor a la vez, tomando cada fila sin importar sus otros factores, dejando fuera los grupos de un valor y sin suponer varianzas iguales. Toma los valores como independientes y más o menos normales; no separa factores que van juntos, lo que sí hace Modelo lineal general.";
    detailsGbLine: "The slope on {x}: one slope for every group, each group about its own means (an analysis of covariance's common slope), tested by Student's t.",
        "La pendiente con {x}: una sola pendiente para todos los grupos, cada uno alrededor de sus propias medias (la pendiente común de un análisis de covarianza), probada con la t de Student.";
    detailsGbChi: "Counts: Pearson's chi-square, against equal shares for one factor and against independence for two, made only where every expected count is 5 or more.",
        "Conteos: chi-cuadrada de Pearson, contra partes iguales con un factor y contra independencia con dos, solo donde cada conteo esperado es de 5 o más.";
    detailsGbF: "{name}: F({df1}, {df2}) = {statistic}, p = {p}.", "{name}: F({df1}, {df2}) = {statistic}, p = {p}.";
    detailsGbT: "{name}: t({df}) = {statistic}, r = {r}, p = {p}.", "{name}: t({df}) = {statistic}, r = {r}, p = {p}.";
    detailsGbExact: "{name}: r = {r}, an exact line.", "{name}: r = {r}, una línea exacta.";
    detailsGbX2: "{name}: χ²({df}) = {statistic}, p = {p}.", "{name}: χ²({df}) = {statistic}, p = {p}.";
    detailsGbNone: "{name}: not tested.", "{name}: sin prueba.";
    detailsGbMore: "The other {k} comparisons are in the Show-code Python's checks.", "Las otras {k} comparaciones están en las comprobaciones (checks) del Python de Mostrar código.";
    detailsGbBonferroni: "With {k} comparisons, Bonferroni's bound reads each against 0.05/{k} = {alpha}, so that a picture of nothing but chance stands out at most 5 times in 100.",
        "Con {k} comparaciones, la cota de Bonferroni lee cada una contra 0.05/{k} = {alpha}, para que una gráfica de puro azar sobresalga a lo más 5 veces en 100.";
    detailsGbOne: "The comparison is read against 0.05.", "La comparación se lee contra 0.05.";
    detailsGbNoTest: "No test is made of this statistic: the comparisons are of means, counts and lines.",
        "No se hace ninguna prueba de este estadístico: las comparaciones son de medias, conteos y líneas.";
    detailsGbChosen: "A picture tried many ways until something shows is itself a search: confirm what it suggests on data it was not drawn from.",
        "Probar una gráfica de muchas formas hasta que algo aparezca es en sí una búsqueda: confirma lo que sugiera con datos con los que no se dibujó.";
    detailsGbSharedScale: "The panels share their scales: across for every panel, up for the panels of one column.",
        "Los paneles comparten sus escalas: la horizontal entre todos, la vertical entre los paneles de una misma columna.";
    detailsGbFreeScale: "Each panel has scales, bars and bands of its own.", "Cada panel tiene sus propias escalas, barras y bandas.";
    detailsGbReference: "References: Cleveland, The Elements of Graphing Data (1994); Welch, \"On the Comparison of Several Mean Values\", Biometrika 38 (1951), 330–336.",
        "Referencias: Cleveland, The Elements of Graphing Data (1994); Welch, \"On the Comparison of Several Mean Values\", Biometrika 38 (1951), 330–336.";
}

/// The comparisons told one by one: those that stand out, and those that do not.
const TOLD: (usize, usize) = (6, 3);

/// The name of a comparison's factor: the column's, or "column" for several Y columns by color.
fn factor_name(meta: &Value, role: &str) -> Value {
    match meta[role]["name"].as_str() {
        Some(name) if !name.is_empty() => json!(name),
        _ => p("gbColumnWord"),
    }
}

/// The names of the columns drawn, as a list: "Thickness and Weight", or "the rows".
fn ys(meta: &Value) -> Value {
    let names = meta["names"].as_array().map(Vec::as_slice).unwrap_or_default();
    if names.is_empty() {
        return p("gbRowsWord");
    }
    let mut shown: Vec<Value> = names.iter().take(6).map(|name| m("testText", &[("text", name.clone())])).collect();
    if names.len() > 6 {
        shown.push(m("gbMorePanels", &[("k", json!((names.len() - 6).to_string()))]));
    }
    list(shown)
}

/// One comparison as plain words tell it, and whether it stands out.
fn told(meta: &Value, check: &Value, count: usize) -> (Value, Option<bool>) {
    let of = check["of"].as_str().unwrap_or_default();
    let y = check["y"].as_u64().unwrap_or(0) as usize;
    let name = y_name(meta, &check["y"]);
    let across = meta["across"]["name"].clone();
    let role = match of {
        "even" => "x",
        "linked" | "line" => "color",
        role => role,
    };
    let what = match of {
        "line" => m("gbBy", &[("y", name.clone()), ("factor", across.clone())]),
        "even" => p("gbCount"),
        "linked" => m("gbBy", &[("y", factor_name(meta, "color")), ("factor", factor_name(meta, "x"))]),
        _ => m("gbBy", &[("y", name.clone()), ("factor", factor_name(meta, role))]),
    };
    let Some(probability) = check["p"].as_f64() else { return (m("plainGbCannot", &[("what", what)]), None) };
    let yes = probability < 0.05 / count as f64;
    let chance = ("chance", chance(probability));
    let end = |key: &str| {
        let level = named(meta, role, &check[key]["level"]).unwrap_or(Value::Null);
        let value = &check[key]["value"];
        (level, if of == "even" { num("count", value.as_f64().unwrap_or(0.0)) } else { mean_of(meta, y, value) })
    };
    let message = match of {
        "line" => {
            let inside = if check["groups"].as_u64().unwrap_or(1) > 1 { p("gbInside") } else { p("plainEmpty") };
            let key = match (yes, check["r"].as_f64().unwrap_or(0.0) > 0.0) {
                (true, true) => "plainGbUp",
                (true, false) => "plainGbDown",
                _ => "plainGbNoLine",
            };
            m(key, &[("y", name), ("x", across), ("inside", inside), chance])
        }
        "linked" => {
            let key = if yes { "plainGbLinkedYes" } else { "plainGbLinkedNo" };
            m(key, &[("color", factor_name(meta, "color")), ("x", factor_name(meta, "x")), chance])
        }
        _ => {
            let ((high, top), (low, bottom)) = (end("high"), end("low"));
            let ends = [("high", high), ("top", top), ("low", low), ("bottom", bottom), chance];
            if of == "even" {
                let mut values = vec![("x", factor_name(meta, "x"))];
                values.extend(ends);
                m(if yes { "plainGbEvenYes" } else { "plainGbEvenNo" }, &values)
            } else {
                let mut values = vec![("y", name), ("factor", factor_name(meta, role))];
                values.extend(ends);
                m(if yes { "plainGbYes" } else { "plainGbNo" }, &values)
            }
        }
    };
    (message, Some(yes))
}

/// One comparison's numbers, for The details.
fn numbers(meta: &Value, check: &Value) -> Value {
    let of = check["of"].as_str().unwrap_or_default();
    let name = match of {
        "even" => factor_name(meta, "x"),
        "linked" => m("gbBy", &[("y", factor_name(meta, "color")), ("factor", factor_name(meta, "x"))]),
        "line" => m("gbBy", &[("y", y_name(meta, &check["y"])), ("factor", meta["across"]["name"].clone())]),
        role => m("gbBy", &[("y", y_name(meta, &check["y"])), ("factor", factor_name(meta, role))]),
    };
    let df = |k: usize| num("sig4", check["DF"][k].as_f64().unwrap_or(f64::NAN));
    let number = |key: &str| check[key].as_f64().unwrap_or(f64::NAN);
    let (statistic, probability) = (num("sig4", number("statistic")), p_shown(number("p")));
    match (check["p"].is_null(), of) {
        (true, _) => m("detailsGbNone", &[("name", name)]),
        (_, "line") if check["statistic"].is_null() => m("detailsGbExact", &[("name", name), ("r", num("fixed3", number("r")))]),
        (_, "line") => m(
            "detailsGbT",
            &[("name", name), ("df", df(0)), ("statistic", statistic), ("r", num("fixed3", number("r"))), ("p", probability)],
        ),
        (_, "even" | "linked") => m("detailsGbX2", &[("name", name), ("df", df(0)), ("statistic", statistic), ("p", probability)]),
        _ => m("detailsGbF", &[("name", name), ("df1", df(0)), ("df2", df(1)), ("statistic", statistic), ("p", probability)]),
    }
}

/// In plain words and The details of the Graph builder's picture.
pub fn graph_builder_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let kind = meta["kind"].as_str().unwrap_or_default();
    let statistic = meta["statistic"].as_str().unwrap_or("mean");
    let counted = is_counted(meta);
    let summary = matches!(kind, "bar" | "means" | "map");
    let has = |role: &str| !meta[role].is_null();
    let y = ys(meta);
    let what = if meta["names"].as_array().is_none_or(Vec::is_empty) {
        p("plainHmRows")
    } else {
        let key = match statistic {
            "median" => "plainHmMedian",
            "sum" => "plainHmSum",
            "count" => "plainHmCount",
            "minimum" => "plainHmMinimum",
            "maximum" => "plainHmMaximum",
            "stdev" => "plainHmStdev",
            _ => "plainHmMean",
        };
        m(key, &[("name", y.clone())])
    };

    // What the picture is and how to read it.
    let mut opening = vec![match kind {
        "histogram" => m("plainGbHistogram", &[("y", y.clone())]),
        "dotplot" => m("plainGbDotplot", &[("y", y.clone())]),
        "boxplot" => m("plainGbBoxplot", &[("y", y.clone())]),
        "individual" => m("plainGbIndividual", &[("y", y.clone())]),
        "interval" => m("plainGbInterval", &[("y", y.clone())]),
        "bar" => m("plainGbBar", &[("what", what.clone())]),
        "means" => m("plainGbMeans", &[("what", what.clone())]),
        "map" => m("plainGbMap", &[("what", what.clone()), ("x", factor_name(meta, "x")), ("color", factor_name(meta, "color"))]),
        "scatter" => m("plainGbScatter", &[("y", y.clone()), ("x", meta["across"]["name"].clone())]),
        _ => m("plainGbSeries", &[("y", y.clone())]),
    }];
    if meta["overlay"] == true {
        opening.push(p("plainGbColumns"));
    } else if has("color") && kind != "map" {
        opening.push(m("plainGbColor", &[("color", factor_name(meta, "color"))]));
    }
    if has("panel") {
        let key = if meta["shared"] == true { "plainGbPanels" } else { "plainGbPanelsFree" };
        opening.push(m(key, &[("panel", factor_name(meta, "panel"))]));
    }
    let mut plain = vec![join(opening)];

    // What stands out, and what does not.
    let checks = value["checks"].as_array().map(Vec::as_slice).unwrap_or_default();
    let tested = checks.iter().filter(|check| check["p"].is_number()).count();
    let all: Vec<(Value, Option<bool>)> = checks.iter().map(|check| told(meta, check, checks.len())).collect();
    let of = |wanted: Option<bool>| all.iter().filter(move |(_, yes)| *yes == wanted).map(|(message, _)| message.clone());
    let (yes, no, cannot) = (of(Some(true)).count(), of(Some(false)).count(), of(None).count());
    plain.extend(of(Some(true)).take(TOLD.0));
    if yes > TOLD.0 {
        plain.push(m("plainGbMoreYes", &[("k", num("count", (yes - TOLD.0) as f64))]));
    }
    if no > TOLD.1 && yes + no > TOLD.1 + 1 {
        let key = if yes > 0 { "plainGbOthers" } else { "plainGbNone" };
        plain.push(m(key, &[("k", num("count", no as f64))]));
    } else {
        plain.extend(of(Some(false)));
    }
    plain.extend(of(None).take(2));
    let mut care = Vec::new();
    if checks.len() > 1 && tested > 0 {
        care.push(m("plainGbTries", &[("k", num("count", checks.len() as f64))]));
    }
    let roles = ["x", "color", "panel"].iter().filter(|role| has(role)).count() + usize::from(kind == "scatter");
    if yes > 0 && roles > 1 && !counted {
        care.push(p("plainGbTangled"));
    }
    if meta["overlay"] == true && !checks.is_empty() {
        care.push(p("plainGbSameUnits"));
    }
    if kind == "series" {
        care.push(p("plainGbSeriesLook"));
    } else if checks.is_empty() && roles > 0 {
        care.push(p("plainGbNoCheck"));
    }
    let groups = value["panels"].as_array().into_iter().flatten().filter_map(|panel| panel["groups"].as_array()).flatten();
    if !counted && kind != "series" && groups.clone().any(|group| group["N"].as_u64().is_some_and(|n| n < 5)) {
        care.push(p("plainGbFew"));
    }
    if value["over"].as_array().is_some_and(|over| !over.is_empty()) || value["missing"] != 0 || has("filter") {
        care.push(p("plainGbLeftOut"));
    }
    if !care.is_empty() {
        plain.push(join(care));
    }
    plain.push(p(if yes > 0 {
        "plainGbNextYes"
    } else if no + cannot > 0 {
        "plainGbNextNo"
    } else {
        "plainGbNextLook"
    }));

    // The details: how the marks and the numbers are worked out.
    let mut marks = vec![match kind {
        "histogram" => p("detailsGbHistogram"),
        "dotplot" => p("detailsGbDotplot"),
        "boxplot" => p("detailsGbBoxplot"),
        "individual" => p("detailsGbIndividual"),
        "interval" => p("detailsGbInterval"),
        "scatter" => m("detailsGbScatter", &[("y", y), ("x", meta["across"]["name"].clone())]),
        "series" => p("detailsGbSeries"),
        _ if what["key"] == "plainHmRows" => p("detailsGbCounts"),
        _ => m("detailsGbSummary", &[("what", what)]),
    }];
    if kind == "map" {
        marks.push(p("detailsGbBands"));
    }
    if value["panels"].as_array().is_some_and(|panels| panels.len() > 1) {
        marks.push(p(if meta["shared"] == true { "detailsGbSharedScale" } else { "detailsGbFreeScale" }));
    }
    let mut details = vec![join(marks)];
    if meta["names"].as_array().is_some_and(|names| !names.is_empty()) {
        details.push(p("detailsGbNumbers"));
    }
    if checks.is_empty() {
        if summary && statistic != "mean" && statistic != "count" {
            details.push(p("detailsGbNoTest"));
        }
    } else {
        let mut method = Vec::new();
        if checks.iter().any(|check| check["of"] == "line") {
            method.push(m("detailsGbLine", &[("x", meta["across"]["name"].clone())]));
        }
        if checks.iter().any(|check| matches!(check["of"].as_str(), Some("x" | "color" | "panel"))) {
            method.push(p("detailsGbWelch"));
        }
        if counted {
            method.push(p("detailsGbChi"));
        }
        details.push(join(method));
        let mut results: Vec<Value> = checks.iter().take(12).map(|check| numbers(meta, check)).collect();
        if checks.len() > 12 {
            results.push(m("detailsGbMore", &[("k", num("count", (checks.len() - 12) as f64))]));
        }
        details.push(join(results));
        details.push(if checks.len() > 1 {
            m("detailsGbBonferroni", &[("k", num("count", checks.len() as f64)), ("alpha", num("sig4", 0.05 / checks.len() as f64))])
        } else {
            p("detailsGbOne")
        });
        details.push(p("detailsGbChosen"));
    }
    details.push(p("detailsGbReference"));
    (plain, details)
}
