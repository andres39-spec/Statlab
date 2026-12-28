//! In plain words and The details for the ANOVA menu (P2d): one-way ANOVA, analysis of means, the
//! test for equal variances, and the main effects and interaction plots. The readers write them
//! into the saved result.

use serde_json::{Value, json};

use super::{alpha_of, chance, cutoff, join, list, m, num, p, p_detail, p_value};

words! {
    plainAnovaValues: "the values", "los valores";
    plainAnovaAsk: "You asked whether {groups} have the same true average of {response}.", "Preguntaste si {groups} tienen el mismo promedio verdadero de {response}.";
    plainAnovaSeen: "Their averages run from {low} ({lowName}) to {high} ({highName}).", "Sus promedios van de {low} ({lowName}) a {high} ({highName}).";
    plainAnovaYes: "So the answer is no: the data give good reason to conclude that at least one group's true average differs from the rest.", "Así que la respuesta es no: los datos dan buenas razones para concluir que el promedio verdadero de al menos un grupo es diferente del de los demás.";
    plainAnovaNo: "These data can't show that the groups differ: gaps like these could come from luck alone.", "Estos datos no alcanzan para mostrar que los grupos sean diferentes: diferencias así podrían deberse solo al azar.";
    plainAnovaHowSure: "How sure is that? The p-value tells you: it is the chance of averages at least this far apart from luck alone, if every group had the same true average. Here it is {p}, so luck alone would give gaps like these {chance}.", "¿Qué tan seguro es eso? El valor p te lo dice: es la probabilidad de ver promedios al menos así de separados solo por azar, si todos los grupos tuvieran el mismo promedio verdadero. Aquí es {p}, así que el puro azar daría diferencias así {chance}.";
    plainAnovaShare: "The groups account for {share}% of the spread in {response}; the rest is variation within each group.", "Los grupos explican el {share}% de la dispersión de {response}; el resto es variación dentro de cada grupo.";
    // Results saved before the comparisons named their method keep these two.
    plainAnovaPairsDiffer: "Comparing the groups two at a time, these pairs differ: {pairs}.", "Al comparar los grupos de dos en dos, estas parejas son diferentes: {pairs}.";
    plainAnovaNoPairs: "Comparing the groups two at a time, no two can be told apart.", "Al comparar los grupos de dos en dos, no se puede distinguir ninguna pareja.";
    plainAnovaPairsDifferBy: "Comparing the groups two at a time by {method}'s method, these pairs differ: {pairs}.", "Al comparar los grupos de dos en dos por el método de {method}, estas parejas son diferentes: {pairs}.";
    plainAnovaNoPairsBy: "Comparing the groups two at a time by {method}'s method, no two can be told apart.", "Al comparar los grupos de dos en dos por el método de {method}, no se puede distinguir ninguna pareja.";
    plainAnovaTukey: "Tukey", "Tukey";
    plainAnovaFisher: "Fisher", "Fisher";
    plainAnovaGames: "Games and Howell", "Games y Howell";
    plainAnovaFamily: "Those comparisons keep the chance of even one false alarm, across all the pairs together, at your cutoff.", "Esas comparaciones mantienen la probabilidad de aunque sea una falsa alarma, sumando todas las parejas, en tu umbral.";
    plainAnovaEach: "Those comparisons judge each pair on its own, so with many pairs one may look different by luck alone.", "Esas comparaciones juzgan cada pareja por separado, así que con muchas parejas alguna puede verse diferente solo por azar.";
    plainDunnettDiffer: "Against {control}, the group you named as the reference, the data give good reason to conclude that these have a different true average: {names}.", "Frente a {control}, el grupo que elegiste como referencia, los datos dan buenas razones para concluir que estos tienen un promedio verdadero distinto: {names}.";
    plainDunnettAbove: "Against {control}, the group you named as the reference, the data give good reason to conclude that these have a higher true average: {names}.", "Frente a {control}, el grupo que elegiste como referencia, los datos dan buenas razones para concluir que estos tienen un promedio verdadero más alto: {names}.";
    plainDunnettBelow: "Against {control}, the group you named as the reference, the data give good reason to conclude that these have a lower true average: {names}.", "Frente a {control}, el grupo que elegiste como referencia, los datos dan buenas razones para concluir que estos tienen un promedio verdadero más bajo: {names}.";
    plainDunnettBoth: "Of those, {higher} averaged higher than {control} and {lower} lower.", "De esos, {higher} promedió más que {control} y {lower} menos.";
    plainDunnettAllAbove: "All of those averaged higher than {control}.", "Todos esos promediaron más que {control}.";
    plainDunnettAllBelow: "All of those averaged lower than {control}.", "Todos esos promediaron menos que {control}.";
    plainDunnettFarAbove: "{name} is the farthest from it, averaging {diff} higher; the data allow a true gap between {low} and {high}.", "{name} es el que más se aleja, con un promedio {diff} más alto; los datos admiten una diferencia verdadera entre {low} y {high}.";
    plainDunnettFarBelow: "{name} is the farthest from it, averaging {diff} lower; the data allow a true gap between {low} and {high}.", "{name} es el que más se aleja, con un promedio {diff} más bajo; los datos admiten una diferencia verdadera entre {low} y {high}.";
    plainDunnettLeastAbove: "{name} is the farthest from it, averaging {diff} higher; the data allow a true gap of {low} or more.", "{name} es el que más se aleja, con un promedio {diff} más alto; los datos admiten una diferencia verdadera de {low} o más.";
    plainDunnettLeastBelow: "{name} is the farthest from it, averaging {diff} lower; the data allow a true gap of {low} or more.", "{name} es el que más se aleja, con un promedio {diff} más bajo; los datos admiten una diferencia verdadera de {low} o más.";
    plainDunnettNone: "Against {control}, the group you named as the reference, there is no sign that any group's true average differs, though that is not proof that they are equal.", "Frente a {control}, el grupo que elegiste como referencia, no hay señal de que el promedio verdadero de algún grupo sea distinto, aunque eso no prueba que sean iguales.";
    plainDunnettNoneAbove: "Against {control}, the group you named as the reference, there is no sign that any group's true average is higher, though that is not proof that none is.", "Frente a {control}, el grupo que elegiste como referencia, no hay señal de que el promedio verdadero de algún grupo sea más alto, aunque eso no prueba que ninguno lo sea.";
    plainDunnettNoneBelow: "Against {control}, the group you named as the reference, there is no sign that any group's true average is lower, though that is not proof that none is.", "Frente a {control}, el grupo que elegiste como referencia, no hay señal de que el promedio verdadero de algún grupo sea más bajo, aunque eso no prueba que ninguno lo sea.";
    plainDunnettFamily: "Those comparisons, by Dunnett's method, keep the chance of even one false alarm, across all the groups together, at your cutoff.", "Esas comparaciones, por el método de Dunnett, mantienen la probabilidad de aunque sea una falsa alarma, sumando todos los grupos, en tu umbral.";
    plainHsuOnlyLargest: "Which group could have the highest true average? The data give good reason to conclude that it is {names}: every other group can be ruled out.", "¿Qué grupo podría tener el promedio verdadero más alto? Los datos dan buenas razones para concluir que es {names}: todos los demás se pueden descartar.";
    plainHsuOnlySmallest: "Which group could have the lowest true average? The data give good reason to conclude that it is {names}: every other group can be ruled out.", "¿Qué grupo podría tener el promedio verdadero más bajo? Los datos dan buenas razones para concluir que es {names}: todos los demás se pueden descartar.";
    plainHsuMayLargest: "Which group could have the highest true average? Any of these: {names}.", "¿Qué grupo podría tener el promedio verdadero más alto? Cualquiera de estos: {names}.";
    plainHsuMaySmallest: "Which group could have the lowest true average? Any of these: {names}.", "¿Qué grupo podría tener el promedio verdadero más bajo? Cualquiera de estos: {names}.";
    plainHsuOut: "The data give good reason to rule out {names}.", "Los datos dan buenas razones para descartar a {names}.";
    plainHsuPickLargest: "If you pick {name}, which averaged the highest here, its true average is at most {gap} below that of the true best.", "Si eliges a {name}, que promedió más alto aquí, su promedio verdadero queda como mucho {gap} por debajo del que de verdad es el mejor.";
    plainHsuPickSmallest: "If you pick {name}, which averaged the lowest here, its true average is at most {gap} above that of the true best.", "Si eliges a {name}, que promedió más bajo aquí, su promedio verdadero queda como mucho {gap} por encima del que de verdad es el mejor.";
    plainHsuNoneOut: "None can be ruled out with these data.", "Con estos datos no se puede descartar ninguno.";
    plainHsuFamily: "Those comparisons, by Hsu's method, keep the chance of ruling out by luck the group that truly is the best within your cutoff.", "Esas comparaciones, por el método de Hsu, mantienen dentro de tu umbral la probabilidad de descartar por azar al grupo que de verdad es el mejor.";
    plainAnovaLetters: "In the grouping table, groups that share a letter can't be told apart.", "En la tabla de agrupación, los grupos que comparten una letra no se pueden distinguir.";
    plainAnovaBell: "The answer leans on each group's values following a bell-shaped curve, most values near the average and fewer far from it, and on the groups spreading out about equally; a check for equal spreads, in the same menu, tests the second.", "La respuesta depende de que los valores de cada grupo sigan una curva en forma de campana, con la mayoría de los valores cerca del promedio y menos lejos de él, y de que los grupos tengan más o menos la misma dispersión; una revisión de dispersiones iguales, en el mismo menú, prueba lo segundo.";
    plainAnovaWelch: "The answer leans on each group's values following a bell-shaped curve: most values near the average and fewer far from it. You chose the version that does not need the groups to spread out equally.", "La respuesta depende de que los valores de cada grupo sigan una curva en forma de campana: la mayoría de los valores cerca del promedio y menos lejos de él. Elegiste la versión que no necesita que los grupos tengan la misma dispersión.";
    plainAnovaNextYes: "Next: find what sets the differing groups apart (a supplier, a machine, a method) and confirm it with new data before acting.", "Siguiente paso: busca qué distingue a los grupos diferentes (un proveedor, una máquina, un método) y confírmalo con datos nuevos antes de actuar.";

    plainAnomWhat: "Analysis of means puts each group's average on a chart beside decision limits around the overall average: a group outside them gives good reason to conclude that it differs from the overall average, not just by luck.", "El análisis de medias pone el promedio de cada grupo en una gráfica junto a límites de decisión alrededor del promedio general: un grupo fuera de ellos da buenas razones para concluir que es diferente del promedio general, y no solo por azar.";
    plainAnomNone: "On {chart}, every group stays inside the limits: none can be told apart from the overall average.", "En {chart}, todos los grupos quedan dentro de los límites: ninguno se distingue del promedio general.";
    plainAnomSome: "On {chart}, {names} fall outside the limits.", "En {chart}, {names} quedan fuera de los límites.";
    plainAnomOne: "On {chart}, {names} falls outside the limits.", "En {chart}, {names} queda fuera de los límites.";
    plainAnomCutoff: "The limits are set so that, if every group had the same true average, luck alone would put any group outside them only {cutoff} times, your cutoff (the significance level: how rare a result must be before you stop blaming luck).", "Los límites están puestos para que, si todos los grupos tuvieran el mismo promedio verdadero, el puro azar dejara algún grupo fuera solo {cutoff} veces, tu umbral (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainAnomBell: "For measurements, the limits lean on each group's values following a bell-shaped curve, most values near the average and fewer far from it, with about the same spread in every group.", "Con mediciones, los límites dependen de que los valores de cada grupo sigan una curva en forma de campana, con la mayoría de los valores cerca del promedio y menos lejos de él, y con más o menos la misma dispersión en todos los grupos.";
    plainAnomNextYes: "Next: look at what is different about the groups outside the limits, and confirm it with new data.", "Siguiente paso: revisa qué tienen de distinto los grupos fuera de los límites, y confírmalo con datos nuevos.";

    plainEvAsk: "You asked whether {groups} spread out equally: whether their values sit about the same typical distance from their own averages.", "Preguntaste si {groups} tienen la misma dispersión: si sus valores quedan más o menos a la misma distancia típica de sus propios promedios.";
    plainEvSeen: "Their standard deviations, each group's typical distance from its own average, run from {low} ({lowName}) to {high} ({highName}).", "Sus desviaciones estándar, la distancia típica de cada grupo a su propio promedio, van de {low} ({lowName}) a {high} ({highName}).";
    plainEvYes: "So the answer is no: the data give good reason to conclude that at least one group spreads out more than another.", "Así que la respuesta es no: los datos dan buenas razones para concluir que al menos un grupo tiene más dispersión que otro.";
    plainEvNo: "These data can't show that the spreads differ: differences like these could come from luck alone.", "Estos datos no alcanzan para mostrar que las dispersiones sean diferentes: diferencias así podrían deberse solo al azar.";
    plainEvHowSure: "How sure is that? The p-value tells you: it is the chance of spreads at least this different from luck alone, if every group spread out equally. Here it is {p}, so luck alone would give it {chance}.", "¿Qué tan seguro es eso? El valor p te lo dice: es la probabilidad de ver dispersiones al menos así de distintas solo por azar, si todos los grupos tuvieran la misma dispersión. Aquí es {p}, así que el puro azar lo daría {chance}.";
    plainEvApart: "The comparison intervals show which pairs differ: {pairs}.", "Los intervalos de comparación muestran qué parejas son diferentes: {pairs}.";
    plainEvRobust: "The method you chose does not need the values to follow a bell-shaped curve (most values near the average, fewer far away), but small groups make it rough.", "El método que elegiste no necesita que los valores sigan una curva en forma de campana (la mayoría de los valores cerca del promedio y menos lejos), pero con grupos pequeños es tosco.";
    plainEvNextYes: "Next: find out why the wider group varies more (a worn tool, a less steady step, a mixed supply); when you compare the groups' averages, choose the option that does not assume equal spreads.", "Siguiente paso: averigua por qué el grupo más disperso varía más (una herramienta gastada, un paso menos estable, un suministro mezclado); cuando compares los promedios de los grupos, elige la opción que no supone dispersiones iguales.";
    plainEvNextNo: "Next: these data show no sign that the spreads differ, though that is not proof they are equal. The usual comparison of group averages assumes equal spreads; if you are unsure, choose the option that does not.", "Siguiente paso: estos datos no muestran señales de que las dispersiones sean distintas, aunque eso no prueba que sean iguales. La comparación usual de promedios de grupos supone dispersiones iguales; si tienes dudas, elige la opción que no lo supone.";
    plainGroupsNextMore: "Next: if a difference between the groups too small for these data to show would still matter to you, measure more in each group. Stat › Power and Sample Size works out how many you need, from the power you want (the chance of noticing a difference of a size you choose).", "Siguiente paso: si una diferencia entre los grupos demasiado chica para que estos datos la muestren aún te importaría, mide más en cada grupo. Estadísticas › Potencia y tamaño de muestra calcula cuántos necesitas a partir de la potencia que quieras (la probabilidad de notar una diferencia del tamaño que elijas).";
    plainGroupsNextNone: "Next: with more values in each group, the comparison can say more.", "Siguiente paso: con más valores en cada grupo, la comparación puede decir más.";

    plainFpMainAsk: "You asked which factors move the average of {response} the most. The plot shows the average at each level of each factor; the steeper a line, the more that factor moves it.", "Preguntaste qué factores mueven más el promedio de {response}. La gráfica muestra el promedio en cada nivel de cada factor; entre más inclinada la línea, más lo mueve ese factor.";
    plainFpMainTop: "{factor} moves it the most: its level averages are {spread} apart.", "{factor} es el que más lo mueve: los promedios de sus niveles están a {spread} de distancia.";
    plainFpMainOne: "The averages of {factor}'s levels are {spread} apart.", "Los promedios de los niveles de {factor} están a {spread} de distancia.";
    plainFpOverall: "The dashed line is the overall average, {mean}.", "La línea punteada es el promedio general, {mean}.";
    plainFpPairAsk: "You asked whether factors work together on {response}: an interaction, where the effect of one factor depends on the level of another. On the plot that shows as lines that are not parallel.", "Preguntaste si los factores actúan juntos sobre {response}: una interacción, en la que el efecto de un factor depende del nivel de otro. En la gráfica se ve como líneas que no son paralelas.";
    plainFpEffect: "For {first} and {second}, the interaction effect is {effect}: the farther from 0, the more the effect of {first} depends on {second}.", "Para {first} y {second}, el efecto de interacción es {effect}: entre más lejos de 0, más el efecto de {first} depende de {second}.";
    plainFpDeparture: "For {first} and {second}, the averages stray from parallel lines by up to {departure}.", "Para {first} y {second}, los promedios se apartan de líneas paralelas hasta en {departure}.";
    plainFpEmpty: "For {first} and {second}, some combinations were never run, so their lines have gaps.", "Para {first} y {second}, algunas combinaciones nunca se corrieron, así que sus líneas tienen huecos.";
    plainFpNoTest: "These plots show averages only, not whether a gap is more than luck: test a factor before acting on it.", "Estas gráficas solo muestran promedios, no si una diferencia es más que azar: prueba un factor antes de actuar.";
    plainFpUnbalanced: "Not every combination was run the same number of times, so one factor's averages can carry part of another's effect.", "No todas las combinaciones se corrieron el mismo número de veces, así que los promedios de un factor pueden cargar parte del efecto de otro.";
    plainFpMainNext: "Next: test the factors that look strongest, and try their best levels together in a confirmation run.", "Siguiente paso: prueba los factores que se ven más fuertes y corre sus mejores niveles juntos en una corrida de confirmación.";
    plainFpPairNext: "Next: where lines cross or fan out, choose the settings of those two factors together, not one at a time.", "Siguiente paso: donde las líneas se cruzan o se abren, elige los ajustes de esos dos factores juntos, no uno por uno.";

    detailsAnovaF: "One-way ANOVA: F = MS(factor)/MS(error) = {msf}/{mse} = {f} with ({df1}, {df2}) degrees of freedom, p = {p}; S = √MS(error) = {s}, and R² = SS(factor)/SS(total) = {r2}%.", "ANOVA de un factor: F = MC(factor)/MC(error) = {msf}/{mse} = {f} con ({df1}, {df2}) grados de libertad, p = {p}; S = √MC(error) = {s}, y R² = SC(factor)/SC(total) = {r2}%.";
    detailsAnovaWelch: "Welch's test, which weights each level by nᵢ/sᵢ² and does not assume equal variances: F = {f} with ({df1}, {df2}) degrees of freedom, p = {p}.", "La prueba de Welch, que pondera cada nivel por nᵢ/sᵢ² y no supone varianzas iguales: F = {f} con ({df1}, {df2}) grados de libertad, p = {p}.";
    detailsAnovaTukey: "Tukey's comparisons: each pair's |x̄ᵢ − x̄ⱼ|/SE against the studentized range q(1 − α; k, N − k)/√2, with SE = S√(1/nᵢ + 1/nⱼ); the adjusted p-values are the range's upper tail.", "Comparaciones de Tukey: el |x̄ᵢ − x̄ⱼ|/EE de cada pareja contra el rango estudentizado q(1 − α; k, N − k)/√2, con EE = S√(1/nᵢ + 1/nⱼ); los valores p ajustados son la cola superior del rango.";
    detailsAnovaFisher: "Fisher's least significant difference: each pair by Student's t with N − k degrees of freedom at α, with no adjustment for the number of pairs.", "La diferencia mínima significativa de Fisher: cada pareja con la t de Student con N − k grados de libertad a α, sin ajuste por el número de parejas.";
    detailsAnovaGames: "Games-Howell's comparisons: each pair's own SE = √(sᵢ²/nᵢ + sⱼ²/nⱼ) and Welch's degrees of freedom, against the studentized range.", "Comparaciones de Games-Howell: el EE propio de cada pareja = √(sᵢ²/nᵢ + sⱼ²/nⱼ) y los grados de libertad de Welch, contra el rango estudentizado.";
    detailsAnovaDunnett: "Dunnett's comparisons with the control, {control}: T = (x̄ⱼ − x̄₀)/(S√(1/nⱼ + 1/n₀)) against the critical value d = {d} of the largest {statistic} of the {count} comparisons on {df} degrees of freedom. They share the control's mean, so their correlations are λᵢλⱼ with λᵢ = √(nᵢ/(nᵢ + n₀)); d and the adjusted p-values are worked out from that joint distribution exactly, whatever the sizes (Dunnett 1955, Journal of the American Statistical Association 50, 1096–1121; 1964, Biometrics 20, 482–491).", "Comparaciones de Dunnett con el control, {control}: T = (x̄ⱼ − x̄₀)/(S√(1/nⱼ + 1/n₀)) contra el valor crítico d = {d} del mayor {statistic} de las {count} comparaciones con {df} grados de libertad. Comparten la media del control, así que sus correlaciones son λᵢλⱼ con λᵢ = √(nᵢ/(nᵢ + n₀)); d y los valores p ajustados se calculan exactamente con esa distribución conjunta, sean cuales sean los tamaños (Dunnett 1955, Journal of the American Statistical Association 50, 1096–1121; 1964, Biometrics 20, 482–491).";
    detailsAnovaHsu: "Hsu's multiple comparisons with the best: x̄ᵢ less the best x̄ⱼ of the others, with the constrained interval that stops at 0. With equal sizes its ends are the difference ± d·S√(2/n), d Dunnett's one-sided critical value; with unequal ones each level has its own d, that of the comparisons that take it as the control, and the interval's far end uses only the levels that may be the best. A level's p-value is the smallest α at which it is shown not to be the best, and that of the best mean, the smallest at which every other level is (Hsu 1996, Multiple Comparisons: Theory and Methods, chapter 4; Edwards and Hsu 1983, Journal of the American Statistical Association 78, 965–971).", "Comparaciones múltiples con el mejor de Hsu: x̄ᵢ menos el mejor x̄ⱼ de los demás, con el intervalo restringido que se detiene en 0. Con tamaños iguales sus extremos son la diferencia ± d·S√(2/n), con d el valor crítico unilateral de Dunnett; con tamaños distintos cada nivel tiene su propio d, el de las comparaciones que lo toman como control, y el extremo lejano del intervalo usa solo los niveles que pueden ser el mejor. El valor p de un nivel es el α más pequeño con el que se muestra que no es el mejor, y el de la mejor media, el más pequeño con el que se muestra que ningún otro lo es (Hsu 1996, Multiple Comparisons: Theory and Methods, capítulo 4; Edwards y Hsu 1983, Journal of the American Statistical Association 78, 965–971).";
    detailsAnovaReference: "Assumes independent observations, normal within each level, and (for the F test, Tukey and Fisher) equal variances. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., sections 3.3 to 3.5; Welch (1951), Biometrika 38, 330–336; Games and Howell (1976), Journal of Educational Statistics 1, 113–125.", "Supone observaciones independientes, normales en cada nivel y (para la prueba F, Tukey y Fisher) varianzas iguales. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., secciones 3.3 a 3.5; Welch (1951), Biometrika 38, 330–336; Games y Howell (1976), Journal of Educational Statistics 1, 113–125.";
    detailsAnomChart: "{chart}: center {center}, h = {h} ({method}).", "{chart}: centro {center}, h = {h} ({method}).";
    detailsAnomExact: "the exact critical value", "el valor crítico exacto";
    detailsAnomSidak: "Šidák's bound", "la cota de Šidák";
    detailsAnomNormal: "For a response, the limits are x̿ ± h·s·√((N − nᵢ)/(N·nᵢ)), with s = {s} the pooled standard deviation on {df} degrees of freedom; h is the studentized maximum of k correlated deviations (Nelson 1983) when the levels are balanced, Šidák's bound otherwise.", "Para una respuesta, los límites son x̿ ± h·s·√((N − nᵢ)/(N·nᵢ)), con s = {s} la desviación estándar combinada con {df} grados de libertad; h es el máximo estudentizado de k desviaciones correlacionadas (Nelson 1983) cuando los niveles están balanceados, y la cota de Šidák si no.";
    detailsAnomBinomial: "For defectives, the limits are p̄ ± h·√(p̄(1 − p̄)/n)·√((k − 1)/k), with h exact for k correlated normal deviations and σ known.", "Para defectuosos, los límites son p̄ ± h·√(p̄(1 − p̄)/n)·√((k − 1)/k), con h exacto para k desviaciones normales correlacionadas y σ conocida.";
    detailsAnomPoisson: "For defects, the limits are c̄ ± h·√c̄·√((k − 1)/k), with h exact for k correlated normal deviations and σ known.", "Para defectos, los límites son c̄ ± h·√c̄·√((k − 1)/k), con h exacto para k desviaciones normales correlacionadas y σ conocida.";
    detailsAnomReference: "Reference: Nelson (1983), Journal of Quality Technology 15, 40–44; Ott, Schilling and Neubauer, Process Quality Control, 4th ed., chapter 15.", "Referencia: Nelson (1983), Journal of Quality Technology 15, 40–44; Ott, Schilling y Neubauer, Process Quality Control, 4.ª ed., capítulo 15.";
    detailsEvIntervals: "Each σ's interval is at {individual} confidence, Bonferroni over {k} levels, so together they hold at {level}; Bonett's method, or chi-square for normal data.", "El intervalo de cada σ es de {individual} de confianza, Bonferroni sobre {k} niveles, así que juntos se cumplen con {level}; método de Bonett, o chi-cuadrada con datos normales.";
    detailsEvMc: "The multiple comparisons test (Banga and Fox 2013) compares every pair of levels on the log scale of s with Bonett's standard errors, against the studentized range at infinite degrees of freedom: p = {p}.", "La prueba de comparaciones múltiples (Banga y Fox 2013) compara cada pareja de niveles en la escala logarítmica de s con los errores estándar de Bonett, contra el rango estudentizado con grados de libertad infinitos: p = {p}.";
    detailsEvBartlett: "Bartlett's test: B = {statistic} with {df} degrees of freedom, p = {p}; it assumes normal data.", "Prueba de Bartlett: B = {statistic} con {df} grados de libertad, p = {p}; supone datos normales.";
    detailsEvF: "The F test for two levels: F = s₁²/s₂² = {statistic}, p = {p}; it assumes normal data.", "La prueba F para dos niveles: F = s₁²/s₂² = {statistic}, p = {p}; supone datos normales.";
    detailsEvLevene: "Levene's test in Brown and Forsythe's form, an ANOVA of the absolute deviations from each level's median: F = {statistic} with ({df1}, {df2}) degrees of freedom, p = {p}.", "La prueba de Levene en la forma de Brown y Forsythe, un ANOVA de las desviaciones absolutas respecto a la mediana de cada nivel: F = {statistic} con ({df1}, {df2}) grados de libertad, p = {p}.";
    detailsEvReference: "Reference: Bartlett (1937), Proceedings of the Royal Society A 160, 268–282; Brown and Forsythe (1974), Journal of the American Statistical Association 69, 364–367; Bonett (2006), Computational Statistics & Data Analysis 50, 775–782.", "Referencia: Bartlett (1937), Proceedings of the Royal Society A 160, 268–282; Brown y Forsythe (1974), Journal of the American Statistical Association 69, 364–367; Bonett (2006), Computational Statistics & Data Analysis 50, 775–782.";
    detailsFpMain: "Each point is the mean of the response at one level, over every row at that level; a factor's spread is its largest level mean minus its smallest. The overall mean is taken over every row with a response.", "Cada punto es la media de la respuesta en un nivel, sobre todas las filas de ese nivel; la amplitud de un factor es su mayor media por nivel menos la menor. La media general se toma sobre todas las filas con respuesta.";
    detailsFpPair: "Each point is a cell mean ȳᵢⱼ. For two-level factors in a balanced design, the interaction effect is (ȳ₊₊ − ȳ₊₋ − ȳ₋₊ + ȳ₋₋)/2; otherwise, the largest departure |ȳᵢⱼ − ȳᵢ· − ȳ·ⱼ + ȳ··| from the additive fit.", "Cada punto es una media de celda ȳᵢⱼ. Con factores de dos niveles en un diseño balanceado, el efecto de interacción es (ȳ₊₊ − ȳ₊₋ − ȳ₋₊ + ȳ₋₋)/2; si no, la mayor desviación |ȳᵢⱼ − ȳᵢ· − ȳ·ⱼ + ȳ··| del ajuste aditivo.";
    detailsFpReference: "Descriptive only: no test is made. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., sections 5.2 and 6.2.", "Solo descriptivo: no se hace ninguna prueba. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., secciones 5.2 y 6.2.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// The groups' names as a list in words.
fn groups(names: &[Value]) -> Value {
    list(names.to_vec())
}

/// The smallest and largest of a field over the levels, with their names.
fn range_of(names: &[Value], levels: &[Value], field: &str, format: &str) -> Option<[(&'static str, Value); 4]> {
    let present: Vec<(usize, f64)> = levels.iter().enumerate().filter_map(|(i, level)| level[field].as_f64().map(|v| (i, v))).collect();
    let low = present.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1))?;
    let high = present.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
    Some([
        ("low", num(format, low.1)),
        ("lowName", names.get(low.0).cloned().unwrap_or(Value::Null)),
        ("high", num(format, high.1)),
        ("highName", names.get(high.0).cloned().unwrap_or(Value::Null)),
    ])
}

