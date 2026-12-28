//! In plain words and The details for moving average, single and double exponential smoothing
//! (P9), with the words of their tables, chart and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // Tables.
    smSettings: "Smoothing", "Suavización";
    smItem: "Item", "Elemento";
    smValue: "Value", "Valor";
    smLength: "Length of the moving average", "Longitud del promedio móvil";
    smAlpha: "Weight for the level (α)", "Ponderación del nivel (α)";
    smGamma: "Weight for the trend (γ)", "Ponderación de la tendencia (γ)";
    smInitial: "Starting level", "Nivel inicial";
    smInitialTrend: "Starting trend", "Tendencia inicial";
    smAccuracy: "Accuracy of the fits one period ahead", "Exactitud de los ajustes un periodo adelante";
    smMape: "MAPE (%)", "MAPE (%)";
    smMad: "MAD", "MAD";
    smMsd: "MSD", "MSD";
    smForecasts: "Forecasts from period {origin}", "Pronósticos desde el periodo {origin}";
    smPeriod: "Period", "Periodo";
    smForecast: "Forecast", "Pronóstico";
    smLower: "Lower 95% limit", "Límite inferior de 95%";
    smUpper: "Upper 95% limit", "Límite superior de 95%";
    smPeriods: "Each period", "Cada periodo";
    smAverage: "Moving average", "Promedio móvil";
    smSmoothed: "Smoothed", "Suavizado";
    smLevel: "Level", "Nivel";
    smTrend: "Trend", "Tendencia";
    smFit: "Fit", "Ajuste";
    smResidual: "Residual", "Residuo";
    // The chart.
    smChartMa: "Moving average of {name}", "Promedio móvil de {name}";
    smChartSingle: "Single exponential smoothing of {name}", "Suavización exponencial simple de {name}";
    smChartDouble: "Double exponential smoothing of {name}", "Suavización exponencial doble de {name}";
    smName: "{name}", "{name}";
    smActual: "Actual", "Real";
    smFits: "Fits", "Ajustes";
    smForecastLine: "Forecasts", "Pronósticos";
    smLimits: "95% prediction limits", "Límites de predicción de 95%";
    smPercent: "{value}%", "{value}%";
    smChartKey: "The actual values, the fits one period ahead, and the forecasts (dots) with their 95% prediction limits, dashed.", "Los valores reales, los ajustes un periodo adelante y los pronósticos (puntos) con sus límites de predicción de 95%, punteados.";
    // Glossary.
    smGlossMape: "MAPE", "MAPE";
    smGlossMad: "MAD", "MAD";
    smGlossMsd: "MSD", "MSD";
    smGlossFit: "Fit", "Ajuste";
    glossarySmMape: "mean absolute percentage error: the average of |actual − fit| / |actual|, times 100, over the periods with a fit and a value other than 0.", "error porcentual absoluto medio: el promedio de |real − ajuste| / |real|, por 100, en los periodos con ajuste y valor distinto de 0.";
    glossarySmMad: "mean absolute deviation: the average of |actual − fit|, in the data's units.", "desviación absoluta media: el promedio de |real − ajuste|, en las unidades de los datos.";
    glossarySmMsd: "mean squared deviation: the average of (actual − fit)²; it weighs large misses more.", "desviación cuadrática media: el promedio de (real − ajuste)²; pesa más los errores grandes.";
    glossarySmFit: "the forecast of a period made from the periods before it, one period ahead.", "el pronóstico de un periodo hecho con los periodos anteriores, un periodo adelante.";
    // Readings.
    smReadAccuracy: "MAPE {mape}, MAD {mad}, MSD {msd}, over {fitted} periods with a fit.", "MAPE {mape}, MAD {mad}, MSD {msd}, en {fitted} periodos con ajuste.";
    smReadAccuracyNoMape: "MAD {mad}, MSD {msd}, over {fitted} periods with a fit (MAPE needs a value other than 0).", "MAD {mad}, MSD {msd}, en {fitted} periodos con ajuste (el MAPE necesita un valor distinto de 0).";
    smReadForecast: "Forecast for period {period}: {forecast}, with 95% limits {lower} to {upper}.", "Pronóstico para el periodo {period}: {forecast}, con límites de 95% de {lower} a {upper}.";
    smReadWeights: "Weights chosen to make the squared one-step errors smallest: α {alpha}.", "Ponderaciones elegidas para que los errores al cuadrado un paso adelante sean mínimos: α {alpha}.";
    smReadWeightsDouble: "Weights chosen to make the squared one-step errors smallest: α {alpha}, γ {gamma}.", "Ponderaciones elegidas para que los errores al cuadrado un paso adelante sean mínimos: α {alpha}, γ {gamma}.";
    smReadShare: "Each new value moves the level {level} of the way toward itself.", "Cada valor nuevo mueve el nivel un {level} del camino hacia sí mismo.";
    smReadShares: "Each new value moves the level {level} of the way toward itself, and each change in the level moves the trend {trend} of the way toward that change.", "Cada valor nuevo mueve el nivel un {level} del camino hacia sí mismo, y cada cambio del nivel mueve la tendencia un {trend} del camino hacia ese cambio.";

    // In plain words.
    plainSmMaIntro: "A moving average forecasts the next value of {name} as the plain average of the last {k} values, so each new value pushes the oldest one out. It follows the level of the series but not a slope, so every period ahead gets the same forecast.", "Un promedio móvil pronostica el siguiente valor de {name} como el promedio simple de los últimos {k} valores, así que cada valor nuevo saca al más antiguo. Sigue el nivel de la serie pero no una pendiente, así que todos los periodos por venir reciben el mismo pronóstico.";
    plainSmMaCentered: "The averages in the table are placed in the middle of the periods they cover, to show the shape of the series; the forecasts still use the last {k} values only.", "Los promedios de la tabla se colocan en medio de los periodos que cubren, para mostrar la forma de la serie; los pronósticos siguen usando solo los últimos {k} valores.";
    plainSmSingleIntro: "Single exponential smoothing forecasts the next value of {name} from a running average that gives the newest value the most say and older values less and less. It follows the level of the series but not a slope, so every period ahead gets the same forecast.", "La suavización exponencial simple pronostica el siguiente valor de {name} con un promedio continuo que da al valor más nuevo la mayor importancia y a los anteriores cada vez menos. Sigue el nivel de la serie pero no una pendiente, así que todos los periodos por venir reciben el mismo pronóstico.";
    plainSmDoubleIntro: "Double exponential smoothing forecasts {name} from two running averages: one for its level and one for how much it climbs or falls each period. Each forecast carries that climb on, so the forecasts rise or fall along a straight line.", "La suavización exponencial doble pronostica {name} con dos promedios continuos: uno para su nivel y otro para cuánto sube o baja cada periodo. Cada pronóstico continúa esa subida, así que los pronósticos suben o bajan en línea recta.";
    plainSmWeightGiven: "Each new value moves the running average {share} of the way toward itself.", "Cada valor nuevo mueve el promedio continuo un {share} del camino hacia sí mismo.";
    plainSmWeightBest: "StatLab tried every share from none to all and kept the one whose forecasts, made one period ahead, came closest to the past values: each new value moves the running average {share} of the way toward itself.", "StatLab probó todas las proporciones, de nada a todo, y se quedó con la que dio pronósticos, hechos un periodo adelante, más cercanos a los valores pasados: cada valor nuevo mueve el promedio continuo un {share} del camino hacia sí mismo.";
    plainSmWeightsGiven: "Each new value moves the level {level} of the way toward itself, and each change in the level moves the climb per period {trend} of the way toward that change.", "Cada valor nuevo mueve el nivel un {level} del camino hacia sí mismo, y cada cambio del nivel mueve la subida por periodo un {trend} del camino hacia ese cambio.";
    plainSmWeightsBest: "StatLab tried every pair of shares and kept the one whose forecasts, made one period ahead, came closest to the past values: each new value moves the level {level} of the way toward itself, and each change in the level moves the climb per period {trend} of the way toward that change.", "StatLab probó todos los pares de proporciones y se quedó con el que dio pronósticos, hechos un periodo adelante, más cercanos a los valores pasados: cada valor nuevo mueve el nivel un {level} del camino hacia sí mismo, y cada cambio del nivel mueve la subida por periodo un {trend} del camino hacia ese cambio.";
    plainSmWeightNone: "The best share came out as none at all: the past was forecast best by never updating the starting average, as if the series had not moved. Check whether that still holds before relying on it.", "La mejor proporción resultó ser ninguna: el pasado se pronosticó mejor sin actualizar nunca el promedio inicial, como si la serie no se hubiera movido. Comprueba que eso siga siendo cierto antes de confiar en ello.";
    plainSmWeightZero: "With a share of none, the running average never moves from where it starts, the mean of the first six values, so every fit and every forecast is that start, as if the series had not moved.", "Con una proporción de nada, el promedio continuo nunca se mueve de donde empieza, la media de los primeros seis valores, así que cada ajuste y cada pronóstico es ese inicio, como si la serie no se hubiera movido.";
    plainSmLevelZero: "With a share of none for the level, neither the level nor the climb per period ever moves from the starting straight line, so the share for the climb, {trend}, makes no difference: every fit and forecast follows that line.", "Con una proporción de nada para el nivel, ni el nivel ni la subida por periodo se mueven nunca de la recta inicial, así que la proporción de la subida, {trend}, no hace ninguna diferencia: cada ajuste y pronóstico sigue esa recta.";
    plainSmLevelZeroBest: "The best share for the level came out as none at all: the past was forecast best by the starting straight line alone, never updated, so the share for the climb makes no difference and is shown as none. Check whether that still holds before relying on it.", "La mejor proporción para el nivel resultó ser ninguna: el pasado se pronosticó mejor solo con la recta inicial, sin actualizarla nunca, así que la proporción de la subida no hace ninguna diferencia y se muestra como ninguna. Comprueba que eso siga siendo cierto antes de confiar en ello.";
    plainSmWeightHigh: "A share this large means the series wanders, so the newest value says the most about the next.", "Una proporción así de grande indica que la serie se desplaza, así que el valor más nuevo es el que más dice del siguiente.";
    plainSmWeightLow: "A share this small means the level barely moves, so the forecasts treat most ups and downs as noise.", "Una proporción así de pequeña indica que el nivel apenas se mueve, así que los pronósticos toman la mayoría de las subidas y bajadas como ruido.";
    plainSmMiss: "Made one period ahead over {fitted} periods, the forecasts missed the actual value by {mad} on average, about {mape} percent of the value.", "Hechos un periodo adelante en {fitted} periodos, los pronósticos fallaron por {mad} en promedio respecto al valor real, cerca del {mape} por ciento del valor.";
    plainSmMissNoPct: "Made one period ahead over {fitted} periods, the forecasts missed the actual value by {mad} on average.", "Hechos un periodo adelante en {fitted} periodos, los pronósticos fallaron por {mad} en promedio respecto al valor real.";
    plainSmFlatOne: "From period {origin}, the forecast for period {period} is {forecast}, and the actual value should land between {lower} and {upper} about 95 times in 100, if the series keeps behaving as it has.", "Desde el periodo {origin}, el pronóstico para el periodo {period} es {forecast}, y el valor real debería caer entre {lower} y {upper} cerca de 95 veces de cada 100, si la serie sigue comportándose como hasta ahora.";
    plainSmFlatMany: "From period {origin}, the forecast is {forecast} for each of the next {count} periods, and each actual value should land between {lower} and {upper} about 95 times in 100, if the series keeps behaving as it has.", "Desde el periodo {origin}, el pronóstico es {forecast} para cada uno de los siguientes {count} periodos, y cada valor real debería caer entre {lower} y {upper} cerca de 95 veces de cada 100, si la serie sigue comportándose como hasta ahora.";
    plainSmLineMany: "From period {origin}, the forecast is {first} for period {firstPeriod} and {last} by period {lastPeriod}. The range where the actual value should land about 95 times in 100 widens the further ahead it reaches: from {firstLower} to {firstUpper} next period, and from {lastLower} to {lastUpper} by period {lastPeriod}, if the series keeps behaving as it has.", "Desde el periodo {origin}, el pronóstico es {first} para el periodo {firstPeriod} y {last} para el periodo {lastPeriod}. El rango donde el valor real debería caer cerca de 95 veces de cada 100 se ensancha cuanto más adelante llega: de {firstLower} a {firstUpper} el siguiente periodo, y de {lastLower} a {lastUpper} para el periodo {lastPeriod}, si la serie sigue comportándose como hasta ahora.";
    plainSmNoForecast: "Ask for forecasts in the dialog to see where the series is headed, with a range for each.", "Pide pronósticos en el cuadro de diálogo para ver hacia dónde va la serie, con un rango para cada uno.";
    plainSmBehind: "The forecasts fell below the actual values in {share} of the periods, a sign that the series is climbing and this method trails behind it; a method that follows a slope, such as double exponential smoothing, may forecast it better.", "Los pronósticos quedaron por debajo de los valores reales en el {share} de los periodos, señal de que la serie va subiendo y este método se queda atrás; un método que sigue una pendiente, como la suavización exponencial doble, puede pronosticarla mejor.";
    plainSmAhead: "The forecasts ran above the actual values in {share} of the periods, a sign that the series is falling and this method trails behind it; a method that follows a slope, such as double exponential smoothing, may forecast it better.", "Los pronósticos quedaron por encima de los valores reales en el {share} de los periodos, señal de que la serie va bajando y este método se queda atrás; un método que sigue una pendiente, como la suavización exponencial doble, puede pronosticarla mejor.";
    plainSmNextMa: "Next: try a few lengths and keep the one whose forecasts miss by the least over the same periods; if the misses rise and fall in a pattern that repeats every year or week, a method that follows seasons, such as Winters' method, will forecast better.", "Siguiente: prueba algunas longitudes y quédate con la que falle por menos en los mismos periodos; si los errores suben y bajan con un patrón que se repite cada año o cada semana, un método que siga las estaciones, como el método de Winters, pronosticará mejor.";
    plainSmNextSmoothing: "Next: look at the misses in time order; if they rise and fall in a pattern that repeats every year or week, a method that follows seasons, such as Winters' method, will forecast better. Check the forecasts against the new values as they arrive.", "Siguiente: mira los errores en el orden del tiempo; si suben y bajan con un patrón que se repite cada año o cada semana, un método que siga las estaciones, como el método de Winters, pronosticará mejor. Compara los pronósticos con los valores nuevos según lleguen.";

    // The details.
    detailsSmMa: "Moving average of length k = {k}: Mₜ = (yₜ + yₜ₋₁ + … + yₜ₋ₖ₊₁)/k. The fit at t is Mₜ₋₁ (uncentered), so {fitted} of the {n} periods have one, and the forecasts are M at the origin, the same every period ahead, with 95% limits ± 1.96·√MSD, as common quality software's help gives them.", "Promedio móvil de longitud k = {k}: Mₜ = (yₜ + yₜ₋₁ + … + yₜ₋ₖ₊₁)/k. El ajuste en t es Mₜ₋₁ (sin centrar), así que {fitted} de los {n} periodos tienen uno, y los pronósticos son M en el origen, el mismo en cada periodo por venir, con límites de 95% ± 1.96·√MSD, como los da la ayuda del software de calidad habitual.";
    detailsSmMaCentered: "The averages shown are centered: for an odd k each sits at the middle of its k periods, for an even k each is the mean of the two averages around that middle; the fits and forecasts stay uncentered.", "Los promedios mostrados están centrados: con k impar cada uno se ubica en medio de sus k periodos, con k par cada uno es la media de los dos promedios alrededor de ese punto medio; los ajustes y los pronósticos siguen sin centrar.";
    detailsSmSingle: "Single exponential smoothing: Sₜ = αyₜ + (1 − α)Sₜ₋₁ with α = {alpha}, from S₀ = {s0}, the mean of the first {start} values (as common quality software starts it); the fit at t is Sₜ₋₁, and the forecasts are S at the origin, with 95% limits ± 1.96·1.25·MAD (1.25·MAD estimates the standard deviation of a normal error), as that software's help gives them.", "Suavización exponencial simple: Sₜ = αyₜ + (1 − α)Sₜ₋₁ con α = {alpha}, desde S₀ = {s0}, la media de los primeros {start} valores (como la inicia el software de calidad habitual); el ajuste en t es Sₜ₋₁, y los pronósticos son S en el origen, con límites de 95% ± 1.96·1.25·MAD (1.25·MAD estima la desviación estándar de un error normal), como los da la ayuda de ese software.";
    detailsSmSingleOptimal: "α minimizes the sum of squared one-step errors, SSE = {sse}, over 0 to 1 (Brent's method on its exact derivative), the criterion of the NIST/SEMATECH e-Handbook (section 6.4.3). Common quality software instead fits an ARIMA(0,1,1) model and starts the smoothing by backcasting, so its optimal weight differs a little.", "α minimiza la suma de los errores al cuadrado un paso adelante, SSE = {sse}, entre 0 y 1 (método de Brent sobre su derivada exacta), el criterio del e-Handbook de NIST/SEMATECH (sección 6.4.3). El software de calidad habitual en cambio ajusta un modelo ARIMA(0,1,1) e inicia la suavización por retropronóstico, así que su ponderación óptima difiere un poco.";
    detailsSmDouble: "Holt's double exponential smoothing: Lₜ = αyₜ + (1 − α)(Lₜ₋₁ + Tₜ₋₁) and Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, with α = {alpha} and γ = {gamma}, from L₀ = {l0} and T₀ = {t0}, the intercept and slope of the least-squares line of the values on the periods 1 to {lineN}; the fit at t is Lₜ₋₁ + Tₜ₋₁. The forecast m periods past the origin is L + m·T, with 95% limits ± 1.96·dₘ·MAD, dₘ = 1.25·cₘ/c₁ (Montgomery, Johnson and Gardiner, 1990), as common quality software's help gives them.", "Suavización exponencial doble de Holt: Lₜ = αyₜ + (1 − α)(Lₜ₋₁ + Tₜ₋₁) y Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, con α = {alpha} y γ = {gamma}, desde L₀ = {l0} y T₀ = {t0}, la ordenada y la pendiente de la recta de mínimos cuadrados de los valores sobre los periodos 1 a {lineN}; el ajuste en t es Lₜ₋₁ + Tₜ₋₁. El pronóstico m periodos después del origen es L + m·T, con límites de 95% ± 1.96·dₘ·MAD, dₘ = 1.25·cₘ/c₁ (Montgomery, Johnson y Gardiner, 1990), como los da la ayuda del software de calidad habitual.";
    detailsSmDoubleOptimal: "α and γ minimize the sum of squared one-step errors, SSE = {sse}, over the unit square (Newton's method on its exact gradient and Hessian), the criterion of the NIST/SEMATECH e-Handbook (section 6.4.3), started from the line through the first six values, since a line through every value is already the best fit of the past. Common quality software instead fits an ARIMA(0,2,2) model and backcasts, so its weights differ.", "α y γ minimizan la suma de los errores al cuadrado un paso adelante, SSE = {sse}, en el cuadrado unitario (método de Newton sobre su gradiente y hessiana exactos), el criterio del e-Handbook de NIST/SEMATECH (sección 6.4.3), desde la recta de los primeros seis valores, ya que una recta por todos los valores ya es el mejor ajuste del pasado. El software de calidad habitual en cambio ajusta un modelo ARIMA(0,2,2) y hace retropronóstico, así que sus ponderaciones difieren.";
    detailsSmGiven: "StatLab takes given weights from 0 to 1, a weight of 0 leaving its part at its start, where common quality software also allows the wider range of an invertible ARIMA model.", "StatLab acepta ponderaciones dadas de 0 a 1, y una ponderación de 0 deja su parte en su inicio, donde el software de calidad habitual también permite el rango más amplio de un modelo ARIMA invertible.";
    detailsSmLevelZero: "With α = 0, Lₜ = Lₜ₋₁ + Tₜ₋₁ and Tₜ = Tₜ₋₁ + αγ·eₜ = T₀, so the fits follow the starting line L₀ + T₀·t whatever γ; γ enters only β = max(α, γ) in the prediction limits.", "Con α = 0, Lₜ = Lₜ₋₁ + Tₜ₋₁ y Tₜ = Tₜ₋₁ + αγ·eₜ = T₀, así que los ajustes siguen la recta inicial L₀ + T₀·t sea cual sea γ; γ solo entra en β = máx(α, γ) en los límites de predicción.";
    detailsSmAccuracy: "Over the {fitted} periods with a fit, eₜ = yₜ − fitₜ: MAPE = 100·Σ|eₜ/yₜ|/n = {mape} (periods whose value is not 0), MAD = Σ|eₜ|/n = {mad}, MSD = Σeₜ²/n = {msd}.", "En los {fitted} periodos con ajuste, eₜ = yₜ − ajusteₜ: MAPE = 100·Σ|eₜ/yₜ|/n = {mape} (periodos cuyo valor no es 0), MAD = Σ|eₜ|/n = {mad}, MSD = Σeₜ²/n = {msd}.";
    detailsSmAccuracyNoMape: "Over the {fitted} periods with a fit, eₜ = yₜ − fitₜ: MAD = Σ|eₜ|/n = {mad}, MSD = Σeₜ²/n = {msd}; MAPE needs a value other than 0.", "En los {fitted} periodos con ajuste, eₜ = yₜ − ajusteₜ: MAD = Σ|eₜ|/n = {mad}, MSD = Σeₜ²/n = {msd}; el MAPE necesita un valor distinto de 0.";
    detailsSmLimits: "The limits assume the one-step errors are independent and normal with a steady spread; the forecasts carry no seasonal pattern.", "Los límites suponen errores un paso adelante independientes y normales con dispersión estable; los pronósticos no llevan patrón estacional.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn stat(value: &Value) -> Value {
    num("stat", f(value))
}

