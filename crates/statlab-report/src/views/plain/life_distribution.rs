//! In plain words and The details for the distribution analysis of life data (P11), with the words
//! of its tables, graphs and readings.

use serde_json::{Value, json};

use crate::i18n::Localized;

use super::{alpha_of, chance, cutoff, join, list, m, num, p, p_shown, share};

words! {
    // Tables.
    ldSample: "Sample", "Muestra";
    ldTested: "What was tested", "Lo que se probó";
    ldUnits: "Units", "Unidades";
    ldFailed: "Failed", "Fallaron";
    ldRunning: "Still running", "Seguían funcionando";
    ldLeft: "Failed before the first look", "Fallaron antes de la primera revisión";
    ldBetween: "Failed between two looks", "Fallaron entre dos revisiones";
    ldLives: "How long they last (in the units of {name}), with {level} intervals", "Cuánto duran (en las unidades de {name}), con intervalos del {level}";
    ldLivesLeast: "How long they last at the least (in the units of {name}), with {level} confidence", "Cuánto duran al menos (en las unidades de {name}), con {level} de confianza";
    ldMeasure: "Measure", "Medida";
    ldEstimate: "Estimate", "Estimación";
    ldError: "Standard error", "Error estándar";
    ldInterval: "{level} interval", "Intervalo del {level}";
    ldLeast: "At least", "Al menos";
    ldB1: "1 in 100 failed by (B1 life)", "Ha fallado 1 de cada 100 a (vida B1)";
    ldB10: "1 in 10 failed by (B10 life)", "Ha fallado 1 de cada 10 a (vida B10)";
    ldQ1: "1 in 4 failed by (first quartile)", "Ha fallado 1 de cada 4 a (primer cuartil)";
    ldMedian: "Half failed by (median life)", "Ha fallado la mitad a (vida mediana)";
    ldQ3: "3 in 4 failed by (third quartile)", "Han fallado 3 de cada 4 a (tercer cuartil)";
    ldMean: "Mean life (MTTF)", "Vida media (MTTF)";
    ldDeviation: "Standard deviation", "Desviación estándar";
    ldIqr: "Interquartile range", "Rango intercuartil";
    ldRefused: "No fit", "Sin ajuste";
    ldAtTimes: "Still running at the times asked, with {level} intervals", "Siguen funcionando a los tiempos pedidos, con intervalos del {level}";
    ldAtTimesLeast: "Still running at the least at the times asked, with {level} confidence", "Siguen funcionando al menos a los tiempos pedidos, con {level} de confianza";
    ldTime: "Time", "Tiempo";
    ldAlive: "Still running (%)", "Siguen funcionando (%)";
    ldGone: "Failed (%)", "Han fallado (%)";
    ldAliveLeast: "Still running at least (%)", "Siguen funcionando al menos (%)";
    ldParameters: "The {family} distribution's parameters", "Parámetros de la distribución {family}";
    ldParametersEach: "The distributions' parameters", "Parámetros de las distribuciones";
    ldParameter: "Parameter", "Parámetro";
    ldParam_location: "Location", "Localización";
    ldParam_scale: "Scale", "Escala";
    ldParam_shape: "Shape", "Forma";
    ldParam_threshold: "Threshold", "Umbral";
    ldHeld: "{name} (held)", "{name} (fijo)";
    ldPercentiles: "The time by which each percent has failed", "El tiempo al que ha fallado cada porcentaje";
    ldPercent: "Percent failed", "Porcentaje que ha fallado";
    ldFitTable: "How well the distribution fits", "Qué tan bien ajusta la distribución";
    ldFits: "How well each distribution fits", "Qué tan bien ajusta cada distribución";
    ldDistribution: "Distribution", "Distribución";
    ldLogLikelihood: "Log-likelihood", "Log-verosimilitud";
    ldAic: "AIC", "AIC";
    ldAd: "Anderson-Darling (adjusted)", "Anderson-Darling (ajustado)";
    ldCorrelation: "Correlation of the plot", "Correlación de la gráfica";
    ldBest: "{family} (closest)", "{family} (la más cercana)";
    ldLivesEach: "How long they last by each distribution (in the units of {name}), with {level} intervals", "Cuánto duran según cada distribución (en las unidades de {name}), con intervalos del {level}";
    ldTests: "Are the samples alike?", "¿Son iguales las muestras?";
    ldTest: "Test", "Prueba";
    ldEqual_spread: "Equal shapes or scales", "Formas o escalas iguales";
    ldEqual_location: "Equal locations", "Localizaciones iguales";
    ldEqual_threshold: "Equal thresholds", "Umbrales iguales";
    ldEqual_both: "All parameters equal", "Todos los parámetros iguales";
    ldLogRank: "Log-rank", "Log-rank";
    ldWilcoxon: "Wilcoxon (early failures count more)", "Wilcoxon (cuentan más las fallas tempranas)";
    ldChiSquare: "Chi-square", "Chi-cuadrada";
    ldDf: "DF", "GL";
    ldP: "P", "P";
    ldPairs: "Each pair of samples, with simultaneous {level} intervals", "Cada par de muestras, con intervalos simultáneos del {level}";
    ldPair: "Pair", "Par";
    ldOver: "{b} over {a}", "{b} entre {a}";
    ldLess: "{b} less {a}", "{b} menos {a}";
    ldRatioMedian: "Ratio of median lives", "Razón de vidas medianas";
    ldGapMedian: "Difference of median lives", "Diferencia de vidas medianas";
    ldRatioSpread: "Ratio of shapes or scales", "Razón de formas o escalas";
    // Without a distribution.
    ldKmTable: "The share still running after each failure (Kaplan-Meier), with {level} intervals", "La parte que sigue funcionando después de cada falla (Kaplan-Meier), con intervalos del {level}";
    ldKmTableSome: "The share still running after each failure (Kaplan-Meier), with {level} intervals: {shown} of the {all} failure times", "La parte que sigue funcionando después de cada falla (Kaplan-Meier), con intervalos del {level}: {shown} de los {all} tiempos de falla";
    ldAtRisk: "Running just before", "Funcionando justo antes";
    ldFailedThen: "Failed then", "Fallaron entonces";
    ldTable: "Life table (actuarial estimate), with {level} intervals", "Tabla de vida (estimación actuarial), con intervalos del {level}";
    ldFrom: "From", "Desde";
    ldTo: "To", "Hasta";
    ldEntered: "Running at the start", "Funcionando al inicio";
    ldRemoved: "Taken off running", "Retiradas funcionando";
    ldChance: "Chance of failing in it (%)", "Probabilidad de fallar en él (%)";
    ldAliveEnd: "Still running at the end (%)", "Siguen funcionando al final (%)";
    ldHazard: "Hazard rate", "Tasa de falla";
    ldMasses: "Where the failures fell (Turnbull), with {level} intervals", "Dónde cayeron las fallas (Turnbull), con intervalos del {level}";
    ldMass: "Failed in it (%)", "Fallaron en él (%)";
    ldAliveAfter: "Still running after it (%)", "Siguen funcionando después (%)";
    ldNoCurve: "How long they last, from the data alone (in the units of {name})", "Cuánto duran, solo con los datos (en las unidades de {name})";
    ldMeanLimited: "Mean life, up to {time}", "Vida media, hasta {time}";
    ldObserved: "Failures observed and expected if all lasted alike", "Fallas observadas y esperadas si todas duraran igual";
    ldObservedCount: "Observed", "Observadas";
    ldExpectedCount: "Expected", "Esperadas";
    // Several ways to fail.
    ldWays: "The ways to fail", "Las formas de fallar";
    ldWay: "What fails", "Qué falla";
    ldWaysLives: "How long they last with each way to fail and without it (in the units of {name}), with {level} intervals", "Cuánto duran con cada forma de fallar y sin ella (en las unidades de {name}), con intervalos del {level}";
    ldAllWays: "Everything that can fail", "Todo lo que puede fallar";
    ldOnlyWay: "Only {mode}", "Solo {mode}";
    ldWithoutWay: "Without {mode}", "Sin {mode}";
    ldCase: "What can fail", "Qué puede fallar";
    // Distributions.
    ldFam_weibull: "Weibull", "Weibull";
    ldFam_lognormal: "lognormal", "lognormal";
    ldFam_exponential: "exponential", "exponencial";
    ldFam_loglogistic: "loglogistic", "loglogística";
    ldFam_weibull3: "3-parameter Weibull", "Weibull de 3 parámetros";
    ldFam_lognormal3: "3-parameter lognormal", "lognormal de 3 parámetros";
    ldFam_exponential2: "2-parameter exponential", "exponencial de 2 parámetros";
    ldFam_loglogistic3: "3-parameter loglogistic", "loglogística de 3 parámetros";
    plainLdFam_weibull3: "failure-free-start Weibull", "Weibull con inicio sin fallas";
    plainLdFam_lognormal3: "failure-free-start lognormal", "lognormal con inicio sin fallas";
    plainLdFam_exponential2: "failure-free-start exponential", "exponencial con inicio sin fallas";
    plainLdFam_loglogistic3: "failure-free-start loglogistic", "loglogística con inicio sin fallas";
    ldFam_smallest: "smallest extreme value", "valor extremo mínimo";
    ldFam_largest: "largest extreme value", "valor extremo máximo";
    ldFam_normal: "normal", "normal";
    ldFam_logistic: "logistic", "logística";
    // Graphs.
    ldNone: "", "";
    ldSurvivalTitle: "Share still running", "Parte que sigue funcionando";
    ldSurvivalTitleOf: "Share still running: {sample}", "Parte que sigue funcionando: {sample}";
    ldLeastTitle: "The least share still running this test supports", "La menor parte que sigue funcionando que esta prueba respalda";
    ldProbabilityTitle: "Probability plot ({family})", "Gráfica de probabilidad ({family})";
    ldProbabilityTitles: "Probability plots", "Gráficas de probabilidad";
    ldProbabilityWays: "Probability plots of each way to fail ({family})", "Gráficas de probabilidad de cada forma de fallar ({family})";
    ldHazardTitle: "Hazard rate: how fast units still running fail", "Tasa de falla: qué tan rápido fallan las unidades que siguen funcionando";
    ldLessThreshold: "{name} less the threshold", "{name} menos el umbral";
    ldPercentAxis: "Percent failed", "Porcentaje que ha fallado";
    ldSurvivalKey: "The staircase is the share still running straight from the data; each small tick is a unit taken off still running. The smooth line is the fitted distribution, with its limits dashed.", "La escalera es la parte que sigue funcionando tomada directamente de los datos; cada marca pequeña es una unidad retirada mientras funcionaba. La línea suave es la distribución ajustada, con sus límites punteados.";
    ldStairsKey: "Each step down is a failure; each small tick is a unit taken off still running. The dashed lines are the limits.", "Cada escalón hacia abajo es una falla; cada marca pequeña es una unidad retirada mientras funcionaba. Las líneas punteadas son los límites.";
    ldWaysKey: "The staircase is the share still running straight from the data. The first line is every way to fail together; each other line is the share still running if that way never struck.", "La escalera es la parte que sigue funcionando tomada directamente de los datos. La primera línea es con todas las formas de fallar juntas; cada una de las otras es la parte que seguiría funcionando si esa forma nunca ocurriera.";
    ldLeastKey: "The line is the least share still running that the test supports with the shape assumed; each small tick is a unit taken off still running.", "La línea es la menor parte que sigue funcionando que la prueba respalda con la forma supuesta; cada marca pequeña es una unidad retirada mientras funcionaba.";
    ldProbabilityKey: "Each point is a failure at its estimated percent. Points close to the line say the distribution describes these lives well; a bend says it does not.", "Cada punto es una falla en su porcentaje estimado. Los puntos cerca de la línea dicen que la distribución describe bien estas vidas; una curva dice que no.";
    ldHazardKey: "A line that climbs says units wear out; a flat one, that failures strike at random; one that falls, that early failures weed out weak units.", "Una línea que sube dice que las unidades se desgastan; una plana, que las fallas caen al azar; una que baja, que las fallas tempranas van eliminando a las unidades débiles.";
    ldSystemLine: "All ways to fail", "Todas las formas de fallar";
    // Why a sample has no fit.
    ldWhy_noFailures: "no unit failed", "ninguna unidad falló";
    ldWhy_onlyLeft: "every unit had failed by its first look", "todas las unidades ya habían fallado en su primera revisión";
    ldWhy_oneTime: "there is only one failure time to go on", "solo hay un tiempo de falla en qué basarse";
    ldWhy_noTrend: "its points give no rising line", "sus puntos no dan una línea que suba";
    ldWhy_nonpositive: "this distribution takes times above 0", "esta distribución solo admite tiempos mayores que 0";
    ldWhy_threshold: "no threshold fits best", "ningún umbral ajusta mejor que los demás";
    ldWhy_other: "the fit did not settle", "el ajuste no se asentó";
    // Readings.
    ldReadFit: "Fitted distribution: {family}, by {method}. Failed: {failed}; still running: {running}.", "Distribución ajustada: {family}, por {method}. Fallaron: {failed}; seguían funcionando: {running}.";
    ldReadFitOf: "{sample}, fitted distribution: {family}, by {method}. Failed: {failed}; still running: {running}.", "{sample}, distribución ajustada: {family}, por {method}. Fallaron: {failed}; seguían funcionando: {running}.";
    ldMl: "maximum likelihood", "máxima verosimilitud";
    ldLs: "least squares on the probability plot", "mínimos cuadrados en la gráfica de probabilidad";
    ldReadLife: "1 in 10 failed by {b10} ({lower} to {upper}) and half by {median}.", "1 de cada 10 falla a más tardar a {b10} ({lower} a {upper}) y la mitad a {median}.";
    ldReadLifeOnly: "1 in 10 failed by {b10} and half by {median}.", "1 de cada 10 falla a más tardar a {b10} y la mitad a {median}.";
    ldReadShape: "The shape is {shape} ({lower} to {upper}): {verdict}.", "La forma es {shape} ({lower} a {upper}): {verdict}.";
    ldShapeUp: "above 1, the hazard rises with age (wear-out)", "mayor que 1, la tasa de falla sube con la edad (desgaste)";
    ldShapeDown: "below 1, the hazard falls with age (early failures)", "menor que 1, la tasa de falla baja con la edad (fallas tempranas)";
    ldShapeFlat: "a constant hazard (shape 1) cannot be ruled out", "no se puede descartar una tasa de falla constante (forma 1)";
    ldReadRefused: "{sample} has no fit: {why}.", "{sample} no tiene ajuste: {why}.";
    ldReadPromise: "With {level} confidence and the shape assumed, 1 in 10 fails no sooner than {b10}.", "Con {level} de confianza y la forma supuesta, 1 de cada 10 falla no antes de {b10}.";
    ldReadPromiseOf: "{sample}: with {level} confidence and the shape assumed, 1 in 10 fails no sooner than {b10}.", "{sample}: con {level} de confianza y la forma supuesta, 1 de cada 10 falla no antes de {b10}.";
    ldReadDiffer: "The samples differ at the {alpha} level (p = {p}).", "Las muestras difieren al nivel {alpha} (p = {p}).";
    ldReadAlike: "The samples are not shown to differ at the {alpha} level (p = {p}), which does not show that they last alike.", "No se muestra que las muestras difieran al nivel {alpha} (p = {p}), lo que no muestra que duren igual.";
    ldReadTimes: "Half of {b} fail by {ratio} times the time half of {a} take ({lower} to {upper}).", "La mitad de {b} falla a {ratio} veces el tiempo que tarda la mitad de {a} ({lower} a {upper}).";
    ldReadGap: "Half of {b} fail {gap} later than half of {a} ({lower} to {upper}).", "La mitad de {b} falla {gap} después que la mitad de {a} ({lower} a {upper}).";
    ldReadBest: "The {family} distribution fits closest ({measure}).", "La distribución {family} es la que ajusta más de cerca ({measure}).";
    ldReadBestOf: "{sample}: the {family} distribution fits closest ({measure}).", "{sample}: la distribución {family} es la que ajusta más de cerca ({measure}).";
    ldByAic: "lowest AIC, {value}", "menor AIC, {value}";
    ldByCorrelation: "highest correlation, {value}", "mayor correlación, {value}";
    ldReadHalf: "By the data alone, half had failed by {median}.", "Solo con los datos, la mitad había fallado a {median}.";
    ldReadHalfOf: "{sample}: by the data alone, half had failed by {median}.", "{sample}: solo con los datos, la mitad había fallado a {median}.";
    ldReadNoHalf: "Fewer than half had failed when the test ended, so the data alone give no median life.", "Menos de la mitad había fallado cuando terminó la prueba, así que los datos solos no dan una vida mediana.";
    ldReadNoHalfOf: "{sample}: fewer than half had failed when the test ended, so the data alone give no median life.", "{sample}: menos de la mitad había fallado cuando terminó la prueba, así que los datos solos no dan una vida mediana.";
    ldReadBetween: "By the data alone, half had failed at some point between {start} and {end}.", "Solo con los datos, la mitad había fallado en algún momento entre {start} y {end}.";
    ldReadBetweenOf: "{sample}: by the data alone, half had failed at some point between {start} and {end}.", "{sample}: solo con los datos, la mitad había fallado en algún momento entre {start} y {end}.";
    ldReadWays: "{count} ways to fail, {family} each: 1 in 10 failed by {b10} and half by {median} with all of them.", "{count} formas de fallar, {family} cada una: con todas, 1 de cada 10 falla a más tardar a {b10} y la mitad a {median}.";
    ldReadWaysOf: "{sample}: {count} ways to fail, {family} each: 1 in 10 failed by {b10} and half by {median} with all of them.", "{sample}: {count} formas de fallar, {family} cada una: con todas, 1 de cada 10 falla a más tardar a {b10} y la mitad a {median}.";
    // In plain words: shared.
    plainLdOf: "{sample}: {text}", "{sample}: {text}";
    plainLdQuestion: "The question is how long these units last, in the units of {name}.", "La pregunta es cuánto duran estas unidades, en las unidades de {name}.";
    plainLdSome: "{failed} of the {units} units failed; the other {running} were still running when they were last seen, so all that is known is that they last at least that long. That counts too: leaving them out would make the units look worse than they are.", "{failed} de las {units} unidades fallaron; las otras {running} seguían funcionando la última vez que se vieron, así que solo se sabe que duran al menos eso. Eso también cuenta: dejarlas fuera haría ver a las unidades peor de lo que son.";
    plainLdOne: "{failed} of the {units} units failed; the other one was still running when it was last seen, so all that is known is that it lasts at least that long. That counts too.", "{failed} de las {units} unidades fallaron; la otra seguía funcionando la última vez que se vio, así que solo se sabe que dura al menos eso. Eso también cuenta.";
    plainLdAll: "Every unit failed, {units} in all, so every life was seen to its end.", "Todas las unidades fallaron, {units} en total, así que cada vida se vio hasta su final.";
    plainLdNoFailure: "Not one unit failed, of {units} tested, so the test cannot say how long they last, only how long they last at the least.", "No falló ninguna unidad, de {units} en prueba, así que la prueba no puede decir cuánto duran, solo cuánto duran al menos.";
    plainLdCount: "{failed} of {units} failed.", "fallaron {failed} de {units}.";
    plainLdCountOne: "{failed} of {units} failed.", "falló {failed} de {units}.";
    plainLdLooks: "Some failures were only found at a check, so all that is known is between which two checks they happened, and that is how they are counted.", "Algunas fallas solo se encontraron en una revisión, así que solo se sabe entre qué dos revisiones ocurrieron, y así se cuentan.";
    plainLdSeveral: "The samples compared are {samples}. Units still running when they were last seen count as lasting at least that long, as they should: leaving them out would make the units look worse than they are.", "Las muestras que se comparan son {samples}. Las unidades que seguían funcionando la última vez que se vieron cuentan como que duran al menos eso, como debe ser: dejarlas fuera haría ver a las unidades peor de lo que son.";
    plainLdFew: "With so few failures ({failed}), take every number here as a rough guide.", "Con tan pocas fallas ({failed}), toma todos los números de aquí como una guía aproximada.";
    plainLdRange: "A range made this way catches the true value in {share} studies like this one.", "Un rango hecho así atrapa el valor verdadero en {share} estudios como este.";
    // In plain words: a fit.
    plainLdLife: "By the smooth curve fitted to them, 1 in 10 will have failed by about {b10}, and half by about {median}.", "Según la curva suave que se les ajustó, 1 de cada 10 habrá fallado más o menos a {b10}, y la mitad a {median}.";
    plainLdB10UpTo: "The time for 1 in 10 could be anywhere up to {upper}.", "El tiempo para 1 de cada 10 podría ser cualquiera hasta {upper}.";
    plainLdBelow: "The smooth curve fitted to them puts half the failures by about {median}, but it also puts some before the start, which no unit can do. This kind of curve does not suit these lives; try one that starts at zero, such as the Weibull.", "La curva suave que se les ajustó pone la mitad de las fallas hacia {median}, pero también pone algunas antes del inicio, lo que ninguna unidad puede hacer. Este tipo de curva no conviene a estas vidas; prueba una que empiece en cero, como la Weibull.";
    plainLdB10Range: "The time for 1 in 10 could be anywhere from {lower} to {upper}.", "El tiempo para 1 de cada 10 podría ser cualquiera entre {lower} y {upper}.";
    plainLdNoRange: "Drawing the line through the points, as was done here, gives no range for these times; the other method, maximum likelihood, does.", "Trazar la línea por los puntos, como se hizo aquí, no da un rango para estos tiempos; el otro método, el de máxima verosimilitud, sí.";
    plainLdBeyond: "That half is past the longest time any unit was watched ({last}), so it rests on the curve alone.", "Esa mitad queda más allá del mayor tiempo que se vigiló a alguna unidad ({last}), así que depende solo de la curva.";
    plainLdWear: "The older a unit gets, the likelier it is to fail next: these units wear out. Replacing them at a set age, before the failures pile up, would help.", "Mientras más vieja es una unidad, más probable es que falle: estas unidades se desgastan. Cambiarlas a una edad fija, antes de que se acumulen las fallas, ayudaría.";
    plainLdEarly: "Failures come thick at first and then thin out: a unit that gets through its first days is less likely to fail. Look for flaws from making or installing them, or run each unit for a while before it ships; replacing them by age would not help.", "Las fallas son muchas al principio y luego disminuyen: una unidad que pasa sus primeros días tiene menos probabilidad de fallar. Busca defectos de fabricación o de instalación, o haz funcionar cada unidad un tiempo antes de enviarla; cambiarlas por edad no ayudaría.";
    plainLdRandom: "The data cannot say whether units wear out with age or fail at random whatever their age, so they do not yet back replacing them at a set age.", "Los datos no permiten decir si las unidades se desgastan con la edad o fallan al azar a cualquier edad, así que todavía no respaldan cambiarlas a una edad fija.";
    plainLdConstant: "The curve used here takes failures to strike at random, as likely in a new unit as in an old one; check on the graph that the points do follow its line.", "La curva que se usó aquí supone que las fallas caen al azar, con la misma probabilidad en una unidad nueva que en una vieja; revisa en la gráfica que los puntos sí sigan su línea.";
    plainLdAssumed: "How the failures spread with age was assumed (a shape of {assumed}), not worked out from these units, so the numbers are only as good as that assumption.", "La forma en que las fallas se reparten con la edad se supuso (una forma de {assumed}) y no salió de estas unidades, así que los números valen solo lo que valga ese supuesto.";
    plainLdAt: "At {time}, about {alive} of every 100 units should still be running (between {lower} and {upper}).", "A {time}, unas {alive} de cada 100 unidades deberían seguir funcionando (entre {lower} y {upper}).";
    plainLdAtOnly: "At {time}, about {alive} of every 100 units should still be running.", "A {time}, unas {alive} de cada 100 unidades deberían seguir funcionando.";
    plainLdLook: "Before using these numbers, look at the probability plot: its points should lie close to the line. If they bend away, another curve would describe these lives better; the comparison of distributions tries several at once.", "Antes de usar estos números, mira la gráfica de probabilidad: sus puntos deben quedar cerca de la línea. Si se alejan en curva, otra distribución describiría mejor estas vidas; la comparación de distribuciones prueba varias a la vez.";
    plainLdNoCurve: "No curve could be fitted here: {why}.", "Aquí no se pudo ajustar una curva: {why}.";
    plainLdPromise: "If failures spread with age as assumed, 9 of every 10 units last at least {b10}. A promise worked out this way holds {share} times.", "Si las fallas se reparten con la edad como se supuso, 9 de cada 10 unidades duran al menos {b10}. Una promesa calculada así se cumple {share} veces.";
    plainLdPromiseTime: "At {time}, at least {alive} of every 100 should still be running.", "A {time}, al menos {alive} de cada 100 deberían seguir funcionando.";
    plainLdPromiseNext: "The longer the units run without failing, the more the test can promise; a failure would let it say how long they really last. The promise rests on the pattern assumed, so take that from earlier tests of parts that fail the same way.", "Mientras más tiempo funcionen las unidades sin fallar, más puede prometer la prueba; una falla permitiría decir cuánto duran de verdad. La promesa depende del patrón supuesto, así que tómalo de pruebas anteriores de piezas que fallen de la misma manera.";
    plainLdDiffer: "If all the samples came from units that last alike, lives this far apart would turn up {chance}. That is below the {cutoff} cutoff, so the data give good reason to conclude that they do not last alike.", "Si todas las muestras vinieran de unidades que duran lo mismo, vidas tan distintas aparecerían {chance}. Eso está por debajo del umbral de {cutoff}, así que los datos dan buenas razones para concluir que no duran lo mismo.";
    plainLdSame: "If all the samples came from units that last alike, lives this far apart would turn up {chance}. That is not rare enough to call it a difference (the cutoff is {cutoff}): the data cannot tell them apart, though that is not proof that they last alike.", "Si todas las muestras vinieran de unidades que duran lo mismo, vidas tan distintas aparecerían {chance}. Eso no es lo bastante raro para llamarlo una diferencia (el umbral es {cutoff}): los datos no las distinguen, aunque eso no prueba que duren lo mismo.";
    plainLdTimes: "Half of {b} fail by about {ratio} times the time it takes half of {a}; the true figure could be from {lower} to {upper} times.", "La mitad de {b} falla más o menos a {ratio} veces el tiempo que tarda en fallar la mitad de {a}; la cifra verdadera podría estar entre {lower} y {upper} veces.";
    plainLdGap: "Half of {b} fail about {gap} later than half of {a} (a minus sign means sooner); the true gap could be from {lower} to {upper}.", "La mitad de {b} falla unas {gap} después que la mitad de {a} (un signo menos quiere decir antes); la diferencia verdadera podría estar entre {lower} y {upper}.";
    // In plain words: several distributions.
    plainLdCompareQuestion: "Several kinds of curve can describe how long things last, and they disagree most about the first failures, where there are few data. This tries {count} of them on the same units.", "Varios tipos de curva pueden describir cuánto duran las cosas, y donde más difieren es en las primeras fallas, donde hay pocos datos. Aquí se prueban {count} con las mismas unidades.";
    plainLdCompareBest: "Of those tried, the {family} curve follows the data most closely.", "De las que se probaron, la curva {family} es la que sigue los datos más de cerca.";
    plainLdCompareNear: "Of those tried, the {family} curve follows the data most closely, but these do nearly as well: {near}. The data cannot tell them apart.", "De las que se probaron, la curva {family} es la que sigue los datos más de cerca, pero estas lo hacen casi igual de bien: {near}. Los datos no las distinguen.";
    plainLdCompareStart: "Those with a failure-free start take it that no unit can fail before a certain time.", "Las de inicio sin fallas suponen que ninguna unidad puede fallar antes de cierto tiempo.";
    plainLdCompareBelow: "What hangs on the choice: 1 in 10 fails by {b10} with the closest curve, and by as late as {high} with others. At least one of them puts some failures before the start, which no unit can do, so set it aside.", "Lo que depende de la elección: 1 de cada 10 falla a más tardar a {b10} con la curva más cercana, y hasta {high} con otras. Al menos una pone algunas fallas antes del inicio, lo que ninguna unidad puede hacer, así que déjala de lado.";
    plainLdCompareWhat: "What hangs on the choice: 1 in 10 fails by {b10} with the closest curve, and from {low} to {high} across all of them.", "Lo que depende de la elección: 1 de cada 10 falla a más tardar a {b10} con la curva más cercana, y de {low} a {high} entre todas.";
    plainLdCompareNone: "No single curve came out closest here; judge them by their graphs.", "Aquí ninguna curva resultó la más cercana; júzgalas por sus gráficas.";
    plainLdCompareRefused: "These could not be fitted: {families}.", "Estas no se pudieron ajustar: {families}.";
    plainLdCompareNext: "The closest curve is not proved to be the right one. Look for the graph whose points lie straightest, prefer the kind of curve known to suit the way these parts fail, and where the choice is open and the early failures matter, plan with the more cautious number. Then run the analysis again with that one alone.", "Que una curva sea la más cercana no prueba que sea la correcta. Busca la gráfica con los puntos más derechos, prefiere el tipo de curva que se sabe que va con la manera en que fallan estas piezas y, si la elección queda abierta e importan las primeras fallas, planea con el número más prudente. Después corre el análisis otra vez solo con esa.";
    // In plain words: without a distribution.
    plainLdSurvivalQuestion: "This shows the share of units still running at each age, straight from the data, with no curve assumed. The question is how long units last, in the units of {name}.", "Esto muestra qué parte de las unidades sigue funcionando a cada edad, directamente de los datos, sin suponer ninguna curva. La pregunta es cuánto duran las unidades, en las unidades de {name}.";
    plainLdHalf: "Half had failed by {median}, and 1 in 4 by {q1}.", "La mitad había fallado a {median}, y 1 de cada 4 a {q1}.";
    plainLdNoHalf: "Fewer than half had failed when the test ended, so the data alone cannot say when half do; 1 in 4 had failed by {q1}.", "Menos de la mitad había fallado cuando terminó la prueba, así que los datos solos no pueden decir cuándo falla la mitad; 1 de cada 4 había fallado a {q1}.";
    plainLdNoQuarter: "Fewer than 1 in 4 had failed when the test ended, so the data alone cannot say when half do.", "Menos de 1 de cada 4 había fallado cuando terminó la prueba, así que los datos solos no pueden decir cuándo falla la mitad.";
    plainLdLast: "After the last failure, at {time}, about {alive} of every 100 were still running.", "Después de la última falla, a {time}, unas {alive} de cada 100 seguían funcionando.";
    plainLdLastNone: "The last unit left failed at {time}.", "La última unidad que quedaba falló a {time}.";
    plainLdNoSteps: "No unit failed, so all were still running at the end.", "Ninguna unidad falló, así que todas seguían funcionando al final.";
    plainLdTableLast: "At {time}, where the last stretch starts, about {alive} of every 100 were still running.", "A {time}, donde empieza el último tramo, unas {alive} de cada 100 seguían funcionando.";
    plainLdMiddle: "Half had failed at some point between {start} and {end}.", "La mitad había fallado en algún momento entre {start} y {end}.";
    plainLdMiddleBefore: "Half had already failed at some point before {end}.", "La mitad ya había fallado en algún momento antes de {end}.";
    plainLdNoMiddle: "Fewer than half had failed by the last check, so the data alone cannot say when half do.", "Menos de la mitad había fallado en la última revisión, así que los datos solos no pueden decir cuándo falla la mitad.";
    plainLdTableNext: "Read the last stretches with care: few units are left there. To give a time for 1 in 10 with a range, or say what happens past the test, fit a curve with the same command.", "Lee con cuidado los últimos tramos: ahí quedan pocas unidades. Para dar un tiempo para 1 de cada 10 con un rango, o decir qué pasa más allá de la prueba, ajusta una curva con el mismo comando.";
    plainLdLooksNext: "Where between two checks the failures fell cannot be known; checking more often would tell more. To give a time for 1 in 10 with a range, or say what happens past the last check, fit a curve with the same command.", "No se puede saber en qué momento entre dos revisiones cayeron las fallas; revisar más seguido diría más. Para dar un tiempo para 1 de cada 10 con un rango, o decir qué pasa más allá de la última revisión, ajusta una curva con el mismo comando.";
    plainLdMost: "More failed between {start} and {end} than in any other stretch: about {share} of every 100 units.", "Entre {start} y {end} fallaron más que en cualquier otro tramo: unas {share} de cada 100 unidades.";
    plainLdMostBefore: "More failed before {end} than in any other stretch: about {share} of every 100 units.", "Antes de {end} fallaron más que en cualquier otro tramo: unas {share} de cada 100 unidades.";
    plainLdMostAfter: "The largest share, about {share} of every 100 units, had not failed by {start}.", "La mayor parte, unas {share} de cada 100 unidades, no había fallado a {start}.";
    plainLdFewer: "{sample} had fewer failures than its share if all lasted alike ({observed} against about {expected}), so it is the one that lasted longer.", "{sample} tuvo menos fallas de las que le tocarían si todas duraran lo mismo ({observed} contra unas {expected}), así que es la que duró más.";
    plainLdStepsNext: "Read the end of the staircase with care: few units are left there, so each failure makes a big step. To say what happens past the test, or to give a time for 1 in 10 with a range, fit a curve with the same command.", "Lee con cuidado el final de la escalera: ahí quedan pocas unidades, así que cada falla hace un escalón grande. Para decir qué pasa más allá de la prueba, o dar un tiempo para 1 de cada 10 con un rango, ajusta una curva con el mismo comando.";
    // In plain words: several ways to fail.
    plainLdWaysQuestion: "These units fail in different ways, and whichever strikes first ends a unit's life. This works out how long units would last against each one on its own, then puts them together. The times are in the units of {name}.", "Estas unidades fallan de distintas maneras, y la que ocurre primero termina la vida de la unidad. Aquí se calcula cuánto durarían las unidades ante cada una por separado y luego se juntan. Los tiempos están en las unidades de {name}.";
    plainLdWaysSeen: "{failed} of the {units} units failed: {ways}.", "Fallaron {failed} de las {units} unidades: {ways}.";
    plainLdWayCount: "{mode} {count} times", "{mode} {count} veces";
    plainLdWayOnce: "{mode} once", "{mode} una vez";
    plainLdWaysAll: "With everything that can go wrong, 1 in 10 fails by about {b10} and half by about {median}.", "Con todo lo que puede salir mal, 1 de cada 10 falla más o menos a {b10} y la mitad a {median}.";
    plainLdWaysBoth: "If {mode} never struck, that would be {b10} and {median}: it is the way to fail worth the most work, whether what matters is the first failures or the typical life.", "Si {mode} nunca ocurriera, eso sería {b10} y {median}: es la forma de fallar en la que más conviene trabajar, tanto si importan las primeras fallas como la vida típica.";
    plainLdWaysEarly: "For the first failures, {mode} is the one to work on: without it, 1 in 10 would fail by about {b10}.", "Para las primeras fallas, hay que trabajar en {mode}: sin ella, 1 de cada 10 fallaría más o menos a {b10}.";
    plainLdWaysHalf: "For the typical life, it is {mode}: without it, half would fail by about {median}.", "Para la vida típica, en {mode}: sin ella, la mitad fallaría más o menos a {median}.";
    plainLdWaysNone: "Its ways to fail could not be put together: {why}.", "Sus formas de fallar no se pudieron juntar: {why}.";
    plainLdWaysNext: "This holds only if the ways to fail do not affect one another; if one weakens the unit against another, curing it would gain less. Check on the graphs that each way's points lie close to its line, and test the improved units, since the numbers without a failure are a forecast.", "Esto vale solo si las formas de fallar no se afectan entre sí; si una debilita la unidad ante otra, eliminarla daría menos. Revisa en las gráficas que los puntos de cada forma queden cerca de su línea, y prueba las unidades mejoradas, porque los números sin una falla son un pronóstico.";
    // The details.
    ldDetFit: "The {family} distribution is fitted by {method}, in the parameters of its table. Each failure adds ln f(t) to the log-likelihood, each unit still running ln S(t), each failure found at the first look ln F(t), and each one found between two looks ln(F(b) − F(a)).", "La distribución {family} se ajusta por {method}, con los parámetros de su tabla. Cada falla suma ln f(t) a la log-verosimilitud, cada unidad que seguía funcionando ln S(t), cada falla encontrada en la primera revisión ln F(t) y cada una encontrada entre dos revisiones ln(F(b) − F(a)).";
    ldDetWeibull: "S(t) = exp(−(t/η)^β), so B10 = η(−ln 0.90)^(1/β) = {eta}·(0.105361)^(1/{beta}) = {b10}, and the hazard is (β/η)(t/η)^(β − 1).", "S(t) = exp(−(t/η)^β), así que B10 = η(−ln 0.90)^(1/β) = {eta}·(0.105361)^(1/{beta}) = {b10}, y la tasa de falla es (β/η)(t/η)^(β − 1).";
    ldDetIntervals: "The standard errors come from the observed information matrix and the delta method; intervals of quantities above 0 are normal on the logarithm, and those of S(t) on the scale of z = (y − μ)/σ, as common quality software gives them. They are approximate, and rough with few failures.", "Los errores estándar salen de la matriz de información observada y el método delta; los intervalos de cantidades mayores que 0 son normales en el logaritmo, y los de S(t) en la escala de z = (y − μ)/σ, como los da el software de calidad habitual. Son aproximados, y burdos con pocas fallas.";
    ldDetLs: "The line is the least-squares regression of the time (its logarithm, or its logarithm past the threshold) on the scores of the points, as common quality software's help gives it; it has no standard errors, so no intervals or tests. Maximum likelihood, the default, uses the units still running fully.", "La línea es la regresión de mínimos cuadrados del tiempo (su logaritmo, o el de lo que pasa del umbral) sobre los puntajes de los puntos, como la da la ayuda del software de calidad habitual; no tiene errores estándar, así que tampoco intervalos ni pruebas. La máxima verosimilitud, la opción predeterminada, usa por completo las unidades que seguían funcionando.";
    ldDetPositions: "The plot's points sit at {positions}, with each failure's rank adjusted for the units taken off before it (Johnson's adjustment); with looks, at Turnbull's estimate.", "Los puntos de la gráfica están en {positions}, con el rango de cada falla ajustado por las unidades retiradas antes (el ajuste de Johnson); con revisiones, en la estimación de Turnbull.";
    ldPos_median: "median ranks, (i − 0.3)/(n + 0.4)", "rangos medianos, (i − 0.3)/(n + 0.4)";
    ldPos_herdJohnson: "Herd and Johnson's positions, i/(n + 1)", "las posiciones de Herd y Johnson, i/(n + 1)";
    ldPos_modifiedKm: "the modified Kaplan-Meier positions, (i − 0.5)/n", "las posiciones modificadas de Kaplan-Meier, (i − 0.5)/n";
    ldPos_km: "Kaplan-Meier's positions, i/n", "las posiciones de Kaplan-Meier, i/n";
    ldDetGoodness: "The adjusted Anderson-Darling statistic measures how far the points lie from the fitted distribution, with weight on the tails, and the correlation how straight they are; both compare fits of the same data and have no p-value here. AIC = 2k − 2 ln L for k estimated parameters; lower is better.", "El estadístico de Anderson-Darling ajustado mide qué tan lejos quedan los puntos de la distribución ajustada, con peso en las colas, y la correlación qué tan derechos están; ambos comparan ajustes de los mismos datos y aquí no tienen valor p. AIC = 2k − 2 ln L para k parámetros estimados; menor es mejor.";
    ldDetFirst: "The likelihood of a threshold keeps rising toward the first failure and has no maximum there, so the threshold is set where the fit expects the first failure exactly when it came, with no standard error, and its AIC is not compared with the others'. Common quality software may set it another way.", "La verosimilitud de un umbral sigue subiendo hacia la primera falla y ahí no tiene máximo, así que el umbral se pone donde el ajuste espera la primera falla justo cuando ocurrió, sin error estándar, y su AIC no se compara con los demás. El software de calidad habitual puede ponerlo de otra manera.";
    ldDetThreshold: "The threshold λ is the time before which no unit can fail, estimated with the other parameters at the highest interior maximum of the likelihood; one below 0 says some units aged before the clock started. Just past it the share still running is hard to pin down, so on the graph its limits are drawn never rising with time.", "El umbral λ es el tiempo antes del cual ninguna unidad puede fallar, estimado con los demás parámetros en el máximo interior más alto de la verosimilitud; uno menor que 0 dice que algunas unidades envejecieron antes de arrancar el reloj. Justo después de él la proporción que sigue funcionando es difícil de precisar, así que en la gráfica sus límites se dibujan sin subir nunca con el tiempo.";
    ldDetTests: "The tests of equal parameters are Wald's chi-square on the samples' separate fits; the pairs' intervals are Bonferroni's, simultaneous for all {pairs} pairs.", "Las pruebas de parámetros iguales son la chi-cuadrada de Wald sobre los ajustes separados de las muestras; los intervalos de los pares son de Bonferroni, simultáneos para los {pairs} pares.";
    ldDetTestsOne: "The tests of equal parameters are Wald's chi-square on the samples' separate fits, and the pair's intervals normal ones.", "Las pruebas de parámetros iguales son la chi-cuadrada de Wald sobre los ajustes separados de las muestras, y los intervalos del par son normales.";
    ldDetPromise: "Weibayes: with the shape β held, η = (Σ tᵢ^β / m)^(1/β), and its lower bound takes m = χ²(confidence; 2r + 2)/2 for r failures, so −ln(1 − confidence) = {m} without any. The bound holds for a test stopped at set times and is exact without failures.", "Weibayes: con la forma β fija, η = (Σ tᵢ^β / m)^(1/β), y su límite inferior toma m = χ²(confianza; 2r + 2)/2 para r fallas, es decir −ln(1 − confianza) = {m} sin ninguna. El límite vale para una prueba detenida en tiempos fijados y es exacto sin fallas.";
    ldDetAssumed: "The shape or scale was held at {assumed}, so its uncertainty is in none of the intervals.", "La forma o escala se fijó en {assumed}, así que su incertidumbre no está en ninguno de los intervalos.";
    ldDetCompare: "Each distribution is fitted by {method} to the same units. {best} A difference in AIC under 2 is weak evidence; distributions with a threshold always fit at least as well as those without one, which AIC's penalty offsets only in part.", "Cada distribución se ajusta por {method} a las mismas unidades. {best} Una diferencia de AIC menor que 2 es evidencia débil; las distribuciones con umbral siempre ajustan al menos tan bien como las que no lo tienen, lo que el AIC compensa solo en parte.";
    ldDetByAic: "The closest is the one with the lowest AIC.", "La más cercana es la de menor AIC.";
    ldDetByCorrelation: "The closest is the one with the highest correlation of its probability plot.", "La más cercana es la de mayor correlación en su gráfica de probabilidad.";
    ldDetKm: "Kaplan and Meier's product-limit estimate, S(t) = Π(1 − dᵢ/nᵢ) over the failure times up to t, with Greenwood's standard errors and intervals S ± z·SE cut at 0 and 1, as common quality software gives them; a unit taken off at a failure's own time counts as running through it.", "La estimación producto-límite de Kaplan y Meier, S(t) = Π(1 − dᵢ/nᵢ) sobre los tiempos de falla hasta t, con los errores estándar de Greenwood e intervalos S ± z·EE cortados en 0 y 1, como los da el software de calidad habitual; una unidad retirada en el mismo tiempo de una falla cuenta como que la superó.";
    ldDetKmMean: "The mean is the area under the staircase; with units still running after the last failure it stops at that failure, so the true mean is larger.", "La media es el área bajo la escalera; con unidades que seguían funcionando después de la última falla se detiene en esa falla, así que la media verdadera es mayor.";
    ldDetActuarial: "The actuarial estimate: in each interval the chance of failing is d/(n − c/2), units taken off running counting as half at risk; the hazard is d over the interval's width times (n − c/2 − d/2), and the standard errors are Greenwood's.", "La estimación actuarial: en cada intervalo la probabilidad de fallar es d/(n − c/2), y las unidades retiradas funcionando cuentan como medio expuestas; la tasa de falla es d entre el ancho del intervalo por (n − c/2 − d/2), y los errores estándar son los de Greenwood.";
    ldDetTurnbull: "Turnbull's nonparametric maximum likelihood estimate for units seen only at looks: the chances of the innermost intervals that maximize the likelihood, with standard errors from its information matrix. Where in an interval the failures fell cannot be known.", "La estimación no paramétrica de máxima verosimilitud de Turnbull para unidades vistas solo en revisiones: las probabilidades de los intervalos más interiores que maximizan la verosimilitud, con errores estándar de su matriz de información. No se puede saber en qué punto de un intervalo cayeron las fallas.";
    ldDetRank: "The log-rank test compares each sample's failures with those expected at every failure time if all shared one life, each time counting alike; the Wilcoxon test (Gehan and Breslow's) weighs each time by the units at risk, so early differences count more. p = {logrank} and {wilcoxon}.", "La prueba log-rank compara las fallas de cada muestra con las esperadas en cada tiempo de falla si todas compartieran una sola vida, y cada tiempo cuenta igual; la prueba de Wilcoxon (la de Gehan y Breslow) pondera cada tiempo por las unidades expuestas, así que las diferencias tempranas cuentan más. p = {logrank} y {wilcoxon}.";
    ldDetWays: "Competing risks: a {family} distribution is fitted by {method} to each way to fail, with the units that failed otherwise taken as still running then. The unit's S(t) is the product of the ways' and its hazard their sum; the intervals follow from the fits by the delta method, the ways taken as independent, which these data cannot check.", "Riesgos en competencia: a cada forma de fallar se le ajusta una distribución {family} por {method}, y las unidades que fallaron de otra manera se toman como que seguían funcionando entonces. La S(t) de la unidad es el producto de las de las formas y su tasa de falla la suma; los intervalos salen de los ajustes por el método delta, con las formas tomadas como independientes, lo que estos datos no pueden comprobar.";
    ldDetStopTime: "Times of {time} or more count as still running at {time}, where the test stopped.", "Los tiempos de {time} o más cuentan como que seguían funcionando a {time}, donde se detuvo la prueba.";
    ldDetStopFailures: "Everything after failure {count} of each sample counts as still running at that failure's time, where the test stopped.", "Todo lo que sigue a la falla {count} de cada muestra cuenta como que seguía funcionando en el tiempo de esa falla, donde se detuvo la prueba.";
    ldDetStatus: "In {column}, {words} means still running.", "En {column}, {words} quiere decir que seguía funcionando.";
    ldDetSource: "References: Meeker and Escobar, Statistical Methods for Reliability Data (1998); Lawless, Statistical Models and Methods for Lifetime Data (2nd ed., 2003).", "Referencias: Meeker y Escobar, Statistical Methods for Reliability Data (1998); Lawless, Statistical Models and Methods for Lifetime Data (2.ª ed., 2003).";
    // Glossary.
    ldTermCensored: "Still running (censored)", "Seguía funcionando (censurada)";
    glossaryLdCensored: "A unit that had not failed when it was last seen: its life is only known to be longer than that.", "Una unidad que no había fallado la última vez que se vio: solo se sabe que su vida es más larga.";
    ldTermB10: "B10 life", "Vida B10";
    glossaryLdB10: "The time by which 10% of units have failed; also called L10.", "El tiempo al que ha fallado el 10% de las unidades; también se le llama L10.";
    ldTermHazard: "Hazard rate", "Tasa de falla";
    glossaryLdHazard: "How fast units that are still running fail at a given age, as a share per unit of time.", "Qué tan rápido fallan a cierta edad las unidades que siguen funcionando, como parte por unidad de tiempo.";
    ldTermShape: "Shape (Weibull)", "Forma (Weibull)";
    glossaryLdShape: "Above 1 the hazard rises with age (wear-out), at 1 it is constant, below 1 it falls (early failures).", "Mayor que 1, la tasa de falla sube con la edad (desgaste); en 1 es constante; menor que 1, baja (fallas tempranas).";
    ldTermScale: "Scale (Weibull)", "Escala (Weibull)";
    glossaryLdScale: "The characteristic life, by which 63.2% of units have failed whatever the shape.", "La vida característica, a la que ha fallado el 63.2% de las unidades sea cual sea la forma.";
    ldTermAic: "AIC", "AIC";
    glossaryLdAic: "Akaike's criterion: how well a distribution fits, less a penalty for each parameter it estimates; lower is better.", "El criterio de Akaike: qué tan bien ajusta una distribución, con un castigo por cada parámetro que estima; menor es mejor.";
    ldTermKm: "Kaplan-Meier estimate", "Estimación de Kaplan-Meier";
    glossaryLdKm: "The share still running at each time from the data alone, counting units taken off while running for as long as they were watched.", "La parte que sigue funcionando a cada tiempo solo con los datos, contando las unidades retiradas mientras funcionaban por el tiempo que se vigilaron.";
    ldTermRank: "Log-rank test", "Prueba log-rank";
    glossaryLdRank: "A test of whether samples share one life, from the failures each had against those expected.", "Una prueba de si las muestras comparten una misma vida, a partir de las fallas que tuvo cada una contra las esperadas.";
    ldTermRisks: "Competing risks", "Riesgos en competencia";
    glossaryLdRisks: "Several ways to fail, of which only the first to strike is seen; each is fitted as if the others only stopped the watching.", "Varias formas de fallar, de las que solo se ve la primera que ocurre; cada una se ajusta como si las demás solo interrumpieran la vigilancia.";
}

