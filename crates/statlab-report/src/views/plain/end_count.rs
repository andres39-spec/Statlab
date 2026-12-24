//! In plain words and The details for the dominant-cause tests of two groups (P5): Tukey's end-count
//! test, the B vs C test, paired comparisons and product/process search, with the words of their
//! tables, plots and readings.

use serde_json::{Value, json};

use super::{chance, join, list, m, num, p, p_shown};

words! {
    // The end-count test: tables, plots and readings.
    ecGroups: "Groups", "Grupos";
    ecGroup: "Group", "Grupo";
    ecMedian: "Median", "Mediana";
    ecLowest: "Lowest", "Mínimo";
    ecHighest: "Highest", "Máximo";
    ecTest: "End count", "Conteo de extremos";
    ecTop: "Group holding the top", "Grupo con el extremo superior";
    ecNeither: "Neither", "Ninguno";
    ecAbove: "Above the other's highest", "Arriba del máximo del otro";
    ecBelow: "Below the other's lowest", "Abajo del mínimo del otro";
    ecCount: "End count", "Conteo de extremos";
    ecP: "P", "P";
    ecPExact: "P (exact, this count or more)", "P (exacta, este conteo o más)";
    ecPApprox: "P (Tukey's large-group form)", "P (forma de Tukey para grupos grandes)";
    ecCritical: "Tukey's critical counts (two-sided)", "Conteos críticos de Tukey (bilaterales)";
    ecLevel: "Level", "Nivel";
    ecCriticalCount: "Critical count", "Conteo crítico";
    ecReached: "Reached", "Alcanzado";
    ecYes: "Yes", "Sí";
    ecNo: "No", "No";
    ecRankPanel: "Every value in rank order", "Todos los valores en orden de rango";
    ecRank: "Rank, lowest first", "Rango, del menor al mayor";
    ecPlotTitle: "End-count test: the values in rank order", "Prueba de conteo de extremos: los valores en orden de rango";
    ecPlotAxis: "{a} and {b}", "{a} y {b}";
    ecCountTerm: "End count", "Conteo de extremos";
    ecCriticalTerm: "Critical count", "Conteo crítico";
    glossaryEcCount: "with one group holding the highest value and the other the lowest, the values of the high group above every value of the other plus the values of the low group below every value of the first; a value tied with the other group's extreme counts ½.", "con un grupo que tiene el valor más alto y el otro el más bajo, los valores del grupo alto arriba de todos los del otro más los valores del grupo bajo abajo de todos los del primero; un valor empatado con el extremo del otro grupo cuenta ½.";
    glossaryEcCritical: "Tukey's counts for groups of similar size: 7 for a two-sided level of about 0.05, 10 for 0.01 and 13 for 0.001.", "los conteos de Tukey para grupos de tamaño parecido: 7 para un nivel bilateral cercano a 0.05, 10 para 0.01 y 13 para 0.001.";
    ecReadCount: "End count {count} = {top} + {bottom}, {high} holding the top.", "Conteo de extremos {count} = {top} + {bottom}, con {high} en el extremo superior.";
    ecReadZero: "End count 0: no group holds the highest value while the other holds the lowest.", "Conteo de extremos 0: ningún grupo tiene el valor más alto mientras el otro tiene el más bajo.";
    ecReadExact: "Exact P(count ≥ {count}), either group on top = {p}.", "P(conteo ≥ {count}) exacta, con cualquier grupo arriba = {p}.";
    ecReadApprox: "P(count ≥ {count}) ≈ {p} by Tukey's form for large groups.", "P(conteo ≥ {count}) ≈ {p} por la forma de Tukey para grupos grandes.";
    ecReadAdjusted: "Tukey's correction for unequal sizes takes {off} off: {effective} is compared with 7, 10 and 13.", "La corrección de Tukey por tamaños desiguales resta {off}: se compara {effective} con 7, 10 y 13.";
    ecReadConfidence: "Bhote's confidence for this count: {level}.", "Confianza de Bhote para este conteo: {level}.";

    // The end-count test: In plain words.
    plainEcIntro: "This test asks whether {a} and {b} differ in level by looking only at the ends: it counts the values of one group that lie above every value of the other, plus the values of the other that lie below every value of the first, a total called the end count.", "Esta prueba pregunta si {a} y {b} difieren en nivel mirando solo los extremos: cuenta los valores de un grupo que quedan arriba de todos los del otro, más los valores del otro que quedan abajo de todos los del primero, un total llamado conteo de extremos.";
    plainEcHigh: "{high} holds the top: {top} of its values are higher than every value of {low}, and {bottom} of {low}'s values are lower than every value of {high}, an end count of {count}.", "{high} tiene el extremo superior: {top} de sus valores son más altos que todos los de {low}, y {bottom} de los valores de {low} son más bajos que todos los de {high}, un conteo de extremos de {count}.";
    plainEcHalves: "A value equal to the other group's last one counts as a half.", "Un valor igual al último del otro grupo cuenta como medio.";
    plainEcZeroBoth: "One group holds both the highest and the lowest value, so the end count is 0.", "Un grupo tiene tanto el valor más alto como el más bajo, así que el conteo de extremos es 0.";
    plainEcZeroTie: "Both groups share the highest or the lowest value, so neither sits clearly at an end and the end count is 0.", "Ambos grupos comparten el valor más alto o el más bajo, así que ninguno queda claramente en un extremo y el conteo de extremos es 0.";
    plainEcChance: "If the two groups really did not differ, an end count this large or larger would turn up by luck {chance}, found by counting every way the values could have split between the groups; that chance, the p-value, is {p}.", "Si los dos grupos en realidad no difirieran, un conteo de extremos así de grande o mayor saldría por azar {chance}, según se cuentan todas las formas en que los valores pudieron repartirse entre los grupos; esa probabilidad, el valor p, es {p}.";
    plainEcChanceApprox: "If the two groups really did not differ, an end count this large or larger would turn up by luck about {chance}, by Tukey's rule for large groups; that chance, the p-value, is {p}.", "Si los dos grupos en realidad no difirieran, un conteo de extremos así de grande o mayor saldría por azar cerca de {chance}, según la regla de Tukey para grupos grandes; esa probabilidad, el valor p, es {p}.";
    plainEcYes: "That is below the usual cutoff of 5 in 100, so the data give good reason to conclude that {high} runs higher than {low}: its middle value is {mid_high} against {mid_low}.", "Eso está por debajo del umbral usual de 5 en 100, así que los datos dan buena razón para concluir que {high} va más alto que {low}: su valor del medio es {mid_high} contra {mid_low}.";
    plainEcNo: "That is not rare enough, at the usual cutoff of 5 in 100, to conclude that the groups differ, though that is not proof that they are alike.", "Eso no es lo bastante raro, con el umbral usual de 5 en 100, para concluir que los grupos difieren, aunque eso no prueba que sean iguales.";
    plainEcNoZero: "So the test gives no sign of a difference in level, though that is not proof that the groups are alike: a group that only scatters more can hold both ends.", "Así que la prueba no da señal de una diferencia de nivel, aunque eso no prueba que los grupos sean iguales: un grupo que solo se dispersa más puede tener ambos extremos.";
    plainEcTukey: "Tukey's quick rule needs a count of 7 for that cutoff, 10 for 1 in 100 and 13 for 1 in a thousand.", "La regla rápida de Tukey necesita un conteo de 7 para ese umbral, 10 para 1 en 100 y 13 para 1 en mil.";
    plainEcTukeyAdjusted: "Because one group is a good deal larger than the other, a long end is easier to get by luck, so his rule first takes {off} off the count, leaving {effective}; the answer above uses the counted chance itself.", "Como un grupo es bastante más grande que el otro, un extremo largo sale más fácil por azar, así que su regla primero resta {off} al conteo, lo que deja {effective}; la respuesta de arriba usa la probabilidad calculada misma.";
    plainEcNextYes: "Next: look for what makes {high} different, and confirm it with a planned test, such as a few units made each way in random order.", "Siguiente paso: busca qué hace diferente a {high} y confírmalo con una prueba planeada, como unas pocas unidades hechas de cada forma en orden aleatorio.";
    plainEcNextNo: "Next: if a difference would matter, measure more units, and look at the spread as well, since this test looks only at the level.", "Siguiente paso: si una diferencia importara, mide más unidades y mira también la dispersión, ya que esta prueba solo mira el nivel.";

    // The end-count test: The details.
    detailsEcMethod: "Tukey's end-count test (Tukey, 1959): the high group's values above the other's maximum plus the low group's values below the other's minimum, ties at the boundary counted ½; T = {top} + {bottom} = {count}.", "Prueba de conteo de extremos de Tukey (Tukey, 1959): los valores del grupo alto arriba del máximo del otro más los valores del grupo bajo abajo del mínimo del otro, los empates en el límite contados ½; T = {top} + {bottom} = {count}.";
    detailsEcExact: "P(T ≥ {count}) = {p}, counted exactly over the splits of the {n} pooled values between groups of {n1} and {n2}, either group on top, given the ties.", "P(T ≥ {count}) = {p}, contada exactamente sobre las reparticiones de los {n} valores combinados entre grupos de {n1} y {n2}, con cualquier grupo arriba, dados los empates.";
    detailsEcApprox: "P(T ≥ {count}) ≈ 2pq·Σ(s ≥ t) Σ(a = 1 to s − 1) pᵃ·q^(s − a) = {p} with p = {share}, Tukey's form for large groups (past 500 values), which ignores ties.", "P(T ≥ {count}) ≈ 2pq·Σ(s ≥ t) Σ(a = 1 to s − 1) pᵃ·q^(s − a) = {p} con p = {share}, la forma de Tukey para grupos grandes (más de 500 valores), que ignora los empates.";
    detailsEcCritical: "Tukey's critical counts 7, 10 and 13 for two-sided levels near 0.05, 0.01 and 0.001 hold for groups of similar size; the count compared is {effective}, and the verdict takes the exact P.", "Los conteos críticos de Tukey 7, 10 y 13 para niveles bilaterales cercanos a 0.05, 0.01 y 0.001 valen para grupos de tamaño parecido; el conteo comparado es {effective}, y el veredicto usa la P exacta.";
    detailsEcAdjusted: "With n₁ = {small} and n₂ = {large}, 3 + 4n₁/3 < n₂ < 2n₁, so Tukey's correction takes 1 off the count.", "Con n₁ = {small} y n₂ = {large}, 3 + 4n₁/3 < n₂ < 2n₁, así que la corrección de Tukey resta 1 al conteo.";
    detailsEcBeyond: "With n₂ = {large} ≥ 2n₁ = {twice}, Tukey's correction (as Sachs gives it) takes ⌊(n₂ − n₁ + 1)/n₁⌋ = {off} off the count, which keeps a corrected 7 near the 0.05 level.", "Con n₂ = {large} ≥ 2n₁ = {twice}, la corrección de Tukey (como la da Sachs) resta ⌊(n₂ − n₁ + 1)/n₁⌋ = {off} al conteo, lo que mantiene un 7 corregido cerca del nivel 0.05.";
    detailsEcBhote: "Bhote's confidence (World Class Quality, 2000): 6 gives 90%, 7 gives 95%, 10 gives 99% and 13 gives 99.9%; here {level}.", "Confianza de Bhote (World Class Quality, 2000): 6 da 90%, 7 da 95%, 10 da 99% y 13 da 99.9%; aquí {level}.";
    detailsEcBhoteNone: "Bhote's confidence (World Class Quality, 2000): 6 gives 90%, 7 gives 95%, 10 gives 99% and 13 gives 99.9%; this count reaches none.", "Confianza de Bhote (World Class Quality, 2000): 6 da 90%, 7 da 95%, 10 da 99% y 13 da 99.9%; este conteo no alcanza ninguna.";
    detailsEcMedians: "Median of {a} {ma}, of {b} {mb}, difference {diff}.", "Mediana de {a} {ma}, de {b} {mb}, diferencia {diff}.";

    // The B vs C test: tables, plots and readings.
    bcUnits: "Units", "Unidades";
    bcB: "B: {name}", "B: {name}";
    bcC: "C: {name}", "C: {name}";
    bcBest: "Best", "Mejor";
    bcWorst: "Worst", "Peor";
    bcTest: "B vs C", "B vs C";
    bcAll: "Every B better than every C", "Cada B mejor que cada C";
    bcPAll: "Chance of that by luck", "Probabilidad de eso por azar";
    bcGap: "Worst B beyond best C", "Peor B más allá del mejor C";
    bcRankSum: "Rank sum of B", "Suma de rangos de B";
    bcP: "P (rank sum, one-sided)", "P (suma de rangos, unilateral)";
    bcPlotTitle: "B vs C: the units in rank order", "B vs C: las unidades en orden de rango";
    bcAllTerm: "Complete separation", "Separación completa";
    bcRankSumTerm: "Rank sum", "Suma de rangos";
    glossaryBcAll: "every B unit better than every C unit; if B and C were the same, the chance of it is 1/C(n_B + n_C, n_B), 1/20 for 3 and 3.", "cada unidad B mejor que cada unidad C; si B y C fueran iguales, su probabilidad es 1/C(n_B + n_C, n_B), 1/20 para 3 y 3.";
    glossaryBcRankSum: "the sum of B's ranks among all the units (midranks for ties), tested exactly as Mann-Whitney's in the better direction.", "la suma de los rangos de B entre todas las unidades (rangos medios para empates), probada exactamente como la de Mann-Whitney en la dirección mejor.";
    bcReadAll: "Every B outranks every C: P = 1/C({n}, {nb}) = {p}.", "Cada B supera a cada C: P = 1/C({n}, {nb}) = {p}.";
    bcReadOverlap: "{overlap} of {nc} C units are as good as the worst B; rank-sum P = {p}.", "{overlap} de {nc} unidades C son tan buenas como la peor B; P de la suma de rangos = {p}.";

    // The B vs C test: In plain words.
    plainBcIntroHigher: "This test asks whether the better way, {b}, beats the current way, {c}, where higher values are better, by ranking all {n} units together from best to worst.", "Esta prueba pregunta si la forma mejor, {b}, le gana a la forma actual, {c}, donde los valores más altos son mejores, ordenando las {n} unidades juntas de la mejor a la peor.";
    plainBcIntroLower: "This test asks whether the better way, {b}, beats the current way, {c}, where lower values are better, by ranking all {n} units together from best to worst.", "Esta prueba pregunta si la forma mejor, {b}, le gana a la forma actual, {c}, donde los valores más bajos son mejores, ordenando las {n} unidades juntas de la mejor a la peor.";
    plainBcAll: "Every one of the {nb} units made the better way ranks above every one of the {nc} made the current way: the worst of them, {worst}, still beats the best current one, {best}.", "Cada una de las {nb} unidades hechas de la forma mejor queda arriba de cada una de las {nc} hechas de la forma actual: la peor de ellas, {worst}, aún le gana a la mejor actual, {best}.";
    plainBcLuck: "If the two ways were really the same, that clean split would happen by luck only {chance}, since just one of the {ways} ways of placing the units puts every new one on top.", "Si las dos formas fueran en realidad iguales, esa separación limpia pasaría por azar solo {chance}, ya que solo una de las {ways} formas de acomodar las unidades pone todas las nuevas arriba.";
    plainBcYes: "That is good reason to conclude that the better way really is better.", "Eso da buena razón para concluir que la forma mejor realmente es mejor.";
    plainBcTooFew: "With so few units, even a clean split is not rare enough to rule out luck at the usual cutoff of 5 in 100: make more units of each.", "Con tan pocas unidades, ni una separación limpia es lo bastante rara para descartar el azar con el umbral usual de 5 en 100: haz más unidades de cada forma.";
    plainBcOverlap: "{overlap} of the {nc} current units do as well as or better than the worst unit made the better way, so the split is not clean.", "{overlap} de las {nc} unidades actuales salen igual o mejor que la peor unidad hecha de la forma mejor, así que la separación no es limpia.";
    plainBcOverlapOne: "One of the {nc} current units does as well as or better than the worst unit made the better way, so the split is not clean.", "Una de las {nc} unidades actuales sale igual o mejor que la peor unidad hecha de la forma mejor, así que la separación no es limpia.";
    plainBcRanks: "If the two ways were the same, the new units would rank this high or higher by luck {chance}; that chance, the p-value, is {p}.", "Si las dos formas fueran iguales, las unidades nuevas quedarían así de arriba o más por azar {chance}; esa probabilidad, el valor p, es {p}.";
    plainBcRanksYes: "That is below the usual cutoff of 5 in 100, so the data still give good reason to conclude that the better way is better, though less cleanly.", "Eso está por debajo del umbral usual de 5 en 100, así que los datos aún dan buena razón para concluir que la forma mejor es mejor, aunque con menos claridad.";
    plainBcRanksNo: "That is not rare enough to conclude that the better way is better: a failed test means not shown, not proof that there is no difference.", "Eso no es lo bastante raro para concluir que la forma mejor es mejor: una prueba fallida significa no demostrado, no prueba de que no haya diferencia.";
    plainBcWorse: "In fact the new units sit on the worse side, so measuring more will not turn this into a win.", "De hecho las unidades nuevas quedan del lado peor, así que medir más no convertirá esto en un triunfo.";
    plainBcSize: "Their middle values are {mb} and {mc}; with this few units the size of that gap is rough, so measure more production units if its size matters.", "Sus valores del medio son {mb} y {mc}; con tan pocas unidades el tamaño de esa diferencia es aproximado, así que mide más unidades de producción si su tamaño importa.";
    plainBcNextYes: "Next: put the better way into production, and keep checking its results against the target, not only against the old way.", "Siguiente paso: pon la forma mejor en producción y sigue revisando sus resultados contra el objetivo, no solo contra la forma anterior.";
    plainBcNextTooFew: "Next: make a few more units each way, in random order, and rank them all again: with at least 3 of each, a clean split like this one would be rare enough by luck to settle it.", "Siguiente paso: haz unas pocas unidades más de cada forma, en orden aleatorio, y vuelve a ordenarlas todas: con al menos 3 de cada una, una separación limpia como esta sería lo bastante rara por azar para decidirlo.";
    plainBcNextNo: "Next: look at the units that broke the pattern, then repeat the test with a fresh set made in random order, rather than adding units until it passes.", "Siguiente paso: revisa las unidades que rompieron el patrón y repite la prueba con un juego nuevo hecho en orden aleatorio, en vez de agregar unidades hasta que pase.";

    // The B vs C test: The details.
    detailsBcAll: "B vs C (Bhote, World Class Quality): with n_B = {nb} and n_C = {nc}, P(every B outranks every C) = 1/C({n}, {nb}) = {pall}.", "B vs C (Bhote, World Class Quality): con n_B = {nb} y n_C = {nc}, P(cada B supera a cada C) = 1/C({n}, {nb}) = {pall}.";
    detailsBcRankHigher: "The exact one-sided Mann-Whitney test of B's rank sum W = {w} (midranks for ties), higher better: P(W ≥ {w}) = {p}.", "La prueba exacta unilateral de Mann-Whitney de la suma de rangos de B, W = {w} (rangos medios para empates), mejor más alto: P(W ≥ {w}) = {p}.";
    detailsBcRankLower: "The exact one-sided Mann-Whitney test of B's rank sum W = {w} (midranks for ties), lower better: P(W ≤ {w}) = {p}.", "La prueba exacta unilateral de Mann-Whitney de la suma de rangos de B, W = {w} (rangos medios para empates), mejor más bajo: P(W ≤ {w}) = {p}.";
    detailsBcGap: "Worst B less best C in the better direction: {gap}; median of B less median of C: {diff}.", "Peor B menos mejor C en la dirección mejor: {gap}; mediana de B menos mediana de C: {diff}.";

    // Paired comparisons and product/process search: tables, plots and readings.
    pcRanking: "Characteristics ranked by end count", "Características ordenadas por conteo de extremos";
    psRanking: "Process parameters ranked by end count", "Parámetros del proceso ordenados por conteo de extremos";
    pcFeature: "Characteristic", "Característica";
    psParameter: "Parameter", "Parámetro";
    pcMedianOf: "Median, {group}", "Mediana, {group}";
    pcNOf: "N, {group}", "N, {group}";
    pcHigher: "Higher in", "Más alto en";
    pcConfidence: "Bhote's confidence", "Confianza de Bhote";
    pcPercent: "{level}", "{level}";
    pcBelow: "below 90%", "menor que 90%";
    pcCounts: "The counts", "Los conteos";
    pcChance: "P", "P";
    pcExact: "exact", "exacta";
    pcApprox: "Tukey's large-group form", "forma de Tukey para grupos grandes";
    pcPlotTitle: "{name} in rank order", "{name} en orden de rango";
    pcValue: "{name}", "{name}";
    pcConfidenceTerm: "Bhote's confidence", "Confianza de Bhote";
    glossaryPcConfidence: "Bhote's reading of an end count: 6 as 90% confidence that the characteristic differs between good and bad units, 7 as 95%, 10 as 99% and 13 as 99.9%.", "la lectura de Bhote de un conteo de extremos: 6 como 90% de confianza de que la característica difiere entre unidades buenas y malas, 7 como 95%, 10 como 99% y 13 como 99.9%.";
    pcReadFlag: "{name}: end count {count}, P = {p}, {level} confidence.", "{name}: conteo de extremos {count}, P = {p}, {level} de confianza.";
    pcReadNone: "No end count reaches 6: the best is {name}'s {count}.", "Ningún conteo de extremos llega a 6: el mejor es el de {name}, {count}.";
    pcReadNoneCorrected: "No end count reaches 6 after Tukey's correction for unequal sizes: the best is {name}'s {count}, {effective} once corrected.", "Ningún conteo de extremos llega a 6 tras la corrección de Tukey por tamaños desiguales: el mejor es el de {name}, {count}, {effective} ya corregido.";

    // Paired comparisons and product/process search: In plain words.
    plainPcIntro: "Paired comparisons set {good} good units against {bad} bad ones, one measured characteristic at a time, to find what sets the bad units apart.", "Las comparaciones pareadas ponen {good} unidades buenas frente a {bad} malas, una característica medida a la vez, para encontrar qué distingue a las unidades malas.";
    plainPsIntro: "Product/process search sets the process records of {good} good units against those of {bad} bad ones, one setting or reading at a time, to find the condition that sets the bad units apart.", "La búsqueda de producto/proceso pone los registros del proceso de {good} unidades buenas frente a los de {bad} malas, un ajuste o lectura a la vez, para encontrar la condición que distingue a las unidades malas.";
    plainPcHow: "For each one it finds the end count: the values of one group above every value of the other, plus the values of the other below every value of the first; the bigger the count, the cleaner the split.", "Para cada una encuentra el conteo de extremos: los valores de un grupo arriba de todos los del otro, más los valores del otro abajo de todos los del primero; mientras más grande el conteo, más limpia la separación.";
    plainPcLeadHigher: "{name} splits them most clearly: the bad units run higher, {bad_mid} in the middle against {good_mid} for the good ones, an end count of {count}, which luck alone would give {chance}.", "{name} los separa con más claridad: las unidades malas van más alto, {bad_mid} en el medio contra {good_mid} de las buenas, un conteo de extremos de {count}, que el azar solo daría {chance}.";
    plainPcLeadLower: "{name} splits them most clearly: the bad units run lower, {bad_mid} in the middle against {good_mid} for the good ones, an end count of {count}, which luck alone would give {chance}.", "{name} los separa con más claridad: las unidades malas van más bajo, {bad_mid} en el medio contra {good_mid} de las buenas, un conteo de extremos de {count}, que el azar solo daría {chance}.";
    plainPcAlso: "{list} also stand out, each with an end count of 6 or more.", "{list} también destacan, cada una con un conteo de extremos de 6 o más.";
    plainPcAlsoOne: "{name} also stands out, with an end count of {count}.", "{name} también destaca, con un conteo de extremos de {count}.";
    plainPcNone: "None of them splits the groups clearly: the best end count, {name}'s {count}, is short of the 6 that Bhote takes as a clue, and luck alone would give it {chance}.", "Ninguna separa claramente a los grupos: el mejor conteo de extremos, el de {name} con {count}, no llega al 6 que Bhote toma como pista, y el azar solo lo daría {chance}.";
    plainPcNoneCorrected: "None of them splits the groups clearly: the best end count, {name}'s {count}, would be a clue, but with one group so much larger than the other a long end comes easily by luck, so {off} comes off it, leaving {effective}, short of the 6 that Bhote takes as a clue; luck alone would give the count {chance}.", "Ninguna separa claramente a los grupos: el mejor conteo de extremos, el de {name} con {count}, sería una pista, pero con un grupo tanto más grande que el otro un extremo largo sale fácil por azar, así que se le resta {off} y queda {effective}, menos del 6 que Bhote toma como pista; el azar solo daría ese conteo {chance}.";
    plainPcCleared: "{count} of them overlap completely, with an end count of 0, so they are unlikely to be the cause.", "{count} de ellas se traslapan por completo, con un conteo de extremos de 0, así que es poco probable que sean la causa.";
    plainPcClearedOne: "One of them overlaps completely, with an end count of 0, so it is unlikely to be the cause.", "Una de ellas se traslapa por completo, con un conteo de extremos de 0, así que es poco probable que sea la causa.";
    plainPcClues: "These are clues, not proof: what differs may be a result of the problem rather than its cause, and when many things are compared, one can stand out by luck.", "Estas son pistas, no pruebas: lo que difiere puede ser un efecto del problema y no su causa, y cuando se comparan muchas cosas, una puede destacar por azar.";
    plainPcNext: "Next: make units with the lead suspect improved and compare them with current ones in a B versus C test.", "Siguiente paso: haz unidades con el principal sospechoso mejorado y compáralas con las actuales en una prueba B contra C.";
    plainPsNext: "Next: set the lead suspect on purpose, high and low, check that the result follows, then hold it in its good range.", "Siguiente paso: fija el principal sospechoso a propósito, alto y bajo, revisa que el resultado lo siga y luego mantenlo en su rango bueno.";
    plainPcNextNone: "Next: measure other characteristics, or pick units further apart in quality, since none of these sets the bad units apart.", "Siguiente paso: mide otras características, o elige unidades más separadas en calidad, ya que ninguna de estas distingue a las unidades malas.";

    // Paired comparisons and product/process search: The details.
    detailsPcMethod: "Paired comparisons (Bhote, World Class Quality): Tukey's end count of each of {k} characteristics between {good} good and {bad} bad units, ranked by count, then by P; Bhote reads 6 as 90% confidence, 7 as 95%, 10 as 99% and 13 as 99.9%.", "Comparaciones pareadas (Bhote, World Class Quality): el conteo de extremos de Tukey de cada una de {k} características entre {good} unidades buenas y {bad} malas, ordenadas por conteo y luego por P; Bhote lee 6 como 90% de confianza, 7 como 95%, 10 como 99% y 13 como 99.9%.";
    detailsPsMethod: "Product/process search (Bhote, World Class Quality): Tukey's end count of each of {k} process parameters between {good} good and {bad} bad units, ranked by count, then by P; Bhote reads 6 as 90% confidence, 7 as 95%, 10 as 99% and 13 as 99.9%.", "Búsqueda de producto/proceso (Bhote, World Class Quality): el conteo de extremos de Tukey de cada uno de {k} parámetros del proceso entre {good} unidades buenas y {bad} malas, ordenados por conteo y luego por P; Bhote lee 6 como 90% de confianza, 7 como 95%, 10 como 99% y 13 como 99.9%.";
    detailsPcLead: "{name}: T = {top} + {bottom} = {count}, P(T ≥ {count}) = {p} ({how}).", "{name}: T = {top} + {bottom} = {count}, P(T ≥ {count}) = {p} ({how}).";
    detailsPcCorrected: "Bhote's levels are read from the count less Tukey's correction for unequal sizes ({off} here, from {small} and {large} units: none while the larger group has at most 3 + 4n/3, one below 2n, then ⌊(N − n + 1)/n⌋).", "Los niveles de Bhote se leen del conteo menos la corrección de Tukey por tamaños desiguales ({off} aquí, con {small} y {large} unidades: ninguna mientras el grupo mayor tiene a lo más 3 + 4n/3, uno por debajo de 2n, y luego ⌊(N − n + 1)/n⌋).";
    detailsPcMany: "With {k} compared, the chance that at least one reaches a given count by luck is larger than each one's own P.", "Con {k} comparadas, la probabilidad de que al menos una alcance un conteo dado por azar es mayor que la P de cada una.";
    detailsPcUnclassified: "{n} units with no good/bad status are left out.", "Se omiten {n} unidades sin estado de bueno/malo.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

/// A count, a whole number or a half, as it is.
fn count(x: f64) -> Value {
    num("number", x)
}

fn name(meta: &Value, i: usize) -> Value {
    meta["names"].get(i).cloned().unwrap_or(Value::Null)
}

/// A value in the data's units, a middle value or a gap: to six significant digits.
fn stat(x: f64) -> Value {
    num("sig6", x)
}

fn percent(level: f64) -> Value {
    num("percent", level)
}

/// The readings of an end-count test: the count, its chance, Tukey's adjustment and Bhote's level.
pub fn end_count_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let total = f(&value["count"]);
    let mut out = vec![match value["high"].as_u64() {
        Some(h) => m(
            "ecReadCount",
            &[
                ("count", count(total)),
                ("top", count(f(&value["top"]))),
                ("bottom", count(f(&value["bottom"]))),
                ("high", name(meta, h as usize)),
            ],
        ),
        None => p("ecReadZero"),
    }];
    let key = if value["exact"] == json!(true) { "ecReadExact" } else { "ecReadApprox" };
    out.push(m(key, &[("count", count(total)), ("p", p_shown(f(&value["p"])))]));
    if value["adjusted"] == json!(true) {
        out.push(m("ecReadAdjusted", &[("off", count(f(&value["correction"]))), ("effective", count(f(&value["effective"])))]));
    }
    if let Some(level) = value["confidence"].as_f64() {
        out.push(m("ecReadConfidence", &[("level", percent(level))]));
    }
    out
}

