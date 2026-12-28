//! In plain words and The details for Analyze Taguchi design (P7h), with the words of its tables
//! and readings.

use serde_json::{Value, json};

use super::{cutoff, join, list, m, num, p};

words! {
    // Tables.
    tagFactorsCaption: "Factors", "Factores";
    tagLevelCount: "Levels", "Niveles";
    tagLevelList: "Level values", "Valores de los niveles";
    tagRunsCaption: "Each run", "Cada corrida";
    tagRow: "Row", "Fila";
    tagSnShort: "S/N ratio", "Razón S/R";
    tagSdShort: "StDev", "Desv.Est.";
    tagSn: "Signal-to-noise ratios", "Razones señal/ruido";
    tagMeans: "Means", "Medias";
    tagSds: "Standard deviations", "Desviaciones estándar";
    tagLevelNumber: "Level {k}", "Nivel {k}";
    tagDelta: "Delta", "Delta";
    tagRank: "Rank", "Rango";
    tagResponseCaption: "Response table for {what}", "Tabla de respuesta de {what}";
    tagCoefCaption: "Linear model of {what}: coefficients", "Modelo lineal de {what}: coeficientes";
    tagAnovaCaption: "Linear model of {what}: analysis of variance", "Modelo lineal de {what}: análisis de varianza";
    tagPlotTitle: "Main effects plot for {what}", "Gráfica de efectos principales de {what}";
    tagPlotAxis: "Mean of {what}", "Media de {what}";
    tagBestCaption: "Best levels (the highest mean S/N ratio)", "Mejores niveles (la mayor razón S/R media)";
    tagBestLevel: "Best level", "Mejor nivel";
    tagPredictedCaption: "Predicted at the best levels", "Predicción en los mejores niveles";
    tagCharacteristic: "Characteristic", "Característica";
    tagPredicted: "Predicted", "Predicción";
    tagSignalLarger: "larger is better", "más grande es mejor";
    tagSignalSmaller: "smaller is better", "más pequeño es mejor";
    tagSignalNominal: "nominal is best, 10·log₁₀(ȳ²/s²)", "nominal es mejor, 10·log₁₀(ȳ²/s²)";
    tagSignalNominalSd: "nominal is best, −10·log₁₀(s²)", "nominal es mejor, −10·log₁₀(s²)";
    tagAt: "{factor} at {level}", "{factor} en {level}";
    // Readings.
    tagSignalReading: "S/N ratio: {signal}, from {responses} response columns over {n} runs.",
        "Razón S/R: {signal}, de {responses} columnas de respuesta en {n} corridas.";
    tagBestReading: "The best levels by S/N ratio are {list}; the additive model predicts an S/N ratio of {sn} there.",
        "Los mejores niveles por la razón S/R son {list}; el modelo aditivo predice ahí una razón S/R de {sn}.";
    tagMeanReading: "At those levels the additive model of the means predicts {mean}.",
        "En esos niveles el modelo aditivo de las medias predice {mean}.";
    tagRankReading: "By delta, {first} has the largest effect on the S/N ratio ({delta}).",
        "Por delta, {first} tiene el mayor efecto sobre la razón S/R ({delta}).";
    tagSignificant: "Factors whose effect on the S/N ratio is significant at α = {alpha}: {list}.",
        "Factores cuyo efecto sobre la razón S/R es significativo con α = {alpha}: {list}.";
    tagSignificantNone: "No factor's effect on the S/N ratio is significant at α = {alpha}.",
        "Ningún efecto de un factor sobre la razón S/R es significativo con α = {alpha}.";
    tagNoError: "The linear models use every run to estimate the factors' effects, so no degrees of freedom are left for error and nothing is tested.",
        "Los modelos lineales usan todas las corridas para estimar los efectos de los factores, así que no quedan grados de libertad para el error y nada se prueba.";
    tagSummary: "S/N model: S = {s}, R² = {r2}%, R²(adj) = {adj}%.", "Modelo S/R: S = {s}, R² = {r2}%, R²(ajust.) = {adj}%.";
    tagAliasedReading: "The design cannot separate every level of {list}: some of their effects are left out of the linear models.",
        "El diseño no puede separar todos los niveles de {list}: algunos de sus efectos quedan fuera de los modelos lineales.";
    tagNoSn: "{count} runs have no S/N ratio (a value of 0 for larger is better, or no spread for nominal is best) and are left out of its table.",
        "{count} corridas no tienen razón S/R (un valor de 0 para más grande es mejor, o sin dispersión para nominal es mejor) y quedan fuera de su tabla.";
    tagMissing: "{count} rows lack a response or a factor's level and are left out.",
        "{count} filas no tienen una respuesta o el nivel de un factor y quedan fuera.";
    // In plain words.
    plainTagAsk: "This experiment tried {runs} combinations of settings of {factors}, measuring {responses} at each under conditions you cannot control, to find settings that give {goal} and keep giving it when those conditions change.",
        "Este experimento probó {runs} combinaciones de ajustes de {factors}, midiendo {responses} en cada una bajo condiciones que no puedes controlar, para encontrar ajustes que den {goal} y lo sigan dando cuando esas condiciones cambian.";
    plainTagAskOne: "This experiment tried {runs} combinations of settings of {factors}, measuring {response} once at each, to find the settings that give {goal}.",
        "Este experimento probó {runs} combinaciones de ajustes de {factors}, midiendo {response} una vez en cada una, para encontrar los ajustes que den {goal}.";
    plainTagGoalLarger: "results as large as possible", "resultados lo más grandes posible";
    plainTagGoalSmaller: "results as small as possible", "resultados lo más pequeños posible";
    plainTagGoalNominal: "results on target with as little scatter as possible", "resultados en el objetivo con la menor dispersión posible";
    plainTagScoreLarger: "Each combination gets one score, the signal-to-noise ratio, which is higher when every result is large and none falls low; a higher score is better.",
        "Cada combinación recibe un puntaje, la razón señal/ruido, que es más alto cuando todos los resultados son grandes y ninguno queda bajo; un puntaje más alto es mejor.";
    plainTagScoreSmaller: "Each combination gets one score, the signal-to-noise ratio, which is higher when every result is small and none runs high; a higher score is better.",
        "Cada combinación recibe un puntaje, la razón señal/ruido, que es más alto cuando todos los resultados son pequeños y ninguno sube; un puntaje más alto es mejor.";
    plainTagScoreNominal: "Each combination gets one score, the signal-to-noise ratio, which is higher when its results sit close together compared with their own average size; a higher score is better.",
        "Cada combinación recibe un puntaje, la razón señal/ruido, que es más alto cuando sus resultados quedan juntos en comparación con su propio tamaño promedio; un puntaje más alto es mejor.";
    plainTagScoreNominalSd: "Each combination gets one score, the signal-to-noise ratio, which is higher when its results sit close together; a higher score is better.",
        "Cada combinación recibe un puntaje, la razón señal/ruido, que es más alto cuando sus resultados quedan juntos; un puntaje más alto es mejor.";
    plainTagBest: "The settings with the highest average score are {list}, where the results add up to a predicted score of about {sn}.",
        "Los ajustes con el puntaje promedio más alto son {list}, donde los resultados suman a un puntaje previsto de cerca de {sn}.";
    plainTagMean: "At those settings {response} should average about {mean}.", "Con esos ajustes, {response} debería promediar cerca de {mean}.";
    plainTagOrder: "{first} matters most: its average score moves by {delta} from its worst setting to its best, against {smallest} for {last}, which matters least.",
        "{first} es lo que más importa: su puntaje promedio se mueve {delta} de su peor ajuste a su mejor, contra {smallest} de {last}, que es lo que menos importa.";
    plainTagOnly: "Its average score moves by {delta} from its worst setting to its best.",
        "Su puntaje promedio se mueve {delta} de su peor ajuste a su mejor.";
    plainTagAdjust: "To hit a target, first pick the settings with the best score, then use {factor}, which moves the average of {response} most and the score least, to bring the average onto the target.",
        "Para dar en un objetivo, primero elige los ajustes con el mejor puntaje y luego usa {factor}, que mueve más el promedio de {response} y menos el puntaje, para llevar el promedio al objetivo.";
    plainTagJudged: "Comparing how much each setting moves the score with the scatter left over, with a cutoff of {cutoff}, {list} move it by more than luck alone would.",
        "Al comparar cuánto mueve cada ajuste el puntaje con la dispersión que sobra, con un umbral de {cutoff}, {list} lo mueven más de lo que daría el puro azar.";
    plainTagJudgedOne: "Comparing how much each setting moves the score with the scatter left over, with a cutoff of {cutoff}, {list} moves it by more than luck alone would.",
        "Al comparar cuánto mueve cada ajuste el puntaje con la dispersión que sobra, con un umbral de {cutoff}, {list} lo mueve más de lo que daría el puro azar.";
    plainTagMeanAcross: "At those settings the result, averaged over {list}, should come out at about {mean}.", "Con esos ajustes, el resultado, promediado sobre {list}, debería salir cerca de {mean}.";
    plainTagJudgedNone: "Comparing how much each setting moves the score with the scatter left over, with a cutoff of {cutoff}, none moves it by more than luck alone could, so treat the order above as a guide, not proof.",
        "Al comparar cuánto mueve cada ajuste el puntaje con la dispersión que sobra, con un umbral de {cutoff}, ninguno lo mueve más de lo que podría el puro azar, así que toma el orden de arriba como guía, no como prueba.";
    plainTagNoJudge: "Every run went into working out what the settings do, so nothing is left to tell how much of each difference luck could give: treat the order above as a guide and confirm it.",
        "Todas las corridas se usaron para calcular lo que hacen los ajustes, así que no queda nada para saber cuánto de cada diferencia podría dar el azar: toma el orden de arriba como guía y confírmalo.";
    plainTagAdditive: "The prediction adds up each setting's own effect, so it assumes the settings do not change each other's effects; a design like this one cannot check that.",
        "La predicción suma el efecto propio de cada ajuste, así que supone que los ajustes no cambian los efectos de los otros; un diseño como este no puede comprobarlo.";
    plainTagNext: "Next: make a few confirmation runs at these settings under the same changing conditions; if the score comes out near {sn}, adopt them, and if it falls well short, the settings may affect each other in ways this design could not see.",
        "Siguiente paso: haz unas corridas de confirmación con estos ajustes bajo las mismas condiciones cambiantes; si el puntaje sale cerca de {sn}, adóptalos, y si queda muy por debajo, los ajustes pueden afectarse entre sí de formas que este diseño no podía ver.";
    plainTagNoScore: "No combination had a score that could be worked out, so the experiment cannot rank the settings.",
        "Ninguna combinación tuvo un puntaje que se pudiera calcular, así que el experimento no puede ordenar los ajustes.";
    // The details.
    detailsTagSnLarger: "S/N ratio (larger is better) = −10·log₁₀(Σ(1/yᵢ²)/n) over the n = {responses} responses of each run.",
        "Razón S/R (más grande es mejor) = −10·log₁₀(Σ(1/yᵢ²)/n) sobre las n = {responses} respuestas de cada corrida.";
    detailsTagSnSmaller: "S/N ratio (smaller is better) = −10·log₁₀(Σyᵢ²/n) over the n = {responses} responses of each run.",
        "Razón S/R (más pequeño es mejor) = −10·log₁₀(Σyᵢ²/n) sobre las n = {responses} respuestas de cada corrida.";
    detailsTagSnNominal: "S/N ratio (nominal is best) = 10·log₁₀(ȳ²/s²) over the n = {responses} responses of each run, s² their sample variance.",
        "Razón S/R (nominal es mejor) = 10·log₁₀(ȳ²/s²) sobre las n = {responses} respuestas de cada corrida, s² su varianza muestral.";
    detailsTagSnNominalSd: "S/N ratio (nominal is best) = −10·log₁₀(s²) over the n = {responses} responses of each run, s² their sample variance.",
        "Razón S/R (nominal es mejor) = −10·log₁₀(s²) sobre las n = {responses} respuestas de cada corrida, s² su varianza muestral.";
    detailsTagTables: "Each response table averages the runs' values at each level of each factor ({n} runs); delta is the largest level average less the smallest, and the rank orders the factors by delta.",
        "Cada tabla de respuesta promedia los valores de las corridas en cada nivel de cada factor ({n} corridas); delta es el mayor promedio de nivel menos el menor, y el rango ordena los factores por delta.";
    detailsTagModel: "The linear models fit the S/N ratio and the mean on every factor coded (1, 0, −1) against its last level, with no interactions, by least squares; each factor's adjusted sum of squares is what the error gains when the factor is left out, with its F test on {df} error degrees of freedom.",
        "Los modelos lineales ajustan la razón S/R y la media sobre cada factor codificado (1, 0, −1) contra su último nivel, sin interacciones, por mínimos cuadrados; la suma de cuadrados ajustada de cada factor es lo que gana el error cuando se omite el factor, con su prueba F sobre {df} grados de libertad del error.";
    detailsTagModelSaturated: "The linear models fit the S/N ratio and the mean on every factor coded (1, 0, −1) against its last level by least squares; with no degrees of freedom left for error, they give the effects but no tests.",
        "Los modelos lineales ajustan la razón S/R y la media sobre cada factor codificado (1, 0, −1) contra su último nivel por mínimos cuadrados; sin grados de libertad para el error, dan los efectos pero ninguna prueba.";
    detailsTagSummary: "S/N model: S = {s} on {df} degrees of freedom, R² = {r2}%, R²(adj) = {adj}%.",
        "Modelo S/R: S = {s} con {df} grados de libertad, R² = {r2}%, R²(ajust.) = {adj}%.";
    detailsTagPredict: "The prediction at the best levels is the constant plus each factor's coefficient at its level (the last level's being minus the sum of the others'), Taguchi's additive model, which assumes no interactions among the factors.",
        "La predicción en los mejores niveles es la constante más el coeficiente de cada factor en su nivel (el del último nivel es menos la suma de los demás), el modelo aditivo de Taguchi, que supone que no hay interacciones entre los factores.";
    detailsTagReference: "StatLab works out each ratio from the responses as written and solves the least squares by Householder QR in double-double arithmetic. Reference: Taguchi, System of Experimental Design (1987); Phadke, Quality Engineering Using Robust Design (1989); the NIST/SEMATECH e-Handbook, section 5.3.3.10.",
        "StatLab calcula cada razón a partir de las respuestas tal como están escritas y resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Referencia: Taguchi, System of Experimental Design (1987); Phadke, Quality Engineering Using Robust Design (1989); el e-Handbook de NIST/SEMATECH, sección 5.3.3.10.";
    // Glossary.
    tagSnTerm: "Signal-to-noise ratio", "Razón señal/ruido";
    glossaryTagSn: "a score in decibels for each run of a Taguchi design that rewards results on the side of the goal and punishes their scatter across the noise conditions; the settings with the highest average score are the most robust.",
        "un puntaje en decibeles para cada corrida de un diseño de Taguchi que premia los resultados del lado de la meta y castiga su dispersión entre las condiciones de ruido; los ajustes con el puntaje promedio más alto son los más robustos.";
    tagNoiseTerm: "Noise factor", "Factor de ruido";
    glossaryTagNoise: "a condition that changes the result but cannot be controlled in production, such as ambient temperature or raw material; a Taguchi design repeats each run under several of them, one response column each.",
        "una condición que cambia el resultado pero no se puede controlar en producción, como la temperatura ambiente o la materia prima; un diseño de Taguchi repite cada corrida bajo varias de ellas, una columna de respuesta cada una.";
    tagDeltaTerm: "Delta", "Delta";
    glossaryTagDelta: "the largest level average of a factor in a response table less its smallest, which ranks the factors by how much they move the characteristic.",
        "el mayor promedio de nivel de un factor en una tabla de respuesta menos el menor, que ordena los factores por cuánto mueven la característica.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn characteristic<'a>(value: &'a Value, kind: &str) -> Option<&'a Value> {
    value["characteristics"].as_array()?.iter().find(|c| c["kind"] == kind)
}