/// How sure, below or above the cutoff.
fn sure(key: &str, pv: f64, alpha: f64) -> Value {
    join(vec![
        m(key, &[("p", p_value(pv)), ("chance", chance(pv))]),
        m(if pv < alpha { "plainBelowCutoff" } else { "plainAboveCutoff" }, &[("cutoff", cutoff(alpha))]),
    ])
}

/// Dunnett's comparisons with a control: which groups differ from it and which way.
fn dunnett_story(meta: &Value, value: &Value, comparison: &Value) -> Option<(Value, Value)> {
    let pairs = comparison["pairs"].as_array()?;
    let said = dunnett_plain(meta, pairs, "stat")?;
    let control = meta["names"].as_array()?.get(meta["control"].as_u64()? as usize)?.clone();
    let detail = m(
        "detailsAnovaDunnett",
        &[
            ("control", control),
            ("d", n("fixed3", &comparison["critical"])),
            ("statistic", json!(dunnett_statistic(meta["alternative"].as_str()?))),
            ("count", num("count", pairs.len() as f64)),
            ("df", n("count", &value["anova"]["DF"][1])),
        ],
    );
    Some((said, detail))
}

/// The statistic whose largest value Dunnett's critical value is for.
pub(super) fn dunnett_statistic(way: &str) -> &'static str {
    match way {
        "greater" => "T",
        "less" => "−T",
        _ => "|T|",
    }
}

