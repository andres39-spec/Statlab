//! In plain words and The details for autocorrelation, partial autocorrelation and cross
//! correlation (P9), with the words of their tables, charts, readings and glossary.

use serde_json::{Value, json};

use super::{chance, join, list, m, num, p, p_shown, p_value};

words! {
    // Tables.
    cgSeries: "Series", "Serie";
    cgItem: "Item", "Elemento";
    cgValue: "Value", "Valor";
    cgValues: "Values used", "Valores usados";
    cgLagsUsed: "Lags", "Rezagos";
    cgLagsEach: "Lags each way", "Rezagos en cada sentido";
    cgMeanOf: "Mean of {name}", "Media de {name}";
    cgDifferenceAt: "Differences at lag", "Diferencias en el rezago";
    cgTCritical: "t(n − 1; 0.975)", "t(n − 1; 0,975)";
    cgSeOne: "Standard error 1/√n", "Error estándar 1/√n";
    cgLimitPlusMinus: "Limits ±", "Límites ±";
    cgLimitTwo: "Limits ±2/√n", "Límites ±2/√n";
    cgAcfTable: "Autocorrelation function: {name}", "Función de autocorrelación: {name}";
    cgPacfTable: "Partial autocorrelation function: {name}", "Función de autocorrelación parcial: {name}";
    cgCcfTable: "Cross correlation function: {x} and {y}", "Función de correlación cruzada: {x} y {y}";
    cgLag: "Lag", "Rezago";
    cgAcf: "ACF", "ACF";
    cgPacf: "PACF", "PACF";
    cgCcf: "CCF", "CCF";
    cgSe: "SE", "EE";
    cgT: "T", "T";
    cgLimit: "Limit ±", "Límite ±";
    cgLbq: "LBQ", "LBQ";
    cgDf: "DF", "GL";
    cgP: "P", "P";
    cgBeyond: "Beyond the limits", "Fuera de los límites";
    cgYes: "Yes", "Sí";
    // Charts.
    cgAcfChart: "Autocorrelation function for {name}", "Función de autocorrelación de {name}";
    cgPacfChart: "Partial autocorrelation function for {name}", "Función de autocorrelación parcial de {name}";
    cgCcfChart: "Cross correlation of {x} and {y}", "Correlación cruzada de {x} y {y}";
    cgLagAxis: "Lag", "Rezago";
    cgAcfAxis: "Autocorrelation", "Autocorrelación";
    cgPacfAxis: "Partial autocorrelation", "Autocorrelación parcial";
    cgCcfAxis: "Cross correlation", "Correlación cruzada";
    cgLimitLine: "95% limits", "Límites del 95%";
    cgLimitLineTwo: "±2/√n", "±2/√n";
    cgAcfKey: "Each spike is the autocorrelation at that lag; the dashed lines are the limits ±t(n − 1; 0.975) × Bartlett's standard error, which widen with the lag; spikes beyond them are red.", "Cada barra es la autocorrelación en ese rezago; las líneas punteadas son los límites ±t(n − 1; 0,975) × el error estándar de Bartlett, que se ensanchan con el rezago; las barras fuera de ellos son rojas.";
    cgPacfKey: "Each spike is the partial autocorrelation at that lag; the dashed lines are the limits ±t(n − 1; 0.975)/√n; spikes beyond them are red.", "Cada barra es la autocorrelación parcial en ese rezago; las líneas punteadas son los límites ±t(n − 1; 0,975)/√n; las barras fuera de ellos son rojas.";
    cgCcfKey: "Each spike pairs {x} at time t + k with {y} at time t, so a spike at a negative lag k means {x} leads by |k|; the dashed lines are ±2/√n; spikes beyond them are red.", "Cada barra empareja {x} en el tiempo t + k con {y} en el tiempo t, así que una barra en un rezago negativo k indica que {x} se adelanta |k|; las líneas punteadas son ±2/√n; las barras fuera de ellas son rojas.";
    cgTip: "Lag {lag}: {value} (limits ±{limit})", "Rezago {lag}: {value} (límites ±{limit})";
    // Readings.
    cgReadBeyond: "Lags beyond the limits: {list}.", "Rezagos fuera de los límites: {list}.";
    cgReadNone: "No lag is beyond the limits.", "Ningún rezago queda fuera de los límites.";
    cgReadLjung: "Ljung-Box Q = {q} at lag {lag} on {lag} degrees of freedom, p = {p}.", "Q de Ljung-Box = {q} en el rezago {lag} con {lag} grados de libertad, p = {p}.";
    cgReadConvention: "At lag k, {x} at time t + k is paired with {y} at time t: a peak at a negative lag means {x} leads {y}.", "En el rezago k, {x} en el tiempo t + k se empareja con {y} en el tiempo t: un pico en un rezago negativo indica que {x} se adelanta a {y}.";
    cgReadPeak: "The largest cross correlation is {r} at lag {lag}.", "La mayor correlación cruzada es {r} en el rezago {lag}.";
    cgStepOne: "1 step", "1 paso";
    cgSteps: "{count} steps", "{count} pasos";
    // Glossary.
    cgGlossAcf: "Autocorrelation", "Autocorrelación";
    cgGlossLjung: "Ljung-Box Q", "Q de Ljung-Box";
    cgGlossPacf: "Partial autocorrelation", "Autocorrelación parcial";
    cgGlossCcf: "Cross correlation", "Correlación cruzada";
    cgGlossLag: "Lag", "Rezago";
    glossaryCgAcf: "the correlation of a series with itself k periods later, from −1 to 1; near 0 for readings that are independent of each other.", "la correlación de una serie consigo misma k periodos después, de −1 a 1; cerca de 0 para lecturas independientes entre sí.";
    glossaryCgLjung: "a test of the first k autocorrelations together: large when they are more than chance would give, compared with chi-square on k degrees of freedom.", "una prueba de las primeras k autocorrelaciones juntas: grande cuando superan lo que daría el azar, comparada con una ji cuadrada con k grados de libertad.";
    glossaryCgPacf: "the correlation of a reading with the one k periods earlier once the readings in between are accounted for; it cuts off after lag p for an autoregressive process of order p.", "la correlación de una lectura con la de k periodos antes una vez descontadas las lecturas intermedias; se corta después del rezago p en un proceso autorregresivo de orden p.";
    glossaryCgCcf: "the correlation of one series with another shifted by k periods; the lag of its largest value estimates the delay between them.", "la correlación de una serie con otra desplazada k periodos; el rezago de su mayor valor estima el retraso entre ellas.";
    glossaryCgLag: "how many periods apart two readings are.", "cuántos periodos separan a dos lecturas.";

    // In plain words: autocorrelation.
    plainCgAcfQuestion: "Do the readings of {name} lean on the ones before them? This looks at the {n} readings in time order and asks, for readings 1 step apart, 2 steps apart and so on up to {lags}, how much they move together, on a scale from minus 1 to 1: near 0, a reading tells you nothing about the one that many steps later; near 1, the two rise and fall together.", "¿Las lecturas de {name} se apoyan en las anteriores? Esto revisa las {n} lecturas en orden y pregunta, para lecturas a 1 paso, a 2 pasos y así hasta {lags}, qué tanto se mueven juntas, en una escala de menos 1 a 1: cerca de 0, una lectura no dice nada de la que viene esos pasos después; cerca de 1, las dos suben y bajan juntas.";
    plainCgAcfQuestionOne: "Do the readings of {name} lean on the ones before them? This looks at the {n} readings in time order and asks how much readings 1 step apart move together, on a scale from minus 1 to 1: near 0, a reading tells you nothing about the next one; near 1, the two rise and fall together.", "¿Las lecturas de {name} se apoyan en las anteriores? Esto revisa las {n} lecturas en orden y pregunta qué tanto se mueven juntas las lecturas a 1 paso, en una escala de menos 1 a 1: cerca de 0, una lectura no dice nada de la siguiente; cerca de 1, las dos suben y bajan juntas.";
    plainCgDifference: "It works on the change from each reading to the one {when} before, so a steady climb or a repeating season does not hide the pattern.", "Trabaja con el cambio de cada lectura respecto a la de {when} antes, para que una subida constante o una temporada que se repite no oculte el patrón.";
    plainCgAcfNone: "None of the steps stands out from what luck alone would give, and taken together they look like luck too: the chance of this much linking by luck alone, the p-value, is {p}. So the readings behave like fresh, independent draws.", "Ningún paso sobresale de lo que daría el puro azar, y tomados juntos también parecen azar: la probabilidad de tanto vínculo solo por azar, el valor p, es {p}. Así que las lecturas se comportan como sorteos nuevos e independientes.";
    plainCgAcfFade: "Readings next to each other move together strongly ({r1} for neighbours), and the link fades step by step, down to {last} at {m} steps apart: the process carries part of each reading into the next, like an oven that stays warm for a while.", "Las lecturas vecinas se mueven juntas con fuerza ({r1} entre vecinas), y el vínculo se desvanece paso a paso, hasta {last} a {m} pasos: el proceso arrastra parte de cada lectura a la siguiente, como un horno que se queda caliente un rato.";
    plainCgAcfNeighbours: "Only readings right next to each other move together ({r1}); readings further apart are no more alike than luck would make them.", "Solo las lecturas contiguas se mueven juntas ({r1}); las más separadas no se parecen más de lo que el azar las haría parecer.";
    plainCgAcfAlternate: "Readings next to each other go opposite ways ({r1}): a high reading tends to be followed by a low one, which often means the process is adjusted after every reading.", "Las lecturas vecinas van en sentidos opuestos ({r1}): a una lectura alta suele seguirle una baja, lo que a menudo indica que el proceso se ajusta después de cada lectura.";
    plainCgAcfLate: "Neighbours are not much alike, but readings {s} steps apart move together ({rs}), which suggests something that repeats every {s} readings.", "Las vecinas no se parecen mucho, pero las lecturas a {s} pasos se mueven juntas ({rs}), lo que sugiere algo que se repite cada {s} lecturas.";
    plainCgAcfLateOpposite: "Neighbours are not much alike, but readings {s} steps apart tend to go opposite ways ({rs}).", "Las vecinas no se parecen mucho, pero las lecturas a {s} pasos tienden a ir en sentidos opuestos ({rs}).";
    plainCgAcfStray: "Readings {list} steps apart stand out on their own, but with {lags} steps checked, luck alone makes one or two steps do that. Taken together the steps look like luck: the chance of this much linking by luck alone, the p-value, is {p}. So the readings behave like fresh, independent draws.", "Las lecturas a {list} pasos sobresalen por sí solas, pero revisando {lags} pasos, el puro azar hace que uno o dos pasos lo hagan. Tomados juntos, los pasos parecen azar: la probabilidad de tanto vínculo solo por azar, el valor p, es {p}. Así que las lecturas se comportan como sorteos nuevos e independientes.";
    plainCgAcfTogether: "No single step stands out on its own, but taken together the small links are more than luck alone would give.", "Ningún paso sobresale por sí solo, pero tomados juntos los pequeños vínculos superan lo que daría el puro azar.";
    plainCgAcfStandOut: "Steps that stand out from luck: {list}.", "Pasos que sobresalen del azar: {list}.";
    plainCgAcfSure: "How sure is that? Taking the first {lags} steps together, the chance of this much linking by luck alone, if every reading were a fresh draw, is {p} (the p-value): luck would give it {chance}.", "¿Qué tan seguro es eso? Tomando juntos los primeros {lags} pasos, la probabilidad de tanto vínculo solo por azar, si cada lectura fuera un sorteo nuevo, es {p} (el valor p): el azar lo daría {chance}.";
    plainCgAcfSureOne: "How sure is that? The chance of this much linking by luck alone, if every reading were a fresh draw, is {p} (the p-value): luck would give it {chance}.", "¿Qué tan seguro es eso? La probabilidad de tanto vínculo solo por azar, si cada lectura fuera un sorteo nuevo, es {p} (el valor p): el azar lo daría {chance}.";
    plainCgAcfNext: "Why it matters: control charts, which plot readings in time order, and most tests assume each reading is a fresh draw. With readings that lean on each other, an ordinary chart of single readings draws its lines too tight and raises false alarms. Take readings further apart, or chart what a time series model leaves unexplained; Partial autocorrelation shows how many steps back the process remembers.", "Por qué importa: las gráficas de control, que grafican las lecturas en orden, y la mayoría de las pruebas suponen que cada lectura es un sorteo nuevo. Con lecturas que se apoyan unas en otras, una gráfica común de lecturas individuales traza sus líneas demasiado juntas y da falsas alarmas. Toma las lecturas más espaciadas, o grafica lo que un modelo de series de tiempo deja sin explicar; Autocorrelación parcial muestra cuántos pasos atrás recuerda el proceso.";
    plainCgAcfNextAlternate: "Next: check whether someone adjusts the process after every reading; leaving a stable process alone usually removes this zigzag and narrows the spread.", "Siguiente: revisa si alguien ajusta el proceso después de cada lectura; dejar en paz un proceso estable suele quitar este zigzag y reducir la dispersión.";
    plainCgAcfNextNone: "You can go on to a control chart, which plots the readings in time order, or a test that assumes independent readings.", "Puedes seguir con una gráfica de control, que grafica las lecturas en orden, o con una prueba que suponga lecturas independientes.";
    plainCgFew: "With only {n} readings the lines are wide, so a real link can go unseen; 50 readings or more give a clearer picture.", "Con solo {n} lecturas las líneas son anchas, así que un vínculo real puede pasar inadvertido; 50 lecturas o más dan una imagen más clara.";

    // In plain words: partial autocorrelation.
    plainCgPacfQuestion: "How many steps back does {name} remember? Readings often echo their recent past, but an echo can be passed along, like a rumour that reaches you through a friend rather than from the source. This looks at the {n} readings in time order and measures, for each step back up to {lags}, the direct tie between a reading and the one that many steps earlier once the steps in between are accounted for, on a scale from minus 1 to 1.", "¿Cuántos pasos atrás recuerda {name}? Las lecturas suelen hacer eco de su pasado reciente, pero un eco puede llegar de rebote, como un rumor que te llega por un amigo y no de la fuente. Esto revisa las {n} lecturas en orden y mide, para cada paso atrás hasta {lags}, el lazo directo entre una lectura y la de esos pasos antes, una vez descontados los pasos intermedios, en una escala de menos 1 a 1.";
    plainCgPacfCutOne: "Only the tie to the reading just before stands out ({phi1}); every step further back is small enough to be luck. So the process remembers one reading: each reading carries part of the last one forward, and nothing more.", "Solo sobresale el lazo con la lectura inmediata anterior ({phi1}); cada paso más atrás es tan pequeño que puede ser azar. Así que el proceso recuerda una lectura: cada lectura arrastra parte de la anterior, y nada más.";
    plainCgPacfCut: "The direct ties stand out for the first {p} steps back ({values}) and not after, so the process remembers {p} readings: a model that uses the last {p} readings should explain the pattern.", "Los lazos directos sobresalen en los primeros {p} pasos atrás ({values}) y no después, así que el proceso recuerda {p} lecturas: un modelo que use las últimas {p} lecturas debería explicar el patrón.";
    plainCgPacfNone: "No step back stands out from what luck alone would give, so the readings show no memory of their past: each behaves like a fresh draw.", "Ningún paso atrás sobresale de lo que daría el puro azar, así que las lecturas no muestran memoria de su pasado: cada una se comporta como un sorteo nuevo.";
    plainCgPacfScattered: "The direct ties that stand out are at {list} steps back. They do not stop cleanly after the first few steps, so the memory is not a simple one: a repeating cycle or a mix of patterns may be at work.", "Los lazos directos que sobresalen están a {list} pasos atrás. No se detienen limpiamente tras los primeros pasos, así que la memoria no es simple: puede haber un ciclo que se repite o una mezcla de patrones.";
    plainCgPacfChanceOne: "The one tie that crosses the line, at {list} steps back, is no more than luck alone gives with {lags} steps checked, so the readings show no memory of their past: each behaves like a fresh draw.", "El único lazo que cruza la línea, a {list} pasos atrás, no es más de lo que da el puro azar revisando {lags} pasos, así que las lecturas no muestran memoria de su pasado: cada una se comporta como un sorteo nuevo.";
    plainCgPacfChance: "The ties that cross the line, at {list} steps back, are no more than luck alone gives with {lags} steps checked, so the readings show no memory of their past: each behaves like a fresh draw.", "Los lazos que cruzan la línea, a {list} pasos atrás, no son más de lo que da el puro azar revisando {lags} pasos, así que las lecturas no muestran memoria de su pasado: cada una se comporta como un sorteo nuevo.";
    plainCgPacfStrayOne: "The tie at {list} steps back also crosses the line, but with {lags} steps checked, one or two can do that by luck.", "El lazo a {list} pasos atrás también cruza la línea, pero revisando {lags} pasos, uno o dos pueden hacerlo por azar.";
    plainCgPacfStray: "The ties at {list} steps back also cross the line, but with {lags} steps checked, a few can do that by luck.", "Los lazos a {list} pasos atrás también cruzan la línea, pero revisando {lags} pasos, unos pocos pueden hacerlo por azar.";
    plainCgPacfStrayMany: "The ties at {list} steps back also cross the line, more than luck alone usually gives with {lags} steps checked, so a repeating cycle may be at work as well.", "Los lazos a {list} pasos atrás también cruzan la línea, más de lo que suele dar el puro azar revisando {lags} pasos, así que también puede haber un ciclo que se repite.";
    plainCgPacfLines: "The dashed lines mark how far a tie reaches from luck alone about 95 times in 100: {limit} either way.", "Las líneas punteadas marcan hasta dónde llega un lazo solo por azar cerca de 95 veces de cada 100: {limit} hacia cada lado.";
    plainCgPacfNextCut: "Next: fit a model on the last {p} readings and check that what it leaves unexplained shows no pattern.", "Siguiente: ajusta un modelo con las últimas {p} lecturas y revisa que lo que deja sin explicar no muestre patrón.";
    plainCgPacfNextCutOne: "Next: fit a model on the last reading and check that what it leaves unexplained shows no pattern.", "Siguiente: ajusta un modelo con la última lectura y revisa que lo que deja sin explicar no muestre patrón.";
    plainCgPacfNextNone: "As far as memory goes, a control chart of single readings, plotted in time order, can be trusted here.", "En cuanto a memoria, aquí se puede confiar en una gráfica de control de lecturas individuales, graficadas en orden.";
    plainCgPacfNextScattered: "Next: look at Autocorrelation too, and at a plot of the readings over time, for a cycle or a shift that explains these ties.", "Siguiente: revisa también Autocorrelación, y una gráfica de las lecturas en el tiempo, en busca de un ciclo o un cambio que explique estos lazos.";

    // In plain words: cross correlation.
    plainCgCcfQuestion: "Does {x} move with {y} after a delay? This lines up the two series of {n} readings, shifts one against the other step by step, up to {when} each way, and measures at each shift how closely they move together, on a scale from minus 1 to 1.", "¿{x} se mueve con {y} con algún retraso? Esto alinea las dos series de {n} lecturas, desplaza una contra la otra paso a paso, hasta {when} en cada sentido, y mide en cada desplazamiento qué tanto se mueven juntas, en una escala de menos 1 a 1.";
    plainCgCcfFirstLeads: "The strongest link comes when {x} is taken {when} earlier than {y}: {r}. So {x} leads: a change in {x} shows up in {y} about {when} later.", "El vínculo más fuerte aparece cuando {x} se toma {when} antes que {y}: {r}. Así que {x} se adelanta: un cambio en {x} se nota en {y} unos {when} después.";
    plainCgCcfSecondLeads: "The strongest link comes when {y} is taken {when} earlier than {x}: {r}. So {y} leads: a change in {y} shows up in {x} about {when} later.", "El vínculo más fuerte aparece cuando {y} se toma {when} antes que {x}: {r}. Así que {y} se adelanta: un cambio en {y} se nota en {x} unos {when} después.";
    plainCgCcfSameTime: "The strongest link comes with no delay at all: {r}, the two series side by side.", "El vínculo más fuerte aparece sin ningún retraso: {r}, las dos series lado a lado.";
    plainCgCcfSameWay: "They move the same way: when one is high, the other tends to be high too.", "Se mueven en el mismo sentido: cuando una está alta, la otra también tiende a estarlo.";
    plainCgCcfOpposite: "They move opposite ways: when one is high, the other tends to be low.", "Se mueven en sentidos opuestos: cuando una está alta, la otra tiende a estar baja.";
    plainCgCcfNone: "No shift gives a link beyond what luck alone would give (the dashed lines at {limit} either way), so these data show no sign that one series follows the other. The closest was {r} at a shift of {k}.", "Ningún desplazamiento da un vínculo mayor de lo que daría el puro azar (las líneas punteadas en {limit} hacia cada lado), así que estos datos no muestran señal de que una serie siga a la otra. Lo más cercano fue {r} con un desplazamiento de {k}.";
    plainCgCcfLines: "The dashed lines mark how far a link reaches from luck alone about 95 times in 100: {limit} either way.", "Las líneas punteadas marcan hasta dónde llega un vínculo solo por azar cerca de 95 veces de cada 100: {limit} hacia cada lado.";
    plainCgCcfOthers: "Other shifts that cross the lines: {list}. Nearby shifts often cross too when each series leans on its own past, which spreads one delay over several steps.", "Otros desplazamientos que cruzan las líneas: {list}. Los desplazamientos cercanos suelen cruzar también cuando cada serie se apoya en su propio pasado, lo que reparte un solo retraso en varios pasos.";
    plainCgCcfTrend: "Two series that both climb, or both repeat a season, can look linked at almost every shift; working on the changes from one reading to the next, or from a season to the next (the Differences setting), removes that.", "Dos series que suben juntas, o que repiten una temporada, pueden parecer vinculadas en casi cualquier desplazamiento; trabajar con los cambios de una lectura a la siguiente, o de una temporada a la siguiente (el ajuste Diferencias), lo quita.";
    plainCgCcfCaution: "A link in time is not proof that one causes the other: change {leader} on purpose and watch {follower} to confirm it.", "Un vínculo en el tiempo no prueba que una cause la otra: cambia {leader} a propósito y observa {follower} para confirmarlo.";
    plainCgCcfCautionSame: "A link in time is not proof that one causes the other: change one of them on purpose and watch the other to confirm it.", "Un vínculo en el tiempo no prueba que una cause la otra: cambia una de las dos a propósito y observa la otra para confirmarlo.";

    // The details.
    detailsCgAcfMethod: "Autocorrelation rₖ = Σₜ₌₁ⁿ⁻ᵏ(xₜ − x̄)(xₜ₊ₖ − x̄)/Σₜ(xₜ − x̄)² over n = {n} values (x̄ = {mean}), lags 1 to {lags}. Bartlett's standard error SEₖ = √((1 + 2Σₘ₌₁ᵏ⁻¹ rₘ²)/n), t = rₖ/SEₖ, and the limits ±t(n − 1; 0.975)·SEₖ = ±{crit}·SEₖ, as common quality software's methods give them, where many texts take ±2·SEₖ (Box, Jenkins, Reinsel and Ljung, Time Series Analysis, 5th ed., section 2.1).", "Autocorrelación rₖ = Σₜ₌₁ⁿ⁻ᵏ(xₜ − x̄)(xₜ₊ₖ − x̄)/Σₜ(xₜ − x̄)² sobre n = {n} valores (x̄ = {mean}), rezagos 1 a {lags}. Error estándar de Bartlett EEₖ = √((1 + 2Σₘ₌₁ᵏ⁻¹ rₘ²)/n), t = rₖ/EEₖ, y los límites ±t(n − 1; 0,975)·EEₖ = ±{crit}·EEₖ, como los da el software de calidad habitual, donde muchos textos toman ±2·EEₖ (Box, Jenkins, Reinsel y Ljung, Time Series Analysis, 5.ª ed., sección 2.1).";
    detailsCgDifference: "The series was first differenced at lag {d} (xₜ − xₜ₋{d}), leaving n = {n} values.", "La serie se diferenció primero en el rezago {d} (xₜ − xₜ₋{d}), lo que deja n = {n} valores.";
    detailsCgLagsDefault: "The {lags} lags are the default, n/4 for up to 240 values and √n + 45 above, as common quality software takes them; the standard errors are reliable for about the first n/4 lags.", "Los {lags} rezagos son los de omisión, n/4 hasta 240 valores y √n + 45 por encima, como los toma el software de calidad habitual; los errores estándar son confiables para cerca de los primeros n/4 rezagos.";
    detailsCgLagsGiven: "{lags} lags, as asked; the standard errors are reliable for about the first n/4 lags.", "{lags} rezagos, como se pidieron; los errores estándar son confiables para cerca de los primeros n/4 rezagos.";
    detailsCgAcfFirst: "r₁ = {r1} (t = {t1}); lags beyond the limits: {list}.", "r₁ = {r1} (t = {t1}); rezagos fuera de los límites: {list}.";
    detailsCgAcfFirstNone: "r₁ = {r1} (t = {t1}); no lag is beyond the limits.", "r₁ = {r1} (t = {t1}); ningún rezago queda fuera de los límites.";
    detailsCgLjungBox: "Ljung and Box's Q = n(n + 2)Σⱼ₌₁ᵏ rⱼ²/(n − j) = {q} at lag {lags}, against chi-square on {lags} degrees of freedom: p = {p} (Biometrika 65, 1978). On the residuals of a fitted ARMA model, take the number of its coefficients from the degrees of freedom.", "Q de Ljung y Box = n(n + 2)Σⱼ₌₁ᵏ rⱼ²/(n − j) = {q} en el rezago {lags}, contra una ji cuadrada con {lags} grados de libertad: p = {p} (Biometrika 65, 1978). Sobre los residuos de un modelo ARMA ajustado, resta de los grados de libertad el número de sus coeficientes.";
    detailsCgAcfShapes: "A slow geometric decay suggests an autoregressive process (or a trend, if very slow), a cutoff after lag q a moving average of order q, spikes at a seasonal lag a season, alternating signs overcorrection. Empty cells at the ends of the column are left out; a gap inside the series is refused, since the lags assume evenly spaced readings.", "Un decaimiento geométrico lento sugiere un proceso autorregresivo (o una tendencia, si es muy lento), un corte después del rezago q un promedio móvil de orden q, picos en un rezago estacional una temporada, signos alternados una sobrecorrección. Las celdas vacías en los extremos de la columna se dejan fuera; un hueco dentro de la serie se rechaza, porque los rezagos suponen lecturas igualmente espaciadas.";
    detailsCgPacfMethod: "Partial autocorrelations φₖₖ by the Durbin-Levinson recursion on the autocorrelations rₖ of n = {n} values (x̄ = {mean}), lags 1 to {lags}: φₖₖ = (rₖ − Σⱼ φₖ₋₁,ⱼ rₖ₋ⱼ)/(1 − Σⱼ φₖ₋₁,ⱼ rⱼ), φₖⱼ = φₖ₋₁,ⱼ − φₖₖφₖ₋₁,ₖ₋ⱼ (Box, Jenkins, Reinsel and Ljung, section 3.2.6). Standard error 1/√n = {se}, t = φₖₖ√n, and the limits ±t(n − 1; 0.975)/√n = ±{limit}.", "Autocorrelaciones parciales φₖₖ por la recursión de Durbin-Levinson sobre las autocorrelaciones rₖ de n = {n} valores (x̄ = {mean}), rezagos 1 a {lags}: φₖₖ = (rₖ − Σⱼ φₖ₋₁,ⱼ rₖ₋ⱼ)/(1 − Σⱼ φₖ₋₁,ⱼ rⱼ), φₖⱼ = φₖ₋₁,ⱼ − φₖₖφₖ₋₁,ₖ₋ⱼ (Box, Jenkins, Reinsel y Ljung, sección 3.2.6). Error estándar 1/√n = {se}, t = φₖₖ√n, y los límites ±t(n − 1; 0,975)/√n = ±{limit}.";
    detailsCgPacfFirst: "φ₁₁ = r₁ = {phi1}; lags beyond the limits: {list}.", "φ₁₁ = r₁ = {phi1}; rezagos fuera de los límites: {list}.";
    detailsCgPacfFirstNone: "φ₁₁ = r₁ = {phi1}; no lag is beyond the limits.", "φ₁₁ = r₁ = {phi1}; ningún rezago queda fuera de los límites.";
    detailsCgPacfShapes: "An AR(p) process has partial autocorrelations that cut off after lag p and autocorrelations that decay; an MA(q) process the reverse; an ARMA process neither. Past about n/4 lags the recursion leans on few pairs and its values wander.", "Un proceso AR(p) tiene autocorrelaciones parciales que se cortan después del rezago p y autocorrelaciones que decaen; un proceso MA(q) al revés; un proceso ARMA ninguna de las dos. Más allá de unos n/4 rezagos la recursión se apoya en pocos pares y sus valores divagan.";
    detailsCgCcfMethod: "Cross correlation rₓᵧ(k) = Σₜ(xₜ₊ₖ − x̄)(yₜ − ȳ)/√(Σ(xₜ − x̄)²·Σ(yₜ − ȳ)²) over n = {n} pairs, k from −{lags} to {lags}, and the limits ±2/√n = ±{limit} (Box, Jenkins, Reinsel and Ljung, section 12.1). At lag k the first series ({x}) at time t + k is paired with the second ({y}) at time t, so a peak at a negative lag means {x} leads {y}, as R's ccf and common quality software's help take it; some texts use the opposite sign.", "Correlación cruzada rₓᵧ(k) = Σₜ(xₜ₊ₖ − x̄)(yₜ − ȳ)/√(Σ(xₜ − x̄)²·Σ(yₜ − ȳ)²) sobre n = {n} pares, k de −{lags} a {lags}, y los límites ±2/√n = ±{limit} (Box, Jenkins, Reinsel y Ljung, sección 12.1). En el rezago k la primera serie ({x}) en el tiempo t + k se empareja con la segunda ({y}) en el tiempo t, así que un pico en un rezago negativo indica que {x} se adelanta a {y}, como lo toman la función ccf de R y la ayuda del software de calidad habitual; algunos textos usan el signo contrario.";
    detailsCgCcfLagsDefault: "The {lags} lags each way are the default, √n + 10 as common quality software takes them, at most n/2, past which fewer than half the values pair up.", "Los {lags} rezagos en cada sentido son los de omisión, √n + 10 como los toma el software de calidad habitual, a lo más n/2, más allá de lo cual menos de la mitad de los valores forman pares.";
    detailsCgCcfLagsGiven: "{lags} lags each way, as asked.", "{lags} rezagos en cada sentido, como se pidieron.";
    detailsCgCcfPeak: "The largest |rₓᵧ(k)| is {r} at k = {k}; lags beyond the limits: {list}.", "El mayor |rₓᵧ(k)| es {r} en k = {k}; rezagos fuera de los límites: {list}.";
    detailsCgCcfPeakNone: "The largest |rₓᵧ(k)| is {r} at k = {k}; no lag is beyond the limits.", "El mayor |rₓᵧ(k)| es {r} en k = {k}; ningún rezago queda fuera de los límites.";
    detailsCgCcfPrewhiten: "The ±2/√n limits hold when at least one series is free of autocorrelation; if both lean on their own past, spurious peaks appear and spread to neighbouring lags. Prewhiten (filter both series by a model of the first) or difference them before reading the delay. Empty cells at the ends of a column are left out; a gap inside a series is refused.", "Los límites ±2/√n valen cuando al menos una serie está libre de autocorrelación; si ambas se apoyan en su propio pasado, aparecen picos espurios que se extienden a los rezagos vecinos. Preblanquea (filtra ambas series con un modelo de la primera) o diferéncialas antes de leer el retraso. Las celdas vacías en los extremos de una columna se dejan fuera; un hueco dentro de una serie se rechaza.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn rows(value: &Value) -> Vec<Value> {
    value["rows"].as_array().cloned().unwrap_or_default()
}