/// A family's name in the dialog.
pub fn family_words(id: &str) -> Localized {
    let key = format!("ldFam_{}", id.trim_end_matches("-extreme"));
    WORDS.iter().find(|(name, _)| *name == key).map_or(ldFam_weibull, |(_, text)| *text)
}

/// A distribution's name.
pub fn family_name(id: &str) -> Value {
    p(&format!("ldFam_{}", id.trim_end_matches("-extreme")))
}

/// A distribution's name in In plain words, where a threshold is a start without failures.
fn plain_family(id: &str) -> Value {
    if matches!(id, "weibull3" | "lognormal3" | "exponential2" | "loglogistic3") { p(&format!("plainLdFam_{id}")) } else { family_name(id) }
}

/// Whether a fit puts its first failures before time 0 though half its units outlast it, as a
/// normal curve can and no unit does.
fn below(fit: &Value) -> bool {
    fit["b10"]["estimate"].as_f64().is_some_and(|v| v < 0.0) && fit["median"]["estimate"].as_f64().is_some_and(|v| v > 0.0)
}

/// Why there is no fit, from the engine's code.
pub fn why(code: &str) -> Value {
    p(match code {
        "no-failures" => "ldWhy_noFailures",
        "only-left" => "ldWhy_onlyLeft",
        "one-time" => "ldWhy_oneTime",
        "no-trend" => "ldWhy_noTrend",
        "nonpositive" => "ldWhy_nonpositive",
        "threshold-runs-off" | "threshold-unbounded" => "ldWhy_threshold",
        _ => "ldWhy_other",
    })
}

