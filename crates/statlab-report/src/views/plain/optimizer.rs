//! In plain words and The details for the Response optimizer (P6), with the words of its tables,
//! readings, curves and glossary.

use serde_json::{Value, json};

use super::{join, list, m, num, p, share};
use crate::scripts::fit_regression::term_name;
use crate::scripts::optimizer::{continuous_names, response_names};

/// The most responses In plain words speaks of one by one.
const MOST_RESPONSES: usize = 5;
/// A model explaining less than this share of its response reads as rough.
const WEAK: f64 = 0.5;
/// How near an end of its range (as a share of the range) a setting counts as at it.
const AT_END: f64 = 1e-9;

words! {
    // Tables.
    optSolutionCaption: "Settings that best meet the goals", "Valores que mejor cumplen las metas";
    optGroupsCaption: "Groups that best meet the goals", "Grupos que mejor cumplen las metas";
    optPredictor: "Predictor", "Predictor";
    optSetting: "Setting", "Valor";
    optLow: "Low in the data", "Mínimo en los datos";
    optHigh: "High in the data", "Máximo en los datos";
    optResponsesCaption: "The responses at those settings", "Las respuestas con esos valores";
    optResponse: "Response", "Respuesta";
    optGoal: "Goal", "Meta";
    optLower: "Lower", "Inferior";
    optTargetHead: "Target", "Objetivo";
    optUpper: "Upper", "Superior";
    optWeight: "Weight", "Peso";
    optImportance: "Importance", "Importancia";
    optD: "Desirability", "Deseabilidad";
    optMaximize: "Maximize", "Maximizar";
    optMinimize: "Minimize", "Minimizar";
    optTarget: "Target", "Objetivo";
    optCompositeCaption: "Composite desirability", "Deseabilidad compuesta";
    optComposite: "Composite desirability", "Deseabilidad compuesta";
    optModelsCaption: "The model of each response", "El modelo de cada respuesta";
    optN: "N", "N";
    optLevel: "Level", "Nivel";
    optLevelsCaption: "{factor} at each level, the other predictors at the solution", "{factor} en cada nivel, los demás predictores en la solución";
    optCurveKey: "The solid line is the composite desirability and each dashed line one response's own; the point is the solution.", "La línea continua es la deseabilidad compuesta y cada línea discontinua la de una respuesta; el punto es la solución.";
    optCurveTitle: "Desirability across {name}, the other predictors at the solution", "Deseabilidad a lo largo de {name}, los demás predictores en la solución";

    // Readings.
    optReadingD: "Composite desirability D = {d}.", "Deseabilidad compuesta D = {d}.";
    optReadingMany: "D is flat at the solution, so other settings do as well: this is one of many best points.", "D es plana en la solución, así que otros valores la igualan: este es uno de muchos puntos óptimos.";
    optReadingNotMet: "No setting gives every response a desirability above 0, so the solution maximizes the mean of the desirabilities weighed by importance instead.", "Ningún valor da a cada respuesta una deseabilidad mayor que 0, así que la solución maximiza en su lugar la media de las deseabilidades ponderada por la importancia.";
    optReadingEdge: "At an end of its range in the data: {names}.", "En un extremo de su rango en los datos: {names}.";

    // Glossary.
    optTerm: "Response optimizer", "Optimizador de respuestas";
    glossaryOptimizer: "a search for the settings of the predictors that best meet a goal for each response at once (a maximum, a minimum or a target), on each response's fitted regression model.", "una búsqueda de los valores de los predictores que mejor cumplen a la vez una meta para cada respuesta (un máximo, un mínimo o un objetivo), sobre el modelo de regresión ajustado de cada respuesta.";
    optDTerm: "Desirability", "Deseabilidad";
    glossaryDesirability: "a score from 0 (the goal missed: past the limit) to 1 (the goal met in full) for each response's fit; the composite desirability D is their weighted geometric mean, 0 when any one is 0.", "una puntuación de 0 (meta no cumplida: más allá del límite) a 1 (meta cumplida del todo) para el ajuste de cada respuesta; la deseabilidad compuesta D es su media geométrica ponderada, 0 si alguna es 0.";

    // In plain words.
    plainOptAsk: "You asked which settings of {predictors} best meet your goals for {responses} at once, from {n} rows where every one of them was recorded.", "Preguntaste qué valores de {predictors} cumplen mejor a la vez tus metas para {responses}, a partir de {n} filas donde se registraron todos.";
    plainOptGoalMax: "For {response} you want as much as possible: {lower} or less is no good, and {target} or more is all you need.", "Para {response} quieres lo más posible: {lower} o menos no sirve, y {target} o más es todo lo que necesitas.";
    plainOptGoalMin: "For {response} you want as little as possible: {upper} or more is no good, and {target} or less is all you need.", "Para {response} quieres lo menos posible: {upper} o más no sirve, y {target} o menos es todo lo que necesitas.";
    plainOptGoalTarget: "For {response} you want {target}: {lower} or less, or {upper} or more, is no good.", "Para {response} quieres {target}: {lower} o menos, o {upper} o más, no sirve.";
    plainOptGoalsMore: "The table gives the goals of {count} more responses.", "La tabla da las metas de {count} respuestas más.";
    plainOptHow: "StatLab fitted a model of each response to the settings, scored each setting from 0 (a goal missed) to 1 (every goal met in full), and searched the range of your data for the highest score.", "StatLab ajustó un modelo de cada respuesta a los valores, puntuó cada valor de 0 (una meta no cumplida) a 1 (todas las metas cumplidas del todo) y buscó en el rango de tus datos la puntuación más alta.";
    plainOptBest: "The best settings are {settings}.", "Los mejores valores son {settings}.";
    plainOptClosest: "StatLab found no setting in the range of your data that meets every goal at once: at each one it tried, some response lands past its limit. The settings that come closest on average are {settings}.", "StatLab no encontró ningún valor en el rango de tus datos que cumpla todas las metas a la vez: con cada uno que probó, alguna respuesta cae más allá de su límite. Los valores que más se acercan en promedio son {settings}.";
    plainOptAt: "There {response} should come out at about {fit}, which scores {d} on its own goal.", "Ahí {response} debería salir en cerca de {fit}, que puntúa {d} en su propia meta.";
    plainOptRange: "The average {response} at those settings likely lies between {ciLow} and {ciHigh}, and a single new part between {piLow} and {piHigh}; ranges worked out this way hold the true value in {share} studies like this one.", "El promedio de {response} con esos valores probablemente está entre {ciLow} y {ciHigh}, y una sola pieza nueva entre {piLow} y {piHigh}; los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainOptAtMore: "The table gives {count} more responses at those settings.", "La tabla da {count} respuestas más con esos valores.";
    plainOptAllMet: "Every goal is met in full, so the score is 1, and settings nearby do just as well: choose among them by cost, speed or convenience.", "Todas las metas se cumplen del todo, así que la puntuación es 1, y los valores cercanos funcionan igual de bien: elige entre ellos por costo, rapidez o comodidad.";
    plainOptScore: "Taken as a whole the score is {d} out of 1.", "En conjunto la puntuación es {d} de 1.";
    plainOptTradeoff: "The goal for {met} is met in full; the goal for {short} is not, either because pushing further there would cost the others or because the range you tried ends there.", "La meta de {met} se cumple del todo; la de {short} no, porque empujar más ahí costaría a las demás o porque el rango que probaste termina ahí.";
    plainOptShortAll: "No response reaches its goal in full: each gives a little so the others can do better.", "Ninguna respuesta cumple su meta del todo: cada una cede un poco para que las demás mejoren.";
    plainOptMany: "Other settings score the same, so this is one of several best points.", "Otros valores puntúan igual, así que este es uno de varios puntos óptimos.";
    plainOptNone: "Loosen a limit, give the goals that matter less a lower importance, or try settings beyond the range you measured.", "Afloja un límite, da menos importancia a las metas que importan menos o prueba valores fuera del rango que mediste.";
    plainOptWeak: "The model of {response} explains only {rsq}% of its ups and downs, so its prediction here is rough.", "El modelo de {response} explica solo el {rsq}% de sus subidas y bajadas, así que su predicción aquí es aproximada.";
    plainOptEdge: "The best value found for {names} lies at an end of the range you tried; the best may lie further out, where your data cannot say.", "El mejor valor hallado para {names} queda en un extremo del rango que probaste; lo mejor puede estar más allá, donde tus datos no pueden decir nada.";
    plainOptNext: "Next, make a few parts at these settings and check that {responses} come out where the models say before you change the process.", "Después, haz unas cuantas piezas con estos valores y comprueba que {responses} salen donde dicen los modelos antes de cambiar el proceso.";

    // The details.
    detailsOptModels: "Each of the {count} responses is fitted by least squares on {terms}, from {n} rows, with each continuous predictor coded to u = (x − m)/h over its range in the data (m its middle, h half its width) and each categorical one by (1, 0) indicators against its first level; at each combination of levels a model is then a quadratic in u.", "Cada una de las {count} respuestas se ajusta por mínimos cuadrados con {terms}, a partir de {n} filas, con cada predictor continuo codificado como u = (x − m)/h sobre su rango en los datos (m su punto medio, h la mitad de su ancho) y cada categórico con indicadores (1, 0) contra su primer nivel; en cada combinación de niveles un modelo es entonces una cuadrática en u.";
    detailsOptD: "Derringer and Suich's desirability: to maximize, d = ((ŷ − L)/(T − L))ʳ between the lower limit L and the target T; to minimize, d = ((U − ŷ)/(U − T))ʳ between T and the upper limit U; for a target, the rising side below T and the falling side above it; r is the response's weight. The composite D = (Π dᵢ^wᵢ)^(1/Σwᵢ), wᵢ each response's importance, is {d} here.", "Deseabilidad de Derringer y Suich: para maximizar, d = ((ŷ − L)/(T − L))ʳ entre el límite inferior L y el objetivo T; para minimizar, d = ((U − ŷ)/(U − T))ʳ entre T y el límite superior U; para un objetivo, el lado creciente bajo T y el decreciente sobre él; r es el peso de la respuesta. La compuesta D = (Π dᵢ^wᵢ)^(1/Σwᵢ), wᵢ la importancia de cada respuesta, vale {d} aquí.";
    detailsOptSearch: "The search covers the data's range of each continuous predictor and every combination of the categorical levels: D on a grid, Nelder and Mead's simplex from the best grid points, then Newton's method on the Karush-Kuhn-Tucker conditions of Σ wᵢ ln dᵢ with the responses at their targets and the predictors at their ends held there.", "La búsqueda cubre el rango de los datos de cada predictor continuo y cada combinación de los niveles categóricos: D en una rejilla, el símplex de Nelder y Mead desde los mejores puntos de la rejilla, y luego el método de Newton sobre las condiciones de Karush-Kuhn-Tucker de Σ wᵢ ln dᵢ con las respuestas en sus objetivos y los predictores en sus extremos fijos ahí.";
    detailsOptUnique: "Those conditions solve exactly at the solution, and no other start of the search reached as high a D, so it is the one best point the search found.", "Esas condiciones se resuelven exactamente en la solución, y ningún otro arranque de la búsqueda llegó a una D tan alta, así que es el único punto óptimo que halló la búsqueda.";
    detailsOptMany: "D is flat at the solution (every response fully met, or a ridge), or another start of the search reached the same D elsewhere, so it is one of several best points.", "D es plana en la solución (todas las respuestas cumplidas del todo, o una cresta), u otro arranque de la búsqueda llegó a la misma D en otro lugar, así que es uno de varios puntos óptimos.";
    detailsOptMean: "No point of the grid has D above 0, and climbing the smallest margin min ((ŷᵢ − Lᵢ)/(Tᵢ − Lᵢ), (Uᵢ − ŷᵢ)/(Uᵢ − Tᵢ)) from its best points found no setting inside every limit, so the search maximized Σ wᵢdᵢ/Σ wᵢ instead.", "Ningún punto de la rejilla tiene D mayor que 0, y subir el menor margen min ((ŷᵢ − Lᵢ)/(Tᵢ − Lᵢ), (Uᵢ − ŷᵢ)/(Uᵢ − Tᵢ)) desde sus mejores puntos no halló ningún valor dentro de todos los límites, así que la búsqueda maximizó en su lugar Σ wᵢdᵢ/Σ wᵢ.";
    detailsOptIntervals: "At the solution each fit has SE fit = S·√h₀ with h₀ = x₀ᵀ(XᵀX)⁻¹x₀; the {level}% confidence interval for the mean is fit ± t·SE fit and the prediction interval for one new value fit ± t·S·√(1 + h₀), t the 1 − α/2 point of Student's t on each model's error degrees of freedom.", "En la solución cada ajuste tiene EE del ajuste = S·√h₀ con h₀ = x₀ᵀ(XᵀX)⁻¹x₀; el intervalo de confianza del {level}% para la media es ajuste ± t·EE del ajuste y el intervalo de predicción para un valor nuevo ajuste ± t·S·√(1 + h₀), t el punto 1 − α/2 de la t de Student con los grados de libertad del error de cada modelo.";
    detailsOptReference: "StatLab solves each least squares by Householder QR in double-double arithmetic. Reference: Derringer and Suich, \"Simultaneous Optimization of Several Response Variables\", Journal of Quality Technology 12 (1980); Myers, Montgomery and Anderson-Cook, Response Surface Methodology, 4th ed., chapter 7.", "StatLab resuelve cada mínimo cuadrado por QR de Householder en aritmética doble-doble. Referencia: Derringer y Suich, \"Simultaneous Optimization of Several Response Variables\", Journal of Quality Technology 12 (1980); Myers, Montgomery y Anderson-Cook, Response Surface Methodology, 4.ª ed., capítulo 7.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The predictors' names: the continuous first, then the categorical.
fn predictor_names(meta: &Value) -> Vec<String> {
    let mut names = continuous_names(meta);
    names.extend(meta["categorical"].as_array().into_iter().flatten().map(|c| c["name"].as_str().unwrap_or_default().to_owned()));
    names
}

/// The continuous predictors at an end of their range in the data.
fn at_ends(meta: &Value, value: &Value) -> Vec<Value> {
    continuous_names(meta)
        .iter()
        .enumerate()
        .filter(|&(j, _)| {
            let (Some(x), Some(low), Some(high)) = (f(&value["settings"][j]), f(&value["low"][j]), f(&value["high"][j])) else {
                return false;
            };
            let near = AT_END * (high - low);
            x - low <= near || high - x <= near
        })
        .map(|(_, name)| json!(name))
        .collect()
}

/// The readings under the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let mut out = vec![m("optReadingD", &[("d", num("fixed4", f(&value["composite"]).unwrap_or(f64::NAN)))])];
    if value["met"].as_bool() == Some(false) {
        out.push(p("optReadingNotMet"));
    } else if value["unique"].as_bool() == Some(false) {
        out.push(p("optReadingMany"));
    }
    let ends = at_ends(meta, value);
    if !ends.is_empty() {
        out.push(m("optReadingEdge", &[("names", list(ends))]));
    }
    out
}