/// A correlation as plain words give it, and as The details give it.
fn plain_r(value: &Value) -> Value {
    num("fixed4", f(value))
}

fn detail_r(value: &Value) -> Value {
    num("fixed4", f(value))
}

fn lag_list(lags: &[i64]) -> Value {
    list(lags.iter().map(|k| num("number", *k as f64)).collect())
}

/// "1 step", "3 steps".
fn steps(count: i64) -> Value {
    if count == 1 { p("cgStepOne") } else { m("cgSteps", &[("count", num("count", count as f64))]) }
}

/// The lags whose value lies beyond its limits, by the key of the value and of the limit (a
/// number for every row, or one for all).
pub fn beyond_lags(value: &Value, key: &str) -> Vec<i64> {
    let common = value["limit"].as_f64();
    rows(value)
        .iter()
        .filter(|row| {
            let limit = row["limit"].as_f64().or(common).unwrap_or(f64::INFINITY);
            f(&row[key]).abs() > limit
        })
        .filter_map(|row| row["lag"].as_i64())
        .collect()
}

/// The cross correlation's peak: the largest |r|, the first in order of lag on a tie.
pub fn peak(value: &Value) -> Option<(i64, f64)> {
    let mut best: Option<(i64, f64)> = None;
    for row in rows(value) {
        let (Some(k), Some(r)) = (row["lag"].as_i64(), row["r"].as_f64()) else { continue };
        if best.is_none_or(|(_, b)| r.abs() > b.abs()) {
            best = Some((k, r));
        }
    }
    best
}