fn word(text: &str) -> Value {
    m("testText", &[("text", json!(text))])
}

/// What the story and the readings share of a result.
struct Told<'a> {
    meta: &'a Value,
    value: &'a Value,
    samples: Vec<&'a Value>,
    /// The samples' names, one empty when there is only one sample.
    names: Vec<String>,
    level: f64,
}

/// A time in a sentence of In plain words: whole from 100 on, four digits below.
fn t(value: &Value) -> Value {
    let at = value.as_f64().unwrap_or(f64::NAN);
    num(if (100.0..1e12).contains(&at.abs()) { "fixed0" } else { "sig4" }, at)
}

/// A time a test promises at the least, never rounded up.
fn least(value: &Value) -> Value {
    let at = value.as_f64().unwrap_or(f64::NAN);
    if (100.0..1e12).contains(&at) { num("fixed0", at.floor()) } else { num("sig4", at) }
}

/// A time in a reading, to four digits.
fn t4(value: &Value) -> Value {
    num("sig4", value.as_f64().unwrap_or(f64::NAN))
}

/// A share as units of every 100.
fn hundred(value: &Value) -> Value {
    let share = 100.0 * value.as_f64().unwrap_or(f64::NAN);
    num(if (1.0..=99.0).contains(&share) || share == 0.0 || share == 100.0 { "fixed0" } else { "sig3" }, share)
}

