//! In plain words and The details for Best subsets (P6), with the words of its table, readings and
//! glossary beyond Fit regression model's.

use serde_json::{Value, json};

use super::{join, list, m, num, p};
use crate::scripts::best_subsets::{always_names, free_names, vars_of};

/// How far above p a Mallows' Cp may be and still read as close to it.
const CP_CLOSE: f64 = 2.0;

words! {
    // Table.
    bsCaption: "Best subsets regression of {response}", "Regresión de mejores subconjuntos de {response}";
    bsVars: "Vars", "Vars";

    // Readings.
    bsBestAdj: "Largest R-sq(adj): {predictors}, {adj}%.", "Mayor R-cuad.(ajust.): {predictors}, {adj}%.";
    bsBestPred: "Largest R-sq(pred): {predictors}, {pred}%.", "Mayor R-cuad.(pred.): {predictors}, {pred}%.";
    bsAlwaysReading: "In every model: {predictors}.", "En todos los modelos: {predictors}.";
    bsSkipped: "Some subsets were left out: their predictors are combinations of one another, or they leave no row for the error.", "Algunos subconjuntos se dejaron fuera: sus predictores son combinaciones unos de otros, o no dejan filas para el error.";

    // Glossary.
    bsTerm: "Best subsets", "Mejores subconjuntos";
    glossaryBestSubsets: "fitting a regression on every combination of the candidate predictors and listing the few with the largest R² of each size, to choose among with R²(adj), R²(pred), Mallows' Cp and what you know of the process.", "ajustar una regresión con cada combinación de los predictores candidatos y listar las pocas de mayor R² de cada tamaño, para elegir entre ellas con R²(ajust.), R²(pred.), la Cp de Mallows y lo que sabes del proceso.";

    // In plain words.
    plainBsAsk: "You asked which of {predictors} best explain {response}, from {n} rows where every one of them was recorded. StatLab tried every combination of them, {count} in all, and kept the {best} that come closest to {response} for each number of settings.", "Preguntaste cuáles de {predictors} explican mejor {response}, a partir de {n} filas donde se registraron todos. StatLab probó cada combinación de ellos, {count} en total, y se quedó con las {best} que más se acercan a {response} para cada cantidad de valores.";
    plainBsAskOne: "You asked which of {predictors} best explain {response}, from {n} rows where every one of them was recorded. StatLab tried every combination of them, {count} in all, and kept the one that comes closest to {response} for each number of settings.", "Preguntaste cuáles de {predictors} explican mejor {response}, a partir de {n} filas donde se registraron todos. StatLab probó cada combinación de ellos, {count} en total, y se quedó con la que más se acerca a {response} para cada cantidad de valores.";
    plainBsAskAlways: "Every combination also holds {always}.", "Cada combinación incluye además {always}.";
    plainBsFlat: "Every {response} is the same, so there is nothing for the settings to explain.", "Todos los valores de {response} son iguales, así que no hay nada que los valores tengan que explicar.";
    plainBsSingle: "The best single setting, {name}, explains {rsq}% of the ups and downs in {response}.", "El mejor valor por sí solo, {name}, explica el {rsq}% de las subidas y bajadas de {response}.";
    plainBsAll: "All of them together explain {rsq}%.", "Todos juntos explican el {rsq}%.";
    plainBsPick: "The combination that best weighs coming close against the number of settings it uses is {predictors}: it explains {rsq}% of the ups and downs in {response}, and the rows sit a typical distance of {s} above or below it.", "La combinación que mejor equilibra acercarse con la cantidad de valores que usa es {predictors}: explica el {rsq}% de las subidas y bajadas de {response}, y las filas quedan a una distancia típica de {s} por encima o por debajo de ella.";
    plainBsExact: "The combination {predictors} matches {response} exactly in every row, so nothing is left for luck to explain.", "La combinación {predictors} coincide exactamente con {response} en cada fila, así que no queda nada que el azar tenga que explicar.";
    plainBsMissing: "StatLab also scores how much a combination leaves out, by comparing its leftover scatter with that of all the settings together: one that leaves out nothing that matters scores about the count of numbers in its formula, one for each setting and one to start from.", "StatLab también califica cuánto deja fuera una combinación, comparando su dispersión sobrante con la de todos los valores juntos: una que no deja fuera nada que importe saca cerca de la cantidad de números de su fórmula, uno por cada valor y uno para empezar.";
    plainBsCpClose: "This one scores {cp} against {count}, close to that count, so it leaves out nothing that clearly matters.", "Esta saca {cp} contra {count}, cerca de esa cantidad, así que no deja fuera nada que claramente importe.";
    plainBsCpFar: "This one scores {cp} against {count}, well above that count, so it likely leaves out a setting that matters; the best combination scoring close to its count is {predictors}.", "Esta saca {cp} contra {count}, muy por encima de esa cantidad, así que probablemente deja fuera un valor que importa; la mejor combinación que saca cerca de su cantidad es {predictors}.";
    plainBsCpFarNone: "This one scores {cp} against {count}, well above that count, so it likely leaves out a setting that matters.", "Esta saca {cp} contra {count}, muy por encima de esa cantidad, así que probablemente deja fuera un valor que importa.";
    plainBsCaution: "Picking the closest of many combinations flatters the winner: on new rows it will usually come a little less close. Settings that move together in these rows can stand in for each other, so the data alone cannot always say which of them acts.", "Elegir la más cercana entre muchas combinaciones favorece a la ganadora: con filas nuevas por lo general se acercará un poco menos. Los valores que se mueven juntos en estas filas pueden sustituirse entre sí, así que los datos solos no siempre pueden decir cuál de ellos actúa.";
    plainBsNext: "Next, fit the combination you choose with Fit regression model to see which way each setting pushes and to check for odd rows, and confirm it with new data or an experiment.", "Después, ajusta la combinación que elijas con Ajustar modelo de regresión para ver hacia dónde empuja cada valor y revisar filas raras, y confírmala con datos nuevos o un experimento.";

    // The details.
    detailsBsMethod: "Best subsets regression of {response} on {k} free predictors ({predictors}){always}: all 2ᵏ − 1 = {count} subsets fitted by least squares on n = {n} rows, the {best} with the smallest SSE (largest R²) kept for each size, ties in the order the subsets are taken.", "Regresión de mejores subconjuntos de {response} sobre {k} predictores libres ({predictors}){always}: los 2ᵏ − 1 = {count} subconjuntos ajustados por mínimos cuadrados con n = {n} filas, los {best} de menor SCE (mayor R²) elegidos para cada tamaño, los empates en el orden en que se toman los subconjuntos.";
    detailsBsAlways: ", with {predictors} in every model", ", con {predictors} en todos los modelos";
    detailsBsCp: "Mallows' Cp = SSEₚ/MSE(full) − n + 2p, with MSE(full) from the model of every predictor (p = {p}), whose own Cp is p by construction; a model that misses no term that matters has Cp near p.", "La Cp de Mallows = SCEₚ/MCE(completo) − n + 2p, con MCE(completo) del modelo con todos los predictores (p = {p}), cuya propia Cp es p por construcción; un modelo al que no le falta ningún término que importe tiene una Cp cerca de p.";
    detailsBsNoCp: "Mallows' Cp has no value: the model of every predictor leaves no error to measure the others against.", "La Cp de Mallows no tiene valor: el modelo con todos los predictores no deja error con el cual medir a los demás.";
    detailsBsPick: "By R²(adj) = 1 − MSE/(SST/(n − 1)), the best model is {predictors}: p = {p}, R² = {r2}%, R²(adj) = {adj}%, S = {s}.", "Por R²(ajust.) = 1 − MCE/(SCT/(n − 1)), el mejor modelo es {predictors}: p = {p}, R² = {r2}%, R²(ajust.) = {adj}%, S = {s}.";
    detailsBsPickPred: "Its R²(pred) = 1 − PRESS/SST is {pred}%.", "Su R²(pred.) = 1 − PRESS/SCT es {pred}%.";
    detailsBsPickCp: "Its Cp is {cp} against p = {p}.", "Su Cp es {cp} contra p = {p}.";
    detailsBsCriteria: "AICc and BIC are those of Fit regression model, −2 ln L = n ln(SSE/n) + n + n ln 2π, charging 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) and (p + 1) ln n; smaller is better.", "AICc y BIC son los de Ajustar modelo de regresión, −2 ln L = n ln(SCE/n) + n + n ln 2π, que cobran 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) y (p + 1) ln n; menor es mejor.";
    detailsBsCaution: "R² never falls when a predictor is added, so compare it only within a size; R²(adj), R²(pred), Cp, AICc and BIC charge for size. The search makes the best models look better than they are, and the p-values of a model chosen this way are too small: refit it with Fit regression model to test its terms and check its residuals.", "R² nunca baja al agregar un predictor, así que compárala solo dentro de un tamaño; R²(ajust.), R²(pred.), Cp, AICc y BIC cobran por el tamaño. La búsqueda hace que los mejores modelos parezcan mejores de lo que son, y los valores p de un modelo elegido así son demasiado pequeños: vuelve a ajustarlo con Ajustar modelo de regresión para probar sus términos y revisar sus residuos.";
    detailsBsNumerics: "StatLab ranks every subset by its error from the centred cross-products, factored as LDLᵀ in double-double arithmetic, and refits each model kept by Householder QR in double-double, which reproduces Hald's cement as Montgomery, Peck and Vining print it (Introduction to Linear Regression Analysis, 5th ed., 2012, Table 10.1).", "StatLab ordena cada subconjunto por su error a partir de los productos cruzados centrados, factorizados como LDLᵀ en aritmética doble-doble, y vuelve a ajustar cada modelo elegido por QR de Householder en doble-doble, lo que reproduce el cemento de Hald como lo imprimen Montgomery, Peck y Vining (Introduction to Linear Regression Analysis, 5.ª ed., 2012, Tabla 10.1).";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn names_of(names: &[String], vars: &[usize]) -> Value {
    list(vars.iter().map(|&v| json!(names.get(v).cloned().unwrap_or_default())).collect())
}

/// The model with the largest R²(adj), the first such in the table's order.
fn best_by(models: &[Value], key: &str) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, model) in models.iter().enumerate() {
        if let Some(v) = f(&model[key])
            && best.is_none_or(|(_, b)| v > b)
        {
            best = Some((i, v));
        }
    }
    best.map(|(i, _)| i)
}