/// In plain words and The details of an end-count test.
pub fn end_count_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (a, b) = (name(meta, 0), name(meta, 1));
    let (first, second) = (&value["first"], &value["second"]);
    let total = f(&value["count"]);
    let pv = f(&value["p"]);
    let high = value["high"].as_u64().map(|h| h as usize);
    let mut plain = vec![m("plainEcIntro", &[("a", a.clone()), ("b", b.clone())])];

    // What the ends show.
    let seen = match high {
        Some(h) => {
            let (top, bottom) = (f(&value["top"]), f(&value["bottom"]));
            let mut seen = vec![m(
                "plainEcHigh",
                &[
                    ("high", name(meta, h)),
                    ("low", name(meta, 1 - h)),
                    ("top", count(top)),
                    ("bottom", count(bottom)),
                    ("count", count(total)),
                ],
            )];
            if top.fract() != 0.0 || bottom.fract() != 0.0 {
                seen.push(p("plainEcHalves"));
            }
            seen
        }
        None => {
            let (fmax, smax, fmin, smin) = (f(&first["max"]), f(&second["max"]), f(&first["min"]), f(&second["min"]));
            let both = (fmax > smax && fmin < smin) || (smax > fmax && smin < fmin);
            vec![p(if both { "plainEcZeroBoth" } else { "plainEcZeroTie" })]
        }
    };
    plain.push(join(seen));

    // How sure, and the answer.
    let significant = high.is_some() && pv < 0.05;
    match high {
        Some(h) => {
            let key = if value["exact"] == json!(true) { "plainEcChance" } else { "plainEcChanceApprox" };
            let mids = [f(&first["median"]), f(&second["median"])];
            let verdict = if significant {
                m(
                    "plainEcYes",
                    &[("high", name(meta, h)), ("low", name(meta, 1 - h)), ("mid_high", stat(mids[h])), ("mid_low", stat(mids[1 - h]))],
                )
            } else {
                p("plainEcNo")
            };
            plain.push(join(vec![m(key, &[("chance", chance(pv)), ("p", super::p_value(pv))]), verdict]));
            let mut rule = vec![p("plainEcTukey")];
            if value["adjusted"] == json!(true) {
                rule.push(m(
                    "plainEcTukeyAdjusted",
                    &[("off", count(f(&value["correction"]))), ("effective", count(f(&value["effective"])))],
                ));
            }
            plain.push(join(rule));
        }
        None => plain.push(p("plainEcNoZero")),
    }
    plain.push(match (significant, high) {
        (true, Some(h)) => m("plainEcNextYes", &[("high", name(meta, h))]),
        _ => p("plainEcNextNo"),
    });

    // The details.
    let (n1, n2) = (f(&first["n"]), f(&second["n"]));
    let mut details =
        vec![m("detailsEcMethod", &[("top", count(f(&value["top"]))), ("bottom", count(f(&value["bottom"]))), ("count", count(total))])];
    details.push(if value["exact"] == json!(true) {
        m(
            "detailsEcExact",
            &[
                ("count", count(total)),
                ("p", p_shown(pv)),
                ("n", num("count", n1 + n2)),
                ("n1", num("count", n1)),
                ("n2", num("count", n2)),
            ],
        )
    } else {
        m("detailsEcApprox", &[("count", count(total)), ("p", p_shown(pv)), ("share", num("sig6", n1 / (n1 + n2)))])
    });
    let (small, large) = (n1.min(n2), n1.max(n2));
    let mut rule = Vec::new();
    rule.push(m("detailsEcCritical", &[("effective", count(f(&value["effective"])))]));
    if value["beyond"] == json!(true) {
        rule.push(m(
            "detailsEcBeyond",
            &[("large", num("count", large)), ("twice", num("count", 2.0 * small)), ("off", count(f(&value["correction"])))],
        ));
    } else if value["adjusted"] == json!(true) {
        rule.push(m("detailsEcAdjusted", &[("small", num("count", small)), ("large", num("count", large))]));
    }
    rule.push(match value["confidence"].as_f64() {
        Some(level) => m("detailsEcBhote", &[("level", percent(level))]),
        None => p("detailsEcBhoteNone"),
    });
    details.push(join(rule));
    details.push(m(
        "detailsEcMedians",
        &[
            ("a", a),
            ("ma", stat(f(&first["median"]))),
            ("b", b),
            ("mb", stat(f(&second["median"]))),
            ("diff", stat(f(&value["medianDiff"]))),
        ],
    ));
    (plain, details)
}