fn sig(value: &Value) -> Value {
    num("sig6", f(value))
}

/// A weight as a share in words: "31.06%".
fn share(weight: f64) -> Value {
    m("smPercent", &[("value", num("sig4", weight * 100.0))])
}

/// The readings.
pub fn smoothing_readings(value: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let fitted = num("count", f(&value["fitted"]));
    out.push(if value["mape"].is_number() {
        m(
            "smReadAccuracy",
            &[("mape", num("sig3", f(&value["mape"]))), ("mad", sig(&value["mad"])), ("msd", sig(&value["msd"])), ("fitted", fitted)],
        )
    } else {
        m("smReadAccuracyNoMape", &[("mad", sig(&value["mad"])), ("msd", sig(&value["msd"])), ("fitted", fitted)])
    });
    if value["optimal"] == json!(true) {
        out.push(if value["gamma"].is_number() {
            m("smReadWeightsDouble", &[("alpha", sig(&value["alpha"])), ("gamma", sig(&value["gamma"]))])
        } else {
            m("smReadWeights", &[("alpha", sig(&value["alpha"]))])
        });
    }
    // Each weight as the share of the way it moves, as In plain words gives it.
    if let Some(alpha) = value["alpha"].as_f64() {
        out.push(match value["gamma"].as_f64() {
            Some(gamma) => m("smReadShares", &[("level", share(alpha)), ("trend", share(gamma))]),
            None => m("smReadShare", &[("level", share(alpha))]),
        });
    }
    if let Some(first) = value["forecasts"].as_array().and_then(|f| f.first()) {
        out.push(m(
            "smReadForecast",
            &[
                ("period", num("count", f(&first["period"]))),
                ("forecast", stat(&first["forecast"])),
                ("lower", stat(&first["lower"])),
                ("upper", stat(&first["upper"])),
            ],
        ));
    }
    out
}

