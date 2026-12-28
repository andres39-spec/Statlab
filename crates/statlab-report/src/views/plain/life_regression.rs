//! In plain words and The details for Regression with life data (P11), with the words of its
//! tables, readings and glossary beyond those the life commands and the other regressions share.

use serde_json::{Value, json};

use super::fit_regression::{plain_term, settings_of};
use super::life_stress::{ALPHA, f, how_many, how_sure, lasting, list_of, sig, spread_detail, text, times_told, units_detail};
use super::{join, list, m, num, p, p_shown};
use crate::scripts::fit_regression::{coefficient_name, predictor_names};

/// The most new rows and levels In plain words tells one by one.
const MOST_ROWS: usize = 5;
const MOST_LEVELS: usize = 4;

words! {
    // The tables.
    lrUnitsCaption: "Units", "Unidades";
    lrCoefCaption: "Regression table", "Tabla de regresión";
    lrRatiosCaption: "Time ratios", "Razones de tiempo";
    lrRatio: "Times as long", "Veces más larga";
    lrTestsCaption: "Tests of the terms", "Pruebas de los términos";
    lrModel: "Model", "Modelo";
    lrWald: "Wald chi-square", "Chi-cuadrada de Wald";
    lrLr: "Likelihood-ratio chi-square", "Chi-cuadrada de razón de verosimilitud";
    lrPredictCaption: "Times by which units fail, for the new rows", "Tiempos a los que fallan las unidades, para las filas nuevas";
    lrLastingCaption: "Chance of lasting, for the new rows", "Probabilidad de durar, para las filas nuevas";
    lrBeyondNote: "beyond the data", "fuera de los datos";
    lrCheckLack: "The model fits every setting", "El modelo ajusta todas las combinaciones";
    lrCheckShape: "One shape for every setting", "Una sola forma para todas las combinaciones";
    lrCheckScale: "One scale for every setting", "Una sola escala para todas las combinaciones";
    // The readings.
    lrEquationIs: "{equation}.", "{equation}.";
    lrShown: "The data give good reason to conclude that at least one predictor changes life (p = {p}).", "Los datos dan buenas razones para concluir que al menos un predictor cambia la vida (p = {p}).";
    lrNone: "The data do not show that any predictor changes life (p = {p}).", "Los datos no muestran que algún predictor cambie la vida (p = {p}).";
    lrLackShown: "Units at the same settings do not fall on the model (p = {p}): a bend or an interaction may be missing.", "Las unidades con los mismos valores no caen sobre el modelo (p = {p}): puede faltar una curva o una interacción.";
    lrLackNone: "Units at the same settings give no sign of straying from the model (p = {p}).", "Las unidades con los mismos valores no dan señal de apartarse del modelo (p = {p}).";
    // Plain words.
    plainLrQuestion: "How long do units last, and which of these change that: {predictors}? StatLab looked at {units} units.", "¿Cuánto duran las unidades, y cuáles de estas cosas lo cambian: {predictors}? StatLab miró {units} unidades.";
    plainLrNothing: "none of them had anything to do with how long units last", "ninguna tuviera que ver con cuánto duran las unidades";
    plainLrYes: "So the data give good reason to conclude that at least one of them changes how long units last.", "Así que los datos dan buenas razones para concluir que al menos una de ellas cambia cuánto duran las unidades.";
    plainLrNo: "So there is no clear sign that any of them changes how long units last, though that is not proof that none does.", "Así que no hay señal clara de que alguna de ellas cambie cuánto duran las unidades, aunque eso no prueba que ninguna lo haga.";
    plainLrThin: "{failed} failures are few to judge this many things at once: about 10 for each is a common rule of thumb, and units still running add less.", "{failed} fallas son pocas para juzgar tantas cosas a la vez: unas 10 por cada una es una regla práctica común, y las unidades que siguen funcionando aportan menos.";
    plainLrStepLonger: "With the others held where they are, units last {ratio} times as long for each {step} more in {name} (between {low} and {high}).", "Con las demás fijas donde están, las unidades duran {ratio} veces lo que duraban por cada {step} más en {name} (entre {low} y {high}).";
    plainLrStepShorter: "With the others held where they are, each {step} more in {name} cuts life to {ratio} of what it was (between {low} and {high}).", "Con las demás fijas donde están, cada {step} más en {name} reduce la vida a {ratio} de lo que era (entre {low} y {high}).";
    plainLrStepAdd: "With the others held where they are, each {step} more in {name} adds {change} to life.", "Con las demás fijas donde están, cada {step} más en {name} agrega {change} a la vida.";
    plainLrStepTake: "With the others held where they are, each {step} more in {name} takes {change} off life.", "Con las demás fijas donde están, cada {step} más en {name} le quita {change} a la vida.";
    plainLrLevel: "Units of {level} last {ratio} times as long as those of {reference} (between {low} and {high}).", "Las unidades de {level} duran {ratio} veces lo que las de {reference} (entre {low} y {high}).";
    plainLrLevelAdd: "Units of {level} last {change} longer than those of {reference}.", "Las unidades de {level} duran {change} más que las de {reference}.";
    plainLrLevelTake: "Units of {level} last {change} less than those of {reference}.", "Las unidades de {level} duran {change} menos que las de {reference}.";
    plainLrDepends: "Some of these work together, so what one does depends on where the others are: read them with the predicted times of the settings you care about.", "Algunas trabajan juntas, así que lo que hace una depende de dónde están las demás: léelas con los tiempos que se predicen para los valores que te importan.";
    plainLrLackOff: "The model misses something: units run at the same settings do not last what it says of them, and luck would give a gap like that {chance}. A bend or two things working together may be missing.", "Al modelo le falta algo: las unidades con los mismos valores no duran lo que dice de ellas, y el azar daría una diferencia así {chance}. Puede faltar una curva o dos cosas que trabajan juntas.";
    plainLrShapesOff: "Units do not fail in the same pattern at every setting (luck would give a difference like that {chance}), which often means that different things break them: open the failed units and see what gave way.", "Las unidades no fallan con el mismo patrón en todas las combinaciones (el azar daría una diferencia así {chance}), lo que suele indicar que las rompen cosas distintas: abre las que fallaron y mira qué cedió.";
    plainLrPredict: "For row {row} ({settings}), StatLab expects {times}.", "Para la fila {row} ({settings}), StatLab espera {times}.";
    plainLrPredictMore: "The tables give {count} more new rows.", "Las tablas dan {count} filas nuevas más.";
    plainLrPredictMoreOne: "The tables give one more new row.", "Las tablas dan una fila nueva más.";
    plainLrBeyond: "Those settings lie outside the rows you measured, so this is a guess that assumes that the pattern carries on there.", "Esos valores quedan fuera de las filas que mediste, así que esto es una suposición de que el patrón sigue igual ahí.";
    plainLrNextShown: "Next: check it by running a few units at the settings you would choose, and open the ones that fail, since a setting that delays one failure may bring on another.", "Siguiente paso: compruébalo con unas unidades en los valores que elegirías, y abre las que fallen, porque un valor que retrasa una falla puede provocar otra.";
    // The details.
    detailsLrModel: "Accelerated failure time model: life in {times} follows the {family} distribution, whose location is linear in the {k} coefficients beyond the constant, fitted by maximum likelihood to {units}. ln L = {ll}, AIC = {aic}.", "Modelo de tiempo de falla acelerado: la vida en {times} sigue la distribución {family}, cuya ubicación es lineal en los {k} coeficientes además de la constante, ajustada por máxima verosimilitud a {units}. ln L = {ll}, AIC = {aic}.";
    detailsLrTest: "Against the constant alone, the likelihood ratio is χ² = {chi} on {df} DF, p = {p}. Each term's test compares the model with the one refitted without it; where that one cannot be fitted, only Wald's χ² = b′V⁻¹b is given.", "Frente a la constante sola, la razón de verosimilitud es χ² = {chi} con {df} GL, p = {p}. La prueba de cada término compara el modelo con el que se ajusta de nuevo sin él; donde ese no se puede ajustar, se da solo la χ² de Wald = b′V⁻¹b.";
    detailsLrRatios: "A time ratio is e^(β·d), for d more of a numeric predictor (the step the table names) or for one group against another: the factor by which it stretches the whole distribution of life, the same for every percent failed.", "Una razón de tiempo es e^(β·d), por d más de un predictor numérico (el paso que nombra la tabla) o de un grupo frente a otro: el factor por el que estira toda la distribución de la vida, el mismo para todo porcentaje que falla.";
    detailsLrHazard: "With the {family} distribution, the same model is one of proportional hazards: the hazard ratio is e^(−β·{shape}).", "Con la distribución {family}, el mismo modelo es de riesgos proporcionales: el cociente de riesgos es e^(−β·{shape}).";
    detailsLrLack: "The rows take {settings} settings; a location of its own for each of the {count} settings with enough failures fits against the model with χ² = {chi} on {df} DF, p = {p}.", "Las filas toman {settings} combinaciones; una ubicación propia para cada una de las {count} combinaciones con suficientes fallas se compara con el modelo con χ² = {chi} con {df} GL, p = {p}.";
    detailsLrShapes: "One {spread} for all against one for each of {count} settings: χ² = {chi} on {df} DF, p = {p}.", "Una sola {spread} para todas frente a una para cada una de {count} combinaciones: χ² = {chi} con {df} GL, p = {p}.";
    detailsLrLackNone: "The model was not checked setting by setting: that takes units that share settings, more settings than coefficients and about five failures at each.", "El modelo no se revisó combinación por combinación: eso necesita unidades que compartan combinación, más combinaciones que coeficientes y unas cinco fallas en cada una.";
    detailsLrResiduals: "The standardized residuals are (y − μ(x))/σ and Cox and Snell's −ln S(t), each censored where its unit was; their plots take the median ranks of the censored sample (Turnbull's estimate with intervals).", "Los residuos estandarizados son (y − μ(x))/σ y los de Cox y Snell −ln S(t), cada uno censurado donde lo fue su unidad; sus gráficas toman los rangos medianos de la muestra censurada (la estimación de Turnbull si hay intervalos).";
    detailsLrPredict: "Each new row's times and chances are at its own location, x₀′β, with the model's covariance; a row is marked as beyond the data when x₀′(X′X)⁻¹x₀ is above every fitted row's.", "Los tiempos y probabilidades de cada fila nueva son en su propia ubicación, x₀′β, con la covarianza del modelo; una fila se marca como fuera de los datos cuando x₀′(X′X)⁻¹x₀ supera al de todas las filas ajustadas.";
    detailsLrReference: "Method: J. F. Lawless, Statistical Models and Methods for Lifetime Data, 2nd ed. (Wiley, 2003), chapter 6; W. Q. Meeker and L. A. Escobar, Statistical Methods for Reliability Data (Wiley, 1998), chapter 17.", "Método: J. F. Lawless, Statistical Models and Methods for Lifetime Data, 2.ª ed. (Wiley, 2003), capítulo 6; W. Q. Meeker y L. A. Escobar, Statistical Methods for Reliability Data (Wiley, 1998), capítulo 17.";
    // The glossary.
    lrRatioTerm: "Time ratio", "Razón de tiempo";
    glossaryLrRatio: "How many times as long units last for the step shown of a predictor, or in one group against another: 2 is twice as long, 0.5 half as long.", "Cuántas veces lo de antes duran las unidades por el paso indicado de un predictor, o en un grupo frente a otro: 2 es el doble, 0.5 la mitad.";
    lrResidualTerm: "Cox-Snell residual", "Residuo de Cox-Snell";
    glossaryLrResidual: "The cumulative hazard that the model gives a unit at the time it failed; if the model is right they behave as a sample from an exponential distribution of mean 1.", "El riesgo acumulado que el modelo da a una unidad en el tiempo en que falló; si el modelo es correcto se comportan como una muestra de una distribución exponencial de media 1.";
}