/// Dunnett's comparisons in plain words, one-way ANOVA's or the general linear model's: `meta` gives the
/// levels' `names`, the `control`'s place among them, the `alternative` and the `level`.
pub(super) fn dunnett_plain(meta: &Value, pairs: &[Value], format: &str) -> Option<Value> {
    let names = meta["names"].as_array()?;
    let alpha = alpha_of(meta["level"].as_f64()?);
    let control = names.get(meta["control"].as_u64()? as usize)?.clone();
    let way = meta["alternative"].as_str()?;
    pairs.iter().any(|pair| pair["p"].is_number()).then_some(())?;
    let significant = || pairs.iter().filter(|pair| pair["p"].as_f64().is_some_and(|pv| pv < alpha));
    let apart: Vec<(Value, bool)> =
        significant().filter_map(|pair| Some((names.get(pair["j"].as_u64()? as usize)?.clone(), pair["diff"].as_f64()? > 0.0))).collect();
    let of = |higher: bool| -> Vec<Value> { apart.iter().filter(|(_, up)| *up == higher).map(|(name, _)| name.clone()).collect() };
    let (higher, lower) = (of(true), of(false));
    let mut said = Vec::new();
    if apart.is_empty() {
        let none = match way {
            "greater" => "plainDunnettNoneAbove",
            "less" => "plainDunnettNoneBelow",
            _ => "plainDunnettNone",
        };
        said.push(m(none, &[("control", control.clone())]));
    } else {
        // One side alone says which way in the sentence itself; so does a two-sided test of one group.
        let (some, only) = match way {
            "greater" => ("plainDunnettAbove", true),
            "less" => ("plainDunnettBelow", true),
            _ if apart.len() == 1 => (if lower.is_empty() { "plainDunnettAbove" } else { "plainDunnettBelow" }, true),
            _ => ("plainDunnettDiffer", false),
        };
        said.push(m(some, &[("control", control.clone()), ("names", list(apart.iter().map(|(name, _)| name.clone()).collect()))]));
        if !only {
            said.push(match (higher.is_empty(), lower.is_empty()) {
                (false, false) => m("plainDunnettBoth", &[("higher", list(higher)), ("lower", list(lower)), ("control", control.clone())]),
                (false, true) => m("plainDunnettAllAbove", &[("control", control.clone())]),
                _ => m("plainDunnettAllBelow", &[("control", control.clone())]),
            });
        }
        // The farthest of them, with the range of its true gap.
        let size = |pair: &Value| pair["diff"].as_f64().map_or(0.0, f64::abs);
        if let Some(pair) = significant().max_by(|a, b| size(a).total_cmp(&size(b))) {
            let up = pair["diff"].as_f64()? > 0.0;
            let end = |key: &str| pair[key].as_f64().map(f64::abs);
            let (near, far) = if up { (end("lower"), end("upper")) } else { (end("upper"), end("lower")) };
            let mut values = vec![
                ("name", names.get(pair["j"].as_u64()? as usize)?.clone()),
                ("diff", num(format, size(pair))),
                ("low", num(format, near.unwrap_or(f64::NAN))),
            ];
            let key = match far {
                Some(far) => {
                    values.push(("high", num(format, far)));
                    if up { "plainDunnettFarAbove" } else { "plainDunnettFarBelow" }
                }
                None if up => "plainDunnettLeastAbove",
                None => "plainDunnettLeastBelow",
            };
            said.push(m(key, &values));
        }
    }
    said.push(p("plainDunnettFamily"));
    Some(join(said))
}