/// The most crossings of the 95% limits that luck alone gives among `checked` lags, 19 times in 20:
/// the smallest c with P(X > c) ≤ 0.05 for X binomial on `checked` trials of chance 0.05.
pub fn chance_crossings(checked: usize) -> usize {
    let (q, ratio) = (0.95_f64, 0.05 / 0.95);
    let mut term = q.powi(checked as i32);
    let mut below = term;
    let mut c = 0;
    while 1.0 - below > 0.05 && c < checked {
        term *= (checked - c) as f64 / (c + 1) as f64 * ratio;
        below += term;
        c += 1;
    }
    c
}

fn name(meta: &Value, key: &str) -> Value {
    json!(meta[key].as_str().unwrap_or(""))
}

// ---- Autocorrelation ----------------------------------------------------------------------------

pub fn acf_readings(value: &Value) -> Vec<Value> {
    let beyond = beyond_lags(value, "r");
    let mut out = vec![if beyond.is_empty() { p("cgReadNone") } else { m("cgReadBeyond", &[("list", lag_list(&beyond))]) }];
    if let Some(last) = rows(value).last() {
        out.push(m(
            "cgReadLjung",
            &[("q", num("fixed2", f(&last["lbq"]))), ("lag", num("count", f(&last["lag"]))), ("p", p_shown(f(&last["p"])))],
        ));
    }
    out
}