fn count(value: f64) -> Value {
    num("count", value)
}

/// The units a sample has, those that failed by any kind of record, and those still running.
pub fn units(sample: &Value) -> (f64, f64, f64) {
    let of = |key: &str| sample["counts"][key].as_f64().unwrap_or(0.0);
    (of("units"), of("units") - of("running"), of("running"))
}

fn parameter<'a>(fit: &'a Value, name: &str) -> Option<&'a Value> {
    fit["parameters"].as_array()?.iter().find(|p| p["name"] == json!(name))
}

/// Whether a Weibull's hazard rises, falls or might be constant, by its shape's interval.
fn wear(fit: &Value) -> Option<(f64, f64, f64, std::cmp::Ordering)> {
    let family = fit["family"].as_str()?;
    let shape = parameter(fit, "shape").filter(|s| family.starts_with("weibull") && s["fixed"] != json!(true))?;
    let (at, lower, upper) = (shape["estimate"].as_f64()?, shape["lower"].as_f64()?, shape["upper"].as_f64()?);
    use std::cmp::Ordering::{Equal, Greater, Less};
    Some((
        at,
        lower,
        upper,
        if lower > 1.0 {
            Greater
        } else if upper < 1.0 {
            Less
        } else {
            Equal
        },
    ))
}

impl<'a> Told<'a> {
    fn new(meta: &'a Value, value: &'a Value) -> Told<'a> {
        let samples: Vec<&Value> = value["samples"].as_array().map(|s| s.iter().collect()).unwrap_or_default();
        let named = meta["samples"].as_array().cloned().unwrap_or_default();
        let names = (0..samples.len()).map(|i| named.get(i).and_then(Value::as_str).unwrap_or("").to_owned()).collect();
        Told { meta, value, samples, names, level: value["confidence"].as_f64().unwrap_or(0.95) }
    }

    fn several(&self) -> bool {
        self.samples.len() > 1
    }

    fn time_name(&self) -> Value {
        word(self.meta["name"].as_str().unwrap_or(""))
    }

    /// A sentence of a sample, with its name in front when there are several.
    fn of(&self, i: usize, text: Value) -> Value {
        if self.several() { m("plainLdOf", &[("sample", word(&self.names[i])), ("text", text)]) } else { text }
    }

    /// The key of a reading, for one sample or for each of several.
    fn reading(&self, i: usize, key: &str, mut values: Vec<(&str, Value)>) -> Value {
        if self.several() {
            values.push(("sample", word(&self.names[i])));
            m(&format!("{key}Of"), &values)
        } else {
            m(key, &values)
        }
    }

    fn method(&self) -> Value {
        p(if self.meta["method"] == json!("ls") { "ldLs" } else { "ldMl" })
    }

    fn range(&self) -> Value {
        m("plainLdRange", &[("share", share(self.level))])
    }

    fn few(&self) -> Option<Value> {
        let least = self.samples.iter().map(|s| units(s).1).filter(|f| *f > 0.0).fold(f64::INFINITY, f64::min);
        (least < 10.0).then(|| m("plainLdFew", &[("failed", count(least))]))
    }

    /// What was asked and what was seen.
    fn opening(&self, question: Value) -> Value {
        let mut said = vec![question];
        if let [sample] = self.samples[..] {
            let (units, failed, running) = units(sample);
            let values = [("units", count(units)), ("failed", count(failed)), ("running", count(running))];
            said.push(match (failed, running) {
                (0.0, _) => m("plainLdNoFailure", &values[..1]),
                (_, 0.0) => m("plainLdAll", &values[..1]),
                (_, 1.0) => m("plainLdOne", &values[..2]),
                _ => m("plainLdSome", &values),
            });
        } else {
            said.push(m("plainLdSeveral", &[("samples", list(self.names.iter().map(|name| word(name)).collect()))]));
        }
        if self.samples.iter().any(|s| s["counts"]["left"].as_f64().unwrap_or(0.0) + s["counts"]["between"].as_f64().unwrap_or(0.0) > 0.0) {
            said.push(p("plainLdLooks"));
        }
        join(said)
    }

    /// Whether the samples differ, by a p-value.
    fn verdict(&self, p_value: f64) -> Value {
        let alpha = alpha_of(self.level);
        m(if p_value < alpha { "plainLdDiffer" } else { "plainLdSame" }, &[("chance", chance(p_value)), ("cutoff", cutoff(alpha))])
    }

    fn differ_reading(&self, p_value: f64) -> Value {
        let alpha = alpha_of(self.level);
        m(if p_value < alpha { "ldReadDiffer" } else { "ldReadAlike" }, &[("alpha", num("number", alpha)), ("p", p_shown(p_value))])
    }

    /// How far apart two samples' typical lives are, by the message for a ratio or for a gap.
    fn pair(&self, times: &str, gap: &str) -> Option<Value> {
        let [pair] = self.value["comparisons"].as_array()?.as_slice() else { return None };
        let name = |key: &str| word(self.names.get(pair[key].as_u64().unwrap_or(0) as usize).map_or("", String::as_str));
        let log =
            !["smallest-extreme", "largest-extreme", "normal", "logistic"].contains(&self.meta["distribution"].as_str().unwrap_or(""));
        let of = |key: &str| num("sig3", pair["median"][key].as_f64().unwrap_or(f64::NAN));
        let values = [
            ("a", name("a")),
            ("b", name("b")),
            (if log { "ratio" } else { "gap" }, of("estimate")),
            ("lower", of("lower")),
            ("upper", of("upper")),
        ];
        Some(m(if log { times } else { gap }, &values))
    }

    fn test(&self, names: &[&str]) -> Option<f64> {
        let tests = self.value["tests"].as_array()?;
        names.iter().find_map(|name| tests.iter().find(|t| t["test"] == json!(name)))?["p"].as_f64()
    }

    /// How the times were read: where the test stopped and which word means still running.
    fn reading_rules(&self) -> Vec<Value> {
        let mut out = Vec::new();
        let words: Vec<Value> = self.meta["running"].as_array().into_iter().flatten().filter_map(Value::as_str).map(word).collect();
        if let Some(column) = self.meta["status"].as_str().filter(|_| !words.is_empty()) {
            out.push(m("ldDetStatus", &[("column", word(column)), ("words", list(words))]));
        }
        if let Some(time) = self.meta["stopTime"].as_f64() {
            out.push(m("ldDetStopTime", &[("time", num("number", time))]));
        }
        if let Some(at) = self.meta["stopFailures"].as_f64() {
            out.push(m("ldDetStopFailures", &[("count", count(at))]));
        }
        out
    }

    fn positions(&self) -> Value {
        let at = p(match self.meta["positions"].as_str() {
            Some("herd-johnson") => "ldPos_herdJohnson",
            Some("modified-km") => "ldPos_modifiedKm",
            Some("km") => "ldPos_km",
            _ => "ldPos_median",
        });
        m("ldDetPositions", &[("positions", at)])
    }
}

