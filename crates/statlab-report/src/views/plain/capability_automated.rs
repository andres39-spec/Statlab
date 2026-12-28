//! In plain words and The details for automated capability (P11), with the words of its tables,
//! chart and readings.

use serde_json::{Value, json};

use super::capability_more::{box_cox, next, nonparametric, observed, ppm, verdict, what};
use super::fits::{equal, f, often, plain_name, shape, sig, starts, three};
use super::{join, list, m, num, p, share};
use crate::scripts::distribution_id::{johnson_function, name_of};

words! {
    caMethodTable: "The methods considered, in order (the first with P > {alpha} is used)", "Los métodos considerados, en orden (se usa el primero con P > {alpha})";
    caMethod: "Method", "Método";
    caPpm: "PPM outside", "PPM fuera";
    caDecision: "Decision", "Decisión";
    caUsed: "used", "usado";
    caUsedLast: "used: none passes", "usado: ninguno pasa";
    caUsedRounded: "used: passes once the recording step is counted", "usado: pasa al tomar en cuenta el paso de registro";
    caLater: "passes too", "también pasa";
    caPassed: "passed over", "descartado";
    caNotNeeded: "not needed", "no hace falta";
    caLeftLimit: "not tried: needs limits above 0", "sin probar: necesita límites mayores que 0";
    caStabilityTable: "Is the process steady?", "¿Es estable el proceso?";
    caChart: "Chart", "Gráfica";
    caChart_i_mr: "I-MR", "I-MR";
    caChart_xbar_r: "Xbar-R", "Xbar-R";
    caChart_xbar_s: "Xbar-S", "Xbar-S";
    caChartScores_i_mr: "I-MR of the values' normal scores", "I-MR de los puntajes normales de los valores";
    caBeyond: "Points beyond the limits (test 1)", "Puntos fuera de los límites (prueba 1)";
    caRuns: "9 points in a row on one side (test 2)", "9 puntos seguidos de un lado (prueba 2)";
    caSpread_i_mr: "Moving ranges beyond their limit", "Rangos móviles fuera de su límite";
    caSpread_xbar_r: "Ranges beyond their limits", "Rangos fuera de sus límites";
    caSpread_xbar_s: "Standard deviations beyond their limits", "Desviaciones estándar fuera de sus límites";
    caNone: "none", "ninguno";
    caPlaces: "{places}", "{places}";
    caPlacesMore: "{places} … ({count} in all)", "{places} … ({count} en total)";
    caChartTitle: "{name} in time order", "{name} en orden de tiempo";
    caChartTitleScores: "{name} in time order, as normal scores", "{name} en orden de tiempo, como puntajes normales";
    caObservation: "Observation", "Observación";
    caScore: "Normal score", "Puntaje normal";
    caIndividual: "Individual value", "Valor individual";
    caChartKey: "Limits 3 standard deviations from the mean; points past them are red.", "Límites a 3 desviaciones estándar de la media; los puntos fuera están en rojo.";
    caWithinHead: "Within (Cp, Cpk)", "Dentro (Cp, Cpk)";
    caCp: "Cp", "Cp";
    caCpk: "Cpk", "Cpk";
    caIntervalTable: "{level} confidence intervals", "Intervalos de confianza de {level}";
    caPlotTitle: "Probability plots of {name}", "Gráficas de probabilidad de {name}";
    glossaryCaPpk: "the distance from the center to the nearer limit over half the spread, both read from the method used.", "la distancia del centro al límite más cercano entre la mitad de la variación, ambas leídas del método usado.";
    caReadMethod: "Method used: {name}, A² = {ad}, P {p}.", "Método usado: {name}, A² = {ad}, P {p}.";
    caReadRounded: "Method used: normal, recorded in steps of {step}: A² = {ad}, P = {p} against samples of a normal rounded the same way.", "Método usado: normal, registrada en pasos de {step}: A² = {ad}, P = {p} contra muestras de una normal redondeadas igual.";
    caReadLast: "Method used: nonparametric, the data's own percentiles; no distribution or transformation has P > {alpha}.", "Método usado: no paramétrico, los percentiles de los datos; ninguna distribución ni transformación tiene P > {alpha}.";
    caReadPpk: "Ppk = {ppk}; {ppm} PPM expected outside the specification.", "Ppk = {ppk}; {ppm} PPM esperadas fuera de la especificación.";
    caReadPpkSeen: "Ppk = {ppk}; {ppm} PPM observed outside the specification.", "Ppk = {ppk}; {ppm} PPM observadas fuera de la especificación.";
    caReadSteady: "The chart shows no signal.", "La gráfica no muestra señales.";
    caReadLuck: "The chart flags {count} of its {points} points, within its own false alarms.", "La gráfica señala {count} de sus {points} puntos, dentro de sus propias falsas alarmas.";
    caReadShape: "The chart flags {count} of its {points} points, but its limits suppose normal values, which these are not.", "La gráfica señala {count} de sus {points} puntos, pero sus límites suponen valores normales, y estos no lo son.";
    caReadUnsteady: "The chart signals: the process was not steady, so the indices describe no single process.", "La gráfica da señales: el proceso no fue estable, así que los índices no describen un solo proceso.";
    // In plain words.
    plainCaHow: "A score worked out for the wrong shape misleads, so before giving one this tool looks at the shape of the {n} values of {name}. It tries the bell-shaped curve first, with most values near the middle and the rest spread evenly to both sides, then ten other curves, then two formulas that change the values to make them a bell, always in the same order, and uses the first one the values do not speak against.", "Una calificación calculada con la forma equivocada engaña, así que antes de darla esta herramienta mira la forma de los {n} valores de {name}. Prueba primero la curva en forma de campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados, luego otras diez curvas, luego dos fórmulas que cambian los valores para volverlos una campana, siempre en el mismo orden, y usa la primera contra la que los valores no hablan.";
    plainCaNormal: "Here the first one will do: values drawn from a true bell would lie this far from it or farther {chance}. So the ordinary score is used.", "Aquí la primera sirve: valores sacados de una campana de verdad quedarían así de lejos de ella o más {chance}. Así que se usa la calificación ordinaria.";
    plainCaRounded: "Here the first one will do, once the way the values were written down is counted. They are recorded in steps of {step}, so many of them are exactly alike, and that alone makes any smooth curve look wrong. Values drawn from a true bell and rounded in the same steps would lie this far from it or farther {chance}. So the ordinary score is used.", "Aquí la primera sirve, si se toma en cuenta cómo se anotaron los valores. Están registrados en pasos de {step}, así que muchos son exactamente iguales, y eso basta para que cualquier curva suave parezca equivocada. Valores sacados de una campana de verdad y redondeados con los mismos pasos quedarían así de lejos de ella o más {chance}. Así que se usa la calificación ordinaria.";
    plainCaFiner: "One caution: the values are recorded in steps of {step}, coarse beside their spread, and that alone can make every smooth curve fail. Measure with a finer gauge, or write down one more digit, and run this again.", "Una advertencia: los valores están registrados en pasos de {step}, gruesos frente a su variación, y eso basta para que falle cualquier curva suave. Mide con un instrumento más fino, o anota un dígito más, y corre esto otra vez.";
    plainCaCurve: "Here the bell will not do: values drawn from a true one would lie this far from it {before}. The first curve that will is {curve}, {shape}: values drawn from it would lie this far from it or farther {chance}.", "Aquí la campana no sirve: valores sacados de una de verdad quedarían así de lejos de ella {before}. La primera curva que sirve es {curve}, {shape}: valores sacados de ella quedarían así de lejos de ella o más {chance}.";
    plainCaFormula: "Here neither the bell nor any other curve will do: values drawn from a true bell would lie this far from it {before}. A formula does it, {formula}: after it, values from a true bell would lie this far from it or farther {chance}. The specification is changed by the same formula, so the score compares like with like.", "Aquí no sirve ni la campana ni ninguna otra curva: valores sacados de una campana de verdad quedarían así de lejos de ella {before}. Una fórmula lo logra, {formula}: después de ella, valores de una campana de verdad quedarían así de lejos de ella o más {chance}. La especificación se cambia con la misma fórmula, así que la calificación compara cosas iguales.";
    plainCaLast: "Here nothing will do: values drawn from a true bell would lie this far from it {before}, and no other curve or formula passes either. So the spread is read straight from the values themselves, without assuming a shape.", "Aquí nada sirve: valores sacados de una campana de verdad quedarían así de lejos de ella {before}, y tampoco pasa ninguna otra curva ni fórmula. Así que la variación se lee directamente de los propios valores, sin suponer una forma.";
    plainCaExpect: "On the shape used, about {ppm} parts per million would fall outside the specification.", "Con la forma usada, unas {ppm} piezas por millón quedarían fuera de la especificación.";
    plainCaRange: "The score is itself a sample's: with {n} values, the true one is likely between {lower} and {upper}, a range worked out so that it catches the truth {share} times.", "La calificación también es de una muestra: con {n} valores, la verdadera probablemente está entre {lower} y {upper}, un rango calculado para que atrape la verdad {share} veces.";
    plainCaFew: "With only {n} values the score is rough, and so is the choice of shape; 100 or more would settle both.", "Con solo {n} valores la calificación es aproximada, y también la elección de la forma; 100 o más afinarían las dos.";
    plainCaBound: "The share outside in the long run could be as high as {ppm} parts per million, a bound worked out so that it catches the truth {share} times.", "La parte fuera a la larga podría llegar a {ppm} piezas por millón, un límite calculado para que atrape la verdad {share} veces.";
    plainCaSteady: "In time order the values show no sign that the process moved while they were taken, so one score can stand for all of them.", "En el orden en que se tomaron, los valores no muestran señal de que el proceso se haya movido, así que una sola calificación puede representarlos a todos.";
    plainCaLuck: "In time order the chart marks a few places ({places}), no more than luck alone often marks on a process that never moved, so one score can still stand for all the values. It costs little to look at them all the same.", "En el orden en que se tomaron, la gráfica marca unos cuantos lugares ({places}), no más de los que el puro azar suele marcar en un proceso que nunca se movió, así que una sola calificación todavía puede representar a todos los valores. De todos modos cuesta poco mirarlos.";
    plainCaShaped: "In time order the chart marks some places ({places}), but its limits are drawn for a bell, which these values do not make, so the marks may come from the shape alone. Look at them before you trust the score.", "En el orden en que se tomaron, la gráfica marca algunos lugares ({places}), pero sus límites están hechos para una campana, que estos valores no forman, así que las marcas pueden venir solo de la forma. Míralos antes de confiar en la calificación.";
    plainCaClose: "It passes only narrowly, though, and {curve}, further down the list, keeps much closer to the values: values drawn from it would lie this far from it or farther {chance}. It would give a score of {ppk}. If you know of no reason for the first curve, trust the lower of the two scores.", "Pero pasa por poco, y {curve}, más abajo en la lista, se queda mucho más cerca de los valores: valores sacados de ella quedarían así de lejos de ella o más {chance}. Daría una calificación de {ppk}. Si no conoces una razón para la primera curva, confía en la menor de las dos calificaciones.";
    plainCaUnsteady: "But in time order the values show that something changed while they were taken: look at {places}. A score sums up one steady process, so read this one with care.", "Pero en el orden en que se tomaron, los valores muestran que algo cambió mientras se tomaban: mira {places}. Una calificación resume un proceso estable, así que lee esta con cuidado.";
    plainCaPoints: "the points marked on the chart", "los puntos marcados en la gráfica";
    plainCaRuns: "the stretches where many points in a row lie on one side of the average", "los tramos donde muchos puntos seguidos quedan de un lado del promedio";
    plainCaSpreads: "the places where the spread jumped", "los lugares donde la variación dio un salto";
    plainCaNextSteady: "Next: find out what happened there and fix it, then take new values and run this again; until then the score is only a rough picture.", "Siguiente paso: averigua qué pasó ahí y corrígelo, luego toma valores nuevos y corre esto otra vez; hasta entonces la calificación es solo una imagen aproximada.";
    // The details.
    detailsCaRule: "The methods are tried in a fixed order (normal, Weibull, lognormal, smallest and largest extreme value, gamma, logistic, loglogistic, exponential, 3-parameter Weibull, 2-parameter exponential, Box-Cox with λ rounded to 0.5, Johnson) and the first whose Anderson-Darling p-value is above α = {alpha} is used; with none, the data's own percentiles. The first that passes, not the best, since the highest of a dozen p-values follows the sample's accidents. The 3-parameter lognormal, gamma and loglogistic have no published p-value and are not tried.", "Los métodos se prueban en un orden fijo (normal, Weibull, lognormal, valor extremo mínimo y máximo, gamma, logística, loglogística, exponencial, Weibull de 3 parámetros, exponencial de 2 parámetros, Box-Cox con λ redondeada a 0.5, Johnson) y se usa el primero cuyo valor p de Anderson-Darling es mayor que α = {alpha}; si no hay ninguno, los percentiles de los propios datos. El primero que pasa, no el mejor, porque el más alto de una docena de valores p sigue los accidentes de la muestra. La lognormal, la gamma y la loglogística de 3 parámetros no tienen un valor p publicado y no se prueban.";
    detailsCaRounded: "The values are recorded in steps of {step} ({steps} of s). Ties inflate A², and the tabulated p-value (P {tabled}) supposes values without them, so the normal is judged again against 999 samples of the normal with these data's mean and s² − step²/12, rounded to the same steps (seed 1): P = {p}.", "Los valores están registrados en pasos de {step} ({steps} de s). Los empates inflan A², y el valor p tabulado (P {tabled}) supone valores sin ellos, así que la normal se juzga otra vez contra 999 muestras de la normal con la media de estos datos y s² − paso²/12, redondeadas a los mismos pasos (semilla 1): P = {p}.";
    detailsCaPassed: "Passed over before it: {names}.", "Descartados antes: {names}.";
    detailsCaChosenShort: "{name} (P {p})", "{name} (P {p})";
    detailsCaChosen: "{name}: A² = {ad}, P {p}.", "{name}: A² = {ad}, P {p}.";
    detailsCaOptimist: "The p-values are for one distribution chosen beforehand; passing after others failed is weaker evidence, so confirm the shape on new data or from the physics of the process.", "Los valores p son para una distribución elegida de antemano; pasar después de que otras fallaron es evidencia más débil, así que confirma la forma con datos nuevos o con la física del proceso.";
    detailsCaStable: "Stability: an {chart} chart with tests 1 (a point beyond 3σ) and 2 (9 in a row on one side); {beyond} points and {runs} runs flagged, {spread} on the chart of spread.", "Estabilidad: una gráfica {chart} con las pruebas 1 (un punto a más de 3σ) y 2 (9 seguidos de un lado); {beyond} puntos y {runs} corridas señalados, {spread} en la gráfica de la variación.";
    detailsCaAlarms: "A steady process sets off about 0.27% of the points by test 1, 0.4% by test 2 and up to 0.9% of the ranges, so the process is called unsteady only past 1, 3 and 2 of them and one more of each for every 50 points, or for a point more than 4.5σ from the mean; that calls under 1% of steady normal processes unsteady, and more (up to 6% to 10%) when the shape has heavier tails than the one used.", "Un proceso estable hace saltar cerca del 0.27% de los puntos con la prueba 1, del 0.4% con la prueba 2 y hasta el 0.9% de los rangos, así que el proceso se llama inestable solo si pasan de 1, 3 y 2, y uno más de cada uno por cada 50 puntos, o con un punto a más de 4.5σ de la media; eso llama inestables a menos del 1% de los procesos normales estables, y a más (hasta entre el 6% y el 10%) cuando la forma tiene colas más pesadas que la usada.";
    detailsCaScores: "Its limits assume normal values, so it is drawn on the normal scores Φ⁻¹(F(x)) of the distribution used.", "Sus límites suponen valores normales, así que se dibuja con los puntajes normales Φ⁻¹(F(x)) de la distribución usada.";
    detailsCaNormalSingle: "Normal capability: σ within from the average moving range, MR̄/1.12838 = {within}, σ overall = s = {overall}. Cp = (USL − LSL)/6σ and Cpk = min(USL − x̄, x̄ − LSL)/3σ on the first, Pp and Ppk on the second: Cpk = {cpk}, Ppk = {ppk}.", "Capacidad normal: σ dentro con el rango móvil promedio, R̄M/1.12838 = {within}, σ general = s = {overall}. Cp = (LSE − LIE)/6σ y Cpk = mín(LSE − x̄, x̄ − LIE)/3σ con la primera, Pp y Ppk con la segunda: Cpk = {cpk}, Ppk = {ppk}.";
    detailsCaNormalGroups: "Normal capability: σ within from the pooled standard deviation of the {k} subgroups over c₄ = {within}, σ overall = s = {overall}. Cp = (USL − LSL)/6σ and Cpk = min(USL − x̄, x̄ − LSL)/3σ on the first, Pp and Ppk on the second: Cpk = {cpk}, Ppk = {ppk}.", "Capacidad normal: σ dentro con la desviación estándar combinada de los {k} subgrupos entre c₄ = {within}, σ general = s = {overall}. Cp = (LSE − LIE)/6σ y Cpk = mín(LSE − x̄, x̄ − LIE)/3σ con la primera, Pp y Ppk con la segunda: Cpk = {cpk}, Ppk = {ppk}.";
    detailsCaIntervals: "The {level} intervals take chi-square for Cp and Pp and Bissell's (1990) normal approximation for Cpk and Ppk.", "Los intervalos de {level} usan chi-cuadrada para Cp y Pp y la aproximación normal de Bissell (1990) para Cpk y Ppk.";
    detailsCaJohnson: "Johnson's curve y = {function}, chosen among z from 0.25 to 1.25 by the smallest A². The transformed values have mean {mean} and s = {sd}.", "La curva de Johnson y = {function}, elegida entre z de 0.25 a 1.25 por la menor A². Los valores transformados tienen media {mean} y s = {sd}.";
    detailsCaJohnsonIn: "The limits are transformed by the same curve: Ppk = min(y(USL) − ȳ, ȳ − y(LSL))/3s = {ppk}, {ppm} PPM expected outside.", "Los límites se transforman con la misma curva: Ppk = mín(y(LSE) − ȳ, ȳ − y(LIE))/3s = {ppk}, {ppm} PPM esperadas fuera.";
    detailsCaJohnsonOut: "A limit lies beyond the curve's range, where it has no transform, so the indices take the percentile method with the values that ȳ − 3s, ȳ and ȳ + 3s come from: Ppk = {ppk}, {ppm} PPM expected outside.", "Un límite queda fuera del rango de la curva, donde no tiene transformado, así que los índices usan el método de percentiles con los valores de los que salen ȳ − 3s, ȳ y ȳ + 3s: Ppk = {ppk}, {ppm} PPM esperadas fuera.";
    detailsCaParameters: "Its parameters by maximum likelihood: {parameters}.", "Sus parámetros por máxima verosimilitud: {parameters}.";
    detailsCaLocation: "location {value}", "ubicación {value}";
    detailsCaShape: "shape {value}", "forma {value}";
    detailsCaScale: "scale {value}", "escala {value}";
    detailsCaThreshold: "threshold {value}", "umbral {value}";
}

