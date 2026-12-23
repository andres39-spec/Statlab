//! In plain words and The details for the attribute agreement analysis (P3), with the words of its
//! tables, readings, chart and glossary.

use serde_json::{Value, json};

use super::{join, list, m, num, p};

/// The kappas above which agreement is read as very good, and below which it needs improvement.
pub const VERY_GOOD: f64 = 0.9;
pub const ACCEPTABLE: f64 = 0.7;
/// A Kendall coefficient this high says ordered grades rank the samples much alike.
pub const NEAR_ORDER: f64 = 0.8;
/// The samples below which the percentages are said to be rough.
pub const FEW_SAMPLES: f64 = 50.0;

words! {
    // Tables, readings, chart and glossary.
    agreeInspected: "# Inspected", "# Inspeccionadas";
    agreeMatched: "# Matched", "# Coinciden";
    agreePercent: "Percent", "Porcentaje";
    agreeKappa: "Kappa", "Kappa";
    agreeSeKappa: "SE Kappa", "EE de kappa";
    agreeZ: "Z", "Z";
    agreePKappa: "P (vs > 0)", "P (vs > 0)";
    agreeOverall: "Overall", "General";
    agreeCoef: "Coef", "Coef.";
    agreeSeCoef: "SE Coef", "EE del coef.";
    agreeChiSq: "Chi-Sq", "Chi-cuad.";
    agreeDf: "DF", "GL";
    agreeP: "P", "P";
    agreeWithinCaption: "Within appraisers: each appraiser's trials agree", "Dentro de evaluadores: los ensayos de cada evaluador coinciden";
    agreeWithinKappaCaption: "Within appraisers: Fleiss' kappa", "Dentro de evaluadores: kappa de Fleiss";
    agreeWithinKendallCaption: "Within appraisers: Kendall's coefficient of concordance", "Dentro de evaluadores: coeficiente de concordancia de Kendall";
    agreeVsCaption: "Each appraiser vs standard: every trial agrees with the standard", "Cada evaluador contra el estándar: cada ensayo coincide con el estándar";
    agreeVsKappaCaption: "Each appraiser vs standard: Fleiss' kappa", "Cada evaluador contra el estándar: kappa de Fleiss";
    agreeVsKendallCaption: "Each appraiser vs standard: Kendall's correlation coefficient", "Cada evaluador contra el estándar: coeficiente de correlación de Kendall";
    agreeDisagreeCaption: "Each appraiser vs standard: disagreements", "Cada evaluador contra el estándar: desacuerdos";
    agreeRatedAs: "# {rated} / {standard}", "# {rated} / {standard}";
    agreeMixed: "# Mixed", "# Mixtas";
    agreeBetweenCaption: "Between appraisers: all ratings agree", "Entre evaluadores: todas las calificaciones coinciden";
    agreeBetweenKappaCaption: "Between appraisers: Fleiss' kappa", "Entre evaluadores: kappa de Fleiss";
    agreeBetweenKendallCaption: "Between appraisers: Kendall's coefficient of concordance", "Entre evaluadores: coeficiente de concordancia de Kendall";
    agreeAllCaption: "All appraisers vs standard: every rating agrees with the standard", "Todos los evaluadores contra el estándar: cada calificación coincide con el estándar";
    agreeAllKappaCaption: "All appraisers vs standard: Fleiss' kappa", "Todos los evaluadores contra el estándar: kappa de Fleiss";
    agreeAllKendallCaption: "All appraisers vs standard: Kendall's correlation coefficient", "Todos los evaluadores contra el estándar: coeficiente de correlación de Kendall";
    agreeReadWithin: "{who} agreed with themselves on {matched} of {inspected} samples ({percent}%); kappa {kappa}.", "{who} coincidió consigo en {matched} de {inspected} muestras ({percent}%); kappa {kappa}.";
    agreeReadVs: "{who} matched the standard on every trial for {matched} of {inspected} samples ({percent}%); kappa {kappa}.", "{who} coincidió con el estándar en cada ensayo en {matched} de {inspected} muestras ({percent}%); kappa {kappa}.";
    agreeReadBetween: "All appraisers agreed on {matched} of {inspected} samples ({percent}%); kappa {kappa}.", "Todos los evaluadores coincidieron en {matched} de {inspected} muestras ({percent}%); kappa {kappa}.";
    agreeReadAll: "All appraisers matched the standard on {matched} of {inspected} samples ({percent}%); kappa {kappa}.", "Todos los evaluadores coincidieron con el estándar en {matched} de {inspected} muestras ({percent}%); kappa {kappa}.";
    agreeKappaGuide: "Rules of thumb for kappa: 0.9 or more is very good agreement, 0.7 to 0.9 acceptable, below 0.7 needs improvement. P (vs > 0) tests whether the agreement is more than chance.", "Reglas prácticas para kappa: 0.9 o más es muy buena concordancia, de 0.7 a 0.9 aceptable, menos de 0.7 necesita mejorar. P (vs > 0) prueba si la concordancia es más que azar.";
    agreeWithinSeries: "Within appraiser", "Dentro del evaluador";
    agreeVsSeries: "Appraiser vs standard", "Evaluador contra el estándar";
    agreeBarsTitle: "Assessment agreement", "Concordancia de evaluaciones";
    agreePercentMatched: "Percent matched", "Porcentaje de coincidencia";
    agreeKappaTerm: "Fleiss' kappa", "Kappa de Fleiss";
    agreeKendallTerm: "Kendall's coefficients", "Coeficientes de Kendall";
    glossaryAgreeKappa: "the agreement beyond what chance alone would give: 1 − (observed disagreement)/(disagreement expected by chance). 1 is perfect agreement, 0 no better than chance; for one category, the other categories are pooled.", "la concordancia más allá de la que daría el azar: 1 − (desacuerdo observado)/(desacuerdo esperado por azar). 1 es concordancia perfecta, 0 no mejor que el azar; para una categoría, las demás se juntan.";
    glossaryAgreeKendall: "for ordered categories, how closely the ratings rank the samples alike: the coefficient of concordance W of the trials (0 to 1), and the correlation coefficient tau-b of each trial with the standard (−1 to 1), which credit a near miss more than a far one.", "para categorías ordenadas, qué tanto ordenan las calificaciones a las muestras igual: el coeficiente de concordancia W de los ensayos (0 a 1), y el coeficiente de correlación tau-b de cada ensayo con el estándar (−1 a 1), que valoran más un error cercano que uno lejano.";

    // In plain words.
    plainAgreeAsk: "You asked how well {appraisers} appraisers ({appraiser}) rate {n} samples ({sample}) into {k} categories of {rating}, each sample {m} times by each appraiser, and how often they give each sample its known rating ({standard}).", "Preguntaste qué tan bien califican {appraisers} evaluadores ({appraiser}) {n} muestras ({sample}) en {k} categorías de {rating}, cada muestra {m} veces por cada evaluador, y qué tan seguido le dan a cada muestra su calificación conocida ({standard}).";
    plainAgreeAskNoStandard: "You asked how well {appraisers} appraisers ({appraiser}) agree when they rate {n} samples ({sample}) into {k} categories of {rating}, each sample {m} times by each appraiser.", "Preguntaste qué tanto coinciden {appraisers} evaluadores ({appraiser}) cuando califican {n} muestras ({sample}) en {k} categorías de {rating}, cada muestra {m} veces por cada evaluador.";
    plainAgreeOnce: "Each appraiser rated each sample only once, so whether they give the same answer when they see the same sample again cannot be judged here.", "Cada evaluador calificó cada muestra una sola vez, así que aquí no se puede juzgar si dan la misma respuesta cuando ven la misma muestra otra vez.";
    plainAgreeSelfOne: "Seeing the same sample again, {who} gave the same answer every time on {percent}% of the samples.", "Al ver la misma muestra otra vez, {who} dio la misma respuesta cada vez en el {percent}% de las muestras.";
    plainAgreeSelfRange: "Seeing the same sample again, {best} gave the same answer every time on {high}% of the samples, the most consistent, and {worst} on {low}%, the least.", "Al ver la misma muestra otra vez, {best} dio la misma respuesta cada vez en el {high}% de las muestras, la cifra más alta, y {worst} en el {low}%, la más baja.";
    plainAgreeSelfAll: "Seeing the same sample again, every appraiser gave the same answer every time on {percent}% of the samples.", "Al ver la misma muestra otra vez, cada evaluador dio la misma respuesta cada vez en el {percent}% de las muestras.";
    plainAgreeRightOne: "Against the known rating, {who} was right on every try for {percent}% of the samples.", "Frente a la calificación conocida, {who} acertó en cada intento en el {percent}% de las muestras.";
    plainAgreeRightRange: "Against the known rating, {best} was right on every try for {high}% of the samples, the best, and {worst} for {low}%, the worst.", "Frente a la calificación conocida, {best} acertó en cada intento en el {high}% de las muestras, la cifra más alta, y {worst} en el {low}%, la más baja.";
    plainAgreeRightAll: "Against the known rating, every appraiser was right on every try for {percent}% of the samples.", "Frente a la calificación conocida, cada evaluador acertó en cada intento en el {percent}% de las muestras.";
    plainAgreeTogether: "All the appraisers gave a sample the same answer every time for {matched} of the {n} samples ({percent}%).", "Todos los evaluadores dieron a una muestra la misma respuesta cada vez en {matched} de las {n} muestras ({percent}%).";
    plainAgreeTogetherRight: "All the appraisers gave a sample the same answer every time for {matched} of the {n} samples ({percent}%), and that answer was the known rating for {right} of them ({rightPercent}%).", "Todos los evaluadores dieron a una muestra la misma respuesta cada vez en {matched} de las {n} muestras ({percent}%), y esa respuesta fue la calificación conocida en {right} de ellas ({rightPercent}%).";
    plainAgreeKappa: "Some agreement happens by chance alone, as two people guessing would sometimes match, so a score called kappa sets that aside: 1 is perfect agreement and 0 no better than guessing. {what} scored {kappa}.", "Algo de coincidencia pasa por puro azar, como dos personas que adivinan a veces coinciden, así que una puntuación llamada kappa lo descuenta: 1 es coincidencia perfecta y 0 no mejor que adivinar. {what} obtuvo {kappa}.";
    plainAgreeKappaAll: "All the ratings, set against the known ones,", "El conjunto de las calificaciones, frente a las conocidas,";
    plainAgreeKappaBetween: "The appraisers' ratings, set against each other,", "El conjunto de las calificaciones de los evaluadores, entre sí,";
    plainAgreeKappaWho: "{who} against the known rating", "{who} frente a la calificación conocida";
    plainAgreeKappaSelf: "{who} against themselves", "{who} frente a sus propias calificaciones";
    plainAgreeVeryGood: "That is very good agreement.", "Es una coincidencia muy buena.";
    plainAgreeAcceptable: "That is acceptable agreement, though not excellent.", "Es una coincidencia aceptable, aunque no excelente.";
    plainAgreePoor: "That agreement is too low to trust these ratings as they are.", "Esa coincidencia es demasiado baja para confiar en estas calificaciones tal como están.";
    plainAgreePoorButNear: "Exact matches are too few to trust these ratings as they are, but these grades are in order and the misses are mostly near ones: a second score that gives credit for landing on a neighbouring grade, {kendall} out of 1, says the ratings put the samples in much the same order. Sharpening the line between neighbouring grades may be enough.", "Las coincidencias exactas son muy pocas para confiar en estas calificaciones tal como están, pero estos grados tienen orden y los errores son en su mayoría cercanos: una segunda puntuación que da crédito por caer en un grado vecino, {kendall} de 1, dice que las calificaciones ponen las muestras casi en el mismo orden. Puede bastar con aclarar la línea entre grados vecinos.";
    plainAgreeWeakestPoor: "But {who} alone scored only {kappa}, too low to trust their ratings as they are.", "Pero la puntuación de {who} por sí sola es de solo {kappa}, demasiado baja para confiar en sus calificaciones tal como están.";
    plainAgreeWeakest: "The lowest score is {who}'s, {kappa}.", "La puntuación más baja es la de {who}, {kappa}.";
    plainAgreeMissed: "Of the samples that are really {first}, {who} called {wrongFirst} {second} every time; of those that are really {second}, {wrongSecond} {first} every time.", "De las muestras que en realidad son {first}, {who} calificó {wrongFirst} como {second} cada vez; de las que en realidad son {second}, {wrongSecond} como {first} cada vez.";
    plainAgreeMissedMixed: "Of the samples that are really {first}, {who} called {wrongFirst} {second} every time; of those that are really {second}, {wrongSecond} {first} every time; and on {mixed} {who} gave different answers on different tries.", "De las muestras que en realidad son {first}, {who} calificó {wrongFirst} como {second} cada vez; de las que en realidad son {second}, {wrongSecond} como {first} cada vez; y en {mixed} dio respuestas distintas en distintos intentos.";
    plainAgreeFew: "With only {n} samples these percentages are rough: over many more samples, {who}'s {percent}% could turn out anywhere from {low}% to {high}%. At least 50 samples, chosen across the whole range, give a firmer answer.", "Con solo {n} muestras estos porcentajes son aproximados: con muchas más muestras, el {percent}% de {who} podría quedar en cualquier punto de {low}% a {high}%. Al menos 50 muestras, elegidas en todo el rango, dan una respuesta más firme.";
    plainAgreeNextPoor: "Next: go over the samples where {who} missed with the people who rate, make the categories clearer with example samples at each boundary, train, and repeat this study before relying on the ratings.", "Siguiente paso: revisa con quienes califican las muestras donde {who} falló, aclara las categorías con muestras de ejemplo en cada frontera, entrena, y repite este estudio antes de confiar en las calificaciones.";
    plainAgreeNextAcceptable: "Next: look at the samples where the answers differed, since they show which categories are easy to confuse, and agree on example samples at those boundaries.", "Siguiente paso: revisa las muestras donde las respuestas difirieron, porque muestran qué categorías se confunden fácilmente, y acuerden muestras de ejemplo en esas fronteras.";
    plainAgreeNextGood: "Next: the ratings can be trusted as they are; repeat this study when the people, the categories or the product change.", "Siguiente paso: se puede confiar en las calificaciones tal como están; repite este estudio cuando cambien las personas, las categorías o el producto.";

    // The details.
    detailsAgreeDesign: "Attribute agreement analysis of {rating}: {appraisers} appraisers × {n} samples × {m} trials, {k} categories ({order}). A sample is matched within an appraiser when all of the appraiser's trials agree, against the standard when every trial is the standard, between appraisers when every rating agrees, and for all appraisers against the standard when every rating is the standard. Each percent has Clopper and Pearson's exact {level} interval, one-sided where the percent is 0 or 100.", "Análisis de concordancia de atributos de {rating}: {appraisers} evaluadores × {n} muestras × {m} ensayos, {k} categorías ({order}). Una muestra coincide dentro de un evaluador cuando todos sus ensayos coinciden, contra el estándar cuando cada ensayo es el estándar, entre evaluadores cuando todas las calificaciones coinciden, y para todos contra el estándar cuando cada calificación es el estándar. Cada porcentaje tiene el intervalo exacto de Clopper y Pearson de {level}, unilateral donde el porcentaje es 0 o 100.";
    detailsAgreeOrdered: "ordered", "ordenadas";
    detailsAgreeNominal: "not ordered", "sin orden";
    detailsAgreeKappa: "Fleiss' kappa over n samples each rated m times, with x_ij the ratings of sample i in category j and p_j their share: κ = 1 − (nm² − ΣΣx_ij²)/(nm(m − 1)Σp_jq_j), and κ_j = 1 − Σx_ij(m − x_ij)/(nm(m − 1)p_jq_j) for one category; under no agreement beyond chance Var(κ_j) = 2/(nm(m − 1)) and Var(κ) = 2/(nm(m − 1)(Σp_jq_j)²)·[(Σp_jq_j)² − Σp_jq_j(q_j − p_j)], each tested by z = κ/SE against its upper tail. Within an appraiser m is the appraiser's trials; between appraisers, all {total} ratings of a sample. Against the standard each trial is paired with the standard (m = 2), the T kappas averaged and their variances summed over T².", "Kappa de Fleiss sobre n muestras calificadas m veces cada una, con x_ij las calificaciones de la muestra i en la categoría j y p_j su proporción: κ = 1 − (nm² − ΣΣx_ij²)/(nm(m − 1)Σp_jq_j), y κ_j = 1 − Σx_ij(m − x_ij)/(nm(m − 1)p_jq_j) para una categoría; sin concordancia más allá del azar Var(κ_j) = 2/(nm(m − 1)) y Var(κ) = 2/(nm(m − 1)(Σp_jq_j)²)·[(Σp_jq_j)² − Σp_jq_j(q_j − p_j)], cada uno probado con z = κ/EE contra su cola superior. Dentro de un evaluador m son sus ensayos; entre evaluadores, las {total} calificaciones de una muestra. Contra el estándar cada ensayo se empareja con el estándar (m = 2), las T kappas se promedian y sus varianzas se suman sobre T².";
    detailsAgreeOverall: "{what}: κ = {kappa}, SE = {se}, z = {z}, p = {p}.", "{what}: κ = {kappa}, EE = {se}, z = {z}, p = {p}.";
    detailsAgreeWhatAll: "All appraisers vs standard", "Todos los evaluadores contra el estándar";
    detailsAgreeWhatBetween: "Between appraisers", "Entre evaluadores";
    detailsAgreeWhatWho: "{who} vs standard", "{who} contra el estándar";
    detailsAgreeWhatSelf: "{who} within", "{who} dentro";
    detailsAgreeKendall: "For ordered categories, Kendall's coefficient of concordance of the k trials ranking the N samples, with mid-ranks for ties: W = (12ΣR_i² − 3k²N(N + 1)²)/(k²N(N² − 1) − kΣT_j), T_j = Σ(t³ − t) over each trial's ties, tested by χ² = k(N − 1)W on N − 1 degrees of freedom; and against the standard each trial's tau-b, (C − D)/√((N(N − 1)/2 − T_X)(N(N − 1)/2 − T_Y)), averaged over the k trials and tested by z = (τ̄ ∓ 2/(kN(N − 1)))·3√(kN(N − 1))/√(2(2N + 5)), the correction taking τ̄ toward 0 but no further, with the one-sided p-value P(Z ≥ z) against agreement no better than chance.", "Para categorías ordenadas, el coeficiente de concordancia de Kendall de los k ensayos que ordenan las N muestras, con rangos medios para los empates: W = (12ΣR_i² − 3k²N(N + 1)²)/(k²N(N² − 1) − kΣT_j), T_j = Σ(t³ − t) sobre los empates de cada ensayo, probado con χ² = k(N − 1)W con N − 1 grados de libertad; y contra el estándar el tau-b de cada ensayo, (C − D)/√((N(N − 1)/2 − T_X)(N(N − 1)/2 − T_Y)), promediado sobre los k ensayos y probado con z = (τ̄ ∓ 2/(kN(N − 1)))·3√(kN(N − 1))/√(2(2N + 5)), la corrección llevando τ̄ hacia 0 pero no más allá, con el valor p unilateral P(Z ≥ z) frente a una concordancia no mejor que el azar.";
    detailsAgreeReference: "Kappa follows Fleiss (1971, Psychological Bulletin 76) with the variances of Fleiss, Nee and Landis (1979), and Kendall's coefficients Kendall and Gibbons, Rank Correlation Methods; the rules of thumb (0.9 and 0.7) are conventions, and AIAG's MSA manual (4th ed.) reads a kappa above 0.75 as good agreement.", "Kappa sigue a Fleiss (1971, Psychological Bulletin 76) con las varianzas de Fleiss, Nee y Landis (1979), y los coeficientes de Kendall a Kendall y Gibbons, Rank Correlation Methods; las reglas prácticas (0.9 y 0.7) son convenciones, y el manual MSA de AIAG (4.ª ed.) lee una kappa mayor que 0.75 como buena concordancia.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// The overall kappa of an agreement entry.
fn overall(entry: &Value) -> Option<f64> {
    entry["kappa"].as_array().and_then(|rows| rows.last()).and_then(|row| f(&row["kappa"]))
}

/// The attribute agreement analysis.
pub fn story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let count = |n: f64| num("count", n);
    let pct = |x: f64| num("fixed2", x);
    let kap = |x: f64| num("fixed5", x);
    let names: Vec<Value> = meta["appraisers"].as_array().cloned().unwrap_or_default();
    let categories: Vec<Value> = meta["categories"].as_array().cloned().unwrap_or_default();
    let n = f(&value["samples"]).unwrap_or(f64::NAN);
    let m_trials = f(&value["trials"]).unwrap_or(f64::NAN);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let text = |key: &str| json!(meta[key].as_str().unwrap_or_default());
    let mut ask = vec![
        ("appraisers", count(names.len() as f64)),
        ("appraiser", text("appraiser")),
        ("n", count(n)),
        ("sample", text("sample")),
        ("k", count(categories.len() as f64)),
        ("rating", text("rating")),
        ("m", count(m_trials)),
    ];
    let has_standard = value["vsStandard"].is_array();
    if has_standard {
        ask.push(("standard", text("standard")));
    }
    plain.push(m(if has_standard { "plainAgreeAsk" } else { "plainAgreeAskNoStandard" }, &ask));
    // Each appraiser: the most and least consistent, with themselves and against the standard.
    let spread = |part: &str, one: &str, range: &str, all: &str| -> Option<Value> {
        let entries = value[part].as_array()?;
        let percents: Vec<f64> = entries.iter().map(|e| f(&e["percent"]).unwrap_or(f64::NAN)).collect();
        if entries.len() == 1 {
            return Some(m(one, &[("who", names.first()?.clone()), ("percent", pct(percents[0]))]));
        }
        let best = (0..percents.len()).max_by(|&a, &b| percents[a].total_cmp(&percents[b]))?;
        let worst = (0..percents.len()).min_by(|&a, &b| percents[a].total_cmp(&percents[b]))?;
        if percents[best] == percents[worst] {
            return Some(m(all, &[("percent", pct(percents[best]))]));
        }
        Some(m(
            range,
            &[("best", names[best].clone()), ("high", pct(percents[best])), ("worst", names[worst].clone()), ("low", pct(percents[worst]))],
        ))
    };
    let mut said = Vec::new();
    match spread("within", "plainAgreeSelfOne", "plainAgreeSelfRange", "plainAgreeSelfAll") {
        Some(sentence) => said.push(sentence),
        None => said.push(p("plainAgreeOnce")),
    }
    said.extend(spread("vsStandard", "plainAgreeRightOne", "plainAgreeRightRange", "plainAgreeRightAll"));
    plain.push(join(said));
    // All appraisers together.
    let between = &value["between"];
    let all = &value["allVsStandard"];
    if between.is_object() {
        let mut values = vec![
            ("matched", count(f(&between["matched"]).unwrap_or(f64::NAN))),
            ("n", count(n)),
            ("percent", pct(f(&between["percent"]).unwrap_or(f64::NAN))),
        ];
        if all.is_object() {
            values.push(("right", count(f(&all["matched"]).unwrap_or(f64::NAN))));
            values.push(("rightPercent", pct(f(&all["percent"]).unwrap_or(f64::NAN))));
            plain.push(m("plainAgreeTogetherRight", &values));
        } else {
            plain.push(m("plainAgreeTogether", &values));
        }
    }
    // Kappa: the headline score, then the weakest appraiser.
    // The headline's own Kendall coefficient, for ordered grades.
    let headline_entry = [all, between, &value["vsStandard"][0], &value["within"][0]].into_iter().find(|e| overall(e).is_some());
    let near = headline_entry.and_then(|e| f(&e["kendall"]["coef"])).filter(|_| meta["ordered"] == true);
    let headline: Option<(Value, f64)> = if let Some(k) = overall(all) {
        Some((p("plainAgreeKappaAll"), k))
    } else if let Some(k) = overall(between) {
        Some((p("plainAgreeKappaBetween"), k))
    } else if let Some(k) = value["vsStandard"].get(0).and_then(overall) {
        Some((m("plainAgreeKappaWho", &[("who", names[0].clone())]), k))
    } else {
        value["within"].get(0).and_then(overall).map(|k| (m("plainAgreeKappaSelf", &[("who", names[0].clone())]), k))
    };
    // The weakest appraiser's kappa: against the standard if there is one, else with themselves.
    let part = if has_standard { "vsStandard" } else { "within" };
    let weakest: Option<(usize, f64)> = value[part]
        .as_array()
        .and_then(|entries| entries.iter().enumerate().filter_map(|(i, e)| overall(e).map(|k| (i, k))).min_by(|a, b| a.1.total_cmp(&b.1)));
    let judged = weakest.map(|(_, k)| k).or(headline.as_ref().map(|(_, k)| *k));
    if let Some((what, kappa)) = &headline {
        let mut sentences = vec![m("plainAgreeKappa", &[("what", what.clone()), ("kappa", kap(*kappa))])];
        sentences.push(if *kappa >= VERY_GOOD {
            p("plainAgreeVeryGood")
        } else if *kappa >= ACCEPTABLE {
            p("plainAgreeAcceptable")
        } else if let Some(w) = near.filter(|&w| w >= NEAR_ORDER) {
            // Ordered grades missed mostly by one: Kendall's coefficient says so where kappa cannot.
            m("plainAgreePoorButNear", &[("kendall", kap(w))])
        } else {
            p("plainAgreePoor")
        });
        if let Some((i, k)) = weakest
            && names.len() > 1
            && k < VERY_GOOD
        {
            let key = if k < ACCEPTABLE && *kappa >= ACCEPTABLE { "plainAgreeWeakestPoor" } else { "plainAgreeWeakest" };
            sentences.push(m(key, &[("who", names[i].clone()), ("kappa", kap(k))]));
        }
        plain.push(join(sentences));
    }
    // Two categories: who passed what they should have failed, and the reverse.
    if categories.len() == 2 {
        let missed: Vec<Value> = value["vsStandard"]
            .as_array()
            .into_iter()
            .flatten()
            .zip(&names)
            .filter_map(|(entry, who)| {
                let d = &entry["disagreement"];
                let (a, b, mixed) = (f(&d["firstAsSecond"])?, f(&d["secondAsFirst"])?, f(&d["mixed"]));
                (a + b + mixed.unwrap_or(0.0) > 0.0).then(|| {
                    let mut values = vec![
                        ("who", who.clone()),
                        ("wrongFirst", count(a)),
                        ("wrongSecond", count(b)),
                        ("first", categories[0].clone()),
                        ("second", categories[1].clone()),
                    ];
                    match mixed {
                        Some(mixed) => {
                            values.push(("mixed", count(mixed)));
                            m("plainAgreeMissedMixed", &values)
                        }
                        None => m("plainAgreeMissed", &values),
                    }
                })
            })
            .collect();
        if !missed.is_empty() {
            plain.push(join(missed));
        }
    }
    // A small study: the widest interval of the appraisers' percents.
    if n < FEW_SAMPLES {
        let entries = value[part].as_array().cloned().unwrap_or_default();
        let widest = entries.iter().enumerate().max_by(|(_, a), (_, b)| {
            let width = |e: &Value| f(&e["upper"]).unwrap_or(0.0) - f(&e["lower"]).unwrap_or(0.0);
            width(a).total_cmp(&width(b))
        });
        if let Some((i, entry)) = widest {
            plain.push(m(
                "plainAgreeFew",
                &[
                    ("n", count(n)),
                    ("who", names[i].clone()),
                    ("percent", pct(f(&entry["percent"]).unwrap_or(f64::NAN))),
                    ("low", pct(f(&entry["lower"]).unwrap_or(f64::NAN))),
                    ("high", pct(f(&entry["upper"]).unwrap_or(f64::NAN))),
                ],
            ));
        }
    }
    // What to do next.
    plain.push(match (judged, weakest) {
        (Some(k), Some((i, _))) if k < ACCEPTABLE => m("plainAgreeNextPoor", &[("who", names[i].clone())]),
        (Some(k), None) if k < ACCEPTABLE => m("plainAgreeNextPoor", &[("who", list(names.clone()))]),
        (Some(k), _) if k < VERY_GOOD => p("plainAgreeNextAcceptable"),
        _ => p("plainAgreeNextGood"),
    });
    // The details.
    details.push(m(
        "detailsAgreeDesign",
        &[
            ("rating", text("rating")),
            ("appraisers", count(names.len() as f64)),
            ("n", count(n)),
            ("m", count(m_trials)),
            ("k", count(categories.len() as f64)),
            ("order", p(if meta["ordered"] == true { "detailsAgreeOrdered" } else { "detailsAgreeNominal" })),
            ("level", num("percent", f(&meta["level"]).unwrap_or(f64::NAN))),
        ],
    ));
    details.push(m("detailsAgreeKappa", &[("total", count(names.len() as f64 * m_trials))]));
    let mut overall_lines = Vec::new();
    let mut line = |what: Value, entry: &Value| {
        let Some(row) = entry["kappa"].as_array().and_then(|rows| rows.last()) else { return };
        if row["kappa"].is_null() {
            return;
        }
        overall_lines.push(m(
            "detailsAgreeOverall",
            &[
                ("what", what),
                ("kappa", kap(f(&row["kappa"]).unwrap_or(f64::NAN))),
                ("se", num("sig6", f(&row["se"]).unwrap_or(f64::NAN))),
                ("z", num("fixed4", f(&row["z"]).unwrap_or(f64::NAN))),
                ("p", super::p_shown(f(&row["p"]).unwrap_or(f64::NAN))),
            ],
        ));
    };
    for (entry, who) in value["within"].as_array().into_iter().flatten().zip(&names) {
        line(m("detailsAgreeWhatSelf", &[("who", who.clone())]), entry);
    }
    for (entry, who) in value["vsStandard"].as_array().into_iter().flatten().zip(&names) {
        line(m("detailsAgreeWhatWho", &[("who", who.clone())]), entry);
    }
    if between.is_object() {
        line(p("detailsAgreeWhatBetween"), between);
    }
    if all.is_object() {
        line(p("detailsAgreeWhatAll"), all);
    }
    if !overall_lines.is_empty() {
        details.push(join(overall_lines));
    }
    if meta["ordered"] == true {
        details.push(p("detailsAgreeKendall"));
    }
    details.push(p("detailsAgreeReference"));
    (plain, details)
}