/// The stretch between two looks, or the row of a life table, in which half of a sample had
/// failed; None when fewer than half had by the last one.
fn middle(sample: &Value) -> Option<&Value> {
    // Each holds the share still running at its end.
    let left = |v: &Value| v["survival"].as_f64().or(v["survival"]["estimate"].as_f64()).unwrap_or(1.0);
    let stretch = sample["masses"].as_array().or(sample["table"].as_array())?.iter().find(|v| left(v) <= 0.5 + 1e-9)?;
    stretch["end"].is_number().then_some(stretch)
}

/// The longest time a sample was watched, from its staircase.
fn last_seen(sample: &Value) -> f64 {
    let of = |key: &str| sample["steps"][key].as_array().and_then(|v| v.last()).and_then(Value::as_f64).unwrap_or(f64::NEG_INFINITY);
    of("time").max(of("running"))
}

// ---- One distribution ---------------------------------------------------------------------------

fn fit_plain(told: &Told) -> Vec<Value> {
    let mut out = vec![told.opening(m("plainLdQuestion", &[("name", told.time_name())]))];
    let constant = told.meta["distribution"].as_str().is_some_and(|d| d.starts_with("exponential"));
    let mut fitted = false;
    let mut promised = false;
    let mut ranged = false;
    for (i, sample) in told.samples.iter().enumerate() {
        let (all, failed, _) = units(sample);
        let mut said = Vec::new();
        if told.several() {
            said.push(m(
                if failed == 1.0 { "plainLdCountOne" } else { "plainLdCount" },
                &[("failed", count(failed)), ("units", count(all))],
            ));
        }
        let fit = &sample["fit"];
        if fit.is_object() {
            fitted = true;
            if below(fit) {
                said.push(m("plainLdBelow", &[("median", t(&fit["median"]["estimate"]))]));
            } else {
                said.push(m("plainLdLife", &[("b10", t(&fit["b10"]["estimate"])), ("median", t(&fit["median"]["estimate"]))]));
                if let Some(lower) = fit["b10"]["lower"].as_f64() {
                    ranged = true;
                    let upper = ("upper", t(&fit["b10"]["upper"]));
                    let from_zero = lower < 0.0 && fit["b10"]["estimate"].as_f64().is_some_and(|b10| b10 >= 0.0);
                    said.push(match from_zero {
                        true => m("plainLdB10UpTo", &[upper]),
                        false => m("plainLdB10Range", &[("lower", t(&fit["b10"]["lower"])), upper]),
                    });
                }
            }
            let last = last_seen(sample);
            if fit["median"]["estimate"].as_f64().is_some_and(|median| median > last) {
                said.push(m("plainLdBeyond", &[("last", t(&json!(last)))]));
            }
            use std::cmp::Ordering::{Equal, Greater, Less};
            match wear(fit) {
                Some((.., Greater)) => said.push(p("plainLdWear")),
                Some((.., Less)) => said.push(p("plainLdEarly")),
                Some((.., Equal)) => said.push(p("plainLdRandom")),
                None => {}
            }
            for row in fit["survival"].as_array().into_iter().flatten().take(3) {
                let s = &row["survival"];
                let mut values =
                    vec![("time", num("number", row["time"].as_f64().unwrap_or(f64::NAN))), ("alive", hundred(&s["estimate"]))];
                if s["lower"].is_number() {
                    values.extend([("lower", hundred(&s["lower"])), ("upper", hundred(&s["upper"]))]);
                    said.push(m("plainLdAt", &values));
                } else {
                    said.push(m("plainLdAtOnly", &values));
                }
            }
        } else if sample["promise"].is_object() {
            promised = true;
            let promise = &sample["promise"];
            said.push(m("plainLdPromise", &[("b10", least(&promise["b10"])), ("share", share(told.level))]));
            for row in promise["survival"].as_array().into_iter().flatten().take(3) {
                let time = num("number", row["time"].as_f64().unwrap_or(f64::NAN));
                let alive = row["least"].as_f64().map_or(f64::NAN, |s| if s >= 0.01 { (100.0 * s).floor() / 100.0 } else { s });
                said.push(m("plainLdPromiseTime", &[("time", time), ("alive", hundred(&json!(alive)))]));
            }
        } else {
            said.push(m("plainLdNoCurve", &[("why", why(sample["refused"].as_str().unwrap_or("")))]));
        }
        out.push(told.of(i, join(said)));
    }
    let mut close = Vec::new();
    if ranged {
        close.push(told.range());
    }
    if fitted && !ranged {
        close.push(p("plainLdNoRange"));
    }
    if let Some(p_value) = told.test(&["both", "location"]) {
        close.push(told.verdict(p_value));
        close.extend(told.pair("plainLdTimes", "plainLdGap"));
    }
    if !close.is_empty() {
        out.push(join(close));
    }
    let mut next = Vec::new();
    if constant && fitted {
        next.push(p("plainLdConstant"));
    }
    if let Some(assumed) = told.meta["assumed"].as_f64() {
        next.push(m("plainLdAssumed", &[("assumed", num("number", assumed))]));
    }
    next.extend(told.few());
    if promised {
        next.push(p("plainLdPromiseNext"));
    }
    if fitted {
        next.push(p("plainLdLook"));
    }
    out.push(join(next));
    out
}