/// Johnson's function of the chosen method's result.
pub fn johnson_of(result: &Value) -> Value {
    let mut best = result.clone();
    best["curve"] = result["curveId"].clone();
    johnson_function(&best)
}

fn count(value: &Value) -> usize {
    value.as_array().map_or(0, Vec::len)
}

/// What the chart says of the process: no signal, no more signals than a steady process sets off by
/// itself, signals that may be the shape's (the data's own percentiles are used and a chart of
/// single values supposes a bell), or a process that moved.
#[derive(PartialEq, Clone, Copy)]
enum Steady {
    Quiet,
    Luck,
    Shape,
    Moved,
}

/// The false alarms of a steady process, by simulation of 20,000 series of 25 to 200 values: some
/// signal in 19% of those of 25 values, 39% of 50, 66% of 100 and 90% of 200, but more than 1 point
/// past the limits, 3 in long runs or 2 ranges, and one more of each for every 50 points, or a
/// point 4.5σ out, in 0.3% to 0.9% of them.
/// Those are of the shape the scores suppose; steady values with heavier tails (Student's t on 3 to 5
/// degrees of freedom, say) set it off in 6% to 10%.
fn steadiness(value: &Value) -> Steady {
    let steady = &value["stability"];
    let (beyond, runs, spread) = (count(&steady["beyond"]), count(&steady["runs"]), count(&steady["spreadBeyond"]));
    if beyond + runs + spread == 0 {
        return Steady::Quiet;
    }
    let more = steady["points"].as_u64().unwrap_or(0) as usize / 50;
    if runs > 3 + more {
        return Steady::Moved;
    }
    let single = steady["chart"].as_str() == Some("i-mr");
    if single && value["kind"].as_str() == Some("nonparametric") {
        return Steady::Shape;
    }
    let at = |key: &str, i: usize| {
        let list = steady[key].as_array();
        list.and_then(|list| list.get(i).or(list.last())).and_then(Value::as_f64)
    };
    let far = (0..steady["values"].as_array().map_or(0, Vec::len)).any(|i| {
        let (Some(v), Some(center), Some(upper)) = (at("values", i), at("center", i), at("upper", i)) else { return false };
        (v - center).abs() > 1.5 * (upper - center)
    });
    if beyond > 1 + more || spread > 2 + more || far { Steady::Moved } else { Steady::Luck }
}