/// Hsu's comparisons with the best: which groups may be the best and which are ruled out.
fn hsu_story(meta: &Value, comparison: &Value) -> Option<(Value, Value)> {
    let names = meta["names"].as_array()?;
    let largest = meta["best"].as_str()? == "largest";
    let (mut may, mut out) = (Vec::new(), Vec::new());
    for row in comparison["best"].as_array()? {
        let name = names.get(row["level"].as_u64()? as usize)?.clone();
        let end = row[if largest { "upper" } else { "lower" }].as_f64()?;
        if end == 0.0 { out.push(name) } else { may.push(name) }
    }
    let sure = may.len() == 1;
    let mut said = vec![m(
        match (sure, largest) {
            (true, true) => "plainHsuOnlyLargest",
            (true, false) => "plainHsuOnlySmallest",
            (false, true) => "plainHsuMayLargest",
            (false, false) => "plainHsuMaySmallest",
        },
        &[("names", list(may))],
    )];
    if out.is_empty() {
        said.push(p("plainHsuNoneOut"));
    } else if !sure {
        said.push(m("plainHsuOut", &[("names", list(out))]));
    }
    // What picking the best mean here could cost: how far short of the true best it may be.
    let rows = comparison["best"].as_array()?;
    let ahead = |row: &Value| row["diff"].as_f64().map_or(f64::NEG_INFINITY, |diff| if largest { diff } else { -diff });
    let top = rows.iter().max_by(|a, b| ahead(a).total_cmp(&ahead(b)))?;
    let short = top[if largest { "lower" } else { "upper" }].as_f64()?.abs();
    if !sure && short > 0.0 {
        said.push(m(
            if largest { "plainHsuPickLargest" } else { "plainHsuPickSmallest" },
            &[("name", names.get(top["level"].as_u64()? as usize)?.clone()), ("gap", num("stat", short))],
        ));
    }
    said.push(p("plainHsuFamily"));
    Some((join(said), p("detailsAnovaHsu")))
}

