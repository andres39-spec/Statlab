//! In plain words and The details for Analyze mixture design (P7g), with the words of its tables
//! and readings.

use serde_json::{Value, json};

use super::fit_regression::unusual_plain;
use super::{cutoff, join, list, m, num, p};

/// The most blending terms In plain words names one by one.
const MOST_NAMED: usize = 6;

words! {
    // Tables.
    mixComponentsCaption: "Components", "Componentes";
    mixComponent: "Component", "Componente";
    mixLowShare: "Lowest proportion", "Proporción mínima";
    mixHighShare: "Highest proportion", "Proporción máxima";
    mixLowerLimit: "Pseudo-component lower limit", "Límite inferior del pseudocomponente";
    mixBlends: "Different blends", "Mezclas distintas";
    mixTotal: "Total of each run", "Total de cada corrida";
    mixCoefCaption: "Coefficients (proportions)", "Coeficientes (proporciones)";
    mixCoefPseudoCaption: "Coefficients (pseudo-components)", "Coeficientes (pseudocomponentes)";
    mixBlendingCaption: "Two-component blending at half and half", "Mezcla de dos componentes a partes iguales";
    mixPair: "Pair", "Par";
    mixPairLabel: "{a} and {b}", "{a} y {b}";
    mixDeparture: "Departure from the straight line (b/4)", "Desviación de la línea recta (b/4)";
    mixRegression: "Regression", "Regresión";
    mixQuadratic: "  Quadratic", "  Cuadráticos";
    mixFullCubic: "  Full cubic", "  Cúbicos completos";
    mixSpecialCubic: "  Special cubic", "  Cúbicos especiales";
    mixReferenceCaption: "Reference blend of the response trace", "Mezcla de referencia de la traza de respuesta";
    mixShare: "Proportion", "Proporción";
    mixTraceTitle: "Response trace (Cox direction)", "Traza de respuesta (dirección de Cox)";
    mixTraceX: "Change in the component's proportion from the reference blend", "Cambio en la proporción del componente desde la mezcla de referencia";
    mixTraceKey: "Each line adds one component to the reference blend and takes the others away in proportion to their shares.",
        "Cada línea agrega un componente a la mezcla de referencia y quita los demás en proporción a sus partes.";
    // Readings.
    mixScheffe: "Scheffé's model has no constant: with the proportions adding up to 1, each linear coefficient is the fitted {response} of its pure component, and each pair's coefficient is four times its departure from the straight line at half and half.",
        "El modelo de Scheffé no tiene constante: como las proporciones suman 1, cada coeficiente lineal es {response} ajustada de su componente puro, y el coeficiente de cada par es cuatro veces su desviación de la línea recta a partes iguales.";
    mixScheffePseudo: "The model is fitted on pseudo-components, z = (x − L)/(1 − ΣL) with L each component's lowest proportion, so each linear coefficient is the fitted {response} at the corner of the region where that component is at its most.",
        "El modelo se ajusta sobre pseudocomponentes, z = (x − L)/(1 − ΣL) con L la proporción mínima de cada componente, así que cada coeficiente lineal es {response} ajustada en la esquina de la región donde ese componente está en su máximo.";
    mixModelShown: "The model's p-value is {p}, below α = {alpha}: the blend explains {response} better than its mean alone.",
        "El valor p del modelo es {p}, menor que α = {alpha}: la mezcla explica {response} mejor que su media sola.";
    mixModelNone: "The model's p-value is {p}, not below α = {alpha}: no evidence that the blend explains {response} better than its mean alone.",
        "El valor p del modelo es {p}, no menor que α = {alpha}: no hay evidencia de que la mezcla explique {response} mejor que su media sola.";
    mixSignificant: "Blending terms significant at α = {alpha}: {terms}.", "Términos de mezcla significativos con α = {alpha}: {terms}.";
    mixSignificantNone: "No blending term is significant at α = {alpha}.", "Ningún término de mezcla es significativo con α = {alpha}.";
    // In plain words.
    plainMixAsk: "This experiment made {runs} batches of {blends} different blends of {components}, each adding up to the same whole, to see how the share of each ingredient shapes {response}.",
        "Este experimento hizo {runs} lotes de {blends} mezclas distintas de {components}, cada una sumando el mismo total, para ver cómo la parte de cada ingrediente da forma a {response}.";
    plainMixAskBlocks: "The batches were made in {count} groups, such as different days, and the model takes out any shift between the groups so it does not blur what the blends do.",
        "Los lotes se hicieron en {count} grupos, como días distintos, y el modelo quita cualquier cambio entre los grupos para que no nuble lo que hacen las mezclas.";
    plainMixModel: "The model draws a smooth surface over every possible blend: each ingredient on its own gives a level of {response}, and two ingredients together can do better or worse than the plain average of the two.",
        "El modelo traza una superficie suave sobre todas las mezclas posibles: cada ingrediente por sí solo da un nivel de {response}, y dos ingredientes juntos pueden dar más o menos que el simple promedio de los dos.";
    plainMixModelLinear: "The model draws a flat surface over every possible blend: {response} moves in a straight line as one ingredient takes the place of another.",
        "El modelo traza una superficie plana sobre todas las mezclas posibles: {response} se mueve en línea recta cuando un ingrediente toma el lugar de otro.";
    plainMixPure: "On its own, {best} would give the most {response}, about {high}, and {worst} the least, about {low}.",
        "Por sí solo, {best} daría el mayor valor de {response}, cerca de {high}, y {worst} el menor, cerca de {low}.";
    plainMixPureGuess: "Not every ingredient was tried on its own, so these values for a single ingredient are a guess past the blends that were made.",
        "No todos los ingredientes se probaron solos, así que estos valores de un solo ingrediente son una suposición más allá de las mezclas que se hicieron.";
    plainMixCorner: "Of the blends tried, the one richest in {best}, with every other ingredient at its smallest share, would give the most {response}, about {high}, and the one richest in {worst} the least, about {low}.",
        "De las mezclas probadas, la más rica en {best}, con los demás ingredientes en su parte más pequeña, daría el mayor valor de {response}, cerca de {high}, y la más rica en {worst} el menor, cerca de {low}.";
    plainMixJudged: "A blending effect counts as real when luck alone would give one that large less often than the cutoff of {cutoff}.",
        "Un efecto de mezcla cuenta como real cuando el puro azar daría uno así de grande con menos frecuencia que el umbral de {cutoff}.";
    plainMixTogether: "{a} and {b} work better together: half of each gives about {amount} more {response} than the plain average of the two on their own.",
        "{a} y {b} funcionan mejor juntos: mitad y mitad da cerca de {amount} más de {response} que el simple promedio de los dos por separado.";
    plainMixAgainst: "{a} and {b} work against each other: half of each gives about {amount} less {response} than the plain average of the two on their own.",
        "{a} y {b} se estorban: mitad y mitad da cerca de {amount} menos de {response} que el simple promedio de los dos por separado.";
    plainMixTogetherPseudo: "{a} and {b} work better together: halfway between the blends richest in each, {response} is about {amount} above the straight line between them.",
        "{a} y {b} funcionan mejor juntos: a medio camino entre las mezclas más ricas en cada uno, {response} queda cerca de {amount} sobre la línea recta entre ellas.";
    plainMixAgainstPseudo: "{a} and {b} work against each other: halfway between the blends richest in each, {response} is about {amount} below the straight line between them.",
        "{a} y {b} se estorban: a medio camino entre las mezclas más ricas en cada uno, {response} queda cerca de {amount} bajo la línea recta entre ellas.";
    plainMixMore: "{count} more pairs blend unevenly too.", "Otros {count} pares también se mezclan de forma dispareja.";
    plainMixHigher: "The data also give good reason to conclude that these bend {response} beyond what the pairs explain: {list}.",
        "Los datos también dan buenas razones para concluir que estos curvan {response} más allá de lo que explican los pares: {list}.";
    plainMixThree: "{a}, {b} and {c} all together", "{a}, {b} y {c} todos juntos";
    plainMixUneven: "the lopsided blending of {a} and {b}", "la mezcla dispareja de {a} y {b}";
    plainMixRest: "The other blending effects show no clear sign of mattering, though that is not proof that they do nothing.",
        "Los demás efectos de mezcla no muestran señal clara de importar, aunque eso no prueba que no hagan nada.";
    plainMixNoneReal: "No blending effect stands out from what luck alone could give with these batches, so as far as they show, {response} changes in a straight line as one ingredient replaces another, though that is not proof that the ingredients blend evenly.",
        "Ningún efecto de mezcla destaca sobre lo que el puro azar podría dar con estos lotes, así que hasta donde muestran, {response} cambia en línea recta cuando un ingrediente reemplaza a otro, aunque eso no prueba que los ingredientes se mezclen de forma pareja.";
    plainMixFits: "Together the pieces of the model account for {rsq}% of the ups and downs in {response}; batches sit a typical distance of {s} from it.",
        "Juntas, las piezas del modelo dan cuenta del {rsq}% de las subidas y bajadas de {response}; los lotes quedan a una distancia típica de {s} de él.";
    plainMixSaturated: "The model has as many pieces as there were batches, so it passes through every batch and how well it fits says nothing.",
        "El modelo tiene tantas piezas como lotes hubo, así que pasa por todos y qué tan bien ajusta no dice nada.";
    plainMixMisses: "The batches repeated with the same blend agree with each other far better than the model agrees with the batches, more than luck explains: the model misses part of the real shape, so trust its predictions less.",
        "Los lotes repetidos con la misma mezcla coinciden entre sí mucho mejor que el modelo con los lotes, más de lo que explica el azar: el modelo pierde parte de la forma real, así que confía menos en sus predicciones.";
    plainMixTrace: "The trace chart starts from the average blend and adds more of one ingredient at a time, taking the others away in step: a line that climbs belongs to an ingredient that raises {response}.",
        "La gráfica de trazas parte de la mezcla promedio y agrega más de un ingrediente a la vez, quitando los demás al mismo paso: una línea que sube es de un ingrediente que aumenta {response}.";
    plainMixNext: "Next: make a few new batches of the most promising blends to confirm that {response} comes out as the model says before changing the recipe.",
        "Siguiente paso: haz unos lotes nuevos de las mezclas más prometedoras para confirmar que {response} sale como dice el modelo antes de cambiar la receta.";
    plainMixNextNone: "Next: if you expected the ingredients to blend unevenly, add blends inside the range of recipes or repeat batches so smaller effects show.",
        "Siguiente paso: si esperabas que los ingredientes se mezclaran de forma dispareja, agrega mezclas dentro del rango de recetas o repite lotes para que se vean efectos más pequeños.";
    // The details.
    detailsMixFit: "Least squares with no constant on the proportions x = amount/total of each run (the total is {total}), Scheffé's {model} model with the terms {terms}: n = {n} runs of {blends} different blends, p = {p} coefficients.",
        "Mínimos cuadrados sin constante sobre las proporciones x = cantidad/total de cada corrida (el total es {total}), el modelo {model} de Scheffé con los términos {terms}: n = {n} corridas de {blends} mezclas distintas, p = {p} coeficientes.";
    mixModelLinear: "linear", "lineal";
    mixModelQuadratic: "quadratic", "cuadrático";
    mixModelSpecialCubic: "special cubic", "cúbico especial";
    mixModelFullCubic: "full cubic", "cúbico completo";
    detailsMixPseudo: "On pseudo-components z = (x − L)/(1 − ΣL), L each component's lowest proportion in the runs (the Components table), 1 − ΣL = {scale}.",
        "Sobre pseudocomponentes z = (x − L)/(1 − ΣL), L la proporción mínima de cada componente en las corridas (la tabla Componentes), 1 − ΣL = {scale}.";
    detailsMixTests: "The linear terms are tested together by whether their coefficients are all equal, their sum of squares the error the fit gains when a constant takes their place; each blending group and term by its adjusted sum of squares b′V⁻¹b, V its block of (X′X)⁻¹; both against MSE on {df} degrees of freedom. A linear coefficient is not tested against 0, being the fit at a pure component.",
        "Los términos lineales se prueban juntos por si sus coeficientes son todos iguales, su suma de cuadrados el error que gana el ajuste cuando una constante toma su lugar; cada grupo y término de mezcla por su suma de cuadrados ajustada b′V⁻¹b, V su bloque de (X′X)⁻¹; ambos contra el MCE con {df} grados de libertad. Un coeficiente lineal no se prueba contra 0, pues es el ajuste en un componente puro.";
    detailsMixBlending: "At the half-and-half blend of components i and j, the quadratic terms depart from the straight line between them by bᵢⱼ/4 (the blending table).",
        "En la mezcla a partes iguales de los componentes i y j, los términos cuadráticos se desvían de la línea recta entre ellos en bᵢⱼ/4 (la tabla de mezcla).";
    detailsMixTrace: "Cox's response trace: from the average of the different blends s (the reference blend table), xᵢ = sᵢ + Δ and every other xⱼ = sⱼ − Δ·sⱼ/(1 − sᵢ), over the Δ that keep every component within the proportions run.",
        "Traza de respuesta de Cox: desde el promedio de las mezclas distintas s (la tabla de la mezcla de referencia), xᵢ = sᵢ + Δ y cada otra xⱼ = sⱼ − Δ·sⱼ/(1 − sᵢ), sobre los Δ que mantienen cada componente dentro de las proporciones corridas.";
    detailsMixReference: "Assumes independent runs and normal errors with one spread. StatLab solves the least squares by Householder QR in double-double arithmetic. Reference: Scheffé, Experiments with Mixtures (1958); Cornell, Experiments with Mixtures, 3rd ed.; Montgomery, Design and Analysis of Experiments, 8th ed., section 11.6.",
        "Supone corridas independientes y errores normales con una sola dispersión. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Referencia: Scheffé, Experiments with Mixtures (1958); Cornell, Experiments with Mixtures, 3.ª ed.; Montgomery, Design and Analysis of Experiments, 8.ª ed., sección 11.6.";
    // Glossary.
    mixMixtureTerm: "Mixture design", "Diseño de mezclas";
    glossaryMixMixture: "an experiment on blends whose components add up to a fixed whole, so raising one lowers the others; its runs sit on a simplex and Scheffé's models for it have no constant.",
        "un experimento con mezclas cuyos componentes suman un total fijo, así que subir uno baja los demás; sus corridas quedan en un símplex y los modelos de Scheffé para él no tienen constante.";
    mixPseudoTerm: "Pseudo-components", "Pseudocomponentes";
    glossaryMixPseudo: "the components rescaled so that the smallest proportion each one takes becomes 0 while they still add up to 1, which keeps the coefficients of a constrained region readable.",
        "los componentes reescalados para que la proporción más pequeña de cada uno sea 0 y sigan sumando 1, lo que mantiene legibles los coeficientes de una región restringida.";
    mixTraceTerm: "Response trace", "Traza de respuesta";
    glossaryMixTrace: "the fitted response along lines through a reference blend, each adding one component while the others shrink in proportion (Cox's direction), to show which components raise or lower it.",
        "la respuesta ajustada a lo largo de líneas por una mezcla de referencia, cada una agregando un componente mientras los demás se reducen en proporción (dirección de Cox), para mostrar qué componentes la suben o la bajan.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The components' names, from the meta.
pub fn component_names(meta: &Value) -> Vec<String> {
    meta["components"].as_array().into_iter().flatten().map(|c| c["name"].as_str().unwrap_or_default().to_owned()).collect()
}

/// A term's components and whether it carries their difference, by its place among the meta's terms.
fn term_parts(meta: &Value, t: &Value) -> (Vec<usize>, bool) {
    t.as_u64()
        .map(|t| {
            let term = &meta["terms"][t as usize];
            (indices(&term["components"]), term["difference"].as_bool() == Some(true))
        })
        .unwrap_or_default()
}

/// A term's letters: "A", "A*B", "A*B*C", "A*B*(A−B)".
pub fn term_label(meta: &Value, t: &Value) -> String {
    let (components, difference) = term_parts(meta, t);
    let letter = |c: usize| meta["components"][c]["letter"].as_str().unwrap_or_default().to_owned();
    let name = components.iter().map(|&c| letter(c)).collect::<Vec<_>>().join("*");
    if difference && components.len() == 2 { format!("{name}*({}−{})", letter(components[0]), letter(components[1])) } else { name }
}

/// A two-component blending term's departure from the straight line at half and half.
pub struct Pair {
    pub components: [usize; 2],
    pub label: Value,
    pub departure: f64,
    pub p: Option<f64>,
}

/// Each quadratic term fitted, with b/4 and its p-value.
pub fn blending_pairs(meta: &Value, value: &Value) -> Vec<Pair> {
    let names = component_names(meta);
    value["coefficients"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["kind"] == "term")
        .filter_map(|c| {
            let (components, difference) = term_parts(meta, &c["term"]);
            let [a, b] = components[..] else { return None };
            if difference {
                return None;
            }
            let name = |i: usize| json!(names.get(i).cloned().unwrap_or_default());
            Some(Pair {
                components: [a, b],
                label: m("mixPairLabel", &[("a", name(a)), ("b", name(b))]),
                departure: f(&c["coefficient"])? / 4.0,
                p: f(&c["p"]),
            })
        })
        .collect()
}

/// The line of the analysis of variance of a kind.
fn anova_line<'a>(value: &'a Value, kind: &str) -> Option<&'a Value> {
    value["anova"].as_array()?.iter().find(|line| line["kind"].as_str() == Some(kind))
}