/// The shape of the autocorrelations: what plain words tell first.
enum AcfShape {
    None,
    /// A crossing or two past lag 1, no more than luck gives, and Ljung and Box's test finds
    /// nothing.
    Stray,
    Together,
    Fade {
        last: f64,
        m: i64,
    },
    Neighbours,
    Alternate,
    Late {
        s: i64,
        rs: f64,
    },
}

fn acf_shape(value: &Value, beyond: &[i64], p_last: f64) -> AcfShape {
    let rows = rows(value);
    let r = |k: i64| rows.get((k - 1) as usize).map_or(f64::NAN, |row| f(&row["r"]));
    if beyond.is_empty() {
        return if p_last < 0.05 { AcfShape::Together } else { AcfShape::None };
    }
    // With many lags checked, a few cross by luck alone: when lag 1 does not, the test of them all
    // finds nothing and the crossings are no more than chance gives, the readings read as independent.
    if beyond[0] != 1 && p_last >= 0.05 && beyond.len() <= chance_crossings(rows.len().saturating_sub(1)) {
        return AcfShape::Stray;
    }
    if beyond[0] == 1 {
        if r(1) < 0.0 {
            return AcfShape::Alternate;
        }
        // The run of positive lags beyond the limits from lag 1.
        let mut m = 1;
        while beyond.contains(&(m + 1)) && r(m + 1) > 0.0 {
            m += 1;
        }
        return if m >= 2 { AcfShape::Fade { last: r(m), m } } else { AcfShape::Neighbours };
    }
    let s = *beyond.iter().max_by(|a, b| r(**a).abs().total_cmp(&r(**b).abs())).unwrap_or(&beyond[0]);
    AcfShape::Late { s, rs: r(s) }
}

