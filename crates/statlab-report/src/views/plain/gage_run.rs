//! In plain words and The details for the gage run chart (P3), with the words of its tables,
//! readings, chart and glossary.

use serde_json::{Value, json};
use statlab_core::constants::range_constants;

use super::{join, list, m, num, p};

words! {
    // The tables, readings, chart and glossary.
    gageRunN: "N", "N";
    gageRunMean: "Mean", "Media";
    gageRunRangeOf: "Range ({name})", "Rango ({name})";
    gageRunByTrial: "By trial", "Por ensayo";
    gageRunTrial: "Trial", "Ensayo";
    gageRunOverall: "Mean of all {n} readings = {mean}.", "Media de las {n} lecturas = {mean}.";
    gageRunNoRanges: "No operator read a part more than once, so there are no ranges to show how far repeated readings disagree.", "Ningún operador leyó una pieza más de una vez, así que no hay rangos que muestren cuánto difieren las lecturas repetidas.";
    gageRunRBar: "R̄ = {rbar}, the average range of each operator's repeated readings of a part.", "R̄ = {rbar}, el rango promedio de las lecturas repetidas de cada operador en una pieza.";
    gageRunNoLimit: "The parts were not all read the same number of times by every operator, so the range chart's upper limit D₄R̄ is not given.", "No todas las piezas se leyeron el mismo número de veces por cada operador, así que no se da el límite superior D₄R̄ de la gráfica de rangos.";
    gageRunLimit: "R̄ = {rbar}, the average range of each operator's repeated readings of a part; with {trials} readings each, the range chart's upper limit is D₄R̄ = {upper}.", "R̄ = {rbar}, el rango promedio de las lecturas repetidas de cada operador en una pieza; con {trials} lecturas cada una, el límite superior de la gráfica de rangos es D₄R̄ = {upper}.";
    gageRunNoneAbove: "No range is above D₄R̄.", "Ningún rango está sobre D₄R̄.";
    gageRunAbove: "{who} ({range})", "{who} ({range})";
    gageRunPair: "{part} by {operator}", "{part} por {operator}";
    gageRunAboveList: "Ranges above D₄R̄: {list}. Check those readings for a slip in reading, writing down or setting up the part.", "Rangos sobre D₄R̄: {list}. Revisa esas lecturas por un error al leer, al anotar o al colocar la pieza.";
    gageRunNoTest: "The run chart is a picture of the study, with no test: a gage R&R study (crossed or nested) puts numbers on how much of the variation the measuring takes.", "La gráfica de corridas es una imagen del estudio, sin prueba: un estudio R&R (cruzado o anidado) pone números a cuánto de la variación se lleva la medición.";
    gageRunTitle: "Gage run chart of {name}", "Gráfica de corridas del sistema de medición de {name}";
    gageRunPanel: "Readings by {part}", "Lecturas por {part}";
    gageRunPanelBy: "Readings by {part} and {operator}", "Lecturas por {part} y {operator}";
    gageRunAxis: "{part} · reading", "{part} · lectura";
    gageRunRangeTerm: "Range", "Rango";
    gageRunLimitTerm: "D₄R̄", "D₄R̄";
    glossaryGageRunRange: "the largest of one operator's readings of one part less the smallest.", "la mayor de las lecturas de un operador en una pieza menos la menor.";
    glossaryGageRunLimit: "the range chart's upper limit, D₄ = 1 + 3d₃/d₂ for that many readings times the average range R̄; a range above it is larger than the study's ordinary repeat scatter explains.", "el límite superior de la gráfica de rangos, D₄ = 1 + 3d₃/d₂ para ese número de lecturas por el rango promedio R̄; un rango sobre él es mayor de lo que explica la dispersión ordinaria de las repeticiones del estudio.";

    // In plain words.
    plainGageRunAsk: "You asked to see every reading of {measurement} in your gage study, part by part, in the order they were taken: {n} readings of {parts} parts by {operators} operators.", "Pediste ver cada lectura de {measurement} de tu estudio del sistema de medición, pieza por pieza, en el orden en que se tomaron: {n} lecturas de {parts} piezas por {operators} operadores.";
    plainGageRunAskOne: "You asked to see every reading of {measurement} in your gage study, part by part, in the order they were taken: {n} readings of {parts} parts.", "Pediste ver cada lectura de {measurement} de tu estudio del sistema de medición, pieza por pieza, en el orden en que se tomaron: {n} lecturas de {parts} piezas.";
    plainGageRunChart: "On the chart, each part's readings sit side by side in the order taken, one line for each operator, with a dashed line at the average of all the readings.", "En la gráfica, las lecturas de cada pieza quedan lado a lado en el orden en que se tomaron, una línea por operador, con una línea punteada en el promedio de todas las lecturas.";
    plainGageRunChartOne: "On the chart, each part's readings sit side by side in the order taken, with a dashed line at the average of all the readings.", "En la gráfica, las lecturas de cada pieza quedan lado a lado en el orden en que se tomaron, con una línea punteada en el promedio de todas las lecturas.";
    plainGageRunParts: "The parts' averages run from {low} to {high}.", "Los promedios de las piezas van de {low} a {high}.";
    plainGageRunRepeat: "When an operator measured the same part again, the readings differed by {rbar} on average.", "Cuando un operador midió la misma pieza otra vez, las lecturas difirieron en {rbar} en promedio.";
    plainGageRunApart: "The parts stand well apart compared with that, so the measuring can see the differences between them.", "Las piezas están bien separadas comparadas con eso, así que la medición puede ver las diferencias entre ellas.";
    plainGageRunClose: "That is not small next to how far apart the parts are, so the measuring blurs some of the difference between them.", "Eso no es poco junto a qué tan separadas están las piezas, así que la medición borra parte de la diferencia entre ellas.";
    plainGageRunHidden: "That is as large as the differences between the parts' averages, so the measuring hides the differences between the parts.", "Eso es tan grande como las diferencias entre los promedios de las piezas, así que la medición oculta las diferencias entre las piezas.";
    plainGageRunOnce: "Each part was read only once by each operator, so the chart can't show how far readings of the same part disagree.", "Cada operador leyó cada pieza una sola vez, así que la gráfica no puede mostrar cuánto difieren las lecturas de la misma pieza.";
    plainGageRunOperators: "The operators' averages run from {low} to {high}.", "Los promedios de los operadores van de {low} a {high}.";
    plainGageRunOperatorsApart: "Each of those averages takes in {count} readings, and that gap is more than the scatter of repeated readings would give by luck alone, so the operators may measure differently; a gage R&R study tells how much that matters.", "Cada uno de esos promedios reúne {count} lecturas, y esa diferencia es mayor de lo que la dispersión de las lecturas repetidas daría solo por suerte, así que los operadores pueden medir de forma distinta; un estudio R&R dice cuánto importa eso.";
    plainGageRunOperatorsMixed: "Not every operator measured every part, so the gap between their averages mixes the operators with the parts they happened to measure.", "No todos los operadores midieron todas las piezas, así que la diferencia entre sus promedios mezcla a los operadores con las piezas que les tocó medir.";
    plainGageRunOperatorsAgree: "Each of those averages takes in {count} readings, and that gap is within what the scatter of repeated readings gives by luck alone, so there is no sign that the operators measure differently, though that is not proof.", "Cada uno de esos promedios reúne {count} lecturas, y esa diferencia cabe en lo que la dispersión de las lecturas repetidas da solo por suerte, así que no hay señal de que los operadores midan de forma distinta, aunque eso no es una prueba.";
    plainGageRunNoFlag: "No operator's readings of one part disagreed more than the rest of the study would lead you to expect.", "Las lecturas de ningún operador en una pieza difirieron más de lo que el resto del estudio haría esperar.";
    plainGageRunFlaggedOne: "Once, one operator's readings of one part disagreed more than the rest of the study would lead you to expect: {list}. Check what happened with those readings: a slip in reading, in writing them down or in setting up the part.", "Una vez, las lecturas de un operador en una pieza difirieron más de lo que el resto del estudio haría esperar: {list}. Revisa qué pasó con esas lecturas: un error al leer, al anotarlas o al colocar la pieza.";
    plainGageRunFlagged: "{count} times, one operator's readings of one part disagreed more than the rest of the study would lead you to expect: {list}. Check what happened with those readings: a slip in reading, in writing them down or in setting up the part.", "{count} veces, las lecturas de un operador en una pieza difirieron más de lo que el resto del estudio haría esperar: {list}. Revisa qué pasó con esas lecturas: un error al leer, al anotarlas o al colocar la pieza.";
    plainGageRunMore: "{list} and {count} more", "{list} y {count} más";
    plainGageRunDrift: "The first readings of each part averaged {first} and the last ones {last}.", "Las primeras lecturas de cada pieza promediaron {first} y las últimas {last}.";
    plainGageRunDrifted: "Each of those averages takes in {count} readings, and that shift is more than the scatter of repeated readings would give by luck alone, so something may have changed during the study: the gage warming up or wearing, or the parts themselves.", "Cada uno de esos promedios reúne {count} lecturas, y ese cambio es mayor de lo que la dispersión de las lecturas repetidas daría solo por suerte, así que algo pudo cambiar durante el estudio: el instrumento al calentarse o desgastarse, o las piezas mismas.";
    plainGageRunSteady: "Each of those averages takes in {count} readings, and that shift is within what the scatter of repeated readings gives by luck alone, so there is no sign that anything changed during the study, though that is not proof.", "Cada uno de esos promedios reúne {count} lecturas, y ese cambio cabe en lo que la dispersión de las lecturas repetidas da solo por suerte, así que no hay señal de que algo cambiara durante el estudio, aunque eso no es una prueba.";
    plainGageRunNext: "Next: to put numbers on how much of the scatter comes from the measuring, run a gage R&R study on these same readings, crossed if every operator measured every part, nested if each measured parts of their own.", "Siguiente paso: para poner números a cuánto de la dispersión viene de la medición, haz un estudio R&R con estas mismas lecturas, cruzado si cada operador midió todas las piezas, anidado si cada uno midió piezas propias.";

    // The details.
    detailsGageRunMethod: "Gage run chart: {n} readings of {parts} parts by {operators} operators, plotted by part in the order taken about the overall mean x̄ = {mean}. Each operator's range on each part is R = max − min of their readings of it; R̄ = {rbar} is the average of the {count} ranges with 2 readings or more.", "Gráfica de corridas del sistema de medición: {n} lecturas de {parts} piezas por {operators} operadores, graficadas por pieza en el orden en que se tomaron alrededor de la media general x̄ = {mean}. El rango de cada operador en cada pieza es R = máx − mín de sus lecturas de ella; R̄ = {rbar} es el promedio de los {count} rangos con 2 lecturas o más.";
    detailsGageRunMethodNoRange: "Gage run chart: {n} readings of {parts} parts by {operators} operators, plotted by part in the order taken about the overall mean x̄ = {mean}. No part has 2 readings by one operator, so there are no ranges.", "Gráfica de corridas del sistema de medición: {n} lecturas de {parts} piezas por {operators} operadores, graficadas por pieza en el orden en que se tomaron alrededor de la media general x̄ = {mean}. Ninguna pieza tiene 2 lecturas de un operador, así que no hay rangos.";
    detailsGageRunLimit: "With m = {trials} readings each, D₄ = 1 + 3d₃/d₂ = {d4} and D₄R̄ = {upper}, the 3-sigma upper limit of a range chart; {flagged} of the ranges are above it.", "Con m = {trials} lecturas cada una, D₄ = 1 + 3d₃/d₂ = {d4} y D₄R̄ = {upper}, el límite superior a 3 sigmas de una gráfica de rangos; {flagged} de los rangos están sobre él.";
    detailsGageRunNoLimit: "The operators did not read every part the same number of times, so no single D₄ applies and no limit is given.", "Los operadores no leyeron cada pieza el mismo número de veces, así que no aplica un solo D₄ y no se da límite.";
    detailsGageRunSpread: "The part means span {partSpread} and the operator means {operatorSpread}, against R̄ = {rbar}.", "Las medias de las piezas abarcan {partSpread} y las de los operadores {operatorSpread}, frente a R̄ = {rbar}.";
    detailsGageRunTrials: "The k-th readings of every part by every operator average {first} for the first and {last} for the last, a change of {change}.", "Las k-ésimas lecturas de cada pieza por cada operador promedian {first} la primera y {last} la última, un cambio de {change}.";
    detailsGageRunCheck: "In plain words judges the gap between the operators' means and the change from the first to the last trial against σ̂ = R̄/d₂ = {sigma}: a gap counts when the range of those k means, in units of σ̂/√c with c readings in each mean, is past the 95th percentile of the range of k standard normal values (2.772 for two), so its chance under no difference is below 5%; operator by part interaction and the parts' order are left to a gage R&R study.", "En palabras sencillas juzga la diferencia entre las medias de los operadores y el cambio del primer al último ensayo frente a σ̂ = R̄/d₂ = {sigma}: una diferencia cuenta cuando el rango de esas k medias, en unidades de σ̂/√c con c lecturas en cada media, pasa el percentil 95 del rango de k valores normales estándar (2.772 para dos), así que su probabilidad sin diferencia es menor que 5%; la interacción operador por pieza y el orden de las piezas se dejan a un estudio R&R.";
    detailsGageRunReference: "The run chart follows AIAG's Measurement Systems Analysis (4th ed., 2010), which plots each reading by part and operator to look for outliers, operator differences and drift before working out the gage R&R; D₄ takes the exact d₂ and d₃ of the range of m normal values.", "La gráfica de corridas sigue el manual Measurement Systems Analysis de AIAG (4.ª ed., 2010), que grafica cada lectura por pieza y operador para buscar valores atípicos, diferencias entre operadores y deriva antes de calcular el R&R; D₄ toma los d₂ y d₃ exactos del rango de m valores normales.";
}

