//! The words of Stat › Reliability/Survival › Test plans (P11): its tables and readings, and In
//! plain words and The details of a demonstration, an estimation or an accelerated test plan. The
//! reader (`scripts/test_plans.rs`) writes them into the saved result.

use serde_json::Value;

use super::{join, list, m, num, p, share};

/// How many rows of the table plain words tell; the table gives the rest.
const TOLD: usize = 4;

words! {
    // The tables.
    lpDemoCaption: "Demonstration test plan", "Plan de prueba de demostración";
    lpEstCaption: "Estimation test plan", "Plan de prueba de estimación";
    lpAccCaption: "Accelerated life test plan", "Plan de prueba de vida acelerada";
    lpFailures: "Failures allowed", "Fallas permitidas";
    lpSize: "Sample size", "Tamaño de muestra";
    lpTime: "Test time", "Tiempo de prueba";
    lpConfidence: "Confidence reached (%)", "Confianza alcanzada (%)";
    lpBetterRatio: "Times the required life to pass with this chance", "Veces la vida requerida para pasar con esta probabilidad";
    lpBetterShift: "Life above the required one to pass with this chance", "Vida por encima de la requerida para pasar con esta probabilidad";
    lpChance: "{v}%", "{v}%";
    lpTotalCaption: "Total time on test, failed units replaced or repaired", "Tiempo total en prueba, con las unidades falladas reemplazadas o reparadas";
    lpFactor: "Times the mean life", "Veces la vida media";
    lpTotal: "Total time", "Tiempo total";
    lpPlanningCaption: "Planning values", "Valores de planeación";
    lpItem: "Item", "Concepto";
    lpValue: "Value", "Valor";
    lpShape: "Shape (Weibull)", "Forma (Weibull)";
    lpCharacteristic: "Scale (characteristic life)", "Escala (vida característica)";
    lpMean: "Mean life", "Vida media";
    lpMedian: "Median life", "Vida mediana";
    lpLocation: "Location μ", "Localización μ";
    lpSigma: "Scale σ", "Escala σ";
    lpPercentile: "Life by which {at}% fail", "Vida en que falla el {at}%";
    lpReliability: "Reliability at {at}", "Confiabilidad en {at}";
    lpFailing: "Units expected to fail by the end (%)", "Unidades que se espera que fallen al final (%)";
    lpUnitError: "Standard error of one unit, ln life", "Error estándar de una unidad, ln de la vida";
    lpUnitErrorLife: "Standard error of one unit", "Error estándar de una unidad";
    lpUnitErrorScore: "Standard error of one unit, on z", "Error estándar de una unidad, en z";
    lpIntercept: "Intercept β₀", "Intercepto β₀";
    lpSlope: "Slope β₁", "Pendiente β₁";
    lpEnergy: "Activation energy (eV)", "Energía de activación (eV)";
    lpPrecision: "Precision wanted", "Precisión deseada";
    lpLower: "Lower bound", "Límite inferior";
    lpUpper: "Upper bound", "Límite superior";
    lpDistance: "Precision expected", "Precisión esperada";
    lpExpected: "Failures expected", "Fallas esperadas";
    lpLevelsCaption: "Stress levels", "Niveles de esfuerzo";
    lpStress: "Stress", "Esfuerzo";
    lpShare: "Share of the units (%)", "Parte de las unidades (%)";
    lpFactorHead: "Acceleration factor", "Factor de aceleración";
    lpUnitsCaption: "Units at each stress level", "Unidades en cada nivel de esfuerzo";
    lpExpectedCaption: "Failures expected at each stress level", "Fallas esperadas en cada nivel de esfuerzo";
    lpAt: "At {stress}", "A {stress}";
    lpCelsius: "{v} °C", "{v} °C";
    lpPlain: "{v}", "{v}";
    lpBestCaption: "Best plan of two levels, the hardest one kept", "Mejor plan de dos niveles, conservando el más severo";
    lpBestLow: "Low level", "Nivel bajo";
    lpBestShare: "Units at the low level (%)", "Unidades en el nivel bajo (%)";
    lpBestFailing: "Units expected to fail at the low level (%)", "Unidades que se espera que fallen en el nivel bajo (%)";
    lpBestUnits: "Units it needs for each 100 of this plan", "Unidades que necesita por cada 100 de este plan";

    // The charts.
    lpPassTitle: "Chance of passing the test", "Probabilidad de pasar la prueba";
    lpRatioAxis: "Life as a multiple of the required one", "Vida como múltiplo de la requerida";
    lpShiftAxis: "Life above the required one", "Vida por encima de la requerida";
    lpPassAxis: "Chance of passing", "Probabilidad de pasar";
    lpPassName: "{n} units, {m} failures allowed", "{n} unidades, {m} fallas permitidas";
    lpPassKey: "How likely each plan is to pass a product whose lives are this much better than required.", "Qué tan probable es que cada plan pase un producto cuyas vidas son así de mejores que lo requerido.";
    lpSizeTitle: "Precision against the number of units", "Precisión contra el número de unidades";
    lpSizeName: "Expected precision", "Precisión esperada";
    lpSizeKey: "The distance from the estimate to the bound expected with each number of units; the points are the table's plans.", "La distancia de la estimación al límite que se espera con cada número de unidades; los puntos son los planes de la tabla.";

    // The families' names.
    lpWeibull: "Weibull", "Weibull";
    lpExponential: "exponential", "exponencial";
    lpLognormal: "lognormal", "lognormal";
    lpLoglogistic: "loglogistic", "loglogística";
    lpNormal: "normal", "normal";
    lpLogistic: "logistic", "logística";
    lpSmallest: "smallest extreme value", "de valor extremo más pequeño";
    lpLargest: "largest extreme value", "de valor extremo más grande";

    // The readings.
    lpReadDemo: "Distribution of the lives: {family}. Passing a test of these units with no more failures than allowed shows, with {level}% confidence, that {goal}.", "Distribución de las vidas: {family}. Pasar una prueba de estas unidades sin más fallas que las permitidas demuestra, con {level}% de confianza, que {goal}.";
    lpWithShape: "{family}, with a shape of {v} taken as known", "{family}, con una forma de {v} tomada como conocida";
    lpWithSigma: "{family}, with a scale σ of {v} taken as known", "{family}, con una escala σ de {v} tomada como conocida";
    lpGoalReliability: "the reliability at {value} is at least {at}%", "la confiabilidad en {value} es de al menos {at}%";
    lpGoalPercentile: "the life by which {at}% fail is at least {value}", "la vida en que falla el {at}% es de al menos {value}";
    lpGoalMean: "the mean life is at least {value}", "la vida media es de al menos {value}";
    lpGoalScale: "the characteristic life (the Weibull's scale) is at least {value}", "la vida característica (la escala de la Weibull) es de al menos {value}";
    lpGoalMedian: "the median life is at least {value}", "la vida mediana es de al menos {value}";
    lpGoalLocation: "the location μ is at least {value}", "la localización μ es de al menos {value}";
    lpReadPass: "The second table and the chart say how good the product must really be to pass: one that only just meets the requirement passes with a chance of at most {miss}%.", "La segunda tabla y la gráfica dicen qué tan bueno debe ser de verdad el producto para pasar: uno que apenas cumple el requisito pasa con una probabilidad de a lo más {miss}%.";
    lpReadNone: "A plan with no more units than failures allowed can never fail, so it shows nothing: its row is empty.", "Un plan sin más unidades que las fallas permitidas nunca puede fallar, así que no demuestra nada: su fila queda vacía.";
    lpReadTotal: "Exponential lives have no memory, so units may take turns: this total time on test, over any number of units, shows the same.", "Las vidas exponenciales no tienen memoria, así que las unidades pueden turnarse: este tiempo total en prueba, entre cualquier número de unidades, demuestra lo mismo.";
    lpReadEst: "Distribution of the lives: {family}. The precision is the distance from the estimate of the {what} to its {bound} at {level}% confidence, {sides}, by the normal approximation of maximum likelihood.", "Distribución de las vidas: {family}. La precisión es la distancia de la estimación de {what} a su {bound} con {level}% de confianza, {sides}, por la aproximación normal de máxima verosimilitud.";
    lpWhatPercentile: "life by which {at}% fail", "la vida en que falla el {at}%";
    lpWhatReliability: "reliability at {at}", "la confiabilidad en {at}";
    lpBoundLower: "lower bound", "límite inferior";
    lpBoundUpper: "upper bound", "límite superior";
    lpOneSided: "a one-sided bound", "un límite unilateral";
    lpTwoSided: "in a two-sided interval", "en un intervalo bilateral";
    lpEndNone: "Every unit runs until it fails.", "Cada unidad corre hasta fallar.";
    lpEndTime: "The test stops at {t}; units still running are right-censored.", "La prueba termina en {t}; las unidades que siguen funcionando quedan censuradas por la derecha.";
    lpEndTimes: "Each stress level stops at its own time ({t}); units still running are right-censored.", "Cada nivel de esfuerzo termina en su propio tiempo ({t}); las unidades que siguen funcionando quedan censuradas por la derecha.";
    lpEndPercent: "The test stops once {t}% of the units have failed.", "La prueba termina cuando ha fallado el {t}% de las unidades.";
    lpEndInspections: "The units are inspected at {t}: a failure is only known to lie between two inspections.", "Las unidades se inspeccionan en {t}: de una falla solo se sabe que cayó entre dos inspecciones.";
    lpReadUnreachable: "A precision as large as the estimate itself, or one that takes a reliability past 0 or 1, asks for nothing: its row is empty.", "Una precisión tan grande como la propia estimación, o que lleva una confiabilidad más allá de 0 o 1, no pide nada: su fila queda vacía.";
    lpReadFew: "In some plans fewer than 10 failures are expected. The approximation behind these sizes is rough with so few: treat them as a starting point.", "En algunos planes se esperan menos de 10 fallas. La aproximación detrás de estos tamaños es burda con tan pocas: tómalos como punto de partida.";
    lpReadRelation: "The location of ln life is a straight line in {x}: the design level is {design}.", "La localización del ln de la vida es una recta en {x}: el nivel de diseño es {design}.";
    lpReadRelationLife: "The location of life is a straight line in {x}: the design level is {design}.", "La localización de la vida es una recta en {x}: el nivel de diseño es {design}.";
    lpXArrhenius: "1/(kT), T the absolute temperature (Arrhenius)", "1/(kT), con T la temperatura absoluta (Arrhenius)";
    lpXInverse: "1/T, T the absolute temperature", "1/T, con T la temperatura absoluta";
    lpXLog: "the logarithm of the stress (an inverse power law)", "el logaritmo del esfuerzo (una ley de potencia inversa)";
    lpXLinear: "the stress itself", "el esfuerzo mismo";
    lpReadOptimal: "The shares of the units are the ones that estimate it best at these levels.", "Las partes de las unidades son las que mejor lo estiman en estos niveles.";
    lpReadEqual: "The units are shared equally among the levels.", "Las unidades se reparten por igual entre los niveles.";
    lpReadGiven: "The units are shared among the levels as given.", "Las unidades se reparten entre los niveles como se indicó.";
    lpReadLeft: "The best shares leave no units at {stress}: two levels estimate best, but only a third one can show whether the line is straight.", "Las mejores partes no dejan unidades en {stress}: dos niveles estiman mejor, pero solo un tercero puede mostrar si la recta es recta.";

    // The glossary.
    lpTermDemo: "Demonstration test", "Prueba de demostración";
    lpTermDemoText: "a test planned so that passing it, with no more failures than allowed, shows a requirement is met with a stated confidence.", "una prueba planeada para que pasarla, sin más fallas que las permitidas, demuestre con cierta confianza que se cumple un requisito.";
    lpTermRatio: "Improvement ratio", "Razón de mejora";
    lpTermRatioText: "how many times longer than required the product's lives really are; it sets the chance of passing.", "cuántas veces más largas que lo requerido son de verdad las vidas del producto; de ella depende la probabilidad de pasar.";
    lpTermPlanning: "Planning values", "Valores de planeación";
    lpTermPlanningText: "the life expected before the test, from earlier data or experience; every size here leans on them.", "la vida que se espera antes de la prueba, por datos anteriores o experiencia; todos los tamaños se apoyan en ellos.";
    lpTermCensored: "Right-censored", "Censurado por la derecha";
    lpTermCensoredText: "a unit still running when its test ended: its life is only known to be longer.", "una unidad que seguía funcionando al terminar su prueba: de su vida solo se sabe que es más larga.";
    lpTermFactor: "Acceleration factor", "Factor de aceleración";
    lpTermFactorText: "how many times shorter lives are at a stress level than at the design level.", "cuántas veces más cortas son las vidas en un nivel de esfuerzo que en el nivel de diseño.";

    // In plain words: demonstration.
    plainLpDemo: "You want a test that shows that {goal}. This plan says how many units to run and for how long, and how many may fail.", "Quieres una prueba que demuestre que {goal}. Este plan dice cuántas unidades probar, por cuánto tiempo y cuántas pueden fallar.";
    plainLpGoalReliability: "at least {at}% of the units last {value}", "al menos el {at}% de las unidades dura {value}";
    plainLpGoalPercentile: "no more than {at}% of the units fail before {value}", "no más del {at}% de las unidades falla antes de {value}";
    plainLpGoalMean: "the average life is at least {value}", "la vida promedio es de al menos {value}";
    plainLpGoalScale: "the time by which about 63 of every 100 units have failed is at least {value}", "el tiempo en que ya fallaron unas 63 de cada 100 unidades es de al menos {value}";
    plainLpGoalMedian: "half of the units last at least {value}", "la mitad de las unidades dura al menos {value}";
    plainLpGoalMode: "the most common life is at least {value}", "la vida más común es de al menos {value}";
    plainLpRowNone: "Run {n} units for {t} each: if none fails, you have shown it.", "Prueba {n} unidades durante {t} cada una: si ninguna falla, lo demostraste.";
    plainLpRowSome: "Run {n} units for {t} each: if the number that fail is no more than {m}, you have shown it.", "Prueba {n} unidades durante {t} cada una: si no fallan más de {m}, lo demostraste.";
    plainLpRowNoneOne: "Run one unit for {t}: if it does not fail, you have shown it.", "Prueba una unidad durante {t}: si no falla, lo demostraste.";
    plainLpRowEmpty: "With {n} units and {m} failures allowed the test could never fail, so it would show nothing.", "Con {n} unidades y {m} fallas permitidas la prueba nunca podría fallar, así que no demostraría nada.";
    plainLpMore: "The table gives the other {k} plans.", "La tabla da los otros {k} planes.";
    plainLpSure: "The plan has {level}% confidence: it catches a product that falls short of the requirement in at least {share} tests.", "El plan tiene {level}% de confianza: atrapa un producto que no cumple el requisito en al menos {share} pruebas.";
    plainLpPassRatio: "Just meeting the requirement is not enough to pass, though. To pass about 90 times in 100 with the first plan, the product must really last {k} times as long as you ask of it.", "Pero cumplir apenas el requisito no basta para pasar. Para pasar unas 90 veces en 100 con el primer plan, el producto debe durar de verdad {k} veces lo que le pides.";
    plainLpPassShift: "Just meeting the requirement is not enough to pass, though. To pass about 90 times in 100 with the first plan, the product must really last {k} longer than you ask of it.", "Pero cumplir apenas el requisito no basta para pasar. Para pasar unas 90 veces en 100 con el primer plan, el producto debe durar de verdad {k} más de lo que le pides.";
    plainLpAllow: "Allowing a failure or two takes more units or more time, but gives a good product a better chance.", "Permitir una o dos fallas pide más unidades o más tiempo, pero le da más oportunidad a un producto bueno.";
    plainLpLeanShape: "All of this leans on the shape you gave, {v}, which says how the units wear out. If the real one is different, the test shows less, or more, than the plan says; take it from an earlier test of the same way of failing.", "Todo esto se apoya en la forma que diste, {v}, que dice cómo se desgastan las unidades. Si la real es otra, la prueba demuestra menos, o más, de lo que dice el plan; tómala de una prueba anterior de la misma manera de fallar.";
    plainLpLeanSpread: "All of this leans on the spread of the lives you gave, {v}. If the real one is different, the test shows less, or more, than the plan says; take it from an earlier test of the same way of failing.", "Todo esto se apoya en la dispersión de las vidas que diste, {v}. Si la real es otra, la prueba demuestra menos, o más, de lo que dice el plan; tómala de una prueba anterior de la misma manera de fallar.";
    plainLpLeanConstant: "All of this takes units to fail at the same pace whatever their age. If yours wear out, a short test of many units can hide it: plan with a shape instead.", "Todo esto supone que las unidades fallan al mismo ritmo sin importar su edad. Si las tuyas se desgastan, una prueba corta de muchas unidades puede ocultarlo: planea con una forma.";
    plainLpNextDemo: "Next: run the test under the conditions of real use, and write down the time of every failure, since those times say more about the life than passing or failing does.", "Siguiente paso: haz la prueba en las condiciones de uso real y anota el tiempo de cada falla, porque esos tiempos dicen más de la vida que pasar o no pasar.";

    // In plain words: estimation.
    plainLpEstPercentile: "You want to find the time by which {at}% of the units fail. From what you expect of them, it is about {estimate}. This plan says how many units it takes to pin it down.", "Quieres hallar el tiempo en que falla el {at}% de las unidades. Por lo que esperas de ellas, es de unos {estimate}. Este plan dice cuántas unidades hacen falta para precisarlo.";
    plainLpEstReliability: "You want to find the share of units that last {at}. From what you expect of them, it is about {estimate}. This plan says how many units it takes to pin it down.", "Quieres hallar la proporción de unidades que dura {at}. Por lo que esperas de ellas, es de alrededor de {estimate}. Este plan dice cuántas unidades hacen falta para precisarla.";
    plainLpAccPercentile: "You want to find the time by which {at}% of the units fail in normal use, at {design}. That is expected to be about {estimate}, too long to wait for, so the test makes units fail sooner at {stresses} and works back to normal use.", "Quieres hallar el tiempo en que falla el {at}% de las unidades en uso normal, a {design}. Se espera que sea de unos {estimate}, demasiado para esperarlo, así que la prueba hace fallar antes las unidades a {stresses} y de ahí regresa al uso normal.";
    plainLpAccReliability: "You want to find the share of units that last {at} in normal use, at {design}. It is expected to be about {estimate}. The test makes units fail sooner at {stresses} and works back to normal use.", "Quieres hallar la proporción de unidades que dura {at} en uso normal, a {design}. Se espera que sea de alrededor de {estimate}. La prueba hace fallar antes las unidades a {stresses} y de ahí regresa al uso normal.";
    plainLpSizeLow: "For the low end of the likely range to be no more than {d} below that, test {n} units.", "Para que el extremo bajo del rango probable quede a no más de {d} por debajo de eso, prueba {n} unidades.";
    plainLpSizeHigh: "For the high end of the likely range to be no more than {d} above that, test {n} units.", "Para que el extremo alto del rango probable quede a no más de {d} por encima de eso, prueba {n} unidades.";
    plainLpGetLow: "With {n} units, the low end of the likely range would be about {d} below that.", "Con {n} unidades, el extremo bajo del rango probable quedaría a unos {d} por debajo de eso.";
    plainLpGetHigh: "With {n} units, the high end of the likely range would be about {d} above that.", "Con {n} unidades, el extremo alto del rango probable quedaría a unos {d} por encima de eso.";
    plainLpNoSize: "A distance of {d} reaches past what is possible, so it asks for nothing.", "Una distancia de {d} pasa de lo posible, así que no pide nada.";
    plainLpNoPlan: "With {n} units, whole units leave only one stress in use, so nothing can be worked back to normal use.", "Con {n} unidades, las unidades enteras dejan un solo esfuerzo en uso, así que nada puede regresarse al uso normal.";
    plainLpSureRange: "The likely range has {level}% confidence: a range worked out this way catches the true value in {share} tests.", "El rango probable tiene {level}% de confianza: un rango calculado así atrapa el valor verdadero en {share} pruebas.";
    plainLpFail: "About {share}% of the units should fail before the test ends, and the failures are what the estimate is made of.", "Alrededor del {share}% de las unidades debe fallar antes de que termine la prueba, y de las fallas sale la estimación.";
    plainLpFew: "Some of these plans expect fewer than 10 failures. With so few, the sizes are only a rough guide: test more units or for longer if you can.", "Algunos de estos planes esperan menos de 10 fallas. Con tan pocas, los tamaños son solo una guía aproximada: prueba más unidades o más tiempo si puedes.";
    plainLpLeanGuess: "All of this leans on the life you told the plan to expect. If the real lives are more scattered, or few fail in the time you allow, the range will be wider than planned.", "Todo esto se apoya en la vida que le dijiste al plan que esperara. Si las vidas reales están más dispersas, o fallan pocas en el tiempo que das, el rango será más ancho de lo planeado.";
    plainLpNextEst: "Next: run the test, keep the time of every failure and of every unit still running at the end, and fit a life curve to them.", "Siguiente paso: haz la prueba, guarda el tiempo de cada falla y de cada unidad que siga funcionando al final, y ajústales una curva de vida.";
    plainLpSplitBest: "The split that tells most puts {split}. Fewer units fail at the mildest stress, but it is the closest to normal use, so it needs the most.", "El reparto que más dice pone {split}. En el esfuerzo más suave fallan menos unidades, pero es el más cercano al uso normal, así que necesita más.";
    plainLpSplitBestPlain: "The split that tells most puts {split}.", "El reparto que más dice pone {split}.";
    plainLpSplitGiven: "Your split puts {split}.", "Tu reparto pone {split}.";
    plainLpShareAt: "{share}% of the units at {stress}", "el {share}% de las unidades a {stress}";
    plainLpBestPair: "With only two stresses, the best mild one would be {stress} with {share}% of the units, and {units} units would do the work of 100 here. A third stress costs that much, but it is the only way to see whether the step back to normal use can be trusted.", "Con solo dos esfuerzos, el mejor suave sería {stress} con el {share}% de las unidades, y {units} unidades harían el trabajo de 100 de aquí. Un tercer esfuerzo cuesta eso, pero es la única manera de ver si se puede confiar en el regreso al uso normal.";
    plainLpBestPairTwo: "Keeping the hardest stress, the best mild one would be {stress} with {share}% of the units: {units} units would do the work of 100 here. A third stress in between is the only way to see whether the step back to normal use can be trusted.", "Conservando el esfuerzo más severo, el mejor suave sería {stress} con el {share}% de las unidades: {units} unidades harían el trabajo de 100 de aquí. Un tercer esfuerzo en medio es la única manera de ver si se puede confiar en el regreso al uso normal.";
    plainLpBestNone: "Testing at normal use itself would tell as much with the time you allow, so harder stresses gain nothing here.", "Probar en el uso normal mismo diría lo mismo con el tiempo que das, así que los esfuerzos más severos no ganan nada aquí.";
    plainLpSameWay: "It only works if units fail in the same way at every stress as in normal use: open the failed ones and check.", "Solo funciona si las unidades fallan de la misma manera en cada esfuerzo que en el uso normal: abre las que fallaron y revísalo.";

    // The details.
    detailsLpDemo: "The requirement puts the location at μ₀ = {mu} ({scale} as a time), so a unit that only just meets it fails by the test's end with probability q = F((y(t) − μ₀)/σ). With m failures allowed the plan needs Σ C(n, i)·qⁱ(1 − q)ⁿ⁻ⁱ over i = 0…m to be at most 1 − C = {miss}. First plan: n = {n}, m = {m}, t = {t}, 1 − q = {r}, confidence reached {reached}%.", "El requisito pone la localización en μ₀ = {mu} ({scale} como tiempo), así que una unidad que apenas lo cumple falla antes del final con probabilidad q = F((y(t) − μ₀)/σ). Con m fallas permitidas el plan necesita que Σ C(n, i)·qⁱ(1 − q)ⁿ⁻ⁱ sobre i = 0…m sea a lo más 1 − C = {miss}. Primer plan: n = {n}, m = {m}, t = {t}, 1 − q = {r}, confianza alcanzada {reached}%.";
    detailsLpDemoNone: "The requirement puts the location at μ₀ = {mu} ({scale} as a time). No row here is a plan: each allows as many failures as it has units.", "El requisito pone la localización en μ₀ = {mu} ({scale} como tiempo). Ninguna fila es un plan: cada una permite tantas fallas como unidades tiene.";
    detailsLpClosed: "With no failure allowed that is n = ln(1 − C)/ln R(t): {n} units.", "Sin fallas permitidas eso es n = ln(1 − C)/ln R(t): {n} unidades.";
    detailsLpPass: "A product whose lives are r times the required ones passes with the same sum at q = F((y(t) − μ₀ − ln r)/σ), so the r for a given chance has a closed form from the beta quantile. StatLab states the improvement as a ratio of lives whatever the requirement (a difference for the distributions on the whole line), where common quality software takes a ratio of percent failed when the requirement is a reliability.", "Un producto cuyas vidas son r veces las requeridas pasa con la misma suma en q = F((y(t) − μ₀ − ln r)/σ), así que la r para cierta probabilidad tiene forma cerrada con el cuantil beta. StatLab da la mejora como razón de vidas sea cual sea el requisito (una diferencia en las distribuciones de toda la recta), mientras que el software de calidad habitual toma una razón de porcentajes de falla cuando el requisito es una confiabilidad.";
    detailsLpTotal: "For exponential lives with failed units replaced or repaired, the total time is θ·χ²(C; 2(m + 1))/2, the NIST/SEMATECH e-Handbook's test length guide (section 8.3.1.1).", "Para vidas exponenciales con las unidades falladas reemplazadas o reparadas, el tiempo total es θ·χ²(C; 2(m + 1))/2, la guía de duración de pruebas del e-Handbook de NIST/SEMATECH (sección 8.3.1.1).";
    detailsLpEst: "Each unit is expected to give the Fisher information I(μ, σ) of a life test that ends this way, so n·Var is {variance} {scale}. A size is the smallest n with z·√(Var) no longer than the distance asked, z = {z}: n = ⌈{variance}·(z/distance)²⌉, the distance measured {where}.", "Se espera que cada unidad dé la información de Fisher I(μ, σ) de una prueba de vida que termina así, de modo que n·Var es {variance} {scale}. Un tamaño es el menor n con z·√(Var) no mayor que la distancia pedida, z = {z}: n = ⌈{variance}·(z/distancia)²⌉, con la distancia medida {where}.";
    detailsLpOnLog: "for ln t", "para ln t";
    detailsLpOnLife: "for t", "para t";
    detailsLpOnScore: "for the standardized time z", "para el tiempo estandarizado z";
    detailsLpWhereLog: "on ln t", "en ln t";
    detailsLpWhereLife: "on t", "en t";
    detailsLpWhereScore: "on z, the bound turned back into a reliability", "en z, y el límite vuelto a confiabilidad";
    detailsLpAccLine: "μ(x) = {intercept} + {slope}·x with σ = {sigma}, the same at every level. The estimate at the design level is μ(x₀) + z_p·σ (or (y − μ(x₀))/σ), and its variance is c′M⁻¹c, M = Σ wⱼIⱼ the information of the shares wⱼ.", "μ(x) = {intercept} + {slope}·x con σ = {sigma}, igual en todos los niveles. La estimación en el nivel de diseño es μ(x₀) + z_p·σ (o (y − μ(x₀))/σ), y su varianza es c′M⁻¹c, con M = Σ wⱼIⱼ la información de las partes wⱼ.";
    detailsLpAccBest: "The best shares minimize that variance, which is convex in them: each level in use has u′Iⱼu equal to it, u = M⁻¹c, and none exceeds it. The best two-level plan also moves the low level, the hardest one kept.", "Las mejores partes minimizan esa varianza, que es convexa en ellas: cada nivel en uso tiene u′Iⱼu igual a ella, con u = M⁻¹c, y ninguno la excede. El mejor plan de dos niveles mueve además el nivel bajo, conservando el más severo.";
    detailsLpAccRound: "Whole units go to the levels by the largest remainder, and the size grows until they too reach the precision.", "Las unidades enteras se reparten por el mayor residuo, y el tamaño crece hasta que también ellas alcanzan la precisión.";
    detailsLpKelvin: "Temperatures are taken in kelvin as °C + 273.15, with Boltzmann's constant 8.617333262 × 10⁻⁵ eV/K; common quality software rounds both a little differently, so its slopes part from these in the fourth digit.", "Las temperaturas se toman en kelvin como °C + 273.15, con la constante de Boltzmann 8.617333262 × 10⁻⁵ eV/K; el software de calidad habitual redondea ambas de forma un poco distinta, así que sus pendientes difieren de estas en el cuarto dígito.";
    detailsLpAssume: "Assumptions: independent units from one population with one way of failing, the distribution named, and planning values close to the truth.", "Supuestos: unidades independientes de una sola población con una sola manera de fallar, la distribución indicada y valores de planeación cercanos a la verdad.";
    detailsLpReference: "Reference: Meeker and Escobar, Statistical Methods for Reliability Data (1998), chapter 10.", "Referencia: Meeker y Escobar, Statistical Methods for Reliability Data (1998), capítulo 10.";
    detailsLpReferenceAcc: "Reference: Meeker and Escobar, Statistical Methods for Reliability Data (1998), chapters 10 and 20; Nelson, Accelerated Testing (1990), chapter 6.", "Referencia: Meeker y Escobar, Statistical Methods for Reliability Data (1998), capítulos 10 y 20; Nelson, Accelerated Testing (1990), capítulo 6.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// A stress with its unit: °C where the relation takes temperatures.
pub fn stress(meta: &Value, value: &Value) -> Value {
    let celsius = matches!(meta["relation"].as_str(), Some("arrhenius" | "inverse"));
    m(if celsius { "lpCelsius" } else { "lpPlain" }, &[("v", n("sig5", value))])
}

/// Numbers as a list in words.
pub fn numbers(values: &[Value]) -> Value {
    list(values.iter().map(|v| m("lpPlain", &[("v", n("sig6", v))])).collect())
}

/// Whether the family takes the logarithm of the life.
pub fn is_log(meta: &Value) -> bool {
    matches!(meta["family"].as_str(), Some("weibull" | "exponential" | "lognormal" | "loglogistic"))
}

/// In plain words and The details of a test plan.
pub fn plan_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    if meta["plan"].as_str() == Some("demonstration") { demonstration(meta, value) } else { estimation(meta, value) }
}