/// A term's p-value: its likelihood-ratio test's, or Wald's where the model without it could not be
/// fitted.
pub fn term_p(test: &Value) -> Option<f64> {
    test["lr"]["p"].as_f64().or_else(|| test["wald"]["p"].as_f64())
}

/// The step of a numeric predictor that its time ratio is told for: the power of ten at most as wide
/// as the range the predictor was seen over.
pub fn step_of(meta: &Value, predictor: usize) -> f64 {
    let width = f(&meta["ranges"][predictor][1]) - f(&meta["ranges"][predictor][0]);
    if width.is_finite() && width > 0.0 { 10f64.powi(width.log10().floor() as i32) } else { 1.0 }
}

/// The names of the checks' rows.
pub fn check_names(value: &Value) -> [Value; 2] {
    let shape = value["spread"]["name"] == json!("shape");
    [p("lrCheckLack"), p(if shape { "lrCheckShape" } else { "lrCheckScale" })]
}

/// The two explanations of a regression with life data.
pub fn life_regression_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Vec<usize>> = meta["terms"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| t.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect())
        .collect();
    let tests = value["terms"].as_array().cloned().unwrap_or_default();
    let coefficients = value["coefficients"].as_array().cloned().unwrap_or_default();
    let logs = meta["logs"].as_bool() == Some(true);
    let level = f(&meta["level"]) / 100.0;
    let percents = list_of(&meta["percents"]);
    let times = list_of(&meta["survivalAt"]);
    let count = |n: usize| num("count", n as f64);

    // The question and the units.
    let mut first = vec![m(
        "plainLrQuestion",
        &[("predictors", list(names.iter().map(|name| json!(name)).collect())), ("units", num("count", f(&value["counts"]["units"])))],
    )];
    first.extend(how_many(&value["counts"]));
    first.push(m("plainLstUnits", &[("times", text(&meta["times"]))]));
    plain.push(join(first));

    // Whether anything matters, what, and which way.
    let model_p = value["regression"]["p"].as_f64();
    let real = model_p.is_some_and(|v| v < ALPHA);
    if let Some(model_p) = model_p {
        let mut said = how_sure(p("plainLrNothing"), model_p);
        said.push(p(if real { "plainLrYes" } else { "plainLrNo" }));
        plain.push(join(said));
    }
    let tested: Vec<(usize, f64)> = tests.iter().enumerate().filter_map(|(t, test)| Some((t, term_p(test)?))).collect();
    if real && !tested.is_empty() {
        let (shown, rest): (Vec<_>, Vec<_>) = tested.iter().partition(|(_, v)| *v < ALPHA);
        let named = |some: &[&(usize, f64)]| list(some.iter().map(|(t, _)| plain_term(&names, &terms[*t])).collect());
        let mut said = Vec::new();
        if shown.is_empty() {
            said.push(p("plainFitMatterNone"));
        } else {
            said.push(m("plainFitMatter", &[("list", named(&shown))]));
            if !rest.is_empty() {
                said.push(m("plainFitMatterRest", &[("list", named(&rest))]));
            }
        }
        plain.push(join(said));
    }
    let failed = f(&value["counts"]["failures"]);
    let estimated = coefficients.iter().filter(|c| c["term"].is_u64() && c["aliased"].as_bool() != Some(true)).count();
    if failed < 10.0 * estimated as f64 && failed >= 5.0 {
        plain.push(m("plainLrThin", &[("failed", num("count", failed))]));
    }
    let mut said = Vec::new();
    let mut together = false;
    for (t, term) in terms.iter().enumerate() {
        let shown = tests.get(t).and_then(term_p).is_some_and(|v| v < ALPHA);
        if !real || !shown {
            continue;
        }
        let [factor] = term[..] else {
            together = true;
            continue;
        };
        // Its own effect alone only where no product or square holds it too.
        if terms.iter().filter(|term| term.contains(&factor)).count() != 1 {
            together = true;
            continue;
        }
        let own: Vec<&Value> =
            coefficients.iter().filter(|c| c["term"].as_u64() == Some(t as u64) && c["aliased"].as_bool() != Some(true)).collect();
        if factor < continuous {
            let Some(c) = own.first() else { continue };
            let b = f(&c["estimate"]);
            let step = if logs { step_of(meta, factor) } else { 1.0 };
            let mut values = vec![("step", num("sig6", step)), ("name", json!(names[factor]))];
            if logs {
                let ratio = |v: f64| num("sig4", (v * step).exp());
                values.extend([("ratio", ratio(b)), ("low", ratio(f(&c["lower"]))), ("high", ratio(f(&c["upper"])))]);
                said.push(m(if b < 0.0 { "plainLrStepShorter" } else { "plainLrStepLonger" }, &values));
            } else {
                values.push(("change", num("sig6", b.abs())));
                said.push(m(if b < 0.0 { "plainLrStepTake" } else { "plainLrStepAdd" }, &values));
            }
            continue;
        }
        let levels = &factors[factor - continuous]["levels"];
        for c in own.iter().take(MOST_LEVELS) {
            let Some(at) = c["levels"].get(0).and_then(Value::as_u64) else { continue };
            let mut values = vec![("level", levels[at as usize].clone()), ("reference", levels[0].clone())];
            // A level is told from the first only by its own test, not by its factor's.
            if !c["p"].as_f64().is_some_and(|v| v < ALPHA) {
                said.push(m("plainFitLevelSame", &values));
                continue;
            }
            let b = f(&c["estimate"]);
            if logs {
                let ratio = |v: f64| num("sig4", v.exp());
                values.extend([("ratio", ratio(b)), ("low", ratio(f(&c["lower"]))), ("high", ratio(f(&c["upper"])))]);
                said.push(m("plainLrLevel", &values));
            } else {
                values.push(("change", num("sig6", b.abs())));
                said.push(m(if b < 0.0 { "plainLrLevelTake" } else { "plainLrLevelAdd" }, &values));
            }
        }
    }
    if together {
        said.push(p("plainLrDepends"));
    }
    if !said.is_empty() {
        plain.push(join(said));
    }
    let mut off = Vec::new();
    for (test, key) in [("lackOfFit", "plainLrLackOff"), ("shapes", "plainLrShapesOff")] {
        if let Some(chance) = value[test]["p"].as_f64().filter(|&v| v < ALPHA) {
            off.push(m(key, &[("chance", super::chance(chance))]));
        }
    }
    if !off.is_empty() {
        plain.push(join(off));
    }
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(meta, c)).collect();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    // The new rows.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    for (i, at) in predictions.iter().enumerate().take(MOST_ROWS) {
        let mut said = Vec::new();
        if let Some((clause, sure)) = times_told(&percents, &at["percentiles"], level) {
            let values = [("row", num("count", f(&at["row"]))), ("settings", settings_of(meta, i)), ("times", clause)];
            said.extend([m("plainLrPredict", &values), sure]);
        }
        said.extend(times.iter().take(1).filter_map(|&t| lasting(t, &at["survival"][0])));
        if at["beyond"].as_bool() == Some(true) && !said.is_empty() {
            said.push(p("plainLrBeyond"));
        }
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    match predictions.len().saturating_sub(MOST_ROWS) {
        0 => {}
        1 => plain.push(p("plainLrPredictMoreOne")),
        more => plain.push(m("plainLrPredictMore", &[("count", count(more))])),
    }
    plain.push(p(if real { "plainLrNextShown" } else { "plainFitNextNone" }));

    // The details.
    let family = crate::scripts::life_stress::family_name(meta);
    let two = |v: &Value| num("fixed2", f(v));
    let chi = |test: &Value| vec![("chi", two(&test["chi"])), ("df", num("count", f(&test["df"]))), ("p", p_shown(f(&test["p"])))];
    details.push(join(vec![
        m(
            "detailsLrModel",
            &[
                ("times", text(&meta["times"])),
                ("family", family.clone()),
                ("k", count(estimated)),
                ("units", units_detail(&value["counts"])),
                ("ll", sig(&value["logLikelihood"])),
                ("aic", two(&value["aic"])),
            ],
        ),
        spread_detail(meta, value),
    ]));
    if !factors.is_empty() {
        let references = factors
            .iter()
            .map(|factor| m("detailsFitReference", &[("name", factor["name"].clone()), ("level", factor["levels"][0].clone())]))
            .collect();
        details.push(m("detailsFitCoding", &[("references", list(references))]));
    }
    if model_p.is_some() {
        details.push(m("detailsLrTest", &chi(&value["regression"])));
    }
    if logs {
        let mut said = vec![p("detailsLrRatios")];
        if matches!(meta["family"].as_str(), Some("weibull" | "exponential")) {
            let shape = if meta["family"] == "weibull" { sig(&value["spread"]["estimate"]) } else { num("number", 1.0) };
            said.push(m("detailsLrHazard", &[("family", family), ("shape", shape)]));
        }
        details.push(join(said));
    }
    let mut checks = Vec::new();
    for (test, key) in [("lackOfFit", "detailsLrLack"), ("shapes", "detailsLrShapes")] {
        if value[test]["p"].is_null() {
            if test == "lackOfFit" {
                checks.push(p("detailsLrLackNone"));
            }
            continue;
        }
        let mut values = chi(&value[test]);
        values.push(("count", count(value[test]["conditions"].as_array().map_or(0, Vec::len))));
        if test == "shapes" {
            values.push(("spread", p(if value["spread"]["name"] == "shape" { "detailsLstShapeWord" } else { "detailsLstScaleWord" })));
        } else {
            values.push(("settings", num("count", f(&value["settings"]))));
        }
        checks.push(m(key, &values));
    }
    checks.push(p("detailsLrResiduals"));
    details.push(join(checks));
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
    }
    if !predictions.is_empty() {
        details.push(p("detailsLrPredict"));
    }
    details.push(p(if logs { "detailsLstIntervals" } else { "detailsLstIntervalsPlain" }));
    details.push(join(vec![p("detailsLstNumerics"), p("detailsLrReference")]));
    (plain, details)
}
