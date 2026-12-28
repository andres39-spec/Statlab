//! In plain words and The details for Analyze screening design (P11), with the words of its tables and
//! readings: how the terms were chosen, which stand out, and which effects left out they look like.

use serde_json::{Value, json};

use super::factorial::{factor_names, term_label, term_of};
use super::fit_regression::{plain_term, selection_readings, selection_story, unusual_plain};
use super::{cutoff, join, list, m, num, p};

/// The most effects In plain words names in a list.
const MOST_NAMED: usize = 8;

words! {
    // Tables.
    scrSquares: "  Squares", "  Cuadrados";
    scrCandidates: "Terms to choose among", "Términos entre los que elegir";
    scrChosen: "Terms chosen", "Términos elegidos";
    scrAlikeCaption: "Look-alikes: the effect left out that each term is most correlated with", "Parecidos: el efecto excluido con el que más se correlaciona cada término";
    scrAlike: "Looks like", "Se parece a";
    scrCorrelation: "Correlation", "Correlación";
    // Readings.
    scrCodedNote: "The coefficients are in coded units, −1 at each factor's low level, 0 halfway and +1 at its high. A main effect is twice its coefficient, the change in the mean response from low to high; a square's coefficient is how far the mean of the two ends stands above the middle.",
        "Los coeficientes están en unidades codificadas, −1 en el nivel bajo de cada factor, 0 a la mitad y +1 en el alto. Un efecto principal es el doble de su coeficiente, el cambio en la respuesta media de bajo a alto; el coeficiente de un cuadrado es cuánto queda la media de los dos extremos por encima del medio.";
    scrAlikeReading: "Some terms fitted are correlated with effects left out ({terms}), so part of what they show may belong to those.",
        "Algunos términos ajustados están correlacionados con efectos excluidos ({terms}), así que parte de lo que muestran puede ser de esos.";
    scrAlikePair: "{term} with {like}, r = {r}", "{term} con {like}, r = {r}";
    // In plain words.
    plainScrAsk: "This experiment tried {count} settings at once in only {runs} trials ({factors}), to find the few that really move {response} without running every combination.",
        "Este experimento probó {count} valores a la vez en solo {runs} pruebas ({factors}), para encontrar los pocos que de verdad mueven {response} sin correr todas las combinaciones.";
    plainScrMiddles: "The settings given as numbers were also tried between their low and high levels, so a bend can show, where {response} is highest or lowest somewhere inside the range rather than at an end.",
        "Los valores dados como números también se probaron entre sus niveles bajo y alto, así que puede verse una curva, donde {response} es mayor o menor en algún punto dentro del rango y no en un extremo.";
    plainScrMiddlesSome: "Some settings ({list}) were also tried between their low and high levels, so a bend can show in them, where {response} is highest or lowest somewhere inside the range rather than at an end.",
        "Algunos valores ({list}) también se probaron entre sus niveles bajo y alto, así que en ellos puede verse una curva, donde {response} es mayor o menor en algún punto dentro del rango y no en un extremo.";
    plainScrPeak: "{name}, since the middle of its range gives {amount} more than its two ends do on average",
        "{name}, porque el medio de su rango da {amount} más que sus dos extremos en promedio";
    plainScrDip: "{name}, since the middle of its range gives {amount} less than its two ends do on average",
        "{name}, porque el medio de su rango da {amount} menos que sus dos extremos en promedio";
    plainScrSuspects: "These are the likeliest to change {response}: {list}. They are suspects, not findings: a search among this many settings and pieces, with this few trials, often keeps something even when nothing matters.",
        "Estos son los que más probablemente cambian {response}: {list}. Son sospechosos, no hallazgos: una búsqueda entre tantos valores y piezas, con tan pocas pruebas, suele quedarse con algo aunque nada importe.";
    plainScrRest: "The other pieces of the model fell short of that mark.", "Las demás piezas del modelo no llegaron a esa marca.";
    plainScrNotIn: "The model left out {list} altogether: these trials give no clear sign that they matter, though that is not proof that they do nothing.",
        "El modelo dejó fuera por completo {list}: estas pruebas no dan señal clara de que importen, aunque eso no prueba que no hagan nada.";
    plainScrNoneReal: "None of the pieces of the model moves {response} by more than luck alone could explain with these trials.",
        "Ninguna de las piezas del modelo mueve {response} más de lo que el puro azar podría explicar con estas pruebas.";
    plainScrNoModel: "With so few trials, that does not prove that no setting matters; it means none stood out from the scatter.",
        "Con tan pocas pruebas, eso no prueba que ningún valor importe; significa que ninguno destacó de la dispersión.";
    plainScrAlike: "So few trials cannot keep every effect apart. {list}. Part of what the first of each pair seems to do may really be the second's doing.",
        "Tan pocas pruebas no pueden separar todos los efectos. {list}. Parte de lo que parece hacer el primero de cada pareja puede ser en realidad obra del segundo.";
    plainScrAlikePair: "{term} moved partly in step with {like}", "{term} se movió en parte al mismo paso que {like}";
    plainScrNextReal: "Next: this kind of experiment finds the settings worth working on, not their exact best levels. Run a second experiment on {list} alone, with more trials for each, and check the gain with a few trials at the settings you choose.",
        "Siguiente paso: este tipo de experimento encuentra los valores en los que vale la pena trabajar, no sus mejores niveles exactos. Haz un segundo experimento solo con {list}, con más pruebas para cada uno, y revisa la mejora con unas pruebas en los valores que elijas.";
    // The details.
    detailsScrFit: "Least squares on the factors coded (x − m)/h, −1 at the low level and +1 at the high, with the terms chosen ({terms}): n = {n} runs, p = {p} coefficients.",
        "Mínimos cuadrados sobre los factores codificados (x − m)/h, −1 en el nivel bajo y +1 en el alto, con los términos elegidos ({terms}): n = {n} corridas, p = {p} coeficientes.";
    detailsScrConstant: "No term was chosen, so the model is the constant (with the blocks, if any): n = {n} runs.",
        "No se eligió ningún término, así que el modelo es la constante (con los bloques, si los hay): n = {n} corridas.";
    detailsScrAll: "Every candidate term is fitted: {count}.", "Se ajustan todos los términos candidatos: {count}.";
    detailsScrSquares: "A square is a candidate only for a factor with a setting between its levels; at two levels it is the constant again.",
        "Un cuadrado es candidato solo para un factor con un valor entre sus niveles; con dos niveles es otra vez la constante.";
    detailsScrDesign: "In a definitive screening design each main effect is orthogonal to the others and to every square and two-factor interaction, while the squares and interactions are partly correlated with each other; in a Plackett-Burman design each main effect is correlated with the interactions of the other factors.",
        "En un diseño de cribado definitivo cada efecto principal es ortogonal a los demás y a todo cuadrado e interacción de dos factores, mientras que los cuadrados y las interacciones se correlacionan en parte entre sí; en un diseño de Plackett-Burman cada efecto principal se correlaciona con las interacciones de los otros factores.";
    detailsScrAlike: "Look-alikes, r between the centered columns of a term and the main effect, square or two-factor interaction left out nearest to it, when |r| ≥ 0.2: {list}. The fit cannot tell a·x from a·r·z between such a pair.",
        "Parecidos, r entre las columnas centradas de un término y del efecto principal, cuadrado o interacción de dos factores excluido más cercano a él, cuando |r| ≥ 0.2: {list}. El ajuste no puede distinguir a·x de a·r·z en una pareja así.";
    detailsScrReference: "Assumes independent runs, normal errors with one spread, and that few effects matter. References: Jones and Nachtsheim (2011), Journal of Quality Technology 43, 1–15; Xiao, Lin and Bai (2012), Journal of Quality Technology 44, 2–8; Lenth (1989), Technometrics 31, 469–473.",
        "Supone corridas independientes, errores normales con una sola dispersión y que pocos efectos importan. Referencias: Jones y Nachtsheim (2011), Journal of Quality Technology 43, 1–15; Xiao, Lin y Bai (2012), Journal of Quality Technology 44, 2–8; Lenth (1989), Technometrics 31, 469–473.";
    // Glossary.
    scrDesignTerm: "Screening design", "Diseño de cribado";
    glossaryScrDesign: "an experiment on many factors in few runs, to find the few that matter; what it saves in runs it pays in effects that look partly alike.",
        "un experimento con muchos factores en pocas corridas, para encontrar los pocos que importan; lo que ahorra en corridas lo paga en efectos que se parecen en parte.";
    scrHeredityTerm: "Heredity", "Herencia";
    glossaryScrHeredity: "the rule that a square or an interaction enters the model only when its factors' main effects are in it, since an effect of a pair with neither of its factors mattering is rare.",
        "la regla de que un cuadrado o una interacción entra en el modelo solo cuando están los efectos principales de sus factores, ya que es raro el efecto de una pareja en la que no importa ninguno de sus factores.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The result as the regression's selection tells it: the model by its places among the candidates.
fn as_selected(value: &Value) -> Value {
    json!({
        "selection": value["selection"],
        "model": value["chosen"],
        "coefficients": [{ "coef": value["fit"]["coefficients"][0]["coefficient"] }],
        "rank": value["fit"]["rank"],
    })
}

/// The readings below the tables: the fit's own, after how its terms were chosen.
pub fn readings(meta: &Value, fit_meta: &Value, value: &Value) -> Vec<Value> {
    let mut out = selection_readings(meta, &as_selected(value));
    out.push(p("scrCodedNote"));
    // The fit's readings, but for its own note on the coefficients.
    out.extend(super::factorial::readings(fit_meta, &value["fit"]).into_iter().skip(1));
    let alike: Vec<Value> = alike(meta, value)
        .into_iter()
        .map(|(term, like, r)| {
            m(
                "scrAlikePair",
                &[("term", json!(term_label(meta, &term))), ("like", json!(term_label(meta, &like))), ("r", num("fixed2", r))],
            )
        })
        .collect();
    if !alike.is_empty() {
        out.push(m("scrAlikeReading", &[("terms", list(alike))]));
    }
    out
}

/// Each term chosen with its look-alike and their correlation, the closest pairs first.
fn alike(meta: &Value, value: &Value) -> Vec<(Vec<usize>, Vec<usize>, f64)> {
    let mut pairs: Vec<(Vec<usize>, Vec<usize>, f64)> = value["lookAlikes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| (term_of(meta, &entry["term"]), indices(&entry["like"]), f(&entry["correlation"]).unwrap_or(f64::NAN)))
        .collect();
    pairs.sort_by(|a, b| b.2.abs().total_cmp(&a.2.abs()));
    pairs.truncate(MOST_NAMED);
    pairs
}

/// In plain words and The details of Analyze screening design. `meta` counts the candidates and
/// `fit_meta` the terms chosen, as the fit does.
pub fn screening_story(meta: &Value, fit_meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let fit = &value["fit"];
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = factor_names(meta);
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let named = |terms: &[usize]| list(terms.iter().map(|&f| json!(names[f])).collect());
    let n = fit["n"].as_u64().unwrap_or(0) as usize;
    let rank = fit["rank"].as_u64().unwrap_or(0) as usize;
    let blocks = fit["blocks"].as_u64().unwrap_or(1) as usize;
    let effects = fit["effects"].as_array().cloned().unwrap_or_default();
    let lenth = fit["lenth"].as_object().cloned();
    let candidates: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let chosen: Vec<Vec<usize>> = fit_meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let selected = as_selected(value);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![m(
        "plainScrAsk",
        &[
            ("count", count(names.len())),
            ("runs", count(n)),
            ("factors", list(names.iter().map(|name| json!(name)).collect())),
            ("response", response.clone()),
        ],
    )];
    let bent: Vec<usize> = (0..names.len()).filter(|&i| candidates.contains(&vec![i, i])).collect();
    let numeric = meta["factors"].as_array().map_or(0, |fs| fs.iter().filter(|f| f["numeric"].as_bool() == Some(true)).count());
    if !bent.is_empty() {
        opening.push(if bent.len() == numeric {
            m("plainScrMiddles", &[("response", response.clone())])
        } else {
            m("plainScrMiddlesSome", &[("list", named(&bent)), ("response", response.clone())])
        });
    }
    if blocks > 1 {
        opening.push(m("plainFacAskBlocks", &[("count", count(blocks))]));
    }
    plain.push(join(opening));

    // How the terms were chosen.
    let story = selection_story(meta, &selected, &names, &candidates);
    if let Some((chose, _)) = &story {
        plain.push(chose.clone());
    }
    if chosen.is_empty() {
        plain.push(p("plainScrNoModel"));
    }

    // Which stand out.
    let real: Vec<&Value> = effects.iter().filter(|e| e["significant"].as_bool() == Some(true)).collect();
    if !effects.is_empty() && (fit["critical"].is_number() || lenth.is_some()) {
        let mut said = vec![m("plainFacEffectWhat", &[("response", response.clone())])];
        said.push(match &lenth {
            Some(lenth) => {
                let me = lenth.get("me").and_then(Value::as_f64).unwrap_or(f64::NAN);
                m("plainFacLenth", &[("me", sig(me)), ("cutoff", cutoff(alpha))])
            }
            None => m("plainFacJudged", &[("cutoff", cutoff(alpha))]),
        });
        plain.push(join(said));
        if real.is_empty() {
            plain.push(m("plainScrNoneReal", &[("response", response.clone())]));
        } else {
            let mut ordered = real.clone();
            ordered.sort_by(|a, b| f(&b["effect"]).unwrap_or(0.0).abs().total_cmp(&f(&a["effect"]).unwrap_or(0.0).abs()));
            let mut items: Vec<Value> = ordered
                .iter()
                .take(MOST_NAMED)
                .map(|e| {
                    let term = term_of(fit_meta, &e["term"]);
                    let effect = f(&e["effect"]).unwrap_or(0.0);
                    // A square's coefficient, half its effect here, is the ends' mean less the middle.
                    let (key, amount) = match term.as_slice() {
                        [a, b] if a == b => (if effect < 0.0 { "plainScrPeak" } else { "plainScrDip" }, effect.abs() / 2.0),
                        [_, _, ..] => ("plainFacTogether", effect.abs()),
                        _ => (if effect < 0.0 { "plainFacDown" } else { "plainFacUp" }, effect.abs()),
                    };
                    m(key, &[("name", plain_term(&names, &term)), ("amount", sig(amount))])
                })
                .collect();
            if ordered.len() > MOST_NAMED {
                items.push(m("plainFacMore", &[("count", count(ordered.len() - MOST_NAMED))]));
            }
            let mut said = vec![m(
                if story.is_some() { "plainScrSuspects" } else { "plainFacReal" },
                &[("response", response.clone()), ("list", list(items))],
            )];
            if real.iter().any(|e| matches!(term_of(fit_meta, &e["term"]).as_slice(), [a, b, ..] if a != b)) {
                said.push(p("plainFacDepends"));
            }
            if real.len() < effects.len() {
                said.push(p("plainScrRest"));
            }
            plain.push(join(said));
        }
    }
    let used = |i: usize| chosen.iter().any(|term| term.contains(&i));
    let unused: Vec<usize> = (0..names.len()).filter(|&i| !used(i)).collect();
    if !unused.is_empty() && !chosen.is_empty() {
        plain.push(m("plainScrNotIn", &[("list", named(&unused))]));
    }

    // How well the model fits.
    let df_error = n.saturating_sub(rank);
    if !chosen.is_empty() {
        match (f(&fit["rSquared"]), f(&fit["s"])) {
            (Some(r2), Some(s)) if df_error > 0 => {
                plain.push(m("plainFacFits", &[("rsq", num("fixed2", 100.0 * r2)), ("response", response.clone()), ("s", sig(s))]));
            }
            _ if df_error == 0 => plain.push(p("plainFacSaturated")),
            _ => {}
        }
    }

    // The effects that look alike.
    let pairs = alike(meta, value);
    if !pairs.is_empty() {
        let items: Vec<Value> = pairs
            .iter()
            .map(|(term, like, _)| m("plainScrAlikePair", &[("term", plain_term(&names, term)), ("like", plain_term(&names, like))]))
            .collect();
        plain.push(m("plainScrAlike", &[("list", list(items))]));
    }
    plain.extend(unusual_plain(fit));
    let mut follow: Vec<usize> = real.iter().flat_map(|e| term_of(fit_meta, &e["term"])).collect();
    follow.sort_unstable();
    follow.dedup();
    plain.push(if follow.is_empty() { p("plainFacNextNone") } else { m("plainScrNextReal", &[("list", named(&follow))]) });

    // The details.
    match story {
        Some((_, path)) => details.extend(path),
        None => details.push(m("detailsScrAll", &[("count", count(candidates.len()))])),
    }
    if !bent.is_empty() {
        details.push(p("detailsScrSquares"));
    }
    details.push(if chosen.is_empty() {
        m("detailsScrConstant", &[("n", count(n))])
    } else {
        let labels = chosen.iter().map(|term| json!(term_label(meta, term))).collect();
        m("detailsScrFit", &[("terms", list(labels)), ("n", count(n)), ("p", count(rank))])
    });
    if blocks > 1 {
        details.push(m("detailsFacBlocks", &[("count", count(blocks))]));
    }
    if let (Some(s), Some(r2), Some(adj)) = (f(&fit["s"]), f(&fit["rSquared"]), f(&fit["rSquaredAdj"]))
        && !chosen.is_empty()
    {
        details.push(m(
            "detailsFacSummary",
            &[("s", sig(s)), ("df", count(df_error)), ("r2", num("fixed2", 100.0 * r2)), ("adj", num("fixed2", 100.0 * adj))],
        ));
        details.push(match (f(&fit["press"]), f(&fit["rSquaredPred"])) {
            (Some(press), Some(pred)) => m("detailsFacPress", &[("press", sig(press)), ("pred", num("fixed2", 100.0 * pred))]),
            _ => p("detailsRegPressNone"),
        });
    }
    let alpha_text = num("number", alpha);
    if let Some(critical) = f(&fit["critical"])
        && !effects.is_empty()
    {
        details.push(m("detailsFacJudged", &[("df", count(df_error)), ("critical", num("sig4", critical)), ("alpha", alpha_text.clone())]));
    }
    if let Some(lenth) = &lenth {
        let at = |key: &str| num("sig4", lenth.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN));
        details.push(m(
            "detailsFacLenth",
            &[("pse", at("pse")), ("me", at("me")), ("sme", at("sme")), ("m", count(effects.len())), ("alpha", alpha_text.clone())],
        ));
    }
    if !effects.is_empty() {
        details.push(p("detailsFacScores"));
    }
    if fit["aliases"].as_array().is_some_and(|chains| !chains.is_empty()) {
        details.push(p("detailsFacAliases"));
    }
    details.push(p("detailsScrDesign"));
    if !pairs.is_empty() {
        let items: Vec<Value> = pairs
            .iter()
            .map(|(term, like, r)| {
                m(
                    "scrAlikePair",
                    &[("term", json!(term_label(meta, term))), ("like", json!(term_label(meta, like))), ("r", num("fixed3", *r))],
                )
            })
            .collect();
        details.push(m("detailsScrAlike", &[("list", list(items))]));
    }
    if numeric > 0 && !chosen.is_empty() {
        details.push(p("detailsFacUncoded"));
    }
    if df_error > 0 && !chosen.is_empty() {
        let cut = (3.0 * rank as f64 / n.max(1) as f64).min(0.99);
        details.push(m("detailsFacUnusual", &[("cut", num("fixed4", cut))]));
    }
    details.push(p("detailsScrReference"));
    (plain, details)
}