/// One-way ANOVA.
pub fn one_way_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let names = meta["names"].as_array().cloned().unwrap_or_default();
    let levels = value["levels"].as_array().cloned().unwrap_or_default();
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let alpha = alpha_of(level);
    let equal = meta["equalVariances"].as_bool().unwrap_or(true);
    let response = meta["response"].as_str().map_or_else(|| p("plainAnovaValues"), |name| json!(name));
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let mut opening = vec![m("plainAnovaAsk", &[("groups", groups(&names)), ("response", response.clone())])];
    if let Some(range) = range_of(&names, &levels, "mean", "stat") {
        opening.push(m("plainAnovaSeen", &range));
    }
    let tested = if equal { &value["anova"] } else { &value["welch"] };
    let found = tested["p"].as_f64().map(|pv| pv < alpha);
    match tested["p"].as_f64() {
        Some(pv) => {
            opening.push(p(if pv < alpha { "plainAnovaYes" } else { "plainAnovaNo" }));
            plain.push(join(opening));
            plain.push(sure("plainAnovaHowSure", pv, alpha));
        }
        None => plain.push(join(opening)),
    }
    if let Some(share) = value["R2"].as_f64() {
        plain.push(m("plainAnovaShare", &[("share", num("fixed2", share * 100.0)), ("response", response)]));
    }
    for comparison in value["comparisons"].as_array().into_iter().flatten() {
        let method = comparison["method"].as_str().unwrap_or("tukey");
        if matches!(method, "dunnett" | "hsu") {
            let told = if method == "dunnett" { dunnett_story(meta, value, comparison) } else { hsu_story(meta, comparison) };
            if let Some((said, detail)) = told {
                plain.push(said);
                details.push(detail);
            }
            continue;
        }
        let pairs: Vec<Value> = comparison["pairs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|pair| pair["p"].as_f64().is_some_and(|pv| pv < alpha))
            .filter_map(|pair| {
                let name = |key: &str| names.get(pair[key].as_u64()? as usize).cloned();
                Some(m("plainAnd", &[("a", name("j")?), ("b", name("i")?)]))
            })
            .collect();
        let pairs = pairs.into_iter().reduce(|a, b| m("plainSemicolon", &[("a", a), ("b", b)]));
        let named = p(match method {
            "fisher" => "plainAnovaFisher",
            "games-howell" => "plainAnovaGames",
            _ => "plainAnovaTukey",
        });
        let mut said = vec![match pairs {
            Some(pairs) => m("plainAnovaPairsDifferBy", &[("method", named), ("pairs", pairs)]),
            None => m("plainAnovaNoPairsBy", &[("method", named)]),
        }];
        said.push(p(if method == "fisher" { "plainAnovaEach" } else { "plainAnovaFamily" }));
        if comparison["groups"].is_array() {
            said.push(p("plainAnovaLetters"));
        }
        plain.push(join(said));
        details.push(p(match method {
            "fisher" => "detailsAnovaFisher",
            "games-howell" => "detailsAnovaGames",
            _ => "detailsAnovaTukey",
        }));
    }
    plain.push(join(vec![p(if equal { "plainAnovaBell" } else { "plainAnovaWelch" }), p("plainFairSample")]));
    plain.push(p(match found {
        Some(true) => "plainAnovaNextYes",
        Some(false) => "plainGroupsNextMore",
        None => "plainGroupsNextNone",
    }));
    let anova = &value["anova"];
    details.insert(
        0,
        m(
            "detailsAnovaF",
            &[
                ("msf", n("sig6", &anova["MS"][0])),
                ("mse", n("sig6", &anova["MS"][1])),
                ("f", n("fixed2", &anova["F"])),
                ("df1", n("count", &anova["DF"][0])),
                ("df2", n("count", &anova["DF"][1])),
                ("p", p_detail(anova["p"].as_f64(), level)),
                ("s", n("sig6", &value["S"])),
                ("r2", num("fixed2", value["R2"].as_f64().unwrap_or(f64::NAN) * 100.0)),
            ],
        ),
    );
    if !equal {
        let welch = &value["welch"];
        details.insert(
            1,
            m(
                "detailsAnovaWelch",
                &[
                    ("f", n("fixed2", &welch["F"])),
                    ("df1", n("df", &welch["DF"][0])),
                    ("df2", n("df", &welch["DF"][1])),
                    ("p", p_detail(welch["p"].as_f64(), level)),
                ],
            ),
        );
    }
    details.push(p("detailsAnovaReference"));
    (plain, details)
}

