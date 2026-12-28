//! Repairable systems' words (P11): its tables, graphs and readings, In plain words and The details.

use serde_json::{Value, json};

use super::regression::ALPHA;
use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value, share};

/// The most groups and ages In plain words names one by one.
const MOST_NAMED: usize = 5;

/// The most ages the table of two groups' difference lists.
pub const MOST_DIFFERENCES: usize = 50;

/// Repairs below which a pattern in them is rough.
const FEW_REPAIRS: usize = 10;

words! {
    // The tables.
    repairSystemsCaption: "Systems followed: {name}", "Sistemas observados: {name}";
    repairSystems: "Systems", "Sistemas";
    repairRepairs: "Repairs", "Reparaciones";
    repairObserved: "Total time observed", "Tiempo total observado";
    repairLongest: "Longest watch", "Observación más larga";
    repairToRepair: "Watched until their last repair", "Observados hasta su última reparación";
    repairPowerCaption: "Power law process, {method}", "Proceso de ley de potencia, {method}";
    repairPoissonCaption: "Constant rate of repair (homogeneous Poisson process)", "Tasa de reparación constante (proceso de Poisson homogéneo)";
    repairMethodMl: "by maximum likelihood", "por máxima verosimilitud";
    repairMethodConditional: "conditional on the number of repairs", "condicional al número de reparaciones";
    repairMethodLs: "by least squares", "por mínimos cuadrados";
    repairQuantity: "Parameter", "Parámetro";
    repairShape: "Shape", "Forma";
    repairScale: "Scale", "Escala";
    repairMtbf: "Mean time between repairs", "Tiempo medio entre reparaciones";
    repairRate: "Repairs per unit of time", "Reparaciones por unidad de tiempo";
    repairEstimate: "Estimate", "Estimación";
    repairSe: "SE", "EE";
    repairLogL: "Log-likelihood", "Log-verosimilitud";
    repairAtCaption: "What to expect of one system at an age", "Lo que se espera de un sistema a cierta edad";
    repairAge: "Age", "Edad";
    repairExpected: "Repairs by then", "Reparaciones hasta entonces";
    repairAheadCaption: "Repairs to expect in the next {ahead}, all the systems together", "Reparaciones esperadas en los próximos {ahead}, todos los sistemas juntos";
    repairExactCaption: "Exact limits", "Límites exactos";
    repairCurrentRate: "Repairs per unit of time at the end of the watch", "Reparaciones por unidad de tiempo al final de la observación";
    repairCurrentMtbf: "Mean time between repairs at the end of the watch", "Tiempo medio entre reparaciones al final de la observación";
    repairTrendCaption: "Tests of trend, against repairs at a constant rate", "Pruebas de tendencia, contra reparaciones a tasa constante";
    repairTest: "Test", "Prueba";
    repairMilPooled: "MIL-HDBK-189, pooled", "MIL-HDBK-189, combinada";
    repairLaplacePooled: "Laplace, pooled", "Laplace, combinada";
    repairMilTtt: "MIL-HDBK-189, total time on test", "MIL-HDBK-189, tiempo total en prueba";
    repairLaplaceTtt: "Laplace, total time on test", "Laplace, tiempo total en prueba";
    repairAdTtt: "Anderson-Darling, total time on test", "Anderson-Darling, tiempo total en prueba";
    repairStatistic: "Statistic", "Estadístico";
    repairAlikeCaption: "Whether the systems are alike", "Si los sistemas se parecen";
    repairEqualShapes: "Equal shapes", "Formas iguales";
    repairEqualRates: "Equal rates", "Tasas iguales";
    repairChi: "Chi-square", "Chi-cuadrada";
    repairMcfCaption: "Mean cumulative number of repairs a system", "Número medio acumulado de reparaciones por sistema";
    repairCostCaption: "Mean cumulative {name} a system", "{name} medio acumulado por sistema";
    repairWatched: "Still watched", "Aún observados";
    repairMean: "Mean by then", "Media hasta entonces";
    repairDifferenceCaption: "Difference between the groups: {a} less {b}", "Diferencia entre los grupos: {a} menos {b}";
    repairDifference: "Difference", "Diferencia";
    repairSameCaption: "Whether {a} and {b} need repairs alike", "Si {a} y {b} necesitan reparaciones por igual";
    repairSame: "One mean cumulative function", "Una sola función media acumulada";
    repairWhole: "All systems", "Todos los sistemas";

    // The readings.
    repairEquation: "Expected repairs of one system by age t: (t/{scale})^{shape}.", "Reparaciones esperadas de un sistema hasta la edad t: (t/{scale})^{shape}.";
    repairEquationOf: "{group}: expected repairs of one system by age t: (t/{scale})^{shape}.", "{group}: reparaciones esperadas de un sistema hasta la edad t: (t/{scale})^{shape}.";
    repairEndReading: "{ended} in {status} means the end of a system's watch; every other value, a repair. A system with no such row was watched until its last repair.", "{ended} en {status} significa el fin de la observación de un sistema; cualquier otro valor, una reparación. Un sistema sin esa fila se observó hasta su última reparación.";
    repairNoEndReading: "No column says when the watch of each system ended, so each is taken as watched until its last repair.", "Ninguna columna dice cuándo terminó la observación de cada sistema, así que cada uno se toma como observado hasta su última reparación.";
    repairShapeReading: "A shape above 1 means repairs come closer together with age, below 1 further apart, and 1 a steady pace.", "Una forma mayor que 1 significa que las reparaciones se juntan con la edad, menor que 1 que se separan, y 1 un paso constante.";
    repairCutReading: "The table of the mean shows {shown} of its {count} ages, evenly spread; the graph draws them all.", "La tabla de la media muestra {shown} de sus {count} edades, repartidas de manera pareja; la gráfica las dibuja todas.";
    repairDifferenceCutReading: "The table of the difference shows {shown} of its {count} ages, evenly spread; the graph draws them all.", "La tabla de la diferencia muestra {shown} de sus {count} edades, repartidas de manera pareja; la gráfica las dibuja todas.";
    repairOneReading: "One system alone shows no spread between systems, so the mean has no limits.", "Un solo sistema no muestra variación entre sistemas, así que la media no lleva límites.";

    // The graphs.
    repairMcfTitle: "Mean cumulative repairs a system", "Reparaciones medias acumuladas por sistema";
    repairCostTitle: "Mean cumulative {name} a system", "{name} medio acumulado por sistema";
    repairMcfKey: "The steps are the mean over the systems still watched at each age; dashed, the limits (for one group) or the fitted model.", "Los escalones son la media de los sistemas aún observados a cada edad; punteados, los límites (con un solo grupo) o el modelo ajustado.";
    repairMcfAxis: "Repairs a system", "Reparaciones por sistema";
    repairModelLine: "Model", "Modelo";
    repairModelOf: "{group}, model", "{group}, modelo";
    repairLimitsLine: "{level}% limits", "Límites al {level}%";
    repairObservedLine: "Observed", "Observado";
    repairDifferenceTitle: "{a} less {b}", "{a} menos {b}";
    repairDifferenceAxis: "Difference in the mean", "Diferencia de las medias";
    repairDifferenceKey: "Where the dashed limits leave out 0, the groups' means stand apart at that age.", "Donde los límites punteados dejan fuera el 0, las medias de los grupos se separan a esa edad.";
    repairEventsTitle: "The life of each system", "La vida de cada sistema";
    repairEventsAxis: "System, by name", "Sistema, por nombre";
    repairEventsGroupsAxis: "System, by group and name", "Sistema, por grupo y nombre";
    repairEventsKey: "Each line is a system for as long as it was watched, and each point a repair.", "Cada línea es un sistema mientras se observó, y cada punto una reparación.";
    repairEventsCut: "Each line is a system for as long as it was watched, and each point a repair; the first {shown} of {count} systems.", "Cada línea es un sistema mientras se observó, y cada punto una reparación; los primeros {shown} de {count} sistemas.";
    repairTttTitle: "Total time on test", "Tiempo total en prueba";
    repairTttX: "Share of the repairs", "Proporción de las reparaciones";
    repairTttY: "Share of the total time on test", "Proporción del tiempo total en prueba";
    repairTttKey: "Repairs at a steady pace follow the diagonal; below it, they come early and then thin out; above it, they crowd toward the end.", "Las reparaciones a paso constante siguen la diagonal; por debajo de ella, llegan pronto y luego escasean; por encima, se amontonan hacia el final.";
    repairSteadyLine: "Steady pace", "Paso constante";

    // The glossary.
    repairMcfTerm: "Mean cumulative function", "Función media acumulada";
    glossaryRepairMcf: "How many repairs (or how much cost) a system has had by each age, averaged over the systems watched that long.", "Cuántas reparaciones (o cuánto costo) ha tenido un sistema hasta cada edad, en promedio de los sistemas observados hasta entonces.";
    repairPowerTerm: "Power law process", "Proceso de ley de potencia";
    glossaryRepairPower: "A model in which a repair gets a system going again just as worn as it was, and the rate of repair follows a power of its age; its shape says whether that rate rises or falls.", "Un modelo en que una reparación pone a funcionar el sistema tan gastado como estaba, y la tasa de reparación sigue una potencia de su edad; su forma dice si esa tasa sube o baja.";
    repairMtbfTerm: "Mean time between repairs", "Tiempo medio entre reparaciones";
    glossaryRepairMtbf: "One over the rate of repair at an age: how far apart repairs would come if the system stayed as it is then.", "Uno entre la tasa de reparación a una edad: qué tan separadas llegarían las reparaciones si el sistema se quedara como está entonces.";
    repairTttTerm: "Total time on test", "Tiempo total en prueba";
    glossaryRepairTtt: "The use of all the systems added up by the age of a repair; at a steady pace, repairs spread evenly over it.", "El uso de todos los sistemas sumado hasta la edad de una reparación; a paso constante, las reparaciones se reparten parejo sobre él.";

    // In plain words.
    plainRepairAskOne: "You asked how often this system needs a repair as it ages, by {time}. StatLab followed it up to {end}. Repairs seen: {repairs}.", "Preguntaste con qué frecuencia este sistema necesita una reparación conforme envejece, según {time}. StatLab lo siguió hasta {end}. Reparaciones vistas: {repairs}.";
    plainRepairAsk: "You asked how often these systems need a repair as they age, by {time}. StatLab followed {systems} of them, up to {end} for the one watched longest, and counted each only for as long as it was watched. Repairs seen in all: {repairs}.", "Preguntaste con qué frecuencia estos sistemas necesitan una reparación conforme envejecen, según {time}. StatLab siguió {systems} de ellos, hasta {end} el que más se observó, y contó cada uno solo mientras se observó. Reparaciones vistas en total: {repairs}.";
    plainRepairAskGroups: "They are told apart by {group}: {list}.", "Se distinguen por {group}: {list}.";
    plainRepairOf: "{group}: {text}", "{group}: {text}";
    plainRepairMean: "by {age}, a system had needed {mean} repairs on average (likely between {low} and {high}).", "hasta {age}, un sistema había necesitado {mean} reparaciones en promedio (probablemente entre {low} y {high}).";
    plainRepairMeanBare: "by {age}, a system had needed {mean} repairs on average.", "hasta {age}, un sistema había necesitado {mean} reparaciones en promedio.";
    plainRepairCost: "by {age}, a system had run up {mean} of {name} on average (likely between {low} and {high}).", "hasta {age}, un sistema había acumulado {mean} de {name} en promedio (probablemente entre {low} y {high}).";
    plainRepairCostBare: "by {age}, a system had run up {mean} of {name} on average.", "hasta {age}, un sistema había acumulado {mean} de {name} en promedio.";
    plainRepairSoFar: "So far", "Hasta ahora";
    plainRepairLuck: "If repairs came at a steady pace, no more likely at one age than at another, the chance of a drift at least as strong as the one seen (the p-value) would be {p}: luck alone would give it {chance}.", "Si las reparaciones llegaran a paso constante, sin ser más probables a una edad que a otra, la probabilidad de una deriva al menos tan fuerte como la vista (el valor p) sería {p}: el azar solo la daría {chance}.";
    plainRepairWorse: "That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that the pace changes: repairs come closer together with age, as in something wearing out.", "Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que el paso cambia: las reparaciones se juntan con la edad, como en algo que se desgasta.";
    plainRepairBetter: "That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that the pace changes: repairs come further apart with age, so the trouble is easing.", "Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que el paso cambia: las reparaciones se separan con la edad, así que el problema va cediendo.";
    plainRepairSteady: "That is not rarer than the usual cutoff of {cutoff}, so there is no clear sign that the pace changes with age, though that is not proof that it is steady.", "Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal clara de que el paso cambie con la edad, aunque eso no prueba que sea constante.";
    plainRepairUneven: "Even so, the repairs are not spread evenly: they bunch up at some ages more than luck would do (the chance of that is {p}). Look at the graph of the mean for where it steepens.", "Aun así, las reparaciones no se reparten de manera pareja: se juntan en algunas edades más de lo que haría el azar (la probabilidad de eso es {p}). Mira en la gráfica de la media dónde se empina.";
    plainRepairNone: "no repair was seen.", "no se vio ninguna reparación.";
    plainRepairAt: "at an age of {age}, a system can be expected to need a repair about once every {mtbf} (likely between {low} and {high}).", "a una edad de {age}, se puede esperar que un sistema necesite una reparación más o menos cada {mtbf} (probablemente entre {low} y {high}).";
    plainRepairAtBare: "at an age of {age}, a system can be expected to need a repair about once every {mtbf}.", "a una edad de {age}, se puede esperar que un sistema necesite una reparación más o menos cada {mtbf}.";
    plainRepairEvery: "a system needs a repair about once every {mtbf} on average (likely between {low} and {high}).", "un sistema necesita una reparación más o menos cada {mtbf} en promedio (probablemente entre {low} y {high}).";
    plainRepairEveryNone: "with no repair seen, all that can be said is that they come further apart than {low} on average, very likely.", "sin ninguna reparación vista, solo se puede decir que llegan más separadas que {low} en promedio, muy probablemente.";
    plainRepairByModel: "By the pattern fitted", "Según el patrón ajustado";
    plainRepairMisfit: "That average takes the pace to be steady, which the repairs above speak against, so it hides the change: choose the model in which the pace changes with age.", "Ese promedio toma el paso como constante, y las reparaciones de arriba hablan en contra, así que esconde el cambio: elige el modelo en que el paso cambia con la edad.";
    plainRepairAhead: "over the next {ahead}, expect about {n} repairs, all its systems together (the average to expect is likely between {low} and {high}, and the count itself will land around it).", "en los próximos {ahead}, espera unas {n} reparaciones, con todos sus sistemas juntos (el promedio que se espera está probablemente entre {low} y {high}, y la cuenta misma caerá alrededor).";
    plainRepairAheadBare: "over the next {ahead}, expect about {n} repairs, all its systems together.", "en los próximos {ahead}, espera unas {n} reparaciones, con todos sus sistemas juntos.";
    plainRepairRanges: "Ranges worked out this way hold the true value in {share} studies like this one.", "Los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainRepairFew: "With so few repairs, fewer than {few}, all this is rough and may move a good deal with the next ones.", "Con tan pocas reparaciones, menos de {few}, todo esto es aproximado y puede moverse bastante con las siguientes.";
    plainRepairUnlikeShapes: "The systems do not all age in the same way: luck alone would make them differ this much {chance}. The pattern above blends them, so look in the graph of each system's life for those whose repairs crowd together, and ask what is different about them.", "No todos los sistemas envejecen igual: el azar solo los haría diferir así {chance}. El patrón de arriba los mezcla, así que busca en la gráfica de la vida de cada sistema aquellos cuyas reparaciones se amontonan, y pregunta qué tienen de distinto.";
    plainRepairUnlikeRates: "Some systems need repairs more often than others: luck alone would make them differ this much {chance}. The average above blends them, so look in the graph of each system's life for the ones with the most repairs, and ask what is different about them.", "Algunos sistemas necesitan reparaciones más seguido que otros: el azar solo los haría diferir así {chance}. El promedio de arriba los mezcla, así que busca en la gráfica de la vida de cada sistema los que tienen más reparaciones, y pregunta qué tienen de distinto.";
    plainRepairGap: "By {age}, a system of {a} had needed {d} more on average than one of {b}.", "Hasta {age}, un sistema de {a} había necesitado {d} más en promedio que uno de {b}.";
    plainRepairGapNone: "By {age}, a system of {a} had needed as much on average as one of {b}.", "Hasta {age}, un sistema de {a} había necesitado en promedio lo mismo que uno de {b}.";
    plainRepairGapReal: "If both groups needed repairs alike, a gap this strong would come from luck alone {chance}, rarer than the usual cutoff of {cutoff}: the data give good reason to conclude that the two groups differ.", "Si ambos grupos necesitaran reparaciones por igual, una diferencia así de fuerte saldría solo por azar {chance}, más raro que el umbral usual de {cutoff}: los datos dan buenas razones para concluir que los dos grupos difieren.";
    plainRepairGapLuck: "If both groups needed repairs alike, a gap this strong would come from luck alone {chance}, not rarer than the usual cutoff of {cutoff}: the data cannot tell the two groups apart, though that is not proof that they are alike.", "Si ambos grupos necesitaran reparaciones por igual, una diferencia así de fuerte saldría solo por azar {chance}, no más raro que el umbral usual de {cutoff}: los datos no pueden distinguir los dos grupos, aunque eso no prueba que sean iguales.";
    plainRepairNextWorse: "Next: find what is wearing out, and weigh an overhaul or a replacement against the repairs to come, since a repair that only gets a system going leaves it as worn as it was.", "Siguiente paso: encuentra qué se está desgastando, y compara un reacondicionamiento o un reemplazo con las reparaciones que vienen, porque una reparación que solo pone a funcionar el sistema lo deja tan gastado como estaba.";
    plainRepairNextWorseOf: "Next, for {list}: find what is wearing out, and weigh an overhaul or a replacement against the repairs to come, since a repair that only gets a system going leaves it as worn as it was.", "Siguiente paso, para {list}: encuentra qué se está desgastando, y compara un reacondicionamiento o un reemplazo con las reparaciones que vienen, porque una reparación que solo pone a funcionar el sistema lo deja tan gastado como estaba.";
    plainRepairNextBetter: "Next: find out what made the trouble ease, whether running in, better repairs or a change in use, so that you can keep it and carry it over to other systems.", "Siguiente paso: averigua qué hizo ceder el problema, si el asentamiento, mejores reparaciones o un cambio en el uso, para conservarlo y llevarlo a otros sistemas.";
    plainRepairNextBetterOf: "Next, for {list}: find out what made the trouble ease, whether running in, better repairs or a change in use, so that you can keep it and carry it over to the others.", "Siguiente paso, para {list}: averigua qué hizo ceder el problema, si el asentamiento, mejores reparaciones o un cambio en el uso, para conservarlo y llevarlo a los demás.";
    plainRepairNextSteady: "Next: as far as these repairs show, a system is no worse for its age, so replacing it for its age alone would gain little; look into what causes each failure, and keep recording, since more repairs would show a change sooner.", "Siguiente paso: hasta donde muestran estas reparaciones, un sistema no está peor por su edad, así que reemplazarlo solo por ella ganaría poco; investiga qué causa cada falla y sigue registrando, porque más reparaciones mostrarían antes un cambio.";

    // The details.
    detailsRepairPower: "Power law (Crow-AMSAA) process, a nonhomogeneous Poisson process with u(t) = (β/θ)(t/θ)^(β − 1) and Λ(t) = (t/θ)^β expected repairs by age t: {method}. {text}", "Proceso de ley de potencia (Crow-AMSAA), un proceso de Poisson no homogéneo con u(t) = (β/θ)(t/θ)^(β − 1) y Λ(t) = (t/θ)^β reparaciones esperadas hasta la edad t: {method}. {text}";
    detailsRepairMl: "β̂ solves 1/β = mean ln(L/tᵢⱼ) − Σwᵢln(L/Tᵢ)/Σwᵢ with wᵢ = (Tᵢ/L)^β and L the longest watch, and θ̂ makes the {n} repairs seen the number expected; the covariance is the inverse of the observed information", "β̂ resuelve 1/β = media de ln(L/tᵢⱼ) − Σwᵢln(L/Tᵢ)/Σwᵢ con wᵢ = (Tᵢ/L)^β y L la observación más larga, y θ̂ hace que las {n} reparaciones vistas sean las esperadas; la covarianza es la inversa de la información observada";
    detailsRepairConditional: "given each system's number of repairs, β̂ = M/ΣΣ ln(Tᵢ/tᵢⱼ), M = {m} the repairs that did not end a watch, whose limits are exact by chi-square; θ̂ makes the {n} repairs seen the number expected", "dado el número de reparaciones de cada sistema, β̂ = M/ΣΣ ln(Tᵢ/tᵢⱼ), con M = {m} las reparaciones que no terminaron una observación, cuyos límites son exactos por chi-cuadrada; θ̂ hace que las {n} reparaciones vistas sean las esperadas";
    detailsRepairLs: "the line of ln(Nᵢ(t)/t) on ln t over the {n} repairs (Duane's plot), which gives no standard errors, since the points of one system are not independent", "la recta de ln(Nᵢ(t)/t) sobre ln t en las {n} reparaciones (la gráfica de Duane), que no da errores estándar, porque los puntos de un mismo sistema no son independientes";
    detailsRepairEstimates: "β̂ = {shape}, θ̂ = {scale}, λ̂ = θ̂^(−β̂) = {lambda}.", "β̂ = {shape}, θ̂ = {scale}, λ̂ = θ̂^(−β̂) = {lambda}.";
    detailsRepairEstimatesL: "β̂ = {shape}, θ̂ = {scale}, λ̂ = θ̂^(−β̂) = {lambda}, ln L = {ll}.", "β̂ = {shape}, θ̂ = {scale}, λ̂ = θ̂^(−β̂) = {lambda}, ln L = {ll}.";
    detailsRepairLimits: "Every other limit is estimate·exp(±z·SE/estimate) at {level}%, with SE by the delta method.", "Todos los demás límites son estimación·exp(±z·EE/estimación) al {level}%, con el EE por el método delta.";
    detailsRepairExact: "Given the repairs, 2β·ΣΣ ln(Tᵢ/tᵢⱼ) follows a chi-square on {df} degrees of freedom, so β has the exact {level}% limits {low} to {high}, and (M − 1)/ΣΣ ln(Tᵢ/tᵢⱼ) = {unbiased} is unbiased.", "Dadas las reparaciones, 2β·ΣΣ ln(Tᵢ/tᵢⱼ) sigue una chi-cuadrada con {df} grados de libertad, así que β tiene los límites exactos al {level}% de {low} a {high}, y (M − 1)/ΣΣ ln(Tᵢ/tᵢⱼ) = {unbiased} es insesgado.";
    detailsRepairExactOne: "Given the repair, 2β·ΣΣ ln(Tᵢ/tᵢⱼ) follows a chi-square on {df} degrees of freedom, so β has the exact {level}% limits {low} to {high}.", "Dada la reparación, 2β·ΣΣ ln(Tᵢ/tᵢⱼ) sigue una chi-cuadrada con {df} grados de libertad, así que β tiene los límites exactos al {level}% de {low} a {high}.";
    detailsRepairCurrentTime: "The rate at the end of the one system's watch has exact limits too (Crow 1982): given Σ ln(T/tᵢ) = s, the number of repairs n has a chance proportional to (T·u(T)·s)ⁿ/(n!(n − 1)!).", "La tasa al final de la observación del único sistema también tiene límites exactos (Crow 1982): dado Σ ln(T/tᵢ) = s, el número de reparaciones n tiene una probabilidad proporcional a (T·u(T)·s)ⁿ/(n!(n − 1)!).";
    detailsRepairCurrentFailure: "The rate at the last repair has exact limits too (Crow 1982): 4·T·u(T)·Σ ln(T/tᵢ) is the product of independent chi-squares on 2n and 2(n − 1) degrees of freedom.", "La tasa en la última reparación también tiene límites exactos (Crow 1982): 4·T·u(T)·Σ ln(T/tᵢ) es el producto de chi-cuadradas independientes con 2n y 2(n − 1) grados de libertad.";
    detailsRepairPoisson: "Homogeneous Poisson process: rate = N/ΣTᵢ = {n}/{time}, with chi-square limits on 2N degrees of freedom below and {high} above ({why}).", "Proceso de Poisson homogéneo: tasa = N/ΣTᵢ = {n}/{time}, con límites chi-cuadrada con 2N grados de libertad abajo y {high} arriba ({why}).";
    detailsRepairPoissonFailure: "every watch ended at a repair", "toda observación terminó en una reparación";
    detailsRepairPoissonTime: "a watch ended without one, so 2 more", "una observación terminó sin ella, así que 2 más";
    detailsRepairMcf: "Mean cumulative function: M̂(t) = Σ d(tₖ)/n(tₖ) over the ages of repair up to t, d the repairs then and n the systems still watched, with no model behind it. SE² is Lawless and Nadeau's (1995) robust variance Σᵢ[Σₖ (dᵢ(tₖ) − d̄(tₖ))/n(tₖ)]², which allows for repairs of one system that go together, as common quality software gives it, and the limits are M̂·exp(±z·SE/M̂) at {level}%. It holds if the reasons a watch ended have nothing to do with the repairs.", "Función media acumulada: M̂(t) = Σ d(tₖ)/n(tₖ) sobre las edades de reparación hasta t, con d las reparaciones entonces y n los sistemas aún observados, sin un modelo detrás. EE² es la varianza robusta de Lawless y Nadeau (1995), Σᵢ[Σₖ (dᵢ(tₖ) − d̄(tₖ))/n(tₖ)]², que admite reparaciones de un mismo sistema que van juntas, como la da el software de calidad habitual, y los límites son M̂·exp(±z·EE/M̂) al {level}%. Vale si las razones por las que terminó una observación no tienen que ver con las reparaciones.";
    detailsRepairMcfOne: "Mean cumulative function: M̂(t) = Σ d(tₖ)/n(tₖ) over the ages of repair up to t, here the count of the one system's repairs, which carries no standard error.", "Función media acumulada: M̂(t) = Σ d(tₖ)/n(tₖ) sobre las edades de reparación hasta t, aquí la cuenta de reparaciones del único sistema, que no lleva error estándar.";
    detailsRepairTrend: "Trend against a constant rate, two-sided: MIL-HDBK-189's 2ΣΣ ln(Tᵢ/tᵢⱼ) = {chi} on {df} degrees of freedom (p = {p}), low when repairs crowd toward the end, and Laplace's z = {z} (p = {pz}), positive then. Pooled, each system may have a constant rate of its own.", "Tendencia contra una tasa constante, bilateral: 2ΣΣ ln(Tᵢ/tᵢⱼ) de MIL-HDBK-189 = {chi} con {df} grados de libertad (p = {p}), baja cuando las reparaciones se amontonan hacia el final, y z de Laplace = {z} (p = {pz}), positiva entonces. Combinadas, cada sistema puede tener su propia tasa constante.";
    detailsRepairTtt: "On the total time on test T(t) = Σ min(t, Tᵢ), where one rate for all is tested (Kvaløy and Lindqvist 1998): MIL-HDBK-189 p = {pm}, Laplace p = {pl} and Anderson-Darling A² = {a2} (p = {pa}, by its limiting distribution), which also sees a pace that rises and then falls.", "Sobre el tiempo total en prueba T(t) = Σ mín(t, Tᵢ), donde se prueba una sola tasa para todos (Kvaløy y Lindqvist 1998): MIL-HDBK-189 p = {pm}, Laplace p = {pl} y Anderson-Darling A² = {a2} (p = {pa}, por su distribución límite), que también ve un paso que sube y luego baja.";
    detailsRepairShapes: "Equal shapes by Bartlett's modified likelihood-ratio test on each system's conditional estimate: χ² = {chi} on {df} degrees of freedom, p = {p}.", "Formas iguales por la prueba de razón de verosimilitudes modificada de Bartlett sobre la estimación condicional de cada sistema: χ² = {chi} con {df} grados de libertad, p = {p}.";
    detailsRepairRates: "Equal rates by the likelihood-ratio test 2Σnᵢ ln(nᵢ/eᵢ), eᵢ the repairs expected of a system at the common rate: χ² = {chi} on {df} degrees of freedom, p = {p}.", "Tasas iguales por la prueba de razón de verosimilitudes 2Σnᵢ ln(nᵢ/eᵢ), con eᵢ las reparaciones esperadas de un sistema a la tasa común: χ² = {chi} con {df} grados de libertad, p = {p}.";
    detailsRepairDifference: "The groups' difference M̂₁(t) − M̂₂(t) has SE² = SE₁² + SE₂² and limits ±z·SE, up to {age}, the last age at which both are watched. Whether they are one function is Cook and Lawless's pseudo-score test U = Σw(d̄₁ − d̄₂), w = n₁n₂/(n₁ + n₂), on its robust variance: χ² = {chi} on 1 degree of freedom, p = {p}.", "La diferencia de los grupos M̂₁(t) − M̂₂(t) tiene EE² = EE₁² + EE₂² y límites ±z·EE, hasta {age}, la última edad a la que ambos se observan. Si son una sola función lo dice la prueba de pseudopuntaje de Cook y Lawless, U = Σw(d̄₁ − d̄₂), w = n₁n₂/(n₁ + n₂), sobre su varianza robusta: χ² = {chi} con 1 grado de libertad, p = {p}.";
    detailsRepairAssume: "The models take the systems as independent, repairs as instantaneous (or time as time in use) and minimal: a repaired system goes on as worn as it was. If a repair makes it as good as new, the times between repairs are lifetimes, to analyze as such.", "Los modelos toman los sistemas como independientes, las reparaciones como instantáneas (o el tiempo como tiempo de uso) y mínimas: un sistema reparado sigue tan gastado como estaba. Si una reparación lo deja como nuevo, los tiempos entre reparaciones son tiempos de vida, y se analizan como tales.";
    detailsRepairNumerics: "StatLab keeps the mean's variance in running sums in double-double arithmetic and finds β̂ by Newton's method within a bracket, every age taken against the longest watch. It reproduces the reliability growth examples of the NIST/SEMATECH e-Handbook of Statistical Methods (section 8.4.5), and every estimate and limit worked out by mpmath at 40 digits from the definitions, Nelson's valve seats of 41 diesel engines (1995) among them.", "StatLab lleva la varianza de la media en sumas corridas en aritmética de doble-doble y encuentra β̂ por el método de Newton dentro de un intervalo, con cada edad tomada contra la observación más larga. Reproduce los ejemplos de crecimiento de confiabilidad del e-Handbook of Statistical Methods de NIST/SEMATECH (sección 8.4.5), y cada estimación y límite calculados por mpmath a 40 dígitos desde las definiciones, entre ellos los asientos de válvula de 41 motores diésel de Nelson (1995).";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn whole(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}

fn count(n: usize) -> Value {
    num("count", n as f64)
}

/// The groups' names, or None with one group.
pub fn group_names(meta: &Value) -> Option<Vec<Value>> {
    let names = meta["groups"]["levels"].as_array()?;
    Some(names.clone())
}

/// The method of a power law's fit in words.
pub fn method_words(meta: &Value) -> Value {
    p(match meta["method"].as_str() {
        Some("conditional") => "repairMethodConditional",
        Some("least-squares") => "repairMethodLs",
        _ => "repairMethodMl",
    })
}

/// A message about one group, with its name in front when there are more.
fn about(name: Option<&Value>, lead: &str, text: Value) -> Value {
    m("plainRepairOf", &[("group", name.cloned().unwrap_or_else(|| p(lead))), ("text", text)])
}

/// The readings under the tables.
pub fn readings(meta: &Value, value: &Value, shown: usize) -> Vec<Value> {
    let mut readings = Vec::new();
    let names = group_names(meta);
    let groups: Vec<&Value> = value["groups"].as_array().into_iter().flatten().collect();
    if meta["model"].as_str() == Some("power-law") {
        for (g, group) in groups.iter().enumerate() {
            let (Some(shape), Some(scale)) = (f(&group["fit"]["shape"]["estimate"]), f(&group["fit"]["scale"]["estimate"])) else {
                continue;
            };
            let mut values = vec![("shape", num("sig6", shape)), ("scale", num("sig6", scale))];
            if let Some(names) = &names {
                values.push(("group", names[g].clone()));
            }
            readings.push(m(if names.is_some() { "repairEquationOf" } else { "repairEquation" }, &values));
        }
        readings.push(p("repairShapeReading"));
    }
    readings.push(match (meta["status"].as_str(), meta["ended"].as_str()) {
        (Some(status), Some(ended)) => m("repairEndReading", &[("ended", json!(ended)), ("status", json!(status))]),
        _ => p("repairNoEndReading"),
    });
    if groups.iter().any(|group| group["systems"].as_u64() == Some(1)) {
        readings.push(p("repairOneReading"));
    }
    let ages: usize = groups.iter().map(|group| group["mcf"]["time"].as_array().map_or(0, Vec::len)).sum();
    if shown < ages {
        readings.push(m("repairCutReading", &[("shown", count(shown)), ("count", count(ages))]));
    }
    let times = value["difference"]["time"].as_array().map_or(0, Vec::len);
    if times > MOST_DIFFERENCES {
        readings.push(m("repairDifferenceCutReading", &[("shown", count(MOST_DIFFERENCES)), ("count", count(times))]));
    }
    readings
}

/// What the repairs of one group say of their pace: the paragraph, and 1 when they come closer
/// together, −1 when further apart and 0 when no change shows.
fn pace(group: &Value) -> Option<(Vec<Value>, i32)> {
    let trend = &group["trend"];
    let tests = if trend["pooled"].is_object() { &trend["pooled"] } else { return None };
    let (p_of, chi, df) = (f(&tests["mil"]["p"])?, f(&tests["mil"]["chi"])?, f(&tests["mil"]["df"])?);
    let at = [("cutoff", cutoff(ALPHA))];
    let mut said = vec![m("plainRepairLuck", &[("p", p_value(p_of)), ("chance", chance(p_of))])];
    let way = if p_of >= ALPHA {
        0
    } else if chi < df {
        1
    } else {
        -1
    };
    said.push(m(["plainRepairBetter", "plainRepairSteady", "plainRepairWorse"][(way + 1) as usize], &at));
    if let Some(uneven) = f(&trend["ttt"]["ad"]["p"])
        && way == 0
        && uneven < ALPHA
    {
        said.push(m("plainRepairUneven", &[("p", p_value(uneven))]));
    }
    Some((said, way))
}

/// Repairable systems, in plain words and in detail.
pub fn repairable_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let names = group_names(meta);
    let groups: Vec<Value> = value["groups"].as_array().cloned().unwrap_or_default();
    let name_of = |g: usize| names.as_ref().and_then(|names| names.get(g));
    let (sig, short) = (|x: f64| num("sig6", x), |x: f64| num("sig4", x));
    let time = json!(meta["time"].as_str().unwrap_or_default());
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    let shown_level = num("number", f(&meta["level"]).unwrap_or(95.0));
    let power = meta["model"].as_str() == Some("power-law");
    let systems: usize = groups.iter().map(|group| whole(&group["systems"])).sum();
    let repairs: usize = groups.iter().map(|group| whole(&group["repairs"])).sum();
    let longest = groups.iter().filter_map(|group| f(&group["longest"])).fold(0.0, f64::max);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![if systems == 1 {
        m("plainRepairAskOne", &[("time", time.clone()), ("end", sig(longest)), ("repairs", count(repairs))])
    } else {
        m("plainRepairAsk", &[("time", time.clone()), ("systems", count(systems)), ("end", sig(longest)), ("repairs", count(repairs))])
    }];
    if let (Some(names), Some(group)) = (&names, meta["groups"]["name"].as_str()) {
        opening.push(m("plainRepairAskGroups", &[("group", json!(group)), ("list", list(names.clone()))]));
    }
    plain.push(join(opening));

    // Each group: what it has needed so far, whether the pace changes, and what to expect.
    let mut ways = Vec::new();
    let mut ranged = false;
    for (g, group) in groups.iter().enumerate() {
        let name = name_of(g);
        let mcf = &group["mcf"];
        let last = mcf["time"].as_array().map_or(0, Vec::len);
        let mut said = Vec::new();
        if last > 0 && (whole(&group["systems"]) > 1 || meta["cost"].is_string()) {
            let at = |key: &str| f(&mcf[key][last - 1]);
            if let (Some(age), Some(mean)) = (at("time"), at("mcf")) {
                let mut values = vec![("age", sig(age)), ("mean", short(mean))];
                let cost = meta["cost"].as_str();
                if let Some(cost) = cost {
                    values.push(("name", json!(cost)));
                }
                let key = if let (Some(low), Some(high)) = (at("lower"), at("upper")) {
                    ranged = true;
                    values.extend([("low", short(low)), ("high", short(high))]);
                    if cost.is_some() { "plainRepairCost" } else { "plainRepairMean" }
                } else if cost.is_some() {
                    "plainRepairCostBare"
                } else {
                    "plainRepairMeanBare"
                };
                said.push(about(name, "plainRepairSoFar", m(key, &values)));
            }
        } else if last == 0 {
            said.push(about(name, "plainRepairSoFar", p("plainRepairNone")));
        }
        let way = pace(group).map(|(words, way)| {
            said.extend(words);
            way
        });
        ways.extend(way.map(|way| (name, way)));
        // The model's own numbers.
        let fit = &group["fit"];
        for (i, at) in fit["at"].as_array().into_iter().flatten().take(if power { MOST_NAMED } else { 1 }).enumerate() {
            let (low, high) = (f(&at["mtbf"]["lower"]), f(&at["mtbf"]["upper"]));
            let Some(mtbf) = f(&at["mtbf"]["estimate"]) else {
                if let Some(low) = low {
                    said.push(about(name, "plainRepairByModel", m("plainRepairEveryNone", &[("low", short(low))])));
                }
                continue;
            };
            let mut values = vec![("mtbf", short(mtbf)), ("age", sig(f(&at["time"]).unwrap_or(f64::NAN)))];
            let key = if let (Some(low), Some(high)) = (low, high) {
                ranged = true;
                values.extend([("low", short(low)), ("high", short(high))]);
                if power { "plainRepairAt" } else { "plainRepairEvery" }
            } else {
                "plainRepairAtBare"
            };
            if !power {
                values.retain(|(key, _)| *key != "age");
            }
            let text = m(key, &values);
            said.push(about(name.filter(|_| i == 0), "plainRepairByModel", text));
        }
        if !power && way.is_some_and(|way| way != 0) {
            said.push(p("plainRepairMisfit"));
        }
        if let (Some(ahead), Some(expected)) = (f(&meta["ahead"]), f(&fit["ahead"]["estimate"])) {
            let mut values = vec![("ahead", sig(ahead)), ("n", short(expected))];
            let key = if let (Some(low), Some(high)) = (f(&fit["ahead"]["lower"]), f(&fit["ahead"]["upper"])) {
                values.extend([("low", short(low)), ("high", short(high))]);
                "plainRepairAhead"
            } else {
                "plainRepairAheadBare"
            };
            said.push(about(name, "plainRepairByModel", m(key, &values)));
        }
        if let Some(p_of) = f(&fit["equal"]["p"])
            && p_of < ALPHA
        {
            said.push(m(if power { "plainRepairUnlikeShapes" } else { "plainRepairUnlikeRates" }, &[("chance", chance(p_of))]));
        }
        if whole(&group["repairs"]) < FEW_REPAIRS && whole(&group["repairs"]) > 0 {
            said.push(m("plainRepairFew", &[("few", count(FEW_REPAIRS))]));
        }
        if g < MOST_NAMED && !said.is_empty() {
            plain.push(join(said));
        }
    }

    // The two groups against each other.
    let difference = &value["difference"];
    if let (Some([a, b]), Some(last)) =
        (names.as_deref(), difference["time"].as_array().map(Vec::len).filter(|&last| last > 0).map(|last| last - 1))
    {
        let mut said = Vec::new();
        if let (Some(age), Some(d)) = (f(&difference["time"][last]), f(&difference["difference"][last])) {
            let (more, less) = if d < 0.0 { (b, a) } else { (a, b) };
            let mut values = vec![("age", sig(age)), ("a", more.clone()), ("b", less.clone())];
            if d != 0.0 {
                values.push(("d", short(d.abs())));
            }
            said.push(m(if d == 0.0 { "plainRepairGapNone" } else { "plainRepairGap" }, &values));
        }
        if let Some(p_of) = f(&difference["test"]["p"]) {
            let key = if p_of < ALPHA { "plainRepairGapReal" } else { "plainRepairGapLuck" };
            said.push(m(key, &[("chance", chance(p_of)), ("cutoff", cutoff(ALPHA))]));
        }
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    if ranged {
        plain.push(m("plainRepairRanges", &[("share", share(level))]));
    }
    // What to do next, for the groups whose pace changes if there are groups.
    let going = |which: i32| -> Vec<(Option<&Value>, i32)> { ways.iter().copied().filter(|(_, way)| *way == which).collect() };
    let next = |of: Vec<(Option<&Value>, i32)>, alone: &str, named: &str| {
        let who: Vec<Value> = of.iter().filter_map(|(name, _)| name.cloned()).collect();
        if who.is_empty() { p(alone) } else { m(named, &[("list", list(who))]) }
    };
    let (worse, better) = (going(1), going(-1));
    plain.push(if !worse.is_empty() {
        next(worse, "plainRepairNextWorse", "plainRepairNextWorseOf")
    } else if !better.is_empty() {
        next(better, "plainRepairNextBetter", "plainRepairNextBetterOf")
    } else {
        p("plainRepairNextSteady")
    });

    // The details.
    let of_group = |g: usize, text: Value| match name_of(g) {
        Some(name) => m("plainRepairOf", &[("group", name.clone()), ("text", text)]),
        None => text,
    };
    for (g, group) in groups.iter().enumerate() {
        let fit = &group["fit"];
        let n = whole(&group["repairs"]);
        let before_end = n.saturating_sub(whole(&group["failureTruncated"]));
        let mut said = Vec::new();
        if power {
            let method = match meta["method"].as_str() {
                Some("conditional") => m("detailsRepairConditional", &[("m", count(before_end)), ("n", count(n))]),
                Some("least-squares") => m("detailsRepairLs", &[("n", count(n))]),
                _ => m("detailsRepairMl", &[("n", count(n))]),
            };
            let of = |value: &Value| num("sig6", f(value).unwrap_or(f64::NAN));
            let mut values =
                vec![("shape", of(&fit["shape"]["estimate"])), ("scale", of(&fit["scale"]["estimate"])), ("lambda", of(&fit["lambda"]))];
            let text = if let Some(ll) = f(&fit["logLikelihood"]) {
                values.push(("ll", num("fixed3", ll)));
                m("detailsRepairEstimatesL", &values)
            } else {
                m("detailsRepairEstimates", &values)
            };
            said.push(m("detailsRepairPower", &[("method", method), ("text", text)]));
            if meta["method"].as_str() != Some("least-squares") {
                said.push(m("detailsRepairLimits", &[("level", shown_level.clone())]));
            }
            if let (Some(low), Some(high)) = (f(&fit["exactShape"]["lower"]), f(&fit["exactShape"]["upper"])) {
                let mut values =
                    vec![("df", count(2 * before_end)), ("level", shown_level.clone()), ("low", short(low)), ("high", short(high))];
                let unbiased = f(&fit["unbiased"]);
                if let Some(unbiased) = unbiased {
                    values.push(("unbiased", short(unbiased)));
                }
                said.push(m(if unbiased.is_some() { "detailsRepairExact" } else { "detailsRepairExactOne" }, &values));
            }
            if fit["current"].is_object() {
                said.push(p(if whole(&group["failureTruncated"]) > 0 {
                    "detailsRepairCurrentFailure"
                } else {
                    "detailsRepairCurrentTime"
                }));
            }
        } else {
            let every = whole(&group["failureTruncated"]) == whole(&group["systems"]);
            said.push(m(
                "detailsRepairPoisson",
                &[
                    ("n", count(n)),
                    ("time", num("sig6", f(&group["observed"]).unwrap_or(f64::NAN))),
                    ("high", json!(if every { "2N" } else { "2N + 2" })),
                    ("why", p(if every { "detailsRepairPoissonFailure" } else { "detailsRepairPoissonTime" })),
                ],
            ));
        }
        let trend = &group["trend"];
        if let (Some(chi), Some(p_mil), Some(z), Some(p_z)) = (
            f(&trend["pooled"]["mil"]["chi"]),
            f(&trend["pooled"]["mil"]["p"]),
            f(&trend["pooled"]["laplace"]["z"]),
            f(&trend["pooled"]["laplace"]["p"]),
        ) {
            said.push(m(
                "detailsRepairTrend",
                &[
                    ("chi", num("fixed2", chi)),
                    ("df", count(whole(&trend["pooled"]["mil"]["df"]))),
                    ("p", p_shown(p_mil)),
                    ("z", num("fixed2", z)),
                    ("pz", p_shown(p_z)),
                ],
            ));
        }
        let ttt = &trend["ttt"];
        if let (Some(p_mil), Some(p_z), Some(a2), Some(p_ad)) =
            (f(&ttt["mil"]["p"]), f(&ttt["laplace"]["p"]), f(&ttt["ad"]["a2"]), f(&ttt["ad"]["p"]))
        {
            said.push(m(
                "detailsRepairTtt",
                &[("pm", p_shown(p_mil)), ("pl", p_shown(p_z)), ("a2", num("fixed3", a2)), ("pa", p_shown(p_ad))],
            ));
        }
        if let (Some(chi), Some(p_of)) = (f(&fit["equal"]["chi"]), f(&fit["equal"]["p"])) {
            said.push(m(
                if power { "detailsRepairShapes" } else { "detailsRepairRates" },
                &[("chi", num("fixed2", chi)), ("df", count(whole(&fit["equal"]["df"]))), ("p", p_shown(p_of))],
            ));
        }
        if g < MOST_NAMED {
            details.push(of_group(g, join(said)));
        }
    }
    details.push(if groups.iter().all(|group| whole(&group["systems"]) == 1) {
        p("detailsRepairMcfOne")
    } else {
        m("detailsRepairMcf", &[("level", shown_level)])
    });
    if let (Some(chi), Some(p_of), Some(age)) = (
        f(&difference["test"]["chi"]),
        f(&difference["test"]["p"]),
        difference["time"].as_array().and_then(|times| times.last()).and_then(f),
    ) {
        details.push(m("detailsRepairDifference", &[("age", sig(age)), ("chi", num("fixed2", chi)), ("p", p_shown(p_of))]));
    }
    details.push(p("detailsRepairAssume"));
    details.push(p("detailsRepairNumerics"));
    (plain, details)
}
