//! In plain words and The details for the fitted line plot (P6), with the words of its tables,
//! readings, plots and glossary.

use serde_json::{Value, json};

use super::{chance, cutoff, join, list, m, num, p, p_value, share};

/// The level the model's and the terms' tests are read at.
pub const ALPHA: f64 = 0.05;

/// The most predictions and unusual rows In plain words names.
const MOST_NAMED: usize = 3;
const MOST_ROWS: usize = 8;

words! {
    // Tables.
    regCoefCaption: "Coefficients", "Coeficientes";
    regTerm: "Term", "Término";
    regCoef: "Coef", "Coef";
    regSeCoef: "SE Coef", "EE del coef.";
    regT: "T", "T";
    regP: "P", "P";
    regSummaryCaption: "Model summary", "Resumen del modelo";
    regS: "S", "S";
    regRsq: "R-sq (%)", "R-cuad. (%)";
    regRsqAdj: "R-sq(adj) (%)", "R-cuad.(ajust.) (%)";
    regRsqPred: "R-sq(pred) (%)", "R-cuad.(pred.) (%)";
    regPress: "PRESS", "PRESS";
    regAnovaCaption: "Analysis of variance", "Análisis de varianza";
    regSource: "Source", "Fuente";
    regDf: "DF", "GL";
    regSs: "SS", "SC";
    regMs: "MS", "MC";
    regF: "F", "F";
    regRegression: "Regression", "Regresión";
    regError: "Error", "Error";
    regTotal: "Total", "Total";
    regSequentialCaption: "Sequential analysis of variance", "Análisis de varianza secuencial";
    regSeqSs: "Seq SS", "SC sec.";
    regLinear: "Linear", "Lineal";
    regQuadratic: "Quadratic", "Cuadrático";
    regCubic: "Cubic", "Cúbico";
    regPredictCaption: "Predictions, with {percent}% intervals", "Predicciones, con intervalos del {percent}%";
    regFit: "Fit", "Ajuste";
    regSeFit: "SE Fit", "EE del ajuste";
    regCiLower: "CI lower", "IC inferior";
    regCiUpper: "CI upper", "IC superior";
    regPiLower: "PI lower", "IP inferior";
    regPiUpper: "PI upper", "IP superior";
    regNote: "Note", "Nota";
    regBeyond: "beyond the data", "fuera de los datos";
    regEmpty: "", "";
    regUnusualCaption: "Unusual observations", "Observaciones poco comunes";
    regObs: "Row", "Fila";
    regResid: "Residual", "Residuo";
    regStdResid: "Std Resid", "Residuo est.";
    regNoteR: "R: large residual", "R: residuo grande";
    regNoteX: "X: unusual X", "X: X poco común";
    regNoteBoth: "R and X", "R y X";
    regConstant: "Constant", "Constante";
    regName: "{name}", "{name}";
    regSquare: "{name}²", "{name}²";
    regCube: "{name}³", "{name}³";

    // Readings.
    regEquation: "{response} = {right}", "{response} = {right}";
    regPlus: "{first} + {coef} {term}", "{first} + {coef} {term}";
    regMinus: "{first} − {coef} {term}", "{first} − {coef} {term}";
    regModelShown: "The regression's p-value is {p}, below 0.05: {response} changes with {predictor}.", "El valor p de la regresión es {p}, menor que 0.05: {response} cambia con {predictor}.";
    regModelNone: "The regression's p-value is {p}, not below 0.05: no evidence that {response} changes with {predictor}.", "El valor p de la regresión es {p}, no menor que 0.05: no hay evidencia de que {response} cambie con {predictor}.";
    regTopShown: "The {term} term's sequential p-value is {p}, below 0.05: it improves the fit.", "El valor p secuencial del término {term} es {p}, menor que 0.05: mejora el ajuste.";
    regTopNone: "The {term} term's sequential p-value is {p}, not below 0.05: a simpler model may do as well.", "El valor p secuencial del término {term} es {p}, no menor que 0.05: un modelo más simple podría servir igual.";
    regRsqReading: "R-sq = {rsq}%: the model explains {rsq}% of the variation in {response}.", "R-cuad. = {rsq}%: el modelo explica el {rsq}% de la variación de {response}.";
    regUnusualReading: "Unusual observations: {count} (see the table).", "Observaciones poco comunes: {count} (ve la tabla).";

    // The plots.
    regTitle: "Fitted line plot of {response} against {predictor}", "Gráfica de línea ajustada de {response} contra {predictor}";
    regFitted: "Fitted line", "Línea ajustada";
    regCi: "{percent}% CI", "IC del {percent}%";
    regPi: "{percent}% PI", "IP del {percent}%";
    regKey: "The dots are the data and the solid line the fit; the inner dashed lines are the {percent}% confidence band for the average response, the outer ones the {percent}% prediction band for a single new observation.", "Los puntos son los datos y la línea continua el ajuste; las líneas punteadas interiores son la banda de confianza del {percent}% para la respuesta promedio, las exteriores la banda de predicción del {percent}% para una sola observación nueva.";
    regNormalTitle: "Normal probability plot of the residuals", "Gráfica de probabilidad normal de los residuos";
    regScore: "Normal score", "Puntuación normal";
    regNormalKey: "Residuals along the straight line are consistent with a normal distribution; a bend, or stragglers at the ends, are not.", "Residuos a lo largo de la recta son compatibles con una distribución normal; una curva, o puntos sueltos en los extremos, no.";
    regVersusFitsTitle: "Residuals versus fits", "Residuos contra ajustes";
    regFittedValue: "Fitted value", "Valor ajustado";
    regVersusFitsKey: "The residuals should scatter evenly about 0 at every fitted value; a curve suggests a missing term, a funnel a spread that changes.", "Los residuos deben dispersarse de forma pareja alrededor de 0 en cada valor ajustado; una curva sugiere un término faltante, un embudo una dispersión que cambia.";
    regOrderTitle: "Residuals versus order", "Residuos contra orden";
    regOrder: "Observation order", "Orden de observación";
    regOrderKey: "The residuals in the order of the data; runs or a trend suggest the process drifted while the data were taken.", "Los residuos en el orden de los datos; rachas o una tendencia sugieren que el proceso cambió mientras se tomaban los datos.";
    regHistogramTitle: "Histogram of the residuals", "Histograma de los residuos";
    regHistogramKey: "Each bar counts the residuals that fall in it; one peak in the middle that thins out evenly to both sides is what a normal spread looks like.", "Cada barra cuenta los residuos que caen en ella; un solo pico en el centro que se va aclarando por igual a ambos lados es lo que se ve con una dispersión normal.";
    regFrequency: "Frequency", "Frecuencia";

    // Glossary.
    regRsqTerm: "R-sq", "R-cuad.";
    regSTerm: "S", "S";
    regCiTerm: "Confidence interval for the fit", "Intervalo de confianza del ajuste";
    regPiTerm: "Prediction interval", "Intervalo de predicción";
    regResidTerm: "Residual", "Residuo";
    glossaryRegRsq: "the share of the response's variation about its mean that the fitted line explains; R-sq(adj) charges for each term, and R-sq(pred) says how well the model predicts observations left out of the fit.", "la parte de la variación de la respuesta alrededor de su media que explica la línea ajustada; R-cuad.(ajust.) cobra por cada término, y R-cuad.(pred.) dice qué tan bien predice el modelo observaciones que se dejan fuera del ajuste.";
    glossaryRegS: "the standard deviation of the points about the fitted line, √MSE, in the response's units.", "la desviación estándar de los puntos alrededor de la línea ajustada, √MC del error, en las unidades de la respuesta.";
    glossaryRegCi: "a range that holds the average response at a value of the predictor with the chosen confidence.", "un rango que contiene la respuesta promedio en un valor del predictor con la confianza elegida.";
    glossaryRegPi: "a range that holds a single new observation at a value of the predictor with the chosen confidence; wider than the confidence interval, since it adds the scatter of one observation.", "un rango que contiene una sola observación nueva en un valor del predictor con la confianza elegida; más ancho que el intervalo de confianza, ya que suma la dispersión de una observación.";
    glossaryRegResid: "an observation less its fitted value; a standardized residual divides it by its own standard deviation, S·√(1 − h).", "una observación menos su valor ajustado; un residuo estandarizado lo divide entre su propia desviación estándar, S·√(1 − h).";

    // In plain words.
    plainRegAskLine: "You asked how {response} changes with {predictor}, from {n} rows where both were measured, with {predictor} from {low} to {high}. StatLab drew the straight line that passes as close as it can to all the points.", "Preguntaste cómo cambia {response} con {predictor}, a partir de {n} filas donde se midieron las dos, con {predictor} de {low} a {high}. StatLab trazó la línea recta que pasa lo más cerca que puede de todos los puntos.";
    plainRegAskQuadratic: "You asked how {response} changes with {predictor}, from {n} rows where both were measured, with {predictor} from {low} to {high}. StatLab drew the curve with one bend that passes as close as it can to all the points.", "Preguntaste cómo cambia {response} con {predictor}, a partir de {n} filas donde se midieron las dos, con {predictor} de {low} a {high}. StatLab trazó la curva con una sola vuelta que pasa lo más cerca que puede de todos los puntos.";
    plainRegAskCubic: "You asked how {response} changes with {predictor}, from {n} rows where both were measured, with {predictor} from {low} to {high}. StatLab drew the curve that can bend twice and passes as close as it can to all the points.", "Preguntaste cómo cambia {response} con {predictor}, a partir de {n} filas donde se midieron las dos, con {predictor} de {low} a {high}. StatLab trazó la curva que puede dar dos vueltas y pasa lo más cerca que puede de todos los puntos.";
    plainRegUp: "Along the line, each step of {step} in {predictor} goes with {slope} more {response}.", "A lo largo de la línea, cada paso de {step} en {predictor} va con {slope} más de {response}.";
    plainRegDown: "Along the line, each step of {step} in {predictor} goes with {slope} less {response}.", "A lo largo de la línea, cada paso de {step} en {predictor} va con {slope} menos de {response}.";
    plainRegEnds: "At the smallest value of {predictor}, {low}, it gives {fitLow}; at the largest, {high}, it gives {fitHigh}.", "En el valor más chico de {predictor}, {low}, da {fitLow}; en el más grande, {high}, da {fitHigh}.";
    plainRegExplains: "It explains {rsq}% of the ups and downs in {response}; the rest is scatter that {predictor} does not account for, and the points sit a typical distance of {s} above or below it.", "Explica el {rsq}% de las subidas y bajadas de {response}; el resto es dispersión que {predictor} no explica, y los puntos quedan a una distancia típica de {s} por encima o por debajo.";
    plainRegExact: "Every point sits on it exactly, so it accounts for all of the ups and downs in {response}, and luck plays no part.", "Todos los puntos caen exactamente sobre ella, así que da cuenta de todas las subidas y bajadas de {response}, y el azar no tiene nada que ver.";
    plainRegFlat: "Every {response} is the same, so there is nothing for {predictor} to account for.", "Todos los valores de {response} son iguales, así que no hay nada que {predictor} tenga que explicar.";
    plainRegHowSure: "How sure is that? If {response} did not change with {predictor} at all, the chance of a pattern at least this strong from luck alone (the p-value) would be {p}: luck would give it {chance}.", "¿Qué tan seguro es eso? Si {response} no cambiara con {predictor} en absoluto, la probabilidad de ver un patrón al menos así de fuerte solo por azar (el valor p) sería {p}: el azar lo daría {chance}.";
    plainRegReal: "That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that {response} does change with {predictor}.", "Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que {response} sí cambia con {predictor}.";
    plainRegNotReal: "That is not rarer than the usual cutoff of {cutoff}, so there is no clear sign that {response} changes with {predictor}, though that is not proof that it does not.", "Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal clara de que {response} cambie con {predictor}, aunque eso no prueba que no cambie.";
    plainRegBendKeep: "Does the bend help? Without it, a {simpler} would leave more scatter, and the chance of an improvement this large from luck alone is {p}, rarer than the cutoff, so the bend is worth keeping.", "¿Ayuda la vuelta? Sin ella, una {simpler} dejaría más dispersión, y la probabilidad de una mejora así de grande solo por azar es {p}, más rara que el umbral, así que vale la pena conservar la vuelta.";
    plainRegBendDrop: "Does the bend help? Without it, a {simpler} would leave a little more scatter, but the chance of an improvement this large from luck alone is {p}, not rarer than the cutoff, so the bend may be luck: try the {simpler} too.", "¿Ayuda la vuelta? Sin ella, una {simpler} dejaría un poco más de dispersión, pero la probabilidad de una mejora así de grande solo por azar es {p}, no más rara que el umbral, así que la vuelta puede ser azar: prueba también la {simpler}.";
    plainRegSimplerLine: "straight line", "línea recta";
    plainRegSimplerQuadratic: "curve with one bend", "curva con una sola vuelta";
    plainRegPredict: "With {predictor} at {at}, it predicts {fit} for {response}. The average {response} there likely lies between {ciLow} and {ciHigh}, and a single new value between {piLow} and {piHigh}; ranges worked out this way hold the true value in {share} studies like this one.", "Con {predictor} en {at}, predice {fit} de {response}. El promedio de {response} ahí probablemente está entre {ciLow} y {ciHigh}, y un solo valor nuevo entre {piLow} y {piHigh}; los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainRegBeyond: "That {predictor} is outside the range you measured, so this is a guess that assumes the pattern carries on.", "Ese {predictor} está fuera del rango que mediste, así que esto es una suposición de que el patrón sigue igual.";
    plainRegUnusual: "Some points stand apart: {list}. Check that they were measured and written down right, since a point far from the rest can pull the line toward itself.", "Algunos puntos se apartan: {list}. Revisa que se hayan medido y anotado bien, porque un punto lejos del resto puede jalar la línea hacia sí.";
    plainRegRowAway: "{rows}, far above or below the line", "{rows}, muy por encima o por debajo de la línea";
    plainRegRowEdge: "{rows}, far out along {predictor}", "{rows}, muy lejos a lo largo de {predictor}";
    plainRegRowBoth: "{rows}, far out along {predictor} and far from the line", "{rows}, muy lejos a lo largo de {predictor} y lejos de la línea";
    plainRegRow: "row {row}", "la fila {row}";
    plainRegRows: "rows {rows}", "las filas {rows}";
    plainRegMore: "{count} more", "{count} más";
    plainRegNextReal: "Next: look at the plots of the leftovers, each point's distance above or below the line. They should scatter evenly around zero with no pattern; a pattern means the line misses something. And moving together is not proof that one causes the other.", "Siguiente paso: mira las gráficas de lo que sobra, la distancia de cada punto por encima o por debajo de la línea. Deben dispersarse parejo alrededor de cero sin ningún patrón; un patrón quiere decir que la línea pasa algo por alto. Y moverse juntas no prueba que una cause a la otra.";
    plainRegNextNone: "Next: if you expected a link, measure over a wider range of {predictor} or collect more rows; another factor may matter more than this one.", "Siguiente paso: si esperabas una relación, mide en un rango más amplio de {predictor} o junta más filas; puede que otro factor importe más que este.";
    plainRegNextExact: "Next: points that fall exactly on a line are unusual in measured data; check that {response} was not worked out from {predictor}.", "Siguiente paso: que los puntos caigan exactamente sobre una línea es raro en datos medidos; revisa que {response} no se haya calculado a partir de {predictor}.";

    // The details.
    detailsRegFit: "Least squares fit of {response} on {predictor} ({model}) from n = {n} observations: {equation}. S = √MSE = {s}, R² = 1 − SSE/SST = {r2}%, R²(adj) = 1 − MSE/(SST/(n − 1)) = {adj}%.", "Ajuste por mínimos cuadrados de {response} sobre {predictor} ({model}) a partir de n = {n} observaciones: {equation}. S = √MCE = {s}, R² = 1 − SCE/SCT = {r2}%, R²(ajust.) = 1 − MCE/(SCT/(n − 1)) = {adj}%.";
    detailsRegFitExact: "Least squares fit of {response} on {predictor} ({model}) from n = {n} observations: {equation}. The points lie on it to the doubles' rounding (SSE within (8ε)² of SST is taken as 0), so S = 0 and the tests have no value.", "Ajuste por mínimos cuadrados de {response} sobre {predictor} ({model}) a partir de n = {n} observaciones: {equation}. Los puntos caen sobre él salvo el redondeo de los dobles (una SCE dentro de (8ε)² de la SCT se toma como 0), así que S = 0 y las pruebas no tienen valor.";
    detailsRegFlat: "The response does not vary (SST = 0), so R² and the tests have no value.", "La respuesta no varía (SCT = 0), así que R² y las pruebas no tienen valor.";
    detailsRegPress: "PRESS = Σ(eᵢ/(1 − hᵢ))² = {press}, so R²(pred) = 1 − PRESS/SST = {pred}%.", "PRESS = Σ(eᵢ/(1 − hᵢ))² = {press}, así que R²(pred.) = 1 − PRESS/SCT = {pred}%.";
    detailsRegEnds: "The data's {predictor} runs from {low} to {high}, where the fit is ŷ = {fitLow} and ŷ = {fitHigh}.", "Los valores de {predictor} en los datos van de {low} a {high}, donde el ajuste es ŷ = {fitLow} y ŷ = {fitHigh}.";
    detailsRegStep: "A step of Δx = {step} in {predictor} moves the fit by b₁·Δx = {slope}.", "Un paso de Δx = {step} en {predictor} mueve el ajuste en b₁·Δx = {slope}.";
    detailsRegPressNone: "An observation has leverage 1 (it alone fixes the fit at its x), so PRESS and R²(pred) have no value.", "Una observación tiene influencia 1 (sola fija el ajuste en su x), así que PRESS y R²(pred.) no tienen valor.";
    detailsRegF: "Analysis of variance: F = MS(regression)/MSE = {f} on {d} and {df} degrees of freedom, p = {p}; each coefficient's t = b/SE(b) on {df} degrees of freedom, SE(b) = S·√[(XᵀX)⁻¹]ₖₖ.", "Análisis de varianza: F = MC(regresión)/MCE = {f} con {d} y {df} grados de libertad, p = {p}; la t de cada coeficiente = b/EE(b) con {df} grados de libertad, EE(b) = S·√[(XᵀX)⁻¹]ₖₖ.";
    detailsRegSequential: "Sequential sums of squares: adding the {term} term to the polynomial below it adds {ss} to the regression's sum of squares; F = SS/(SSEₖ/(n − k − 1)) = {f} on 1 and {df} degrees of freedom, p = {p}.", "Sumas de cuadrados secuenciales: agregar el término {term} al polinomio de grado menor agrega {ss} a la suma de cuadrados de la regresión; F = SC/(SCEₖ/(n − k − 1)) = {f} con 1 y {df} grados de libertad, p = {p}.";
    detailsRegBands: "With h = x₀ᵀ(XᵀX)⁻¹x₀ at a value x₀, the {percent} confidence interval for the mean response is ŷ ± t·S·√h and the prediction interval for one new observation ŷ ± t·S·√(1 + h), t = t(1 − α/2, {df}) = {t}.", "Con h = x₀ᵀ(XᵀX)⁻¹x₀ en un valor x₀, el intervalo de confianza del {percent} para la respuesta media es ŷ ± t·S·√h y el intervalo de predicción para una observación nueva ŷ ± t·S·√(1 + h), t = t(1 − α/2, {df}) = {t}.";
    detailsRegUnusual: "An observation is flagged R for a standardized residual eᵢ/(S·√(1 − hᵢ)) beyond ±2 and X for a leverage hᵢ above 3p/n = {cut}.", "Una observación se marca R por un residuo estandarizado eᵢ/(S·√(1 − hᵢ)) más allá de ±2 y X por una influencia hᵢ mayor que 3p/n = {cut}.";
    detailsRegNumerics: "StatLab fits the polynomial by Householder QR in double-double arithmetic, x centred and scaled by a power of two, which reproduces the certified values of NIST's Statistical Reference Datasets (Norris, Pontius, NoInt1 and 2, Longley, Filip and Wampler 1 to 5) to at least 13 digits. The method follows Montgomery, Peck and Vining, Introduction to Linear Regression Analysis (5th ed., 2012), chapters 2, 3 and 7.", "StatLab ajusta el polinomio por QR de Householder en aritmética doble-doble, con x centrada y escalada por una potencia de dos, lo que reproduce los valores certificados de los Statistical Reference Datasets de NIST (Norris, Pontius, NoInt1 y 2, Longley, Filip y Wampler 1 a 5) con al menos 13 dígitos. El método sigue a Montgomery, Peck y Vining, Introduction to Linear Regression Analysis (5.ª ed., 2012), capítulos 2, 3 y 7.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

/// A term's name: the constant, the predictor, or its square or cube.
pub fn term(predictor: &Value, power: u64) -> Value {
    match power {
        0 => p("regConstant"),
        1 => m("regName", &[("name", predictor.clone())]),
        2 => m("regSquare", &[("name", predictor.clone())]),
        _ => m("regCube", &[("name", predictor.clone())]),
    }
}

/// The fitted equation as a message: "y = b₀ + b₁ x − b₂ x²".
pub fn equation(response: &Value, predictor: &Value, coefficients: &[Value]) -> Value {
    let first = coefficients.first().and_then(|c| f(&c["coef"])).unwrap_or(f64::NAN);
    let mut right = num("sig6", first);
    for coefficient in coefficients.iter().skip(1) {
        let b = f(&coefficient["coef"]).unwrap_or(f64::NAN);
        let power = coefficient["power"].as_u64().unwrap_or(1);
        right = m(
            if b < 0.0 { "regMinus" } else { "regPlus" },
            &[("first", right), ("coef", num("sig6", b.abs())), ("term", term(predictor, power))],
        );
    }
    m("regEquation", &[("response", response.clone()), ("right", right)])
}

/// The p-value's format, as the tables show it.
fn pv(x: f64) -> Value {
    super::p_shown(x)
}

/// The fitted line plot.
pub fn fitted_line_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let predictor = json!(meta["predictor"].as_str().unwrap_or_default());
    let count = |n: usize| num("count", n as f64);
    // Every number is quoted as the tables and The details show it.
    let sig = |x: f64| num("sig6", x);
    let x_value = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let degree = value["degree"].as_u64().unwrap_or(1);
    let level = f(&meta["level"]).unwrap_or(0.95);
    let (low, high) = (f(&value["xMin"]).unwrap_or(f64::NAN), f(&value["xMax"]).unwrap_or(f64::NAN));
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    let curve: Vec<&Value> = value["curve"].as_array().into_iter().flatten().collect();
    let fit_low = curve.first().and_then(|point| f(&point["fit"])).unwrap_or(f64::NAN);
    let fit_high = curve.last().and_then(|point| f(&point["fit"])).unwrap_or(f64::NAN);
    let s = f(&value["s"]);
    let r_squared = f(&value["rSquared"]);
    let model_p = f(&value["regression"]["p"]);
    let flat = r_squared.is_none();
    let exact = !flat && s == Some(0.0);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question and the line.
    let ask =
        [("response", response.clone()), ("predictor", predictor.clone()), ("n", count(n)), ("low", x_value(low)), ("high", x_value(high))];
    let mut opening = vec![m(
        match degree {
            1 => "plainRegAskLine",
            2 => "plainRegAskQuadratic",
            _ => "plainRegAskCubic",
        },
        &ask,
    )];
    // A step the predictor's own range holds: the power of ten at most its width.
    let width = high - low;
    let step = if width.is_finite() && width > 0.0 { 10f64.powi(width.log10().floor() as i32) } else { 1.0 };
    let slope = if degree == 1 { coefficients.get(1).and_then(|c| f(&c["coef"])) } else { None };
    if let Some(slope) = slope {
        opening.push(m(
            if slope < 0.0 { "plainRegDown" } else { "plainRegUp" },
            &[
                ("predictor", predictor.clone()),
                ("step", x_value(step)),
                ("slope", sig(slope.abs() * step)),
                ("response", response.clone()),
            ],
        ));
    }
    opening.push(m(
        "plainRegEnds",
        &[
            ("predictor", predictor.clone()),
            ("low", x_value(low)),
            ("fitLow", sig(fit_low)),
            ("high", x_value(high)),
            ("fitHigh", sig(fit_high)),
        ],
    ));
    plain.push(join(opening));

    // How well it fits, and how sure the link is.
    if flat {
        plain.push(m("plainRegFlat", &[("response", response.clone()), ("predictor", predictor.clone())]));
    } else if exact {
        plain.push(m("plainRegExact", &[("response", response.clone())]));
    } else {
        plain.push(m(
            "plainRegExplains",
            &[
                ("rsq", num("fixed2", 100.0 * r_squared.unwrap_or(f64::NAN))),
                ("response", response.clone()),
                ("predictor", predictor.clone()),
                ("s", sig(s.unwrap_or(f64::NAN))),
            ],
        ));
    }
    let real = model_p.is_some_and(|p_value| p_value < ALPHA);
    if let Some(p_value) = model_p {
        plain.push(join(vec![
            m(
                "plainRegHowSure",
                &[
                    ("response", response.clone()),
                    ("predictor", predictor.clone()),
                    ("p", p_value_of(p_value)),
                    ("chance", chance(p_value)),
                ],
            ),
            m(
                if real { "plainRegReal" } else { "plainRegNotReal" },
                &[("cutoff", cutoff(ALPHA)), ("response", response.clone()), ("predictor", predictor.clone())],
            ),
        ]));
    }
    // The bend.
    let sequential: Vec<Value> = value["sequential"].as_array().cloned().unwrap_or_default();
    let top_p = sequential.last().and_then(|line| f(&line["p"]));
    if degree > 1
        && let Some(p_value) = top_p
    {
        let simpler = p(if degree == 2 { "plainRegSimplerLine" } else { "plainRegSimplerQuadratic" });
        plain.push(m(
            if p_value < ALPHA { "plainRegBendKeep" } else { "plainRegBendDrop" },
            &[("simpler", simpler), ("p", p_value_of(p_value))],
        ));
    }
    // The predictions.
    for at in value["predictions"].as_array().into_iter().flatten().take(MOST_NAMED) {
        let x0 = f(&at["x"]).unwrap_or(f64::NAN);
        let mut said = vec![m(
            "plainRegPredict",
            &[
                ("predictor", predictor.clone()),
                ("at", x_value(x0)),
                ("response", response.clone()),
                ("fit", sig(f(&at["fit"]).unwrap_or(f64::NAN))),
                ("ciLow", sig(f(&at["ciLower"]).unwrap_or(f64::NAN))),
                ("ciHigh", sig(f(&at["ciUpper"]).unwrap_or(f64::NAN))),
                ("piLow", sig(f(&at["piLower"]).unwrap_or(f64::NAN))),
                ("piHigh", sig(f(&at["piUpper"]).unwrap_or(f64::NAN))),
                ("share", share(level)),
            ],
        )];
        if at["extrapolated"].as_bool() == Some(true) {
            said.push(m("plainRegBeyond", &[("predictor", predictor.clone())]));
        }
        plain.push(join(said));
    }
    // The unusual points.
    let unusual: Vec<Value> = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        // The rows named, grouped by why they stand apart.
        let mut items = Vec::new();
        for key in ["plainRegRowAway", "plainRegRowEdge", "plainRegRowBoth"] {
            let rows: Vec<Value> = unusual
                .iter()
                .take(MOST_ROWS)
                .filter(|u| {
                    let (away, edge) = (u["largeResidual"].as_bool() == Some(true), u["unusualX"].as_bool() == Some(true));
                    key == match (away, edge) {
                        (true, true) => "plainRegRowBoth",
                        (true, false) => "plainRegRowAway",
                        _ => "plainRegRowEdge",
                    }
                })
                .map(|u| count(u["row"].as_u64().unwrap_or(0) as usize))
                .collect();
            let rows = match rows.len() {
                0 => continue,
                1 => m("plainRegRow", &[("row", rows[0].clone())]),
                _ => m("plainRegRows", &[("rows", list(rows))]),
            };
            items.push(m(key, &[("rows", rows), ("predictor", predictor.clone())]));
        }
        if unusual.len() > MOST_ROWS {
            items.push(m("plainRegMore", &[("count", count(unusual.len() - MOST_ROWS))]));
        }
        plain.push(m("plainRegUnusual", &[("list", list(items))]));
    }
    // What to do next.
    plain.push(if exact {
        m("plainRegNextExact", &[("response", response.clone()), ("predictor", predictor.clone())])
    } else if real {
        p("plainRegNextReal")
    } else {
        m("plainRegNextNone", &[("predictor", predictor.clone())])
    });

    // The details.
    let model = p(match degree {
        1 => "regLinear",
        2 => "regQuadratic",
        _ => "regCubic",
    });
    let df = f(&value["error"]["df"]).unwrap_or(f64::NAN);
    let fit_values = [
        ("response", response.clone()),
        ("predictor", predictor.clone()),
        ("model", model),
        ("n", count(n)),
        ("equation", equation(&response, &predictor, &coefficients)),
    ];
    if flat {
        details.push(join(vec![m("detailsRegFitExact", &fit_values), p("detailsRegFlat")]));
    } else if exact {
        details.push(m("detailsRegFitExact", &fit_values));
    } else {
        let mut values = fit_values.to_vec();
        values.extend([
            ("s", sig(s.unwrap_or(f64::NAN))),
            ("r2", num("fixed2", 100.0 * r_squared.unwrap_or(f64::NAN))),
            ("adj", num("fixed2", 100.0 * f(&value["rSquaredAdj"]).unwrap_or(f64::NAN))),
        ]);
        let mut first = vec![m("detailsRegFit", &values)];
        first.push(match (f(&value["press"]), f(&value["rSquaredPred"])) {
            (Some(press), Some(pred)) => m("detailsRegPress", &[("press", sig(press)), ("pred", num("fixed2", 100.0 * pred))]),
            _ => p("detailsRegPressNone"),
        });
        details.push(join(first));
        let mut along = vec![m(
            "detailsRegEnds",
            &[
                ("predictor", predictor.clone()),
                ("low", x_value(low)),
                ("fitLow", sig(fit_low)),
                ("high", x_value(high)),
                ("fitHigh", sig(fit_high)),
            ],
        )];
        if let Some(slope) = slope {
            along.push(m("detailsRegStep", &[("predictor", predictor.clone()), ("step", x_value(step)), ("slope", sig(slope * step))]));
        }
        details.push(join(along));
        if let (Some(f_value), Some(p_value)) = (f(&value["regression"]["f"]), model_p) {
            details.push(m(
                "detailsRegF",
                &[("f", num("fixed2", f_value)), ("d", count(degree as usize)), ("df", num("count", df)), ("p", pv(p_value))],
            ));
        }
        if degree > 1
            && let (Some(line), Some(p_value)) = (sequential.last(), top_p)
        {
            details.push(m(
                "detailsRegSequential",
                &[
                    ("term", p(if degree == 2 { "regQuadratic" } else { "regCubic" })),
                    ("ss", sig(f(&line["ss"]).unwrap_or(f64::NAN))),
                    ("f", num("fixed2", f(&line["f"]).unwrap_or(f64::NAN))),
                    ("df", num("count", df)),
                    ("p", pv(p_value)),
                ],
            ));
        }
        details.push(m(
            "detailsRegBands",
            &[("percent", num("percent", level)), ("df", num("count", df)), ("t", num("fixed4", f(&value["tValue"]).unwrap_or(f64::NAN)))],
        ));
        let cut = (3.0 * (degree as f64 + 1.0) / n as f64).min(0.99);
        details.push(m("detailsRegUnusual", &[("cut", num("fixed4", cut))]));
    }
    details.push(p("detailsRegNumerics"));
    (plain, details)
}

/// A p-value as plain words give it.
fn p_value_of(x: f64) -> Value {
    p_value(x)
}