/// A chart of the analysis of means, as the reader found it.
pub struct AnomChart {
    pub title: Value,
    pub outside: Vec<String>,
    pub center: Value,
    pub h: Value,
    pub sidak: bool,
}

/// Analysis of means.
pub fn anom_story(meta: &Value, value: &Value, charts: &[AnomChart]) -> (Vec<Value>, Vec<Value>) {
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let distribution = meta["distribution"].as_str().unwrap_or("normal");
    let (mut plain, mut details) = (vec![p("plainAnomWhat")], Vec::new());
    let mut said = Vec::new();
    for chart in charts {
        let names = list(chart.outside.iter().map(|name| json!(name)).collect());
        said.push(match chart.outside.len() {
            0 => m("plainAnomNone", &[("chart", chart.title.clone())]),
            1 => m("plainAnomOne", &[("chart", chart.title.clone()), ("names", names)]),
            _ => m("plainAnomSome", &[("chart", chart.title.clone()), ("names", names)]),
        });
        details.push(m(
            "detailsAnomChart",
            &[
                ("chart", chart.title.clone()),
                ("center", n("stat", &chart.center)),
                ("h", n("sig6", &chart.h)),
                ("method", p(if chart.sidak { "detailsAnomSidak" } else { "detailsAnomExact" })),
            ],
        ));
    }
    plain.push(join(said));
    plain.push(m("plainAnomCutoff", &[("cutoff", cutoff(alpha))]));
    plain.push(join(vec![p(if distribution == "normal" { "plainAnomBell" } else { "plainBasicIndependentItems" }), p("plainFairSample")]));
    let any = charts.iter().any(|chart| !chart.outside.is_empty());
    plain.push(p(if any { "plainAnomNextYes" } else { "plainGroupsNextMore" }));
    details.push(match distribution {
        "normal" => m("detailsAnomNormal", &[("s", n("sig6", &value["S"])), ("df", n("count", &value["DF"]))]),
        "binomial" => p("detailsAnomBinomial"),
        _ => p("detailsAnomPoisson"),
    });
    details.push(p("detailsAnomReference"));
    (plain, details)
}