/// The readings of a B vs C test.
pub fn b_vs_c_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let (nb, nc) = (f(&value["better"]["n"]), f(&value["current"]["n"]));
    vec![if value["allOutrank"] == json!(true) {
        m("bcReadAll", &[("n", num("count", nb + nc)), ("nb", num("count", nb)), ("p", num("sig4", f(&value["pAll"])))])
    } else {
        m("bcReadOverlap", &[("overlap", num("count", f(&value["overlap"]))), ("nc", num("count", nc)), ("p", p_shown(f(&value["p"])))])
    }]
}

/// In plain words and The details of a B vs C test.
pub fn b_vs_c_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (nb, nc) = (f(&value["better"]["n"]), f(&value["current"]["n"]));
    let higher = value["higher"] == json!(true);
    let all = value["allOutrank"] == json!(true);
    let (p_all, pv) = (f(&value["pAll"]), f(&value["p"]));
    let mut plain = vec![m(
        if higher { "plainBcIntroHigher" } else { "plainBcIntroLower" },
        &[("b", name(meta, 0)), ("c", name(meta, 1)), ("n", num("count", nb + nc))],
    )];
    let passed = if all {
        let ways = (1.0 / p_all).round();
        plain.push(m(
            "plainBcAll",
            &[
                ("nb", num("count", nb)),
                ("nc", num("count", nc)),
                ("worst", stat(f(&value["worstBetter"]))),
                ("best", stat(f(&value["bestCurrent"]))),
            ],
        ));
        let passed = p_all <= 0.05 + 1e-12;
        plain.push(join(vec![
            m("plainBcLuck", &[("chance", chance(p_all)), ("ways", num("count", ways))]),
            p(if passed { "plainBcYes" } else { "plainBcTooFew" }),
        ]));
        passed
    } else {
        let overlap = f(&value["overlap"]);
        let mut seen = vec![if overlap == 1.0 {
            m("plainBcOverlapOne", &[("nc", num("count", nc))])
        } else {
            m("plainBcOverlap", &[("overlap", num("count", overlap)), ("nc", num("count", nc))])
        }];
        let passed = pv < 0.05;
        seen.push(m("plainBcRanks", &[("chance", chance(pv)), ("p", super::p_value(pv))]));
        seen.push(p(if passed { "plainBcRanksYes" } else { "plainBcRanksNo" }));
        // The new units' middle on the worse side of the current ones'.
        let diff = f(&value["medianDiff"]);
        if !passed && (if higher { diff < 0.0 } else { diff > 0.0 }) {
            seen.push(p("plainBcWorse"));
        }
        plain.push(join(seen));
        passed
    };
    plain.push(m("plainBcSize", &[("mb", stat(f(&value["better"]["median"]))), ("mc", stat(f(&value["current"]["median"])))]));
    plain.push(p(if passed {
        "plainBcNextYes"
    } else if all {
        "plainBcNextTooFew"
    } else {
        "plainBcNextNo"
    }));

    let details = vec![
        m(
            "detailsBcAll",
            &[("nb", num("count", nb)), ("nc", num("count", nc)), ("n", num("count", nb + nc)), ("pall", num("sig6", p_all))],
        ),
        m(
            if higher { "detailsBcRankHigher" } else { "detailsBcRankLower" },
            &[("w", num("number", f(&value["rankSum"]))), ("p", p_shown(pv))],
        ),
        m("detailsBcGap", &[("gap", stat(f(&value["gap"]))), ("diff", stat(f(&value["medianDiff"])))]),
    ];
    (plain, details)
}

