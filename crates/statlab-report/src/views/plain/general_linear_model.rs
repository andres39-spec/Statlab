//! In plain words and The details for the general linear model (P6g), with the words of its
//! tables and readings beyond Fit regression model's.

use serde_json::{Value, json};

use super::fit_regression::{ALPHA, plain_term, predictions_plain, unusual_plain};
use super::{chance, cutoff, join, list, m, num, p, p_value};
use crate::scripts::fit_regression::{coefficient_name, predictor_names, term_name};

/// The most levels In plain words lists a factor's averages for.
const MOST_LEVELS: usize = 8;
/// The most pairs In plain words names.
const MOST_PAIRS: usize = 6;

words! {
    // Tables.
    glmSeqCaption: "Analysis of variance (sequential sums of squares)", "Análisis de varianza (sumas de cuadrados secuenciales)";
    glmSeqSs: "Seq SS", "SC sec.";
    glmSeqMs: "Seq MS", "MC sec.";
    glmMeansCaption: "Fitted means of {response} for {term}", "Medias ajustadas de {response} para {term}";
    glmMean: "Fitted mean", "Media ajustada";
    glmSeMean: "SE mean", "EE de la media";
    glmCiHead: "{level}% CI", "IC de {level}%";
    glmTukeyCaption: "Tukey simultaneous tests for differences of the fitted means of {factor}", "Pruebas simultáneas de Tukey para diferencias de las medias ajustadas de {factor}";
    glmGroupingCaption: "Grouping of {factor} by Tukey's method at {level}% confidence", "Agrupación de {factor} por el método de Tukey con {level}% de confianza";
    glmSimultaneousHead: "{level}% simultaneous CI", "IC simultáneo de {level}%";
    // Readings.
    glmCodingNote: "Each factor is coded (1, 0, −1), its last level −1, so each coefficient is a level's departure from the average of its factor's levels; the last level's is minus the sum of the others'.",
        "Cada factor se codifica (1, 0, −1), su último nivel −1, así que cada coeficiente es la desviación de un nivel respecto al promedio de los niveles de su factor; la del último nivel es menos la suma de las demás.";
    glmAdjustedNote: "The analysis of variance gives each term's adjusted sum of squares, what it adds after every other term; the sequential table gives what each adds after the terms above it.",
        "El análisis de varianza da la suma de cuadrados ajustada de cada término, lo que agrega después de todos los demás; la tabla secuencial da lo que agrega cada uno después de los términos de arriba.";
    glmMeansNote: "Fitted means weigh every level of the other factors alike and hold each covariate at its mean, so unbalanced data do not tilt them.",
        "Las medias ajustadas pesan igual todos los niveles de los demás factores y fijan cada covariable en su media, así que los datos desbalanceados no las inclinan.";
    glmNoMeans: "Some coefficients are aliased, so the fitted means and their comparisons cannot be estimated.",
        "Algunos coeficientes tienen alias, así que las medias ajustadas y sus comparaciones no se pueden estimar.";
    glmTukeyDiffer: "{factor}: by Tukey's method, {count} of the {pairs} pairs of fitted means differ at α = {alpha}; the intervals hold all together with {level} confidence, each alone with {individual}.",
        "{factor}: según el método de Tukey, {count} de los {pairs} pares de medias ajustadas difieren con α = {alpha}; los intervalos se cumplen todos juntos con {level} de confianza, cada uno por separado con {individual}.";
    glmTukeyDifferOne: "{factor}: by Tukey's method, the one pair of fitted means differs at α = {alpha}; its interval holds with {level} confidence.",
        "{factor}: según el método de Tukey, el único par de medias ajustadas difiere con α = {alpha}; su intervalo se cumple con {level} de confianza.";
    glmTukeyNone: "{factor}: by Tukey's method, no pair of fitted means differs at α = {alpha}; the intervals hold all together with {level} confidence, each alone with {individual}.",
        "{factor}: según el método de Tukey, ningún par de medias ajustadas difiere con α = {alpha}; los intervalos se cumplen todos juntos con {level} de confianza, cada uno por separado con {individual}.";
    glmTermsMeans: "Fitted mean", "Media ajustada";
    glossaryGlmMean: "the model's mean of the response at a level of a factor, the other factors' levels weighed alike and each covariate at its mean.",
        "la media de la respuesta que da el modelo en un nivel de un factor, con los niveles de los demás factores ponderados por igual y cada covariable en su media.";

    // In plain words.
    plainGenAsk: "You asked how {response} differs between the levels of {factors}, from {n} rows where every one of them was recorded.",
        "Preguntaste cómo cambia {response} entre los niveles de {factors}, a partir de {n} filas donde se registraron todos.";
    plainGenAskCovariates: "{covariates} also changed from row to row, so StatLab first takes out how {response} moves with them, and then compares the levels as if they had been the same everywhere.",
        "{covariates} también cambiaron de fila en fila, así que StatLab primero quita cómo se mueve {response} con ellos, y luego compara los niveles como si hubieran sido iguales en todas partes.";
    plainGenAskTogether: "It also allows for an interaction, where the difference one factor makes depends on the level of another.",
        "También toma en cuenta una interacción, cuando la diferencia que hace un factor depende del nivel de otro.";
    plainGenMeans: "The averages of {response} for each {factor}, with the other factors weighed alike, are {list}.",
        "Los promedios de {response} para cada {factor}, con los demás factores ponderados por igual, son {list}.";
    plainGenLevelMean: "{mean} at {level}", "{mean} en {level}";
    plainGenMeansMore: "the table gives the other {count}", "la tabla da los otros {count}";
    plainGenPairsApart: "Comparing every pair of them, and allowing for how many pairs that makes, {list} differ by more than luck would give.",
        "Comparando cada par de ellos, y tomando en cuenta cuántos pares son, {list} difieren más de lo que daría el azar.";
    plainGenPairsNone: "Comparing every pair of them, and allowing for how many pairs that makes, no single pair stands clearly apart from luck.",
        "Comparando cada par de ellos, y tomando en cuenta cuántos pares son, ningún par se distingue claramente del azar.";
    plainGenPair: "{a} and {b}", "{a} y {b}";
    plainGenTwoApart: "The two differ by more than luck would give.", "Los dos difieren más de lo que daría el azar.";
    plainGenTwoNone: "The difference between the two could be luck.", "La diferencia entre los dos podría ser azar.";
    plainGenPairsMore: "{count} more pairs", "{count} pares más";
    plainGenDependsTwo: "{factors} work together: how much one matters depends on the level of the other, so read the averages of each combination of them in the table rather than one factor at a time.",
        "{factors} actúan juntos: cuánto importa uno depende del nivel del otro, así que lee los promedios de cada combinación de ellos en la tabla en vez de un factor a la vez.";
    plainGenDependsMore: "{factors} work together: how much each matters depends on the levels of the others, so read the averages of each combination of them in the table rather than one factor at a time.",
        "{factors} actúan juntos: cuánto importa cada uno depende de los niveles de los otros, así que lee los promedios de cada combinación de ellos en la tabla en vez de un factor a la vez.";
    plainGenNextReal: "Next: look at the plots of what is left over, each row's distance above or below the model; they should scatter evenly around zero with no pattern. Then set the factors that matter to their best levels and confirm the gain with a few new runs.",
        "Siguiente paso: mira las gráficas de lo que sobra, la distancia de cada fila por encima o por debajo del modelo; deben dispersarse parejo alrededor de cero sin patrón. Luego pon los factores que importan en sus mejores niveles y confirma la mejora con unas cuantas corridas nuevas.";

    // The details.
    detailsGenModel: "General linear model of {response} on {terms} by least squares, n = {n} rows and p = {p} coefficients with the constant; each factor of k levels is k − 1 columns coded (1, 0, −1), its last level −1 in each, so a coefficient is a level's departure from the unweighted average of its factor's levels. S = √MSE = {s}, R² = 1 − SSE/SST = {r2}%, R²(adj) = {adj}%.",
        "Modelo lineal general de {response} sobre {terms} por mínimos cuadrados, n = {n} filas y p = {p} coeficientes con la constante; cada factor de k niveles es k − 1 columnas codificadas (1, 0, −1), su último nivel −1 en cada una, así que un coeficiente es la desviación de un nivel respecto al promedio no ponderado de los niveles de su factor. S = √MCE = {s}, R² = 1 − SCE/SCT = {r2}%, R²(ajust.) = {adj}%.";
    detailsGenTests: "Adjusted (Type III) SS: the rise in SSE when a term's columns are removed and the rest refitted; sequential (Type I) SS: the fall in SSE when its columns are added after the terms above it, which add up to the model's SS = {ss}. Each F = MS/MSE on its columns' count and {df}; the model's F = {f}, p = {p}.",
        "SC ajustada (tipo III): el aumento de la SCE al quitar las columnas de un término y reajustar el resto; SC secuencial (tipo I): la baja de la SCE al agregar sus columnas después de los términos de arriba, que suman la SC del modelo = {ss}. Cada F = MC/MCE con el número de sus columnas y {df}; la F del modelo = {f}, p = {p}.";
    detailsGenMeans: "Fitted (least squares) means: x₀ᵀb, with every other factor's columns 0, so its levels count alike, and each covariate at its mean; SE = S·√(x₀ᵀ(XᵀX)⁻¹x₀), and the {level}% interval mean ± t·SE, t on {df} degrees of freedom.",
        "Medias ajustadas (de mínimos cuadrados): x₀ᵀb, con las columnas de cada otro factor en 0, así que sus niveles cuentan igual, y cada covariable en su media; EE = S·√(x₀ᵀ(XᵀX)⁻¹x₀), y el intervalo de {level}% media ± t·EE, t con {df} grados de libertad.";
    detailsGenTukey: "Tukey's comparisons of each factor alone in the model: for each pair of fitted means, d = x_bᵀb − x_aᵀb with SE(d) = S·√(dᵀ(XᵀX)⁻¹d) (Tukey-Kramer when the data are unbalanced), T = d/SE(d), the adjusted p-value P(Q > |T|·√2) for the studentized range of k means on {df} degrees of freedom, and the simultaneous interval d ± q(1 − α; k, {df})·SE(d)/√2.",
        "Comparaciones de Tukey de cada factor solo en el modelo: para cada par de medias ajustadas, d = x_bᵀb − x_aᵀb con EE(d) = S·√(dᵀ(XᵀX)⁻¹d) (Tukey-Kramer cuando los datos están desbalanceados), T = d/EE(d), el valor p ajustado P(Q > |T|·√2) del rango estudentizado de k medias con {df} grados de libertad, y el intervalo simultáneo d ± q(1 − α; k, {df})·EE(d)/√2.";
    detailsGenNoMeans: "With aliased columns the fitted means are not estimable functions of the coefficients, so StatLab gives neither the means nor their comparisons; remove the term or collect the missing combinations.",
        "Con columnas con alias las medias ajustadas no son funciones estimables de los coeficientes, así que StatLab no da las medias ni sus comparaciones; quita el término o junta las combinaciones que faltan.";
    detailsGenReference: "Assumes independent rows and normal errors with one spread at every combination, and, with covariates, the same slope at every level unless the model crosses them. StatLab solves the least squares by Householder QR in double-double arithmetic and the studentized range by its own integral. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., chapters 5 and 15.",
        "Supone filas independientes y errores normales con una sola dispersión en cada combinación, y, con covariables, la misma pendiente en cada nivel salvo que el modelo las cruce. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble y el rango estudentizado por su propia integral. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., capítulos 5 y 15.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// In plain words and The details of a general linear model.
pub fn glm_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = predictor_names(meta);
    let covariates = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_tests: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let s = f(&value["s"]);
    let r_squared = f(&value["rSquared"]);
    let model_p = f(&value["regression"]["p"]);
    let flat = r_squared.is_none();
    let exact = !flat && s == Some(0.0);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let factor_names: Vec<Value> = factors.iter().map(|factor| factor["name"].clone()).collect();
    let mut opening = vec![m("plainGenAsk", &[("response", response.clone()), ("factors", list(factor_names)), ("n", count(n))])];
    if covariates > 0 {
        let covariate_names = names.iter().take(covariates).map(|name| json!(name)).collect();
        opening.push(m("plainGenAskCovariates", &[("covariates", list(covariate_names)), ("response", response.clone())]));
    }
    if terms.iter().any(|term| term.len() > 1) {
        opening.push(p("plainGenAskTogether"));
    }
    plain.push(join(opening));

    // How well it fits, and how sure that is.
    if flat {
        plain.push(m("plainFitFlat", &[("response", response.clone())]));
    } else if exact {
        plain.push(m("plainFitExact", &[("response", response.clone())]));
    } else {
        let mut fits = vec![m(
            "plainFitExplains",
            &[
                ("rsq", num("fixed2", 100.0 * r_squared.unwrap_or(f64::NAN))),
                ("response", response.clone()),
                ("s", sig(s.unwrap_or(f64::NAN))),
            ],
        )];
        match f(&value["rSquaredPred"]) {
            Some(pred) if pred > 0.0 => fits.push(m("plainFitPredicts", &[("pred", num("fixed2", 100.0 * pred))])),
            Some(_) => fits.push(p("plainFitPredictsNone")),
            None => {}
        }
        plain.push(join(fits));
    }
    let real = model_p.is_some_and(|p_value| p_value < ALPHA);
    if let Some(model_p) = model_p {
        plain.push(join(vec![
            m("plainFitHowSure", &[("response", response.clone()), ("p", p_value(model_p)), ("chance", chance(model_p))]),
            m(if real { "plainFitReal" } else { "plainFitNotReal" }, &[("cutoff", cutoff(ALPHA)), ("response", response.clone())]),
        ]));
    }
    let shown = |t: usize| term_tests.get(t).and_then(|test| f(&test["p"])).is_some_and(|p_value| p_value < ALPHA);
    let tested: Vec<usize> = (0..terms.len()).filter(|&t| term_tests.get(t).and_then(|test| f(&test["p"])).is_some()).collect();
    if real && !tested.is_empty() {
        let (yes, rest): (Vec<usize>, Vec<usize>) = tested.iter().partition(|&&t| shown(t));
        let mut said = Vec::new();
        if yes.is_empty() {
            said.push(p("plainFitMatterNone"));
        } else {
            said.push(m("plainFitMatter", &[("list", list(yes.iter().map(|&t| plain_term(&names, &terms[t])).collect()))]));
            if !rest.is_empty() {
                said.push(m("plainFitMatterRest", &[("list", list(rest.iter().map(|&t| plain_term(&names, &terms[t])).collect()))]));
            }
        }
        plain.push(join(said));
    }

    // Each factor that matters: its averages and which of them differ; and the crossings that matter.
    let means = value["means"].as_array().cloned().unwrap_or_default();
    let comparisons = value["comparisons"].as_array().cloned().unwrap_or_default();
    if real {
        for (t, term) in terms.iter().enumerate() {
            if !shown(t) {
                continue;
            }
            if term.len() > 1 {
                let crossed = list(term.iter().map(|&k| json!(names.get(k).cloned().unwrap_or_default())).collect());
                plain.push(m(if term.len() == 2 { "plainGenDependsTwo" } else { "plainGenDependsMore" }, &[("factors", crossed)]));
                continue;
            }
            let [f_index] = term[..] else { continue };
            if f_index < covariates {
                continue;
            }
            let factor = &factors[f_index - covariates];
            let level_name = |l: usize| factor["levels"][l].clone();
            let Some(fitted) = means.iter().find(|entry| entry["term"].as_u64() == Some(t as u64)) else { continue };
            let entries = fitted["means"].as_array().cloned().unwrap_or_default();
            let mut items: Vec<Value> = entries
                .iter()
                .take(MOST_LEVELS)
                .filter_map(|entry| {
                    let level = entry["levels"][0].as_u64()? as usize;
                    Some(m("plainGenLevelMean", &[("level", level_name(level)), ("mean", sig(f(&entry["mean"])?))]))
                })
                .collect();
            if entries.len() > MOST_LEVELS {
                items.push(m("plainGenMeansMore", &[("count", count(entries.len() - MOST_LEVELS))]));
            }
            let mut said =
                vec![m("plainGenMeans", &[("response", response.clone()), ("factor", factor["name"].clone()), ("list", list(items))])];
            if let Some(tukey) = comparisons.iter().find(|c| c["term"].as_u64() == Some(t as u64)) {
                let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
                let alpha = super::alpha_of(level);
                let pairs: Vec<&Value> = tukey["pairs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|pair| f(&pair["p"]).is_some_and(|p_value| p_value < alpha))
                    .collect();
                if tukey["pairs"].as_array().is_some_and(|all| all.iter().all(|pair| pair["p"].is_number())) {
                    if entries.len() == 2 {
                        said.push(p(if pairs.is_empty() { "plainGenTwoNone" } else { "plainGenTwoApart" }));
                    } else if pairs.is_empty() {
                        said.push(p("plainGenPairsNone"));
                    } else {
                        let mut named: Vec<Value> = pairs
                            .iter()
                            .take(MOST_PAIRS)
                            .map(|pair| {
                                let level = |key: &str| level_name(pair[key].as_u64().unwrap_or(0) as usize);
                                m("plainGenPair", &[("a", level("i")), ("b", level("j"))])
                            })
                            .collect();
                        if pairs.len() > MOST_PAIRS {
                            named.push(m("plainGenPairsMore", &[("count", count(pairs.len() - MOST_PAIRS))]));
                        }
                        said.push(m("plainGenPairsApart", &[("list", list(named))]));
                    }
                }
            }
            plain.push(join(said));
        }
    }
    // What could not be worked out, the predictions and the unusual rows.
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(meta, c)).collect();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    plain.extend(predictions_plain(meta, value, &response));
    plain.extend(unusual_plain(value));
    plain.push(if exact {
        m("plainFitNextExact", &[("response", response.clone())])
    } else if real {
        p("plainGenNextReal")
    } else {
        p("plainFitNextNone")
    });

    // The details.
    let term_names = list(terms.iter().map(|term| json!(term_name(&names, term))).collect());
    let fit_values = [("response", response.clone()), ("terms", term_names), ("n", count(n)), ("p", count(rank))];
    let df = f(&value["error"]["df"]).unwrap_or(f64::NAN);
    if flat || exact {
        let mut first = vec![m("detailsFitExact", &fit_values)];
        if flat {
            first.push(p("detailsFitFlat"));
        }
        details.push(join(first));
    } else {
        let mut values = fit_values.to_vec();
        values.extend([
            ("s", sig(s.unwrap_or(f64::NAN))),
            ("r2", num("fixed2", 100.0 * r_squared.unwrap_or(f64::NAN))),
            ("adj", num("fixed2", 100.0 * f(&value["rSquaredAdj"]).unwrap_or(f64::NAN))),
        ]);
        let mut first = vec![m("detailsGenModel", &values)];
        first.push(match (f(&value["press"]), f(&value["rSquaredPred"])) {
            (Some(press), Some(pred)) => m("detailsFitPress", &[("press", sig(press)), ("pred", num("fixed2", 100.0 * pred))]),
            _ => p("detailsRegPressNone"),
        });
        details.push(join(first));
        if let (Some(ss), Some(f_value), Some(p_value)) = (f(&value["regression"]["ss"]), f(&value["regression"]["f"]), model_p) {
            details.push(m(
                "detailsGenTests",
                &[("ss", sig(ss)), ("df", num("count", df)), ("f", num("fixed2", f_value)), ("p", super::p_shown(p_value))],
            ));
        }
        let level = num("number", f(&meta["level"]).unwrap_or(95.0));
        if !means.is_empty() {
            details.push(m("detailsGenMeans", &[("level", level), ("df", num("count", df))]));
        }
        if !comparisons.is_empty() {
            details.push(m("detailsGenTukey", &[("df", num("count", df))]));
        }
        let cut = (3.0 * rank as f64 / n as f64).min(0.99);
        details.push(m("detailsFitUnusual", &[("cut", num("fixed4", cut))]));
    }
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
        if meta["means"].as_bool() == Some(true) || meta["comparisons"].as_bool() == Some(true) {
            details.push(p("detailsGenNoMeans"));
        }
    }
    if let Some(predictions) = value["predictions"].as_array().filter(|list| !list.is_empty()) {
        details.push(m(
            "detailsFitPredict",
            &[("count", count(predictions.len())), ("level", num("number", f(&meta["level"]).unwrap_or(95.0))), ("df", num("count", df))],
        ));
    }
    details.push(p("detailsGenReference"));
    (plain, details)
}