/// The test for equal variances; `apart` names the pairs whose comparison intervals do not overlap.
pub fn equal_variances_story(meta: &Value, value: &Value, apart: &[String]) -> (Vec<Value>, Vec<Value>) {
    let names = meta["names"].as_array().cloned().unwrap_or_default();
    let levels = value["levels"].as_array().cloned().unwrap_or_default();
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let alpha = alpha_of(level);
    let normal = meta["normal"].as_bool().unwrap_or(false);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let mut opening = vec![m("plainEvAsk", &[("groups", groups(&names))])];
    if let Some(range) = range_of(&names, &levels, "StDev", "stat") {
        opening.push(m("plainEvSeen", &range));
    }
    let main = if normal { if value["f"].is_object() { &value["f"] } else { &value["bartlett"] } } else { &value["mc"] };
    let pv = main["p"].as_f64().or(value["levene"]["p"].as_f64());
    let found = pv.map(|pv| pv < alpha);
    match pv {
        Some(pv) => {
            opening.push(p(if pv < alpha { "plainEvYes" } else { "plainEvNo" }));
            plain.push(join(opening));
            plain.push(sure("plainEvHowSure", pv, alpha));
        }
        None => plain.push(join(opening)),
    }
    if !apart.is_empty() {
        plain.push(m("plainEvApart", &[("pairs", json!(apart.join("; ")))]));
    }
    plain.push(join(vec![p(if normal { "plainBasicSpreadBell" } else { "plainEvRobust" }), p("plainFairSample")]));
    plain.push(p(match found {
        Some(true) => "plainEvNextYes",
        Some(false) => "plainEvNextNo",
        None => "plainGroupsNextNone",
    }));
    let k = levels.iter().filter(|row| row["N"].as_u64().is_some_and(|n| n > 0)).count();
    let individual = statlab_data::js::number(&statlab_data::js::to_precision(1.0 - (1.0 - level) / k.max(1) as f64, 6));
    details.push(m(
        "detailsEvIntervals",
        &[("individual", num("percent", individual)), ("k", num("count", k as f64)), ("level", num("percent", level))],
    ));
    if normal && value["f"].is_object() {
        details.push(m(
            "detailsEvF",
            &[("statistic", n("fixed2", &value["f"]["statistic"])), ("p", p_detail(value["f"]["p"].as_f64(), level))],
        ));
    } else if normal && value["bartlett"].is_object() {
        let b = &value["bartlett"];
        details.push(m(
            "detailsEvBartlett",
            &[("statistic", n("fixed2", &b["statistic"])), ("df", n("df", &b["DF"])), ("p", p_detail(b["p"].as_f64(), level))],
        ));
    } else if value["mc"].is_object() {
        details.push(m("detailsEvMc", &[("p", p_detail(value["mc"]["p"].as_f64(), level))]));
    }
    let levene = &value["levene"];
    details.push(m(
        "detailsEvLevene",
        &[
            ("statistic", n("fixed2", &levene["statistic"])),
            ("df1", n("df", &levene["DF"][0])),
            ("df2", n("df", &levene["DF"][1])),
            ("p", p_detail(levene["p"].as_f64(), level)),
        ],
    ));
    details.push(p("detailsEvReference"));
    (plain, details)
}

