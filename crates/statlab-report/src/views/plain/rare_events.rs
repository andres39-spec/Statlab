//! In plain words and The details for the G and T charts of rare events (P8c), with the words of
//! their tables, charts and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // Tables and charts.
    reSummary: "Summary", "Resumen";
    reSettings: "The chart", "La gráfica";
    reItem: "Item", "Concepto";
    reValue: "Value", "Valor";
    reMeanGap: "Mean gap in the baseline", "Brecha media en la base";
    reMeanTime: "Mean time between events in the baseline", "Tiempo medio entre eventos en la base";
    reChance: "Chance of an event per opportunity p̂", "Probabilidad de un evento por oportunidad p̂";
    reChanceGiven: "Chance of an event per opportunity p (given)", "Probabilidad de un evento por oportunidad p (dada)";
    rePerThousand: "Events per 1,000 opportunities", "Eventos por cada 1,000 oportunidades";
    reTheta: "Mean time between events θ̂", "Tiempo medio entre eventos θ̂";
    reThetaGiven: "Mean time between events θ (given)", "Tiempo medio entre eventos θ (dado)";
    rePerThousandTime: "Events per 1,000 units of time", "Eventos por cada 1,000 unidades de tiempo";
    reShape: "Weibull shape β", "Forma de Weibull β";
    reShapeGiven: "Weibull shape β (given)", "Forma de Weibull β (dada)";
    reScale: "Weibull scale η", "Escala de Weibull η";
    reScaleGiven: "Weibull scale η (given)", "Escala de Weibull η (dada)";
    reLcl: "Lower control limit", "Límite de control inferior";
    reCenter: "Center line (median)", "Línea central (mediana)";
    reUcl: "Upper control limit", "Límite de control superior";
    reDistribution: "Distribution", "Distribución";
    reDistGeometric: "Geometric", "Geométrica";
    reDistExponential: "Exponential", "Exponencial";
    reDistWeibull: "Weibull", "Weibull";
    rePlotted: "Points charted", "Puntos graficados";
    reBaseline: "Points in the baseline", "Puntos en la base";
    reTail: "Each tail beyond the limits", "Cada cola más allá de los límites";
    rePoints: "Points", "Puntos";
    reEvent: "Event", "Evento";
    reGap: "Opportunities since the last event", "Oportunidades desde el último evento";
    reTime: "Time since the last event", "Tiempo desde el último evento";
    reTests: "Tests failed", "Pruebas fallidas";
    reGChart: "G chart of {name}", "Gráfica G de {name}";
    reTChart: "T chart of {name}", "Gráfica T de {name}";
    reKey: "Points past the limits or failing a test are red; the center line is the median.", "Los puntos fuera de los límites o que fallan una prueba están en rojo; la línea central es la mediana.";
    reUclLine: "UCL", "LSC";
    reMedianLine: "Median", "Mediana";
    reLclLine: "LCL", "LIC";
    glossaryReGap: "the number of opportunities, such as parts made or procedures done, between one rare event and the next; the G chart's limits come from the geometric distribution of these counts.", "el número de oportunidades, como piezas hechas o procedimientos realizados, entre un evento raro y el siguiente; los límites de la gráfica G salen de la distribución geométrica de estos conteos.";
    glossaryReTime: "the time between one rare event and the next; the T chart's limits come from the exponential or Weibull distribution of these times.", "el tiempo entre un evento raro y el siguiente; los límites de la gráfica T salen de la distribución exponencial o de Weibull de estos tiempos.";
    // Readings.
    reReadNone: "No point is past the limits or fails a test.", "Ningún punto está fuera de los límites ni falla una prueba.";
    reReadTest: "Test {test} fails at {list}.", "La prueba {test} falla en {list}.";
    reListMore: "{list} and {more} more", "{list} y {more} más";
    // In plain words.
    plainReG: "This control chart follows {name}, the number of chances for a rare event, such as parts made or procedures done, between one event and the next, in the order the events happened.", "Esta gráfica de control sigue {name}, el número de oportunidades para un evento raro, como piezas hechas o procedimientos realizados, entre un evento y el siguiente, en el orden en que ocurrieron los eventos.";
    plainReT: "This control chart follows {name}, the time between one rare event and the next, in the order the events happened.", "Esta gráfica de control sigue {name}, el tiempo entre un evento raro y el siguiente, en el orden en que ocurrieron los eventos.";
    plainReGRate: "Over the {base} gaps that set the lines, about {mean} chances passed between events, about {per} events for every 1,000 chances.", "En las {base} brechas que fijan las líneas pasaron cerca de {mean} oportunidades entre eventos, unos {per} eventos por cada 1,000 oportunidades.";
    plainReGRateGiven: "You gave the chance of an event at each opportunity, {chance}, about {per} events for every 1,000 chances.", "Diste la probabilidad de un evento en cada oportunidad, {chance}, unos {per} eventos por cada 1,000 oportunidades.";
    plainReTRate: "Over the {base} times that set the lines, events came on average every {mean}, about {per} events for every 1,000 units of time.", "En los {base} tiempos que fijan las líneas, los eventos llegaron en promedio cada {mean}, unos {per} eventos por cada 1,000 unidades de tiempo.";
    plainReTGiven: "You gave the average time between events, {mean}, about {per} events for every 1,000 units of time.", "Diste el tiempo promedio entre eventos, {mean}, unos {per} eventos por cada 1,000 unidades de tiempo.";
    plainReWeibull: "The lines come from a curve fitted to the times that lets events bunch together or spread out evenly rather than come purely at random.", "Las líneas salen de una curva ajustada a los tiempos que deja que los eventos se amontonen o se repartan parejo en vez de llegar puramente al azar.";
    plainReWeibullGiven: "The lines come from the curve you gave for the times, which lets events bunch together or spread out evenly rather than come purely at random.", "Las líneas salen de la curva que diste para los tiempos, que deja que los eventos se amontonen o se repartan parejo en vez de llegar puramente al azar.";
    plainReLines: "The center line, {center}, is the middle gap, so half the gaps should be shorter and half longer, and the control limits, the edges of ordinary, expected variation, are {lower} and {upper}.", "La línea central, {center}, es la brecha del medio, así que la mitad de las brechas debería ser más corta y la mitad más larga, y los límites de control, las orillas de la variación ordinaria y esperada, son {lower} y {upper}.";
    plainReDirection: "On this chart short gaps are bad news, since they mean events came more often, and long gaps are good news.", "En esta gráfica las brechas cortas son malas noticias, porque significan que los eventos llegaron más seguido, y las brechas largas son buenas noticias.";
    plainReNone: "No gap passes the limits and no long run sits on one side of the middle: the events show no sign of coming more or less often than before.", "Ninguna brecha pasa los límites y ninguna racha larga queda de un lado del medio: los eventos no muestran señal de llegar más o menos seguido que antes.";
    plainReHigh: "{count} gaps pass the upper limit, at {list}: events became rarer there, a sign that something improved.", "{count} brechas pasan el límite superior, en {list}: los eventos se volvieron más raros ahí, señal de que algo mejoró.";
    plainReHighOne: "One gap passes the upper limit, at {list}: events became rarer there, a sign that something improved.", "Una brecha pasa el límite superior, en {list}: los eventos se volvieron más raros ahí, señal de que algo mejoró.";
    plainReLow: "{count} gaps fall below the lower limit, at {list}: events came far sooner than before, a sign that something got worse.", "{count} brechas caen bajo el límite inferior, en {list}: los eventos llegaron mucho antes que antes, señal de que algo empeoró.";
    plainReLowOne: "One gap falls below the lower limit, at {list}: an event came far sooner than before, a sign that something got worse.", "Una brecha cae bajo el límite inferior, en {list}: un evento llegó mucho antes que antes, señal de que algo empeoró.";
    plainReRunBelow: "{run} gaps in a row shorter than the middle one end at {list}: events have become more frequent, which the old pace would seldom give by luck alone.", "{run} brechas seguidas más cortas que la del medio terminan en {list}: los eventos se volvieron más frecuentes, algo que el ritmo anterior rara vez daría por azar.";
    plainReRunAbove: "{run} gaps in a row longer than the middle one end at {list}: events have become rarer, which the old pace would seldom give by luck alone.", "{run} brechas seguidas más largas que la del medio terminan en {list}: los eventos se volvieron más raros, algo que el ritmo anterior rara vez daría por azar.";
    plainReNextQuiet: "Next: add each new gap as the next event happens, and watch the gap still open since the last event: once it passes {upper}, it is already beyond the upper limit.", "Siguiente paso: agrega cada brecha nueva cuando ocurra el siguiente evento, y vigila la brecha abierta desde el último evento: en cuanto pase de {upper}, ya está más allá del límite superior.";
    plainReNextWorse: "Next: find what changed around those events, such as a new material, method, machine or person, fix it, and keep charting.", "Siguiente paso: busca qué cambió alrededor de esos eventos, como un material, método, máquina o persona nuevos, corrígelo y sigue con la gráfica.";
    plainReNextBetter: "Next: find what changed and make it part of the routine, then work out new lines once enough events have happened under the new conditions.", "Siguiente paso: busca qué cambió y hazlo parte de la rutina, y luego calcula líneas nuevas cuando hayan ocurrido suficientes eventos en las condiciones nuevas.";
    // The details.
    detailsReG: "G chart: the opportunities between events follow a geometric distribution with p̂ = 1/(ḡ + 1) = {p}, ḡ = {mean} over {base} gaps; the limits are its continuous quantiles q(P) = ln(1 − P)/ln(1 − p̂) − 1 at P = a, 0.5 and 1 − a, a = Φ(−{k}) = {tail}: LCL {lower} (at least 0), center line (median) {center}, UCL {upper} (Benneyan, \"Number-between g-type statistical quality control charts\", Health Care Management Science 4, 2001).", "Gráfica G: las oportunidades entre eventos siguen una distribución geométrica con p̂ = 1/(ḡ + 1) = {p}, ḡ = {mean} en {base} brechas; los límites son sus cuantiles continuos q(P) = ln(1 − P)/ln(1 − p̂) − 1 en P = a, 0.5 y 1 − a, a = Φ(−{k}) = {tail}: LIC {lower} (al menos 0), línea central (mediana) {center}, LSC {upper} (Benneyan, \"Number-between g-type statistical quality control charts\", Health Care Management Science 4, 2001).";
    detailsReGGiven: "G chart: the opportunities between events follow a geometric distribution with the given p = {p}; the limits are its continuous quantiles q(P) = ln(1 − P)/ln(1 − p) − 1 at P = a, 0.5 and 1 − a, a = Φ(−{k}) = {tail}: LCL {lower} (at least 0), center line (median) {center}, UCL {upper} (Benneyan, 2001). The data's mean gap is {mean}.", "Gráfica G: las oportunidades entre eventos siguen una distribución geométrica con la p = {p} dada; los límites son sus cuantiles continuos q(P) = ln(1 − P)/ln(1 − p) − 1 en P = a, 0.5 y 1 − a, a = Φ(−{k}) = {tail}: LIC {lower} (al menos 0), línea central (mediana) {center}, LSC {upper} (Benneyan, 2001). La brecha media de los datos es {mean}.";
    detailsReExp: "T chart: the times follow an exponential distribution with mean θ = {scale}{source}; q(P) = −θ·ln(1 − P) at P = a, 0.5 and 1 − a, a = Φ(−{k}) = {tail}: LCL {lower}, center line (median) {center}, UCL {upper}.", "Gráfica T: los tiempos siguen una distribución exponencial con media θ = {scale}{source}; q(P) = −θ·ln(1 − P) en P = a, 0.5 y 1 − a, a = Φ(−{k}) = {tail}: LIC {lower}, línea central (mediana) {center}, LSC {upper}.";
    detailsReWeibull: "T chart: the times follow a Weibull distribution with shape β = {shape} and scale η = {scale}{source}; q(P) = η·(−ln(1 − P))^(1/β) at P = a, 0.5 and 1 − a, a = Φ(−{k}) = {tail}: LCL {lower}, center line (median) {center}, UCL {upper}. A shape below 1 means events bunch together, above 1 that they come more evenly than at random, and 1 is the exponential.", "Gráfica T: los tiempos siguen una distribución de Weibull con forma β = {shape} y escala η = {scale}{source}; q(P) = η·(−ln(1 − P))^(1/β) en P = a, 0.5 y 1 − a, a = Φ(−{k}) = {tail}: LIC {lower}, línea central (mediana) {center}, LSC {upper}. Una forma menor que 1 significa que los eventos se amontonan, mayor que 1 que llegan más parejos que al azar, y 1 es la exponencial.";
    detailsReFromData: ", the mean of {base} times", ", la media de {base} tiempos";
    detailsReFitted: ", by maximum likelihood on {base} times", ", por máxima verosimilitud en {base} tiempos";
    detailsReGivenSource: " (given)", " (dados)";
    detailsReTests: "Test 1 flags a point past either limit and test 2 a run of {run} points on one side of the median; the other tests assume a symmetric distribution and do not apply. {count} of {points} points fail a test.", "La prueba 1 marca un punto fuera de cualquiera de los límites y la prueba 2 una racha de {run} puntos de un lado de la mediana; las demás pruebas suponen una distribución simétrica y no aplican. {count} de {points} puntos fallan una prueba.";
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