fn fit_details(told: &Told) -> Vec<Value> {
    let least = told.meta["method"] == json!("ls");
    let id = told.meta["distribution"].as_str().unwrap_or("");
    let mut out = Vec::new();
    let fits: Vec<&Value> = told.samples.iter().map(|s| &s["fit"]).filter(|f| f.is_object()).collect();
    if let Some(fit) = fits.first() {
        let mut said = vec![m("ldDetFit", &[("family", family_name(id)), ("method", told.method())])];
        if let (true, Some(beta), Some(eta)) = (id == "weibull", parameter(fit, "shape"), parameter(fit, "scale")) {
            let of = |v: &Value| num("sig6", v["estimate"].as_f64().unwrap_or(f64::NAN));
            said.push(m("ldDetWeibull", &[("eta", of(eta)), ("beta", of(beta)), ("b10", of(&fit["b10"]))]));
        }
        if least {
            said.push(p("ldDetLs"));
        } else {
            said.push(p("ldDetIntervals"));
        }
        out.push(join(said));
        let threshold = |kind: &str| fits.iter().any(|f| f["threshold"] == json!(kind));
        let mut said = Vec::new();
        if threshold("estimated") {
            said.push(p("ldDetThreshold"));
        }
        if threshold("first-failure") {
            said.push(p("ldDetFirst"));
        }
        if !said.is_empty() {
            out.push(join(said));
        }
        out.push(join(vec![told.positions(), p("ldDetGoodness")]));
    }
    let mut said = Vec::new();
    if let Some(assumed) = told.meta["assumed"].as_f64().filter(|_| !fits.is_empty()) {
        said.push(m("ldDetAssumed", &[("assumed", num("number", assumed))]));
    }
    if told.samples.iter().any(|s| s["promise"].is_object()) {
        said.push(m("ldDetPromise", &[("m", num("sig6", -(1.0 - told.level).ln()))]));
    }
    if !said.is_empty() {
        out.push(join(said));
    }
    match told.value["comparisons"].as_array().map_or(0, Vec::len) {
        0 => {}
        1 => out.push(p("ldDetTestsOne")),
        pairs => out.push(m("ldDetTests", &[("pairs", count(pairs as f64))])),
    }
    out
}