fn demonstration(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let family = meta["family"].as_str().unwrap_or_default();
    let level = meta["level"].as_f64().unwrap_or(f64::NAN);
    let life = n("sig6", &meta["value"]);
    let at = n("number", &meta["at"]);
    let goal = match meta["goal"].as_str() {
        Some("reliability") => m("plainLpGoalReliability", &[("at", at), ("value", life)]),
        Some("percentile") => m("plainLpGoalPercentile", &[("at", at), ("value", life)]),
        Some("mean") => m("plainLpGoalMean", &[("value", life)]),
        _ => m(
            match family {
                "weibull" => "plainLpGoalScale",
                "exponential" => "plainLpGoalMean",
                "smallest-extreme" | "largest-extreme" => "plainLpGoalMode",
                _ => "plainLpGoalMedian",
            },
            &[("value", life)],
        ),
    };
    let mut told = Vec::new();
    for row in rows.iter().take(TOLD) {
        let (units, failures, time) = (n("count", &row["size"]), n("count", &row["failures"]), n("sig4", &row["time"]));
        told.push(if row["time"].is_null() {
            m("plainLpRowEmpty", &[("n", units), ("m", failures)])
        } else if row["failures"].as_f64() == Some(0.0) && row["size"].as_f64() == Some(1.0) {
            m("plainLpRowNoneOne", &[("t", time)])
        } else if row["failures"].as_f64() == Some(0.0) {
            m("plainLpRowNone", &[("n", units), ("t", time)])
        } else {
            m("plainLpRowSome", &[("n", units), ("t", time), ("m", failures)])
        });
    }
    if rows.len() > TOLD {
        told.push(m("plainLpMore", &[("k", num("count", (rows.len() - TOLD) as f64))]));
    }
    let mut plain = vec![m("plainLpDemo", &[("goal", goal)]), join(told)];
    let first = rows.iter().position(|row| !row["time"].is_null());
    if let Some(first) = first {
        let mut sure = vec![m("plainLpSure", &[("level", num("number", level)), ("share", share(level / 100.0))])];
        let better = &value["passing"][first][2];
        if first == 0 && !better.is_null() {
            sure.push(m(if is_log(meta) { "plainLpPassRatio" } else { "plainLpPassShift" }, &[("k", n("sig4", better))]));
            if rows.iter().all(|row| row["failures"].as_f64() == Some(0.0)) {
                sure.push(p("plainLpAllow"));
            }
        }
        plain.push(join(sure));
    }
    plain.push(match family {
        "exponential" => p("plainLpLeanConstant"),
        "weibull" => m("plainLpLeanShape", &[("v", n("sig4", &meta["shape"]))]),
        _ => m("plainLpLeanSpread", &[("v", n("sig4", &meta["shape"]))]),
    });
    plain.push(p("plainLpNextDemo"));

    let scale = value["scale"].as_f64().unwrap_or(f64::NAN);
    let mu = num("sig6", if is_log(meta) { scale.ln() } else { scale });
    let mut details = vec![match first {
        Some(first) => {
            let row = &rows[first];
            m(
                "detailsLpDemo",
                &[
                    ("mu", mu),
                    ("scale", num("sig6", scale)),
                    ("miss", num("sig4", (100.0 - level) / 100.0)),
                    ("n", n("count", &row["size"])),
                    ("m", n("count", &row["failures"])),
                    ("t", n("sig6", &row["time"])),
                    ("r", n("sig6", &row["reliability"])),
                    ("reached", n("sig6", &row["confidence"])),
                ],
            )
        }
        None => m("detailsLpDemoNone", &[("mu", mu), ("scale", num("sig6", scale))]),
    }];
    if let Some(row) =
        first.map(|k| &rows[k]).filter(|row| row["failures"].as_f64() == Some(0.0) && value["solve"].as_str() == Some("size"))
    {
        let exact = ((100.0 - level) / 100.0).ln() / row["reliability"].as_f64().unwrap_or(f64::NAN).ln();
        details.push(m("detailsLpClosed", &[("n", num("sig4", exact))]));
    }
    if first.is_some() {
        details.push(p("detailsLpPass"));
    }
    if family == "exponential" {
        details.push(p("detailsLpTotal"));
    }
    details.push(p("detailsLpAssume"));
    details.push(p("detailsLpReference"));
    (plain, details)
}

