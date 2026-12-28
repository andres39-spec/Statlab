//! In plain words and The details for the control charts and the run chart.

use serde_json::Value;

use super::{chance, join, list, m, p};
use crate::i18n::Lang;
use crate::views::control_chart::{Family, decimals_for, failures_by_point, family_of, panel_name, span_of};
use crate::views::descriptive::statistic;
use crate::views::results::{ControlChartResult, RunChartResult};
use crate::views::test_result::render;
use crate::views::{Say, tick};
use statlab_data::js;
use statlab_data::regional::Regional;

words! {
    plainCcWhat: "A control chart plots values in the order they were taken and asks whether the process is steady: whether its ups and downs are only the ordinary variation every process has, or whether something special happened. It draws a center line at their average and two control limits, the edges of what ordinary, expected variation reaches.", "Una gráfica de control grafica los valores en el orden en que se tomaron y pregunta si el proceso está estable: si sus subidas y bajadas son solo la variación ordinaria que tiene todo proceso, o si pasó algo especial. Dibuja una línea central en su promedio y dos límites de control, las orillas hasta donde llega la variación ordinaria y esperada.";
    plainCcPanel: "{name}, {panel}: {n} points around a center line at {center}, with control limits from {lcl} to {ucl}.", "{name}, {panel}: {n} puntos alrededor de una línea central en {center}, con límites de control de {lcl} a {ucl}.";
    plainCcPanelUpper: "{name}, {panel}: {n} points around a center line at {center}, with an upper control limit at {ucl}.", "{name}, {panel}: {n} puntos alrededor de una línea central en {center}, con un límite de control superior en {ucl}.";
    plainCcPanelVarying: "{name}, {panel}: {n} points around a center line at {center}; the limits move with each point's sample size.", "{name}, {panel}: {n} puntos alrededor de una línea central en {center}; los límites se mueven con el tamaño de muestra de cada punto.";
    plainCcSpread: "This panel tracks how much the values vary within each sample, so a point above its upper limit means the process was suddenly less consistent.", "Este panel sigue cuánto varían los valores dentro de cada muestra, así que un punto por encima de su límite superior quiere decir que el proceso de pronto fue menos parejo.";
    plainCcSpreadMr: "This panel tracks the jump from each value to the next, so a point above its upper limit means a sudden jump.", "Este panel sigue el salto de cada valor al siguiente, así que un punto por encima de su límite superior quiere decir un salto repentino.";
    plainCcSteady: "No point breaks a rule for special causes, the patterns that ordinary variation rarely makes (a point beyond a limit, a long run on one side of the center, a steady climb): the process looks steady, so as long as nothing changes, its next points should look like these.", "Ningún punto rompe una regla de causas especiales, los patrones que la variación ordinaria casi nunca da (un punto fuera de un límite, una racha larga de un lado del centro, una subida constante): el proceso se ve estable, así que mientras nada cambie, sus siguientes puntos deberían parecerse a estos.";
    plainCcSignalOne: "One point breaks a rule for special causes, the patterns that ordinary variation rarely makes (a point beyond a limit, a long run on one side of the center, a steady climb): {list}. Something special likely happened there.", "Un punto rompe una regla de causas especiales, los patrones que la variación ordinaria casi nunca da (un punto fuera de un límite, una racha larga de un lado del centro, una subida constante): {list}. Lo más probable es que ahí haya pasado algo especial.";
    plainCcSignal: "{count} points break a rule for special causes, the patterns that ordinary variation rarely makes (a point beyond a limit, a long run on one side of the center, a steady climb): {list}. Something special likely happened there.", "{count} puntos rompen una regla de causas especiales, los patrones que la variación ordinaria casi nunca da (un punto fuera de un límite, una racha larga de un lado del centro, una subida constante): {list}. Lo más probable es que ahí haya pasado algo especial.";
    plainCcFailAt: "point {at} ({rules})", "el punto {at} ({rules})";
    plainCcRule1: "beyond a limit", "fuera de un límite";
    plainCcRule2: "a long run on one side", "una racha larga de un lado";
    plainCcRule3: "a steady climb or fall", "una subida o bajada constante";
    plainCcRule4: "a zigzag", "un zigzag";
    plainCcRule5: "near a limit twice in three", "cerca de un límite dos de tres veces";
    plainCcRule6: "off center four times in five", "lejos del centro cuatro de cinco veces";
    plainCcRule7: "a long run hugging the center", "una racha larga pegada al centro";
    plainCcRule8: "a long run avoiding the center", "una racha larga lejos del centro";
    plainCcMore: "{list} and {count} more", "{list} y {count} más";
    plainCcNoTests: "No rules for special causes were checked, so only the limits themselves tell whether a point is unusual.", "No se revisaron reglas de causas especiales, así que solo los límites dicen si un punto es raro.";
    plainCcStages: "The chart is split into {count} stages, each with its own center line and limits, so a change in the process shows as a step from one stage to the next.", "La gráfica se divide en {count} etapas, cada una con su propia línea central y sus límites, así que un cambio en el proceso se ve como un escalón de una etapa a la siguiente.";
    plainCcKnown: "The center line or the limits come from values you gave, not from these data, so the chart asks whether the process still runs as it used to.", "La línea central o los límites vienen de valores que diste, no de estos datos, así que la gráfica pregunta si el proceso sigue trabajando como antes.";
    plainCcNextSteady: "Next: steady is not the same as good. The limits come from the process itself, not from the customer, so a steady process can still make parts outside the specification; capability analysis says whether it fits inside the spec.", "Siguiente paso: estable no es lo mismo que bueno. Los límites salen del proceso mismo, no del cliente, así que un proceso estable todavía puede hacer piezas fuera de la especificación; el análisis de capacidad dice si cabe dentro de la especificación.";
    plainCcNextSignal: "Next: find out what changed at those points (a new batch, another operator, a worn tool, a setting) and remove the cause. Then work out the limits again from a stretch where the process ran steadily; until then, any judgment of how well it fits inside the spec would mislead.", "Siguiente paso: averigua qué cambió en esos puntos (un lote nuevo, otro operador, una herramienta gastada, un ajuste) y quita la causa. Después vuelve a calcular los límites con un tramo en que el proceso trabajó estable; mientras tanto, cualquier juicio de qué tan bien cabe dentro de la especificación engañaría.";
    plainCcStageName: "{name} in its last stage, {stage}", "{name} en su última etapa, {stage}";
    plainCcFew: "The limits rest on only {count} points, so they are rough: about 20 to 25 points give limits worth trusting, so treat these as a first look and work them out again once more points are in.", "Los límites se apoyan en solo {count} puntos, así que son aproximados: unos 20 a 25 puntos dan límites confiables, así que tómalos como un primer vistazo y vuelve a calcularlos cuando haya más puntos.";
    plainCcEmpty: "{name} has no points to chart.", "{name} no tiene puntos que graficar.";
    detailsCcSubgroups: "The limits are center ± 3σ/√n, with σ, the within-subgroup standard deviation, estimated by {method}; the range and standard deviation charts take their limits from d2 and d3, or c4, for each subgroup size (Montgomery, Introduction to Statistical Quality Control, ch. 6).", "Los límites son centro ± 3σ/√n, con σ, la desviación estándar dentro de los subgrupos, estimada por {method}; las gráficas de rango y de desviación estándar toman sus límites de d2 y d3, o c4, para cada tamaño de subgrupo (Montgomery, Introduction to Statistical Quality Control, cap. 6).";
    detailsCcIndividuals: "The limits are center ± 3σ, with σ estimated by the average moving range of length 2 over d2 = 1.128, and the moving range chart's upper limit D4·MR̄ = 3.267·MR̄ (Montgomery, ch. 6).", "Los límites son centro ± 3σ, con σ estimada por el rango móvil promedio de longitud 2 entre d2 = 1.128, y el límite superior de la gráfica de rangos móviles D4·RM̄ = 3.267·RM̄ (Montgomery, cap. 6).";
    detailsCcIndividualsGiven: "The limits are center ± 3σ, with σ the value you gave, and the moving range chart's center d2·σ = 1.128·σ and upper limit D2·σ = 3.686·σ (Montgomery, ch. 6).", "Los límites son centro ± 3σ, con σ el valor que diste, y la línea central de la gráfica de rangos móviles d2·σ = 1.128·σ y su límite superior D2·σ = 3.686·σ (Montgomery, cap. 6).";
    detailsCcP: "The limits are p̄ ± 3√(p̄(1 − p̄)/n) for each sample size n, cut at 0 and 1 (Montgomery, ch. 7).", "Los límites son p̄ ± 3√(p̄(1 − p̄)/n) para cada tamaño de muestra n, recortados en 0 y 1 (Montgomery, cap. 7).";
    detailsCcNp: "The limits are np̄ ± 3√(np̄(1 − p̄)), cut at 0 (Montgomery, ch. 7).", "Los límites son np̄ ± 3√(np̄(1 − p̄)), recortados en 0 (Montgomery, cap. 7).";
    detailsCcC: "The limits are c̄ ± 3√c̄, cut at 0 (Montgomery, ch. 7).", "Los límites son c̄ ± 3√c̄, recortados en 0 (Montgomery, cap. 7).";
    detailsCcU: "The limits are ū ± 3√(ū/n) for each sample size n, cut at 0 (Montgomery, ch. 7).", "Los límites son ū ± 3√(ū/n) para cada tamaño de muestra n, recortados en 0 (Montgomery, cap. 7).";
    detailsCcTests: "The tests for special causes, by the common defaults: 1, one point beyond 3σ; 2, nine in a row on one side of the center; 3, six rises or six falls in a row (seven points); 4, fourteen alternating steps (fifteen points); 5, two of three beyond 2σ on one side; 6, four of five beyond 1σ on one side; 7, fifteen in a row within 1σ; 8, eight in a row beyond 1σ on either side. Checked here: {tests}.", "Las pruebas de causas especiales, con los valores por omisión comunes: 1, un punto más allá de 3σ; 2, nueve seguidos de un lado del centro; 3, seis subidas o seis bajadas seguidas (siete puntos); 4, catorce pasos alternando (quince puntos); 5, dos de tres más allá de 2σ de un lado; 6, cuatro de cinco más allá de 1σ de un lado; 7, quince seguidos dentro de 1σ; 8, ocho seguidos más allá de 1σ de cualquier lado. Revisadas aquí: {tests}.";
    detailsCcMethodRbar: "R̄/d2, the average range", "R̄/d2, el rango promedio";
    detailsCcMethodSbar: "S̄/c4, the average standard deviation", "S̄/c4, la desviación estándar promedio";
    detailsCcMethodPooled: "the pooled standard deviation over c4", "la desviación estándar combinada entre c4";
    detailsCcMethodGiven: "the value you gave", "el valor que diste";

    plainRcWhat: "A run chart draws the values in order around their median, the middle value, and asks whether the way they wander above and below it could be chance.", "Una gráfica de corridas dibuja los valores en orden alrededor de su mediana, el valor de en medio, y pregunta si la forma en que suben y bajan alrededor de ella podría ser casualidad.";
    plainRcRow: "{name}: {n} points with a median of {median}.", "{name}: {n} puntos con una mediana de {median}.";
    plainRcRuns: "A run is a stretch of points in a row on the same side of the median: there are {runs}, where chance alone would give about {expected}.", "Una corrida es un tramo de puntos seguidos del mismo lado de la mediana: hay {runs}, donde la pura casualidad daría unas {expected}.";
    plainRcClustering: "So few runs means the points clump together, as when the process drifts or shifts for a while: the chance of so few from luck alone is {p}, rare enough to look for a cause.", "Tan pocas corridas quiere decir que los puntos se agrupan, como cuando el proceso se desvía o se mueve un rato: la probabilidad de tan pocas por puro azar es {p}, lo bastante rara para buscar una causa.";
    plainRcMixtures: "So many runs means the points flip from side to side too often, as when two machines or batches are mixed: the chance of so many from luck alone is {p}, rare enough to look for a cause.", "Tantas corridas quiere decir que los puntos cambian de lado demasiado seguido, como cuando se mezclan dos máquinas o lotes: la probabilidad de tantas por puro azar es {p}, lo bastante rara para buscar una causa.";
    plainRcTrends: "The points also climb or fall for long stretches more than chance would make them: the chance of that from luck alone is {p}, so the process may be drifting.", "Los puntos además suben o bajan por tramos largos más de lo que haría la casualidad: la probabilidad de eso por puro azar es {p}, así que el proceso podría estar derivando.";
    plainRcOscillation: "The points also zigzag up and down more than chance would make them: the chance of that from luck alone is {p}, so something may be overadjusting the process.", "Los puntos además zigzaguean arriba y abajo más de lo que haría la casualidad: la probabilidad de eso por puro azar es {p}, así que algo podría estar sobreajustando el proceso.";
    plainRcNone: "None of the four patterns (clumping, mixing, drifting or zigzagging) is rarer than a cutoff of 5 in 100, so the ups and downs look like chance.", "Ninguno de los cuatro patrones (agruparse, mezclarse, derivar o zigzaguear) es más raro que un umbral de 5 de cada 100, así que las subidas y bajadas parecen casualidad.";
    plainRcFew: "With fewer than 10 points these checks notice only strong patterns.", "Con menos de 10 puntos estas revisiones solo notan patrones fuertes.";
    plainRcNext: "Next: a run chart needs no limits, so it suits the start of a study; once you have 20 or more points, a control chart, which plots them in time order with lines for their ordinary range, also says whether single points are unusual.", "Siguiente paso: una gráfica de corridas no necesita límites, así que sirve al empezar un estudio; cuando tengas 20 puntos o más, una gráfica de control, que los grafica en el orden en que se tomaron con líneas para su rango ordinario, además dice si algún punto suelto es raro.";
    plainRcGroupedMean: "Each point is the average of one subgroup, a small batch of values taken together.", "Cada punto es el promedio de un subgrupo, un pequeño lote de valores tomados juntos.";
    plainRcGroupedMedian: "Each point is the middle value of one subgroup, a small batch of values taken together.", "Cada punto es el valor de en medio de un subgrupo, un pequeño lote de valores tomados juntos.";
    plainRcEmpty: "{name} has no points to chart.", "{name} no tiene puntos que graficar.";
    detailsRc: "Runs about the median: the number of runs R against its expectation 1 + 2m₁m₂/(m₁ + m₂), with a point on the median counted below it, and the normal approximation's one-sided p-values for clustering (too few runs) and mixtures (too many). Runs up or down: a step to an equal value neither rises nor falls, so each repeat of the point before it is left out; the N points left are held against (2N − 1)/3 runs with variance (16N − 29)/90, with one-sided p-values for trends (too few) and oscillation (too many).", "Corridas alrededor de la mediana: el número de corridas R contra su esperanza 1 + 2m₁m₂/(m₁ + m₂), con un punto sobre la mediana contado debajo de ella, y los valores p de un lado de la aproximación normal para agrupamiento (muy pocas corridas) y mezclas (demasiadas). Corridas hacia arriba o abajo: un paso a un valor igual ni sube ni baja, así que se deja fuera cada repetición del punto anterior; los N puntos que quedan se comparan con (2N − 1)/3 corridas con varianza (16N − 29)/90, con valores p de un lado para tendencias (muy pocas) y oscilación (demasiadas).";
}