fn fit_readings(told: &Told) -> Vec<Value> {
    let mut out = Vec::new();
    let id = told.meta["distribution"].as_str().unwrap_or("");
    for (i, sample) in told.samples.iter().enumerate() {
        let (_, failed, running) = units(sample);
        let fit = &sample["fit"];
        if fit.is_object() {
            let values =
                vec![("family", family_name(id)), ("method", told.method()), ("failed", count(failed)), ("running", count(running))];
            out.push(told.reading(i, "ldReadFit", values));
            let mut values = vec![("b10", t4(&fit["b10"]["estimate"])), ("median", t4(&fit["median"]["estimate"]))];
            if fit["b10"]["lower"].is_number() {
                values.extend([("lower", t4(&fit["b10"]["lower"])), ("upper", t4(&fit["b10"]["upper"]))]);
                out.push(m("ldReadLife", &values));
            } else {
                out.push(m("ldReadLifeOnly", &values));
            }
            if let Some((shape, lower, upper, way)) = wear(fit) {
                let verdict = p(match way {
                    std::cmp::Ordering::Greater => "ldShapeUp",
                    std::cmp::Ordering::Less => "ldShapeDown",
                    std::cmp::Ordering::Equal => "ldShapeFlat",
                });
                let of = |v: f64| num("sig4", v);
                out.push(m("ldReadShape", &[("shape", of(shape)), ("lower", of(lower)), ("upper", of(upper)), ("verdict", verdict)]));
            }
        } else if sample["promise"].is_object() {
            let values = vec![("level", num("percent", told.level)), ("b10", t4(&sample["promise"]["b10"]))];
            out.push(told.reading(i, "ldReadPromise", values));
        } else {
            out.push(m("ldReadRefused", &[("sample", word(&told.names[i])), ("why", why(sample["refused"].as_str().unwrap_or("")))]));
        }
    }
    if let Some(p_value) = told.test(&["both", "location"]) {
        out.push(told.differ_reading(p_value));
        out.extend(told.pair("ldReadTimes", "ldReadGap"));
    }
    out
}

// ---- Several distributions ----------------------------------------------------------------------

fn fitted_rows(sample: &Value) -> Vec<&Value> {
    sample["fits"].as_array().into_iter().flatten().filter(|f| f["b10"].is_object()).collect()
}

fn best(sample: &Value) -> Option<&Value> {
    sample["fits"].get(sample["best"].as_u64()? as usize)
}

fn compare_plain(told: &Told) -> Vec<Value> {
    let tried = told.samples.first().and_then(|s| s["fits"].as_array()).map_or(0, Vec::len);
    let mut question = vec![m("plainLdCompareQuestion", &[("count", count(tried as f64))])];
    let starts = |f: &Value| ["weibull3", "lognormal3", "exponential2", "loglogistic3"].contains(&f["family"].as_str().unwrap_or(""));
    if told.samples.first().and_then(|s| s["fits"].as_array()).is_some_and(|fits| fits.iter().any(starts)) {
        question.push(p("plainLdCompareStart"));
    }
    let mut out = vec![told.opening(join(question))];
    for (i, sample) in told.samples.iter().enumerate() {
        let mut said = Vec::new();
        if let Some(closest) = best(sample) {
            let name = plain_family(closest["family"].as_str().unwrap_or(""));
            // Within 2 of the lowest AIC, or 0.005 of the highest correlation.
            let near: Vec<Value> = fitted_rows(sample)
                .into_iter()
                .filter(|f| f["family"] != closest["family"] && f["threshold"] != json!("first-failure"))
                .filter(|f| match (f["aic"].as_f64(), closest["aic"].as_f64()) {
                    (Some(a), Some(b)) => a - b < 2.0,
                    _ => closest["correlation"].as_f64().zip(f["correlation"].as_f64()).is_some_and(|(a, b)| a - b < 0.005),
                })
                .map(|f| plain_family(f["family"].as_str().unwrap_or("")))
                .collect();
            if near.is_empty() {
                said.push(m("plainLdCompareBest", &[("family", name)]));
            } else {
                said.push(m("plainLdCompareNear", &[("family", name), ("near", list(near))]));
            }
            let b10: Vec<f64> = fitted_rows(sample).iter().filter_map(|f| f["b10"]["estimate"].as_f64()).collect();
            if b10.len() > 1 {
                let (low, high) = b10.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
                let (at, high_said) = (("b10", t(&closest["b10"]["estimate"])), ("high", t(&json!(high))));
                if low < 0.0 && closest["b10"]["estimate"].as_f64().is_some_and(|v| v >= 0.0) {
                    said.push(m("plainLdCompareBelow", &[at, high_said]));
                } else if !below(closest) {
                    said.push(m("plainLdCompareWhat", &[at, ("low", t(&json!(low))), high_said]));
                }
            }
        } else {
            said.push(p("plainLdCompareNone"));
        }
        let refused: Vec<Value> = sample["fits"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["refused"].is_string())
            .map(|f| plain_family(f["family"].as_str().unwrap_or("")))
            .collect();
        if !refused.is_empty() {
            said.push(m("plainLdCompareRefused", &[("families", list(refused))]));
        }
        out.push(told.of(i, join(said)));
    }
    let mut next: Vec<Value> = told.few().into_iter().collect();
    next.push(p("plainLdCompareNext"));
    out.push(join(next));
    out
}

fn compare_details(told: &Told) -> Vec<Value> {
    let least = told.meta["method"] == json!("ls");
    let by = p(if least { "ldDetByCorrelation" } else { "ldDetByAic" });
    let mut out = vec![m("ldDetCompare", &[("method", told.method()), ("best", by)])];
    if told.samples.iter().flat_map(|s| fitted_rows(s)).any(|f| f["threshold"] == json!("first-failure")) {
        out.push(p("ldDetFirst"));
    }
    out.push(join(vec![told.positions(), p("ldDetGoodness")]));
    out.push(p(if least { "ldDetLs" } else { "ldDetIntervals" }));
    out
}

fn compare_readings(told: &Told) -> Vec<Value> {
    let said = |(i, sample): (usize, &&Value)| {
        let closest = best(sample)?;
        let measure = match closest["aic"].as_f64() {
            Some(aic) => m("ldByAic", &[("value", num("sig6", aic))]),
            None => m("ldByCorrelation", &[("value", num("fixed4", closest["correlation"].as_f64().unwrap_or(f64::NAN)))]),
        };
        Some(told.reading(i, "ldReadBest", vec![("family", family_name(closest["family"].as_str().unwrap_or(""))), ("measure", measure)]))
    };
    told.samples.iter().enumerate().filter_map(said).collect()
}

// ---- Without a distribution ---------------------------------------------------------------------

