//! In plain words and The details for nonlinear regression (P11), with the words of its tables,
//! readings, plots and glossary, and what each curve of the catalog and its parameters are.

use serde_json::{Value, json};
use statlab_core::curve_fit::Algorithm;

use super::regression::ALPHA;
use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value, share};

/// The most parameters, predictions and unusual rows In plain words names.
const MOST_PARAMETERS: usize = 6;
const MOST_NAMED: usize = 3;
const MOST_ROWS: usize = 8;

words! {
    // Tables.
    nlEstimatesCaption: "Parameter estimates, with {percent}% profile likelihood intervals", "Estimaciones de los parámetros, con intervalos de verosimilitud perfilada del {percent}%";
    nlParameter: "Parameter", "Parámetro";
    nlMeaning: "What it is", "Qué es";
    nlEstimate: "Estimate", "Estimación";
    nlSe: "SE Estimate", "EE de la estimación";
    nlLower: "Lower", "Inferior";
    nlUpper: "Upper", "Superior";
    nlLocked: "locked", "fijo";
    nlAtLeast: "at its least allowed value", "en su valor mínimo permitido";
    nlAtMost: "at its largest allowed value", "en su valor máximo permitido";
    nlNoEnds: "the data set no limits", "los datos no fijan límites";
    nlNoLower: "the data set no lower limit", "los datos no fijan límite inferior";
    nlNoUpper: "the data set no upper limit", "los datos no fijan límite superior";
    nlWaldCaption: "Starting values, and Wald's {percent}% intervals", "Valores iniciales, e intervalos de Wald del {percent}%";
    nlStart: "Start", "Inicio";
    nlCorrelationsCaption: "Correlations of the estimates", "Correlaciones de las estimaciones";
    nlRows: "Rows", "Filas";
    nlSse: "Final SSE", "SCE final";
    nlMse: "MSE", "MCE";
    nlIterations: "Iterations", "Iteraciones";
    nlLineS: "S of a straight line", "S de una línea recta";
    nlLackCaption: "Lack of fit", "Falta de ajuste";
    nlLack: "Lack of fit", "Falta de ajuste";
    nlPure: "Pure error", "Error puro";
    nlNoValue: "the curve has no value there", "la curva no tiene valor ahí";

    // The curves.
    nlCurveRise: "Rise to a level", "Subida hasta un nivel";
    nlCurveAsymptotic: "Approach to a level", "Acercamiento a un nivel";
    nlCurveDecay: "Exponential decay or growth", "Decaimiento o crecimiento exponencial";
    nlCurveDouble: "Two exponential decays", "Dos decaimientos exponenciales";
    nlCurveMichaelis: "Michaelis-Menten", "Michaelis-Menten";
    nlCurvePower: "Power of x", "Potencia de x";
    nlCurveShifted: "Power of x, plus a level", "Potencia de x, más un nivel";
    nlCurveLogistic: "Logistic (S from 0 to a level)", "Logística (S de 0 a un nivel)";
    nlCurveLogistic4: "Logistic (S between two levels)", "Logística (S entre dos niveles)";
    nlCurveGompertz: "Gompertz (S that slows gradually)", "Gompertz (S que frena poco a poco)";
    nlCurveWeibull: "Weibull growth", "Crecimiento de Weibull";
    nlCurveHill: "Hill (dose and response)", "Hill (dosis y respuesta)";
    nlCurveGaussian: "Gaussian peak", "Pico gaussiano";
    nlCurveLorentzian: "Lorentzian peak", "Pico lorentziano";
    nlCurveOwn: "My own formula", "Mi propia fórmula";

    // What each parameter is.
    nlIsLevel: "Level it heads for", "Nivel al que tiende";
    nlIsRate: "Rate of approach, per unit of {x}", "Rapidez con que se acerca, por unidad de {x}";
    nlIsBelow: "Distance below that level where {x} is 0 (negative when it starts above)", "Distancia bajo ese nivel donde {x} es 0 (negativa si empieza por encima)";
    nlIsAtZero: "Value where {x} is 0", "Valor donde {x} es 0";
    nlIsDecay: "Rate of decay, per unit of {x} (negative if it grows)", "Rapidez del decaimiento, por unidad de {x} (negativa si crece)";
    nlIsFirst: "First part's value where {x} is 0", "Valor de la primera parte donde {x} es 0";
    nlIsFirstRate: "First part's rate of decay, per unit of {x}", "Rapidez de la primera parte, por unidad de {x}";
    nlIsSecond: "Second part's value where {x} is 0", "Valor de la segunda parte donde {x} es 0";
    nlIsSecondRate: "Second part's rate of decay, per unit of {x}", "Rapidez de la segunda parte, por unidad de {x}";
    nlIsHalf: "{x} where it reaches half that level", "{x} donde llega a la mitad de ese nivel";
    nlIsAtOne: "Value where {x} is 1", "Valor donde {x} es 1";
    nlIsExponent: "Exponent of {x}", "Exponente de {x}";
    nlIsAdded: "Fixed level added", "Nivel fijo que se suma";
    nlIsChanging: "Changing part's value where {x} is 1", "Valor de la parte que cambia donde {x} es 1";
    nlIsMiddle: "{x} at the middle of the S", "{x} a la mitad de la S";
    nlIsSpan: "Width of the S along {x} (negative if it falls)", "Ancho de la S a lo largo de {x} (negativo si baja)";
    nlIsLeft: "Level on the left", "Nivel a la izquierda";
    nlIsRight: "Level on the right", "Nivel a la derecha";
    nlIsWidth: "Width of the S along {x}", "Ancho de la S a lo largo de {x}";
    nlIsFastest: "{x} where it changes fastest", "{x} donde cambia más rápido";
    nlIsClimb: "Climb from where {x} is 0 up to that level", "Subida desde donde {x} es 0 hasta ese nivel";
    nlIsScale: "{x} where 63% of the climb is done", "{x} donde se completa el 63% de la subida";
    nlIsShape: "How S-shaped the climb is (1 or less is no S)", "Qué tanta forma de S tiene la subida (1 o menos no es S)";
    nlIsSteepness: "Steepness of the climb", "Qué tan empinada es la subida";
    nlIsHeight: "Height of the peak", "Altura del pico";
    nlIsTop: "{x} at the top of the peak", "{x} en la punta del pico";
    nlIsSpread: "Distance along {x} from the top to 61% of its height", "Distancia a lo largo de {x} de la punta al 61% de su altura";
    nlIsHalfWidth: "Distance along {x} from the top to half its height", "Distancia a lo largo de {x} de la punta a la mitad de su altura";

    // Readings.
    nlEquation: "{response} = {formula}.", "{response} = {formula}.";
    nlReadInterval: "{name} = {estimate}, with a {percent}% interval from {lower} to {upper}.", "{name} = {estimate}, con un intervalo del {percent}% de {lower} a {upper}.";
    nlReadNoLower: "{name} = {estimate}: the {percent}% interval has no lower limit, and its upper one is {upper}.", "{name} = {estimate}: el intervalo del {percent}% no tiene límite inferior, y el superior es {upper}.";
    nlReadNoUpper: "{name} = {estimate}: the {percent}% interval has no upper limit, and its lower one is {lower}.", "{name} = {estimate}: el intervalo del {percent}% no tiene límite superior, y el inferior es {lower}.";
    nlReadNoEnds: "{name} = {estimate}: the data set no {percent}% interval for it.", "{name} = {estimate}: los datos no le fijan un intervalo del {percent}%.";
    nlReadLocked: "{name} = {estimate}, as you locked it.", "{name} = {estimate}, como lo fijaste.";
    nlReadAtLimit: "{name} = {estimate}, the limit you gave it: the data would take it further.", "{name} = {estimate}, el límite que le diste: los datos lo llevarían más lejos.";
    nlReadS: "S = {s} on {df} degrees of freedom: the points lie about that far from the curve, in the units of {response}.", "S = {s} con {df} grados de libertad: los puntos quedan más o menos a esa distancia de la curva, en las unidades de {response}.";
    nlReadLack: "The lack-of-fit p-value is {p}, below 0.05: the curve misses a pattern the repeated settings show.", "El valor p de la falta de ajuste es {p}, menor que 0.05: la curva pasa por alto un patrón que las corridas repetidas muestran.";
    nlReadNoLack: "The lack-of-fit p-value is {p}, not below 0.05: no evidence that the curve misses a pattern.", "El valor p de la falta de ajuste es {p}, no menor que 0.05: no hay evidencia de que la curva pase por alto un patrón.";
    nlReadElsewhere: "Another start leads to a lower sum of squares, {sse} against {own}: this fit is not the closest one.", "Otro inicio lleva a una suma de cuadrados menor, {sse} contra {own}: este ajuste no es el más cercano.";

    // The plot.
    nlTitle: "Fitted curve of {response} against {predictor}", "Curva ajustada de {response} contra {predictor}";
    nlFitted: "Fitted curve", "Curva ajustada";
    nlKey: "The dots are the data and the solid line the fitted curve ({curve}); the inner dashed lines are the {percent}% confidence band for the average response, the outer ones the {percent}% prediction band for a single new observation.", "Los puntos son los datos y la línea continua la curva ajustada ({curve}); las líneas punteadas interiores son la banda de confianza del {percent}% para la respuesta promedio, las exteriores la banda de predicción del {percent}% para una sola observación nueva.";

    // Glossary.
    nlParameterTerm: "Parameter", "Parámetro";
    nlProfileTerm: "Profile likelihood interval", "Intervalo de verosimilitud perfilada";
    nlCorrelationTerm: "Correlation of two estimates", "Correlación de dos estimaciones";
    nlLackTerm: "Lack of fit", "Falta de ajuste";
    glossaryNlParameter: "a number in the curve's formula that the fit finds, such as the level it heads for or its rate.", "un número de la fórmula de la curva que el ajuste encuentra, como el nivel al que tiende o su rapidez.";
    glossaryNlProfile: "the values of a parameter that raise the least sum of squares by no more than the data's scatter allows, the other parameters fitted anew at each; its two sides need not be the same length.", "los valores de un parámetro que no suben la suma mínima de cuadrados más de lo que permite la dispersión de los datos, con los demás parámetros ajustados de nuevo en cada uno; sus dos lados no tienen que medir lo mismo.";
    glossaryNlS: "the standard deviation of the points about the fitted curve, √MSE, in the response's units.", "la desviación estándar de los puntos alrededor de la curva ajustada, √MCE, en las unidades de la respuesta.";
    glossaryNlCorrelation: "how far a change in one estimate can be made up for by the other; near 1 or −1, the data can hardly tell the two apart.", "qué tanto puede compensarse un cambio en una estimación con la otra; cerca de 1 o −1, los datos apenas las distinguen.";
    glossaryNlLack: "the part of the error the curve's shape leaves, tested against the scatter between rows at the same settings.", "la parte del error que deja la forma de la curva, comparada con la dispersión entre filas con los mismos ajustes.";

    // In plain words.
    plainNlAsk: "You asked for a curve that follows {response} along {predictor}, from {n} rows where both were measured, with {predictor} from {low} to {high}. You chose {curve}, and StatLab found the version of it that passes as close as it can to all the points.", "Pediste una curva que siga a {response} a lo largo de {predictor}, a partir de {n} filas donde se midieron las dos, con {predictor} de {low} a {high}. Elegiste {curve}, y StatLab encontró la versión que pasa lo más cerca que puede de todos los puntos.";
    plainNlAskSeveral: "You asked how {response} follows from {predictors} by a formula of your own, from {n} rows where all of them were measured. StatLab found the numbers in the formula that bring it as close as it can to all the rows.", "Preguntaste cómo se obtiene {response} a partir de {predictors} con una fórmula tuya, con {n} filas donde se midieron todas. StatLab encontró los números de la fórmula que la acercan lo más posible a todas las filas.";
    plainNlRise: "a curve that climbs from zero and levels off", "una curva que sube desde cero y se nivela";
    plainNlAsymptotic: "a curve that heads for a level and flattens out as it gets there", "una curva que se dirige a un nivel y se aplana al llegar";
    plainNlDecay: "a curve that shrinks, or grows, by the same share at every step", "una curva que disminuye, o crece, en la misma proporción en cada paso";
    plainNlDouble: "two curves added together, one that dies away fast and one that dies away slowly", "dos curvas sumadas, una que se apaga rápido y otra que se apaga despacio";
    plainNlMichaelis: "a curve that climbs from zero, steeply at first, and slowly levels off", "una curva que sube desde cero, con fuerza al principio, y se nivela poco a poco";
    plainNlPower: "a curve in which each doubling of {predictor} multiplies the result by the same amount", "una curva en la que cada vez que {predictor} se duplica el resultado se multiplica por la misma cantidad";
    plainNlShifted: "a fixed level plus a part that is multiplied by the same amount at each doubling of {predictor}", "un nivel fijo más una parte que se multiplica por la misma cantidad cada vez que {predictor} se duplica";
    plainNlLogistic: "an S-shaped curve between zero and a level, slow at both ends and fast in the middle", "una curva en forma de S entre cero y un nivel, lenta en los extremos y rápida en medio";
    plainNlLogistic4: "an S-shaped curve from one level to another, slow at both ends and fast in the middle", "una curva en forma de S de un nivel a otro, lenta en los extremos y rápida en medio";
    plainNlGompertz: "an S-shaped curve up to a level that picks up quickly and slows down little by little", "una curva en forma de S hasta un nivel que arranca rápido y frena poco a poco";
    plainNlWeibull: "a curve that climbs to a level, with a slow start when the data ask for one", "una curva que sube hasta un nivel, con un arranque lento cuando los datos lo piden";
    plainNlHill: "a curve that climbs from zero to a level, with a slow start when the data ask for one", "una curva que sube desde cero hasta un nivel, con un arranque lento cuando los datos lo piden";
    plainNlGaussian: "a smooth peak that falls away the same on both sides", "un pico suave que baja igual por los dos lados";
    plainNlLorentzian: "a sharp peak with long feet on both sides", "un pico agudo con pies largos a los dos lados";
    plainNlOwn: "a formula of your own", "una fórmula tuya";
    plainNlEnds: "At the smallest value of {predictor}, {low}, the curve gives {fitLow}; at the largest, {high}, it gives {fitHigh}.", "En el valor más chico de {predictor}, {low}, la curva da {fitLow}; en el más grande, {high}, da {fitHigh}.";
    plainNlNumbers: "These numbers describe the curve.", "Estos números describen la curva.";
    plainNlEach: "{what}: {estimate}, likely between {lower} and {upper}.", "{what}: {estimate}, probablemente entre {lower} y {upper}.";
    plainNlEachNoUpper: "{what}: {estimate}, likely no less than {lower}, but these data do not say how large it could be.", "{what}: {estimate}, probablemente no menos de {lower}, pero estos datos no dicen qué tan grande podría ser.";
    plainNlEachNoLower: "{what}: {estimate}, likely no more than {upper}, but these data do not say how small it could be.", "{what}: {estimate}, probablemente no más de {upper}, pero estos datos no dicen qué tan chico podría ser.";
    plainNlEachNoEnds: "{what}: {estimate}, but these data hardly say anything about it.", "{what}: {estimate}, pero estos datos casi no dicen nada de él.";
    plainNlEachExact: "{what}: {estimate}.", "{what}: {estimate}.";
    plainNlEachLocked: "{what}: {estimate}, kept as you gave it.", "{what}: {estimate}, tal como lo diste.";
    plainNlEachLimit: "{what}: {estimate}, which is the limit you set; without it the curve would go further.", "{what}: {estimate}, que es el límite que pusiste; sin él la curva iría más lejos.";
    plainNlName: "The number you called {name}", "El número que llamaste {name}";
    plainNlRest: "The table gives {count} more.", "La tabla da {count} más.";
    plainNlSure: "How sure is that? Ranges worked out this way hold the true number in {share} studies like this one, as long as the curve has the right shape.", "¿Qué tan seguro es eso? Los rangos calculados así contienen el número verdadero en {share} estudios como este, siempre que la curva tenga la forma correcta.";
    plainNlScatter: "The points sit a typical distance of {s} above or below the curve.", "Los puntos quedan a una distancia típica de {s} por encima o por debajo de la curva.";
    plainNlBeatsLine: "Around a straight line that distance would be {line}, so the bend earns its place.", "Alrededor de una línea recta esa distancia sería {line}, así que la forma curva vale la pena.";
    plainNlNoBetter: "Around a straight line that distance would be {line}, about the same or less, so these data do not call for a curve.", "Alrededor de una línea recta esa distancia sería {line}, más o menos la misma o menos, así que estos datos no piden una curva.";
    plainNlExact: "Every point sits on the curve exactly, so luck plays no part. That is unusual in measured data; check that {response} was not worked out by this same formula.", "Todos los puntos caen exactamente sobre la curva, así que el azar no tiene nada que ver. Eso es raro en datos medidos; revisa que {response} no se haya calculado con esta misma fórmula.";
    plainNlLack: "Does the curve miss something? Some settings were run more than once, which shows how much the results scatter on their own. If the curve had the right shape, the chance of the averages straying this far from it by luck alone would be {p}: luck would do it {chance}.", "¿La curva pasa algo por alto? Algunos ajustes se corrieron más de una vez, lo que muestra cuánto varían los resultados por sí solos. Si la curva tuviera la forma correcta, la probabilidad de que los promedios se alejaran así de ella solo por azar sería {p}: el azar lo haría {chance}.";
    plainNlLackYes: "That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that the curve has the wrong shape: try another one.", "Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que la curva no tiene la forma correcta: prueba otra.";
    plainNlLackNo: "That is not rarer than the usual cutoff of {cutoff}, so there is no sign that the curve misses anything, though that is not proof that it does not.", "Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal de que la curva pase algo por alto, aunque eso no prueba que no lo haga.";
    plainNlElsewhere: "A warning: from the starting numbers you gave, the search settled on this curve, but other starting numbers lead to one that passes closer to the points. Leave the starting numbers blank so StatLab takes the closest one, unless you know this one is right.", "Un aviso: desde los números iniciales que diste, la búsqueda se quedó en esta curva, pero otros números iniciales llevan a una que pasa más cerca de los puntos. Deja en blanco los números iniciales para que StatLab tome la más cercana, a menos que sepas que esta es la correcta.";
    plainNlTwins: "The data can hardly tell two of these numbers apart, “{a}” and “{b}”: a change in one can be made up for by the other, so read the two together and not one at a time.", "Los datos apenas distinguen dos de estos números, “{a}” y “{b}”: un cambio en uno puede compensarse con el otro, así que léelos juntos y no uno por uno.";
    plainNlPredict: "With {at}, it predicts {fit} for {response}. The average {response} there likely lies between {ciLow} and {ciHigh}, and a single new value between {piLow} and {piHigh}.", "Con {at}, predice {fit} de {response}. El promedio de {response} ahí probablemente está entre {ciLow} y {ciHigh}, y un solo valor nuevo entre {piLow} y {piHigh}.";
    plainNlPredictExact: "With {at}, it predicts {fit} for {response}.", "Con {at}, predice {fit} de {response}.";
    plainNlAt: "{predictor} at {value}", "{predictor} en {value}";
    plainNlBeyond: "That is outside what you measured, so it is a guess that the curve carries on the same way.", "Eso está fuera de lo que mediste, así que es una suposición de que la curva sigue igual.";
    plainNlUnusual: "Some rows stand apart: {list}. Check that they were measured and written down right, since one far from the rest can pull the curve toward itself.", "Algunas filas se apartan: {list}. Revisa que se hayan medido y anotado bien, porque una lejos del resto puede jalar la curva hacia sí.";
    plainNlRowAway: "{rows}, far above or below the curve", "{rows}, muy por encima o por debajo de la curva";
    plainNlRowPull: "{rows}, with a strong pull on the curve", "{rows}, con mucha fuerza sobre la curva";
    plainNlRowBoth: "{rows}, far from the curve and with a strong pull on it", "{rows}, lejos de la curva y con mucha fuerza sobre ella";
    plainNlNext: "Next: look at the plot. The points should scatter evenly on both sides of the curve all the way along; a stretch that sits all on one side means another shape would follow them better. And do not read the curve beyond the values you measured.", "Siguiente paso: mira la gráfica. Los puntos deben repartirse parejo a los dos lados de la curva en todo el recorrido; un tramo que queda todo de un lado quiere decir que otra forma los seguiría mejor. Y no leas la curva más allá de los valores que mediste.";
    plainNlNextSeveral: "Next: look at the plots of the leftovers, each row's distance above or below what the formula gives. They should scatter evenly around zero with no pattern; a pattern means the formula misses something.", "Siguiente paso: mira las gráficas de lo que sobra, la distancia de cada fila por encima o por debajo de lo que da la fórmula. Deben repartirse parejo alrededor de cero sin ningún patrón; un patrón quiere decir que la fórmula pasa algo por alto.";
    plainNlNextMore: "Next: to pin down the numbers these data leave open, measure where the curve shows them best, such as further along {predictor}, where it levels off, or closer together where it bends.", "Siguiente paso: para precisar los números que estos datos dejan abiertos, mide donde la curva los muestra mejor, como más adelante en {predictor}, donde se nivela, o más seguido donde se dobla.";

    // The details.
    detailsNlFit: "Nonlinear least squares of {response} on {predictors} from n = {n} observations: E(Y) = {formula}. SSE = Σ(yᵢ − f(xᵢ, θ̂))² = {sse} on n − p = {n} − {p} = {df} degrees of freedom, so S = √MSE = {s}.", "Mínimos cuadrados no lineales de {response} sobre {predictors} a partir de n = {n} observaciones: E(Y) = {formula}. SCE = Σ(yᵢ − f(xᵢ, θ̂))² = {sse} con n − p = {n} − {p} = {df} grados de libertad, así que S = √MCE = {s}.";
    detailsNlExact: "The points lie on the curve to the doubles' rounding, so SSE is taken as 0 and the intervals have no width.", "Los puntos caen sobre la curva salvo el redondeo de los dobles, así que la SCE se toma como 0 y los intervalos no tienen ancho.";
    detailsNlLineS: "A least-squares straight line through the same points has S = {line}.", "Una línea recta de mínimos cuadrados por los mismos puntos tiene S = {line}.";
    detailsNlEnds: "The data's {predictor} runs from {low} to {high}, where the curve gives ŷ = {fitLow} and ŷ = {fitHigh}.", "Los valores de {predictor} en los datos van de {low} a {high}, donde la curva da ŷ = {fitLow} y ŷ = {fitHigh}.";
    detailsNlMethodStart: "The search ran by {method} from the starting values, {iterations} iterations, with exact derivatives of the formula.", "La búsqueda se hizo por {method} desde los valores iniciales, {iterations} iteraciones, con las derivadas exactas de la fórmula.";
    detailsNlMethodOther: "The method chosen did not reach a minimum from the starting values, so {method} was used in its place ({iterations} iterations in all), with exact derivatives of the formula.", "El método elegido no llegó a un mínimo desde los valores iniciales, así que se usó {method} en su lugar ({iterations} iteraciones en total), con las derivadas exactas de la fórmula.";
    detailsNlMethodLinear: "From the starting values neither method reached a minimum, so the parameters the curve is linear in were fitted anew at each step (variable projection, Golub and Pereyra, 1973), by {method} ({iterations} iterations in all).", "Desde los valores iniciales ningún método llegó a un mínimo, así que los parámetros en que la curva es lineal se ajustaron de nuevo en cada paso (proyección variable, Golub y Pereyra, 1973), por {method} ({iterations} iteraciones en total).";
    detailsNlMethodOwn: "The fit comes from another starting point StatLab found from the data, the one with the least SSE, by {method} ({iterations} iterations in all).", "El ajuste viene de otro punto inicial que StatLab encontró en los datos, el de menor SCE, por {method} ({iterations} iteraciones en total).";
    detailsNlGauss: "Gauss and Newton's method, its steps halved until they lower SSE,", "el método de Gauss y Newton, con pasos a la mitad hasta que bajan la SCE";
    detailsNlMarquardt: "Levenberg and Marquardt's method", "el método de Levenberg y Marquardt";
    detailsNlStarts: "The starting values left blank were found from the data: a grid over the parameters the curve is not linear in, the linear ones fitted at each point of it, and the least SSE of the best few taken.", "Los valores iniciales en blanco se encontraron en los datos: una malla sobre los parámetros en que la curva no es lineal, con los lineales ajustados en cada punto, y la menor SCE de los mejores.";
    detailsNlFinish: "Newton's method in double-double arithmetic then finishes it, and a fit is accepted only where the gradient of SSE is 0 to rounding and its second derivatives are positive definite; the same least squares give every certified digit (at least 10) of all 27 nonlinear regressions of NIST's Statistical Reference Datasets from both of their starting points.", "Luego lo termina el método de Newton en aritmética doble-doble, y un ajuste se acepta solo donde el gradiente de la SCE es 0 salvo redondeo y sus segundas derivadas son definidas positivas; los mismos mínimos cuadrados dan todos los dígitos certificados (al menos 10) de las 27 regresiones no lineales de los Statistical Reference Datasets del NIST desde sus dos puntos iniciales.";
    detailsNlLimit: "At the solution {names} at a limit you gave: the minimum is on the boundary, its standard error does not apply, and the other intervals take it as fixed there unless a limit moves inside.", "En la solución {names} en un límite que diste: el mínimo está en la frontera, su error estándar no aplica, y los demás intervalos lo toman como fijo ahí salvo que un límite se mueva hacia adentro.";
    detailsNlLimitOne: "{name} lies", "{name} queda";
    detailsNlLimitSome: "{list} lie", "{list} quedan";
    detailsNlSe: "Asymptotic standard errors: SE(θ̂ₖ) = S·√[(JᵀJ)⁻¹]ₖₖ, J the derivatives of the fits at θ̂; Wald's intervals are θ̂ₖ ± t·SE, t = t(1 − α/2, {df}) = {t}.", "Errores estándar asintóticos: EE(θ̂ₖ) = S·√[(JᵀJ)⁻¹]ₖₖ, con J las derivadas de los ajustes en θ̂; los intervalos de Wald son θ̂ₖ ± t·EE, t = t(1 − α/2, {df}) = {t}.";
    detailsNlProfile: "The {percent} intervals in the first table are profile likelihood intervals: every θₖ whose least SSE, the others fitted anew, is at most SSE + t²·MSE = {target}. They follow the curve's own bend, so they can be lopsided, or have no end where SSE never rises that far; Wald's take it as straight. Where the two part, trust the profile's.", "Los intervalos del {percent} de la primera tabla son de verosimilitud perfilada: todo θₖ cuya SCE mínima, con los demás ajustados de nuevo, no pasa de SCE + t²·MCE = {target}. Siguen la curvatura propia de la curva, así que pueden ser asimétricos, o no tener extremo donde la SCE nunca sube tanto; los de Wald la toman como recta. Donde difieran, confía en los perfilados.";
    detailsNlCorrelation: "The largest correlation between two estimates is {r}, of {a} with {b}.", "La correlación más grande entre dos estimaciones es {r}, de {a} con {b}.";
    detailsNlCorrelationHigh: "Past 0.99 in size the data barely tell the two apart: another way of writing the curve, a locked parameter or data further along {predictor} would.", "Con un tamaño mayor que 0.99 los datos apenas las distinguen: otra forma de escribir la curva, un parámetro fijo o datos más adelante en {predictor} lo harían.";
    detailsNlLack: "Lack of fit: the settings repeated in the rows leave a pure error of {pure} on {dfPure} degrees of freedom; F = ((SSE − SSPE)/{dfLack})/(SSPE/{dfPure}) = {f}, p = {p}.", "Falta de ajuste: los ajustes repetidos en las filas dejan un error puro de {pure} con {dfPure} grados de libertad; F = ((SCE − SCEP)/{dfLack})/(SCEP/{dfPure}) = {f}, p = {p}.";
    detailsNlBands: "At a setting x₀ with derivatives v₀ and h = v₀ᵀ(JᵀJ)⁻¹v₀, the {percent} confidence interval for the mean response is ŷ ± t·S·√h and the prediction interval for one new observation ŷ ± t·S·√(1 + h), both by the same linear approximation.", "En un ajuste x₀ con derivadas v₀ y h = v₀ᵀ(JᵀJ)⁻¹v₀, el intervalo de confianza del {percent} para la respuesta media es ŷ ± t·S·√h y el intervalo de predicción para una observación nueva ŷ ± t·S·√(1 + h), ambos con la misma aproximación lineal.";
    detailsNlRsq: "There is no R²: it compares a fit with the response's mean, which most curves do not hold as a special case, so SSR + SSE is not SST and a poor curve can still score near 100%. Compare curves by S and by their residuals. The errors are taken as independent, with one spread along the whole curve and near normal; there are no weights.", "No hay R²: compara un ajuste con la media de la respuesta, que la mayoría de las curvas no contiene como caso particular, así que SCR + SCE no es SCT y una curva mala puede acercarse a 100%. Compara las curvas por S y por sus residuos. Los errores se toman como independientes, con la misma dispersión a lo largo de toda la curva y casi normales; no hay pesos.";
    detailsNlUnusual: "An observation is flagged R for a standardized residual eᵢ/(S·√(1 − hᵢ)) beyond ±2 and X for a leverage hᵢ above 3p/n = {cut}, hᵢ from the same derivatives.", "Una observación se marca R por un residuo estandarizado eᵢ/(S·√(1 − hᵢ)) más allá de ±2 y X por una influencia hᵢ mayor que 3p/n = {cut}, con hᵢ de las mismas derivadas.";
    detailsNlElsewhere: "Another starting point leads to SSE = {sse}, below this fit's {own}: ({point}) for ({names}).", "Otro punto inicial lleva a SCE = {sse}, menor que la de este ajuste, {own}: ({point}) para ({names}).";
    detailsNlSource: "The method follows Bates and Watts, Nonlinear Regression Analysis and Its Applications (1988), chapters 2 and 6; the profile's ends are solved as Venzon and Moolgavkar give them (Applied Statistics 37, 1988). StatLab iterates until rounding stops it where common quality software stops at a relative offset of 10⁻⁵, so the last digits can differ.", "El método sigue a Bates y Watts, Nonlinear Regression Analysis and Its Applications (1988), capítulos 2 y 6; los extremos del perfil se resuelven como los dan Venzon y Moolgavkar (Applied Statistics 37, 1988). StatLab itera hasta que el redondeo lo detiene, mientras que el software de calidad habitual se detiene en un desplazamiento relativo de 10⁻⁵, así que los últimos dígitos pueden diferir.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

/// A curve's name, as the dialog and the plot's key give it.
pub fn curve_name(id: &str) -> Value {
    p(match id {
        "rise" => "nlCurveRise",
        "asymptotic" => "nlCurveAsymptotic",
        "decay" => "nlCurveDecay",
        "double-decay" => "nlCurveDouble",
        "michaelis-menten" => "nlCurveMichaelis",
        "power" => "nlCurvePower",
        "shifted-power" => "nlCurveShifted",
        "logistic" => "nlCurveLogistic",
        "logistic4" => "nlCurveLogistic4",
        "gompertz" => "nlCurveGompertz",
        "weibull" => "nlCurveWeibull",
        "hill" => "nlCurveHill",
        "gaussian" => "nlCurveGaussian",
        "lorentzian" => "nlCurveLorentzian",
        _ => "nlCurveOwn",
    })
}

/// The curve in everyday words.
fn curve_told(id: &str, predictor: &Value) -> Value {
    let key = match id {
        "rise" => "plainNlRise",
        "asymptotic" => "plainNlAsymptotic",
        "decay" => "plainNlDecay",
        "double-decay" => "plainNlDouble",
        "michaelis-menten" => "plainNlMichaelis",
        "power" => return m("plainNlPower", &[("predictor", predictor.clone())]),
        "shifted-power" => return m("plainNlShifted", &[("predictor", predictor.clone())]),
        "logistic" => "plainNlLogistic",
        "logistic4" => "plainNlLogistic4",
        "gompertz" => "plainNlGompertz",
        "weibull" => "plainNlWeibull",
        "hill" => "plainNlHill",
        "gaussian" => "plainNlGaussian",
        "lorentzian" => "plainNlLorentzian",
        _ => "plainNlOwn",
    };
    p(key)
}

/// What the catalog curve's parameter `k` is, with the predictor's name in it.
pub fn meaning(id: &str, k: usize, predictor: &Value) -> Value {
    let keys: &[&str] = match id {
        "rise" => &["nlIsLevel", "nlIsRate"],
        "asymptotic" => &["nlIsLevel", "nlIsBelow", "nlIsRate"],
        "decay" => &["nlIsAtZero", "nlIsDecay"],
        "double-decay" => &["nlIsFirst", "nlIsFirstRate", "nlIsSecond", "nlIsSecondRate"],
        "michaelis-menten" => &["nlIsLevel", "nlIsHalf"],
        "power" => &["nlIsAtOne", "nlIsExponent"],
        "shifted-power" => &["nlIsAdded", "nlIsChanging", "nlIsExponent"],
        "logistic" => &["nlIsLevel", "nlIsMiddle", "nlIsSpan"],
        "logistic4" => &["nlIsLeft", "nlIsRight", "nlIsMiddle", "nlIsWidth"],
        "gompertz" => &["nlIsLevel", "nlIsRate", "nlIsFastest"],
        "weibull" => &["nlIsLevel", "nlIsClimb", "nlIsScale", "nlIsShape"],
        "hill" => &["nlIsLevel", "nlIsSteepness", "nlIsHalf"],
        "gaussian" => &["nlIsHeight", "nlIsTop", "nlIsSpread"],
        "lorentzian" => &["nlIsHeight", "nlIsTop", "nlIsHalfWidth"],
        _ => &[],
    };
    keys.get(k).map_or_else(|| p("regEmpty"), |key| m(key, &[("x", predictor.clone())]))
}

/// The name of an algorithm, for The details.
fn method_name(algorithm: Algorithm) -> Value {
    p(match algorithm {
        Algorithm::GaussNewton => "detailsNlGauss",
        Algorithm::LevenbergMarquardt => "detailsNlMarquardt",
    })
}

/// The two estimates that move together the most: their places and correlation.
fn twins(value: &Value) -> Option<(usize, usize, f64)> {
    let free: Vec<usize> = value["free"].as_array()?.iter().filter_map(Value::as_u64).map(|k| k as usize).collect();
    let mut most: Option<(usize, usize, f64)> = None;
    for i in 1..free.len() {
        for j in 0..i {
            let r = f(&value["correlations"][i][j])?;
            if most.is_none_or(|(_, _, own)| r.abs() > own.abs()) {
                most = Some((free[j], free[i], r));
            }
        }
    }
    most
}

/// A nonlinear regression.
pub fn nonlinear_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let predictors: Vec<Value> = meta["predictors"].as_array().cloned().unwrap_or_default();
    let predictor = predictors.first().cloned().unwrap_or_else(|| json!(""));
    let id = meta["curve"].as_str().unwrap_or("own");
    let count = |n: usize| num("count", n as f64);
    let sig = |x: Option<f64>| num("sig6", x.unwrap_or(f64::NAN));
    let level = f(&meta["level"]).unwrap_or(0.95);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let df = f(&value["dfError"]).unwrap_or(f64::NAN);
    let s = f(&value["s"]).unwrap_or(f64::NAN);
    let exact = s == 0.0;
    let parameters: Vec<Value> = value["parameters"].as_array().cloned().unwrap_or_default();
    let called = |k: usize| -> Value {
        let name = parameters.get(k).and_then(|own| own["name"].as_str()).unwrap_or_default();
        json!(name)
    };
    let what = |k: usize| -> Value { if id == "own" { m("plainNlName", &[("name", called(k))]) } else { meaning(id, k, &predictor) } };
    let points: Vec<Value> = value["curve"].as_array().cloned().unwrap_or_default();
    let ends = points
        .first()
        .zip(points.last())
        .filter(|_| predictors.len() == 1)
        .map(|(first, last)| [f(&first["x"][0]), f(&first["fit"]), f(&last["x"][0]), f(&last["fit"])]);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question, the curve and where it runs.
    let mut opening = vec![match ends {
        Some([low, _, high, _]) => m(
            "plainNlAsk",
            &[
                ("response", response.clone()),
                ("predictor", predictor.clone()),
                ("n", count(n)),
                ("low", sig(low)),
                ("high", sig(high)),
                ("curve", curve_told(id, &predictor)),
            ],
        ),
        None => m("plainNlAskSeveral", &[("response", response.clone()), ("predictors", list(predictors.clone())), ("n", count(n))]),
    }];
    if let Some([low, Some(fit_low), high, Some(fit_high)]) = ends {
        opening.push(m(
            "plainNlEnds",
            &[
                ("predictor", predictor.clone()),
                ("low", sig(low)),
                ("fitLow", sig(Some(fit_low))),
                ("high", sig(high)),
                ("fitHigh", sig(Some(fit_high))),
            ],
        ));
    }
    plain.push(join(opening));

    // The numbers that describe it, each with its range.
    let mut told = vec![p("plainNlNumbers")];
    let mut open = false;
    let mut ranged = false;
    for (k, own) in parameters.iter().enumerate().take(MOST_PARAMETERS) {
        let (lower, upper) = (f(&own["lower"]), f(&own["upper"]));
        let key = if own["locked"].as_bool() == Some(true) {
            "plainNlEachLocked"
        } else if own["atLimit"].as_i64().unwrap_or(0) != 0 {
            "plainNlEachLimit"
        } else if exact {
            "plainNlEachExact"
        } else {
            ranged = true;
            open |= lower.is_none() || upper.is_none();
            match (lower, upper) {
                (Some(_), Some(_)) => "plainNlEach",
                (Some(_), None) => "plainNlEachNoUpper",
                (None, Some(_)) => "plainNlEachNoLower",
                _ => "plainNlEachNoEnds",
            }
        };
        let mut values = vec![("what", what(k)), ("estimate", sig(f(&own["estimate"])))];
        if let Some(lower) = lower {
            values.push(("lower", sig(Some(lower))));
        }
        if let Some(upper) = upper {
            values.push(("upper", sig(Some(upper))));
        }
        told.push(m(key, &values));
    }
    if parameters.len() > MOST_PARAMETERS {
        told.push(m("plainNlRest", &[("count", count(parameters.len() - MOST_PARAMETERS))]));
    }
    if ranged {
        told.push(m("plainNlSure", &[("share", share(level))]));
    }
    plain.push(join(told));
    if value["elsewhere"].is_object() {
        plain.push(p("plainNlElsewhere"));
    }

    // How close it passes, and whether its shape is right.
    let line_s = f(&value["lineS"]);
    if exact {
        plain.push(m("plainNlExact", &[("response", response.clone())]));
    } else {
        let mut close = vec![m("plainNlScatter", &[("s", sig(Some(s)))])];
        if let Some(line) = line_s {
            close.push(m(if s < 0.9 * line { "plainNlBeatsLine" } else { "plainNlNoBetter" }, &[("line", sig(Some(line)))]));
        }
        plain.push(join(close));
    }
    let lack_p = f(&value["lackOfFit"]["p"]);
    if let Some(p_lack) = lack_p {
        plain.push(join(vec![
            m("plainNlLack", &[("p", p_value(p_lack)), ("chance", chance(p_lack))]),
            m(if p_lack < ALPHA { "plainNlLackYes" } else { "plainNlLackNo" }, &[("cutoff", cutoff(ALPHA))]),
        ]));
    }
    let twin = twins(value);
    if let Some((a, b, r)) = twin
        && r.abs() > 0.99
        && !exact
    {
        // By what each is, as the lines above name them: a catalog curve's own names are symbols.
        let told = |k: usize| if id == "own" { called(k) } else { meaning(id, k, &predictor) };
        plain.push(m("plainNlTwins", &[("a", told(a)), ("b", told(b))]));
    }

    // The predictions.
    for at in value["predictions"].as_array().into_iter().flatten().filter(|at| !at["fit"].is_null()).take(MOST_NAMED) {
        let place = list(
            predictors
                .iter()
                .enumerate()
                .map(|(k, name)| m("plainNlAt", &[("predictor", name.clone()), ("value", sig(f(&at["x"][k])))]))
                .collect(),
        );
        let mut values = vec![("at", place), ("fit", sig(f(&at["fit"]))), ("response", response.clone())];
        if !exact {
            values.extend([
                ("ciLow", sig(f(&at["ciLower"]))),
                ("ciHigh", sig(f(&at["ciUpper"]))),
                ("piLow", sig(f(&at["piLower"]))),
                ("piHigh", sig(f(&at["piUpper"]))),
            ]);
        }
        let mut said = vec![m(if exact { "plainNlPredictExact" } else { "plainNlPredict" }, &values)];
        if at["extrapolated"].as_bool() == Some(true) {
            said.push(p("plainNlBeyond"));
        }
        plain.push(join(said));
    }

    // The rows that stand apart.
    let unusual: Vec<Value> = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        let mut items = Vec::new();
        for (key, away, pull) in [("plainNlRowAway", true, false), ("plainNlRowPull", false, true), ("plainNlRowBoth", true, true)] {
            let rows: Vec<Value> = unusual
                .iter()
                .take(MOST_ROWS)
                .filter(|u| u["largeResidual"].as_bool() == Some(away) && u["unusualX"].as_bool() == Some(pull))
                .map(|u| count(u["row"].as_u64().unwrap_or(0) as usize))
                .collect();
            let rows = match rows.len() {
                0 => continue,
                1 => m("plainRegRow", &[("row", rows[0].clone())]),
                _ => m("plainRegRows", &[("rows", list(rows))]),
            };
            items.push(m(key, &[("rows", rows)]));
        }
        if unusual.len() > MOST_ROWS {
            items.push(m("plainRegMore", &[("count", count(unusual.len() - MOST_ROWS))]));
        }
        plain.push(m("plainNlUnusual", &[("list", list(items))]));
    }
    if !exact {
        plain.push(if open {
            m("plainNlNextMore", &[("predictor", list(predictors.clone()))])
        } else {
            p(if predictors.len() == 1 { "plainNlNext" } else { "plainNlNextSeveral" })
        });
    }

    // The details.
    let free = parameters.iter().filter(|own| own["locked"].as_bool() != Some(true)).count();
    let mut first = vec![m(
        "detailsNlFit",
        &[
            ("response", response.clone()),
            ("predictors", list(predictors.clone())),
            ("n", count(n)),
            ("formula", meta["formula"].clone()),
            ("sse", sig(f(&value["sse"]))),
            ("p", count(free)),
            ("df", num("count", df)),
            ("s", sig(Some(s))),
        ],
    )];
    if exact {
        first.push(p("detailsNlExact"));
    }
    if let Some(line) = line_s {
        first.push(m("detailsNlLineS", &[("line", sig(Some(line)))]));
    }
    if let Some([low, Some(fit_low), high, Some(fit_high)]) = ends {
        first.push(m(
            "detailsNlEnds",
            &[
                ("predictor", predictor.clone()),
                ("low", sig(low)),
                ("fitLow", sig(Some(fit_low))),
                ("high", sig(high)),
                ("fitHigh", sig(Some(fit_high))),
            ],
        ));
    }
    details.push(join(first));
    // The search.
    let used = if value["algorithm"].as_str() == Some("gauss-newton") { Algorithm::GaussNewton } else { Algorithm::LevenbergMarquardt };
    let search = [("method", method_name(used)), ("iterations", value["iterations"].as_u64().map_or(Value::Null, |k| count(k as usize)))];
    let mut how = vec![m(
        match value["route"].as_str() {
            Some("other") => "detailsNlMethodOther",
            Some("linear") => "detailsNlMethodLinear",
            Some("own") => "detailsNlMethodOwn",
            _ => "detailsNlMethodStart",
        },
        &search,
    )];
    if meta["best"].as_bool() == Some(true) {
        how.push(p("detailsNlStarts"));
    }
    how.push(p("detailsNlFinish"));
    let mut limited: Vec<Value> =
        parameters.iter().enumerate().filter(|(_, own)| own["atLimit"].as_i64().unwrap_or(0) != 0).map(|(k, _)| called(k)).collect();
    if !limited.is_empty() {
        let names = if limited.len() == 1 {
            m("detailsNlLimitOne", &[("name", limited.remove(0))])
        } else {
            m("detailsNlLimitSome", &[("list", list(limited))])
        };
        how.push(m("detailsNlLimit", &[("names", names)]));
    }
    if value["elsewhere"].is_object() {
        let point: Vec<Value> = value["elsewhere"]["parameters"].as_array().into_iter().flatten().map(|v| sig(f(v))).collect();
        how.push(m(
            "detailsNlElsewhere",
            &[
                ("sse", sig(f(&value["elsewhere"]["sse"]))),
                ("own", sig(f(&value["sse"]))),
                ("point", list(point)),
                ("names", list((0..parameters.len()).map(called).collect())),
            ],
        ));
    }
    details.push(join(how));
    // The intervals.
    let t = f(&value["tValue"]).unwrap_or(f64::NAN);
    if !exact {
        let mse = f(&value["mse"]).unwrap_or(f64::NAN);
        details.push(join(vec![
            m("detailsNlSe", &[("df", num("count", df)), ("t", num("fixed4", t))]),
            m(
                "detailsNlProfile",
                &[("percent", num("percent", level)), ("target", sig(Some(f(&value["sse"]).unwrap_or(f64::NAN) + t * t * mse)))],
            ),
        ]));
    }
    if let Some((a, b, r)) = twin {
        let mut said = vec![m("detailsNlCorrelation", &[("r", num("fixed4", r)), ("a", called(a)), ("b", called(b))])];
        if r.abs() > 0.99 {
            said.push(m("detailsNlCorrelationHigh", &[("predictor", list(predictors.clone()))]));
        }
        details.push(join(said));
    }
    if let Some(p_lack) = lack_p {
        details.push(m(
            "detailsNlLack",
            &[
                ("pure", sig(f(&value["pureError"]["ss"]))),
                ("dfPure", num("count", f(&value["pureError"]["df"]).unwrap_or(f64::NAN))),
                ("dfLack", num("count", f(&value["lackOfFit"]["df"]).unwrap_or(f64::NAN))),
                ("f", num("fixed2", f(&value["lackOfFit"]["f"]).unwrap_or(f64::NAN))),
                ("p", p_shown(p_lack)),
            ],
        ));
    }
    let cut = (3.0 * value["free"].as_array().map_or(0, Vec::len) as f64 / n.max(1) as f64).min(0.99);
    let mut bands = Vec::new();
    if !exact {
        bands.push(m("detailsNlBands", &[("percent", num("percent", level))]));
    }
    bands.push(m("detailsNlUnusual", &[("cut", num("fixed4", cut))]));
    details.push(join(bands));
    details.push(join(vec![p("detailsNlRsq"), p("detailsNlSource")]));
    (plain, details)
}
