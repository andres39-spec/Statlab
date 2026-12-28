//! In plain words and The details for the time-weighted control charts (P8a): the moving average,
//! EWMA and CUSUM charts, with the words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // Tables and charts.
    twSummary: "Summary", "Resumen";
    twSettings: "The chart", "La gráfica";
    twItem: "Item", "Concepto";
    twValue: "Value", "Valor";
    twSubgroups: "Points charted", "Puntos graficados";
    twTargetGiven: "Target (given)", "Objetivo (dado)";
    twTargetMean: "Target (mean of the data)", "Objetivo (media de los datos)";
    twSigmaGiven: "Standard deviation (given)", "Desviación estándar (dada)";
    twSigmaPooled: "Standard deviation (pooled)", "Desviación estándar (combinada)";
    twSigmaSbar: "Standard deviation (Sbar)", "Desviación estándar (Sbar)";
    twSigmaRbar: "Standard deviation (Rbar)", "Desviación estándar (Rbar)";
    twSigmaMr: "Standard deviation (average moving range)", "Desviación estándar (rango móvil promedio)";
    twSpan: "Span", "Amplitud";
    twWidth: "Limits' width L (standard deviations)", "Ancho de los límites L (desviaciones estándar)";
    twLambda: "Weight λ", "Peso λ";
    twK: "Reference value k", "Valor de referencia k";
    twH: "Decision interval h", "Intervalo de decisión h";
    twBeyondCount: "Points past the limits", "Puntos fuera de los límites";
    twShiftMeanUp: "Estimated mean after the upward shift", "Media estimada tras el cambio hacia arriba";
    twShiftMeanDown: "Estimated mean after the downward shift", "Media estimada tras el cambio hacia abajo";
    twPoints: "Points", "Puntos";
    twSubgroup: "Subgroup", "Subgrupo";
    twMean: "Mean", "Media";
    twMovingAverage: "Moving average", "Promedio móvil";
    twEwma: "EWMA", "EWMA";
    twUpperSum: "Upper CUSUM", "CUSUM superior";
    twLowerSum: "Lower CUSUM", "CUSUM inferior";
    twCusumTerm: "CUSUM", "CUSUM";
    twDecision: "Decision limit", "Límite de decisión";
    twDecisionShort: "H", "H";
    twZero: "0", "0";
    twLcl: "LCL", "LIC";
    twUcl: "UCL", "LSC";
    twTarget: "Target", "Objetivo";
    twBeyond: "Past the limits", "Fuera de los límites";
    twBeyondYes: "Yes", "Sí";
    twEwmaChart: "EWMA chart of {name}", "Gráfica EWMA de {name}";
    twMaChart: "Moving average chart of {name}", "Gráfica de promedio móvil de {name}";
    twUpperChart: "Upper CUSUM of {name}", "CUSUM superior de {name}";
    twLowerChart: "Lower CUSUM of {name}", "CUSUM inferior de {name}";
    twDataUnits: "Cumulative sum", "Suma acumulada";
    twSdUnits: "Cumulative sum (standard deviations)", "Suma acumulada (desviaciones estándar)";
    twKey: "Points past the limits are red.", "Los puntos fuera de los límites están en rojo.";
    twCusumKey: "Points past the decision limit are red.", "Los puntos que pasan el límite de decisión están en rojo.";
    glossaryTwEwma: "an exponentially weighted moving average: each point is the newest subgroup mean times λ plus the previous point times 1 − λ, so older subgroups count less and less.", "un promedio móvil ponderado exponencialmente: cada punto es la media del subgrupo más reciente por λ más el punto anterior por 1 − λ, así que los subgrupos más viejos cuentan cada vez menos.";
    glossaryTwMovingAverage: "the mean of the last w subgroup means, so a lasting shift shows over several points.", "la media de las últimas w medias de subgrupo, así que un cambio duradero se ve a lo largo de varios puntos.";
    glossaryTwCusum: "cumulative sums of the subgroup means' departures from the target, beyond an allowance k, one upward and one downward; a sum past h signals a shift.", "sumas acumuladas de lo que las medias de subgrupo se apartan del objetivo, más allá de una holgura k, una hacia arriba y otra hacia abajo; una suma que pasa h señala un cambio.";
    glossaryTwTarget: "the value the process should run at, μ₀: the one given, or the mean of all the data.", "el valor en que debe operar el proceso, μ₀: el dado, o la media de todos los datos.";
    // Readings.
    twReadNone: "No point is past its limits.", "Ningún punto está fuera de sus límites.";
    twReadSome: "Points past their limits: {list}.", "Puntos fuera de sus límites: {list}.";
    twReadStandardized: "The subgroups differ in size, so the cumulative sums are in standard deviations of a subgroup mean.", "Los subgrupos difieren en tamaño, así que las sumas acumuladas están en desviaciones estándar de una media de subgrupo.";
    // In plain words.
    plainTwEwma: "This control chart follows {name} in time order, but each point is a running average: the newest value gets a weight of {lambda} and the older ones share the rest, counting less the further back they are.", "Esta gráfica de control sigue {name} en el orden en que se tomó, pero cada punto es un promedio que se va actualizando: el valor más nuevo recibe un peso de {lambda} y los anteriores se reparten el resto, contando menos entre más atrás están.";
    plainTwMa: "This control chart follows {name} in time order, but each point is the average of the last {span} values, fewer at the start.", "Esta gráfica de control sigue {name} en el orden en que se tomó, pero cada punto es el promedio de los últimos {span} valores, menos al principio.";
    plainTwCusum: "This control chart follows {name} in time order as two running totals: one adds up how far each value lies above the target and the other how far below, each after taking off a small allowance.", "Esta gráfica de control sigue {name} en el orden en que se tomó como dos totales que se van acumulando: uno suma cuánto queda cada valor arriba del objetivo y el otro cuánto abajo, cada uno después de quitar una pequeña holgura.";
    plainTwWhy: "A small shift of the average that lasts builds up over several points, so this chart notices it sooner than a chart of single values, where it hides in the ordinary ups and downs.", "Un cambio pequeño del promedio que dura se va sumando a lo largo de varios puntos, así que esta gráfica lo nota antes que una gráfica de valores sueltos, donde se esconde entre las subidas y bajadas ordinarias.";
    plainTwWhyCusum: "Ordinary ups and downs cancel out and keep both totals near zero, while a small shift of the average that lasts makes one of them climb, so this chart notices it sooner than a chart of single values.", "Las subidas y bajadas ordinarias se cancelan y mantienen ambos totales cerca de cero, mientras que un cambio pequeño del promedio que dura hace que uno de ellos suba, así que esta gráfica lo nota antes que una gráfica de valores sueltos.";
    plainTwGroups: "Each value it uses is the average of a small group of measurements taken together.", "Cada valor que usa es el promedio de un pequeño grupo de mediciones tomadas juntas.";
    plainTwLimitsEwma: "Its control limits, the edges of ordinary, expected variation, sit about the target of {target} and end at {lcl} and {ucl}; they start closer in, since the first points average fewer values.", "Sus límites de control, las orillas de la variación ordinaria y esperada, están alrededor del objetivo de {target} y terminan en {lcl} y {ucl}; empiezan más cerca, porque los primeros puntos promedian menos valores.";
    plainTwLimitsMa: "Its control limits, the edges of ordinary, expected variation, sit about the target of {target} and end at {lcl} and {ucl}; they start wider, since the first points average fewer values.", "Sus límites de control, las orillas de la variación ordinaria y esperada, están alrededor del objetivo de {target} y terminan en {lcl} y {ucl}; empiezan más abiertos, porque los primeros puntos promedian menos valores.";
    plainTwDecision: "The target is {target}, and a total that climbs past {limit} signals a shift.", "El objetivo es {target}, y un total que sube más allá de {limit} señala un cambio.";
    plainTwTargetMean: "The target is the average of all the values; give your own if the process should run somewhere else.", "El objetivo es el promedio de todos los valores; da el tuyo si el proceso debe operar en otro lugar.";
    plainTwTargetGiven: "The target is the one you gave.", "El objetivo es el que diste.";
    plainTwSdGiven: "The typical distance of a single value from its average, its standard deviation, is {sigma}, as you gave it.", "La distancia típica de un valor suelto a su promedio, su desviación estándar, es {sigma}, como la diste.";
    plainTwSdGroups: "The typical distance of a single value from its average, its standard deviation, is {sigma}, worked out from the spread inside each small group, so a slow drift does not widen the limits.", "La distancia típica de un valor suelto a su promedio, su desviación estándar, es {sigma}, calculada con la dispersión dentro de cada grupo pequeño, así que una deriva lenta no abre los límites.";
    plainTwSdJumps: "The typical distance of a single value from its average, its standard deviation, is {sigma}, worked out from the jumps between one value and the next, so a slow drift does not widen the limits.", "La distancia típica de un valor suelto a su promedio, su desviación estándar, es {sigma}, calculada con los saltos entre un valor y el siguiente, así que una deriva lenta no abre los límites.";
    plainTwNoneOut: "No point passes the limits: there is no sign of a lasting shift of the average.", "Ningún punto pasa los límites: no hay señal de un cambio duradero del promedio.";
    plainTwCusumNone: "Neither total passes {limit}: there is no sign of a lasting shift of the average.", "Ningún total pasa de {limit}: no hay señal de un cambio duradero del promedio.";
    plainTwOutUp: "{count} of {points} points pass the upper limit, the first at {first}: the average has moved up and stayed there long enough to show.", "{count} de {points} puntos pasan el límite superior, el primero en {first}: el promedio subió y se quedó ahí lo bastante para notarse.";
    plainTwOutDown: "{count} of {points} points pass the lower limit, the first at {first}: the average has moved down and stayed there long enough to show.", "{count} de {points} puntos pasan el límite inferior, el primero en {first}: el promedio bajó y se quedó ahí lo bastante para notarse.";
    plainTwOutBoth: "{count} of {points} points pass the limits, the first at {first}, some above and some below: the average has moved more than once.", "{count} de {points} puntos pasan los límites, el primero en {first}, unos arriba y otros abajo: el promedio se movió más de una vez.";
    plainTwCusumUp: "The upper total passes {limit} at {signal}; it has been climbing since {start}, so the average most likely moved up there.", "El total superior pasa de {limit} en {signal}; viene subiendo desde {start}, así que lo más probable es que el promedio haya subido ahí.";
    plainTwCusumDown: "The lower total passes {limit} at {signal}; it has been climbing since {start}, so the average most likely moved down there.", "El total inferior pasa de {limit} en {signal}; viene subiendo desde {start}, así que lo más probable es que el promedio haya bajado ahí.";
    plainTwNewMean: "The average now looks to be about {mean}.", "El promedio ahora parece estar cerca de {mean}.";
    plainTwNextQuiet: "Next: keep adding new values to the chart with these limits. It is slow to show one sudden jump, so keep a chart of single values beside it for that.", "Siguiente paso: sigue agregando valores nuevos a la gráfica con estos límites. Tarda en mostrar un salto repentino, así que ten al lado una gráfica de valores sueltos para eso.";
    plainTwNextShift: "Next: find what changed when the shift began, such as a new batch of material, a setting, a tool or a person, fix it, and start the chart again once the process is back on target.", "Siguiente paso: busca qué cambió cuando empezó el cambio, como un lote nuevo de material, un ajuste, una herramienta o una persona, corrígelo y vuelve a empezar la gráfica cuando el proceso esté otra vez en el objetivo.";
    // The details.
    detailsTwEwma: "EWMA with λ = {lambda} and L = {width}: zᵢ = λx̄ᵢ + (1 − λ)zᵢ₋₁ from z₀ = μ₀, with the exact limits μ₀ ± L·√Var(zᵢ), Var(zᵢ) = λ²σ²/nᵢ + (1 − λ)²Var(zᵢ₋₁) from 0; for subgroups of one size n, Var(zᵢ) = (σ²/n)·λ/(2 − λ)·[1 − (1 − λ)^2i], so the limits widen from the start toward μ₀ ± L·σ·√(λ/((2 − λ)n)) (Montgomery, Introduction to Statistical Quality Control, section 9.2).", "EWMA con λ = {lambda} y L = {width}: zᵢ = λx̄ᵢ + (1 − λ)zᵢ₋₁ desde z₀ = μ₀, con los límites exactos μ₀ ± L·√Var(zᵢ), Var(zᵢ) = λ²σ²/nᵢ + (1 − λ)²Var(zᵢ₋₁) desde 0; con subgrupos de un solo tamaño n, Var(zᵢ) = (σ²/n)·λ/(2 − λ)·[1 − (1 − λ)^2i], así que los límites se abren desde el inicio hacia μ₀ ± L·σ·√(λ/((2 − λ)n)) (Montgomery, Introduction to Statistical Quality Control, sección 9.2).";
    detailsTwMa: "Moving average of span w = {span}: Mᵢ is the mean of the last w subgroup means with values (fewer at the start), with limits μ₀ ± L·σ·√(Σ 1/nⱼ)/wᵢ, L = {width}, wᵢ the means in Mᵢ (Montgomery, section 9.3).", "Promedio móvil de amplitud w = {span}: Mᵢ es la media de las últimas w medias de subgrupo con valores (menos al inicio), con límites μ₀ ± L·σ·√(Σ 1/nⱼ)/wᵢ, L = {width}, wᵢ las medias en Mᵢ (Montgomery, sección 9.3).";
    detailsTwCusum: "Tabular CUSUM with k = {k} and h = {h}, both in standard deviations of a subgroup mean: Zᵢ = (x̄ᵢ − μ₀)/(σ/√nᵢ), Sᴴᵢ = max(0, Sᴴᵢ₋₁ + Zᵢ − k) and Sᴸᵢ = max(0, Sᴸᵢ₋₁ − Zᵢ − k) from 0, a signal where either passes h (Montgomery, section 9.1).", "CUSUM tabular con k = {k} y h = {h}, ambos en desviaciones estándar de una media de subgrupo: Zᵢ = (x̄ᵢ − μ₀)/(σ/√nᵢ), Sᴴᵢ = max(0, Sᴴᵢ₋₁ + Zᵢ − k) y Sᴸᵢ = max(0, Sᴸᵢ₋₁ − Zᵢ − k) desde 0, una señal donde cualquiera pasa h (Montgomery, sección 9.1).";
    detailsTwDataUnits: "Every subgroup has the same size, so the sums are drawn times σ/√n against ±h·σ/√n = ±{limit}.", "Todos los subgrupos tienen el mismo tamaño, así que las sumas se dibujan multiplicadas por σ/√n contra ±h·σ/√n = ±{limit}.";
    detailsTwSdUnits: "The subgroups differ in size, so the sums are drawn in standard deviations of a subgroup mean, against ±h.", "Los subgrupos difieren en tamaño, así que las sumas se dibujan en desviaciones estándar de una media de subgrupo, contra ±h.";
    detailsTwShiftUp: "Sᴴ first passes h at {signal}, after {run} periods above 0 since {start}; the new mean is estimated as μ₀ + K + Sᴴ/N = {mean}, K = k·σ/√n.", "Sᴴ pasa h por primera vez en {signal}, tras {run} periodos arriba de 0 desde {start}; la nueva media se estima como μ₀ + K + Sᴴ/N = {mean}, K = k·σ/√n.";
    detailsTwShiftDown: "Sᴸ first passes h at {signal}, after {run} periods above 0 since {start}; the new mean is estimated as μ₀ − K − Sᴸ/N = {mean}, K = k·σ/√n.", "Sᴸ pasa h por primera vez en {signal}, tras {run} periodos arriba de 0 desde {start}; la nueva media se estima como μ₀ − K − Sᴸ/N = {mean}, K = k·σ/√n.";
    detailsTwTargetGiven: "μ₀ = {target}, given.", "μ₀ = {target}, dado.";
    detailsTwTargetMean: "μ₀ = {target}, the mean of every value.", "μ₀ = {target}, la media de todos los valores.";
    detailsTwSigmaGiven: "σ = {sigma}, given.", "σ = {sigma}, dada.";
    detailsTwSigmaPooled: "σ = {sigma}, the pooled standard deviation within subgroups over c4(d + 1), d its degrees of freedom.", "σ = {sigma}, la desviación estándar combinada dentro de subgrupos entre c4(d + 1), d sus grados de libertad.";
    detailsTwSigmaSbar: "σ = {sigma} by Sbar: each subgroup's s/c4(n), weighted by c4²/(1 − c4²).", "σ = {sigma} por Sbar: el s/c4(n) de cada subgrupo, ponderado por c4²/(1 − c4²).";
    detailsTwSigmaRbar: "σ = {sigma} by Rbar: each subgroup's R/d2(n), weighted by d2²/d3².", "σ = {sigma} por Rbar: el R/d2(n) de cada subgrupo, ponderado por d2²/d3².";
    detailsTwSigmaMr: "σ = {sigma}, the average moving range of two values over d2(2) = 1.128.", "σ = {sigma}, el rango móvil promedio de dos valores entre d2(2) = 1.128.";
    detailsTwPoints: "{count} of {points} points are past their limits.", "{count} de {points} puntos están fuera de sus límites.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