pub fn story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let (n, alpha, confidence) = (f(value, "n"), f(value, "alpha"), f(value, "confidence"));
    let (chosen, kind) = (value["chosen"].as_str().unwrap_or("normal"), value["kind"].as_str().unwrap_or("normal"));
    let result = &value["result"];
    let rounded = &value["rounded"];
    let none = Vec::new();
    let methods = value["methods"].as_array().unwrap_or(&none);
    let row = |id: &str| methods.iter().find(|method| method["id"].as_str() == Some(id));
    let used = row(chosen).unwrap_or(&Value::Null);
    let before = row("normal").map_or_else(|| p("plainChanceUnknown"), |normal| often(&normal["p"]));
    let chance = often(&used["p"]);
    let mut plain = vec![join(vec![what(value), m("plainCaHow", &[("n", num("count", n)), ("name", name)])])];
    plain.push(match kind {
        "normal" if rounded["passes"] == json!(true) => {
            let shown = often(&json!({ "value": rounded["p"], "bound": null }));
            m("plainCaRounded", &[("step", num("number", f(rounded, "step"))), ("chance", shown)])
        }
        "normal" => m("plainCaNormal", &[("chance", chance)]),
        "nonnormal" => {
            let curve =
                m("plainCaCurve", &[("before", before), ("curve", plain_name(chosen)), ("shape", shape(chosen)), ("chance", chance)]);
            let mut words = vec![curve];
            if starts(chosen) {
                words.push(p("plainDiStart"));
            }
            // A curve that passes only narrowly while a later one passes easily.
            let pv = |method: &Value| method["p"]["value"].as_f64().unwrap_or(0.0);
            let later = methods.iter().filter(|method| {
                !matches!(method["id"].as_str(), Some("normal" | "box-cox" | "johnson" | "nonparametric"))
                    && method["passes"] == json!(true)
                    && pv(method) >= 0.25
                    && method["ppk"].is_number()
            });
            let better = later.max_by(|a, b| pv(a).total_cmp(&pv(b)).then(f(b, "ad").total_cmp(&f(a, "ad"))));
            if let Some(better) = better.filter(|_| pv(used) < 0.1) {
                let id = better["id"].as_str().unwrap_or("normal");
                let numbers = [("curve", plain_name(id)), ("chance", often(&better["p"])), ("ppk", sig(f(better, "ppk")))];
                words.push(m("plainCaClose", &numbers));
                if starts(id) && !starts(chosen) {
                    words.push(p("plainDiStart"));
                }
            }
            if words.len() == 1 { words.swap_remove(0) } else { join(words) }
        }
        "nonparametric" => {
            let last = m("plainCaLast", &[("before", before)]);
            // Rounding adds about 0.045·n·(step/s)² to A²: from 7 on, a third or more.
            let step = f(rounded, "step");
            if n * (step / f(value, "sd")).powi(2) >= 7.0 {
                join(vec![last, m("plainCaFiner", &[("step", num("number", step))])])
            } else {
                last
            }
        }
        _ => m("plainCaFormula", &[("before", before), ("formula", name_of(chosen)), ("chance", chance)]),
    });
    let whole = if kind == "normal" { &result["overall"] } else { result };
    let (ppk, pp) = if kind == "normal" { (f(whole, "k"), f(whole, "spread")) } else { (f(whole, "ppk"), f(whole, "pp")) };
    let mut score = vec![m("cmPlainScore", &[("ppk", sig(ppk))]), verdict(ppk)];
    if kind != "nonparametric" {
        score.push(m("plainCaExpect", &[("ppm", sig(ppm(whole)))]));
    }
    score.push(observed(result, n));
    plain.push(join(score));
    let mut sure = Vec::new();
    let ends = &result["intervals"]["ppk"];
    if let (Some(lower), Some(upper)) = (ends[0].as_f64(), ends[1].as_f64()) {
        sure.push(m("plainCaRange", &[("n", num("count", n)), ("lower", sig(lower)), ("upper", sig(upper)), ("share", share(confidence))]));
    } else if kind == "nonparametric" {
        sure.push(m("plainCaBound", &[("ppm", sig(f(result, "bound") * 1e6)), ("share", share(confidence))]));
    }
    if n < 100.0 {
        sure.push(m("plainCaFew", &[("n", num("count", n))]));
    }
    if !sure.is_empty() {
        plain.push(join(sure));
    }
    let steady = &value["stability"];
    let (beyond, runs, spread) = (count(&steady["beyond"]), count(&steady["runs"]), count(&steady["spreadBeyond"]));
    let state = steadiness(value);
    let mut places = Vec::new();
    for (key, there) in [("plainCaPoints", beyond), ("plainCaRuns", runs), ("plainCaSpreads", spread)] {
        if there > 0 {
            places.push(p(key));
        }
    }
    match state {
        Steady::Quiet if !steady.is_object() => {}
        Steady::Quiet => plain.push(p("plainCaSteady")),
        Steady::Luck => plain.push(m("plainCaLuck", &[("places", list(places))])),
        Steady::Shape => plain.push(m("plainCaShaped", &[("places", list(places))])),
        Steady::Moved => plain.push(m("plainCaUnsteady", &[("places", list(places))])),
    }
    plain.push(if state == Steady::Moved { p("plainCaNextSteady") } else { next(ppk, pp) });

    let mut details = vec![m("detailsCaRule", &[("alpha", num("number", alpha))])];
    let mut choice = Vec::new();
    let passed: Vec<Value> = methods
        .iter()
        .take_while(|method| method["id"].as_str() != Some(chosen))
        .filter(|method| method["left"].is_null())
        .map(|method| {
            m("detailsCaChosenShort", &[("name", name_of(method["id"].as_str().unwrap_or("normal"))), ("p", equal(&method["p"]))])
        })
        .collect();
    if !passed.is_empty() {
        choice.push(m("detailsCaPassed", &[("names", list(passed))]));
    }
    if rounded.is_object() {
        let step = f(rounded, "step");
        choice.push(m(
            "detailsCaRounded",
            &[
                ("step", num("number", step)),
                ("steps", three(step / f(value, "sd"))),
                ("tabled", row("normal").map_or_else(|| p("plainChanceUnknown"), |normal| equal(&normal["p"]))),
                ("p", num("number", f(rounded, "p"))),
            ],
        ));
    }
    if kind != "nonparametric" && !(kind == "normal" && rounded.is_object()) {
        choice.push(m("detailsCaChosen", &[("name", name_of(chosen)), ("ad", three(f(used, "ad"))), ("p", equal(&used["p"]))]));
        if kind != "normal" {
            choice.push(p("detailsCaOptimist"));
        }
    }
    if !choice.is_empty() {
        details.push(join(choice));
    }
    if let Some(chart) = steady["chart"].as_str() {
        let mut words = vec![m(
            "detailsCaStable",
            &[
                ("chart", p(&format!("caChart_{}", chart.replace('-', "_")))),
                ("beyond", num("count", beyond as f64)),
                ("runs", num("count", runs as f64)),
                ("spread", num("count", spread as f64)),
            ],
        )];
        if steady["scores"] == json!(true) {
            words.push(p("detailsCaScores"));
        }
        words.push(p("detailsCaAlarms"));
        details.push(join(words));
    }
    match kind {
        "normal" => {
            let key = if result["individuals"] == json!(true) { "detailsCaNormalSingle" } else { "detailsCaNormalGroups" };
            details.push(m(
                key,
                &[
                    ("k", num("count", f(result, "subgroups"))),
                    ("within", sig(f(result, "sigmaWithin"))),
                    ("overall", sig(f(result, "sigmaOverall"))),
                    ("cpk", sig(f(&result["within"], "k"))),
                    ("ppk", sig(ppk)),
                ],
            ));
            details.push(m("detailsCaIntervals", &[("level", num("percent", confidence))]));
        }
        "box-cox" => details.extend(box_cox(meta, result).1),
        "nonparametric" => details.extend(nonparametric(meta, result).1),
        "johnson" => {
            details.push(m(
                "detailsCaJohnson",
                &[("function", johnson_of(result)), ("mean", sig(f(result, "mean"))), ("sd", sig(f(result, "sd")))],
            ));
            let key = if result["covered"] == json!(true) { "detailsCaJohnsonIn" } else { "detailsCaJohnsonOut" };
            details.push(m(key, &[("ppk", sig(ppk)), ("ppm", sig(ppm(result)))]));
        }
        _ => {
            let mut parameters = Vec::new();
            for (key, from) in [
                ("detailsCaLocation", "location"),
                ("detailsCaShape", "shape"),
                ("detailsCaScale", "scale"),
                ("detailsCaThreshold", "threshold"),
            ] {
                if let Some(v) = result["parameters"][from].as_f64() {
                    parameters.push(m(key, &[("value", sig(v))]));
                }
            }
            details.push(m("detailsCaParameters", &[("parameters", list(parameters))]));
            let pct = |i: usize| sig(result["percentiles"][i].as_f64().unwrap_or(f64::NAN));
            details.push(m("detailsCmPercentile", &[("p1", pct(0)), ("p2", pct(1)), ("p3", pct(2)), ("ppk", sig(ppk))]));
            details.push(m(
                "detailsCmZ",
                &[
                    ("zk", sig(f(result, "zk"))),
                    ("zbench", sig(f(result, "zbench"))),
                    ("ppm", sig(ppm(result))),
                    ("observed", sig((f(result, "observedBelow") + f(result, "observedAbove")) / n * 1e6)),
                ],
            ));
        }
    }
    details.push(p("detailsCmMinimum"));
    (plain, details)
}