fn order(value: &Value) -> Vec<usize> {
    value["order"].as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// The readings of a paired comparison or product/process search: each characteristic that reaches
/// an end count of 6, or the best one.
pub fn search_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let features = value["features"].as_array().cloned().unwrap_or_default();
    let ranked = order(value);
    let flagged: Vec<Value> = ranked
        .iter()
        .filter_map(|&i| {
            let row = &features[i];
            row["confidence"].as_f64().map(|level| {
                m(
                    "pcReadFlag",
                    &[("name", name(meta, i)), ("count", count(f(&row["count"]))), ("p", p_shown(f(&row["p"]))), ("level", percent(level))],
                )
            })
        })
        .collect();
    if !flagged.is_empty() {
        return flagged;
    }
    let best = ranked.first().copied().unwrap_or(0);
    let row = &features[best];
    if f(&row["count"]) >= 6.0 {
        return vec![m(
            "pcReadNoneCorrected",
            &[("name", name(meta, best)), ("count", count(f(&row["count"]))), ("effective", count(f(&row["effective"])))],
        )];
    }
    vec![m("pcReadNone", &[("name", name(meta, best)), ("count", count(f(&row["count"])))])]
}

/// In plain words and The details of a paired comparison or product/process search.
pub fn search_story(meta: &Value, value: &Value, process: bool) -> (Vec<Value>, Vec<Value>) {
    let features = value["features"].as_array().cloned().unwrap_or_default();
    let ranked = order(value);
    let (good, bad) = (f(&value["good"]), f(&value["bad"]));
    let mut plain = vec![join(vec![
        m(if process { "plainPsIntro" } else { "plainPcIntro" }, &[("good", num("count", good)), ("bad", num("count", bad))]),
        p("plainPcHow"),
    ])];
    let sig = |x: f64| num("sig6", x);
    let lead = ranked.first().copied().unwrap_or(0);
    let row = &features[lead];
    let found = row["confidence"].as_f64().is_some();
    if found {
        // The bad units' side: the group holding the top, or the middle values where neither does.
        let bad_higher = match row["high"].as_u64() {
            Some(h) => h == 1,
            None => f(&row["bad"]["median"]) > f(&row["good"]["median"]),
        };
        let mut seen = vec![m(
            if bad_higher { "plainPcLeadHigher" } else { "plainPcLeadLower" },
            &[
                ("name", name(meta, lead)),
                ("bad_mid", sig(f(&row["bad"]["median"]))),
                ("good_mid", sig(f(&row["good"]["median"]))),
                ("count", count(f(&row["count"]))),
                ("chance", chance(f(&row["p"]))),
            ],
        )];
        let others: Vec<usize> = ranked.iter().skip(1).copied().filter(|&i| features[i]["confidence"].as_f64().is_some()).collect();
        match others.as_slice() {
            [] => {}
            [one] => seen.push(m("plainPcAlsoOne", &[("name", name(meta, *one)), ("count", count(f(&features[*one]["count"])))])),
            many => seen.push(m("plainPcAlso", &[("list", list(many.iter().map(|&i| name(meta, i)).collect()))])),
        }
        plain.push(join(seen));
    } else if f(&row["count"]) >= 6.0 {
        // A count of 6 or more short of Bhote's levels only once Tukey's correction comes off it.
        plain.push(m(
            "plainPcNoneCorrected",
            &[
                ("name", name(meta, lead)),
                ("count", count(f(&row["count"]))),
                ("off", count(f(&row["correction"]))),
                ("effective", count(f(&row["effective"]))),
                ("chance", chance(f(&row["p"]))),
            ],
        ));
    } else {
        plain.push(m("plainPcNone", &[("name", name(meta, lead)), ("count", count(f(&row["count"]))), ("chance", chance(f(&row["p"])))]));
    }
    let zeros = features.iter().filter(|row| f(&row["count"]) == 0.0).count();
    let mut closing = Vec::new();
    match zeros {
        0 => {}
        1 => closing.push(p("plainPcClearedOne")),
        n => closing.push(m("plainPcCleared", &[("count", num("count", n as f64))])),
    }
    if found {
        closing.push(p("plainPcClues"));
    }
    if !closing.is_empty() {
        plain.push(join(closing));
    }
    plain.push(p(match (found, process) {
        (false, _) => "plainPcNextNone",
        (true, false) => "plainPcNext",
        (true, true) => "plainPsNext",
    }));

    let k = features.len() as f64;
    let mut details = vec![m(
        if process { "detailsPsMethod" } else { "detailsPcMethod" },
        &[("k", num("count", k)), ("good", num("count", good)), ("bad", num("count", bad))],
    )];
    let leads: Vec<Value> = ranked
        .iter()
        .take(3)
        .filter(|&&i| f(&features[i]["count"]) > 0.0)
        .map(|&i| {
            let row = &features[i];
            m(
                "detailsPcLead",
                &[
                    ("name", name(meta, i)),
                    ("top", count(f(&row["top"]))),
                    ("bottom", count(f(&row["bottom"]))),
                    ("count", count(f(&row["count"]))),
                    ("p", p_shown(f(&row["p"]))),
                    ("how", p(if row["exact"] == json!(true) { "pcExact" } else { "pcApprox" })),
                ],
            )
        })
        .collect();
    if !leads.is_empty() {
        details.push(join(leads));
    }
    let (small, large) = (good.min(bad), good.max(bad));
    if let Some(off) = features.iter().map(|row| f(&row["correction"])).filter(|c| *c > 0.0).reduce(f64::max) {
        details.push(m("detailsPcCorrected", &[("off", count(off)), ("small", num("count", small)), ("large", num("count", large))]));
    }
    if k > 1.0 {
        details.push(m("detailsPcMany", &[("k", num("count", k))]));
    }
    let unclassified = f(&value["unclassified"]);
    if unclassified > 0.0 {
        details.push(m("detailsPcUnclassified", &[("n", num("count", unclassified))]));
    }
    (plain, details)
}