/// The readings: the best model by R²(adj) and by R²(pred), and the predictors in every model.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let names = free_names(meta);
    let models = value["models"].as_array().cloned().unwrap_or_default();
    let mut out = Vec::new();
    let always = always_names(meta);
    if !always.is_empty() {
        out.push(m("bsAlwaysReading", &[("predictors", list(always.iter().map(|a| json!(a)).collect()))]));
    }
    if let Some(i) = best_by(&models, "rSquaredAdj") {
        out.push(m(
            "bsBestAdj",
            &[
                ("predictors", names_of(&names, &vars_of(&models[i]))),
                ("adj", num("fixed2", 100.0 * f(&models[i]["rSquaredAdj"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    if let Some(i) = best_by(&models, "rSquaredPred") {
        out.push(m(
            "bsBestPred",
            &[
                ("predictors", names_of(&names, &vars_of(&models[i]))),
                ("pred", num("fixed2", 100.0 * f(&models[i]["rSquaredPred"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    let best = meta["best"].as_u64().unwrap_or(1) as usize;
    let k = names.len();
    // Each size keeps min(best, C(k, size)) models when every subset can be fitted.
    let mut expected = 0usize;
    let mut choose = 1usize;
    for size in 1..=k {
        choose = choose * (k + 1 - size) / size;
        expected += choose.min(best);
    }
    if models.len() < expected {
        out.push(p("bsSkipped"));
    }
    out
}

/// In plain words and The details of Best subsets.
pub fn best_subsets_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = free_names(meta);
    let always = always_names(meta);
    let models = value["models"].as_array().cloned().unwrap_or_default();
    let k = names.len();
    let n = value["n"].as_u64().unwrap_or(0) as f64;
    let full_p = value["fullP"].as_u64().unwrap_or(0) as f64;
    let best = meta["best"].as_u64().unwrap_or(1) as f64;
    let count = (1u64 << k.min(63)) as f64 - 1.0;
    let all_names: Vec<Value> = names.iter().map(|name| json!(name)).collect();
    let always_list = list(always.iter().map(|a| json!(a)).collect());
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![m(
        if best == 1.0 { "plainBsAskOne" } else { "plainBsAsk" },
        &[
            ("predictors", list(all_names.clone())),
            ("response", response.clone()),
            ("n", num("count", n)),
            ("count", num("count", count)),
            ("best", num("count", best)),
        ],
    )];
    if !always.is_empty() {
        opening.push(m("plainBsAskAlways", &[("always", always_list.clone())]));
    }
    plain.push(join(opening));
    details.push(m(
        "detailsBsMethod",
        &[
            ("response", response.clone()),
            ("k", num("count", k as f64)),
            ("predictors", list(all_names)),
            ("always", if always.is_empty() { json!("") } else { m("detailsBsAlways", &[("predictors", always_list.clone())]) }),
            ("count", num("count", count)),
            ("n", num("count", n)),
            ("best", num("count", best)),
        ],
    ));

    let flat = models.iter().all(|model| f(&model["rSquared"]).is_none());
    if flat {
        plain.push(m("plainBsFlat", &[("response", response.clone())]));
        details.push(p("detailsFitFlat"));
        details.push(p("detailsBsNumerics"));
        return (plain, details);
    }

    // The best single setting and all of them.
    let mut reach = Vec::new();
    if let Some(single) = models.iter().find(|model| model["size"].as_u64() == Some(1))
        && let Some(r2) = f(&single["rSquared"])
    {
        reach.push(m(
            "plainBsSingle",
            &[("name", names_of(&names, &vars_of(single))), ("rsq", num("fixed2", 100.0 * r2)), ("response", response.clone())],
        ));
    }
    if k > 1
        && let Some(full) = models.iter().find(|model| model["size"].as_u64() == Some(k as u64))
        && let Some(r2) = f(&full["rSquared"])
    {
        reach.push(m("plainBsAll", &[("rsq", num("fixed2", 100.0 * r2))]));
    }
    if !reach.is_empty() {
        plain.push(join(reach));
    }

    // The model that weighs closeness against size best.
    if let Some(i) = best_by(&models, "rSquaredAdj") {
        let chosen = &models[i];
        let vars = vars_of(chosen);
        let predictors = names_of(&names, &vars);
        let s = f(&chosen["s"]);
        let r2 = f(&chosen["rSquared"]).unwrap_or(f64::NAN);
        let pp = f(&chosen["p"]).unwrap_or(f64::NAN);
        if s == Some(0.0) {
            plain.push(m("plainBsExact", &[("predictors", predictors.clone()), ("response", response.clone())]));
        } else {
            let mut said = vec![m(
                "plainBsPick",
                &[
                    ("predictors", predictors.clone()),
                    ("rsq", num("fixed2", 100.0 * r2)),
                    ("response", response.clone()),
                    ("s", num("sig6", s.unwrap_or(f64::NAN))),
                ],
            )];
            match f(&chosen["rSquaredPred"]) {
                Some(pred) if pred > 0.0 => said.push(m("plainFitPredicts", &[("pred", num("fixed2", 100.0 * pred))])),
                Some(_) => said.push(p("plainFitPredictsNone")),
                None => {}
            }
            plain.push(join(said));
            // Whether it leaves out a setting that matters; the full model's Cp is p by construction.
            if let Some(cp) = f(&chosen["cp"])
                && vars.len() < k
            {
                let close = cp - pp <= CP_CLOSE;
                let mut words = vec![p("plainBsMissing")];
                if close {
                    words.push(m("plainBsCpClose", &[("cp", num("fixed2", cp)), ("count", num("count", pp))]));
                } else {
                    // The model of largest R²(adj) among those whose Cp is close to their p.
                    let near: Vec<Value> = models
                        .iter()
                        .filter(|model| {
                            vars_of(model) != vars && f(&model["cp"]).zip(f(&model["p"])).is_some_and(|(c, q)| c - q <= CP_CLOSE)
                        })
                        .cloned()
                        .collect();
                    match best_by(&near, "rSquaredAdj") {
                        Some(j) => words.push(m(
                            "plainBsCpFar",
                            &[("cp", num("fixed2", cp)), ("count", num("count", pp)), ("predictors", names_of(&names, &vars_of(&near[j])))],
                        )),
                        None => words.push(m("plainBsCpFarNone", &[("cp", num("fixed2", cp)), ("count", num("count", pp))])),
                    }
                }
                plain.push(join(words));
            }
        }
        let mut pick = vec![m(
            "detailsBsPick",
            &[
                ("predictors", predictors),
                ("p", num("count", pp)),
                ("r2", num("fixed2", 100.0 * r2)),
                ("adj", num("fixed2", 100.0 * f(&chosen["rSquaredAdj"]).unwrap_or(f64::NAN))),
                ("s", num("sig6", s.unwrap_or(f64::NAN))),
            ],
        )];
        if let Some(pred) = f(&chosen["rSquaredPred"]) {
            pick.push(m("detailsBsPickPred", &[("pred", num("fixed2", 100.0 * pred))]));
        }
        if let Some(cp) = f(&chosen["cp"]) {
            pick.push(m("detailsBsPickCp", &[("cp", num("fixed2", cp)), ("p", num("count", pp))]));
        }
        details.push(join(pick));
    }
    plain.push(p("plainBsCaution"));
    plain.push(p("plainBsNext"));

    let has_cp = models.iter().any(|model| f(&model["cp"]).is_some());
    details.push(if has_cp { m("detailsBsCp", &[("p", num("count", full_p))]) } else { p("detailsBsNoCp") });
    details.push(p("detailsBsCriteria"));
    details.push(p("detailsBsCaution"));
    details.push(p("detailsBsNumerics"));
    (plain, details)
}
