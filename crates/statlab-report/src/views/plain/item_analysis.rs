//! In plain words and The details for item analysis (P9), with the words of its tables and
//! readings.

use serde_json::{Value, json};

use super::{join, list, m, num, p};

words! {
    // Tables.
    itemAlphaTable: "Cronbach's alpha", "Alfa de Cronbach";
    itemStatistic: "Statistic", "Estadístico";
    itemValue: "Value", "Valor";
    itemAlpha: "Cronbach's alpha", "Alfa de Cronbach";
    itemAlphaStandardizedItems: "Cronbach's alpha (standardized items)", "Alfa de Cronbach (ítems estandarizados)";
    itemStandardizedAlpha: "Standardized alpha", "Alfa estandarizado";
    itemMeanCorrelation: "Mean correlation between items", "Correlación media entre ítems";
    itemStatsCaption: "Item and total statistics ({n} rows)", "Estadísticas de ítems y del total ({n} filas)";
    itemVariable: "Variable", "Variable";
    itemMean: "Mean", "Media";
    itemSd: "StDev", "Desv.Est.";
    itemTotal: "Total", "Total";
    itemOmittedCaption: "Omitted item statistics", "Estadísticas con cada ítem omitido";
    itemOmitted: "Omitted item", "Ítem omitido";
    itemAdjMean: "Adj. total mean", "Media del total ajustado";
    itemAdjSd: "Adj. total StDev", "Desv.Est. del total ajustado";
    itemAdjCorrelation: "Item-adj. total corr.", "Corr. ítem-total ajustado";
    itemSmc: "Squared multiple corr.", "Corr. múltiple al cuadrado";
    itemAlphaWithout: "Cronbach's alpha", "Alfa de Cronbach";
    itemRaises: "Raises alpha", "Sube el alfa";
    itemRaisesMark: "yes", "sí";
    itemCorrelationMatrix: "Correlation matrix", "Matriz de correlación";
    itemCovarianceMatrix: "Covariance matrix", "Matriz de covarianza";
    // Glossary.
    glossaryItemAlpha: "Cronbach's (1951) α = k/(k − 1)·(1 − Σ sᵢ²/s_T²): how far the items vary together, from the share of the total's variance that is not the items' own; 0.7 or more is the usual bar for adding them into one score.", "α de Cronbach (1951) = k/(k − 1)·(1 − Σ sᵢ²/s_T²): cuánto varían juntos los ítems, a partir de la parte de la varianza del total que no es propia de cada ítem; 0.7 o más es el umbral habitual para sumarlos en una sola puntuación.";
    glossaryItemAdjCorrelation: "the correlation of an item with the sum of the other items; a low or negative one marks an item that does not measure what the rest do.", "la correlación de un ítem con la suma de los demás ítems; una baja o negativa señala un ítem que no mide lo mismo que el resto.";
    glossaryItemSmc: "R² of an item regressed on all the other items: how much of it the others predict together.", "R² de un ítem en regresión sobre todos los demás ítems: cuánto de él predicen los otros juntos.";
    glossaryItemStandardizedAlpha: "k·r̄/(1 + (k − 1)·r̄), r̄ the mean correlation between distinct items: alpha of the items each standardized first.", "k·r̄/(1 + (k − 1)·r̄), con r̄ la correlación media entre ítems distintos: el alfa de los ítems estandarizados primero.";
    // Readings.
    itemReadAlpha: "Cronbach's alpha = {alpha}; standardized alpha = {standardized}.", "Alfa de Cronbach = {alpha}; alfa estandarizado = {standardized}.";
    itemReadRaise: "Leaving out {items} raises alpha.", "Omitir {items} sube el alfa.";
    itemReadNegative: "{items}: negative item-adjusted total correlation (reverse-scored?).", "{items}: correlación ítem-total ajustado negativa (¿puntuado al revés?).";
    itemReadUnrelated: "{items}: item-adjusted total correlation below 0 but within chance of 0 (the item does not follow the others).", "{items}: correlación ítem-total ajustado menor que 0 pero dentro del azar alrededor de 0 (el ítem no sigue a los demás).";

    // In plain words.
    plainItemIntro: "Item analysis asks whether the {k} items, answered in {n} rows, measure the same thing well enough to be added up into one score. Its main number is a consistency score: it is high when a row that is high on one item tends to be high on the others too. It runs up to 1, and 0.7 or more is the usual bar for adding the items up.", "El análisis de ítems pregunta si los {k} ítems, respondidos en {n} filas, miden lo mismo lo bastante bien como para sumarlos en una sola puntuación. Su número principal es una puntuación de consistencia: es alta cuando una fila alta en un ítem tiende a ser alta también en los demás. Llega hasta 1, y 0.7 o más es el umbral habitual para sumar los ítems.";
    plainItemStandardized: "Each item was first put on the same footing, so an item answered on a wider scale does not count for more.", "Primero cada ítem se puso en pie de igualdad, así que un ítem respondido en una escala más amplia no cuenta más.";
    plainItemScore: "The consistency score is {alpha}, which is {verdict}.", "La puntuación de consistencia es {alpha}, lo que es {verdict}.";
    plainItemScoreNegative: "The consistency score is {alpha}, below 0: some items run against the others, so as they stand they cannot be added up.", "La puntuación de consistencia es {alpha}, menor que 0: algunos ítems van en contra de los demás, así que tal como están no se pueden sumar.";
    plainItemVeryHigh: "very high; the items may even repeat one another", "muy alto; los ítems hasta podrían repetirse entre sí";
    plainItemGood: "good", "bueno";
    plainItemAcceptable: "acceptable", "aceptable";
    plainItemQuestionable: "questionable", "dudoso";
    plainItemPoor: "poor", "pobre";
    plainItemTooLow: "too low to add these items into one score", "demasiado bajo para sumar estos ítems en una sola puntuación";
    plainItemRaise: "Leaving out {item} would raise the score to {to}: its answers follow the total of the other items only weakly ({corr} on a scale where 1 means they rise and fall together exactly).", "Omitir {item} subiría la puntuación a {to}: sus respuestas siguen al total de los demás ítems solo débilmente ({corr} en una escala donde 1 significa que suben y bajan juntos exactamente).";
    plainItemAgainst: "{item} runs against the other items: rows high on it tend to be low on the rest. It is probably worded or scored the other way round; reverse its scale before adding it in.", "{item} va en contra de los demás ítems: las filas altas en él tienden a ser bajas en el resto. Probablemente está redactado o puntuado al revés; invierte su escala antes de sumarlo.";
    plainItemUnrelated: "{item} does not follow the other items: on a scale where 1 means they rise and fall together exactly, it sits at {corr}, a little below 0 but no further than chance alone puts an item that has nothing to do with the rest. Turning its scale round would not help; it seems to measure something else.", "{item} no sigue a los demás ítems: en una escala donde 1 significa que suben y bajan juntos exactamente, queda en {corr}, algo menor que 0 pero no más lejos de lo que el azar pone a un ítem que nada tiene que ver con el resto. Darle la vuelta a su escala no ayudaría; parece medir otra cosa.";
    plainItemScoreApart: "The consistency score is {alpha}, below 0: the items do not hang together at all, so as they stand they cannot be added up.", "La puntuación de consistencia es {alpha}, menor que 0: los ítems no tienen nada en común, así que tal como están no se pueden sumar.";
    plainItemNextApart: "Next: check that these items are meant to measure one thing. As they stand they do not, and turning an item's scale round will not change that.", "Siguiente: comprueba que estos ítems deban medir una sola cosa. Tal como están no lo hacen, y darle la vuelta a la escala de un ítem no lo cambiará.";
    plainItemNoRaise: "Leaving out any one item would not raise the score, so every item pulls its weight.", "Omitir cualquier ítem no subiría la puntuación, así que cada ítem aporta lo suyo.";
    plainItemLeftOut: "{count} rows had a missing answer and were left out.", "{count} filas tenían una respuesta faltante y se dejaron fuera.";
    plainItemLeftOutOne: "One row had a missing answer and was left out.", "Una fila tenía una respuesta faltante y se dejó fuera.";
    plainItemFew: "With only {n} rows, the score could move noticeably with other rows.", "Con solo {n} filas, la puntuación podría moverse notablemente con otras filas.";
    plainItemNextFix: "Next: read the wording of {items}, decide whether to fix, reverse or drop it, and run the analysis again.", "Siguiente: lee la redacción de {items}, decide si corregirlo, invertirlo o quitarlo, y repite el análisis.";
    plainItemNextUse: "Next: add the items up into one score and use it.", "Siguiente: suma los ítems en una sola puntuación y úsala.";
    plainItemNextLow: "Next: look at the items whose answers follow the others least, and reword or replace them before adding the items up.", "Siguiente: mira los ítems cuyas respuestas siguen menos a los demás, y reescríbelos o reemplázalos antes de sumar los ítems.";

    // The details.
    detailsItemAlpha: "Cronbach's (1951) α = k/(k − 1)·(1 − Σsᵢ²/s_T²) = {k}/{km1}·(1 − {sum}/{total}) = {alpha}, over {n} complete rows (listwise deletion; {left} left out).", "α de Cronbach (1951) = k/(k − 1)·(1 − Σsᵢ²/s_T²) = {k}/{km1}·(1 − {sum}/{total}) = {alpha}, en {n} filas completas (eliminación por lista; {left} fuera).";
    detailsItemStandardized: "Standardized α = k·r̄/(1 + (k − 1)·r̄) = {standardized}, with r̄ = {rbar} the mean correlation between distinct items.", "α estandarizado = k·r̄/(1 + (k − 1)·r̄) = {standardized}, con r̄ = {rbar} la correlación media entre ítems distintos.";
    detailsItemStandardizedItems: "The items were standardized first, so the covariances are the correlations and α is the standardized α.", "Los ítems se estandarizaron primero, así que las covarianzas son las correlaciones y α es el α estandarizado.";
    detailsItemOmitted: "For each item left out: the adjusted total is the sum of the other items; the item-adjusted total correlation is the item's correlation with it; the squared multiple correlation is R² of the item regressed on the other items (least squares on a double-double QR); and α is that of the other k − 1 items. An item is marked when leaving it out raises α.", "Para cada ítem omitido: el total ajustado es la suma de los demás ítems; la correlación ítem-total ajustado es la correlación del ítem con él; la correlación múltiple al cuadrado es el R² del ítem en regresión sobre los demás ítems (mínimos cuadrados con una QR doble-doble); y α es el de los otros k − 1 ítems. Se marca un ítem cuando omitirlo sube α.";
    detailsItemRules: "George and Mallery's (2003) rule of thumb reads α above 0.9 as excellent, 0.8 good, 0.7 acceptable, 0.6 questionable and 0.5 poor. α rises with the number of items, and it equals the reliability only when every item measures one trait with equal loadings (tau-equivalence); otherwise it is a lower bound.", "La regla práctica de George y Mallery (2003) lee α mayor que 0.9 como excelente, 0.8 bueno, 0.7 aceptable, 0.6 dudoso y 0.5 pobre. α crece con el número de ítems, y es igual a la confiabilidad solo cuando cada ítem mide un mismo rasgo con cargas iguales (tau-equivalencia); si no, es una cota inferior.";
    detailsItemReference: "Cronbach, Psychometrika 16 (1951), 297–334; Nunnally and Bernstein, Psychometric Theory, 3rd ed., 1994, chapter 7.", "Cronbach, Psychometrika 16 (1951), 297–334; Nunnally y Bernstein, Psychometric Theory, 3.ª ed., 1994, capítulo 7.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn name(meta: &Value, j: usize) -> Value {
    meta["names"].get(j).cloned().unwrap_or_else(|| json!(format!("C{}", j + 1)))
}