/// The blending terms fitted whose p-value is below α.
fn significant(value: &Value, alpha: f64) -> Vec<Value> {
    value["coefficients"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["kind"] == "term" && f(&c["p"]).is_some_and(|p_value| p_value < alpha))
        .map(|c| c["term"].clone())
        .collect()
}

/// The readings below the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let alpha_text = num("number", alpha);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let mut out =
        vec![m(if value["pseudo"].as_bool() == Some(true) { "mixScheffePseudo" } else { "mixScheffe" }, &[("response", response.clone())])];
    if let Some(p_value) = anova_line(value, "regression").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "mixModelShown" } else { "mixModelNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone()), ("response", response.clone())],
        ));
    }
    let nonlinear = value["model"].as_array().is_some_and(|model| model.len() > meta["components"].as_array().map_or(0, Vec::len));
    if nonlinear && f(&value["s"]).is_some_and(|s| s > 0.0) {
        let terms: Vec<Value> = significant(value, alpha).iter().map(|t| json!(term_label(meta, t))).collect();
        out.push(if terms.is_empty() {
            m("mixSignificantNone", &[("alpha", alpha_text.clone())])
        } else {
            m("mixSignificant", &[("alpha", alpha_text.clone()), ("terms", list(terms))])
        });
    }
    if let Some(p_value) = anova_line(value, "lackOfFit").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "rsmLackShown" } else { "facLackNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone())],
        ));
    }
    let aliased: Vec<Value> = value["aliased"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, t))).collect();
    if !aliased.is_empty() {
        out.push(m("facAliasedReading", &[("terms", list(aliased))]));
    }
    if let Some(unusual) = value["unusual"].as_array().filter(|u| !u.is_empty()) {
        out.push(m("regUnusualReading", &[("count", num("count", unusual.len() as f64))]));
    }
    out
}