/// The factors whose term in a model has a p-value below α.
fn significant(model: &Value, alpha: f64) -> Vec<usize> {
    model["anova"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|line| line["source"] == "factor" && f(&line["p"]).is_some_and(|p| p < alpha))
        .filter_map(|line| line["factor"].as_u64().map(|f| f as usize))
        .collect()
}

/// The factor with the largest delta (the first of equals) and the one with the smallest.
fn extremes(c: &Value) -> Option<((usize, f64), (usize, f64))> {
    let deltas: Vec<(usize, f64)> = c["delta"].as_array()?.iter().enumerate().filter_map(|(i, d)| Some((i, f(d)?))).collect();
    let first = deltas.iter().copied().reduce(|a, b| if b.1 > a.1 { b } else { a })?;
    let last = deltas.iter().copied().reduce(|a, b| if b.1 < a.1 { b } else { a })?;
    Some((first, last))
}

/// In plain words, The details and the readings of Analyze Taguchi design.
pub fn taguchi_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    let names: Vec<String> = meta["factors"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect();
    let labels: Vec<Vec<String>> = meta["levels"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|l| l.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(str::to_owned)).collect())
        .collect();
    let responses: Vec<String> = meta["responses"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect();
    let name = |i: usize| json!(names.get(i).cloned().unwrap_or_default());
    let signal = meta["signal"].as_str().unwrap_or("larger");
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let sig = |x: f64| num("sig6", x);
    let count = |n: usize| num("count", n as f64);
    let n = value["N"].as_u64().unwrap_or(0) as usize;
    let sn = characteristic(value, "sn");
    let mean = characteristic(value, "mean");
    let best: Vec<usize> = value["best"].as_array().into_iter().flatten().filter_map(|b| b.as_u64().map(|b| b as usize)).collect();
    let at_best: Vec<Value> = best
        .iter()
        .enumerate()
        .map(|(i, &level)| {
            m("tagAt", &[("factor", name(i)), ("level", json!(labels.get(i).and_then(|l| l.get(level)).cloned().unwrap_or_default()))])
        })
        .collect();
    let response = json!(responses.first().cloned().unwrap_or_default());
    let (mut plain, mut details, mut readings) = (Vec::new(), Vec::new(), Vec::new());
    let factor_list = list(names.iter().map(|n| json!(n)).collect());

    // The question and the score.
    let goal = p(match signal {
        "larger" => "plainTagGoalLarger",
        "smaller" => "plainTagGoalSmaller",
        _ => "plainTagGoalNominal",
    });
    let ask = if responses.len() > 1 {
        m(
            "plainTagAsk",
            &[
                ("runs", count(n)),
                ("factors", factor_list.clone()),
                ("responses", list(responses.iter().map(|r| json!(r)).collect())),
                ("goal", goal),
            ],
        )
    } else {
        m("plainTagAskOne", &[("runs", count(n)), ("factors", factor_list.clone()), ("response", response.clone()), ("goal", goal)])
    };
    let score = p(match signal {
        "larger" => "plainTagScoreLarger",
        "smaller" => "plainTagScoreSmaller",
        "nominal" => "plainTagScoreNominal",
        _ => "plainTagScoreNominalSd",
    });
    plain.push(join(vec![ask, score]));

    let Some(sn) = sn else {
        plain.push(p("plainTagNoScore"));
        details.push(p("detailsTagReference"));
        return (plain, details, readings);
    };
    let sn_prediction = f(&sn["prediction"]);

    // The best settings and what they should give.
    let mut said = Vec::new();
    if let Some(predicted) = sn_prediction
        && !at_best.is_empty()
    {
        said.push(m("plainTagBest", &[("list", list(at_best.clone())), ("sn", sig(predicted))]));
    }
    if let Some(predicted) = mean.and_then(|c| f(&c["prediction"])) {
        // The mean the model predicts is over every response column, one for each noise condition.
        said.push(if responses.len() > 1 {
            m("plainTagMeanAcross", &[("list", list(responses.iter().map(|r| json!(r)).collect())), ("mean", sig(predicted))])
        } else {
            m("plainTagMean", &[("response", response.clone()), ("mean", sig(predicted))])
        });
    }
    if !said.is_empty() {
        plain.push(join(said));
    }

    // Which settings matter most.
    if let Some(((first, high), (last, low))) = extremes(sn) {
        plain.push(if names.len() > 1 && first != last {
            m(
                "plainTagOrder",
                &[("first", name(first)), ("delta", num("stat", high)), ("smallest", num("stat", low)), ("last", name(last))],
            )
        } else {
            m("plainTagOnly", &[("delta", num("stat", high))])
        });
    }
    // For a target: the factor that moves the mean most relative to the score.
    if signal.starts_with("nominal")
        && let Some(mean) = mean
        && let (Some(mean_deltas), Some(sn_deltas)) = (mean["delta"].as_array(), sn["delta"].as_array())
    {
        let ranks = |deltas: &[Value]| -> Vec<f64> {
            let present: Vec<f64> = deltas.iter().filter_map(f).collect();
            let top = present.iter().copied().fold(0.0f64, f64::max);
            deltas.iter().map(|d| f(d).map_or(0.0, |d| if top > 0.0 { d / top } else { 0.0 })).collect()
        };
        let (mr, sr) = (ranks(mean_deltas), ranks(sn_deltas));
        let adjust = (0..mr.len().min(sr.len())).max_by(|&a, &b| (mr[a] - sr[a]).total_cmp(&(mr[b] - sr[b])));
        if let Some(a) = adjust.filter(|&a| mr[a] - sr[a] > 0.0) {
            let all = if responses.len() > 1 { list(responses.iter().map(|r| json!(r)).collect()) } else { response.clone() };
            plain.push(m("plainTagAdjust", &[("factor", name(a)), ("response", all)]));
        }
    }
    // How sure: the S/N model's tests.
    let model = sn.get("model").filter(|m| m.is_object());
    let df_error = model.and_then(|m| m["dfError"].as_u64()).unwrap_or(0) as usize;
    let judged = df_error > 0 && model.and_then(|m| f(&m["s"])).is_some_and(|s| s > 0.0);
    let real = model.map(|m| significant(m, alpha)).unwrap_or_default();
    if judged {
        plain.push(if real.is_empty() {
            m("plainTagJudgedNone", &[("cutoff", cutoff(alpha))])
        } else {
            m(
                if real.len() == 1 { "plainTagJudgedOne" } else { "plainTagJudged" },
                &[("cutoff", cutoff(alpha)), ("list", list(real.iter().map(|&i| name(i)).collect()))],
            )
        });
    } else {
        plain.push(p("plainTagNoJudge"));
    }
    plain.push(p("plainTagAdditive"));
    if let Some(predicted) = sn_prediction {
        plain.push(m("plainTagNext", &[("sn", sig(predicted))]));
    }

    // The details.
    let detail_key = match signal {
        "larger" => "detailsTagSnLarger",
        "smaller" => "detailsTagSnSmaller",
        "nominal" => "detailsTagSnNominal",
        _ => "detailsTagSnNominalSd",
    };
    details.push(m(detail_key, &[("responses", count(responses.len()))]));
    details.push(m("detailsTagTables", &[("n", count(n))]));
    details.push(if df_error > 0 { m("detailsTagModel", &[("df", count(df_error))]) } else { p("detailsTagModelSaturated") });
    if let Some(model) = model
        && let (Some(s), Some(r2), Some(adj)) = (f(&model["s"]), f(&model["rSquared"]), f(&model["rSquaredAdj"]))
    {
        let summary = [("s", sig(s)), ("df", count(df_error)), ("r2", num("fixed2", 100.0 * r2)), ("adj", num("fixed2", 100.0 * adj))];
        details.push(m("detailsTagSummary", &summary));
        readings.push(m("tagSummary", &summary));
    }
    details.push(p("detailsTagPredict"));
    details.push(p("detailsTagReference"));

    // The readings.
    let signal_name = p(match signal {
        "larger" => "tagSignalLarger",
        "smaller" => "tagSignalSmaller",
        "nominal" => "tagSignalNominal",
        _ => "tagSignalNominalSd",
    });
    readings.insert(0, m("tagSignalReading", &[("signal", signal_name), ("responses", count(responses.len())), ("n", count(n))]));
    if let Some(predicted) = sn_prediction
        && !at_best.is_empty()
    {
        readings.push(m("tagBestReading", &[("list", list(at_best)), ("sn", sig(predicted))]));
    }
    if let Some(predicted) = mean.and_then(|c| f(&c["prediction"])) {
        readings.push(m("tagMeanReading", &[("mean", sig(predicted))]));
    }
    if let Some(((first, high), _)) = extremes(sn) {
        readings.push(m("tagRankReading", &[("first", name(first)), ("delta", sig(high))]));
    }
    let alpha_text = num("number", alpha);
    if judged {
        readings.push(if real.is_empty() {
            m("tagSignificantNone", &[("alpha", alpha_text)])
        } else {
            m("tagSignificant", &[("alpha", alpha_text), ("list", list(real.iter().map(|&i| name(i)).collect()))])
        });
    } else {
        readings.push(p("tagNoError"));
    }
    let aliased: Vec<Value> =
        model.and_then(|m| m["aliased"].as_array()).into_iter().flatten().filter_map(|a| Some(name(a.as_u64()? as usize))).collect();
    if !aliased.is_empty() {
        readings.push(m("tagAliasedReading", &[("list", list(aliased))]));
    }
    let without = n.saturating_sub(sn["N"].as_u64().unwrap_or(0) as usize);
    if without > 0 {
        readings.push(m("tagNoSn", &[("count", count(without))]));
    }
    if let Some(missing) = value["missing"].as_u64().filter(|&m| m > 0) {
        readings.push(m("tagMissing", &[("count", count(missing as usize))]));
    }
    (plain, details, readings)
}