/// The settings at the solution, as "name value" items.
fn settings_list(meta: &Value, value: &Value) -> Value {
    let mut items: Vec<Value> = continuous_names(meta)
        .iter()
        .enumerate()
        .map(|(j, name)| {
            m("plainFitSetting", &[("name", json!(name)), ("value", num("sig6", f(&value["settings"][j]).unwrap_or(f64::NAN)))])
        })
        .collect();
    for (k, factor) in meta["categorical"].as_array().into_iter().flatten().enumerate() {
        let level = value["levels"][k].as_u64().unwrap_or(0) as usize;
        items.push(m("plainFitSetting", &[("name", factor["name"].clone()), ("value", factor["levels"][level].clone())]));
    }
    list(items)
}

/// In plain words and The details of a run of the Response optimizer.
pub fn optimizer_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let goals = meta["responses"].as_array().cloned().unwrap_or_default();
    let out = value["responses"].as_array().cloned().unwrap_or_default();
    let names = response_names(meta);
    let responses = list(names.iter().map(|name| json!(name)).collect());
    let predictors = list(predictor_names(meta).iter().map(|name| json!(name)).collect());
    let n = out.first().and_then(|r| f(&r["n"])).unwrap_or(0.0);
    let sig = |x: Option<f64>| num("sig6", x.unwrap_or(f64::NAN));
    let fixed4 = |x: Option<f64>| num("fixed4", x.unwrap_or(f64::NAN));
    let composite = f(&value["composite"]);
    let met = value["met"].as_bool() == Some(true);
    let unique = value["unique"].as_bool() == Some(true);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question and the goals.
    let mut opening = vec![m("plainOptAsk", &[("predictors", predictors), ("responses", responses.clone()), ("n", num("count", n))])];
    for goal in goals.iter().take(MOST_RESPONSES) {
        let values = [
            ("response", goal["name"].clone()),
            ("lower", sig(f(&goal["lower"]))),
            ("target", sig(f(&goal["target"]))),
            ("upper", sig(f(&goal["upper"]))),
        ];
        let key = match goal["goal"].as_str() {
            Some("maximize") => "plainOptGoalMax",
            Some("minimize") => "plainOptGoalMin",
            _ => "plainOptGoalTarget",
        };
        opening.push(m(key, &values));
    }
    if goals.len() > MOST_RESPONSES {
        opening.push(m("plainOptGoalsMore", &[("count", num("count", (goals.len() - MOST_RESPONSES) as f64))]));
    }
    opening.push(p("plainOptHow"));
    plain.push(join(opening));

    // The answer: the settings and each response there.
    let settings = settings_list(meta, value);
    let mut answer = vec![if met { m("plainOptBest", &[("settings", settings)]) } else { m("plainOptClosest", &[("settings", settings)]) }];
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    for (goal, at) in goals.iter().zip(&out).take(MOST_RESPONSES) {
        answer.push(m(
            "plainOptAt",
            &[("response", goal["name"].clone()), ("fit", sig(f(&at["fit"]))), ("d", fixed4(f(&at["desirability"])))],
        ));
    }
    if out.len() > MOST_RESPONSES {
        answer.push(m("plainOptAtMore", &[("count", num("count", (out.len() - MOST_RESPONSES) as f64))]));
    }
    plain.push(join(answer));
    let ranges: Vec<Value> = goals
        .iter()
        .zip(&out)
        .take(MOST_RESPONSES)
        .filter(|(_, at)| f(&at["lower"]).is_some() && f(&at["piLower"]).is_some())
        .map(|(goal, at)| {
            m(
                "plainOptRange",
                &[
                    ("response", goal["name"].clone()),
                    ("ciLow", sig(f(&at["lower"]))),
                    ("ciHigh", sig(f(&at["upper"]))),
                    ("piLow", sig(f(&at["piLower"]))),
                    ("piHigh", sig(f(&at["piUpper"]))),
                    ("share", share(level)),
                ],
            )
        })
        .collect();
    if !ranges.is_empty() {
        plain.push(join(ranges));
    }

    // How well the goals are met.
    if !met {
        plain.push(p("plainOptNone"));
    } else if composite == Some(1.0) {
        plain.push(p("plainOptAllMet"));
    } else {
        let mut said = vec![m("plainOptScore", &[("d", fixed4(composite))])];
        let (full, short): (Vec<usize>, Vec<usize>) = (0..out.len()).partition(|&i| f(&out[i]["desirability"]) == Some(1.0));
        let named = |is: &[usize]| list(is.iter().map(|&i| json!(names.get(i).cloned().unwrap_or_default())).collect());
        if full.is_empty() {
            if out.len() > 1 {
                said.push(p("plainOptShortAll"));
            }
        } else {
            said.push(m("plainOptTradeoff", &[("met", named(&full)), ("short", named(&short))]));
        }
        if !unique {
            said.push(p("plainOptMany"));
        }
        plain.push(join(said));
    }

    // How far to trust it, and what to do next.
    let mut cautions = Vec::new();
    for (goal, at) in goals.iter().zip(&out) {
        if let Some(r) = f(&at["rSquared"]).filter(|&r| r < WEAK) {
            cautions.push(m("plainOptWeak", &[("response", goal["name"].clone()), ("rsq", num("fixed2", 100.0 * r))]));
        }
    }
    let ends = at_ends(meta, value);
    if !ends.is_empty() {
        cautions.push(m("plainOptEdge", &[("names", list(ends))]));
    }
    if !cautions.is_empty() {
        plain.push(join(cautions));
    }
    plain.push(m("plainOptNext", &[("responses", responses)]));

    // The details.
    let names_all = predictor_names(meta);
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_names = list(terms.iter().map(|term| json!(term_name(&names_all, term))).collect());
    details.push(m("detailsOptModels", &[("count", num("count", goals.len() as f64)), ("terms", term_names), ("n", num("count", n))]));
    details.push(m("detailsOptD", &[("d", fixed4(composite))]));
    let mut search = vec![p("detailsOptSearch")];
    search.push(p(if !met {
        "detailsOptMean"
    } else if unique {
        "detailsOptUnique"
    } else {
        "detailsOptMany"
    }));
    details.push(join(search));
    details.push(m("detailsOptIntervals", &[("level", num("number", f(&meta["level"]).unwrap_or(95.0)))]));
    details.push(p("detailsOptReference"));
    (plain, details)
}