/// In plain words and The details of Analyze mixture design.
pub fn mixture_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = component_names(meta);
    let name = |i: usize| json!(names.get(i).cloned().unwrap_or_default());
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let q = names.len();
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let blends = value["blends"].as_u64().unwrap_or(0) as usize;
    let blocks = value["blocks"].as_u64().unwrap_or(1) as usize;
    let pseudo = value["pseudo"].as_bool() == Some(true);
    let df_error = n.saturating_sub(rank);
    let judged = df_error > 0 && f(&value["s"]).is_some_and(|s| s > 0.0);
    let linear_only = meta["model"].as_str() == Some("linear");
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![m(
        "plainMixAsk",
        &[
            ("runs", count(n)),
            ("blends", count(blends)),
            ("components", list(names.iter().map(|n| json!(n)).collect())),
            ("response", response.clone()),
        ],
    )];
    if blocks > 1 {
        opening.push(m("plainMixAskBlocks", &[("count", count(blocks))]));
    }
    plain.push(join(opening));

    // The model, and what each ingredient gives on its own.
    let mut said = vec![m(if linear_only { "plainMixModelLinear" } else { "plainMixModel" }, &[("response", response.clone())])];
    let pure: Vec<(usize, f64)> = coefficients
        .iter()
        .filter(|c| c["kind"] == "term")
        .filter_map(|c| {
            let t = c["term"].as_u64()? as usize;
            (t < q).then_some((t, f(&c["coefficient"])?))
        })
        .collect();
    let best = pure.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
    let worst = pure.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1));
    if let (Some((top, high)), Some((bottom, low))) = (best, worst)
        && top != bottom
    {
        let values = [("best", name(top)), ("high", sig(high)), ("worst", name(bottom)), ("low", sig(low)), ("response", response.clone())];
        said.push(m(if pseudo { "plainMixCorner" } else { "plainMixPure" }, &values));
        let tried_alone = meta["components"].as_array().into_iter().flatten().all(|c| f(&c["high"]).is_some_and(|h| h >= 1.0 - 1e-9));
        if !pseudo && !tried_alone {
            said.push(p("plainMixPureGuess"));
        }
    }
    plain.push(join(said));

    // Which blending effects are real.
    let real = significant(value, alpha);
    if judged && !linear_only {
        let pairs = blending_pairs(meta, value);
        let real_pairs: Vec<&Pair> = pairs.iter().filter(|pair| pair.p.is_some_and(|v| v < alpha)).collect();
        let mut said = vec![m("plainMixJudged", &[("cutoff", cutoff(alpha))])];
        for pair in real_pairs.iter().take(MOST_NAMED) {
            let key = match (pair.departure > 0.0, pseudo) {
                (true, false) => "plainMixTogether",
                (false, false) => "plainMixAgainst",
                (true, true) => "plainMixTogetherPseudo",
                (false, true) => "plainMixAgainstPseudo",
            };
            said.push(m(
                key,
                &[
                    ("a", name(pair.components[0])),
                    ("b", name(pair.components[1])),
                    ("amount", sig(pair.departure.abs())),
                    ("response", response.clone()),
                ],
            ));
        }
        if real_pairs.len() > MOST_NAMED {
            said.push(m("plainMixMore", &[("count", count(real_pairs.len() - MOST_NAMED))]));
        }
        // The cubic terms that are real.
        let higher: Vec<Value> = real
            .iter()
            .filter_map(|t| {
                let index = t.as_u64()? as usize;
                let term = &meta["terms"][index];
                let components = indices(&term["components"]);
                match (&components[..], term["difference"].as_bool() == Some(true)) {
                    (&[a, b, c], _) => Some(m("plainMixThree", &[("a", name(a)), ("b", name(b)), ("c", name(c))])),
                    (&[a, b], true) => Some(m("plainMixUneven", &[("a", name(a)), ("b", name(b))])),
                    _ => None,
                }
            })
            .collect();
        if !higher.is_empty() {
            said.push(m("plainMixHigher", &[("response", response.clone()), ("list", list(higher))]));
        }
        if real.is_empty() {
            said.push(m("plainMixNoneReal", &[("response", response.clone())]));
        } else if real.len() < value["model"].as_array().map_or(0, Vec::len).saturating_sub(q) {
            said.push(p("plainMixRest"));
        }
        plain.push(join(said));
    }

    // How well the model fits, and whether it misses the shape.
    match (f(&value["rSquared"]), f(&value["s"])) {
        (Some(r2), Some(s)) if df_error > 0 => {
            plain.push(m("plainMixFits", &[("rsq", num("fixed2", 100.0 * r2)), ("response", response.clone()), ("s", sig(s))]));
        }
        _ if df_error == 0 => plain.push(p("plainMixSaturated")),
        _ => {}
    }
    let lack = anova_line(value, "lackOfFit");
    if lack.and_then(|line| f(&line["p"])).is_some_and(|p_value| p_value < alpha) {
        plain.push(p("plainMixMisses"));
    }
    if meta["trace"].as_bool() != Some(false)
        && value["trace"].as_array().is_some_and(|t| t.iter().any(|t| t["fit"].as_array().is_some_and(|f| !f.is_empty())))
    {
        plain.push(m("plainMixTrace", &[("response", response.clone())]));
    }
    plain.extend(unusual_plain(value));
    plain.push(if judged && real.is_empty() && !linear_only {
        p("plainMixNextNone")
    } else {
        m("plainMixNext", &[("response", response.clone())])
    });

    // The details.
    let terms: Vec<Value> = (0..meta["terms"].as_array().map_or(0, Vec::len)).map(|t| json!(term_label(meta, &json!(t)))).collect();
    let model_name = match meta["model"].as_str() {
        Some("linear") => "mixModelLinear",
        Some("specialCubic") => "mixModelSpecialCubic",
        Some("fullCubic") => "mixModelFullCubic",
        _ => "mixModelQuadratic",
    };
    details.push(m(
        "detailsMixFit",
        &[
            ("total", sig(f(&value["total"]).unwrap_or(f64::NAN))),
            ("model", p(model_name)),
            ("terms", list(terms)),
            ("n", count(n)),
            ("blends", count(blends)),
            ("p", count(rank)),
        ],
    ));
    if pseudo {
        details.push(m("detailsMixPseudo", &[("scale", sig(f(&value["scale"]).unwrap_or(f64::NAN)))]));
    }
    if blocks > 1 {
        details.push(m("detailsFacBlocks", &[("count", count(blocks))]));
    }
    if let (Some(s), Some(r2), Some(adj)) = (f(&value["s"]), f(&value["rSquared"]), f(&value["rSquaredAdj"])) {
        details.push(m(
            "detailsFacSummary",
            &[("s", sig(s)), ("df", count(df_error)), ("r2", num("fixed2", 100.0 * r2)), ("adj", num("fixed2", 100.0 * adj))],
        ));
        details.push(match (f(&value["press"]), f(&value["rSquaredPred"])) {
            (Some(press), Some(pred)) => m("detailsFacPress", &[("press", sig(press)), ("pred", num("fixed2", 100.0 * pred))]),
            _ => p("detailsRegPressNone"),
        });
    }
    if df_error > 0 {
        details.push(m("detailsMixTests", &[("df", count(df_error))]));
    }
    if !linear_only {
        details.push(p("detailsMixBlending"));
    }
    if let Some(line) = lack {
        let pure = anova_line(value, "pureError").and_then(|l| l["df"].as_f64()).unwrap_or(0.0);
        details.push(m(
            "detailsRsmLack",
            &[
                ("f", num("fixed2", f(&line["f"]).unwrap_or(f64::NAN))),
                ("lack", count(line["df"].as_f64().unwrap_or(0.0) as usize)),
                ("pure", count(pure as usize)),
                ("p", super::p_shown(f(&line["p"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    let aliased: Vec<Value> = value["aliased"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, t))).collect();
    if !aliased.is_empty() {
        details.push(m("detailsFacAliased", &[("terms", list(aliased))]));
    }
    if meta["trace"].as_bool() != Some(false) {
        details.push(p("detailsMixTrace"));
    }
    if df_error > 0 {
        let cut = (3.0 * rank as f64 / n.max(1) as f64).min(0.99);
        details.push(m("detailsFacUnusual", &[("cut", num("fixed4", cut))]));
    }
    details.push(p("detailsMixReference"));
    (plain, details)
}
