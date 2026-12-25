//! In plain words and The details for the correlogram of several variables (P10), with the words of
//! its map, tables and readings. (The correlogram of a time series is `correlogram.rs`.)

use serde_json::{Value, json};

use super::{cutoff, join, list, m, num, p};

words! {
    cmTitle: "Correlogram (Pearson)", "Correlograma (Pearson)";
    cmTitleSpearman: "Correlogram (Spearman)", "Correlograma (Spearman)";
    cmKey: "Orange for two that rise together, blue for one that falls as the other rises, pale near 0. Bold: the pair's own p-value is below {alpha}. A dot: it stays below {alpha} by Holm's method, which allows for every pair tested.",
        "Naranja para dos que suben juntas, azul para una que baja cuando la otra sube, pálido cerca de 0. Negrita: el valor p propio del par está por debajo de {alpha}. Un punto: sigue por debajo de {alpha} con el método de Holm, que toma en cuenta todos los pares probados.";
    // Tables.
    cmSummaryCaption: "The pairs as a whole", "Los pares en conjunto";
    cmPairs: "Pairs tested", "Pares probados";
    cmBelow: "P-value below {alpha}", "Valor p por debajo de {alpha}";
    cmExpected: "Expected by chance alone", "Esperados por puro azar";
    cmHolmBelow: "Holm's p-value below {alpha}", "Valor p de Holm por debajo de {alpha}";
    cmCritical: "Critical |r|", "|r| crítico";
    cmPairsCaption: "Every pair, the strongest first", "Todos los pares, primero el más fuerte";
    cmPairsCaptionFirst: "The {k} strongest of the {n} pairs", "Los {k} más fuertes de los {n} pares";
    cmInterval: "{level} CI for ρ", "IC de {level} para ρ";
    cmHolm: "Holm's p-value", "Valor p de Holm";
    // Readings.
    cmReadStrongest: "Strongest pair: {first} and {second}, r = {r} (p = {p}; Holm's p = {holm}).", "Par más fuerte: {first} y {second}, r = {r} (p = {p}; p de Holm = {holm}).";
    cmReadCount: "{k} of the {n} pairs have a p-value below {alpha}; with no correlation anywhere, about {expected} would by chance alone.",
        "{k} de los {n} pares tienen un valor p por debajo de {alpha}; sin ninguna correlación, cerca de {expected} lo tendrían por puro azar.";
    cmReadHolm: "Allowing for every pair tested, by Holm's method, {k} stay below {alpha}.", "Tomando en cuenta todos los pares probados, con el método de Holm, {k} siguen por debajo de {alpha}.";
    cmReadHolmNone: "Allowing for every pair tested, by Holm's method, none stays below {alpha}.", "Tomando en cuenta todos los pares probados, con el método de Holm, ninguno sigue por debajo de {alpha}.";
    cmReadCritical: "With {n} rows, a pair's own p-value is below {alpha} when |r| is above {r}.", "Con {n} filas, el valor p propio de un par está por debajo de {alpha} cuando |r| pasa de {r}.";
    cmReadRows: "Each pair uses the rows where both have a value, from {fewest} to {most} rows, so the pairs do not all rest on the same rows.",
        "Cada par usa las filas donde ambas tienen un valor, de {fewest} a {most} filas, así que no todos los pares descansan en las mismas filas.";
    cmReadNoPair: "Pairs with no correlation, for want of two rows with different values in both: {k}.", "Pares sin correlación, por falta de dos filas con valores distintos en ambas: {k}.";
    // In plain words.
    plainCmAsk: "Which of these {k} measurements move together? For every pair, this map gives their correlation, a number from minus 1 to 1 that tells how closely the two move together: near 1 both rise together, near minus 1 one falls as the other rises, and near 0 they show no steady link.",
        "¿Cuáles de estas {k} mediciones se mueven juntas? Para cada par, este mapa da su correlación, un número de menos 1 a 1 que dice qué tanto se mueven juntas las dos: cerca de 1 ambas suben a la vez, cerca de menos 1 una baja cuando la otra sube, y cerca de 0 no muestran un vínculo constante.";
    plainCmSpearman: "It works on the order of the values, from smallest to largest, rather than on the values themselves, so a few extreme values weigh less.",
        "Trabaja con el orden de los valores, del menor al mayor, y no con los valores mismos, así que unos pocos valores extremos pesan menos.";
    plainCmUp: "{first} and {second} ({r}, rising together)", "{first} y {second} ({r}, suben juntas)";
    plainCmDown: "{first} and {second} ({r}, one falling as the other rises)", "{first} y {second} ({r}, una baja cuando la otra sube)";
    plainCmHoldOne: "One link stands even after allowing for the {n} pairs looked at: {list}.", "Un vínculo se sostiene aun tomando en cuenta los {n} pares revisados: {list}.";
    plainCmHold: "{k} links stand even after allowing for the {n} pairs looked at: {list}.", "{k} vínculos se sostienen aun tomando en cuenta los {n} pares revisados: {list}.";
    plainCmHoldMany: "{k} links stand even after allowing for the {n} pairs looked at, the strongest of them {list}.", "{k} vínculos se sostienen aun tomando en cuenta los {n} pares revisados, los más fuertes de ellos {list}.";
    plainCmHoldNone: "No link stands once the {n} pairs looked at are allowed for: the data give no good reason to say that any two of these move together. That is not proof that none do.",
        "Ningún vínculo se sostiene al tomar en cuenta los {n} pares revisados: los datos no dan una buena razón para decir que dos de estas se mueven juntas. Eso no prueba que ninguna lo haga.";
    plainCmHoldNoneFirst: "The strongest pair is {pair}.", "El par más fuerte es {pair}.";
    plainCmLuck: "Why allow for that? Looking at many pairs is like buying many raffle tickets: with a cutoff of {cutoff}, about {expected} of {n} pairs would look linked by luck alone even if nothing were. Here {k} pairs pass the cutoff on their own.",
        "¿Por qué tomarlo en cuenta? Revisar muchos pares es como comprar muchos boletos de rifa: con un umbral de {cutoff}, cerca de {expected} de {n} pares parecerían vinculados por puro azar aunque no hubiera nada. Aquí {k} pares pasan el umbral por sí solos.";
    plainCmLuckOne: "Why allow for that? Looking at many pairs is like buying many raffle tickets: with a cutoff of {cutoff}, about {expected} of {n} pairs would look linked by luck alone even if nothing were. Here 1 pair passes the cutoff on its own.",
        "¿Por qué tomarlo en cuenta? Revisar muchos pares es como comprar muchos boletos de rifa: con un umbral de {cutoff}, cerca de {expected} de {n} pares parecerían vinculados por puro azar aunque no hubiera nada. Aquí 1 par pasa el umbral por sí solo.";
    plainCmLeadsOne: "One of them passes it only on its own: {list}. Treat it as a lead to check with new data, not as a finding.",
        "Uno de ellos lo pasa solo por sí mismo: {list}. Tómalo como una pista que revisar con datos nuevos, no como un hallazgo.";
    plainCmLeads: "Some of them pass it only on their own: {list}. Treat these as leads to check with new data, not as findings.",
        "Algunos lo pasan solo por sí mismos: {list}. Tómalos como pistas que revisar con datos nuevos, no como hallazgos.";
    plainCmSinglePass: "The data give good reason to conclude that {pair} are linked: a link this strong would turn up {chance} by luck alone.",
        "Los datos dan buenas razones para concluir que hay un vínculo entre {pair}: uno así de fuerte aparecería {chance} por puro azar.";
    plainCmSingleFail: "The link between {pair} is no more than luck could give: one this strong would turn up {chance} by luck alone. That is not proof that there is none.",
        "El vínculo entre {pair} no es más de lo que podría dar el azar: uno así de fuerte aparecería {chance} por puro azar. Eso no prueba que no lo haya.";
    plainCmSmall: "With only {n} rows, just a link stronger than {r} can be told from luck, so weak ones stay hidden.",
        "Con solo {n} filas, únicamente un vínculo más fuerte que {r} se distingue del azar, así que los débiles quedan ocultos.";
    plainCmReach: "With {n} rows, a link weaker than {r} cannot be told from luck.", "Con {n} filas, un vínculo más débil que {r} no se distingue del azar.";
    plainCmNone: "No pair could be tested: each needs at least 3 rows with values in both that are not all the same.",
        "No se pudo probar ningún par: cada uno necesita al menos 3 filas con valores en ambas que no sean todos iguales.";
    plainCmNext: "Moving together does not say that one causes the other: a third thing may drive both. Next: draw a scatterplot of each strong pair, since a curve or a few odd points can make or hide a link, and then change one on purpose to see whether the other follows.",
        "Moverse juntas no dice que una cause la otra: una tercera cosa puede mover a ambas. Siguiente paso: haz una gráfica de dispersión de cada par fuerte, pues una curva o unos pocos puntos raros pueden crear o esconder un vínculo, y luego cambia una a propósito para ver si la otra la sigue.";
    // The details.
    detailsCmPearson: "Pearson's r for each pair, r = Σ(x − x̄)(y − ȳ)/√(Σ(x − x̄)²·Σ(y − ȳ)²), on the rows where both columns have a value ({rows}).",
        "r de Pearson de cada par, r = Σ(x − x̄)(y − ȳ)/√(Σ(x − x̄)²·Σ(y − ȳ)²), en las filas donde ambas columnas tienen valor ({rows}).";
    detailsCmSpearman: "Spearman's ρ for each pair: Pearson's r of the ranks, ties taking their mean rank, on the rows where both columns have a value ({rows}).",
        "ρ de Spearman de cada par: la r de Pearson de los rangos, los empates tomando su rango medio, en las filas donde ambas columnas tienen valor ({rows}).";
    cmRowsAll: "{n} for every pair", "{n} en todos los pares";
    cmRowsRange: "from {fewest} to {most}", "de {fewest} a {most}";
    detailsCmTest: "Each p-value is two-sided, from t = r√((n − 2)/(1 − r²)) on n − 2 degrees of freedom, and each interval from Fisher's z, as Correlation gives them. It assumes the rows are independent of each other and, for Pearson's r, roughly normal pairs.",
        "Cada valor p es bilateral, de t = r√((n − 2)/(1 − r²)) con n − 2 grados de libertad, y cada intervalo de la z de Fisher, como los da Correlación. Supone que las filas son independientes entre sí y, para la r de Pearson, pares aproximadamente normales.";
    detailsCmCritical: "The critical |r| solves that test at α = {alpha}: r* = t/√(t² + n − 2) with t = t(1 − α/2; n − 2), which gives {r} for n = {n}.",
        "El |r| crítico resuelve esa prueba en α = {alpha}: r* = t/√(t² + n − 2) con t = t(1 − α/2; n − 2), que da {r} para n = {n}.";
    detailsCmExpected: "If every ρ were 0, the expected number of the {m} tests below α is m·α = {expected}, whatever the dependence among the pairs, which share variables; how much the count varies about it does depend on that dependence.",
        "Si toda ρ fuera 0, el número esperado de las {m} pruebas por debajo de α es m·α = {expected}, sea cual sea la dependencia entre los pares, que comparten variables; cuánto varía el conteo a su alrededor sí depende de ella.";
    detailsCmHolm: "Holm's step-down p-values hold the chance of even one false finding among the {m} pairs at α under any dependence: with the p-values sorted, p̃₍ᵢ₎ = max over j ≤ i of min((m − j + 1)·p₍ⱼ₎, 1). They are never larger than Bonferroni's m·p.",
        "Los valores p escalonados de Holm mantienen en α la probabilidad de siquiera un hallazgo falso entre los {m} pares bajo cualquier dependencia: con los valores p ordenados, p̃₍ᵢ₎ = máximo sobre j ≤ i de mín((m − j + 1)·p₍ⱼ₎, 1). Nunca son mayores que los m·p de Bonferroni.";
    detailsCmCluster: "Clustered order: average linkage on the distances 1 − r (a pair with no r counts as r = 0), drawn in the dendrogram's order, so variables that rise together sit side by side.",
        "Orden agrupado: enlace promedio sobre las distancias 1 − r (un par sin r cuenta como r = 0), dibujado en el orden del dendrograma, así que las variables que suben juntas quedan una junto a otra.";
    detailsCmBands: "The color bands are fixed, parted at ±0.2, ±0.4, ±0.6 and ±0.8, so two correlograms can be compared.", "Las bandas de color son fijas, separadas en ±0.2, ±0.4, ±0.6 y ±0.8, así que dos correlogramas se pueden comparar.";
    detailsCmReference: "References: Holm, \"A Simple Sequentially Rejective Multiple Test Procedure\", Scandinavian Journal of Statistics 6 (1979), 65–70; Friendly, \"Corrgrams: Exploratory Displays for Correlation Matrices\", The American Statistician 56 (2002), 316–324.",
        "Referencias: Holm, \"A Simple Sequentially Rejective Multiple Test Procedure\", Scandinavian Journal of Statistics 6 (1979), 65–70; Friendly, \"Corrgrams: Exploratory Displays for Correlation Matrices\", The American Statistician 56 (2002), 316–324.";
    // Glossary.
    glossaryCmHolm: "the p-value after allowing for every pair tested: below the level of significance, the pair would count as a finding even among so many.",
        "el valor p después de tomar en cuenta todos los pares probados: por debajo del nivel de significancia, el par contaría como hallazgo aun entre tantos.";
    glossaryCmExpected: "how many pairs would fall below the level of significance if nothing were correlated: the number of pairs times the level.",
        "cuántos pares quedarían por debajo del nivel de significancia si nada estuviera correlacionado: el número de pares por el nivel.";
    glossaryCmCritical: "the smallest correlation, up or down, that this many rows can tell from 0 for one pair looked at alone.",
        "la menor correlación, hacia arriba o hacia abajo, que esta cantidad de filas distingue de 0 para un par visto por sí solo.";
    glossaryCmCluster: "variables that rise together are drawn side by side, so blocks of color come together.",
        "las variables que suben juntas se dibujan una junto a otra, para que los bloques de color se reúnan.";
}