/// The main effects plot (`pairs` false) or the interaction plot.
pub fn factor_story(meta: &Value, value: &Value, pairs: bool) -> (Vec<Value>, Vec<Value>) {
    let factors = meta["factors"].as_array().cloned().unwrap_or_default();
    let responses = meta["responses"].as_array().cloned().unwrap_or_default();
    let results = value["responses"].as_array().cloned().unwrap_or_default();
    let mut plain = Vec::new();
    let mut unbalanced = false;
    for (response, result) in responses.iter().zip(&results) {
        if result["N"].as_u64().unwrap_or(0) == 0 {
            continue;
        }
        if factors.len() > 1 && result["balanced"] == json!(false) {
            unbalanced = true;
        }
        let overall = m("plainFpOverall", &[("mean", n("stat", &result["mean"]))]);
        if pairs {
            let mut said = vec![m("plainFpPairAsk", &[("response", response.clone())]), overall];
            for pair in result["pairs"].as_array().into_iter().flatten() {
                let name = |key: &str| factors.get(pair[key].as_u64().unwrap_or(0) as usize).cloned().unwrap_or(Value::Null);
                let names = [("first", name("first")), ("second", name("second"))];
                let empty = pair["counts"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(|row| row.as_array().into_iter().flatten())
                    .any(|c| c.as_u64() == Some(0));
                if empty {
                    said.push(m("plainFpEmpty", &names));
                } else if pair["effect"].is_number() {
                    let mut values = names.to_vec();
                    values.push(("effect", n("stat", &pair["effect"])));
                    said.push(m("plainFpEffect", &values));
                } else if pair["departure"].is_number() {
                    let mut values = names.to_vec();
                    values.push(("departure", n("stat", &pair["departure"])));
                    said.push(m("plainFpDeparture", &values));
                }
            }
            plain.push(join(said));
        } else {
            let mut said = vec![m("plainFpMainAsk", &[("response", response.clone())])];
            let spreads: Vec<(usize, f64)> = result["factors"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .filter_map(|(i, effect)| effect["spread"].as_f64().map(|spread| (i, spread)))
                .collect();
            if let Some(&(top, spread)) = spreads.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
                let values = [("factor", factors.get(top).cloned().unwrap_or(Value::Null)), ("spread", num("stat", spread))];
                said.push(m(if factors.len() > 1 { "plainFpMainTop" } else { "plainFpMainOne" }, &values));
            }
            said.push(overall);
            plain.push(join(said));
        }
    }
    let mut leans = vec![p("plainFpNoTest")];
    if unbalanced {
        leans.push(p("plainFpUnbalanced"));
    }
    plain.push(join(leans));
    plain.push(p(if pairs { "plainFpPairNext" } else { "plainFpMainNext" }));
    let details = vec![p(if pairs { "detailsFpPair" } else { "detailsFpMain" }), p("detailsFpReference")];
    (plain, details)
}