pub fn acf_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let n = f(&value["n"]);
    let lags = f(&value["lags"]);
    let difference = f(&value["difference"]);
    let all = rows(value);
    let first = all.first().cloned().unwrap_or(Value::Null);
    let last = all.last().cloned().unwrap_or(Value::Null);
    let p_last = f(&last["p"]);
    let beyond = beyond_lags(value, "r");

    let mut opening = vec![m(
        if lags == 1.0 { "plainCgAcfQuestionOne" } else { "plainCgAcfQuestion" },
        &[("name", name(meta, "name")), ("n", num("count", n)), ("lags", num("count", lags))],
    )];
    if difference > 0.0 {
        opening.push(m("plainCgDifference", &[("when", steps(difference as i64))]));
    }
    let mut plain = vec![join(opening)];
    let shape = acf_shape(value, &beyond, p_last);
    let independent = matches!(shape, AcfShape::None | AcfShape::Stray);
    let mut finding = vec![match shape {
        AcfShape::None => m("plainCgAcfNone", &[("p", p_value(p_last))]),
        AcfShape::Stray => m("plainCgAcfStray", &[("list", lag_list(&beyond)), ("lags", num("count", lags)), ("p", p_value(p_last))]),
        AcfShape::Together => p("plainCgAcfTogether"),
        AcfShape::Fade { last, m: steps } => {
            m("plainCgAcfFade", &[("r1", plain_r(&first["r"])), ("last", num("fixed4", last)), ("m", num("count", steps as f64))])
        }
        AcfShape::Neighbours => m("plainCgAcfNeighbours", &[("r1", plain_r(&first["r"]))]),
        AcfShape::Alternate => m("plainCgAcfAlternate", &[("r1", plain_r(&first["r"]))]),
        AcfShape::Late { s, rs } => m(
            if rs > 0.0 { "plainCgAcfLate" } else { "plainCgAcfLateOpposite" },
            &[("s", num("count", s as f64)), ("rs", num("fixed4", rs))],
        ),
    }];
    if !beyond.is_empty() && !independent {
        finding.push(m("plainCgAcfStandOut", &[("list", lag_list(&beyond))]));
    }
    plain.push(join(finding));
    if !independent {
        plain.push(if lags == 1.0 {
            m("plainCgAcfSureOne", &[("p", p_value(p_last)), ("chance", chance(p_last))])
        } else {
            m("plainCgAcfSure", &[("lags", num("count", lags)), ("p", p_value(p_last)), ("chance", chance(p_last))])
        });
    }
    let mut next = vec![p(match shape {
        AcfShape::None | AcfShape::Stray => "plainCgAcfNextNone",
        AcfShape::Alternate => "plainCgAcfNextAlternate",
        _ => "plainCgAcfNext",
    })];
    if n < 50.0 {
        next.push(m("plainCgFew", &[("n", num("count", n))]));
    }
    plain.push(join(next));

    let mut details = vec![m(
        "detailsCgAcfMethod",
        &[
            ("n", num("count", n)),
            ("mean", num("sig6", f(&value["mean"]))),
            ("lags", num("count", lags)),
            ("crit", num("fixed4", f(&value["tCritical"]))),
        ],
    )];
    if difference > 0.0 {
        details.push(m("detailsCgDifference", &[("d", num("count", difference)), ("n", num("count", n))]));
    }
    details.push(m(
        if meta["lagsGiven"] == json!(true) { "detailsCgLagsGiven" } else { "detailsCgLagsDefault" },
        &[("lags", num("count", lags))],
    ));
    let first_values = [("r1", detail_r(&first["r"])), ("t1", num("fixed2", f(&first["t"])))];
    details.push(if beyond.is_empty() {
        m("detailsCgAcfFirstNone", &first_values)
    } else {
        let mut values = first_values.to_vec();
        values.push(("list", lag_list(&beyond)));
        m("detailsCgAcfFirst", &values)
    });
    details.push(m("detailsCgLjungBox", &[("q", num("fixed2", f(&last["lbq"]))), ("lags", num("count", lags)), ("p", p_shown(p_last))]));
    details.push(p("detailsCgAcfShapes"));
    (plain, details)
}

