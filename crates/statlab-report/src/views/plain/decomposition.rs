//! In plain words and The details for decomposition (P9), with the words of its tables, charts,
//! readings and glossary (the accuracy measures' and forecasts' words are trend analysis's).

use serde_json::Value;

use super::trend_analysis::{forecast_sentences, origin_sentence};
use super::{join, m, num, p};

words! {
    // Tables and charts.
    dcMultiplicative: "Multiplicative", "Multiplicativo";
    dcAdditive: "Additive", "Aditivo";
    dcIndicesTable: "Seasonal indices ({model} model)", "Índices estacionales (modelo {model})";
    dcSeason: "Season", "Estación";
    dcMedian: "Median of the raw values", "Mediana de los valores brutos";
    dcIndex: "Seasonal index", "Índice estacional";
    dcTrendTable: "Trend line fitted to the seasonally adjusted data", "Recta de tendencia ajustada a los datos desestacionalizados";
    dcLevelTable: "Level of the seasonally adjusted data (seasonal only)", "Nivel de los datos desestacionalizados (solo estacional)";
    dcLevel: "Level", "Nivel";
    dcMovingAverage: "Centered moving average", "Media móvil centrada";
    dcTrend: "Trend", "Tendencia";
    dcSeasonal: "Seasonal", "Estacional";
    dcDetrended: "Detrended", "Sin tendencia";
    dcAdjusted: "Seasonally adjusted", "Desestacionalizado";
    dcError: "Error (value − fit)", "Error (valor − ajuste)";
    dcCompKey: "Each point is one value of the series, joined in time order.", "Cada punto es un valor de la serie, unidos en orden de tiempo.";
    dcIndexKey: "Each point is one period of the season; the line across is a period that sits on the trend.", "Cada punto es un periodo de la estación; la línea horizontal es un periodo que queda sobre la tendencia.";
    dcPlotTitle: "Decomposition of {name}", "Descomposición de {name}";
    dcCompData: "Component analysis: {name}, the data", "Análisis de componentes: {name}, los datos";
    dcCompDetrended: "Component analysis: {name}, detrended", "Análisis de componentes: {name}, sin tendencia";
    dcCompAdjusted: "Component analysis: {name}, seasonally adjusted", "Análisis de componentes: {name}, desestacionalizado";
    dcCompBoth: "Component analysis: {name}, seasonally adjusted and detrended", "Análisis de componentes: {name}, desestacionalizado y sin tendencia";
    dcComponentLine: "Series", "Serie";
    dcRatio: "Ratio", "Cociente";
    dcDifference: "Difference", "Diferencia";
    dcIndexPlot: "Seasonal indices of {name}", "Índices estacionales de {name}";
    // Readings.
    dcReadIndices: "{model} decomposition with a season of {length} periods.", "Descomposición {model} con una estación de {length} periodos.";
    dcReadTrend: "Trend: Tₜ = {b0} + {b1}·t.", "Tendencia: Tₜ = {b0} + {b1}·t.";
    dcReadLevel: "Seasonal only: level {level}.", "Solo estacional: nivel {level}.";
    // Glossary.
    dcIndexTerm: "Seasonal index", "Índice estacional";
    dcMovingAverageTerm: "Centered moving average", "Media móvil centrada";
    glossaryDcIndex: "how far each period of the season sits above or below the trend: a ratio averaging 1 (multiplicative) or a difference averaging 0 (additive), from the median of that period's raw seasonal values.", "qué tan arriba o abajo de la tendencia queda cada periodo de la estación: un cociente que promedia 1 (multiplicativo) o una diferencia que promedia 0 (aditivo), a partir de la mediana de los valores estacionales brutos de ese periodo.";
    glossaryDcMovingAverage: "the mean of one whole season of values about each point (for an even length, the mean of two such means), which smooths the season away and leaves the trend.", "la media de una estación completa de valores alrededor de cada punto (para una longitud par, la media de dos de esas medias), que suaviza la estación y deja la tendencia.";

    // In plain words.
    plainDcIntro: "A decomposition splits {name} into three parts: a trend, the slow rise or fall over time; a seasonal pattern that repeats every {length} periods; and what is left over once both are taken out.", "Una descomposición separa {name} en tres partes: una tendencia, la subida o bajada lenta con el tiempo; un patrón estacional que se repite cada {length} periodos; y lo que sobra una vez quitadas las dos.";
    plainDcSeasonsMult: "In the seasonal pattern, period {high} of each season runs highest, about {highPct} percent above the trend, and period {low} runs lowest, about {lowPct} percent below it.", "En el patrón estacional, el periodo {high} de cada estación es el más alto, cerca de {highPct} por ciento por encima de la tendencia, y el periodo {low} el más bajo, cerca de {lowPct} por ciento por debajo.";
    plainDcSeasonsAdd: "In the seasonal pattern, period {high} of each season runs highest, about {highBy} above the trend, and period {low} runs lowest, about {lowBy} below it.", "En el patrón estacional, el periodo {high} de cada estación es el más alto, cerca de {highBy} por encima de la tendencia, y el periodo {low} el más bajo, cerca de {lowBy} por debajo.";
    plainDcFlatSeasons: "There is no seasonal pattern here: every period of the season sits on the trend.", "Aquí no hay patrón estacional: cada periodo de la estación queda sobre la tendencia.";
    plainDcTrendUp: "With the seasons taken out, {name} rises by about {step} each period.", "Quitadas las estaciones, {name} sube cerca de {step} cada periodo.";
    plainDcTrendDown: "With the seasons taken out, {name} falls by about {step} each period.", "Quitadas las estaciones, {name} baja cerca de {step} cada periodo.";
    plainDcTrendFlat: "With the seasons taken out, {name} neither rises nor falls over time.", "Quitadas las estaciones, {name} no sube ni baja con el tiempo.";
    plainDcLevel: "With the seasons taken out, {name} is treated as staying at about {level}, since no trend was asked for.", "Quitadas las estaciones, {name} se trata como si se quedara cerca de {level}, pues no se pidió una tendencia.";
    plainDcMiss: "Put back together, the trend and the seasons miss the values by {mad} on average, which is {mape} percent of a typical value; the smaller that average miss, the more of the series these two parts explain.", "Juntas de nuevo, la tendencia y las estaciones fallan por {mad} en promedio, que es el {mape} por ciento de un valor típico; cuanto menor esa falla promedio, más de la serie explican estas dos partes.";
    plainDcMissNoPercent: "Put back together, the trend and the seasons miss the values by {mad} on average; the smaller that average miss, the more of the series these two parts explain.", "Juntas de nuevo, la tendencia y las estaciones fallan por {mad} en promedio; cuanto menor esa falla promedio, más de la serie explican estas dos partes.";
    plainDcForecastOne: "Carried forward with its seasons, the pattern gives {first} for period {from}.", "Prolongado con sus estaciones, el patrón da {first} para el periodo {from}.";
    plainDcForecast: "Carried forward with its seasons, the pattern gives {first} for period {from} and {last} for period {to}.", "Prolongado con sus estaciones, el patrón da {first} para el periodo {from} y {last} para el periodo {to}.";
    plainDcNext: "Next: look at the plot of what is left over for anything that still repeats or drifts, and use the seasonally adjusted values, with the season taken out, to judge whether a period was truly good or bad.", "Siguiente: mira la gráfica de lo que sobra buscando algo que aún se repita o se desvíe, y usa los valores desestacionalizados, con la estación quitada, para juzgar si un periodo fue de verdad bueno o malo.";

    // The details.
    detailsDcPeak: "The largest index, {highIndex} in period {high}, puts that period {highPct}% above the trend; the smallest, {lowIndex} in period {low}, puts it {lowPct}% below.", "El índice mayor, {highIndex} en el periodo {high}, deja ese periodo {highPct}% por encima de la tendencia; el menor, {lowIndex} en el periodo {low}, lo deja {lowPct}% por debajo.";
    detailsDcMethod: "Classical decomposition (Makridakis, Wheelwright and Hyndman, Forecasting: Methods and Applications, 3rd ed., 1998, section 4/2), {model}, season of L = {length} periods, the first value in period {first} of the season, n = {n}: the centered moving average of length L ({even}), the raw seasonal values {raw}, each period's median of them, and the medians rescaled {rescale} into the seasonal indices. Common quality software's methods page takes medians, as here; many textbooks take means of the raw values, which a single odd year moves more.", "Descomposición clásica (Makridakis, Wheelwright y Hyndman, Forecasting: Methods and Applications, 3.ª ed., 1998, sección 4/2), {model}, estación de L = {length} periodos, el primer valor en el periodo {first} de la estación, n = {n}: la media móvil centrada de longitud L ({even}), los valores estacionales brutos {raw}, la mediana de ellos en cada periodo, y las medianas reescaladas {rescale} en los índices estacionales. La página de métodos del software de calidad habitual toma medianas, como aquí; muchos libros toman las medias de los valores brutos, que un solo año raro mueve más.";
    detailsDcEven: "for an even L, the 2 × L average, with half weights on its two ends", "para una L par, el promedio 2 × L, con medio peso en sus dos extremos";
    detailsDcOdd: "for an odd L, the plain mean of L values", "para una L impar, la media simple de L valores";
    detailsDcRawMult: "yₜ/CMAₜ", "yₜ/CMAₜ";
    detailsDcRawAdd: "yₜ − CMAₜ", "yₜ − CMAₜ";
    detailsDcRescaleMult: "to average 1 (each times L/Σ)", "para promediar 1 (cada una por L/Σ)";
    detailsDcRescaleAdd: "to average 0 (each less their mean)", "para promediar 0 (cada una menos su media)";
    detailsDcTrend: "Trend: the least-squares line through the seasonally adjusted data {adjusted}, Tₜ = {b0} + {b1}·t; fits {fits}; forecasts the same at t = n + 1, ….", "Tendencia: la recta de mínimos cuadrados por los datos desestacionalizados {adjusted}, Tₜ = {b0} + {b1}·t; ajustes {fits}; pronósticos lo mismo en t = n + 1, ….";
    detailsDcLevel: "Seasonal only: the level is the mean of the seasonally adjusted data {adjusted}, {level}, and the fits and forecasts {fits} with Tₜ that level. Common quality software's help does not say what it fits here; this is StatLab's choice.", "Solo estacional: el nivel es la media de los datos desestacionalizados {adjusted}, {level}, y los ajustes y pronósticos {fits} con Tₜ ese nivel. La ayuda del software de calidad habitual no dice qué ajusta aquí; esta es la elección de StatLab.";
    detailsDcAdjMult: "yₜ/Sₜ", "yₜ/Sₜ";
    detailsDcAdjAdd: "yₜ − Sₜ", "yₜ − Sₜ";
    detailsDcFitsMult: "Tₜ·Sₜ", "Tₜ·Sₜ";
    detailsDcFitsAdd: "Tₜ + Sₜ", "Tₜ + Sₜ";
    detailsDcComponents: "Detrended data {detrended}; seasonally adjusted and detrended {both}.", "Datos sin tendencia {detrended}; desestacionalizados y sin tendencia {both}.";
    detailsDcDetrMult: "yₜ/Tₜ", "yₜ/Tₜ";
    detailsDcDetrAdd: "yₜ − Tₜ", "yₜ − Tₜ";
    detailsDcBothMult: "yₜ/(Tₜ·Sₜ)", "yₜ/(Tₜ·Sₜ)";
    detailsDcBothAdd: "yₜ − Tₜ − Sₜ", "yₜ − Tₜ − Sₜ";
    detailsDcNoInterval: "The forecasts come without prediction intervals, since the method has no model of its errors.", "Los pronósticos no traen intervalos de predicción, pues el método no tiene un modelo de sus errores.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn sig(value: &Value) -> Value {
    num("sig4", f(value))
}