pub fn readings(value: &Value) -> Vec<Value> {
    let (chosen, kind) = (value["chosen"].as_str().unwrap_or("normal"), value["kind"].as_str().unwrap_or("normal"));
    let none = Vec::new();
    let used = value["methods"].as_array().unwrap_or(&none).iter().find(|method| method["id"].as_str() == Some(chosen));
    let rounded = &value["rounded"];
    let mut readings = vec![match used {
        Some(used) if kind == "normal" && rounded["passes"] == json!(true) => m(
            "caReadRounded",
            &[("step", num("number", f(rounded, "step"))), ("ad", three(f(used, "ad"))), ("p", num("number", f(rounded, "p")))],
        ),
        Some(used) if kind != "nonparametric" => {
            m("caReadMethod", &[("name", name_of(chosen)), ("ad", three(f(used, "ad"))), ("p", equal(&used["p"]))])
        }
        _ => m("caReadLast", &[("alpha", num("number", f(value, "alpha")))]),
    }];
    if let Some(used) = used {
        let key = if kind == "nonparametric" { "caReadPpkSeen" } else { "caReadPpk" };
        readings.push(m(key, &[("ppk", sig(f(used, "ppk"))), ("ppm", sig(ppm(used)))]));
    }
    let steady = &value["stability"];
    if steady.is_object() {
        // A point flagged twice, by its place and its range, counts once.
        let mut flagged: Vec<u64> = ["beyond", "runs", "spreadBeyond"]
            .iter()
            .filter_map(|key| steady[*key].as_array())
            .flatten()
            .filter_map(Value::as_u64)
            .collect();
        flagged.sort_unstable();
        flagged.dedup();
        let numbers = [("count", num("count", flagged.len() as f64)), ("points", num("count", f(steady, "points")))];
        readings.push(match steadiness(value) {
            Steady::Quiet => p("caReadSteady"),
            Steady::Luck => m("caReadLuck", &numbers),
            Steady::Shape => m("caReadShape", &numbers),
            Steady::Moved => p("caReadUnsteady"),
        });
    }
    readings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_a_charts_false_alarms_from_a_process_that_moved() {
        let judged = |kind: &str, chart: &str, points: usize, signals: [usize; 3], last: f64| {
            let list = |count: usize| (0..count).collect::<Vec<usize>>();
            let mut values = vec![0.0; points];
            values[points - 1] = last;
            steadiness(&json!({ "kind": kind, "stability": {
                "chart": chart, "points": points, "values": values, "center": [0.0], "lower": [-3.0], "upper": [3.0],
                "beyond": list(signals[0]), "runs": list(signals[1]), "spreadBeyond": list(signals[2]),
            } }))
        };
        assert!(judged("normal", "i-mr", 40, [0, 0, 0], 0.0) == Steady::Quiet);
        assert!(judged("normal", "i-mr", 40, [1, 3, 2], 3.2) == Steady::Luck);
        assert!(judged("normal", "i-mr", 40, [1, 0, 0], 4.6) == Steady::Moved);
        assert!(judged("normal", "i-mr", 40, [2, 0, 0], 3.2) == Steady::Moved);
        assert!(judged("nonnormal", "i-mr", 100, [3, 5, 4], 3.2) == Steady::Luck);
        assert!(judged("nonnormal", "i-mr", 100, [0, 6, 0], 0.0) == Steady::Moved);
        assert!(judged("nonnormal", "i-mr", 100, [0, 0, 5], 0.0) == Steady::Moved);
        // The data's own percentiles: a chart of single values supposes the bell they do not make.
        assert!(judged("nonparametric", "i-mr", 40, [5, 0, 9], 9.0) == Steady::Shape);
        assert!(judged("nonparametric", "i-mr", 40, [5, 4, 9], 9.0) == Steady::Moved);
        assert!(judged("nonparametric", "xbar-r", 40, [5, 0, 0], 3.2) == Steady::Moved);
        // No chart at all.
        assert!(steadiness(&json!({ "kind": "normal", "stability": null })) == Steady::Quiet);
    }
}
