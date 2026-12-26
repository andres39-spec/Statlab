//! The Assistant's report cards in words (P10): each check's name, what it found and what that
//! means and calls for, which serve the card's table and In plain words alike, and The details,
//! with the thresholds `statlab-engine`'s `assistant.rs` holds.

words! {
    // The verdicts: a mark and a word, never color alone. The marks are ones every report can print.
    cardGood: "• Good", "• Bien";
    cardCaution: "! Caution", "! Cuidado";
    cardStop: "× Stop", "× Alto";
    cardNone: "– Not checked", "– Sin revisar";
    cardTable: "Report card: {command}", "Boleta de revisión: {command}";
    cardCheck: "Check", "Revisión";
    cardVerdict: "Verdict", "Veredicto";
    cardFound: "What was found", "Qué se encontró";
    cardDo: "What it means and what to do", "Qué significa y qué hacer";
    cardNumbers: "The numbers behind the checks", "Los números detrás de las revisiones";
    cardNumber: "Number", "Número";
    cardValue: "Value", "Valor";

    // The checks' names.
    cardNameAmount: "Enough data", "Datos suficientes";
    cardNameUnusual: "Unusual values", "Valores raros";
    cardNameShape: "Shape of the data", "Forma de los datos";
    cardNameSpread: "Equal spreads", "Dispersión pareja";
    cardNameOrder: "Steady over time", "Estable en el tiempo";
    cardNameDirection: "One side or both", "Un lado o los dos";
    cardNameCounts: "Enough of each outcome", "Suficientes de cada resultado";
    cardNameMissing: "Missing values", "Valores faltantes";
    cardNameStability: "Stable process", "Proceso estable";
    cardNameResolution: "Recorded finely enough", "Registro lo bastante fino";
    cardNameCenter: "Aim and limits", "Puntería y límites";
    cardNameLimits: "Points outside the limits", "Puntos fuera de los límites";
    cardNameMemory: "Each point on its own", "Cada punto por su cuenta";
    cardNameSubgroups: "How the groups were taken", "Cómo se tomaron los grupos";
    cardNameScatter: "Scatter beyond chance", "Dispersión más allá del azar";
    cardNameParts: "Enough parts", "Piezas suficientes";
    cardNameOperators: "Enough people", "Personas suficientes";
    cardNameBalance: "Repeats, the same for all", "Repeticiones parejas";
    cardNameCover: "Parts that cover the range", "Piezas que cubren el rango";
    cardNameRanges: "Even repeat readings", "Lecturas repetidas parejas";
    cardNameStandard: "Known right answers", "Respuestas correctas conocidas";
    cardNameCurvature: "A bend left out", "Una curva sin incluir";
    cardNameFan: "Even scatter", "Dispersión uniforme";
    cardNameTogether: "Predictors that move together", "Predictores que se mueven juntos";
    cardNameBeyond: "Predictions inside the data", "Predicciones dentro de los datos";
    cardNameFit: "The model fits", "El modelo se ajusta";
    cardNameRepeats: "Runs to judge luck by", "Corridas para juzgar el azar";
    cardNameSettings: "Runs at their settings", "Corridas en su nivel";
    cardNameAliasing: "Effects told apart", "Efectos que se distinguen";
    cardNameCrowding: "Points on top of each other", "Puntos encimados";

    // Where a value is.
    plainCardRow: "row {row}", "la fila {row}";
    plainCardPlace: "value number {row}", "el valor número {row}";
    plainCardDifferences: "the differences", "las diferencias";
    plainCardNeeded: "about {n} a sample", "unos {n} por muestra";
    plainCardNeededMany: "a much larger sample", "una muestra mucho más grande";

    // The summary.
    plainCardIntro: "This card looks at the data behind the result it goes with and says how far you can lean on it.", "Esta boleta revisa los datos detrás del resultado al que acompaña y dice cuánto puedes confiar en él.";
    plainCardAllGood: "Nothing here gives you a reason to doubt the result: every check that could be made came out good.", "Nada aquí te da motivo para dudar del resultado: todas las revisiones que se pudieron hacer salieron bien.";
    plainCardCautions: "Read the result with care: something here could make it say more than the data do.", "Lee el resultado con cuidado: algo aquí podría hacerlo decir más de lo que dicen los datos.";
    plainCardStops: "Do not act on the result yet: something here can make it wrong or empty, and the card says what to fix first.", "No actúes todavía con el resultado: algo aquí puede hacerlo equivocado o vacío, y la boleta dice qué arreglar primero.";
    plainCardCounts: "Checks that came out good: {good}. That ask for care: {caution}. That say stop: {stop}. Not made: {none}.", "Revisiones que salieron bien: {good}. Que piden cuidado: {caution}. Que dicen alto: {stop}. Sin hacer: {none}.";
    plainCardStopLead: "Stop, {name}:", "Alto, {name}:";
    plainCardCautionLead: "Caution, {name}:", "Cuidado, {name}:";
    plainCardGoodLead: "What came out good: {names}.", "Lo que salió bien: {names}.";
    plainCardNoneLead: "What could not be checked: {names}. The table says why for each.", "Lo que no se pudo revisar: {names}. La tabla dice por qué en cada caso.";
    plainCardLuck: "A check can also raise a flag by luck: on good data, a card has at least one caution between 2 and 7 times in 100. Take a caution as a reason to look, not as proof that something is wrong.", "Una revisión también puede levantar la mano por azar: con datos buenos, una boleta trae al menos un cuidado entre 2 y 7 veces de cada 100. Toma un cuidado como razón para mirar, no como prueba de que algo está mal.";
    plainCardNext: "Next: fix the stops first, then look into the cautions, and run the analysis again; the card is worked out again with it.", "Siguiente paso: arregla primero los altos, luego mira los cuidados y vuelve a correr el análisis; la boleta se calcula otra vez con él.";
    plainCardNextGood: "Next: read the result itself. A good card says the data can bear the analysis, not that the answer is the one you hoped for.", "Siguiente paso: lee el resultado. Una boleta buena dice que los datos aguantan el análisis, no que la respuesta sea la que esperabas.";

    // A check these data cannot answer.
    plainCardTooFew: "There is too little here, or too little variety, to check this.", "Aquí hay muy pocos datos, o demasiado iguales, para revisar esto.";
    plainCardTooFewDo: "This is not a good sign or a bad one. More data would let the card check it.", "No es buena ni mala señal. Con más datos la boleta podría revisarlo.";

    // Enough data, for a test of averages.
    plainCardAmountFlat: "Every value is the same, so there is no spread to judge a gap against.", "Todos los valores son iguales, así que no hay dispersión contra la cual juzgar una diferencia.";
    plainCardAmountFlatDo: "Real parts always vary a little. Check the gauge and record more digits.", "Las piezas de verdad siempre varían un poco. Revisa el instrumento y registra más dígitos.";
    plainCardAmountHardlyAny: "Values a sample: {n}. That is too few to know how much they vary.", "Valores por muestra: {n}. Son muy pocos para saber cuánto varían.";
    plainCardAmountHardlyAnyDo: "Any answer from so few is close to a guess. Measure at least 10 a sample.", "Cualquier respuesta con tan pocos es casi una adivinanza. Mide por lo menos 10 por muestra.";
    plainCardAmountFew: "Values a sample: {n}. With that many, the test notices a gap of about {detectable} four times out of five.", "Valores por muestra: {n}. Con esos, la prueba nota una diferencia de alrededor de {detectable} cuatro de cada cinco veces.";
    plainCardAmountFewDo: "With fewer than 10, how much the values vary is itself a rough guess. Measure more if a smaller gap would matter to you.", "Con menos de 10, cuánto varían los valores es también una estimación burda. Mide más si te importaría una diferencia más chica.";
    plainCardAmountSees: "Values a sample: {n}. With that many, the test notices a gap of about {detectable} four times out of five.", "Valores por muestra: {n}. Con esos, la prueba nota una diferencia de alrededor de {detectable} cuatro de cada cinco veces.";
    plainCardAmountSeesDo: "If a smaller gap would matter to you, measure more; a smaller one can slip by.", "Si te importaría una diferencia más chica, mide más; una más chica se puede escapar.";
    plainCardAmountPower: "Values a sample: {n}. If the true gap were {difference}, a study like this would notice it about {power} of the time.", "Valores por muestra: {n}. Si la diferencia verdadera fuera {difference}, un estudio así la notaría alrededor de {power} de las veces.";
    plainCardAmountPowerDo: "That is enough for the gap you said matters: 80% is the usual aim.", "Alcanza para la diferencia que dijiste que importa: lo usual es buscar 80 %.";
    plainCardAmountFound: "Values a sample: {n}. If the true gap were {difference}, a study like this would notice it only about {power} of the time, but this one did find a difference.", "Valores por muestra: {n}. Si la diferencia verdadera fuera {difference}, un estudio así la notaría solo alrededor de {power} de las veces, pero este sí encontró una diferencia.";
    plainCardAmountFoundDo: "The finding stands, but a small study tends to overstate a gap it finds. Read the likely range, not only the middle of it.", "El hallazgo se sostiene, pero un estudio chico tiende a exagerar la diferencia que encuentra. Lee el rango probable, no solo su centro.";
    plainCardAmountWeak: "Values a sample: {n}. If the true gap were {difference}, a study like this would notice it only about {power} of the time.", "Valores por muestra: {n}. Si la diferencia verdadera fuera {difference}, un estudio así la notaría solo alrededor de {power} de las veces.";
    plainCardAmountWeakDo: "So finding nothing does not rule that gap out. To notice it 80% of the time, take {needed}.", "Así que no encontrar nada no la descarta. Para notarla el 80 % de las veces, toma {needed}.";
    plainCardAmountBlind: "Values a sample: {n}. If the true gap were {difference}, a study like this would miss it more often than not: it notices it about {power} of the time.", "Valores por muestra: {n}. Si la diferencia verdadera fuera {difference}, un estudio así la pasaría por alto más veces de las que la vería: la nota alrededor de {power} de las veces.";
    plainCardAmountBlindDo: "Finding nothing here says next to nothing. Before you decide, take {needed}, which would notice it 80% of the time.", "No encontrar nada aquí no dice casi nada. Antes de decidir, toma {needed}, con lo que la notarías el 80 % de las veces.";
    plainCardAmountNoPower: "The chance of noticing the gap you said matters can't be worked out from these data.", "Con estos datos no se puede calcular la probabilidad de notar la diferencia que dijiste que importa.";
    plainCardAmountNoPowerDo: "StatLab's commands for planning how much to measure work it out from numbers you type.", "Los comandos de StatLab para planear cuánto medir la calculan con números que escribas.";
    // For shares and rates.
    plainCardAmountItems: "Items a sample: {n}.", "Artículos por muestra: {n}.";
    plainCardAmountItemsDo: "Enough for a rough share. Say what gap matters to you and the card works out the chance of noticing it.", "Alcanza para una proporción aproximada. Di qué diferencia te importa y la boleta calcula la probabilidad de notarla.";
    plainCardAmountFewItems: "Items a sample: {n}. With fewer than 30, a share can be off by 20 points or more.", "Artículos por muestra: {n}. Con menos de 30, una proporción puede fallar por 20 puntos o más.";
    plainCardAmountFewItemsDo: "Pass or fail says little about each item, so shares need many. Check a few hundred if you can, or measure instead of judging.", "Pasa o no pasa dice poco de cada artículo, así que las proporciones piden muchos. Revisa unos cientos si puedes, o mide en vez de juzgar.";
    plainCardAmountRate: "Events in the smallest sample: {events}.", "Eventos en la muestra más chica: {events}.";
    plainCardAmountRateDo: "Enough to know the rate to within about half of itself or better.", "Alcanza para conocer la tasa con un margen de cerca de la mitad de ella, o mejor.";
    plainCardAmountRateFew: "Events in the smallest sample: {events}. A rate from so few could easily be half or double.", "Eventos en la muestra más chica: {events}. Una tasa con tan pocos fácilmente podría ser la mitad o el doble.";
    plainCardAmountRateFewDo: "Watch for longer or over more units, until you have 10 events or more.", "Observa más tiempo o más unidades, hasta tener 10 eventos o más.";
    plainCardAmountRateHardlyAny: "Events in the smallest sample: {events}. That hardly says anything about the rate.", "Eventos en la muestra más chica: {events}. Eso casi no dice nada de la tasa.";
    plainCardAmountRateHardlyAnyDo: "Watch for much longer before comparing rates, or measure something that varies on every part.", "Observa mucho más tiempo antes de comparar tasas, o mide algo que varíe en cada pieza.";
    // For spreads.
    plainCardAmountSpreadKnown: "Values in the smallest sample: {n}. How much they vary is known to within about {margin} either way.", "Valores en la muestra más chica: {n}. Cuánto varían se conoce con un margen de alrededor de {margin} a cada lado.";
    plainCardAmountSpreadKnownDo: "Fair for comparing spreads, which take more data than averages do.", "Razonable para comparar dispersiones, que piden más datos que los promedios.";
    plainCardAmountSpreadRough: "Values in the smallest sample: {n}. How much they vary is known only to within about {margin} either way.", "Valores en la muestra más chica: {n}. Cuánto varían se conoce solo con un margen de alrededor de {margin} a cada lado.";
    plainCardAmountSpreadRoughDo: "Only large differences in spread will show. Take 30 or more a sample if smaller ones matter.", "Solo se verán diferencias grandes de dispersión. Toma 30 o más por muestra si te importan otras más chicas.";
    plainCardAmountSpreadUnknown: "Values in the smallest sample: {n}. That is too few to know how much they vary.", "Valores en la muestra más chica: {n}. Son muy pocos para saber cuánto varían.";
    plainCardAmountSpreadUnknownDo: "Take at least 10 a sample, better 30, before comparing spreads.", "Toma por lo menos 10 por muestra, mejor 30, antes de comparar dispersiones.";
    // For capability.
    plainCardAmountValues: "Values: {n}.", "Valores: {n}.";
    plainCardAmountValuesDo: "Enough to know how well the process fits its limits to within about 15%.", "Alcanza para saber qué tan bien cabe el proceso en sus límites con un margen de cerca de 15 %.";
    plainCardAmountValuesFew: "Values: {n}. With fewer than 100, how well the process fits its limits is known only roughly.", "Valores: {n}. Con menos de 100, qué tan bien cabe el proceso en sus límites solo se conoce de forma aproximada.";
    plainCardAmountValuesFewDo: "Treat the numbers as a first look, and use their likely ranges. Measure 100 parts over several shifts before you sign off on them.", "Toma los números como un primer vistazo y usa sus rangos probables. Mide 100 piezas en varios turnos antes de aprobar con ellos.";
    plainCardAmountValuesFewSubgroups: "Values: {n}, taken on only {subgroups} occasions.", "Valores: {n}, tomados en solo {subgroups} ocasiones.";
    plainCardAmountValuesFewSubgroupsDo: "Many parts from few occasions miss what changes between them. Spread the same number over 20 occasions or more.", "Muchas piezas de pocas ocasiones no muestran lo que cambia entre ellas. Reparte la misma cantidad en 20 ocasiones o más.";
    plainCardAmountValuesHardlyAny: "Values: {n}. With fewer than 25, a good process and a poor one can give the same numbers.", "Valores: {n}. Con menos de 25, un proceso bueno y uno malo pueden dar los mismos números.";
    plainCardAmountValuesHardlyAnyDo: "Do not accept or reject a process on this. Measure 100 parts or more.", "No aceptes ni rechaces un proceso con esto. Mide 100 piezas o más.";
    // For charts and counted samples.
    plainCardAmountPoints: "Points on the chart: {points}.", "Puntos en la gráfica: {points}.";
    plainCardAmountPointsDo: "Enough to trust where its limits are.", "Alcanza para confiar en dónde quedan sus límites.";
    plainCardAmountPointsFew: "Points on the chart: {points}. With fewer than 20 its limits are still rough.", "Puntos en la gráfica: {points}. Con menos de 20 sus límites todavía son aproximados.";
    plainCardAmountPointsFewDo: "Use the chart, but work its limits out again once you have 20 to 25 points.", "Usa la gráfica, pero vuelve a calcular sus límites cuando tengas de 20 a 25 puntos.";
    plainCardAmountPointsHardlyAny: "Points on the chart: {points}. With fewer than 10 its limits could land almost anywhere.", "Puntos en la gráfica: {points}. Con menos de 10 sus límites podrían quedar casi en cualquier lado.";
    plainCardAmountPointsHardlyAnyDo: "Collect at least 20 points before you judge the process by it.", "Junta por lo menos 20 puntos antes de juzgar el proceso con ella.";
    plainCardAmountSubgroups: "Groups on the chart: {points}.", "Grupos en la gráfica: {points}.";
    plainCardAmountSubgroupsDo: "Enough to trust where its limits are.", "Alcanza para confiar en dónde quedan sus límites.";
    plainCardAmountSubgroupsFew: "Groups on the chart: {points}. With fewer than 20 its limits are still rough.", "Grupos en la gráfica: {points}. Con menos de 20 sus límites todavía son aproximados.";
    plainCardAmountSubgroupsFewDo: "Use the chart, but work its limits out again once you have 20 to 25 groups.", "Usa la gráfica, pero vuelve a calcular sus límites cuando tengas de 20 a 25 grupos.";
    plainCardAmountSubgroupsHardlyAny: "Groups on the chart: {points}. With fewer than 10 its limits could land almost anywhere.", "Grupos en la gráfica: {points}. Con menos de 10 sus límites podrían quedar casi en cualquier lado.";
    plainCardAmountSubgroupsHardlyAnyDo: "Collect at least 20 groups before you judge the process by it.", "Junta por lo menos 20 grupos antes de juzgar el proceso con ella.";
    plainCardAmountSamples: "Samples counted: {points}.", "Muestras contadas: {points}.";
    plainCardAmountSamplesDo: "Enough to see whether the rate holds from sample to sample.", "Alcanza para ver si la tasa se mantiene de muestra a muestra.";
    plainCardAmountSamplesFew: "Samples counted: {points}. With fewer than 20 it is hard to see whether the rate holds.", "Muestras contadas: {points}. Con menos de 20 es difícil ver si la tasa se mantiene.";
    plainCardAmountSamplesFewDo: "Treat the rate as a first look and keep counting to 20 samples or more.", "Toma la tasa como un primer vistazo y sigue contando hasta 20 muestras o más.";
    plainCardAmountSamplesHardlyAny: "Samples counted: {points}. That is too few to see whether the rate holds.", "Muestras contadas: {points}. Son muy pocas para ver si la tasa se mantiene.";
    plainCardAmountSamplesHardlyAnyDo: "Count at least 20 samples over time before you quote this rate.", "Cuenta por lo menos 20 muestras a lo largo del tiempo antes de citar esta tasa.";
    // For readings of a reference.
    plainCardAmountReadings: "Readings of the part: {n}.", "Lecturas de la pieza: {n}.";
    plainCardAmountReadingsDo: "Enough to know the gauge's own scatter to within about 20%.", "Alcanza para conocer la dispersión propia del instrumento con un margen de cerca de 20 %.";
    plainCardAmountFewReadings: "Readings of the part: {n}. With fewer than 50 the gauge's own scatter is known only roughly.", "Lecturas de la pieza: {n}. Con menos de 50 la dispersión propia del instrumento solo se conoce de forma aproximada.";
    plainCardAmountFewReadingsDo: "A clear pass or a clear fail still counts. If the gauge is close to the line, take 50 readings.", "Un aprobado claro o un reprobado claro sí cuentan. Si el instrumento queda cerca de la raya, toma 50 lecturas.";
    plainCardAmountHardlyAnyReadings: "Readings of the part: {n}. With fewer than 25 a good gauge and a poor one can look alike.", "Lecturas de la pieza: {n}. Con menos de 25 un instrumento bueno y uno malo se pueden ver iguales.";
    plainCardAmountHardlyAnyReadingsDo: "Take 50 readings of the same part before you accept or reject the gauge.", "Toma 50 lecturas de la misma pieza antes de aceptar o rechazar el instrumento.";
    plainCardAmountPerMaster: "Readings of each reference part, at least: {n}.", "Lecturas de cada pieza de referencia, por lo menos: {n}.";
    plainCardAmountPerMasterDo: "Enough to know how far off the gauge is at each one.", "Alcanza para saber cuánto se desvía el instrumento en cada una.";
    plainCardAmountFewPerMaster: "Readings of the reference part with the fewest: {n}.", "Lecturas de la pieza de referencia con menos: {n}.";
    plainCardAmountFewPerMasterDo: "A small error of the gauge can hide in the scatter of so few. Read each reference part 10 times or more.", "Un error chico del instrumento se puede esconder en la dispersión de tan pocas. Lee cada pieza de referencia 10 veces o más.";
    plainCardAmountHardlyAnyPerMaster: "Readings of the reference part with the fewest: {n}. That can't tell an error from ordinary scatter.", "Lecturas de la pieza de referencia con menos: {n}. Eso no distingue un error de la dispersión normal.";
    plainCardAmountHardlyAnyPerMasterDo: "Read each reference part at least 10 times, in mixed order.", "Lee cada pieza de referencia por lo menos 10 veces, en orden mezclado.";
    // For a regression.
    plainCardAmountRows: "Rows: {n}, for {coefficients} numbers the model has to work out besides its starting level.", "Filas: {n}, para {coefficients} números que el modelo tiene que calcular además de su nivel de partida.";
    plainCardAmountRowsDo: "At least 10 rows for each, the usual rule of thumb.", "Por lo menos 10 filas para cada uno, la regla práctica usual.";
    plainCardAmountFewRows: "Rows: {n}, for {coefficients} numbers the model has to work out besides its starting level. That leaves {spare} to spare.", "Filas: {n}, para {coefficients} números que el modelo tiene que calcular además de su nivel de partida. Quedan {spare} de sobra.";
    plainCardAmountFewRowsDo: "With fewer than 10 rows for each, a model starts to follow luck, and the share it explains looks better than it is. Collect more rows or use fewer predictors.", "Con menos de 10 filas para cada uno, un modelo empieza a seguir el azar, y la parte que explica se ve mejor de lo que es. Junta más filas o usa menos predictores.";
    plainCardAmountNoneToSpare: "Rows: {n}, with only {spare} more than the numbers the model has to work out.", "Filas: {n}, con solo {spare} más que los números que el modelo tiene que calcular.";
    plainCardAmountNoneToSpareDo: "Such a model passes near every point whatever the truth is. Do not predict with it until you have many more rows.", "Un modelo así pasa cerca de cada punto sea cual sea la verdad. No predigas con él hasta tener muchas más filas.";
    plainCardAmountEvents: "Events, or the rarer of the two outcomes: {events}, about {each} for each number the model has to work out.", "Eventos, o el menos frecuente de los dos resultados: {events}, cerca de {each} por cada número que el modelo tiene que calcular.";
    plainCardAmountEventsDo: "At least 10 for each, the usual rule of thumb.", "Por lo menos 10 para cada uno, la regla práctica usual.";
    plainCardAmountFewEvents: "Events, or the rarer of the two outcomes: {events}, only about {each} for each number the model has to work out.", "Eventos, o el menos frecuente de los dos resultados: {events}, solo cerca de {each} por cada número que el modelo tiene que calcular.";
    plainCardAmountFewEventsDo: "The rarer outcome carries the information, not the number of rows. Collect until you have 10 for each, or use fewer predictors.", "La información está en el resultado menos frecuente, no en el número de filas. Junta datos hasta tener 10 para cada uno, o usa menos predictores.";
    plainCardAmountHardlyAnyEvents: "Events, or the rarer of the two outcomes: {events}, about {each} for each number the model has to work out.", "Eventos, o el menos frecuente de los dos resultados: {events}, cerca de {each} por cada número que el modelo tiene que calcular.";
    plainCardAmountHardlyAnyEventsDo: "That is too few to believe any of them. Use one predictor at most, or collect many more events.", "Son muy pocos para creer en alguno. Usa un predictor cuando mucho, o junta muchos más eventos.";
    // For a designed experiment.
    plainCardAmountEffectPower: "Runs: {runs}. If a setting truly moved the result by {difference}, an experiment like this would notice it about {power} of the time.", "Corridas: {runs}. Si un ajuste de verdad moviera el resultado en {difference}, un experimento así lo notaría alrededor de {power} de las veces.";
    plainCardAmountEffectPowerDo: "That is enough for the effect you said matters: 80% is the usual aim.", "Alcanza para el efecto que dijiste que importa: lo usual es buscar 80 %.";
    plainCardAmountEffectWeak: "Runs: {runs}. If a setting truly moved the result by {difference}, an experiment like this would notice it only about {power} of the time.", "Corridas: {runs}. Si un ajuste de verdad moviera el resultado en {difference}, un experimento así lo notaría solo alrededor de {power} de las veces.";
    plainCardAmountEffectWeakDo: "A setting that shows nothing here may still matter. Run the whole design again as a second copy and analyze the two together.", "Un ajuste que aquí no muestra nada todavía podría importar. Corre todo el diseño otra vez como segunda copia y analiza las dos juntas.";
    plainCardAmountEffectBlind: "Runs: {runs}. If a setting truly moved the result by {difference}, an experiment like this would miss it more often than not: it notices it about {power} of the time.", "Corridas: {runs}. Si un ajuste de verdad moviera el resultado en {difference}, un experimento así lo pasaría por alto más veces de las que lo vería: lo nota alrededor de {power} de las veces.";
    plainCardAmountEffectBlindDo: "Do not drop a setting because it shows nothing here. Add copies of the design first; the sample size tools in the Stat menu say how many.", "No descartes un ajuste porque aquí no muestre nada. Primero agrega copias del diseño; las herramientas de tamaño de muestra del menú Estadísticas dicen cuántas.";
    plainCardAmountNoDifference: "You did not say how big an effect matters to you.", "No dijiste qué tan grande debe ser un efecto para que te importe.";
    plainCardAmountNoDifferenceDo: "With that number the card works out the chance that an experiment like this notices it.", "Con ese número la boleta calcula la probabilidad de que un experimento así lo note.";
    // For a graph.
    plainCardAmountEnoughToDraw: "Values in the smallest group drawn: {n}.", "Valores en el grupo más chico que se dibuja: {n}.";
    plainCardAmountEnoughToDrawDo: "Enough for this picture to show a pattern rather than luck.", "Alcanza para que esta gráfica muestre un patrón y no el azar.";
    plainCardAmountFewToDraw: "Values in the smallest group drawn: {n}. This picture settles at about {enough}.", "Valores en el grupo más chico que se dibuja: {n}. Esta gráfica se asienta con unos {enough}.";
    plainCardAmountFewToDrawDo: "Its shape could change with the next few values. An individual value plot shows every one of so few.", "Su forma podría cambiar con los siguientes valores. Una gráfica de valores individuales muestra cada uno cuando son tan pocos.";
    plainCardAmountTooFewToDraw: "Values in the smallest group drawn: {n}. This picture needs about {enough}.", "Valores en el grupo más chico que se dibuja: {n}. Esta gráfica necesita unos {enough}.";
    plainCardAmountTooFewToDrawDo: "Its shape is mostly luck. List the values, or draw them one by one in an individual value plot.", "Su forma es sobre todo azar. Haz una lista de los valores, o dibújalos uno por uno en una gráfica de valores individuales.";

    // Unusual values.
    plainCardUnusualNothingUnusual: "No value lies far enough from the others to stand out.", "Ningún valor queda lo bastante lejos de los demás como para resaltar.";
    plainCardUnusualNothingUnusualDo: "No single value is driving the result.", "Ningún valor por sí solo está moviendo el resultado.";
    plainCardUnusualUnusual: "In {sample}, {where} is {value}, much further from the others than luck usually puts one.", "En {sample}, {where} es {value}, mucho más lejos de los demás de lo que suele ponerlo el azar.";
    plainCardUnusualUnusualDo: "Find out what happened there. If it is a mistake, correct it and run again; if it is real, keep it, and see whether the answer changes without it.", "Averigua qué pasó ahí. Si es un error, corrígelo y vuelve a correr; si es real, déjalo, y mira si la respuesta cambia sin él.";
    plainCardUnusualNoFarRow: "No row lies far from what the model expects, and none pulls it on its own.", "Ninguna fila queda lejos de lo que espera el modelo, y ninguna lo jala por sí sola.";
    plainCardUnusualNoFarRowDo: "The model does not rest on one point.", "El modelo no descansa en un solo punto.";
    plainCardUnusualFarRow: "The data in {where} are much further from what the model expects than luck usually puts one.", "Los datos de {where} quedan mucho más lejos de lo que espera el modelo de lo que suele ponerlos el azar.";
    plainCardUnusualFarRowDo: "Check how it was recorded and what was different that time. Correct a mistake; do not delete a real value only because it does not fit.", "Revisa cómo se registró y qué fue diferente esa vez. Corrige un error; no borres un valor real solo porque no encaja.";
    plainCardUnusualPullingRow: "The model leans heavily on {where}: without it, the fit would change a lot.", "El modelo se apoya mucho en {where}: sin ella, el ajuste cambiaría bastante.";
    plainCardUnusualPullingRowDo: "Check that row, and run the model once without it. If the answer changes, collect more data near those settings before you trust it.", "Revisa esa fila y corre el modelo una vez sin ella. Si la respuesta cambia, junta más datos cerca de esos valores antes de confiar en él.";

    // The shape.
    plainCardShapeLarge: "Every sample has at least {n} values, so the shape of the data hardly matters to an average.", "Cada muestra tiene por lo menos {n} valores, así que la forma de los datos casi no le importa a un promedio.";
    plainCardShapeLargeDo: "Averages of 30 values or more behave well whatever shape the values have, unless a few are extreme.", "Los promedios de 30 valores o más se portan bien sea cual sea la forma de los valores, salvo que unos pocos sean extremos.";
    plainCardShapeOrdinary: "The values pile up near their average and thin out evenly on both sides, as this kind of test expects.", "Los valores se juntan cerca de su promedio y se van haciendo menos hacia los dos lados por igual, como espera este tipo de prueba.";
    plainCardShapeOrdinaryDo: "Nothing in the shape of the data makes the answer doubtful.", "Nada en la forma de los datos hace dudosa la respuesta.";
    plainCardShapeSkewed: "The values in {sample} lean to one side or have long tails, and a small sample cannot hide that.", "Los valores de {sample} se cargan a un lado o tienen colas largas, y una muestra chica no puede esconder eso.";
    plainCardShapeSkewedDo: "Draw a histogram, a chart of bars that count the values in each range. Then take 30 values or more a sample, or use a test that works on ranks and does not need this shape, such as Wilcoxon, Mann-Whitney or Kruskal-Wallis.", "Dibuja un histograma, una gráfica de barras que cuenta los valores en cada rango. Luego toma 30 valores o más por muestra, o usa una prueba que trabaje con rangos y no necesite esta forma, como Wilcoxon, Mann-Whitney o Kruskal-Wallis.";
    plainCardShapeNeedsNormal: "The values in {sample} lean to one side or have long tails, and the method chosen for spreads goes wrong with that, however many values there are.", "Los valores de {sample} se cargan a un lado o tienen colas largas, y el método elegido para dispersiones falla con eso, por muchos valores que haya.";
    plainCardShapeNeedsNormalDo: "Run it again without the choice that assumes normal data: the other methods hold for any shape.", "Vuelve a correrlo sin la opción que supone datos normales: los otros métodos sirven para cualquier forma.";
    plainCardShapeRobust: "The values in {sample} lean to one side or have long tails.", "Los valores de {sample} se cargan a un lado o tienen colas largas.";
    plainCardShapeRobustDo: "The method used holds for data like these, so the answer stands.", "El método usado sirve para datos así, de modo que la respuesta se sostiene.";
    plainCardShapeBell: "The values pile up near their average and thin out evenly on both sides, as this analysis expects.", "Los valores se juntan cerca de su promedio y se van haciendo menos hacia los dos lados por igual, como espera este análisis.";
    plainCardShapeBellDo: "How often parts fall far from the average can be worked out from that shape.", "Con esa forma se puede calcular qué tan seguido caen piezas lejos del promedio.";
    plainCardShapeNotBell: "The values lean to one side, have long tails or come in clumps, which this analysis does not expect.", "Los valores se cargan a un lado, tienen colas largas o vienen en montones, y este análisis no espera eso.";
    plainCardShapeNotBellDo: "The share said to fall outside, or the limits drawn, can be off. First ask whether two machines or two periods are mixed; if the process is simply like that, use the analysis for other shapes or work with averages of small sets.", "La parte que se dice que cae fuera, o los límites que se dibujan, pueden fallar. Primero pregunta si hay dos máquinas o dos periodos mezclados; si el proceso simplemente es así, usa el análisis para otras formas o trabaja con promedios de grupos chicos.";
    plainCardShapeFits: "The curve you chose follows the data.", "La curva que elegiste sigue a los datos.";
    plainCardShapeFitsDo: "The share of parts outside the limits can be read from it.", "De ella se puede leer la parte de piezas fuera de los límites.";
    plainCardShapeMisfits: "The curve you chose does not follow the data.", "La curva que elegiste no sigue a los datos.";
    plainCardShapeMisfitsDo: "Try another curve in Graph › Probability plot, or the capability analysis that counts the values themselves, where how well the process fits inside the spec needs no curve.", "Prueba otra curva en Gráfica › Gráfica de probabilidad, o el análisis de capacidad que cuenta los valores mismos, donde ver qué tan bien cabe el proceso no necesita curva.";

    // Equal spreads.
    plainCardSpreadAlike: "The samples vary by much the same amount: the widest spread is {ratio} times the narrowest.", "Las muestras varían más o menos lo mismo: la dispersión más ancha es {ratio} veces la más angosta.";
    plainCardSpreadAlikeDo: "And the test used does not need them to: it lets each sample have its own spread.", "Y la prueba usada no lo necesita: deja que cada muestra tenga su propia dispersión.";
    plainCardSpreadAlikePooled: "The samples vary by much the same amount: the widest spread is {ratio} times the narrowest.", "Las muestras varían más o menos lo mismo: la dispersión más ancha es {ratio} veces la más angosta.";
    plainCardSpreadAlikePooledDo: "The test used takes one spread for all of them, and that is fair here.", "La prueba usada toma una sola dispersión para todas, y aquí eso es justo.";
    plainCardSpreadUnequal: "The samples do not vary by the same amount: the widest spread is {ratio} times the narrowest.", "Las muestras no varían lo mismo: la dispersión más ancha es {ratio} veces la más angosta.";
    plainCardSpreadUnequalDo: "The test used allows for that, so the answer stands. The difference in spread may be worth a look of its own.", "La prueba usada lo permite, así que la respuesta se sostiene. La diferencia de dispersión quizá merezca su propia revisión.";
    plainCardSpreadUnequalPooled: "The samples do not vary by the same amount: the widest spread is {ratio} times the narrowest, and the test used assumes one spread for all.", "Las muestras no varían lo mismo: la dispersión más ancha es {ratio} veces la más angosta, y la prueba usada supone una sola para todas.";
    plainCardSpreadUnequalPooledDo: "Run it again without assuming equal spreads; that version is right either way.", "Vuelve a correrla sin suponer dispersiones iguales; esa versión sirve en los dos casos.";

    // Order.
    plainCardOrderNoOrder: "You did not say whether the rows are in the order they happened.", "No dijiste si las filas están en el orden en que ocurrieron.";
    plainCardOrderNoOrderDo: "If they are, say so, and the card looks for drifts and jumps that an average hides.", "Si lo están, dilo, y la boleta busca corrimientos y saltos que un promedio esconde.";
    plainCardOrderSteady: "In time order the values hold steady: no drift, and no more stray points than luck gives.", "En el orden del tiempo los valores se mantienen: sin corrimientos y sin más puntos sueltos que los del azar.";
    plainCardOrderSteadyDo: "One average can stand for all of them.", "Un solo promedio puede representarlos a todos.";
    plainCardOrderOutside: "In time order, points past the ordinary limits: {outside} of {points}, more than luck gives.", "En el orden del tiempo, puntos más allá de los límites ordinarios: {outside} de {points}, más de los que da el azar.";
    plainCardOrderOutsideDo: "Something came and went while you measured. Find those points and what changed; until then, the average mixes different conditions.", "Algo entró y salió mientras medías. Encuentra esos puntos y qué cambió; mientras tanto, el promedio mezcla condiciones distintas.";
    plainCardOrderDrift: "In time order the values stay on one side of their average for too long, or jump across it too often, to be luck.", "En el orden del tiempo los valores se quedan de un lado de su promedio demasiado rato, o lo cruzan demasiado seguido, para ser azar.";
    plainCardOrderDriftDo: "The process moved while you measured, so when a sample was taken may matter more than what it is of. Plot the values in time order and look for the change.", "El proceso se movió mientras medías, así que cuándo se tomó una muestra puede importar más que de qué es. Grafica los valores en orden y busca el cambio.";
    plainCardOrderNoLeftoverOrder: "In time order, what the model leaves unexplained shows no pattern from one row to the next.", "En el orden del tiempo, lo que el modelo deja sin explicar no muestra patrón de una fila a la siguiente.";
    plainCardOrderNoLeftoverOrderDo: "Each row brings its own information.", "Cada fila trae su propia información.";
    plainCardOrderLeftoverOrder: "In time order, what the model leaves unexplained carries over from one row to the next.", "En el orden del tiempo, lo que el modelo deja sin explicar pasa de una fila a la siguiente.";
    plainCardOrderLeftoverOrderDo: "Something that changes with time is missing from the model, and its likely ranges look narrower than they are. Look for tool wear, warm-up or a change of batch, and add it.", "Al modelo le falta algo que cambia con el tiempo, y sus rangos probables se ven más angostos de lo que son. Busca desgaste, calentamiento o un cambio de lote, y agrégalo.";

    // One side or both.
    plainCardDirectionBothWays: "The test looks for a gap either way.", "La prueba busca una diferencia hacia cualquier lado.";
    plainCardDirectionBothWaysDo: "That is the safe choice when you can't say beforehand which way it would go.", "Es la opción segura cuando no puedes decir de antemano hacia dónde iría.";
    plainCardDirectionOneWay: "The test looks for a gap on one side only, and the answer does not hang on that choice.", "La prueba busca una diferencia solo de un lado, y la respuesta no depende de esa elección.";
    plainCardDirectionOneWayDo: "Fair as long as you chose the side before you saw the data, because only that side would change what you do.", "Es justo mientras hayas elegido el lado antes de ver los datos, porque solo ese lado cambiaría lo que haces.";
    plainCardDirectionHangs: "The test looks at one side only, and it finds a difference that a test of both sides would not.", "La prueba mira solo un lado, y encuentra una diferencia que una prueba de los dos lados no encontraría.";
    plainCardDirectionHangsDo: "The answer hangs on that choice. If you picked the side after seeing the data, run it again for both sides.", "La respuesta depende de esa elección. Si elegiste el lado después de ver los datos, vuelve a correrla para los dos lados.";
    plainCardDirectionOtherWay: "The test looks at one side only, and the data lie on the other.", "La prueba mira solo un lado, y los datos quedan del otro.";
    plainCardDirectionOtherWayDo: "It cannot tell you that the gap goes the other way, however big it is. If that would matter, run it again for both sides.", "No puede decirte que la diferencia va para el otro lado, por grande que sea. Si eso importaría, vuelve a correrla para los dos lados.";

    // Counts.
    plainCardCountsExact: "The rarer outcome was seen {least} times, and the exact test used holds for any count.", "El resultado menos frecuente se vio {least} veces, y la prueba exacta usada sirve con cualquier conteo.";
    plainCardCountsExactDo: "Few of one outcome make the likely range wide, not the test wrong.", "Pocos de un resultado hacen ancho el rango probable, no equivocada la prueba.";
    plainCardCountsEnoughEvents: "Each sample has at least {least} of the rarer outcome.", "Cada muestra tiene por lo menos {least} del resultado menos frecuente.";
    plainCardCountsEnoughEventsDo: "Enough for the quick method the likely range uses.", "Alcanza para el método rápido que usa el rango probable.";
    plainCardCountsRareEvents: "One sample has only {least} of the rarer outcome; the quick method the likely range uses wants 5.", "Una muestra tiene solo {least} del resultado menos frecuente; el método rápido que usa el rango probable pide 5.";
    plainCardCountsRareEventsDo: "Go by the exact test (Fisher's) in the result, and read the range as rough. Check more items if you can.", "Guíate por la prueba exacta (la de Fisher) del resultado y toma el rango como aproximado. Revisa más artículos si puedes.";
    plainCardCountsCells: "Counts expected in each cell of the table, at least: {least}.", "Conteos esperados en cada celda de la tabla, por lo menos: {least}.";
    plainCardCountsCellsDo: "Enough for the test of the table.", "Alcanza para la prueba de la tabla.";
    plainCardCountsCellsFisher: "Some cells expect very small counts ({least} at the least), but a table of two by two has an exact test.", "Algunas celdas esperan conteos muy chicos (el menor, {least}), pero una tabla de dos por dos tiene una prueba exacta.";
    plainCardCountsCellsFisherDo: "Go by the exact test (Fisher's) in the result.", "Guíate por la prueba exacta (la de Fisher) del resultado.";
    plainCardCountsThinCells: "Cells of the table that expect fewer than 5: {small} of {cells}, the smallest {least}.", "Celdas de la tabla que esperan menos de 5: {small} de {cells}, la menor {least}.";
    plainCardCountsThinCellsDo: "The test of the table is unreliable with cells that thin. Join categories that belong together, or count more.", "La prueba de la tabla no es confiable con celdas tan vacías. Junta categorías que vayan juntas, o cuenta más.";
    plainCardCountsNoTable: "The table has only one row or one column, so there is nothing to compare.", "La tabla tiene una sola fila o una sola columna, así que no hay nada que comparar.";
    plainCardCountsNoTableDo: "Check that you chose two columns that each hold at least two categories.", "Revisa que hayas elegido dos columnas con por lo menos dos categorías cada una.";
    plainCardCountsCounts: "Events in a sample, on average: {average}.", "Eventos en una muestra, en promedio: {average}.";
    plainCardCountsCountsDo: "Enough for limits that work on both sides.", "Alcanza para límites que funcionan de los dos lados.";
    plainCardCountsSmallCounts: "Events in a sample, on average: {average}. Below 5, most samples show almost none.", "Eventos en una muestra, en promedio: {average}. Por debajo de 5, la mayoría de las muestras casi no muestra ninguno.";
    plainCardCountsSmallCountsDo: "The limits are lopsided, and an improvement can't show. Take bigger samples, or chart the number made between events.", "Los límites quedan disparejos y una mejora no se puede ver. Toma muestras más grandes, o grafica cuántas piezas hay entre eventos.";

    // Missing values.
    plainCardMissingNoGaps: "No values are missing.", "No falta ningún valor.";
    plainCardMissingNoGapsDo: "The result speaks for every row.", "El resultado habla por todas las filas.";
    plainCardMissingSomeGaps: "Rows left out for a missing value: {missing} of {rows}.", "Filas que se omiten por un valor faltante: {missing} de {rows}.";
    plainCardMissingSomeGapsDo: "Few enough not to change the picture, unless they are all of one kind.", "Son pocas como para no cambiar el panorama, salvo que todas sean de un mismo tipo.";
    plainCardMissingManyGaps: "Rows left out for a missing value: {missing} of {rows}, {share} of them.", "Filas que se omiten por un valor faltante: {missing} de {rows}, {share} de ellas.";
    plainCardMissingManyGapsDo: "Find out why they are missing. If the worst parts were the ones not measured, the result looks better than the truth.", "Averigua por qué faltan. Si las peores piezas fueron las que no se midieron, el resultado se ve mejor que la verdad.";

    // Stability, before capability.
    plainCardStabilityNoOrder: "You said the rows are not in the order they were made.", "Dijiste que las filas no están en el orden en que se hicieron.";
    plainCardStabilityNoOrderDo: "Then nobody can tell whether the process was stable, and a prediction of what it will make rests on that. Keep the order next time.", "Entonces nadie puede saber si el proceso estaba estable, y una predicción de lo que hará descansa en eso. Conserva el orden la próxima vez.";
    plainCardStabilitySteady: "In time order no point falls past the ordinary limits, out of {points}.", "En el orden del tiempo ningún punto pasa los límites ordinarios, de {points}.";
    plainCardStabilitySteadyDo: "The process held still while you measured, so these numbers can speak for what it makes next.", "El proceso se mantuvo mientras medías, así que estos números pueden hablar de lo que haga después.";
    plainCardStabilityFewOutside: "In time order, points past the ordinary limits: {outside} of {points}, no more than luck gives.", "En el orden del tiempo, puntos más allá de los límites ordinarios: {outside} de {points}, no más de los que da el azar.";
    plainCardStabilityFewOutsideDo: "The process looks stable. That point is still worth a glance.", "El proceso se ve estable. Aun así ese punto merece una mirada.";
    plainCardStabilityPointsOutside: "In time order, points past the ordinary limits: {outside} of {points}, more than luck gives.", "En el orden del tiempo, puntos más allá de los límites ordinarios: {outside} de {points}, más de los que da el azar.";
    plainCardStabilityPointsOutsideDo: "Find out what happened at those points. Until the cause is gone, these numbers describe the past, not what comes next.", "Averigua qué pasó en esos puntos. Mientras la causa siga ahí, estos números describen el pasado, no lo que viene.";
    plainCardStabilityUnstable: "In time order, points past the ordinary limits: {outside} of {points}. The process kept changing.", "En el orden del tiempo, puntos más allá de los límites ordinarios: {outside} de {points}. El proceso no dejó de cambiar.";
    plainCardStabilityUnstableDo: "There is no one process here to judge. Bring it under control with a control chart, which plots it over time, and measure again.", "Aquí no hay un solo proceso que juzgar. Ponlo bajo control con una gráfica de control, que lo dibuja a lo largo del tiempo, y vuelve a medir.";
    plainCardStabilityNoDrift: "In time order the values cross their average about as often as luck would have them.", "En el orden del tiempo los valores cruzan su promedio más o menos tan seguido como lo haría el azar.";
    plainCardStabilityNoDriftDo: "There is no sign that the process moved while you measured.", "No hay señal de que el proceso se haya movido mientras medías.";
    plainCardStabilityDrift: "In time order the values stay on one side of their average for too long, or jump across it too often, to be luck.", "En el orden del tiempo los valores se quedan de un lado de su promedio demasiado rato, o lo cruzan demasiado seguido, para ser azar.";
    plainCardStabilityDriftDo: "The process moved while you measured. Find out when and why; until then these numbers describe the past, not what comes next.", "El proceso se movió mientras medías. Averigua cuándo y por qué; mientras tanto estos números describen el pasado, no lo que viene.";

    // The same on a control chart itself.
    plainCardLimitsSteady: "None of the {points} points falls past the limits.", "Ninguno de los {points} puntos pasa los límites.";
    plainCardLimitsSteadyDo: "The limits come from a steady stretch, so you can carry them forward and watch new points against them.", "Los límites salen de un tramo estable, así que puedes usarlos de aquí en adelante para vigilar los puntos nuevos.";
    plainCardLimitsFewOutside: "Points past the limits: {outside} of {points}, no more than luck gives.", "Puntos fuera de los límites: {outside} de {points}, no más de los que da el azar.";
    plainCardLimitsFewOutsideDo: "Look into it all the same, as you would on the line. If you find its cause, leave that point out and work the limits out again.", "Investígalo de todos modos, como lo harías en la línea. Si encuentras la causa, deja fuera ese punto y vuelve a calcular los límites.";
    plainCardLimitsPointsOutside: "Points past the limits: {outside} of {points}, more than luck gives.", "Puntos fuera de los límites: {outside} de {points}, más de los que da el azar.";
    plainCardLimitsPointsOutsideDo: "Those points helped draw the limits and widen them. Find their causes, leave them out, and work the limits out again before you use them.", "Esos puntos ayudaron a trazar los límites y los ensanchan. Encuentra sus causas, déjalos fuera y vuelve a calcular los límites antes de usarlos.";
    plainCardLimitsUnstable: "Points past the limits: {outside} of {points}. The process kept changing.", "Puntos fuera de los límites: {outside} de {points}. El proceso no dejó de cambiar.";
    plainCardLimitsUnstableDo: "Do not carry these limits forward: no steady process drew them. Find what changes from point to point first.", "No uses estos límites de aquí en adelante: no los trazó un proceso estable. Primero encuentra qué cambia de punto a punto.";

    // Recorded finely enough.
    plainCardResolutionFine: "The values are written in steps of {increment}, fine enough to show how the process varies.", "Los valores están escritos en pasos de {increment}, lo bastante finos para mostrar cómo varía el proceso.";
    plainCardResolutionFineDo: "The gauge and the rounding are not hiding anything.", "El instrumento y el redondeo no esconden nada.";
    plainCardResolutionBorderline: "The values are written in steps of {increment}, barely fine enough to show how the process varies.", "Los valores están escritos en pasos de {increment}, apenas lo bastante finos para mostrar cómo varía el proceso.";
    plainCardResolutionBorderlineDo: "Record one more digit if the gauge shows it.", "Registra un dígito más si el instrumento lo muestra.";
    plainCardResolutionCoarse: "The values are written in steps of {increment}, too coarse to show how the process varies.", "Los valores están escritos en pasos de {increment}, demasiado gruesos para mostrar cómo varía el proceso.";
    plainCardResolutionCoarseDo: "Coarse steps can draw limits in the wrong place and raise false alarms. Record more digits, or use a finer gauge.", "Los pasos gruesos pueden poner los límites en el lugar equivocado y dar falsas alarmas. Registra más dígitos o usa un instrumento más fino.";
    plainCardResolutionTooCoarse: "The values are written in steps of {increment}, so coarse that most repeats read the same.", "Los valores están escritos en pasos de {increment}, tan gruesos que casi todas las repeticiones dan lo mismo.";
    plainCardResolutionTooCoarseDo: "The numbers show the rounding, not the process. Measure again with more digits before you judge anything.", "Los números muestran el redondeo, no el proceso. Vuelve a medir con más dígitos antes de juzgar cualquier cosa.";
    plainCardResolutionFineStep: "The gauge reads in steps of {increment}, {share} of what it must tell apart.", "El instrumento lee en pasos de {increment}, {share} de lo que debe distinguir.";
    plainCardResolutionFineStepDo: "Fine enough: the most this card accepts is {limit}.", "Bastante fino: lo más que acepta esta boleta es {limit}.";
    plainCardResolutionCoarseStep: "The gauge reads in steps of {increment}, {share} of what it must tell apart.", "El instrumento lee en pasos de {increment}, {share} de lo que debe distinguir.";
    plainCardResolutionCoarseStepDo: "More than the {limit} this card accepts: small differences between parts get rounded away. Record more digits if the gauge shows them.", "Más del {limit} que acepta esta boleta: las diferencias chicas entre piezas se pierden al redondear. Registra más dígitos si el instrumento los muestra.";
    plainCardResolutionTooCoarseStep: "The gauge reads in steps of {increment}, {share} of what it must tell apart.", "El instrumento lee en pasos de {increment}, {share} de lo que debe distinguir.";
    plainCardResolutionTooCoarseStepDo: "Far more than the {limit} this card accepts. Use a finer gauge; no study can make this one see what it rounds away.", "Mucho más del {limit} que acepta esta boleta. Usa un instrumento más fino; ningún estudio hará que este vea lo que redondea.";

    // Aim and limits.
    plainCardCenterCentered: "The average is {mean} and the aim is {middle}: off by {off} of the way to the nearer limit.", "El promedio es {mean} y la puntería es {middle}: se desvía {off} del camino al límite más cercano.";
    plainCardCenterCenteredDo: "Well aimed. To do better the process has to vary less.", "Bien apuntado. Para mejorar, el proceso tiene que variar menos.";
    plainCardCenterOffWithRoom: "The average is {mean} and the aim is {middle}: off by {off} of the way to the nearer limit, but with room to spare.", "El promedio es {mean} y la puntería es {middle}: se desvía {off} del camino al límite más cercano, pero con espacio de sobra.";
    plainCardCenterOffWithRoomDo: "No hurry. Moving the average back would add even more room.", "No hay prisa. Regresar el promedio daría todavía más espacio.";
    plainCardCenterOffCenter: "The average is {mean} and the aim is {middle}: off by {off} of the way to the nearer limit.", "El promedio es {mean} y la puntería es {middle}: se desvía {off} del camino al límite más cercano.";
    plainCardCenterOffCenterDo: "Moving the average is usually the cheapest fix. Do that before you try to make the process vary less.", "Mover el promedio suele ser el arreglo más barato. Haz eso antes de intentar que el proceso varíe menos.";
    plainCardCenterOneLimit: "Only one limit is given, so only that side is judged.", "Solo se dio un límite, así que solo se juzga ese lado.";
    plainCardCenterOneLimitDo: "Right for something like flatness or strength. If parts can also fail on the other side, add that limit.", "Está bien para algo como planitud o resistencia. Si las piezas también pueden fallar del otro lado, agrega ese límite.";
    plainCardCenterBothLimits: "Both limits are given, and each side is judged on its own.", "Se dieron los dos límites, y cada lado se juzga por su cuenta.";
    plainCardCenterBothLimitsDo: "Read the side that comes out worse.", "Lee el lado que sale peor.";

    // Each point on its own.
    plainCardMemoryForgets: "Each point says nothing about the next one, as the limits expect.", "Cada punto no dice nada del siguiente, como esperan los límites.";
    plainCardMemoryForgetsDo: "The spread between neighbours is a fair measure of the ordinary scatter.", "La dispersión entre vecinos es una medida justa de la dispersión ordinaria.";
    plainCardMemoryRemembers: "Each point tends to follow the one before: their link is {r} on a scale from 0 (none) to 1 (perfect).", "Cada punto tiende a seguir al anterior: su relación es {r} en una escala de 0 (ninguna) a 1 (perfecta).";
    plainCardMemoryRemembersDo: "Neighbours look too much alike, so the limits come out too tight and alarms go off for nothing. Sample further apart in time, or find what makes the process wander.", "Los vecinos se parecen demasiado, así que los límites salen muy apretados y las alarmas suenan por nada. Muestrea con más tiempo entre puntos, o encuentra qué hace vagar al proceso.";

    // How the groups were taken.
    plainCardSubgroupsRational: "The groups differ from each other about as much as the spread within them explains ({ratio} times).", "Los grupos difieren entre sí más o menos lo que explica la dispersión dentro de ellos ({ratio} veces).";
    plainCardSubgroupsRationalDo: "Good groups: parts made close together, so a change shows between groups. Keep taking them that way.", "Buenos grupos: piezas hechas muy seguidas, así que un cambio se ve entre grupos. Sigue tomándolos así.";
    plainCardSubgroupsBetween: "The groups differ from each other {ratio} times as much as the spread within them explains.", "Los grupos difieren entre sí {ratio} veces lo que explica la dispersión dentro de ellos.";
    plainCardSubgroupsBetweenDo: "Either the process moves between groups, which is worth fixing, or that movement is ordinary for it, and the I-MR-R/S chart draws limits that allow for it.", "O el proceso se mueve entre grupos, y vale la pena arreglarlo, o ese movimiento es normal en él, y la gráfica I-MR-R/S traza límites que lo permiten.";
    plainCardSubgroupsMixed: "The groups are more alike than the spread within them explains ({ratio} times).", "Los grupos se parecen más de lo que explica la dispersión dentro de ellos ({ratio} veces).";
    plainCardSubgroupsMixedDo: "Each group probably mixes different things, such as one part from each of several cavities or machines. Chart each source on its own.", "Probablemente cada grupo mezcla cosas distintas, como una pieza de cada una de varias cavidades o máquinas. Grafica cada fuente por separado.";

    // Scatter beyond chance.
    plainCardScatterChanceScatter: "The samples differ about as much as chance alone makes them ({ratio} times).", "Las muestras difieren más o menos lo que las hace diferir el puro azar ({ratio} veces).";
    plainCardScatterChanceScatterDo: "The limits, which allow for chance only, are the right ones.", "Los límites, que solo permiten el azar, son los correctos.";
    plainCardScatterExtraScatter: "The samples differ {ratio} times as much as chance alone makes them.", "Las muestras difieren {ratio} veces lo que las hace diferir el puro azar.";
    plainCardScatterExtraScatterDo: "The limits come out too tight for this process. Use the Laney version of the chart, which widens them to fit.", "Los límites salen demasiado apretados para este proceso. Usa la versión Laney de la gráfica, que los ensancha a su medida.";

    // Measurement studies.
    plainCardPartsParts: "Parts measured: {parts}.", "Piezas medidas: {parts}.";
    plainCardPartsPartsDo: "Enough to compare the gauge with the differences between parts.", "Alcanza para comparar el instrumento con las diferencias entre piezas.";
    plainCardPartsFewParts: "Parts measured: {parts}. The usual study has 10.", "Piezas medidas: {parts}. El estudio usual lleva 10.";
    plainCardPartsFewPartsDo: "How much parts differ is known only roughly from so few, and the verdict on the gauge is measured against it. Trust the comparison with the tolerance more.", "Cuánto difieren las piezas solo se conoce de forma aproximada con tan pocas, y el veredicto del instrumento se mide contra eso. Confía más en la comparación con la tolerancia.";
    plainCardPartsHardlyAnyParts: "Parts measured: {parts}. That is too few to know how much parts differ.", "Piezas medidas: {parts}. Son muy pocas para saber cuánto difieren las piezas.";
    plainCardPartsHardlyAnyPartsDo: "Repeat the study with 10 parts picked across the range you make.", "Repite el estudio con 10 piezas elegidas a lo largo del rango que haces.";
    plainCardPartsMasters: "Reference parts: {parts}.", "Piezas de referencia: {parts}.";
    plainCardPartsMastersDo: "Enough to see whether the gauge's error changes along its range.", "Alcanza para ver si el error del instrumento cambia a lo largo de su rango.";
    plainCardPartsFewMasters: "Reference parts: {parts}. The usual study has 5.", "Piezas de referencia: {parts}. El estudio usual lleva 5.";
    plainCardPartsFewMastersDo: "A change in the gauge's error between them could go unseen. Add one near each end and one in the middle.", "Un cambio en el error del instrumento entre ellas podría no verse. Agrega una cerca de cada extremo y una en medio.";
    plainCardPartsTwoMasters: "Reference parts: {parts}. A straight line through so few always looks perfect.", "Piezas de referencia: {parts}. Una recta por tan pocas siempre se ve perfecta.";
    plainCardPartsTwoMastersDo: "Use 5 reference parts spread over the range where you use the gauge.", "Usa 5 piezas de referencia repartidas en el rango donde usas el instrumento.";
    plainCardPartsItems: "Items judged: {parts}.", "Artículos juzgados: {parts}.";
    plainCardPartsItemsDo: "Enough for a fair idea of how often people agree.", "Alcanza para tener una idea justa de qué tan seguido coinciden las personas.";
    plainCardPartsFewItems: "Items judged: {parts}. Even full agreement on so few leaves room for 1 disagreement in 5.", "Artículos juzgados: {parts}. Incluso coincidir en todos, siendo tan pocos, deja lugar a 1 desacuerdo de cada 5.";
    plainCardPartsFewItemsDo: "Judge 20 items or more, better 50, before you call the inspection good.", "Juzga 20 artículos o más, mejor 50, antes de decir que la inspección es buena.";
    plainCardPartsHardlyAnyItems: "Items judged: {parts}. Agreement on so few can be luck.", "Artículos juzgados: {parts}. Coincidir en tan pocos puede ser azar.";
    plainCardPartsHardlyAnyItemsDo: "Judge at least 20 items, better 50, with good, bad and borderline ones among them.", "Juzga por lo menos 20 artículos, mejor 50, con buenos, malos y dudosos entre ellos.";
    plainCardOperatorsOperators: "People who measured: {operators}.", "Personas que midieron: {operators}.";
    plainCardOperatorsOperatorsDo: "Enough to see whether who measures matters.", "Alcanza para ver si importa quién mide.";
    plainCardOperatorsFewOperators: "People who measured: {operators}. The usual study has 3.", "Personas que midieron: {operators}. El estudio usual lleva 3.";
    plainCardOperatorsFewOperatorsDo: "How much people differ is little more than a guess from so few. Fine if they are the only ones who use the gauge; otherwise add people.", "Cuánto difieren las personas es poco más que una adivinanza con tan pocas. Está bien si son las únicas que usan el instrumento; si no, agrega personas.";
    plainCardOperatorsAppraisers: "People who judged: {operators}.", "Personas que juzgaron: {operators}.";
    plainCardOperatorsAppraisersDo: "Their answers can be compared with each other.", "Sus respuestas se pueden comparar entre sí.";
    plainCardOperatorsOneAppraiser: "Only one person judged the items.", "Solo una persona juzgó los artículos.";
    plainCardOperatorsOneAppraiserDo: "The study shows whether that person is consistent, not whether another would say the same. Add everyone who does this inspection.", "El estudio muestra si esa persona es constante, no si otra diría lo mismo. Agrega a todos los que hacen esta inspección.";
    plainCardBalanceBalanced: "Everyone measured every part the same number of times: {most}.", "Todos midieron cada pieza el mismo número de veces: {most}.";
    plainCardBalanceBalancedDo: "The study's sums weigh every part and person alike.", "Las cuentas del estudio pesan igual a cada pieza y a cada persona.";
    plainCardBalanceUnbalanced: "Readings of a part by one person range from {fewest} to {most}: some are missing.", "Las lecturas de una pieza por una persona van de {fewest} a {most}: faltan algunas.";
    plainCardBalanceUnbalancedDo: "The study needs the same number for everyone. Take the missing readings, or leave out that part altogether.", "El estudio necesita el mismo número para todos. Toma las lecturas que faltan, o deja fuera esa pieza por completo.";
    plainCardBalanceUnrepeated: "Nobody measured a part twice.", "Nadie midió una pieza dos veces.";
    plainCardBalanceUnrepeatedDo: "Without repeats the gauge's own scatter can't be seen at all. Have each person measure each part 2 or 3 times, in mixed order.", "Sin repeticiones no se puede ver la dispersión propia del instrumento. Pide que cada persona mida cada pieza 2 o 3 veces, en orden mezclado.";
    plainCardBalanceRepeated: "Each person judged each item {fewest} times.", "Cada persona juzgó cada artículo {fewest} veces.";
    plainCardBalanceRepeatedDo: "So the study shows whether people agree with themselves, not only with each other.", "Así el estudio muestra si las personas coinciden consigo mismas, no solo entre sí.";
    plainCardBalanceOnce: "Each person judged each item once.", "Cada persona juzgó cada artículo una vez.";
    plainCardBalanceOnceDo: "The study can't show whether people agree with themselves. Have them judge the items again on another day, in another order.", "El estudio no puede mostrar si las personas coinciden consigo mismas. Pídeles juzgar los artículos otra vez otro día, en otro orden.";
    plainCardCoverCovers: "The parts' averages spread over {spread}, {share} of the tolerance.", "Los promedios de las piezas abarcan {spread}, {share} de la tolerancia.";
    plainCardCoverCoversDo: "A fair range of parts to try the gauge on.", "Un rango razonable de piezas para probar el instrumento.";
    plainCardCoverNarrow: "The parts' averages spread over only {spread}, {share} of the tolerance. A process that makes parts very alike gives that, and so do parts picked too much alike.", "Los promedios de las piezas abarcan solo {spread}, {share} de la tolerancia. Eso da un proceso que hace piezas muy parecidas, y también piezas elegidas demasiado parecidas.";
    plainCardCoverNarrowDo: "If you took them as the process makes them, all is well. If you picked them, a good gauge can look poor: take parts from different days, or give the process's known spread. Either way, the gauge's share of the tolerance holds.", "Si las tomaste como salen del proceso, todo está bien. Si las elegiste, un buen instrumento puede verse mal: toma piezas de distintos días, o da la dispersión conocida del proceso. En ambos casos, la parte de la tolerancia que ocupa el instrumento es válida.";
    plainCardCoverKnownSpread: "The gauge is weighed against the process's known spread, not against how much these parts differ.", "El instrumento se compara con la dispersión conocida del proceso, no con cuánto difieren estas piezas.";
    plainCardCoverKnownSpreadDo: "So it does not matter whether these parts cover the whole range.", "Así que no importa si estas piezas cubren todo el rango.";
    plainCardCoverNoTolerance: "No tolerance was given to compare the parts with.", "No se dio una tolerancia con la cual comparar las piezas.";
    plainCardCoverNoToleranceDo: "Give both limits or the tolerance, and the card says whether the parts cover enough of it.", "Da los dos límites o la tolerancia, y la boleta dice si las piezas la cubren lo suficiente.";
    plainCardCoverMixedItems: "The answer given least often makes up {share} of the ratings.", "La respuesta menos dada es {share} de los juicios.";
    plainCardCoverMixedItemsDo: "Enough of each kind to see whether people can tell them apart.", "Hay suficientes de cada tipo para ver si las personas los distinguen.";
    plainCardCoverOneSidedItems: "The answer given least often makes up only {share} of the ratings.", "La respuesta menos dada es solo {share} de los juicios.";
    plainCardCoverOneSidedItemsDo: "Someone who always gives the common answer would score well. Pick about half good and half bad items, with some borderline ones.", "Alguien que siempre diera la respuesta común saldría bien. Elige más o menos mitad buenos y mitad malos, con algunos dudosos.";
    plainCardRangesEvenRanges: "Repeats that differ more than usual: {outside} of {cells} sets, no more than luck gives.", "Repeticiones que difieren más de lo usual: {outside} de {cells} juegos, no más de los que da el azar.";
    plainCardRangesEvenRangesDo: "People repeat their readings about equally well on every part.", "Las personas repiten sus lecturas más o menos igual de bien en todas las piezas.";
    plainCardRangesUnevenRanges: "Repeats that differ more than usual: {outside} of {cells} sets, more than luck gives.", "Repeticiones que difieren más de lo usual: {outside} de {cells} juegos, más de los que da el azar.";
    plainCardRangesUnevenRangesDo: "Look at which person or part they belong to: a misread value, a part that is hard to hold, or someone who needs training. Measure those again.", "Mira de qué persona o pieza son: un valor mal leído, una pieza difícil de sujetar o alguien que necesita capacitación. Vuelve a medirlos.";
    plainCardStandardStandard: "The right answer for each item is known.", "Se conoce la respuesta correcta de cada artículo.";
    plainCardStandardStandardDo: "So the study shows who is right, not only who agrees.", "Así el estudio muestra quién acierta, no solo quién coincide.";
    plainCardStandardNoStandard: "The right answer for each item was not given.", "No se dio la respuesta correcta de cada artículo.";
    plainCardStandardNoStandardDo: "People can agree and all be wrong. Have an expert or a lab settle each item, and add that column.", "Las personas pueden coincidir y estar todas mal. Pide que un experto o un laboratorio decida cada artículo, y agrega esa columna.";

    // Regression.
    plainCardCurvatureCurved: "The model already lets the relationship bend.", "El modelo ya permite que la relación se curve.";
    plainCardCurvatureCurvedDo: "Nothing more to check here.", "Aquí no hay más que revisar.";
    plainCardCurvatureStraight: "Letting the line bend would not explain the data clearly better.", "Dejar que la recta se curve no explicaría claramente mejor los datos.";
    plainCardCurvatureStraightDo: "A straight line is enough over the range you measured.", "Una recta basta en el rango que mediste.";
    plainCardCurvatureBend: "The result bends with {predictor}, and the model draws a straight line.", "El resultado se curva con {predictor}, y el modelo traza una recta.";
    plainCardCurvatureBendDo: "Its predictions are off in the middle and at the ends. Choose the quadratic model and run it again.", "Sus predicciones fallan en medio y en los extremos. Elige el modelo cuadrático y vuelve a correrlo.";
    plainCardFanLevel: "The points scatter about the model equally all along it.", "Los puntos se dispersan alrededor del modelo por igual en todo su largo.";
    plainCardFanLevelDo: "One range of error is fair for every prediction.", "Un solo margen es justo para todas las predicciones.";
    plainCardFanWidens: "The points scatter more where the model expects bigger values.", "Los puntos se dispersan más donde el modelo espera valores más grandes.";
    plainCardFanWidensDo: "Its ranges are too narrow for big values and too wide for small ones. Try the logarithm of the result (Calc › Calculator), or weights.", "Sus rangos salen muy angostos para valores grandes y muy anchos para chicos. Prueba el logaritmo del resultado (Calc › Calculadora), o pesos.";
    plainCardFanNarrows: "The points scatter less where the model expects bigger values.", "Los puntos se dispersan menos donde el modelo espera valores más grandes.";
    plainCardFanNarrowsDo: "Its ranges are too wide for big values and too narrow for small ones. Look for what makes small values harder to hold, or use weights.", "Sus rangos salen muy anchos para valores grandes y muy angostos para chicos. Busca qué hace más difíciles los valores chicos, o usa pesos.";
    plainCardTogetherSingle: "The model has a single predictor.", "El modelo tiene un solo predictor.";
    plainCardTogetherSingleDo: "There is no other one for it to be confused with. Something you did not measure could still be behind both.", "No hay otro con el que se confunda. Algo que no mediste todavía podría estar detrás de los dos.";
    plainCardTogetherSeparate: "The predictors move separately enough to tell their effects apart.", "Los predictores se mueven lo bastante por separado para distinguir sus efectos.";
    plainCardTogetherSeparateDo: "Each one's effect can be read on its own.", "El efecto de cada uno se puede leer por su cuenta.";
    plainCardTogetherOverlap: "{predictor} moves largely along with the other predictors.", "{predictor} se mueve en buena parte junto con los otros predictores.";
    plainCardTogetherOverlapDo: "The model can still predict, but it shares the credit between them loosely. Do not read one's effect on its own.", "El modelo todavía puede predecir, pero reparte el crédito entre ellos de forma vaga. No leas el efecto de uno por su cuenta.";
    plainCardTogetherInseparable: "{predictor} moves almost exactly along with the other predictors.", "{predictor} se mueve casi exactamente junto con los otros predictores.";
    plainCardTogetherInseparableDo: "These data cannot say which of them matters. Leave one out, or run an experiment that sets them separately.", "Estos datos no pueden decir cuál de ellos importa. Deja uno fuera, o haz un experimento que los ajuste por separado.";
    plainCardTogetherCopies: "{predictor} can be worked out exactly from the other predictors.", "{predictor} se puede calcular exactamente a partir de los otros predictores.";
    plainCardTogetherCopiesDo: "The model left it out, since it adds nothing of its own. Take out one of the columns that say the same thing.", "El modelo lo dejó fuera, porque no agrega nada propio. Quita una de las columnas que dicen lo mismo.";
    plainCardBeyondWithin: "Every setting you asked to predict lies inside the data.", "Cada ajuste que pediste predecir queda dentro de los datos.";
    plainCardBeyondWithinDo: "The predictions rest on parts like those you measured.", "Las predicciones descansan en piezas como las que mediste.";
    plainCardBeyondBeyond: "Settings you asked to predict that lie outside the data: {outside} of {points}.", "Ajustes que pediste predecir y quedan fuera de los datos: {outside} de {points}.";
    plainCardBeyondBeyondDo: "Out there nothing was measured, and the pattern may change. Make a few parts at those settings before you rely on them.", "Ahí no se midió nada, y el patrón puede cambiar. Haz unas piezas con esos ajustes antes de confiar en ellas.";
    plainCardFitGoodFit: "The counts scatter about the model no more than chance allows.", "Los conteos se dispersan alrededor del modelo no más de lo que permite el azar.";
    plainCardFitGoodFitDo: "Its likely ranges are fair.", "Sus rangos probables son justos.";
    plainCardFitExtraScatter: "The counts scatter about the model more than chance allows.", "Los conteos se dispersan alrededor del modelo más de lo que permite el azar.";
    plainCardFitExtraScatterDo: "Something else moves them, so the answers look surer than they are. Look for a missing predictor, such as the shift, the batch or the machine.", "Algo más los mueve, así que las respuestas se ven más seguras de lo que son. Busca un predictor que falte, como el turno, el lote o la máquina.";
    plainCardFitBadFit: "The chances the model gives do not match how often the event happened.", "Las probabilidades que da el modelo no coinciden con qué tan seguido ocurrió el evento.";
    plainCardFitBadFitDo: "Try letting the predictors bend or work together, or look for one that is missing.", "Prueba dejar que los predictores se curven o actúen juntos, o busca uno que falte.";

    // Designed experiments.
    plainCardRepeatsRepeats: "Runs repeated at the same settings give {repeats} ways to see plain luck.", "Las corridas repetidas con los mismos ajustes dan {repeats} formas de ver el puro azar.";
    plainCardRepeatsRepeatsDo: "So an effect is compared with how much identical runs differ.", "Así un efecto se compara con cuánto difieren corridas idénticas.";
    plainCardRepeatsThinError: "Only {spare} runs are left over to judge luck by.", "Solo quedan {spare} corridas de sobra para juzgar el azar.";
    plainCardRepeatsThinErrorDo: "Only very large effects can show. Repeat the design, or drop the terms that clearly do nothing and run it again.", "Solo se pueden ver efectos muy grandes. Repite el diseño, o quita los términos que claramente no hacen nada y vuelve a correrlo.";
    plainCardRepeatsNoRepeats: "No settings were run twice, so luck is guessed from the terms left out of the model.", "Ningún ajuste se corrió dos veces, así que el azar se estima con los términos que quedan fuera del modelo.";
    plainCardRepeatsNoRepeatsDo: "If one of those terms matters after all, the guess is too big and real effects hide. Add a few runs in the middle of the settings, or repeat some.", "Si alguno de esos términos sí importa, la estimación sale muy grande y esconde efectos reales. Agrega unas corridas en medio de los ajustes, o repite algunas.";
    plainCardRepeatsNoError: "The model uses up every run, so nothing is left to judge luck by.", "El modelo usa todas las corridas, así que no queda nada para juzgar el azar.";
    plainCardRepeatsNoErrorDo: "The effects are ranked only against each other. Confirm the biggest ones with a few new runs before you change the process.", "Los efectos solo se ordenan entre sí. Confirma los más grandes con unas corridas nuevas antes de cambiar el proceso.";
    plainCardBalanceBalancedRuns: "Every factor has as many runs at its low level as at its high one.", "Cada factor tiene tantas corridas en su nivel bajo como en el alto.";
    plainCardBalanceBalancedRunsDo: "Each effect is measured as well as the others.", "Cada efecto se mide tan bien como los demás.";
    plainCardBalanceUnbalancedRuns: "{predictor} has {low} runs at its low level and {high} at its high one.", "{predictor} tiene {low} corridas en su nivel bajo y {high} en el alto.";
    plainCardBalanceUnbalancedRunsDo: "A run is missing or was set wrong, and the effects lean on each other a little. Run what is missing if you can.", "Falta una corrida o se ajustó mal, y los efectos se apoyan un poco unos en otros. Corre lo que falta si puedes.";
    plainCardSettingsAsPlanned: "Every run was made at its planned settings.", "Todas las corridas se hicieron con sus ajustes planeados.";
    plainCardSettingsAsPlannedDo: "The effects mean what the plan says they mean.", "Los efectos significan lo que dice el plan.";
    plainCardSettingsMissed: "Runs that missed their planned settings: {outside} of {points}.", "Corridas que no quedaron en sus ajustes planeados: {outside} de {points}.";
    plainCardSettingsMissedDo: "The analysis uses the settings as they were run, which is right. Find out why they missed: a setting that is hard to hold will be hard to hold in production too.", "El análisis usa los ajustes como se corrieron, y eso es correcto. Averigua por qué fallaron: un ajuste difícil de mantener también lo será en producción.";
    plainCardAliasingApart: "Every effect in the model can be told from the others.", "Cada efecto del modelo se puede distinguir de los demás.";
    plainCardAliasingApartDo: "What a setting does is its own.", "Lo que hace un ajuste es suyo.";
    plainCardAliasingSharedMain: "Settings whose effect cannot be told from two others working together: {shared}.", "Ajustes cuyo efecto no se puede distinguir de otros dos actuando juntos: {shared}.";
    plainCardAliasingSharedMainDo: "The design saves runs at that price. Before you act on a big effect, confirm it with a few runs that change that setting alone.", "El diseño ahorra corridas a ese precio. Antes de actuar por un efecto grande, confírmalo con unas corridas que cambien solo ese ajuste.";
    plainCardAliasingLeftOut: "Terms left out because this design cannot tell them from others: {leftOut}.", "Términos que se dejan fuera porque este diseño no los distingue de otros: {leftOut}.";
    plainCardAliasingLeftOutDo: "An effect named in the result may belong to one of them. The result lists which goes with which.", "Un efecto que nombra el resultado puede ser de alguno de ellos. El resultado lista cuál va con cuál.";
    plainCardCurvatureMiddleStraight: "The runs in the middle fall where a straight line from low to high puts them.", "Las corridas de en medio caen donde las pone una recta de bajo a alto.";
    plainCardCurvatureMiddleStraightDo: "The model holds between the levels too.", "El modelo también vale entre los niveles.";
    plainCardCurvatureMiddleBend: "The runs in the middle do not fall where a straight line from low to high puts them.", "Las corridas de en medio no caen donde las pone una recta de bajo a alto.";
    plainCardCurvatureMiddleBendDo: "The best settings may lie between the levels. Go on with a response surface design (Stat › DOE), which can draw the bend.", "Los mejores ajustes pueden estar entre los niveles. Sigue con un diseño de superficie de respuesta (Estadísticas › DOE), que puede dibujar la curva.";
    plainCardCurvatureModelFits: "The model misses the repeated runs by no more than luck.", "El modelo se aparta de las corridas repetidas no más que el azar.";
    plainCardCurvatureModelFitsDo: "Its shape follows the process over the region you ran.", "Su forma sigue al proceso en la región que corriste.";
    plainCardCurvatureLackOfFit: "The model misses the runs by more than luck explains.", "El modelo se aparta de las corridas más de lo que explica el azar.";
    plainCardCurvatureLackOfFitDo: "The process bends in a way the model cannot draw. Run a smaller region around the best settings, or look for a setting that is missing.", "El proceso se curva de una manera que el modelo no puede dibujar. Corre una región más chica alrededor de los mejores ajustes, o busca un ajuste que falte.";
    plainCardCurvatureNoMiddle: "There are no repeated runs, or none in the middle of the settings, to check this with.", "No hay corridas repetidas, o ninguna en medio de los ajustes, para revisar esto.";
    plainCardCurvatureNoMiddleDo: "Three or four runs with every setting at its middle would show whether the process bends.", "Tres o cuatro corridas con todos los ajustes en medio mostrarían si el proceso se curva.";

    // Graphs.
    plainCardCrowdingClear: "The points can be seen one by one.", "Los puntos se pueden ver uno por uno.";
    plainCardCrowdingClearDo: "What you see is what there is.", "Lo que ves es lo que hay.";
    plainCardCrowdingStacked: "Points drawn exactly on top of another: {repeated} of {n}.", "Puntos dibujados exactamente encima de otro: {repeated} de {n}.";
    plainCardCrowdingStackedDo: "The picture shows fewer points than there are. Record more digits, or use a histogram, whose bars count the values in each range.", "La gráfica muestra menos puntos de los que hay. Registra más dígitos, o usa un histograma, cuyas barras cuentan los valores en cada rango.";
    plainCardCrowdingCrowded: "Points on one picture: {n}. With so many they blot each other out.", "Puntos en una sola gráfica: {n}. Con tantos se tapan unos a otros.";
    plainCardCrowdingCrowdedDo: "Draw a random sample of the rows, or a histogram, whose bars count the values in each range.", "Dibuja una muestra al azar de las filas, o un histograma, cuyas barras cuentan los valores en cada rango.";

    // The details.
    detailsCardWhat: "The report card runs StatLab's own commands on the data of {command} and weighs their answers against fixed thresholds; it does not change the analysis. A check that is a hypothesis test cautions at p < 0.01, shared by Bonferroni among the tests that check makes, rather than at the analysis's own α, since a card makes several checks at once.", "La boleta corre los propios comandos de StatLab con los datos de {command} y compara sus respuestas con umbrales fijos; no cambia el análisis. Una revisión que es una prueba de hipótesis pide cuidado con p < 0.01, repartido por Bonferroni entre las pruebas de esa revisión, y no con la α del análisis, porque una boleta hace varias revisiones a la vez.";
    detailsCardTests: "Thresholds: power 0.80 for the difference that matters (below 0.50 without a finding, Stop), at the standard deviation these data show, by the noncentral t of the test's own power command; the power after a study is only a statement about a study of this size, not evidence for or against the null hypothesis. Without a difference, at least 10 values a sample (3 at the least). Grubbs' test for the value furthest out. The Anderson-Darling test for samples of 8 to 29 values; from 30 on the central limit theorem is trusted. Levene's (Brown-Forsythe) test of equal variances, a caution only when the variances are pooled. In time order, an individuals chart, with 1 point in 50 beyond 3σ allowed (and one more), and the runs test. A one-sided test is flagged when α/2 ≤ p < α or the estimate lies on the other side.", "Umbrales: potencia 0.80 para la diferencia que importa (por debajo de 0.50 sin hallazgo, Alto), con la desviación estándar que muestran estos datos, por la t no central del comando de potencia de la propia prueba; la potencia después de un estudio solo dice algo de un estudio de este tamaño, no es evidencia a favor ni en contra de la hipótesis nula. Sin una diferencia, por lo menos 10 valores por muestra (3 como mínimo). La prueba de Grubbs para el valor más alejado. La prueba de Anderson-Darling para muestras de 8 a 29 valores; de 30 en adelante se confía en el teorema del límite central. La prueba de Levene (Brown-Forsythe) de varianzas iguales, un cuidado solo cuando las varianzas se agrupan. En orden de tiempo, una gráfica de individuales, con 1 punto de cada 50 más allá de 3σ permitido (y uno más), y la prueba de rachas. Una prueba unilateral se señala cuando α/2 ≤ p < α o la estimación queda del otro lado.";
    detailsCardSpreads: "Thresholds: 30 values a sample (10 at the least), since the large-sample 95% margin of a standard deviation is 1.96/√(2(n − 1)) of itself. The Anderson-Darling test from 8 values on, a caution only with the methods that assume normal data (χ², F and Bartlett's), which no sample size protects. Grubbs' test, the individuals chart (1 point in 50 beyond 3σ allowed, and one more) and the runs test as for means. A one-sided test is flagged when α/2 ≤ p < α or the estimate lies on the other side.", "Umbrales: 30 valores por muestra (10 como mínimo), ya que el margen de 95 % de una desviación estándar en muestras grandes es 1.96/√(2(n − 1)) de ella misma. La prueba de Anderson-Darling desde 8 valores, un cuidado solo con los métodos que suponen datos normales (χ², F y Bartlett), a los que ningún tamaño de muestra protege. La prueba de Grubbs, la gráfica de individuales (1 punto de cada 50 más allá de 3σ permitido, y uno más) y la prueba de rachas como con las medias. Una prueba unilateral se señala cuando α/2 ≤ p < α o la estimación queda del otro lado.";
    detailsCardShares: "Thresholds: power 0.80 for the difference that matters (below 0.50 without a finding, Stop), by the normal approximation of the power command, from the target or the samples' common proportion; without a difference, 30 items a sample. At least 5 events and 5 non-events a sample for the normal approximation of two proportions; an exact test needs none.", "Umbrales: potencia 0.80 para la diferencia que importa (por debajo de 0.50 sin hallazgo, Alto), por la aproximación normal del comando de potencia, desde el objetivo o la proporción común de las muestras; sin una diferencia, 30 artículos por muestra. Por lo menos 5 eventos y 5 no eventos por muestra para la aproximación normal de dos proporciones; una prueba exacta no pide ninguno.";
    detailsCardRates: "Thresholds: 10 events in the smallest sample (3 at the least): the exact 95% interval of a Poisson count of 10 runs from 4.8 to 18.4.", "Umbrales: 10 eventos en la muestra más chica (3 como mínimo): el intervalo exacto de 95 % de un conteo de Poisson de 10 va de 4.8 a 18.4.";
    detailsCardTable: "Thresholds: Cochran's rule (1954), at most a fifth of the expected counts below 5 and none below 1; a 2 × 2 table has Fisher's exact test besides. A caution when 10% of the rows or more have a missing value.", "Umbrales: la regla de Cochran (1954), a lo más la quinta parte de los conteos esperados por debajo de 5 y ninguno por debajo de 1; una tabla de 2 × 2 tiene además la prueba exacta de Fisher. Un cuidado cuando el 10 % de las filas o más tiene un valor faltante.";
    detailsCardCapability: "Thresholds: 100 values (25 at the least), which put the 95% interval of Ppk within about 15% (30%) of it; 20 subgroups. Test 1 of the control chart of the same data, with 1 point in 50 allowed (and one more), and Stop above a tenth of the points; for other distributions the runs test instead. The Anderson-Darling test of normality, or of the fitted distribution. The chunky-data check's own verdict on the measurement increment. The mean within a quarter of the way from the target to the nearer limit, unless Ppk is 1.33 or more. For defectives and defects: 20 samples (10 at the least), an average count of 5, and the P or U chart's points outside.", "Umbrales: 100 valores (25 como mínimo), que ponen el intervalo de 95 % de Ppk a cerca de 15 % (30 %) de él; 20 subgrupos. La prueba 1 de la gráfica de control de los mismos datos, con 1 punto de cada 50 permitido (y uno más), y Alto por encima de la décima parte de los puntos; para otras distribuciones, la prueba de rachas en su lugar. La prueba de Anderson-Darling de normalidad, o de la distribución ajustada. El veredicto de la revisión de datos gruesos sobre el incremento de medición. La media a menos de un cuarto del camino del objetivo al límite más cercano, salvo que Ppk sea 1.33 o más. Para defectuosos y defectos: 20 muestras (10 como mínimo), un conteo promedio de 5 y los puntos fuera de la gráfica P o U.";
    detailsCardCharts: "Thresholds: 20 points (10 at the least). Test 1, with 1 point in 50 allowed (and one more), and Stop above a tenth of the points. For single values, the Anderson-Darling test. The chunky-data check's own verdict. The first autocorrelation above 2.576/√n. For subgroups, σ of the means over σ within/√n, a caution above max(1.5, 1 + 2.6·0.91/√k) or below min(0.6, 1 − 2.6·0.91/√k), since the average moving range of k means varies by about 0.91/√k. For counts, an average of 5 a sample, and Laney's σ_z by the same upper bound.", "Umbrales: 20 puntos (10 como mínimo). La prueba 1, con 1 punto de cada 50 permitido (y uno más), y Alto por encima de la décima parte de los puntos. Para valores individuales, la prueba de Anderson-Darling. El veredicto de la revisión de datos gruesos. La primera autocorrelación por encima de 2.576/√n. Para subgrupos, σ de las medias sobre σ dentro/√n, un cuidado por encima de max(1.5, 1 + 2.6·0.91/√k) o por debajo de min(0.6, 1 − 2.6·0.91/√k), ya que el rango móvil promedio de k medias varía cerca de 0.91/√k. Para conteos, un promedio de 5 por muestra, y la σ_z de Laney con el mismo límite superior.";
    detailsCardMsa: "Thresholds: 10 parts (5 at the least), 3 operators and 2 trials, the same for every part and operator. The range of the part averages at least a fifth of the tolerance. The ranges against the range chart's limit, with 1 in 50 allowed (and one more). The measurement increment at most a tenth of the smaller of the tolerance and six standard deviations of the readings.", "Umbrales: 10 piezas (5 como mínimo), 3 operadores y 2 repeticiones, las mismas para cada pieza y operador. El rango de los promedios de las piezas, por lo menos un quinto de la tolerancia. Los rangos contra el límite de la gráfica de rangos, con 1 de cada 50 permitido (y uno más). El incremento de medición, a lo más un décimo del menor entre la tolerancia y seis desviaciones estándar de las lecturas.";
    detailsCardTypeOne: "Thresholds: 50 readings (25 at the least). The individuals chart of the readings in the order taken, with 1 point in 50 beyond 3σ allowed (and one more), and the runs test. Grubbs' test. The resolution at most 5% of the tolerance.", "Umbrales: 50 lecturas (25 como mínimo). La gráfica de individuales de las lecturas en el orden en que se tomaron, con 1 punto de cada 50 más allá de 3σ permitido (y uno más), y la prueba de rachas. La prueba de Grubbs. La resolución, a lo más 5 % de la tolerancia.";
    detailsCardLinearity: "Thresholds: 5 reference parts (3 at the least) and 10 readings of each (3 at the least), as the usual layout of the study has.", "Umbrales: 5 piezas de referencia (3 como mínimo) y 10 lecturas de cada una (3 como mínimo), como en el arreglo usual del estudio.";
    detailsCardAgreement: "Thresholds: 20 samples (10 at the least): with every one of 20 matched, the one-sided 95% interval still starts at 86%, and with 10 at 74%. Two appraisers and two trials. The rarest category at least a tenth of the ratings, since the percent matched and kappa both mislead when one category fills almost all of them. A known standard.", "Umbrales: 20 muestras (10 como mínimo): con las 20 coincidentes, el intervalo unilateral de 95 % todavía empieza en 86 %, y con 10, en 74 %. Dos evaluadores y dos repeticiones. La categoría más rara, por lo menos una décima parte de los juicios, ya que el porcentaje de coincidencia y kappa engañan cuando una categoría los llena casi todos. Un estándar conocido.";
    detailsCardRegression: "Thresholds: 10 rows for each coefficient besides the constant and 10 degrees of freedom for the error (3 at the least). The square of each continuous predictor added to the model (Bonferroni among them). The externally studentized residual furthest out, tᵢ = rᵢ√((ν − 1)/(ν − rᵢ²)), with Bonferroni's p-value, and Cook's distance above 1. Spearman's correlation of |residual| with the fit. In time order, the residuals' first autocorrelation beyond ±2.576/√n. The variance inflation factors of the continuous predictors in the model of main effects, a caution at 5 and Stop at 10. Predictions with a leverage above every row's.", "Umbrales: 10 filas por cada coeficiente además de la constante y 10 grados de libertad para el error (3 como mínimo). El cuadrado de cada predictor continuo agregado al modelo (Bonferroni entre ellos). El residuo studentizado externamente más alejado, tᵢ = rᵢ√((ν − 1)/(ν − rᵢ²)), con el valor p de Bonferroni, y la distancia de Cook por encima de 1. La correlación de Spearman de |residuo| con el ajuste. En orden de tiempo, la primera autocorrelación de los residuos más allá de ±2.576/√n. Los factores de inflación de la varianza de los predictores continuos en el modelo de efectos principales, un cuidado en 5 y Alto en 10. Las predicciones con una influencia mayor que la de todas las filas.";
    detailsCardGlm: "Thresholds: 10 events, or non-events if fewer, for each coefficient besides the constant (3 at the least). The standardized deviance residual furthest out against the normal distribution, with Bonferroni's p-value. The deviance test of fit for counts and grouped trials, and Hosmer and Lemeshow's for one outcome a row, where the deviance says nothing. The variance inflation factors of the continuous predictors in the model of main effects, a caution at 5 and Stop at 10. Predictions with a leverage above every row's.", "Umbrales: 10 eventos, o no eventos si son menos, por cada coeficiente además de la constante (3 como mínimo). El residuo de devianza estandarizado más alejado contra la distribución normal, con el valor p de Bonferroni. La prueba de ajuste de la devianza para conteos y ensayos agrupados, y la de Hosmer y Lemeshow para un resultado por fila, donde la devianza no dice nada. Los factores de inflación de la varianza de los predictores continuos en el modelo de efectos principales, un cuidado en 5 y Alto en 10. Las predicciones con una influencia mayor que la de todas las filas.";
    detailsCardDoe: "Thresholds: pure error from replicates or center points, and 3 degrees of freedom for the error. The power of the t test of an effect of the size that matters, at the error's own S and degrees of freedom: 0.80 good, below 0.50 Stop. As many runs low as high for each factor. Runs off their planned levels. Main effects aliased with two-factor interactions (resolution III), and terms left out as aliased. The externally studentized residual furthest out, with Bonferroni's p-value. Curvature from the center points, or the lack of fit of a response surface.", "Umbrales: error puro de réplicas o puntos centrales, y 3 grados de libertad para el error. La potencia de la prueba t de un efecto del tamaño que importa, con la S y los grados de libertad del propio error: 0.80 bien, por debajo de 0.50 Alto. Tantas corridas en bajo como en alto en cada factor. Corridas fuera de sus niveles planeados. Efectos principales confundidos con interacciones de dos factores (resolución III), y términos que se dejan fuera por confundidos. El residuo studentizado externamente más alejado, con el valor p de Bonferroni. La curvatura de los puntos centrales, o la falta de ajuste de una superficie de respuesta.";
    detailsCardGraphs: "Thresholds for the smallest group drawn: a histogram 30 values (10 at the least), a boxplot 10 (5), a time series plot 10 (3), a scatterplot or matrix plot 20 (5), an individual value plot 2. A caution when 10% of the cells or more are missing, when over half the points repeat another exactly, or with over 5,000 points on one picture.", "Umbrales para el grupo más chico que se dibuja: un histograma 30 valores (10 como mínimo), una gráfica de caja 10 (5), una serie de tiempo 10 (3), una gráfica de dispersión o matriz 20 (5), una de valores individuales 2. Un cuidado cuando falta el 10 % de las celdas o más, cuando más de la mitad de los puntos repite otro exactamente, o con más de 5,000 puntos en una gráfica.";
    detailsCardRate: "These thresholds are StatLab's own, chosen so that good data seldom raise a flag; the Learn article gives the reasons for each and the rate measured on simulated data. They are advice on whether to look closer, not a test of the analysis.", "Estos umbrales son propios de StatLab, elegidos para que los datos buenos rara vez levanten la mano; el artículo de Aprender da las razones de cada uno y la tasa medida con datos simulados. Son un consejo sobre si mirar más de cerca, no una prueba del análisis.";

    // The reading, and the numbers' names.
    cardReadingGood: "The card finds no reason to doubt the result: {good} checks good, {none} not made.", "La boleta no encuentra motivo para dudar del resultado: {good} revisiones bien, {none} sin hacer.";
    cardReadingCaution: "The card asks for care: {caution} cautions among {checks} checks ({names}).", "La boleta pide cuidado: {caution} cuidados entre {checks} revisiones ({names}).";
    cardReadingStop: "The card says stop: {stop} of {checks} checks must be fixed before the result can be used ({names}).", "La boleta dice alto: {stop} de {checks} revisiones se deben arreglar antes de usar el resultado ({names}).";
    cardNum_n: "Values, or rows", "Valores, o filas";
    cardNum_difference: "Difference that matters", "Diferencia que importa";
    cardNum_power: "Power", "Potencia";
    cardNum_needed: "Size for a power of 0.80", "Tamaño para una potencia de 0.80";
    cardNum_detectable: "Difference seen with a power of 0.80", "Diferencia que se ve con una potencia de 0.80";
    cardNum_base: "Proportion compared with", "Proporción con la que se compara";
    cardNum_other: "Proportion to notice", "Proporción que se quiere notar";
    cardNum_margin: "95% margin of a standard deviation, as a share of it", "Margen de 95 % de una desviación estándar, como parte de ella";
    cardNum_p: "p-value", "Valor p";
    cardNum_runsP: "p-value of the runs test", "Valor p de la prueba de rachas";
    cardNum_value: "Value furthest out", "Valor más alejado";
    cardNum_ratio: "Ratio", "Razón";
    cardNum_outside: "Outside", "Fuera";
    cardNum_points: "Points", "Puntos";
    cardNum_least: "Smallest count", "Conteo menor";
    cardNum_small: "Cells expecting fewer than 5", "Celdas que esperan menos de 5";
    cardNum_cells: "Cells", "Celdas";
    cardNum_missing: "Missing", "Faltantes";
    cardNum_rows: "Rows", "Filas";
    cardNum_share: "Share", "Parte";
    cardNum_events: "Events", "Eventos";
    cardNum_subgroups: "Subgroups", "Subgrupos";
    cardNum_increment: "Measurement increment", "Incremento de medición";
    cardNum_steps: "Values the limits hold", "Valores que caben en los límites";
    cardNum_limit: "Largest share accepted", "Mayor parte aceptada";
    cardNum_off: "Off center, as a share of the way to the limit", "Fuera del centro, como parte del camino al límite";
    cardNum_mean: "Mean", "Media";
    cardNum_middle: "Target, or middle of the limits", "Objetivo, o centro de los límites";
    cardNum_average: "Average count", "Conteo promedio";
    cardNum_r: "Correlation", "Correlación";
    cardNum_parts: "Parts", "Piezas";
    cardNum_operators: "Operators", "Operadores";
    cardNum_fewest: "Fewest readings", "Menos lecturas";
    cardNum_most: "Most readings", "Más lecturas";
    cardNum_spread: "Range of the part averages", "Rango de los promedios de las piezas";
    cardNum_coefficients: "Coefficients besides the constant", "Coeficientes además de la constante";
    cardNum_spare: "Degrees of freedom of the error", "Grados de libertad del error";
    cardNum_each: "Events for each coefficient", "Eventos por coeficiente";
    cardNum_distance: "Largest Cook's distance", "Mayor distancia de Cook";
    cardNum_vif: "Largest variance inflation factor", "Mayor factor de inflación de la varianza";
    cardNum_runs: "Runs", "Corridas";
    cardNum_repeats: "Degrees of freedom of the pure error", "Grados de libertad del error puro";
    cardNum_low: "Runs at the low level", "Corridas en el nivel bajo";
    cardNum_high: "Runs at the high level", "Corridas en el nivel alto";
    cardNum_shared: "Main effects aliased with interactions", "Efectos principales confundidos con interacciones";
    cardNum_leftOut: "Terms left out", "Términos que se dejan fuera";
    cardNum_enough: "Values this graph needs", "Valores que necesita esta gráfica";
    cardNum_repeated: "Repeated points", "Puntos repetidos";
    cardTermPower: "Power", "Potencia";
    glossaryCardPower: "The chance that a study of this size finds a difference of a given size if it is there.", "La probabilidad de que un estudio de este tamaño encuentre una diferencia de cierto tamaño si existe.";
    cardTermVerdict: "Good, Caution, Stop", "Bien, Cuidado, Alto";
    glossaryCardVerdict: "Good: nothing to worry about here. Caution: the result may still be right, but look into this first. Stop: fix this before you use the result.", "Bien: aquí no hay de qué preocuparse. Cuidado: el resultado puede estar bien, pero mira esto primero. Alto: arregla esto antes de usar el resultado.";
    cardTermBonferroni: "Bonferroni", "Bonferroni";
    glossaryCardBonferroni: "Multiplying a p-value by the number of tests made, so that many looks do not raise false alarms.", "Multiplicar un valor p por el número de pruebas hechas, para que muchas miradas no den falsas alarmas.";
}