/// In plain words and The details of a decomposition.
pub fn decomposition_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = Value::from(meta["column"].as_str().unwrap_or_default());
    let mult = value["model"] == "multiplicative";
    let with_trend = value["components"] == "trend";
    let length = num("count", f(&value["seasonalLength"]));
    let indices: Vec<f64> = value["indices"].as_array().map(|v| v.iter().map(f).collect()).unwrap_or_default();
    let mut first = vec![m("plainDcIntro", &[("name", name.clone()), ("length", length.clone())])];
    let high = (0..indices.len()).max_by(|&a, &b| indices[a].total_cmp(&indices[b])).unwrap_or(0);
    let low = (0..indices.len()).min_by(|&a, &b| indices[a].total_cmp(&indices[b])).unwrap_or(0);
    let neutral = if mult { 1.0 } else { 0.0 };
    if indices.iter().all(|&i| i == neutral) {
        first.push(p("plainDcFlatSeasons"));
    } else if mult {
        first.push(m(
            "plainDcSeasonsMult",
            &[
                ("high", num("count", (high + 1) as f64)),
                ("highPct", num("sig3", (indices[high] - 1.0) * 100.0)),
                ("low", num("count", (low + 1) as f64)),
                ("lowPct", num("sig3", (1.0 - indices[low]) * 100.0)),
            ],
        ));
    } else {
        first.push(m(
            "plainDcSeasonsAdd",
            &[
                ("high", num("count", (high + 1) as f64)),
                ("highBy", num("sig6", indices[high])),
                ("low", num("count", (low + 1) as f64)),
                ("lowBy", num("sig6", -indices[low])),
            ],
        ));
    }
    first.push(if with_trend {
        let step = f(&value["coefficients"][1]);
        if step == 0.0 {
            m("plainDcTrendFlat", &[("name", name.clone())])
        } else {
            m(if step > 0.0 { "plainDcTrendUp" } else { "plainDcTrendDown" }, &[("name", name.clone()), ("step", num("sig6", step.abs()))])
        }
    } else {
        m("plainDcLevel", &[("name", name.clone()), ("level", num("sig6", f(&value["level"])))])
    });
    let mut plain = vec![join(first)];
    plain.push(if value["mape"].is_number() {
        m("plainDcMiss", &[("mad", sig(&value["mad"])), ("mape", sig(&value["mape"]))])
    } else {
        m("plainDcMissNoPercent", &[("mad", sig(&value["mad"]))])
    });
    let forecasts = forecast_sentences(value, ("plainDcForecastOne", "plainDcForecast"));
    if !forecasts.is_empty() {
        plain.push(join(forecasts));
    }
    if let Some(origin) = origin_sentence(value, meta["rows"].as_u64().unwrap_or(0) as usize) {
        plain.push(origin);
    }
    plain.push(p("plainDcNext"));

    // The details.
    let pick = |a: &str, b: &str| p(if mult { a } else { b });
    let even = f(&value["seasonalLength"]) % 2.0 == 0.0;
    let mut details = vec![m(
        "detailsDcMethod",
        &[
            ("model", p(if mult { "dcMultiplicative" } else { "dcAdditive" })),
            ("length", length),
            ("first", num("count", f(&value["first"]))),
            ("n", num("count", f(&value["length"]))),
            ("even", p(if even { "detailsDcEven" } else { "detailsDcOdd" })),
            ("raw", pick("detailsDcRawMult", "detailsDcRawAdd")),
            ("rescale", pick("detailsDcRescaleMult", "detailsDcRescaleAdd")),
        ],
    )];
    if mult && indices.iter().any(|&i| i != neutral) {
        details.push(m(
            "detailsDcPeak",
            &[
                ("high", num("count", (high + 1) as f64)),
                ("highIndex", num("sig6", indices[high])),
                ("highPct", num("sig3", (indices[high] - 1.0) * 100.0)),
                ("low", num("count", (low + 1) as f64)),
                ("lowIndex", num("sig6", indices[low])),
                ("lowPct", num("sig3", (1.0 - indices[low]) * 100.0)),
            ],
        ));
    }
    let adjusted = pick("detailsDcAdjMult", "detailsDcAdjAdd");
    let fits = pick("detailsDcFitsMult", "detailsDcFitsAdd");
    details.push(if with_trend {
        m(
            "detailsDcTrend",
            &[
                ("adjusted", adjusted),
                ("b0", num("sig6", f(&value["coefficients"][0]))),
                ("b1", num("sig6", f(&value["coefficients"][1]))),
                ("fits", fits),
            ],
        )
    } else {
        m("detailsDcLevel", &[("adjusted", adjusted), ("level", num("sig6", f(&value["level"]))), ("fits", fits)])
    });
    details.push(m(
        "detailsDcComponents",
        &[("detrended", pick("detailsDcDetrMult", "detailsDcDetrAdd")), ("both", pick("detailsDcBothMult", "detailsDcBothAdd"))],
    ));
    details.push(m(
        "detailsTrAccuracy",
        &[("mape", num("sig6", f(&value["mape"]))), ("mad", num("sig6", f(&value["mad"]))), ("msd", num("sig6", f(&value["msd"])))],
    ));
    if value["forecastPeriods"].as_array().is_some_and(|p| !p.is_empty()) {
        details.push(p("detailsDcNoInterval"));
    }
    (plain, details)
}
