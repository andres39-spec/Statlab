//! In plain words and The details for resampling (P2i): the 1-sample and 2-sample bootstraps and the
//! randomization test. The reader writes them into the saved result.

use serde_json::Value;

use super::{chance, cutoff, join, m, num, p, p_detail, p_value, share};

/// The randomization test's level of significance.
const ALPHA: f64 = 0.05;

words! {
    plainRsMean: "the average", "el promedio";
    plainRsMedian: "the middle value", "el valor medio";
    plainRsStdev: "the typical distance from the average", "la distancia típica al promedio";
    plainRsVariance: "the square of the typical distance from the average", "el cuadrado de la distancia típica al promedio";
    plainRsSum: "the total", "el total";
    plainRsMinimum: "the smallest value", "el valor más chico";
    plainRsMaximum: "the largest value", "el valor más grande";
    plainRsAskOne: "You asked how sure you can be of {statistic} of {name}, which the data put at {value}.", "Preguntaste qué tan seguro puedes estar de {statistic} de {name}, que los datos ponen en {value}.";
    plainRsAskTwo: "You asked how big the true gap is in {statistic} between {a} and {b} ({a} minus {b}); the data put it at {value}.", "Preguntaste qué tan grande es la diferencia verdadera en {statistic} entre {a} y {b} ({a} menos {b}); los datos la ponen en {value}.";
    plainRsHow: "To find out without assuming a bell-shaped curve (most values near the middle, fewer far out), StatLab resampled: it made {resamples} new samples by drawing values at random from your own, as many as you have, putting each back after it is drawn, and worked the same number out on each.", "Para saberlo sin suponer una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), StatLab remuestreó: armó {resamples} muestras nuevas sacando valores al azar de los tuyos, tantos como tienes, regresando cada uno después de sacarlo, y calculó el mismo número en cada una.";
    plainRsHowTwo: "To find out without assuming a bell-shaped curve (most values near the middle, fewer far out), StatLab resampled: it made {resamples} new pairs of samples by drawing values at random from each group, as many as it has, putting each back after it is drawn, and worked the gap out on each pair.", "Para saberlo sin suponer una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), StatLab remuestreó: armó {resamples} pares de muestras nuevas sacando valores al azar de cada grupo, tantos como tiene, regresando cada uno después de sacarlo, y calculó la diferencia en cada par.";
    plainRsSpread: "Those numbers typically sit {se} from their own average: that is about how much the answer would move from one sample to the next.", "Esos números quedan típicamente a {se} de su propio promedio: más o menos eso se movería la respuesta de una muestra a otra.";
    plainRsRangeBoth: "So, counting everything the process makes, the true value is likely between {lower} and {upper}.", "Así que, contando todo lo que hace el proceso, lo más probable es que el valor verdadero esté entre {lower} y {upper}.";
    plainRsRangeAtLeast: "So, counting everything the process makes, the true value is likely at least {lower}.", "Así que, contando todo lo que hace el proceso, lo más probable es que el valor verdadero sea por lo menos {lower}.";
    plainRsRangeAtMost: "So, counting everything the process makes, the true value is likely at most {upper}.", "Así que, contando todo lo que hace el proceso, lo más probable es que el valor verdadero no pase de {upper}.";
    plainRsLikely: "Likely here means {level} confidence: a range worked out this way catches the true value for {share} samples.", "Lo más probable quiere decir aquí {level} de confianza: un rango calculado así atrapa el valor verdadero en {share} muestras.";
    plainRsNoRange: "There are too few new samples for a range at this level: at least {least} are needed.", "Hay muy pocas muestras nuevas para un rango a este nivel: se necesitan por lo menos {least}.";
    plainRsZeroOutside: "The range does not include 0, which gives good reason to conclude that the two differ.", "El rango no incluye el 0, lo que da buenas razones para concluir que los dos son distintos.";
    plainRsZeroInside: "The range includes 0, so these data can't tell whether the two differ.", "El rango incluye el 0, así que estos datos no alcanzan para saber si los dos son distintos.";
    plainRsLeans: "This needs no bell-shaped curve (most values near the middle, fewer far out), but it assumes your values are a fair picture of the process, each measured on its own; with fewer than about 20 values the range comes out too narrow.", "No necesita una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), pero supone que tus valores son un retrato fiel del proceso, cada uno medido por separado; con menos de unos 20 valores el rango sale demasiado angosto.";
    plainRsNext: "Next: to narrow the range, measure more values; more new samples only make the range steadier, not narrower.", "Siguiente paso: para angostar el rango, mide más valores; más muestras nuevas solo vuelven el rango más estable, no más angosto.";
    plainRsAskRandom: "You asked whether {statistic} truly differs between {a} and {b}; the data put the gap ({a} minus {b}) at {value}.", "Preguntaste si {statistic} de verdad cambia entre {a} y {b}; los datos ponen la diferencia ({a} menos {b}) en {value}.";
    plainRsExact: "To check, StatLab shuffled the labels: it tried every one of the {splits} ways to split all the values into two groups of these sizes, as if it did not matter which group a value came from, and {extreme} of them gave a gap at least this big.", "Para revisarlo, StatLab barajó las etiquetas: probó cada una de las {splits} formas de repartir todos los valores en dos grupos de estos tamaños, como si no importara de qué grupo viene cada valor, y {extreme} de ellas dieron una diferencia al menos así de grande.";
    plainRsSampled: "To check, StatLab shuffled the labels: {splits} times it split all the values at random into two groups of these sizes, as if it did not matter which group a value came from, and {extreme} of those gave a gap at least this big.", "Para revisarlo, StatLab barajó las etiquetas: {splits} veces repartió al azar todos los valores en dos grupos de estos tamaños, como si no importara de qué grupo viene cada valor, y {extreme} de esas dieron una diferencia al menos así de grande.";
    plainRsYes: "The answer is yes: the data give good reason to conclude that they differ.", "La respuesta es sí: los datos dan buenas razones para concluir que son distintos.";
    plainRsNo: "These data can't show that they differ: a gap like this could come from luck alone.", "Estos datos no alcanzan para mostrar que sean distintos: una diferencia así podría deberse solo al azar.";
    plainRsHowSure: "That share, {p}, is the p-value: the chance of a gap at least this big from luck alone, if the group did not matter. Luck alone would give it {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "Esa proporción, {p}, es el valor p: la probabilidad de una diferencia al menos así de grande solo por azar, si el grupo no importara. El puro azar la daría {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainRsAskRandomGreater: "You asked whether {statistic} is truly larger for {a} than for {b}; the data put the gap ({a} minus {b}) at {value}.", "Preguntaste si {statistic} de verdad es mayor en {a} que en {b}; los datos ponen la diferencia ({a} menos {b}) en {value}.";
    plainRsAskRandomLess: "You asked whether {statistic} is truly smaller for {a} than for {b}; the data put the gap ({a} minus {b}) at {value}.", "Preguntaste si {statistic} de verdad es menor en {a} que en {b}; los datos ponen la diferencia ({a} menos {b}) en {value}.";
    plainRsExactGreater: "To check, StatLab shuffled the labels: it tried every one of the {splits} ways to split all the values into two groups of these sizes, as if it did not matter which group a value came from, and {extreme} of them gave a gap of {value} or more.", "Para revisarlo, StatLab barajó las etiquetas: probó cada una de las {splits} formas de repartir todos los valores en dos grupos de estos tamaños, como si no importara de qué grupo viene cada valor, y {extreme} de ellas dieron una diferencia de {value} o más.";
    plainRsExactLess: "To check, StatLab shuffled the labels: it tried every one of the {splits} ways to split all the values into two groups of these sizes, as if it did not matter which group a value came from, and {extreme} of them gave a gap of {value} or less.", "Para revisarlo, StatLab barajó las etiquetas: probó cada una de las {splits} formas de repartir todos los valores en dos grupos de estos tamaños, como si no importara de qué grupo viene cada valor, y {extreme} de ellas dieron una diferencia de {value} o menos.";
    plainRsSampledGreater: "To check, StatLab shuffled the labels: {splits} times it split all the values at random into two groups of these sizes, as if it did not matter which group a value came from, and {extreme} of those gave a gap of {value} or more.", "Para revisarlo, StatLab barajó las etiquetas: {splits} veces repartió al azar todos los valores en dos grupos de estos tamaños, como si no importara de qué grupo viene cada valor, y {extreme} de esas dieron una diferencia de {value} o más.";
    plainRsSampledLess: "To check, StatLab shuffled the labels: {splits} times it split all the values at random into two groups of these sizes, as if it did not matter which group a value came from, and {extreme} of those gave a gap of {value} or less.", "Para revisarlo, StatLab barajó las etiquetas: {splits} veces repartió al azar todos los valores en dos grupos de estos tamaños, como si no importara de qué grupo viene cada valor, y {extreme} de esas dieron una diferencia de {value} o menos.";
    plainRsYesGreater: "The answer is yes: the data give good reason to conclude that {statistic} is larger for {a}.", "La respuesta es sí: los datos dan buenas razones para concluir que {statistic} es mayor en {a}.";
    plainRsYesLess: "The answer is yes: the data give good reason to conclude that {statistic} is smaller for {a}.", "La respuesta es sí: los datos dan buenas razones para concluir que {statistic} es menor en {a}.";
    plainRsNoGreater: "These data can't show that {statistic} is larger for {a}: a gap like this could come from luck alone.", "Estos datos no alcanzan para mostrar que {statistic} sea mayor en {a}: una diferencia así podría deberse solo al azar.";
    plainRsNoLess: "These data can't show that {statistic} is smaller for {a}: a gap like this could come from luck alone.", "Estos datos no alcanzan para mostrar que {statistic} sea menor en {a}: una diferencia así podría deberse solo al azar.";
    plainRsOtherGreater: "The data point the other way: {statistic} came out smaller for {a}, not larger, and a test of whether it is larger cannot show that; measuring more will not change it.", "Los datos apuntan al otro lado: {statistic} salió menor en {a}, no mayor, y una prueba de si es mayor no puede mostrar eso; medir más no lo cambiará.";
    plainRsOtherLess: "The data point the other way: {statistic} came out larger for {a}, not smaller, and a test of whether it is smaller cannot show that; measuring more will not change it.", "Los datos apuntan al otro lado: {statistic} salió mayor en {a}, no menor, y una prueba de si es menor no puede mostrar eso; medir más no lo cambiará.";
    plainRsHowSureOne: "That share, {p}, is the p-value: the chance of a gap at least this far in that direction from luck alone, if the group did not matter. Luck alone would give it {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "Esa proporción, {p}, es el valor p: la probabilidad de una diferencia al menos así de lejos en esa dirección solo por azar, si el grupo no importara. El puro azar la daría {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainRsRandomLeans: "This needs no bell-shaped curve (most values near the middle, fewer far out); it assumes each value was measured on its own and, if the groups did not differ, that any value could as well have landed in either group.", "No necesita una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él); supone que cada valor se midió por separado y que, si los grupos no fueran distintos, cualquier valor pudo haber caído en cualquiera de los dos grupos.";

    detailsRsBootstrap: "The percentile bootstrap for {name}: B = {resamples} resamples of size n drawn with replacement (NumPy's default_rng, seed {seed}); the bootstrap standard error is the standard deviation of the resampled statistics, {se}, and the interval their percentiles at B·α/2 and B(1 − α/2), interpolated.", "El bootstrap de percentiles para {name}: B = {resamples} remuestras de tamaño n sacadas con reemplazo (default_rng de NumPy, semilla {seed}); el error estándar bootstrap es la desviación estándar de los estadísticos remuestreados, {se}, y el intervalo sus percentiles en B·α/2 y B(1 − α/2), interpolados.";
    detailsRsBootstrapTwo: "The two-sample percentile bootstrap resamples each group with replacement on its own, B = {resamples} times (seed {seed}), and takes the difference of the statistics; its standard error is {se}.", "El bootstrap de percentiles de dos muestras remuestrea cada grupo con reemplazo por separado, B = {resamples} veces (semilla {seed}), y toma la diferencia de los estadísticos; su error estándar es {se}.";
    detailsRsRandomExact: "The exact randomization test: of the C(n₁ + n₂, n₁) = {splits} splits of the pooled values, {extreme} give a difference at least as extreme as the observed {value}, so p = {extreme}/{splits} = {p}.", "La prueba de aleatorización exacta: de las C(n₁ + n₂, n₁) = {splits} particiones de los valores combinados, {extreme} dan una diferencia al menos tan extrema como la observada, {value}, así que p = {extreme}/{splits} = {p}.";
    detailsRsRandomSampled: "The sampled randomization test: of {splits} random permutations of the pooled values (seed {seed}), {extreme} give a difference at least as extreme as the observed {value}, so p = {p}, with a Monte Carlo standard error of {error}.", "La prueba de aleatorización por muestreo: de {splits} permutaciones al azar de los valores combinados (semilla {seed}), {extreme} dan una diferencia al menos tan extrema como la observada, {value}, así que p = {p}, con un error estándar de Monte Carlo de {error}.";
    detailsRsReference: "Reference: Efron and Tibshirani, An Introduction to the Bootstrap (1993), chapters 6, 13 and 15; Good, Permutation, Parametric, and Bootstrap Tests of Hypotheses, 3rd ed.", "Referencia: Efron y Tibshirani, An Introduction to the Bootstrap (1993), capítulos 6, 13 y 15; Good, Permutation, Parametric, and Bootstrap Tests of Hypotheses, 3.ª ed.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// The statistic in plain words.
fn statistic(meta: &Value) -> Value {
    p(match meta["statistic"].as_str() {
        Some("median") => "plainRsMedian",
        Some("stdev") => "plainRsStdev",
        Some("variance") => "plainRsVariance",
        Some("sum") => "plainRsSum",
        Some("minimum") => "plainRsMinimum",
        Some("maximum") => "plainRsMaximum",
        _ => "plainRsMean",
    })
}

/// How few resamples the interval needs: B·α/2 (or B·α) must reach 1 (as the reader works it out).
fn least(meta: &Value) -> f64 {
    let alpha = 1.0 - meta["level"].as_f64().unwrap_or(0.95);
    let share = if meta["interval"].as_str() == Some("two-sided") { alpha / 2.0 } else { alpha };
    let least = (1.0 / share).ceil();
    if (least - 1.0) * share >= 1.0 { least - 1.0 } else { least }
}

/// The range a bootstrap gives, with what likely means, or why there is none.
fn range(meta: &Value, bootstrap: &Value) -> Vec<Value> {
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let likely = m("plainRsLikely", &[("level", num("percent", level)), ("share", share(level))]);
    match (bootstrap["lower"].as_f64(), bootstrap["upper"].as_f64()) {
        (Some(lower), Some(upper)) => {
            vec![m("plainRsRangeBoth", &[("lower", num("stat", lower)), ("upper", num("stat", upper))]), likely]
        }
        (Some(lower), None) => vec![m("plainRsRangeAtLeast", &[("lower", num("stat", lower))]), likely],
        (None, Some(upper)) => vec![m("plainRsRangeAtMost", &[("upper", num("stat", upper))]), likely],
        _ => vec![m("plainRsNoRange", &[("least", num("count", least(meta)))])],
    }
}

/// In plain words and The details of a resampling result.
pub fn resampling_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let names = meta["names"].as_array().cloned().unwrap_or_default();
    let name = |index: usize| names.get(index).cloned().unwrap_or(Value::Null);
    let stat = statistic(meta);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    match meta["command"].as_str() {
        Some("bootstrap-one") => {
            for (index, row) in value["samples"].as_array().into_iter().flatten().enumerate() {
                let b = &row["bootstrap"];
                plain.push(join(vec![
                    m("plainRsAskOne", &[("statistic", stat.clone()), ("name", name(index)), ("value", n("stat", &row["statistic"]))]),
                    m("plainRsHow", &[("resamples", n("count", &b["resamples"]))]),
                ]));
                let mut seen = vec![m("plainRsSpread", &[("se", n("stat", &b["stdev"]))])];
                seen.extend(range(meta, b));
                plain.push(join(seen));
                details.push(m(
                    "detailsRsBootstrap",
                    &[
                        ("name", name(index)),
                        ("resamples", n("count", &b["resamples"])),
                        ("seed", n("number", &meta["seed"])),
                        ("se", n("stat", &b["stdev"])),
                    ],
                ));
            }
            plain.push(p("plainRsLeans"));
            plain.push(p("plainRsNext"));
        }
        Some("bootstrap-two") => {
            let b = &value["bootstrap"];
            plain.push(join(vec![
                m(
                    "plainRsAskTwo",
                    &[("statistic", stat.clone()), ("a", name(0)), ("b", name(1)), ("value", n("stat", &value["statistic"]))],
                ),
                m("plainRsHowTwo", &[("resamples", n("count", &b["resamples"]))]),
            ]));
            let mut seen = vec![m("plainRsSpread", &[("se", n("stat", &b["stdev"]))])];
            seen.extend(range(meta, b));
            if let (Some(lower), Some(upper)) = (b["lower"].as_f64(), b["upper"].as_f64()) {
                seen.push(p(if lower > 0.0 || upper < 0.0 { "plainRsZeroOutside" } else { "plainRsZeroInside" }));
            }
            plain.push(join(seen));
            plain.push(p("plainRsLeans"));
            plain.push(p("plainRsNext"));
            details.push(m(
                "detailsRsBootstrapTwo",
                &[("resamples", n("count", &b["resamples"])), ("seed", n("number", &meta["seed"])), ("se", n("stat", &b["stdev"]))],
            ));
        }
        _ => {
            let exact = value["method"].as_str() == Some("exact");
            // The question, the count and the verdict follow the alternative (M4 review: a one-sided
            // test read as two-sided, and a gap the other way as "could be luck").
            let side = meta["alternative"].as_str().unwrap_or("not-equal");
            let pick = |two: &'static str, greater: &'static str, less: &'static str| match side {
                "greater" => greater,
                "less" => less,
                _ => two,
            };
            let gap = n("stat", &value["statistic"]);
            let mut opening = vec![
                m(
                    pick("plainRsAskRandom", "plainRsAskRandomGreater", "plainRsAskRandomLess"),
                    &[("statistic", stat.clone()), ("a", name(0)), ("b", name(1)), ("value", gap.clone())],
                ),
                m(
                    if exact {
                        pick("plainRsExact", "plainRsExactGreater", "plainRsExactLess")
                    } else {
                        pick("plainRsSampled", "plainRsSampledGreater", "plainRsSampledLess")
                    },
                    &[("splits", n("count", &value["splits"])), ("extreme", n("count", &value["extreme"])), ("value", gap)],
                ),
            ];
            let found = value["p"].as_f64().map(|pv| pv < ALPHA);
            let observed = value["statistic"].as_f64().unwrap_or(0.0);
            let other = found == Some(false) && ((side == "greater" && observed < 0.0) || (side == "less" && observed > 0.0));
            if let Some(pv) = value["p"].as_f64() {
                let key = if other {
                    pick("plainRsNo", "plainRsOtherGreater", "plainRsOtherLess")
                } else if pv < ALPHA {
                    pick("plainRsYes", "plainRsYesGreater", "plainRsYesLess")
                } else {
                    pick("plainRsNo", "plainRsNoGreater", "plainRsNoLess")
                };
                opening.push(m(key, &[("statistic", stat.clone()), ("a", name(0))]));
                plain.push(join(opening));
                plain.push(m(
                    pick("plainRsHowSure", "plainRsHowSureOne", "plainRsHowSureOne"),
                    &[("p", p_value(pv)), ("chance", chance(pv)), ("cutoff", cutoff(ALPHA))],
                ));
            } else {
                plain.push(join(opening));
            }
            plain.push(p("plainRsRandomLeans"));
            if !other {
                plain.push(p(if found == Some(true) { "plainNpNextCause" } else { "plainNpNextMore" }));
            }
            let values = [
                ("splits", n("count", &value["splits"])),
                ("extreme", n("count", &value["extreme"])),
                ("value", n("stat", &value["statistic"])),
                ("p", p_detail(value["p"].as_f64(), 1.0 - ALPHA)),
                ("seed", n("number", &meta["seed"])),
                ("error", n("sig2", &value["error"])),
            ];
            details.push(m(if exact { "detailsRsRandomExact" } else { "detailsRsRandomSampled" }, &values));
        }
    }
    details.push(p("detailsRsReference"));
    (plain, details)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn keys(meta: &Value, value: &Value) -> String {
        serde_json::to_string(&resampling_story(meta, value).0).unwrap()
    }

    /// The randomization test's plain words follow the alternative (M4 review).
    #[test]
    fn a_randomization_test_reads_by_its_alternative() {
        let meta = |side: &str| json!({ "command": "randomization", "names": ["New", "Old"], "statistic": "mean", "alternative": side, "seed": 1 });
        let value = |gap: f64, pv: f64| json!({ "method": "exact", "splits": 252, "extreme": 10, "statistic": gap, "p": pv });
        let text = keys(&meta("greater"), &value(1.5, 0.01));
        assert!(
            text.contains("plainRsAskRandomGreater") && text.contains("plainRsYesGreater") && text.contains("plainRsHowSureOne"),
            "{text}"
        );
        let text = keys(&meta("greater"), &value(-1.5, 0.98));
        assert!(text.contains("plainRsOtherGreater") && !text.contains("plainNpNextMore"), "{text}");
        let text = keys(&meta("less"), &value(-0.2, 0.3));
        assert!(text.contains("plainRsNoLess") && text.contains("plainRsExactLess") && text.contains("plainNpNextMore"), "{text}");
        let text = keys(&meta("not-equal"), &value(1.5, 0.01));
        assert!(text.contains("\"plainRsAskRandom\"") && text.contains("\"plainRsYes\""), "{text}");
    }
}