// ---- Partial autocorrelation --------------------------------------------------------------------

pub fn pacf_readings(value: &Value) -> Vec<Value> {
    let beyond = beyond_lags(value, "phi");
    vec![if beyond.is_empty() { p("cgReadNone") } else { m("cgReadBeyond", &[("list", lag_list(&beyond))]) }]
}

pub fn pacf_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let n = f(&value["n"]);
    let lags = f(&value["lags"]);
    let difference = f(&value["difference"]);
    let all = rows(value);
    let beyond = beyond_lags(value, "phi");
    // The run of lags beyond the limits from lag 1, and the rest.
    let mut cut = 0;
    while beyond.contains(&(cut + 1)) {
        cut += 1;
    }
    let strays: Vec<i64> = beyond.iter().copied().filter(|k| *k > cut).collect();
    // Crossings past the cutoff that luck alone gives among the lags left, 19 times in 20.
    let by_chance = strays.len() <= chance_crossings((lags as usize).saturating_sub(cut as usize));

    let mut opening = vec![m("plainCgPacfQuestion", &[("name", name(meta, "name")), ("n", num("count", n)), ("lags", num("count", lags))])];
    if difference > 0.0 {
        opening.push(m("plainCgDifference", &[("when", steps(difference as i64))]));
    }
    let mut plain = vec![join(opening)];
    let phi1 = all.first().map_or(f64::NAN, |row| f(&row["phi"]));
    let mut finding = Vec::new();
    if cut == 1 {
        finding.push(m("plainCgPacfCutOne", &[("phi1", num("fixed4", phi1))]));
    } else if cut > 1 {
        let values: Vec<Value> = all.iter().take(cut as usize).map(|row| plain_r(&row["phi"])).collect();
        finding.push(m("plainCgPacfCut", &[("p", num("count", cut as f64)), ("values", list(values))]));
    } else if beyond.is_empty() {
        finding.push(p("plainCgPacfNone"));
    } else if by_chance {
        let key = if beyond.len() == 1 { "plainCgPacfChanceOne" } else { "plainCgPacfChance" };
        finding.push(m(key, &[("list", lag_list(&beyond)), ("lags", num("count", lags))]));
    } else {
        finding.push(m("plainCgPacfScattered", &[("list", lag_list(&beyond))]));
    }
    if cut > 0 && !strays.is_empty() {
        let key = match (by_chance, strays.len()) {
            (false, _) => "plainCgPacfStrayMany",
            (true, 1) => "plainCgPacfStrayOne",
            (true, _) => "plainCgPacfStray",
        };
        finding.push(m(key, &[("list", lag_list(&strays)), ("lags", num("count", lags))]));
    }
    // No memory beyond what luck gives: read as no memory at all.
    let quiet = cut == 0 && by_chance;
    finding.push(m("plainCgPacfLines", &[("limit", num("fixed4", f(&value["limit"])))]));
    plain.push(join(finding));
    let mut next = vec![if cut == 1 {
        p("plainCgPacfNextCutOne")
    } else if cut > 0 {
        m("plainCgPacfNextCut", &[("p", num("count", cut as f64))])
    } else if quiet {
        p("plainCgPacfNextNone")
    } else {
        p("plainCgPacfNextScattered")
    }];
    if n < 50.0 {
        next.push(m("plainCgFew", &[("n", num("count", n))]));
    }
    plain.push(join(next));

    let mut details = vec![m(
        "detailsCgPacfMethod",
        &[
            ("n", num("count", n)),
            ("mean", num("sig6", f(&value["mean"]))),
            ("lags", num("count", lags)),
            ("se", num("fixed4", f(&value["se"]))),
            ("limit", num("fixed4", f(&value["limit"]))),
        ],
    )];
    if difference > 0.0 {
        details.push(m("detailsCgDifference", &[("d", num("count", difference)), ("n", num("count", n))]));
    }
    details.push(m(
        if meta["lagsGiven"] == json!(true) { "detailsCgLagsGiven" } else { "detailsCgLagsDefault" },
        &[("lags", num("count", lags))],
    ));
    details.push(if beyond.is_empty() {
        m("detailsCgPacfFirstNone", &[("phi1", num("fixed4", phi1))])
    } else {
        m("detailsCgPacfFirst", &[("phi1", num("fixed4", phi1)), ("list", lag_list(&beyond))])
    });
    details.push(p("detailsCgPacfShapes"));
    (plain, details)
}