fn survival_plain(told: &Told) -> Vec<Value> {
    let mut out = vec![told.opening(m("plainLdSurvivalQuestion", &[("name", told.time_name())]))];
    let (mut stairs, mut looks) = (false, false);
    for (i, sample) in told.samples.iter().enumerate() {
        let mut said = Vec::new();
        if told.several() {
            let (all, failed, _) = units(sample);
            said.push(m(
                if failed == 1.0 { "plainLdCountOne" } else { "plainLdCount" },
                &[("failed", count(failed)), ("units", count(all))],
            ));
        }
        if let Some(steps) = sample["steps"].as_array() {
            stairs = true;
            match steps.last() {
                None => said.push(p("plainLdNoSteps")),
                Some(last) => {
                    said.push(if sample["median"].is_number() {
                        m("plainLdHalf", &[("median", t(&sample["median"])), ("q1", t(&sample["q1"]))])
                    } else if sample["q1"].is_number() {
                        m("plainLdNoHalf", &[("q1", t(&sample["q1"]))])
                    } else {
                        p("plainLdNoQuarter")
                    });
                    said.push(if last["survival"].as_f64() == Some(0.0) {
                        m("plainLdLastNone", &[("time", t(&last["time"]))])
                    } else {
                        m("plainLdLast", &[("time", t(&last["time"])), ("alive", hundred(&last["survival"]))])
                    });
                }
            }
        } else if let Some(row) = sample["table"].as_array().and_then(|rows| rows.iter().rev().find(|r| r["end"].is_number())) {
            if let Some(half) = middle(sample) {
                said.push(m("plainLdMiddle", &[("start", t(&half["start"])), ("end", t(&half["end"]))]));
            }
            said.push(m("plainLdTableLast", &[("time", t(&row["end"])), ("alive", hundred(&row["survival"]["estimate"]))]));
        } else if let Some(masses) = sample["masses"].as_array()
            && let Some(most) =
                masses.iter().max_by(|a, b| a["chance"].as_f64().unwrap_or(0.0).total_cmp(&b["chance"].as_f64().unwrap_or(0.0)))
        {
            looks = true;
            said.push(match middle(sample) {
                Some(half) if half["start"].is_number() => m("plainLdMiddle", &[("start", t(&half["start"])), ("end", t(&half["end"]))]),
                Some(half) => m("plainLdMiddleBefore", &[("end", t(&half["end"]))]),
                None => p("plainLdNoMiddle"),
            });
            let values = [("start", t(&most["start"])), ("end", t(&most["end"])), ("share", hundred(&most["chance"]))];
            said.push(match (most["start"].is_number(), most["end"].is_number()) {
                (true, true) => m("plainLdMost", &values),
                (false, _) => m("plainLdMostBefore", &values[1..]),
                (_, false) => m("plainLdMostAfter", &[values[0].clone(), values[2].clone()]),
            });
        }
        out.push(told.of(i, join(said)));
    }
    if let Some(p_value) = told.test(&["log-rank"]) {
        let mut said = vec![told.verdict(p_value)];
        let test = &told.value["tests"][0];
        let of = |key: &str| -> Vec<f64> { test[key].as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
        let (observed, expected) = (of("observed"), of("expected"));
        if p_value < alpha_of(told.level)
            && observed.len() == told.names.len()
            && expected.len() == observed.len()
            && let Some(k) = (0..observed.len())
                .filter(|k| expected[*k] > 0.0)
                .min_by(|a, b| (observed[*a] / expected[*a]).total_cmp(&(observed[*b] / expected[*b])))
        {
            said.push(m(
                "plainLdFewer",
                &[
                    ("sample", word(&told.names[k])),
                    ("observed", count(observed[k])),
                    ("expected", num(if expected[k] < 10.0 { "sig2" } else { "fixed0" }, expected[k])),
                ],
            ));
        }
        out.push(join(said));
    }
    let mut next: Vec<Value> = told.few().into_iter().collect();
    if stairs {
        next.push(p("plainLdStepsNext"));
    } else if looks || told.samples.iter().any(|s| s["table"].is_array()) {
        next.push(p(if looks { "plainLdLooksNext" } else { "plainLdTableNext" }));
    }
    if !next.is_empty() {
        out.push(join(next));
    }
    out
}

fn survival_details(told: &Told) -> Vec<Value> {
    let mut out = Vec::new();
    if told.samples.iter().any(|s| s["table"].is_array()) {
        out.push(p("ldDetActuarial"));
    }
    if told.samples.iter().any(|s| s["steps"].is_array()) {
        let mut said = vec![p("ldDetKm")];
        if told.samples.iter().any(|s| s["mean"]["limited"].is_number()) {
            said.push(p("ldDetKmMean"));
        }
        out.push(join(said));
    }
    if told.samples.iter().any(|s| s["masses"].is_array()) {
        out.push(p("ldDetTurnbull"));
    }
    if let (Some(a), Some(b)) = (told.test(&["log-rank"]), told.test(&["wilcoxon"])) {
        out.push(m("ldDetRank", &[("logrank", p_shown(a)), ("wilcoxon", p_shown(b))]));
    }
    out
}

fn survival_readings(told: &Told) -> Vec<Value> {
    let mut out: Vec<Value> = told
        .samples
        .iter()
        .enumerate()
        .map(|(i, sample)| {
            if sample["median"].is_number() {
                told.reading(i, "ldReadHalf", vec![("median", t4(&sample["median"]))])
            } else if let Some(stretch) = middle(sample) {
                let start = if stretch["start"].is_number() { t4(&stretch["start"]) } else { count(0.0) };
                told.reading(i, "ldReadBetween", vec![("start", start), ("end", t4(&stretch["end"]))])
            } else {
                told.reading(i, "ldReadNoHalf", Vec::new())
            }
        })
        .collect();
    if let Some(p_value) = told.test(&["log-rank"]) {
        out.push(told.differ_reading(p_value));
    }
    out
}

// ---- Several ways to fail -----------------------------------------------------------------------

fn way(told: &Told, entry: &Value) -> Value {
    word(entry["mode"].as_u64().and_then(|k| told.meta["modes"][k as usize].as_str()).unwrap_or(""))
}

fn modes_plain(told: &Told) -> Vec<Value> {
    let mut out = vec![m("plainLdWaysQuestion", &[("name", told.time_name())])];
    for (i, sample) in told.samples.iter().enumerate() {
        let (all, failed, _) = units(sample);
        let mut ways: Vec<&Value> =
            sample["modes"].as_array().into_iter().flatten().filter(|w| w["failed"].as_f64().unwrap_or(0.0) > 0.0).collect();
        ways.sort_by(|a, b| b["failed"].as_f64().unwrap_or(0.0).total_cmp(&a["failed"].as_f64().unwrap_or(0.0)));
        let told_ways: Vec<Value> = ways
            .iter()
            .map(|w| match w["failed"].as_f64() {
                Some(1.0) => m("plainLdWayOnce", &[("mode", way(told, w))]),
                n => m("plainLdWayCount", &[("mode", way(told, w)), ("count", count(n.unwrap_or(0.0)))]),
            })
            .collect();
        let mut said = Vec::new();
        if told_ways.is_empty() {
            said.push(m("plainLdNoFailure", &[("units", count(all))]));
        } else {
            said.push(m("plainLdWaysSeen", &[("failed", count(failed)), ("units", count(all)), ("ways", list(told_ways))]));
        }
        let system = &sample["system"];
        if system.is_object() {
            said.push(m("plainLdWaysAll", &[("b10", t(&system["b10"]["estimate"])), ("median", t(&system["median"]["estimate"]))]));
            let without: Vec<&Value> = sample["without"].as_array().into_iter().flatten().collect();
            let gains = |key: &str| {
                let most = |a: &&&Value, b: &&&Value| {
                    a[key]["estimate"].as_f64().unwrap_or(0.0).total_cmp(&b[key]["estimate"].as_f64().unwrap_or(0.0))
                };
                without.iter().max_by(most).copied()
            };
            if let (Some(early), Some(half)) = (gains("b10"), gains("median")) {
                let b10 = t(&early["b10"]["estimate"]);
                if early["mode"] == half["mode"] {
                    said.push(m(
                        "plainLdWaysBoth",
                        &[("mode", way(told, early)), ("b10", b10), ("median", t(&half["median"]["estimate"]))],
                    ));
                } else {
                    said.push(m("plainLdWaysEarly", &[("mode", way(told, early)), ("b10", b10)]));
                    said.push(m("plainLdWaysHalf", &[("mode", way(told, half)), ("median", t(&half["median"]["estimate"]))]));
                }
            }
        } else if failed > 0.0 {
            said.push(m("plainLdWaysNone", &[("why", why(sample["refused"].as_str().unwrap_or("")))]));
        }
        out.push(told.of(i, join(said)));
    }
    let mut next = Vec::new();
    let least = told
        .samples
        .iter()
        .flat_map(|s| s["modes"].as_array().into_iter().flatten())
        .filter_map(|w| w["failed"].as_f64())
        .filter(|f| *f > 0.0)
        .fold(f64::INFINITY, f64::min);
    if least < 10.0 {
        next.push(m("plainLdFew", &[("failed", count(least))]));
    }
    next.push(p("plainLdWaysNext"));
    out.push(join(next));
    out
}

fn modes_details(told: &Told) -> Vec<Value> {
    let family = family_name(told.meta["distribution"].as_str().unwrap_or(""));
    vec![
        m("ldDetWays", &[("family", family), ("method", told.method())]),
        p(if told.meta["method"] == json!("ls") { "ldDetLs" } else { "ldDetIntervals" }),
        join(vec![told.positions(), p("ldDetGoodness")]),
    ]
}

fn modes_readings(told: &Told) -> Vec<Value> {
    let family = || family_name(told.meta["distribution"].as_str().unwrap_or(""));
    told.samples
        .iter()
        .enumerate()
        .filter(|(_, sample)| sample["system"].is_object())
        .map(|(i, sample)| {
            let ways = sample["modes"].as_array().into_iter().flatten().filter(|w| w["fit"].is_object()).count();
            let system = &sample["system"];
            told.reading(
                i,
                "ldReadWays",
                vec![
                    ("count", count(ways as f64)),
                    ("family", family()),
                    ("b10", t4(&system["b10"]["estimate"])),
                    ("median", t4(&system["median"]["estimate"])),
                ],
            )
        })
        .collect()
}

// ---- The whole ----------------------------------------------------------------------------------

/// The readings under the tables.
pub fn life_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let told = Told::new(meta, value);
    match value["analysis"].as_str() {
        Some("compare") => compare_readings(&told),
        Some("survival") => survival_readings(&told),
        Some("modes") => modes_readings(&told),
        _ => fit_readings(&told),
    }
}

/// In plain words and The details.
pub fn life_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let told = Told::new(meta, value);
    let (plain, mut details) = match value["analysis"].as_str() {
        Some("compare") => (compare_plain(&told), compare_details(&told)),
        Some("survival") => (survival_plain(&told), survival_details(&told)),
        Some("modes") => (modes_plain(&told), modes_details(&told)),
        _ => (fit_plain(&told), fit_details(&told)),
    };
    let rules = told.reading_rules();
    if !rules.is_empty() {
        details.push(join(rules));
    }
    details.push(p("ldDetSource"));
    (plain, details)
}