/// The smallest and largest of a list of numbers, skipping the missing.
fn ends(values: &Value) -> Option<(f64, f64)> {
    let numbers: Vec<f64> = values.as_array()?.iter().filter_map(Value::as_f64).collect();
    let least = numbers.iter().copied().reduce(f64::min)?;
    let most = numbers.iter().copied().reduce(f64::max)?;
    Some((least, most))
}

/// Whether k means of `each` readings, whose largest less smallest is `gap`, stand apart beyond the
/// repeat scatter σ̂: the range of k normal means of spread σ̂/√each passes it with a chance below 5%.
fn apart(gap: f64, sigma: f64, each: usize, k: usize) -> bool {
    let w = gap / (sigma / (each as f64).sqrt());
    w.is_finite() && k >= 2 && statlab_core::range::normal_range_sf(w, k as f64) < 0.05
}

/// The most flagged pairs In plain words names before "and n more".
const MOST_NAMED: usize = 8;

/// The gage run chart.
pub fn run_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let parts: Vec<String> = meta["parts"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_owned)).collect();
    let operators: Vec<String> =
        meta["operators"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_owned)).collect();
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let count = |n: usize| num("count", n as f64);
    let stat = |x: f64| num("stat", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let mean = value["mean"].as_f64().unwrap_or(f64::NAN);
    let r_bar = value["rBar"].as_f64();
    // Every cell's readings the same number of times, and the repeat scatter's σ̂ = R̄/d₂ from them.
    let trials = value["trials"].as_u64().map(|t| t as usize).filter(|&t| t >= 2);
    let sigma = r_bar.zip(trials).map(|(r_bar, t)| r_bar / range_constants(t as u32).0).filter(|s| s.is_finite() && *s > 0.0);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    // The question and the study.
    plain.push(if operators.is_empty() {
        join(vec![
            m("plainGageRunAskOne", &[("measurement", measurement), ("n", count(n)), ("parts", count(parts.len()))]),
            p("plainGageRunChartOne"),
        ])
    } else {
        join(vec![
            m(
                "plainGageRunAsk",
                &[("measurement", measurement), ("n", count(n)), ("parts", count(parts.len())), ("operators", count(operators.len()))],
            ),
            p("plainGageRunChart"),
        ])
    });
    // The parts against the repeat scatter.
    let part_ends = ends(&value["partMeans"]);
    let mut said = Vec::new();
    if let Some((low, high)) = part_ends.filter(|_| parts.len() > 1) {
        said.push(m("plainGageRunParts", &[("low", stat(low)), ("high", stat(high))]));
    }
    match r_bar {
        Some(r_bar) => {
            said.push(m("plainGageRunRepeat", &[("rbar", stat(r_bar))]));
            if let Some((low, high)) = part_ends.filter(|_| parts.len() > 1) {
                let spread = high - low;
                said.push(p(if spread >= 5.0 * r_bar {
                    "plainGageRunApart"
                } else if spread >= r_bar {
                    "plainGageRunClose"
                } else {
                    "plainGageRunHidden"
                }));
            }
        }
        None => said.push(p("plainGageRunOnce")),
    }
    plain.push(join(said));
    // The operators.
    let operator_ends = ends(&value["operatorMeans"]);
    if operators.len() > 1
        && let Some((low, high)) = operator_ends
    {
        let mut said = vec![m("plainGageRunOperators", &[("low", stat(low)), ("high", stat(high))])];
        // Each operator's average is over the same parts only when every operator measured every part.
        let crossed = meta["cells"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|row| row.as_array().into_iter().flatten().all(|trials| trials.as_array().is_some_and(|trials| !trials.is_empty())));
        if !crossed {
            said.push(p("plainGageRunOperatorsMixed"));
        } else if let (Some(sigma), Some(trials)) = (sigma, trials) {
            let each = parts.len() * trials;
            let key =
                if apart(high - low, sigma, each, operators.len()) { "plainGageRunOperatorsApart" } else { "plainGageRunOperatorsAgree" };
            said.push(m(key, &[("count", count(each))]));
        }
        plain.push(join(said));
    }
    // The ranges past the limit.
    let found = crate::scripts::gage_run::flagged(value);
    if value["rUpper"].as_f64().is_some() {
        plain.push(if found.is_empty() {
            p("plainGageRunNoFlag")
        } else {
            let mut names: Vec<Value> = found
                .iter()
                .take(MOST_NAMED)
                .map(|&(i, j, _)| match (parts.get(i), operators.get(j)) {
                    (Some(part), Some(operator)) => m("gageRunPair", &[("part", json!(part)), ("operator", json!(operator))]),
                    (Some(part), None) => json!(part),
                    _ => json!(""),
                })
                .collect();
            let named = if found.len() > MOST_NAMED {
                let shown = list(std::mem::take(&mut names));
                m("plainGageRunMore", &[("list", shown), ("count", count(found.len() - MOST_NAMED))])
            } else {
                list(names)
            };
            if found.len() == 1 {
                m("plainGageRunFlaggedOne", &[("list", named)])
            } else {
                m("plainGageRunFlagged", &[("count", count(found.len())), ("list", named)])
            }
        });
    }
    // Drift between rounds, when every part was read the same number of times by every operator.
    let trial_means: Vec<f64> = value["trialMeans"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    let balanced = value["trials"].as_u64().is_some();
    let drift = (balanced && trial_means.len() >= 2).then(|| (trial_means[0], trial_means[trial_means.len() - 1]));
    if let Some((first, last)) = drift {
        let mut said = vec![m("plainGageRunDrift", &[("first", stat(first)), ("last", stat(last))])];
        if let Some(sigma) = sigma {
            let each = parts.len() * operators.len().max(1);
            let key = if apart((last - first).abs(), sigma, each, 2) { "plainGageRunDrifted" } else { "plainGageRunSteady" };
            said.push(m(key, &[("count", count(each))]));
        }
        plain.push(join(said));
    }
    plain.push(p("plainGageRunNext"));
    // The details.
    let sig = |x: f64| num("sig6", x);
    let ranges: usize = value["ranges"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|row| row.as_array().into_iter().flatten())
        .filter(|r| !r.is_null())
        .count();
    let design = [("n", count(n)), ("parts", count(parts.len())), ("operators", count(operators.len().max(1))), ("mean", stat(mean))];
    let mut method = match r_bar {
        Some(r_bar) => {
            let mut values = design.to_vec();
            values.extend([("rbar", sig(r_bar)), ("count", count(ranges))]);
            vec![m("detailsGageRunMethod", &values)]
        }
        None => vec![m("detailsGageRunMethodNoRange", &design)],
    };
    if r_bar.is_some() {
        match (value["trials"].as_u64(), value["rUpper"].as_f64()) {
            (Some(trials), Some(upper)) => {
                let (d2, d3) = range_constants(trials as u32);
                method.push(m(
                    "detailsGageRunLimit",
                    &[
                        ("trials", count(trials as usize)),
                        ("d4", num("fixed4", 1.0 + 3.0 * d3 / d2)),
                        ("upper", sig(upper)),
                        ("flagged", count(found.len())),
                    ],
                ));
            }
            _ => method.push(p("detailsGageRunNoLimit")),
        }
    }
    details.push(join(method));
    let mut spreads = Vec::new();
    if let (Some(r_bar), Some((pl, ph)), Some((ol, oh))) = (r_bar, part_ends, operator_ends) {
        spreads.push(m("detailsGageRunSpread", &[("partSpread", sig(ph - pl)), ("operatorSpread", sig(oh - ol)), ("rbar", sig(r_bar))]));
    }
    if let Some((first, last)) = drift {
        spreads.push(m("detailsGageRunTrials", &[("first", sig(first)), ("last", sig(last)), ("change", sig(last - first))]));
    }
    if let Some(sigma) = sigma.filter(|_| drift.is_some() || (operators.len() > 1 && operator_ends.is_some())) {
        spreads.push(m("detailsGageRunCheck", &[("sigma", sig(sigma))]));
    }
    if !spreads.is_empty() {
        details.push(join(spreads));
    }
    details.push(p("detailsGageRunReference"));
    (plain, details)
}

#[cfg(test)]
mod tests {
    use super::apart;

    /// Averages are told apart only past the 95th percentile of the range of k normal averages,
    /// each of `each` readings: 2.772 standard errors for two and 3.314 for three, so the same gap
    /// counts with 30 readings an average and not with one (the gate review found the verdicts
    /// ignored how many readings each average holds).
    #[test]
    fn apart_takes_the_number_of_readings_into_account() {
        assert!(!apart(2.75, 1.0, 1, 2));
        assert!(apart(2.8, 1.0, 1, 2));
        assert!(!apart(3.3, 1.0, 1, 3));
        assert!(apart(3.35, 1.0, 1, 3));
        assert!(!apart(0.4, 1.0, 30, 2));
        assert!(apart(0.6, 1.0, 30, 2));
        assert!(!apart(1.0, 0.0, 30, 2), "no spread: no verdict");
        assert!(!apart(1.0, 1.0, 30, 1), "one average: nothing to compare");
    }
}
