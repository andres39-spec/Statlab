//! In plain words and The details for trend analysis (P9), with the words of its tables, chart,
//! readings and glossary.

use serde_json::Value;

use super::{join, m, num, p};

words! {
    // Tables and chart.
    trLinear: "Linear", "Lineal";
    trQuadratic: "Quadratic", "Cuadrático";
    trExponential: "Exponential growth", "Crecimiento exponencial";
    trScurve: "S-curve (Pearl-Reed logistic)", "Curva S (logística de Pearl-Reed)";
    trModelTable: "Fitted trend: {model}", "Tendencia ajustada: {model}";
    trTerm: "Term", "Término";
    trCoefficient: "Coefficient", "Coeficiente";
    trB0: "b₀", "b₀";
    trB1: "b₁", "b₁";
    trB2: "b₂", "b₂";
    trPower: "a (10ᵃ)", "a (10ᵃ)";
    trIntercept: "Intercept, ŷ at t = 0", "Intersección, ŷ en t = 0";
    trAsymptote: "Asymptote, 10ᵃ/b₀", "Asíntota, 10ᵃ/b₀";
    trStartLevel: "Starting level, 10ᵃ/b₀ (as t runs back)", "Nivel inicial, 10ᵃ/b₀ (al retroceder t)";
    trAccuracy: "Accuracy measures", "Medidas de exactitud";
    trMape: "MAPE", "MAPE";
    trMad: "MAD", "MAD";
    trMsd: "MSD", "MSD";
    trForecasts: "Forecasts", "Pronósticos";
    trPeriod: "Period", "Periodo";
    trForecast: "Forecast", "Pronóstico";
    trActual: "Value in the worksheet", "Valor en la hoja";
    trEach: "Each value", "Cada valor";
    trTime: "Time (t)", "Tiempo (t)";
    trFit: "Fit", "Ajuste";
    trFits: "Fits", "Ajustes";
    trDetrended: "Detrended (value − fit)", "Sin tendencia (valor − ajuste)";
    trData: "Data", "Datos";
    trPlotTitle: "Trend analysis of {name}", "Análisis de tendencia de {name}";
    trKey: "The data (points and line), the fitted trend and the forecasts (dashed) against time.", "Los datos (puntos y línea), la tendencia ajustada y los pronósticos (discontinuos) contra el tiempo.";
    trEqLinear: "ŷₜ = {b0} + {b1}·t", "ŷₜ = {b0} + {b1}·t";
    trEqQuadratic: "ŷₜ = {b0} + {b1}·t + {b2}·t²", "ŷₜ = {b0} + {b1}·t + {b2}·t²";
    trEqExponential: "ŷₜ = {b0}·{b1}ᵗ", "ŷₜ = {b0}·{b1}ᵗ";
    trEqScurve: "ŷₜ = 10^{power}/({b0} + {b1}·{b2}ᵗ)", "ŷₜ = 10^{power}/({b0} + {b1}·{b2}ᵗ)";
    // Readings.
    trReadEquation: "{model}: {equation}.", "{model}: {equation}.";
    trReadAccuracy: "MAPE = {mape}, MAD = {mad}, MSD = {msd}.", "MAPE = {mape}, MAD = {mad}, MSD = {msd}.";
    trReadNoCeiling: "The best S-curve has b₀ ≤ 0: it rises without a ceiling over these data.", "La mejor curva S tiene b₀ ≤ 0: sube sin techo sobre estos datos.";
    trReadNoStart: "The best S-curve has b₀ ≤ 0 and b₂ > 1: it falls toward 0 over these data, from no starting level.", "La mejor curva S tiene b₀ ≤ 0 y b₂ > 1: baja hacia 0 sobre estos datos, sin nivel inicial.";
    trReadMissing: "{count} missing values were left out; each value keeps its place in time.", "Se dejaron fuera {count} valores faltantes; cada valor conserva su lugar en el tiempo.";
    // Glossary.
    trMapeTerm: "MAPE", "MAPE";
    trMadTerm: "MAD", "MAD";
    trMsdTerm: "MSD", "MSD";
    glossaryTrMape: "mean absolute percentage error: the average of |yₜ − ŷₜ|/|yₜ| over the values that are not 0, as a percentage.", "error porcentual absoluto medio: el promedio de |yₜ − ŷₜ|/|yₜ| sobre los valores distintos de 0, en porcentaje.";
    glossaryTrMad: "mean absolute deviation: the average of |yₜ − ŷₜ|, in the data's units.", "desviación absoluta media: el promedio de |yₜ − ŷₜ|, en las unidades de los datos.";
    glossaryTrMsd: "mean squared deviation: the average of (yₜ − ŷₜ)², in the data's units squared; it weighs large misses most.", "desviación cuadrática media: el promedio de (yₜ − ŷₜ)², en las unidades de los datos al cuadrado; pesa más los errores grandes.";

    // In plain words.
    plainTrIntro: "A trend analysis draws one smooth line through {name}, taken in time order, to show which way it is heading and to carry that line forward as a guess at the next values.", "Un análisis de tendencia traza una línea suave a través de {name}, tomado en orden de tiempo, para mostrar hacia dónde va y prolongar esa línea como una suposición de los siguientes valores.";
    plainTrLinearUp: "Here the line is straight: {name} rises by about {step} each period.", "Aquí la línea es recta: {name} sube cerca de {step} cada periodo.";
    plainTrLinearDown: "Here the line is straight: {name} falls by about {step} each period.", "Aquí la línea es recta: {name} baja cerca de {step} cada periodo.";
    plainTrLinearFlat: "Here the line is straight and flat: {name} neither rises nor falls over time.", "Aquí la línea es recta y plana: {name} no sube ni baja con el tiempo.";
    plainTrQuadUp: "Here the line bends upward: from about {first} at the start it ends near {last}, and each period it climbs a little faster than the one before, or falls a little slower.", "Aquí la línea se curva hacia arriba: de cerca de {first} al inicio termina cerca de {last}, y cada periodo sube un poco más rápido que el anterior, o baja un poco más despacio.";
    plainTrQuadDown: "Here the line bends downward: from about {first} at the start it ends near {last}, and each period it climbs a little slower than the one before, or falls a little faster.", "Aquí la línea se curva hacia abajo: de cerca de {first} al inicio termina cerca de {last}, y cada periodo sube un poco más despacio que el anterior, o baja un poco más rápido.";
    plainTrGrowth: "Here the line grows by the same share each period: {name} grows by about {rate} percent a period, so it would double in about {double} periods if that went on.", "Aquí la línea crece en la misma proporción cada periodo: {name} crece cerca de {rate} por ciento por periodo, así que se duplicaría en unos {double} periodos si eso siguiera.";
    plainTrShrink: "Here the line shrinks by the same share each period: {name} falls by about {rate} percent a period, so it would halve in about {double} periods if that went on.", "Aquí la línea se reduce en la misma proporción cada periodo: {name} baja cerca de {rate} por ciento por periodo, así que se reduciría a la mitad en unos {double} periodos si eso siguiera.";
    plainTrScurveRise: "Here the line is an S-shaped curve: {name} rises and levels off toward a ceiling of about {ceiling}.", "Aquí la línea es una curva en forma de S: {name} sube y se va nivelando hacia un techo de cerca de {ceiling}.";
    plainTrScurveFallTo: "Here the line is an S-shaped curve: {name} falls and levels off toward a floor of about {floor}.", "Aquí la línea es una curva en forma de S: {name} baja y se va nivelando hacia un piso de cerca de {floor}.";
    plainTrScurveFall: "Here the line is an S-shaped curve: {name} falls and levels off toward a floor near 0.", "Aquí la línea es una curva en forma de S: {name} baja y se va nivelando hacia un piso cerca de 0.";
    plainTrScurveNoCeiling: "Here the S-shaped curve that fits best has no ceiling: over these data {name} keeps rising faster and faster, and shows no sign yet of levelling off, so another shape, such as steady growth, may describe it as well.", "Aquí la curva en forma de S que mejor ajusta no tiene techo: sobre estos datos {name} sigue subiendo cada vez más rápido y aún no muestra señal de nivelarse, así que otra forma, como un crecimiento constante, puede describirlo igual de bien.";
    plainTrMiss: "On average the line misses the values by {mad}, which is {mape} percent of a typical value; that average miss is the yardstick to compare one kind of line with another on the same data: the smaller, the closer the line follows them.", "En promedio la línea falla por {mad}, que es el {mape} por ciento de un valor típico; esa falla promedio es la vara para comparar un tipo de línea con otro sobre los mismos datos: cuanto menor, más de cerca los sigue la línea.";
    plainTrMissNoPercent: "On average the line misses the values by {mad}; that average miss is the yardstick to compare one kind of line with another on the same data: the smaller, the closer the line follows them.", "En promedio la línea falla por {mad}; esa falla promedio es la vara para comparar un tipo de línea con otro sobre los mismos datos: cuanto menor, más de cerca los sigue la línea.";
    plainTrForecastOne: "Carried forward one period, the line gives {first} for period {from}.", "Prolongada un periodo, la línea da {first} para el periodo {from}.";
    plainTrForecast: "Carried forward, the line gives {first} for period {from} and {last} for period {to}.", "Prolongada, la línea da {first} para el periodo {from} y {last} para el periodo {to}.";
    plainTrForecastCaution: "These guesses assume the past pattern simply goes on, and they come with no range: the further ahead they reach, the less they can be trusted.", "Estas suposiciones dan por hecho que el patrón pasado simplemente continúa, y no traen ningún rango: cuanto más lejos llegan, menos se puede confiar en ellas.";
    plainTrForecastBlowUp: "Some guesses are missing, because the curve runs off past every number before it reaches those periods.", "Faltan algunas suposiciones, porque la curva se dispara más allá de todo número antes de llegar a esos periodos.";
    plainTrMissing: "{count} values were missing; they were left out, and every other value kept its place in time.", "Faltaban {count} valores; se dejaron fuera, y cada uno de los demás conservó su lugar en el tiempo.";
    plainTrMissingOne: "One value was missing; it was left out, and every other value kept its place in time.", "Faltaba un valor; se dejó fuera, y cada uno de los demás conservó su lugar en el tiempo.";
    plainTrOrigin: "Only the first {origin} rows were used to draw the line, so the {later} rows after them can show how well its guesses would have done.", "Solo se usaron las primeras {origin} filas para trazar la línea, así que las {later} filas que siguen pueden mostrar qué tan bien habrían salido sus suposiciones.";
    plainTrNext: "Next: look at the plot for a pattern the line leaves behind, such as a rise and fall that repeats every year; if there is one, a decomposition separates that repeating pattern from the trend.", "Siguiente: mira la gráfica buscando un patrón que la línea deja atrás, como una subida y bajada que se repite cada año; si lo hay, una descomposición separa ese patrón repetido de la tendencia.";

    // The details.
    detailsTrLinear: "Linear trend fitted by least squares to the {n} values at t = 1, …, {end}: {equation}. The slope b₁ is the change per period.", "Tendencia lineal ajustada por mínimos cuadrados a los {n} valores en t = 1, …, {end}: {equation}. La pendiente b₁ es el cambio por periodo.";
    detailsTrQuadratic: "Quadratic trend fitted by least squares to the {n} values at t = 1, …, {end}: {equation}. The curvature 2b₂ is the change in the slope from one period to the next.", "Tendencia cuadrática ajustada por mínimos cuadrados a los {n} valores en t = 1, …, {end}: {equation}. La curvatura 2b₂ es el cambio de la pendiente de un periodo al siguiente.";
    detailsTrExponential: "Exponential growth trend {equation}, fitted to the {n} values at t = 1, …, {end} by nonlinear least squares on the data's own scale (the b₀ and b₁ that minimize Σ(yₜ − ŷₜ)², by Gauss-Newton steps from the straight line through ln yₜ, then Newton's method on the normal equations): the growth per period is b₁ − 1 = {growth}, {rate}% a period, which doubles or halves the value every ln 2/|ln b₁| = {double} periods. Common quality software's help does not say how it fits this model; a fit on ln yₜ instead would weigh small values more and give other coefficients.", "Tendencia de crecimiento exponencial {equation}, ajustada a los {n} valores en t = 1, …, {end} por mínimos cuadrados no lineales en la escala de los datos (los b₀ y b₁ que minimizan Σ(yₜ − ŷₜ)², por pasos de Gauss-Newton desde la recta por ln yₜ y luego el método de Newton sobre las ecuaciones normales): el crecimiento por periodo es b₁ − 1 = {growth}, {rate}% por periodo, que duplica o reduce a la mitad el valor cada ln 2/|ln b₁| = {double} periodos. La ayuda del software de calidad habitual no dice cómo ajusta este modelo; un ajuste sobre ln yₜ pesaría más los valores pequeños y daría otros coeficientes.";
    detailsTrScurve: "S-curve trend, Pearl and Reed's logistic (Proceedings of the National Academy of Sciences 6, 1920, 275–288), {equation}, with 10ᵃ the smallest power of ten at or above the largest value (a = {power}, a scale that changes no fit), fitted to the {n} values at t = 1, …, {end} by nonlinear least squares on the data's own scale, from eleven starts (the straight line through ln(K/yₜ − 1) for ceilings K from 1.0001 to 10 times the largest value), keeping the fit with the least Σ(yₜ − ŷₜ)². Intercept 10ᵃ/(b₀ + b₁) = {intercept}; asymptotic rate b₂ = {rate}.", "Tendencia de curva S, la logística de Pearl y Reed (Proceedings of the National Academy of Sciences 6, 1920, 275–288), {equation}, con 10ᵃ la menor potencia de diez igual o mayor que el valor más grande (a = {power}, una escala que no cambia el ajuste), ajustada a los {n} valores en t = 1, …, {end} por mínimos cuadrados no lineales en la escala de los datos, desde once inicios (la recta por ln(K/yₜ − 1) para techos K de 1.0001 a 10 veces el valor más grande), conservando el ajuste con la menor Σ(yₜ − ŷₜ)². Intersección 10ᵃ/(b₀ + b₁) = {intercept}; tasa asintótica b₂ = {rate}.";
    detailsTrAsymptote: "Asymptote 10ᵃ/b₀ = {asymptote}.", "Asíntota 10ᵃ/b₀ = {asymptote}.";
    detailsTrNoAsymptote: "Here b₀ ≤ 0, so the curve has no asymptote: it rises without bound and reaches infinity where b₀ + b₁·b₂ᵗ = 0.", "Aquí b₀ ≤ 0, así que la curva no tiene asíntota: sube sin límite y llega al infinito donde b₀ + b₁·b₂ᵗ = 0.";
    detailsTrStartFall: "Since b₂ > 1, 10ᵃ/b₀ = {level} is the curve's starting level, which it approaches as t runs back before the data, not an asymptote ahead: as t grows the curve falls toward 0.", "Como b₂ > 1, 10ᵃ/b₀ = {level} es el nivel inicial de la curva, al que se acerca al retroceder t antes de los datos, no una asíntota por delante: al crecer t la curva baja hacia 0.";
    detailsTrStartRise: "Since b₂ > 1, 10ᵃ/b₀ = {level} is the curve's starting level, which it approaches as t runs back before the data, not an asymptote ahead: as t grows the curve rises without bound and reaches infinity where b₀ + b₁·b₂ᵗ = 0.", "Como b₂ > 1, 10ᵃ/b₀ = {level} es el nivel inicial de la curva, al que se acerca al retroceder t antes de los datos, no una asíntota por delante: al crecer t la curva sube sin límite y llega al infinito donde b₀ + b₁·b₂ᵗ = 0.";
    detailsTrNoStart: "Here b₀ ≤ 0 and b₂ > 1, so the curve has no asymptote: as t grows it falls toward 0, and as t runs back it reaches infinity where b₀ + b₁·b₂ᵗ = 0.", "Aquí b₀ ≤ 0 y b₂ > 1, así que la curva no tiene asíntota: al crecer t baja hacia 0, y al retroceder t llega al infinito donde b₀ + b₁·b₂ᵗ = 0.";
    detailsTrScurveHelp: "Common quality software's help does not say how it fits the S-curve or how it chooses a; the fits and forecasts do not depend on a.", "La ayuda del software de calidad habitual no dice cómo ajusta la curva S ni cómo elige a; los ajustes y pronósticos no dependen de a.";
    detailsTrAccuracy: "Accuracy, as common quality software defines it, with eₜ = yₜ − ŷₜ: MAPE = 100·Σ|eₜ/yₜ|/n = {mape} (over the values that are not 0), MAD = Σ|eₜ|/n = {mad}, MSD = Σeₜ²/n = {msd}.", "Exactitud, como la define el software de calidad habitual, con eₜ = yₜ − ŷₜ: MAPE = 100·Σ|eₜ/yₜ|/n = {mape} (sobre los valores distintos de 0), MAD = Σ|eₜ|/n = {mad}, MSD = Σeₜ²/n = {msd}.";
    detailsTrForecasts: "The forecasts are the fitted trend at t = {from}, …, {to}, from the origin t = {end}; they come without prediction intervals, since the trend's errors are seldom independent.", "Los pronósticos son la tendencia ajustada en t = {from}, …, {to}, desde el origen t = {end}; no traen intervalos de predicción, pues los errores de la tendencia rara vez son independientes.";
    detailsTrMissing: "{count} missing values were left out of the fit and the accuracy measures; the others keep their t.", "Se dejaron fuera del ajuste y de las medidas de exactitud {count} valores faltantes; los demás conservan su t.";
    detailsTrSeasonal: "StatLab's trend analysis fits the trend alone; for a series with a seasonal pattern, Decomposition fits the trend and seasonal indices together.", "El análisis de tendencia de StatLab ajusta solo la tendencia; para una serie con un patrón estacional, Descomposición ajusta juntos la tendencia y los índices estacionales.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

/// A value as the tables show it, so In plain words quotes the very digits the result shows.
fn sig(value: &Value) -> Value {
    num("sig6", f(value))
}

/// MAD and MAPE as the readings show them.
fn short(value: &Value) -> Value {
    num("sig4", f(value))
}

/// The forecasts' sentence (by the keys for one forecast and for several) and its caution, shared
/// with decomposition.
pub(crate) fn forecast_sentences(value: &Value, keys: (&str, &str)) -> Vec<Value> {
    let periods = value["forecastPeriods"].as_array().cloned().unwrap_or_default();
    let ahead = value["forecasts"].as_array().cloned().unwrap_or_default();
    if periods.is_empty() {
        return Vec::new();
    }
    let first = (sig(&ahead[0]), num("count", f(&periods[0])));
    let mut out = vec![if periods.len() == 1 {
        m(keys.0, &[("first", first.0), ("from", first.1)])
    } else {
        let k = periods.len() - 1;
        m(keys.1, &[("first", first.0), ("from", first.1), ("last", sig(&ahead[k])), ("to", num("count", f(&periods[k])))])
    }];
    if ahead.iter().any(Value::is_null) {
        out.push(p("plainTrForecastBlowUp"));
    }
    out.push(p("plainTrForecastCaution"));
    out
}

/// The missing values' and the origin's sentences, shared with decomposition.
pub(crate) fn origin_sentence(value: &Value, rows: usize) -> Option<Value> {
    let end = value["length"].as_u64()? as usize;
    (rows > end).then(|| m("plainTrOrigin", &[("origin", num("count", end as f64)), ("later", num("count", (rows - end) as f64))]))
}

/// In plain words and The details of a trend analysis.
pub fn trend_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = Value::from(meta["column"].as_str().unwrap_or_default());
    let model = value["model"].as_str().unwrap_or("linear");
    let b = |i: usize| f(&value["coefficients"][i]);
    let fits = value["fits"].as_array().cloned().unwrap_or_default();
    let mut shape = vec![m("plainTrIntro", &[("name", name.clone())])];
    shape.push(match model {
        "quadratic" => {
            let (first, last) = (sig(fits.first().unwrap_or(&Value::Null)), sig(fits.last().unwrap_or(&Value::Null)));
            m(if b(2) >= 0.0 { "plainTrQuadUp" } else { "plainTrQuadDown" }, &[("first", first), ("last", last)])
        }
        "exponential" => {
            let growth = f(&value["growth"]);
            let double = 2f64.ln() / growth.ln_1p().abs();
            m(
                if growth >= 0.0 { "plainTrGrowth" } else { "plainTrShrink" },
                &[("name", name.clone()), ("rate", num("sig3", growth.abs() * 100.0)), ("double", num("sig3", double))],
            )
        }
        "scurve" => {
            // 10ᵃ/(b₀ + b₁·b₂ᵗ): with b₂ < 1 it nears 10ᵃ/b₀ as t grows (from below when b₁ > 0,
            // from above when b₁ < 0), or runs off to infinity when b₀ ≤ 0; with b₂ > 1 it falls
            // toward 0 when b₁ > 0, and runs off to infinity when b₁ < 0.
            let level = value["ceiling"].as_bool() != Some(false);
            if b(2) > 1.0 {
                if b(1) > 0.0 {
                    m("plainTrScurveFall", &[("name", name.clone())])
                } else {
                    m("plainTrScurveNoCeiling", &[("name", name.clone())])
                }
            } else if !level {
                m("plainTrScurveNoCeiling", &[("name", name.clone())])
            } else if b(1) > 0.0 {
                m("plainTrScurveRise", &[("name", name.clone()), ("ceiling", sig(&value["asymptote"]))])
            } else {
                m("plainTrScurveFallTo", &[("name", name.clone()), ("floor", sig(&value["asymptote"]))])
            }
        }
        _ => {
            let step = b(1);
            if step == 0.0 {
                m("plainTrLinearFlat", &[("name", name.clone())])
            } else {
                m(
                    if step > 0.0 { "plainTrLinearUp" } else { "plainTrLinearDown" },
                    &[("name", name.clone()), ("step", num("sig6", step.abs()))],
                )
            }
        }
    });
    let mut plain = vec![join(shape)];
    plain.push(if value["mape"].is_number() {
        m("plainTrMiss", &[("mad", short(&value["mad"])), ("mape", short(&value["mape"]))])
    } else {
        m("plainTrMissNoPercent", &[("mad", short(&value["mad"]))])
    });
    let forecasts = forecast_sentences(value, ("plainTrForecastOne", "plainTrForecast"));
    if !forecasts.is_empty() {
        plain.push(join(forecasts));
    }
    let rows = meta["rows"].as_u64().unwrap_or(0) as usize;
    let mut notes = Vec::new();
    match value["missing"].as_u64().unwrap_or(0) {
        0 => {}
        1 => notes.push(p("plainTrMissingOne")),
        n => notes.push(m("plainTrMissing", &[("count", num("count", n as f64))])),
    }
    notes.extend(origin_sentence(value, rows));
    if !notes.is_empty() {
        plain.push(join(notes));
    }
    plain.push(p("plainTrNext"));

    // The details.
    let equation = crate::scripts::trend_analysis::equation(value);
    let fitted = [("n", num("count", f(&value["n"]))), ("end", num("count", f(&value["length"]))), ("equation", equation)];
    let mut details = vec![match model {
        "quadratic" => m("detailsTrQuadratic", &fitted),
        "exponential" => {
            let mut values = fitted.to_vec();
            let growth = f(&value["growth"]);
            values.push(("growth", num("sig6", growth)));
            values.push(("rate", num("sig3", growth.abs() * 100.0)));
            values.push(("double", num("sig3", 2f64.ln() / growth.ln_1p().abs())));
            m("detailsTrExponential", &values)
        }
        "scurve" => {
            let mut values = fitted.to_vec();
            values.extend([
                ("power", num("number", f(&value["power"]))),
                ("intercept", num("sig6", f(&value["intercept"]))),
                ("rate", num("sig6", f(&value["rate"]))),
            ]);
            join(vec![
                m("detailsTrScurve", &values),
                match (value["ceiling"].as_bool() != Some(false), f(&value["rate"]) > 1.0) {
                    (false, false) => p("detailsTrNoAsymptote"),
                    (false, true) => p("detailsTrNoStart"),
                    (true, false) => m("detailsTrAsymptote", &[("asymptote", num("sig6", f(&value["asymptote"])))]),
                    (true, true) => m(
                        if b(1) > 0.0 { "detailsTrStartFall" } else { "detailsTrStartRise" },
                        &[("level", num("sig6", f(&value["asymptote"])))],
                    ),
                },
                p("detailsTrScurveHelp"),
            ])
        }
        _ => m("detailsTrLinear", &fitted),
    }];
    details.push(m(
        "detailsTrAccuracy",
        &[("mape", num("sig6", f(&value["mape"]))), ("mad", num("sig6", f(&value["mad"]))), ("msd", num("sig6", f(&value["msd"])))],
    ));
    if let Some(periods) = value["forecastPeriods"].as_array().filter(|p| !p.is_empty()) {
        details.push(m(
            "detailsTrForecasts",
            &[
                ("from", num("count", f(&periods[0]))),
                ("to", num("count", f(&periods[periods.len() - 1]))),
                ("end", num("count", f(&value["length"]))),
            ],
        ));
    }
    if value["missing"].as_u64().is_some_and(|n| n > 0) {
        details.push(m("detailsTrMissing", &[("count", num("count", f(&value["missing"])))]));
    }
    details.push(p("detailsTrSeasonal"));
    (plain, details)
}