fn label(meta: &Value, i: usize) -> Value {
    meta["labels"].get(i).cloned().unwrap_or_else(|| json!((i + 1).to_string()))
}

/// The last limit charted.
fn last(values: &Value) -> Option<f64> {
    values.as_array()?.iter().rev().find_map(Value::as_f64)
}

/// The readings: the points past their limits, and the CUSUM's units.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let mut beyond = indices(&value["outside"]);
    beyond.extend(indices(&value["outsideLower"]));
    beyond.sort_unstable();
    beyond.dedup();
    let mut out = vec![if beyond.is_empty() {
        p("twReadNone")
    } else {
        let names: Vec<String> = beyond.iter().map(|&i| label(meta, i).as_str().unwrap_or("").to_owned()).collect();
        m("twReadSome", &[("list", json!(names.join(", ")))])
    }];
    if value["standardized"] == json!(true) {
        out.push(p("twReadStandardized"));
    }
    out
}

pub fn time_weighted_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let chart = meta["chart"].as_str().unwrap_or("ewma");
    let name = meta["name"].clone();
    let stat = |x: f64| num("stat", x);
    let number = |x: f64| num("number", x);
    let count = |n: usize| num("count", n as f64);
    let target = f(&value["target"]).unwrap_or(f64::NAN);
    let sigma = f(&value["sigma"]).unwrap_or(f64::NAN);
    let individuals = value["individuals"] == json!(true);
    let points = value["plotted"].as_u64().unwrap_or(0) as usize;
    let (up, down) = (indices(&value["outside"]), indices(&value["outsideLower"]));
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // What the chart does, and why.
    let mut opening = vec![match chart {
        "moving-average" => m("plainTwMa", &[("name", name.clone()), ("span", count(meta["span"].as_u64().unwrap_or(3) as usize))]),
        "ewma" => m("plainTwEwma", &[("name", name.clone()), ("lambda", number(f(&meta["lambda"]).unwrap_or(0.2)))]),
        _ => m("plainTwCusum", &[("name", name.clone())]),
    }];
    opening.push(p(if chart == "cusum" { "plainTwWhyCusum" } else { "plainTwWhy" }));
    if !individuals {
        opening.push(p("plainTwGroups"));
    }
    plain.push(join(opening));

    // Its lines, and what they rest on.
    let limit = last(&value["upper"]).unwrap_or(f64::NAN);
    let mut basis = vec![match chart {
        "cusum" => m("plainTwDecision", &[("target", stat(target)), ("limit", stat(limit))]),
        _ => m(
            if chart == "ewma" { "plainTwLimitsEwma" } else { "plainTwLimitsMa" },
            &[("target", stat(target)), ("lcl", stat(last(&value["lower"]).unwrap_or(f64::NAN))), ("ucl", stat(limit))],
        ),
    }];
    basis.push(p(if value["targetGiven"] == json!(true) { "plainTwTargetGiven" } else { "plainTwTargetMean" }));
    basis.push(m(
        if value["sigmaGiven"] == json!(true) {
            "plainTwSdGiven"
        } else if individuals {
            "plainTwSdJumps"
        } else {
            "plainTwSdGroups"
        },
        &[("sigma", stat(sigma))],
    ));
    plain.push(join(basis));

    // The verdict.
    let shifted = !up.is_empty() || !down.is_empty();
    if chart == "cusum" {
        if !shifted {
            plain.push(m("plainTwCusumNone", &[("limit", stat(limit))]));
        }
        for (key, shift) in [("plainTwCusumUp", &value["upward"]), ("plainTwCusumDown", &value["downward"])] {
            let (Some(signal), Some(start)) = (shift["signal"].as_u64(), shift["start"].as_u64()) else { continue };
            let mut said =
                vec![m(key, &[("limit", stat(limit)), ("signal", label(meta, signal as usize)), ("start", label(meta, start as usize))])];
            if let Some(mean) = f(&shift["mean"]) {
                said.push(m("plainTwNewMean", &[("mean", stat(mean))]));
            }
            plain.push(join(said));
        }
    } else if shifted {
        let (above, below): (Vec<usize>, Vec<usize>) =
            up.iter().partition(|&&i| f(&value["points"][i]).zip(f(&value["upper"][i])).is_some_and(|(p, u)| p > u));
        let key = match (above.is_empty(), below.is_empty()) {
            (false, true) => "plainTwOutUp",
            (true, false) => "plainTwOutDown",
            _ => "plainTwOutBoth",
        };
        plain.push(m(key, &[("count", count(up.len())), ("points", count(points)), ("first", label(meta, up[0]))]));
    } else {
        plain.push(p("plainTwNoneOut"));
    }
    plain.push(p(if shifted { "plainTwNextShift" } else { "plainTwNextQuiet" }));

    // The details.
    details.push(match chart {
        "moving-average" => m(
            "detailsTwMa",
            &[("span", count(meta["span"].as_u64().unwrap_or(3) as usize)), ("width", number(f(&meta["width"]).unwrap_or(3.0)))],
        ),
        "ewma" => m(
            "detailsTwEwma",
            &[("lambda", number(f(&meta["lambda"]).unwrap_or(0.2))), ("width", number(f(&meta["width"]).unwrap_or(3.0)))],
        ),
        _ => m("detailsTwCusum", &[("k", number(f(&meta["k"]).unwrap_or(0.5))), ("h", number(f(&meta["h"]).unwrap_or(4.0)))]),
    });
    let mut basis = vec![m(
        if value["targetGiven"] == json!(true) { "detailsTwTargetGiven" } else { "detailsTwTargetMean" },
        &[("target", stat(target))],
    )];
    let sigma_key = if value["sigmaGiven"] == json!(true) {
        "detailsTwSigmaGiven"
    } else if individuals {
        "detailsTwSigmaMr"
    } else {
        match meta["sigmaMethod"].as_str() {
            Some("rbar") => "detailsTwSigmaRbar",
            Some("sbar") => "detailsTwSigmaSbar",
            _ => "detailsTwSigmaPooled",
        }
    };
    basis.push(m(sigma_key, &[("sigma", stat(sigma))]));
    details.push(join(basis));
    if chart == "cusum" {
        let mut said = vec![if value["standardized"] == json!(true) {
            p("detailsTwSdUnits")
        } else {
            m("detailsTwDataUnits", &[("limit", stat(limit))])
        }];
        for (key, shift) in [("detailsTwShiftUp", &value["upward"]), ("detailsTwShiftDown", &value["downward"])] {
            let (Some(signal), Some(start)) = (shift["signal"].as_u64(), shift["start"].as_u64()) else { continue };
            let run = value["sizes"].as_array().map_or(0, |sizes| {
                (start as usize..=signal as usize).filter(|&i| sizes.get(i).and_then(Value::as_u64).unwrap_or(0) > 0).count()
            });
            if let Some(mean) = f(&shift["mean"]) {
                said.push(m(
                    key,
                    &[
                        ("signal", label(meta, signal as usize)),
                        ("run", count(run)),
                        ("start", label(meta, start as usize)),
                        ("mean", stat(mean)),
                    ],
                ));
            }
        }
        details.push(join(said));
    }
    details.push(m("detailsTwPoints", &[("count", count(up.len() + down.len())), ("points", count(points))]));
    (plain, details)
}