/// How many pairs a sentence names.
const NAMED: usize = 5;

/// In plain words and The details of a correlogram.
pub fn correlation_map_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let empty = Vec::new();
    let pairs = value["pairs"].as_array().unwrap_or(&empty);
    let count = |key: &str| value[key].as_u64().unwrap_or(0);
    let counts = |n: u64| num("count", n as f64);
    let alpha = crate::scripts::correlation_map::alpha_of(meta).unwrap_or(0.05);
    let spearman = meta["method"] == "spearman";
    let name = |index: &Value| json!(index.as_u64().and_then(|i| meta["names"][i as usize].as_str()).unwrap_or_default());
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let said = |i: usize| {
        let r = number(&pairs[i]["r"]);
        m(
            if r < 0.0 { "plainCmDown" } else { "plainCmUp" },
            &[("first", name(&pairs[i]["first"])), ("second", name(&pairs[i]["second"])), ("r", num("fixed4", r))],
        )
    };
    let ranked = crate::scripts::correlation_map::strongest(pairs);
    let below = |i: usize, key: &str| pairs[i][key].as_f64().is_some_and(|p| p < alpha);
    let holding: Vec<usize> = ranked.iter().copied().filter(|&i| below(i, "holm")).collect();
    let leads: Vec<usize> = ranked.iter().copied().filter(|&i| below(i, "p") && !below(i, "holm")).collect();
    let (tested, significant) = (count("tested"), count("significant"));
    let (fewest, most) = (count("fewest"), count("most"));
    let critical = pairs.iter().map(|pair| number(&pair["critical"])).find(|r| r.is_finite());

    let mut plain = Vec::new();
    let mut ask = vec![m("plainCmAsk", &[("k", counts(meta["names"].as_array().map_or(0, Vec::len) as u64))])];
    if spearman {
        ask.push(p("plainCmSpearman"));
    }
    plain.push(join(ask));
    if tested == 0 {
        plain.push(p("plainCmNone"));
    } else if tested == 1 {
        let only = (0..pairs.len()).find(|&i| pairs[i]["p"].is_number()).unwrap_or(0);
        plain.push(m(
            if below(only, "p") { "plainCmSinglePass" } else { "plainCmSingleFail" },
            &[("pair", said(only)), ("chance", super::chance(number(&pairs[only]["p"])))],
        ));
    } else {
        let named = |pairs: &[usize]| list(pairs.iter().take(NAMED).map(|&i| said(i)).collect());
        plain.push(match holding.len() {
            0 => join(vec![
                m("plainCmHoldNone", &[("n", counts(tested))]),
                ranked.first().map_or_else(|| p("plainEmpty"), |&i| m("plainCmHoldNoneFirst", &[("pair", said(i))])),
            ]),
            k => m(
                match k {
                    1 => "plainCmHoldOne",
                    _ if k <= NAMED => "plainCmHold",
                    _ => "plainCmHoldMany",
                },
                &[("k", counts(k as u64)), ("n", counts(tested)), ("list", named(&holding))],
            ),
        });
        let mut luck = vec![m(
            if significant == 1 { "plainCmLuckOne" } else { "plainCmLuck" },
            &[
                ("cutoff", cutoff(alpha)),
                ("expected", num("sig2", number(&value["expected"]))),
                ("n", counts(tested)),
                ("k", counts(significant)),
            ],
        )];
        match leads.len() {
            0 => {}
            1 => luck.push(m("plainCmLeadsOne", &[("list", named(&leads))])),
            _ => luck.push(m("plainCmLeads", &[("list", named(&leads))])),
        }
        plain.push(join(luck));
    }
    if fewest == most
        && let Some(r) = critical
    {
        plain.push(m(if most < 15 { "plainCmSmall" } else { "plainCmReach" }, &[("n", counts(most)), ("r", num("fixed4", r))]));
    }
    plain.push(p("plainCmNext"));

    let rows = if fewest == most {
        m("cmRowsAll", &[("n", counts(most))])
    } else {
        m("cmRowsRange", &[("fewest", counts(fewest)), ("most", counts(most))])
    };
    let mut details =
        vec![join(vec![m(if spearman { "detailsCmSpearman" } else { "detailsCmPearson" }, &[("rows", rows)]), p("detailsCmTest")])];
    if fewest == most
        && let Some(r) = critical
    {
        details.push(m("detailsCmCritical", &[("alpha", num("number", alpha)), ("r", num("fixed4", r)), ("n", counts(most))]));
    }
    if tested > 0 {
        details.push(m("detailsCmExpected", &[("m", counts(tested)), ("expected", num("sig4", number(&value["expected"])))]));
        details.push(m("detailsCmHolm", &[("m", counts(tested))]));
    }
    if meta["order"] == "cluster" {
        details.push(p("detailsCmCluster"));
    }
    details.push(join(vec![p("detailsCmBands"), p("detailsCmReference")]));
    (plain, details)
}