fn s(text: String) -> Value {
    Value::String(text)
}

const RULES: [&str; 8] =
    ["plainCcRule1", "plainCcRule2", "plainCcRule3", "plainCcRule4", "plainCcRule5", "plainCcRule6", "plainCcRule7", "plainCcRule8"];

/// A control chart: what it asks, each panel's center line and limits (its last stage's when it has
/// stages), which points break a rule, and what to do next.
pub fn control_story(result: &ControlChartResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let t = Say(lang);
    let family = family_of(&result.chart);
    let mut plain = vec![p("plainCcWhat")];
    let mut tested = false;
    let mut signals = false;
    for row in &result.rows {
        let points = row.rows.len();
        if row.n == 0.0 || points == 0 || row.stages.is_empty() {
            plain.push(m("plainCcEmpty", &[("name", s(row.name.clone()))]));
            continue;
        }
        let mut said = Vec::new();
        let last = row.stages.len() - 1;
        let start = row.stages[last].start;
        let name = if last > 0 {
            let stage = row.stages[last].name.clone().unwrap_or_default();
            m("plainCcStageName", &[("name", s(row.name.clone())), ("stage", s(stage))])
        } else {
            s(row.name.clone())
        };
        let mut failing: Vec<(usize, Vec<f64>)> = Vec::new();
        for panel in &row.panels {
            let decimals = decimals_for(&panel.statistic, row);
            let write = move |value: Option<f64>| value.map_or("*".to_owned(), |value| tick(value, decimals, regional));
            let span = |values: &[Option<f64>]| span_of(values, start, points, &write, t);
            let (center, lcl, ucl) = (span(&panel.center), span(&panel.lcl), span(&panel.ucl));
            let n = panel.values.get(start..).unwrap_or(&[]).iter().filter(|value| value.is_some()).count();
            let common =
                [("name", name.clone()), ("panel", s(t.t(panel_name(&panel.statistic)))), ("n", s(n.to_string())), ("center", s(center.0))];
            if ucl.1.is_none() || (lcl.1.is_none() && lcl.0 != "*") {
                said.push(m("plainCcPanelVarying", &common));
            } else if lcl.0 == "*" {
                let mut values = common.to_vec();
                values.push(("ucl", s(ucl.0)));
                said.push(m("plainCcPanelUpper", &values));
            } else {
                let mut values = common.to_vec();
                values.extend([("lcl", s(lcl.0)), ("ucl", s(ucl.0))]);
                said.push(m("plainCcPanel", &values));
            }
            match panel.statistic.as_str() {
                "r" | "s" => said.push(p("plainCcSpread")),
                "mr" => said.push(p("plainCcSpreadMr")),
                _ => {}
            }
            tested |= !panel.tests.is_empty();
            for (i, tests) in failures_by_point(panel, points).into_iter().enumerate() {
                if tests.is_empty() {
                    continue;
                }
                match failing.iter_mut().find(|(at, _)| *at == i) {
                    Some((_, known)) => known.extend(tests),
                    None => failing.push((i, tests)),
                }
            }
        }
        failing.sort_by_key(|(at, _)| *at);
        if !failing.is_empty() {
            signals = true;
            let items: Vec<Value> = failing
                .iter()
                .take(8)
                .map(|(i, tests)| {
                    let mut tests = tests.clone();
                    tests.sort_by(f64::total_cmp);
                    tests.dedup();
                    let rules = tests.iter().filter_map(|&test| RULES.get((test as usize).wrapping_sub(1)).map(|key| p(key))).collect();
                    let at = match &row.labels {
                        Some(labels) => labels.get(*i).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| (i + 1).to_string()),
                        None => (i + 1).to_string(),
                    };
                    m("plainCcFailAt", &[("at", s(at)), ("rules", list(rules))])
                })
                .collect();
            let mut shown = list(items);
            if failing.len() > 8 {
                shown = m("plainCcMore", &[("list", shown), ("count", s((failing.len() - 8).to_string()))]);
            }
            said.push(if failing.len() == 1 {
                m("plainCcSignalOne", &[("list", shown)])
            } else {
                m("plainCcSignal", &[("count", s(failing.len().to_string())), ("list", shown)])
            });
        }
        if row.stages.len() > 1 {
            said.push(m("plainCcStages", &[("count", s(row.stages.len().to_string()))]));
        }
        plain.push(join(said));
    }
    let mut closing = Vec::new();
    let known = result.historical.mean.iter().any(Option::is_some) || result.historical.sigma.iter().any(Option::is_some);
    if known {
        closing.push(p("plainCcKnown"));
    }
    // Limits worked out from fewer than 20 points are themselves rough.
    let fewest =
        result.rows.iter().filter_map(|row| row.panels.first()).map(|panel| panel.values.iter().filter(|v| v.is_some()).count()).min();
    if let Some(count) = fewest.filter(|&count| count > 0 && count < 20 && !known) {
        closing.push(m("plainCcFew", &[("count", s(count.to_string()))]));
    }
    if !tested {
        closing.push(p("plainCcNoTests"));
    } else if !signals {
        closing.push(p("plainCcSteady"));
    }
    closing.push(p(if signals { "plainCcNextSignal" } else { "plainCcNextSteady" }));
    plain.push(join(closing));

    let mut details = vec![match family {
        Family::Subgroups => m(
            "detailsCcSubgroups",
            &[(
                "method",
                p(match result.sigma.as_deref() {
                    _ if result.historical.sigma.iter().any(Option::is_some) => "detailsCcMethodGiven",
                    Some("sbar") => "detailsCcMethodSbar",
                    Some("pooled") => "detailsCcMethodPooled",
                    _ => "detailsCcMethodRbar",
                }),
            )],
        ),
        Family::Individuals if result.historical.sigma.iter().any(Option::is_some) => p("detailsCcIndividualsGiven"),
        Family::Individuals => p("detailsCcIndividuals"),
        Family::Attributes => p(match result.chart.as_str() {
            "p" => "detailsCcP",
            "np" => "detailsCcNp",
            "c" => "detailsCcC",
            _ => "detailsCcU",
        }),
    }];
    if !result.tests.is_empty() {
        let tests = result.tests.iter().map(|&test| s(js::number_to_string(test))).collect();
        details.push(m("detailsCcTests", &[("tests", list(tests))]));
    }
    (render(&plain, 0.0, regional, lang), render(&details, 0.0, regional, lang))
}