/// Whether an item-adjusted total correlation r from n rows is clearly below 0: at most −0.2 and
/// at least two of its standard errors under no relation, 1/√n, below it (r·√n ≤ −2), which
/// items unrelated to the others pass only about once in 40. Only these are read as scored the
/// other way round.
fn clearly_against(r: f64, n: f64) -> bool {
    r <= -0.2 && r * n.sqrt() <= -2.0
}

/// The items whose item-adjusted total correlation is clearly below 0.
fn against(value: &Value) -> Vec<usize> {
    let n = f(&value["n"]);
    value["omitted"].as_array().map(|o| (0..o.len()).filter(|&i| clearly_against(f(&o[i]["correlation"]), n)).collect()).unwrap_or_default()
}

/// The items whose item-adjusted total correlation is below 0 but not clearly.
fn unrelated(value: &Value) -> Vec<usize> {
    let n = f(&value["n"]);
    value["omitted"]
        .as_array()
        .map(|o| {
            (0..o.len())
                .filter(|&i| {
                    let r = f(&o[i]["correlation"]);
                    r < 0.0 && !clearly_against(r, n)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn raises(value: &Value) -> Vec<usize> {
    value["raise"].as_array().map(|r| r.iter().filter_map(Value::as_u64).map(|i| i as usize).collect()).unwrap_or_default()
}

/// The readings of item analysis.
pub fn item_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let mut out = vec![m(
        "itemReadAlpha",
        &[("alpha", num("fixed4", f(&value["alpha"]))), ("standardized", num("fixed4", f(&value["standardizedAlpha"])))],
    )];
    let raise = raises(value);
    if !raise.is_empty() {
        out.push(m("itemReadRaise", &[("items", list(raise.iter().map(|&i| name(meta, i)).collect()))]));
    }
    let negative = against(value);
    if !negative.is_empty() {
        out.push(m("itemReadNegative", &[("items", list(negative.iter().map(|&i| name(meta, i)).collect()))]));
    }
    let weak = unrelated(value);
    if !weak.is_empty() {
        out.push(m("itemReadUnrelated", &[("items", list(weak.iter().map(|&i| name(meta, i)).collect()))]));
    }
    out
}

/// In plain words and The details of item analysis.
pub fn item_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let alpha = f(&value["alpha"]);
    let k = f(&value["k"]);
    let n = f(&value["n"]);
    let standardize = value["standardize"] == json!(true);
    let mut intro = vec![m("plainItemIntro", &[("k", num("count", k)), ("n", num("count", n))])];
    if standardize {
        intro.push(p("plainItemStandardized"));
    }
    let mut plain = vec![join(intro)];

    let negative = against(value);
    let weak = unrelated(value);
    let apart = alpha < 0.0 && negative.is_empty();
    plain.push(if apart {
        m("plainItemScoreApart", &[("alpha", num("fixed4", alpha))])
    } else if alpha < 0.0 {
        m("plainItemScoreNegative", &[("alpha", num("fixed4", alpha))])
    } else {
        let verdict = match alpha {
            a if a >= 0.9 => "plainItemVeryHigh",
            a if a >= 0.8 => "plainItemGood",
            a if a >= 0.7 => "plainItemAcceptable",
            a if a >= 0.6 => "plainItemQuestionable",
            a if a >= 0.5 => "plainItemPoor",
            _ => "plainItemTooLow",
        };
        m("plainItemScore", &[("alpha", num("fixed4", alpha)), ("verdict", p(verdict))])
    });

    // The items that pull the score down.
    let omitted = value["omitted"].as_array().cloned().unwrap_or_default();
    let raise = raises(value);
    let mut items = Vec::new();
    for &i in &raise {
        if negative.contains(&i) || weak.contains(&i) {
            continue;
        }
        items.push(m(
            "plainItemRaise",
            &[
                ("item", name(meta, i)),
                ("to", num("fixed4", f(&omitted[i]["alpha"]))),
                ("corr", num("fixed4", f(&omitted[i]["correlation"]))),
            ],
        ));
    }
    for &i in &negative {
        items.push(m("plainItemAgainst", &[("item", name(meta, i))]));
    }
    for &i in &weak {
        items.push(m("plainItemUnrelated", &[("item", name(meta, i)), ("corr", num("fixed4", f(&omitted[i]["correlation"])))]));
    }
    if items.is_empty() {
        items.push(p("plainItemNoRaise"));
    }
    match value["leftOut"].as_u64().unwrap_or(0) {
        0 => {}
        1 => items.push(p("plainItemLeftOutOne")),
        count => items.push(m("plainItemLeftOut", &[("count", num("count", count as f64))])),
    }
    if n < 30.0 {
        items.push(m("plainItemFew", &[("n", num("count", n))]));
    }
    plain.push(join(items));

    let mut flagged: Vec<usize> = raise.clone();
    for i in negative.into_iter().chain(weak) {
        if !flagged.contains(&i) {
            flagged.push(i);
        }
    }
    flagged.sort_unstable();
    plain.push(if apart {
        p("plainItemNextApart")
    } else if !flagged.is_empty() {
        m("plainItemNextFix", &[("items", list(flagged.iter().map(|&i| name(meta, i)).collect()))])
    } else if alpha >= 0.7 {
        p("plainItemNextUse")
    } else {
        p("plainItemNextLow")
    });

    // The details.
    let kk = k as usize;
    let (sum, total) = if standardize {
        (k, f(&value["totalSd"]).powi(2))
    } else {
        let sum: f64 = (0..kk).map(|j| f(&value["covariance"][j][j])).sum();
        (sum, f(&value["totalSd"]).powi(2))
    };
    let mut details = vec![m(
        "detailsItemAlpha",
        &[
            ("k", num("count", k)),
            ("km1", num("count", k - 1.0)),
            ("sum", num("sig6", sum)),
            ("total", num("sig6", total)),
            ("alpha", num("sig6", alpha)),
            ("n", num("count", n)),
            ("left", num("count", f(&value["leftOut"]))),
        ],
    )];
    details.push(m(
        "detailsItemStandardized",
        &[("standardized", num("sig6", f(&value["standardizedAlpha"]))), ("rbar", num("sig6", f(&value["meanCorrelation"])))],
    ));
    if standardize {
        details.push(p("detailsItemStandardizedItems"));
    }
    details.push(p("detailsItemOmitted"));
    details.push(p("detailsItemRules"));
    details.push(p("detailsItemReference"));
    (plain, details)
}