/// In plain words and The details.
pub fn smoothing_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = json!(meta["name"].as_str().unwrap_or(""));
    let method = value["method"].as_str().unwrap_or("single");
    let k = num("count", f(&value["length"]));
    let alpha = f(&value["alpha"]);
    let optimal = value["optimal"] == json!(true);
    let mut plain = Vec::new();

    // What the method does, and its weights.
    let mut opening = vec![match method {
        "moving-average" => m("plainSmMaIntro", &[("name", name.clone()), ("k", k.clone())]),
        "double" => m("plainSmDoubleIntro", &[("name", name.clone())]),
        _ => m("plainSmSingleIntro", &[("name", name.clone())]),
    }];
    if method == "moving-average" && value["centered"] == json!(true) {
        opening.push(m("plainSmMaCentered", &[("k", k.clone())]));
    }
    plain.push(join(opening));
    if method != "moving-average" {
        let mut weights = Vec::new();
        if method == "double" && alpha == 0.0 {
            // With α at 0 the trend never changes either, so γ has no effect.
            weights.push(if optimal { p("plainSmLevelZeroBest") } else { m("plainSmLevelZero", &[("trend", share(f(&value["gamma"])))]) });
        } else if alpha == 0.0 {
            weights.push(p(if optimal { "plainSmWeightNone" } else { "plainSmWeightZero" }));
        } else if method == "double" {
            let values = [("level", share(alpha)), ("trend", share(f(&value["gamma"])))];
            weights.push(m(if optimal { "plainSmWeightsBest" } else { "plainSmWeightsGiven" }, &values));
        } else {
            weights.push(m(if optimal { "plainSmWeightBest" } else { "plainSmWeightGiven" }, &[("share", share(alpha))]));
            if alpha >= 0.7 {
                weights.push(p("plainSmWeightHigh"));
            } else if alpha <= 0.15 {
                weights.push(p("plainSmWeightLow"));
            }
        }
        plain.push(join(weights));
    }

    // How close the fits came.
    let fitted = num("count", f(&value["fitted"]));
    let mut miss = vec![if value["mape"].is_number() {
        m("plainSmMiss", &[("fitted", fitted.clone()), ("mad", sig(&value["mad"])), ("mape", num("sig3", f(&value["mape"])))])
    } else {
        m("plainSmMissNoPct", &[("fitted", fitted.clone()), ("mad", sig(&value["mad"]))])
    }];
    // A method without a slope trails a series that climbs or falls: most of its misses fall on one side.
    if method != "double" {
        let residuals: Vec<f64> = value["residuals"].as_array().map(|r| r.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        let count = residuals.len() as f64;
        let above = residuals.iter().filter(|e| **e > 0.0).count() as f64;
        let below = residuals.iter().filter(|e| **e < 0.0).count() as f64;
        let mean = residuals.iter().sum::<f64>() / count.max(1.0);
        if count >= 8.0 && mean.abs() > 0.5 * f(&value["mad"]) {
            if above / count >= 0.7 {
                miss.push(m("plainSmBehind", &[("share", m("smPercent", &[("value", num("fixed0", above / count * 100.0))]))]));
            } else if below / count >= 0.7 {
                miss.push(m("plainSmAhead", &[("share", m("smPercent", &[("value", num("fixed0", below / count * 100.0))]))]));
            }
        }
    }
    plain.push(join(miss));

    // The forecasts.
    let forecasts = value["forecasts"].as_array().cloned().unwrap_or_default();
    let origin = num("count", f(&value["origin"]));
    match (forecasts.first(), forecasts.last()) {
        (Some(first), Some(last)) if method == "double" && forecasts.len() > 1 => plain.push(m(
            "plainSmLineMany",
            &[
                ("origin", origin),
                ("first", stat(&first["forecast"])),
                ("firstPeriod", num("count", f(&first["period"]))),
                ("last", stat(&last["forecast"])),
                ("lastPeriod", num("count", f(&last["period"]))),
                ("firstLower", stat(&first["lower"])),
                ("firstUpper", stat(&first["upper"])),
                ("lastLower", stat(&last["lower"])),
                ("lastUpper", stat(&last["upper"])),
            ],
        )),
        (Some(first), _) if forecasts.len() > 1 => plain.push(m(
            "plainSmFlatMany",
            &[
                ("origin", origin),
                ("forecast", stat(&first["forecast"])),
                ("count", num("count", forecasts.len() as f64)),
                ("lower", stat(&first["lower"])),
                ("upper", stat(&first["upper"])),
            ],
        )),
        (Some(first), _) => plain.push(m(
            "plainSmFlatOne",
            &[
                ("origin", origin),
                ("period", num("count", f(&first["period"]))),
                ("forecast", stat(&first["forecast"])),
                ("lower", stat(&first["lower"])),
                ("upper", stat(&first["upper"])),
            ],
        )),
        _ => plain.push(p("plainSmNoForecast")),
    }
    plain.push(p(if method == "moving-average" { "plainSmNextMa" } else { "plainSmNextSmoothing" }));

    // The details.
    let n = num("count", f(&value["n"]));
    let mut details = Vec::new();
    match method {
        "moving-average" => {
            details.push(m("detailsSmMa", &[("k", k.clone()), ("fitted", fitted.clone()), ("n", n)]));
            if value["centered"] == json!(true) {
                details.push(p("detailsSmMaCentered"));
            }
        }
        "single" => {
            let start = num("count", f(&value["n"]).min(6.0));
            details.push(m("detailsSmSingle", &[("alpha", sig(&value["alpha"])), ("s0", sig(&value["initial"])), ("start", start)]));
            details.push(if optimal { m("detailsSmSingleOptimal", &[("sse", sig(&value["sse"]))]) } else { p("detailsSmGiven") });
        }
        _ => {
            let line_n = num("count", if optimal { f(&value["n"]).min(6.0) } else { f(&value["n"]) });
            details.push(m(
                "detailsSmDouble",
                &[
                    ("alpha", sig(&value["alpha"])),
                    ("gamma", sig(&value["gamma"])),
                    ("l0", sig(&value["initial"])),
                    ("t0", sig(&value["initialTrend"])),
                    ("lineN", line_n),
                ],
            ));
            details.push(if optimal { m("detailsSmDoubleOptimal", &[("sse", sig(&value["sse"]))]) } else { p("detailsSmGiven") });
            if alpha == 0.0 {
                details.push(p("detailsSmLevelZero"));
            }
        }
    }
    details.push(if value["mape"].is_number() {
        m(
            "detailsSmAccuracy",
            &[("fitted", fitted), ("mape", sig(&value["mape"])), ("mad", sig(&value["mad"])), ("msd", sig(&value["msd"]))],
        )
    } else {
        m("detailsSmAccuracyNoMape", &[("fitted", fitted), ("mad", sig(&value["mad"])), ("msd", sig(&value["msd"]))])
    });
    details.push(p("detailsSmLimits"));
    (plain, details)
}