/// The run chart: each column's runs about its median and up or down, against what chance gives.
pub fn run_story(result: &RunChartResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainRcWhat")];
    let mut few = false;
    for row in &result.rows {
        let points = row.points.iter().filter(|value| value.is_some()).count();
        let Some(median) = row.median.filter(|_| points > 0) else {
            plain.push(m("plainRcEmpty", &[("name", s(row.name.clone()))]));
            continue;
        };
        few |= points < 10;
        let mut said = vec![m(
            "plainRcRow",
            &[("name", s(row.name.clone())), ("n", s(points.to_string())), ("median", s(statistic(Some(median), row.decimals, regional)))],
        )];
        if row.grouped {
            said.push(p(if result.plot == "median" { "plainRcGroupedMedian" } else { "plainRcGroupedMean" }));
        }
        let rare = |p: Option<f64>| p.filter(|&p| p < 0.05);
        let mut pattern = false;
        if let Some(about) = row.about.as_ref().filter(|about| about.z.is_some()) {
            said.push(m(
                "plainRcRuns",
                &[("runs", s(js::number_to_string(about.runs))), ("expected", s(tick(about.expected, 1.0, regional)))],
            ));
            if let Some(p) = rare(about.clustering) {
                said.push(m("plainRcClustering", &[("p", chance(p))]));
                pattern = true;
            } else if let Some(p) = rare(about.mixtures) {
                said.push(m("plainRcMixtures", &[("p", chance(p))]));
                pattern = true;
            }
        }
        if let Some(updown) = &row.updown {
            if let Some(p) = rare(updown.trends) {
                said.push(m("plainRcTrends", &[("p", chance(p))]));
                pattern = true;
            } else if let Some(p) = rare(updown.oscillation) {
                said.push(m("plainRcOscillation", &[("p", chance(p))]));
                pattern = true;
            }
        }
        if !pattern {
            said.push(p("plainRcNone"));
        }
        plain.push(join(said));
    }
    let mut closing = Vec::new();
    if few {
        closing.push(p("plainRcFew"));
    }
    closing.push(p("plainRcNext"));
    plain.push(join(closing));
    (render(&plain, 0.0, regional, lang), render(&[p("detailsRc")], 0.0, regional, lang))
}