fn label(meta: &Value, i: usize) -> String {
    meta["labels"].get(i).and_then(Value::as_str).map_or_else(|| (i + 1).to_string(), str::to_owned)
}

/// The points' labels as a list, the first ten and how many more.
fn list_of(meta: &Value, points: &[usize]) -> Value {
    let names: Vec<String> = points.iter().take(10).map(|&i| label(meta, i)).collect();
    if points.len() > 10 {
        m("reListMore", &[("list", json!(names.join(", "))), ("more", num("count", (points.len() - 10) as f64))])
    } else {
        json!(names.join(", "))
    }
}

fn test_points(value: &Value, test: u64) -> Vec<usize> {
    value["tests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["test"].as_u64() == Some(test))
        .flat_map(|t| indices(&t["points"]))
        .collect()
}

/// The readings: the points failing each test.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for t in value["tests"].as_array().into_iter().flatten() {
        let points = indices(&t["points"]);
        if !points.is_empty() {
            out.push(m("reReadTest", &[("test", num("count", t["test"].as_f64().unwrap_or(0.0))), ("list", list_of(meta, &points))]));
        }
    }
    if out.is_empty() {
        out.push(p("reReadNone"));
    }
    out
}

pub fn rare_event_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let g = meta["chart"] == json!("g");
    let name = meta["name"].clone();
    let f = |key: &str| value[key].as_f64().unwrap_or(f64::NAN);
    // As the summary table shows them, so a chance of 0.0025 keeps its digits on whole-number data.
    let stat = |x: f64| num("sig6", x);
    let data = |x: f64| num("sig6", x);
    let count = |n: usize| num("count", n as f64);
    let given = value["given"] == json!(true);
    let base = value["baseline"].as_u64().unwrap_or(0) as usize;
    let (lower, center, upper) = (f("lower"), f("center"), f("upper"));
    let values: Vec<Option<f64>> = value["values"].as_array().map(|a| a.iter().map(Value::as_f64).collect()).unwrap_or_default();
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let weibull = value["distribution"] == json!("weibull");

    // What the chart follows and the pace the lines come from.
    let mut intro = vec![m(if g { "plainReG" } else { "plainReT" }, &[("name", name.clone())])];
    if g {
        let chance = f("p");
        intro.push(if given {
            m("plainReGRateGiven", &[("chance", stat(chance)), ("per", stat(chance * 1000.0))])
        } else {
            m("plainReGRate", &[("base", count(base)), ("mean", stat(f("mean"))), ("per", stat(chance * 1000.0))])
        });
    } else if weibull {
        intro.push(m("plainReTRate", &[("base", count(base)), ("mean", stat(f("mean"))), ("per", stat(1000.0 / f("mean")))]));
        intro.push(p(if given { "plainReWeibullGiven" } else { "plainReWeibull" }));
    } else {
        let theta = f("scale");
        intro.push(if given {
            m("plainReTGiven", &[("mean", stat(theta)), ("per", stat(1000.0 / theta))])
        } else {
            m("plainReTRate", &[("base", count(base)), ("mean", stat(theta)), ("per", stat(1000.0 / theta))])
        });
    }
    plain.push(join(intro));
    plain.push(join(vec![
        m("plainReLines", &[("center", data(center)), ("lower", data(lower)), ("upper", data(upper))]),
        p("plainReDirection"),
    ]));

    // The signals: past the limits (test 1) and runs on one side (test 2).
    let beyond = test_points(value, 1);
    let high: Vec<usize> = beyond.iter().copied().filter(|&i| values.get(i).copied().flatten().is_some_and(|v| v > upper)).collect();
    let low: Vec<usize> = beyond.iter().copied().filter(|&i| values.get(i).copied().flatten().is_some_and(|v| v < lower)).collect();
    let runs = test_points(value, 2);
    let below: Vec<usize> = runs.iter().copied().filter(|&i| values.get(i).copied().flatten().is_some_and(|v| v < center)).collect();
    let above: Vec<usize> = runs.iter().copied().filter(|&i| values.get(i).copied().flatten().is_some_and(|v| v > center)).collect();
    let run = num("count", meta["run"].as_f64().unwrap_or(9.0));
    let mut signals = Vec::new();
    if !high.is_empty() {
        signals.push(if high.len() == 1 {
            m("plainReHighOne", &[("list", list_of(meta, &high))])
        } else {
            m("plainReHigh", &[("count", count(high.len())), ("list", list_of(meta, &high))])
        });
    }
    if !low.is_empty() {
        signals.push(if low.len() == 1 {
            m("plainReLowOne", &[("list", list_of(meta, &low))])
        } else {
            m("plainReLow", &[("count", count(low.len())), ("list", list_of(meta, &low))])
        });
    }
    if !below.is_empty() {
        signals.push(m("plainReRunBelow", &[("run", run.clone()), ("list", list_of(meta, &below))]));
    }
    if !above.is_empty() {
        signals.push(m("plainReRunAbove", &[("run", run.clone()), ("list", list_of(meta, &above))]));
    }
    let worse = !low.is_empty() || !below.is_empty();
    if signals.is_empty() {
        plain.push(join(vec![p("plainReNone"), m("plainReNextQuiet", &[("upper", data(upper))])]));
    } else {
        signals.push(p(if worse { "plainReNextWorse" } else { "plainReNextBetter" }));
        plain.push(join(signals));
    }

    // The details.
    let k_value = num("number", -statlab_core::pymath::normal_inv_cdf(f("tail")));
    let tail = num("sig4", f("tail"));
    let source = |key: &str| if given { p("detailsReGivenSource") } else { m(key, &[("base", count(base))]) };
    details.push(if g {
        m(
            if given { "detailsReGGiven" } else { "detailsReG" },
            &[
                ("p", stat(f("p"))),
                ("mean", stat(f("mean"))),
                ("base", count(base)),
                ("k", k_value),
                ("tail", tail),
                ("lower", stat(lower)),
                ("center", stat(center)),
                ("upper", stat(upper)),
            ],
        )
    } else if weibull {
        m(
            "detailsReWeibull",
            &[
                ("shape", stat(f("shape"))),
                ("scale", stat(f("scale"))),
                ("source", source("detailsReFitted")),
                ("k", k_value),
                ("tail", tail),
                ("lower", stat(lower)),
                ("center", stat(center)),
                ("upper", stat(upper)),
            ],
        )
    } else {
        m(
            "detailsReExp",
            &[
                ("scale", stat(f("scale"))),
                ("source", source("detailsReFromData")),
                ("k", k_value),
                ("tail", tail),
                ("lower", stat(lower)),
                ("center", stat(center)),
                ("upper", stat(upper)),
            ],
        )
    });
    let mut flagged: Vec<usize> = beyond.iter().chain(runs.iter()).copied().collect();
    flagged.sort_unstable();
    flagged.dedup();
    details.push(m(
        "detailsReTests",
        &[("run", run), ("count", count(flagged.len())), ("points", count(value["observed"].as_u64().unwrap_or(0) as usize))],
    ));
    (plain, details)
}