/// Whether some plan expects fewer than 10 failures.
pub fn few(value: &Value) -> bool {
    value["rows"].as_array().is_some_and(|rows| {
        rows.iter().any(|row| match &row["failures"] {
            Value::Array(parts) => parts.iter().filter_map(Value::as_f64).sum::<f64>() < 10.0,
            Value::Number(failures) => failures.as_f64().is_some_and(|k| k < 10.0),
            _ => false,
        })
    })
}

/// A share or a count of units to the nearest whole, or to three digits below 1.
fn whole(value: f64) -> Value {
    if value < 1.0 { num("sig3", value) } else { num("number", value.round()) }
}

/// How many units the best two-level plan needs for each 100 of this plan.
pub fn pair_units(value: &Value) -> f64 {
    100.0 * value["best"]["variance"].as_f64().unwrap_or(f64::NAN) / value["variance"].as_f64().unwrap_or(f64::NAN)
}

fn estimation(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let accelerated = meta["plan"].as_str() == Some("accelerated");
    let chance_of = meta["target"].as_str() == Some("reliability");
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let level = meta["level"].as_f64().unwrap_or(f64::NAN);
    let low = meta["bound"].as_str() != Some("upper");
    let estimate = n("sig4", &value["estimate"]);
    let at = n("sig6", &meta["targetAt"]);
    let opening = if accelerated {
        let stresses = meta["stresses"].as_array().cloned().unwrap_or_default();
        m(
            if chance_of { "plainLpAccReliability" } else { "plainLpAccPercentile" },
            &[
                ("at", at),
                ("estimate", estimate),
                ("design", stress(meta, &meta["design"])),
                ("stresses", list(stresses.iter().map(|v| stress(meta, v)).collect())),
            ],
        )
    } else {
        m(if chance_of { "plainLpEstReliability" } else { "plainLpEstPercentile" }, &[("at", at), ("estimate", estimate)])
    };
    let mut told = Vec::new();
    for row in rows.iter().take(TOLD) {
        let units = n("count", &row["size"]);
        told.push(if row["size"].is_null() {
            m("plainLpNoSize", &[("d", n("sig4", &row["precision"]))])
        } else if row["distance"].is_null() {
            m("plainLpNoPlan", &[("n", units)])
        } else if row["precision"].is_null() {
            m(if low { "plainLpGetLow" } else { "plainLpGetHigh" }, &[("n", units), ("d", n("sig3", &row["distance"]))])
        } else {
            m(if low { "plainLpSizeLow" } else { "plainLpSizeHigh" }, &[("n", units), ("d", n("sig4", &row["precision"]))])
        });
    }
    if rows.len() > TOLD {
        told.push(m("plainLpMore", &[("k", num("count", (rows.len() - TOLD) as f64))]));
    }
    let mut plain = vec![opening, join(told)];
    if accelerated {
        let levels = value["levels"].as_array().cloned().unwrap_or_default();
        let split = list(
            levels
                .iter()
                .filter(|l| l["share"].as_f64().is_some_and(|w| w > 0.0))
                .map(|l| {
                    m(
                        "plainLpShareAt",
                        &[("share", whole(100.0 * l["share"].as_f64().unwrap_or(f64::NAN))), ("stress", stress(meta, &l["stress"]))],
                    )
                })
                .collect(),
        );
        // The mildest level is the one with the smallest acceleration, so the longest lives.
        let life = |l: &Value| l["scale"].as_f64().unwrap_or(f64::NEG_INFINITY);
        let mildest = levels.iter().max_by(|a, b| life(a).total_cmp(&life(b)));
        let most = levels.iter().max_by(|a, b| a["share"].as_f64().unwrap_or(0.0).total_cmp(&b["share"].as_f64().unwrap_or(0.0)));
        let mild_most = mildest.is_some() && mildest.map(|l| &l["stress"]) == most.map(|l| &l["stress"]);
        let optimal = meta["allocation"].as_str() == Some("optimal");
        let mut about = vec![m(
            match (optimal, mild_most) {
                (true, true) => "plainLpSplitBest",
                (true, false) => "plainLpSplitBestPlain",
                _ => "plainLpSplitGiven",
            },
            &[("split", split)],
        )];
        about.push(if value["best"].is_object() {
            let best = &value["best"];
            m(
                if levels.len() > 2 { "plainLpBestPair" } else { "plainLpBestPairTwo" },
                &[
                    ("stress", stress(meta, &best["stress"])),
                    ("share", whole(100.0 * best["share"].as_f64().unwrap_or(f64::NAN))),
                    ("units", whole(pair_units(value))),
                ],
            )
        } else {
            p("plainLpBestNone")
        });
        plain.push(join(about));
    }
    let mut sure = vec![m("plainLpSureRange", &[("level", num("number", level)), ("share", share(level / 100.0))])];
    if !accelerated {
        sure.push(m("plainLpFail", &[("share", num("sig3", 100.0 * value["failing"].as_f64().unwrap_or(f64::NAN)))]));
    }
    if few(value) {
        sure.push(p("plainLpFew"));
    }
    plain.push(join(sure));
    plain.push(if accelerated { join(vec![p("plainLpLeanGuess"), p("plainLpSameWay")]) } else { p("plainLpLeanGuess") });
    plain.push(p("plainLpNextEst"));

    let two = meta["sides"].as_str() == Some("two");
    let miss = (100.0 - level) / 100.0;
    let tail = if two { miss / 2.0 } else { miss };
    let z = statlab_core::life::Base::Normal.quantile(1.0 - tail, tail);
    let on = if chance_of {
        ("detailsLpOnScore", "detailsLpWhereScore")
    } else if is_log(meta) {
        ("detailsLpOnLog", "detailsLpWhereLog")
    } else {
        ("detailsLpOnLife", "detailsLpWhereLife")
    };
    let mut details = Vec::new();
    if accelerated {
        details.push(m(
            "detailsLpAccLine",
            &[("intercept", n("sig6", &value["intercept"])), ("slope", n("sig6", &value["slope"])), ("sigma", n("sig6", &value["sigma"]))],
        ));
    }
    details.push(m(
        "detailsLpEst",
        &[("variance", n("sig6", &value["variance"])), ("scale", p(on.0)), ("z", num("sig6", z)), ("where", p(on.1))],
    ));
    if accelerated {
        details.push(p("detailsLpAccBest"));
        details.push(p("detailsLpAccRound"));
        if matches!(meta["relation"].as_str(), Some("arrhenius" | "inverse")) {
            details.push(p("detailsLpKelvin"));
        }
    }
    details.push(p("detailsLpAssume"));
    details.push(p(if accelerated { "detailsLpReferenceAcc" } else { "detailsLpReference" }));
    (plain, details)
}
