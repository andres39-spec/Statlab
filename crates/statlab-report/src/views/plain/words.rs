//! The words of In plain words and The details, by key, in English and Spanish (tú form).

words! {
    // How often, in everyday words.
    plainChanceAbout: "about {count} times in {total}", "unas {count} veces de cada {total}";
    plainChanceOnce: "about once in {total}", "más o menos una vez de cada {total}";
    plainChanceAlways: "almost every time", "casi siempre";
    plainChanceUnder: "less than once in a million", "menos de una vez en un millón";
    plainChanceUnknown: "an unknown number of times", "un número desconocido de veces";
    plainOutOf: "{count} in {total}", "{count} de cada {total}";
    plainTotal100: "100", "100";
    plainTotal1000: "a thousand", "mil";
    plainTotal10000: "ten thousand", "diez mil";
    plainTotal100000: "a hundred thousand", "cien mil";
    plainTotal1000000: "a million", "un millón";
    plainEvery1000: "thousand", "mil";
    plainEvery10000: "ten thousand", "diez mil";
    plainEvery100000: "hundred thousand", "cien mil";
    plainEvery1000000: "million", "millón";
    plainPIs: "{p}", "{p}";
    plainPBelow: "less than {p}", "menor que {p}";
    plainJoin: "{first} {second}", "{first} {second}";
    plainEmpty: "", "";
    plainOfEvery: "{count} of every {total}", "{count} de cada {total}";
    plainAnd: "{a} and {b}", "{a} y {b}";
    plainComma: "{a}, {b}", "{a}, {b}";
    plainSemicolon: "{a}; {b}", "{a}; {b}";

    // A test of an estimate against a value: the question, the answer, how sure, the likely range.
    plainQNotEqual: "You asked whether {subject} is different from {h}.", "Preguntaste si {subject} es diferente de {h}.";
    plainQLess: "You asked whether {subject} is below {h}.", "Preguntaste si {subject} está por debajo de {h}.";
    plainQGreater: "You asked whether {subject} is above {h}.", "Preguntaste si {subject} está por encima de {h}.";
    plainQRange: "You asked for a likely range for {subject}.", "Pediste un rango probable para {subject}.";
    plainYesNotEqual: "So the answer is yes: the data give good reason to conclude that {subject} is not {h}.", "Así que la respuesta es sí: los datos dan buenas razones para concluir que {subject} no es {h}.";
    plainYesLess: "So the answer is yes: the data give good reason to conclude that {subject} is below {h}.", "Así que la respuesta es sí: los datos dan buenas razones para concluir que {subject} está por debajo de {h}.";
    plainYesGreater: "So the answer is yes: the data give good reason to conclude that {subject} is above {h}.", "Así que la respuesta es sí: los datos dan buenas razones para concluir que {subject} está por encima de {h}.";
    plainNoNotEqual: "But these data can't tell whether {subject} really differs from {h}: a gap like this could come from luck alone.", "Pero estos datos no alcanzan para saber si {subject} de verdad se aleja de {h}: una diferencia así podría deberse solo al azar.";
    plainNoLess: "But these data can't show that {subject} is below {h}.", "Pero estos datos no alcanzan para mostrar que {subject} esté por debajo de {h}.";
    plainNoGreater: "But these data can't show that {subject} is above {h}.", "Pero estos datos no alcanzan para mostrar que {subject} esté por encima de {h}.";
    plainHowSure: "How sure is that? The p-value tells you: it is the chance of a gap at least this big from luck alone, if {nothing}. Here it is {p}, so luck alone would give a gap like this {chance}.", "¿Qué tan seguro es eso? El valor p te lo dice: es la probabilidad de ver una diferencia al menos así de grande solo por azar, si {nothing}. Aquí es {p}, así que el puro azar daría una diferencia así {chance}.";
    plainBelowCutoff: "You chose a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck). This is rarer than that, so luck is a poor explanation.", "Elegiste un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar). Esto es más raro, así que el azar no lo explica bien.";
    plainAboveCutoff: "You chose a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck). This is not that rare, so luck could explain it. That does not prove there is no gap; it only means these data are not enough to tell.", "Elegiste un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar). Esto no es tan raro, así que el azar podría explicarlo. Eso no prueba que no haya diferencia; solo quiere decir que estos datos no alcanzan para saberlo.";
    plainRangeBoth: "Counting everything the process makes, not only what you measured, {subject} is likely between {lower} and {upper}.", "Contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que {subject} esté entre {lower} y {upper}.";
    plainRangeAtMost: "Counting everything the process makes, not only what you measured, {subject} is likely at most {upper}.", "Contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que {subject} no pase de {upper}.";
    plainRangeAtLeast: "Counting everything the process makes, not only what you measured, {subject} is likely at least {lower}.", "Contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que {subject} sea por lo menos {lower}.";
    plainRangeNone: "There are too few values to work out a likely range for {subject}.", "Hay muy pocos valores para calcular un rango probable para {subject}.";
    plainLikely: "Likely here means {level} confidence: a range worked out this way catches the true value for {share} samples.", "Lo más probable quiere decir aquí {level} de confianza: un rango calculado así atrapa el valor verdadero en {share} muestras.";
    plainNoGap: "That does not prove there is no gap; it only means these data are not enough to tell.", "Eso no prueba que no haya diferencia; solo quiere decir que estos datos no alcanzan para saberlo.";

    // What a test leans on.
    plainSmallBell: "With only {n} values, the answer leans on the values following a bell-shaped curve: most values near the average and fewer far from it. A histogram of them, a chart of bars that count the values in each range, shows whether they do.", "Con solo {n} valores, la respuesta depende de que los valores sigan una curva en forma de campana: la mayoría de los valores cerca del promedio y menos lejos de él. Un histograma de ellos, una gráfica de barras que cuenta los valores en cada rango, te muestra si es así.";
    plainFairSample: "The answer also assumes the values are a fair sample, taken while the process ran steadily; a control chart, which plots the values in time order, shows whether it did.", "La respuesta también supone que los valores son una muestra justa, tomada mientras el proceso estaba estable; una gráfica de control, que grafica los valores en el orden en que se tomaron, te muestra si lo estaba.";
    plainNextMore: "Next: if a gap as big as the likely range allows would matter to you, measure more; more values make the range narrower. Stat › Power and Sample Size works out how many you need, from the power you want (the chance of noticing a gap of a size you choose).", "Siguiente paso: si una diferencia tan grande como la que permite el rango probable te importaría, mide más; con más valores el rango se angosta. Estadísticas › Potencia y tamaño de muestra calcula cuántos necesitas a partir de la potencia que quieras (la probabilidad de notar una diferencia del tamaño que elijas).";
    plainNextNarrow: "Next: if the range is too wide to be useful, measure more; more values make it narrower.", "Siguiente paso: si el rango es demasiado ancho para servirte, mide más; con más valores se angosta.";
}