// ---- Cross correlation ----------------------------------------------------------------------------

pub fn ccf_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let mut out = vec![m("cgReadConvention", &[("x", name(meta, "x")), ("y", name(meta, "y"))])];
    if let Some((k, r)) = peak(value) {
        out.push(m("cgReadPeak", &[("r", num("fixed4", r)), ("lag", num("number", k as f64))]));
    }
    let beyond = beyond_lags(value, "r");
    out.push(if beyond.is_empty() { p("cgReadNone") } else { m("cgReadBeyond", &[("list", lag_list(&beyond))]) });
    out
}

pub fn ccf_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let n = f(&value["n"]);
    let lags = f(&value["lags"]);
    let difference = f(&value["difference"]);
    let limit = f(&value["limit"]);
    let (x, y) = (name(meta, "x"), name(meta, "y"));
    let beyond = beyond_lags(value, "r");
    let (k, r) = peak(value).unwrap_or((0, f64::NAN));

    let mut opening =
        vec![m("plainCgCcfQuestion", &[("x", x.clone()), ("y", y.clone()), ("n", num("count", n)), ("when", steps(lags as i64))])];
    if difference > 0.0 {
        opening.push(m("plainCgDifference", &[("when", steps(difference as i64))]));
    }
    let mut plain = vec![join(opening)];
    let mut finding = Vec::new();
    if r.abs() > limit {
        let values = [("x", x.clone()), ("y", y.clone()), ("when", steps(k.abs())), ("r", num("fixed4", r))];
        finding.push(match k {
            k if k < 0 => m("plainCgCcfFirstLeads", &values),
            k if k > 0 => m("plainCgCcfSecondLeads", &values),
            _ => m("plainCgCcfSameTime", &[("r", num("fixed4", r))]),
        });
        finding.push(p(if r > 0.0 { "plainCgCcfSameWay" } else { "plainCgCcfOpposite" }));
        finding.push(m("plainCgCcfLines", &[("limit", num("fixed4", limit))]));
        let others: Vec<i64> = beyond.iter().copied().filter(|lag| *lag != k).collect();
        if !others.is_empty() {
            finding.push(m("plainCgCcfOthers", &[("list", lag_list(&others))]));
        }
    } else {
        finding.push(m("plainCgCcfNone", &[("limit", num("fixed4", limit)), ("r", num("fixed4", r)), ("k", num("number", k as f64))]));
    }
    plain.push(join(finding));
    let mut next = Vec::new();
    if difference == 0.0 && beyond.len() * 3 > rows(value).len() {
        next.push(p("plainCgCcfTrend"));
    }
    if r.abs() > limit {
        // The series that leads is the one to change on purpose: the first at a negative lag.
        next.push(match k {
            k if k < 0 => m("plainCgCcfCaution", &[("leader", x.clone()), ("follower", y.clone())]),
            k if k > 0 => m("plainCgCcfCaution", &[("leader", y.clone()), ("follower", x.clone())]),
            _ => p("plainCgCcfCautionSame"),
        });
    }
    if n < 50.0 {
        next.push(m("plainCgFew", &[("n", num("count", n))]));
    }
    if !next.is_empty() {
        plain.push(join(next));
    }

    let mut details = vec![m(
        "detailsCgCcfMethod",
        &[("n", num("count", n)), ("lags", num("count", lags)), ("limit", num("fixed4", limit)), ("x", x), ("y", y)],
    )];
    if difference > 0.0 {
        details.push(m("detailsCgDifference", &[("d", num("count", difference)), ("n", num("count", n))]));
    }
    details.push(m(
        if meta["lagsGiven"] == json!(true) { "detailsCgCcfLagsGiven" } else { "detailsCgCcfLagsDefault" },
        &[("lags", num("count", lags))],
    ));
    let peak_values = [("r", num("fixed4", r)), ("k", num("number", k as f64))];
    details.push(if beyond.is_empty() {
        m("detailsCgCcfPeakNone", &peak_values)
    } else {
        let mut values = peak_values.to_vec();
        values.push(("list", lag_list(&beyond)));
        m("detailsCgCcfPeak", &values)
    });
    details.push(p("detailsCgCcfPrewhiten"));
    (plain, details)
}
