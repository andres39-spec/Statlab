//! In plain words and The details for Analyze binary response (P7k), with the words of its tables
//! and readings beyond Analyze factorial design's and Binary logistic regression's.

use serde_json::{Value, json};

use super::factorial::{equations, factor_names, term_label, term_of};
use super::fit_regression::{plain_term, unusual_plain};
use super::{cutoff, join, list, m, num, p, p_value};

/// The most effects In plain words names in a list.
const MOST_NAMED: usize = 8;

words! {
    // Tables.
    bfacCoefCaption: "Coded coefficients (link scale)", "Coeficientes codificados (escala del enlace)";
    bfacRatioName: "{name}: {high} vs {low}", "{name}: {high} vs {low}";
    bfacAdjDev: "Adj deviance", "Devianza ajust.";
    bfacAdjMean: "Adj mean", "Media ajust.";
    // Readings.
    bfacCodedNote: "The coefficients are in coded units, −1 at each factor's low level and +1 at its high, on the scale of the link; each effect is twice its coefficient, the change in the link from low to high.",
        "Los coeficientes están en unidades codificadas, −1 en el nivel bajo de cada factor y +1 en el alto, en la escala del enlace; cada efecto es el doble de su coeficiente, el cambio en el enlace de bajo a alto.";
    bfacModelShown: "The regression's likelihood-ratio p-value is {p}, below α = {alpha}: the factors explain the chance of the event better than one chance for every run.",
        "El valor p de razón de verosimilitud de la regresión es {p}, menor que α = {alpha}: los factores explican la probabilidad del evento mejor que una sola probabilidad para todas las corridas.";
    bfacModelNone: "The regression's likelihood-ratio p-value is {p}, not below α = {alpha}: no evidence that the factors explain the chance of the event better than one chance for every run.",
        "El valor p de razón de verosimilitud de la regresión es {p}, no menor que α = {alpha}: no hay evidencia de que los factores expliquen la probabilidad del evento mejor que una sola probabilidad para todas las corridas.";
    bfacCurvatureShown: "Curvature's p-value is {p}, below α = {alpha}: the center points' chance of the event is not where the corner points' model puts it.",
        "El valor p de la curvatura es {p}, menor que α = {alpha}: la probabilidad del evento en los puntos centrales no está donde la pone el modelo de los vértices.";
    bfacCurvatureNone: "Curvature's p-value is {p}, not below α = {alpha}: no sign of curvature between the low and high levels.",
        "El valor p de la curvatura es {p}, no menor que α = {alpha}: no hay señal de curvatura entre los niveles bajo y alto.";
    // In plain words.
    plainBfacAsk: "This experiment ran {runs} trials, setting {factors} each at a low and a high level in a planned pattern, to find which of them change {what} and by how much.",
        "Este experimento hizo {runs} pruebas, poniendo {factors} cada uno en un nivel bajo y uno alto según un patrón planeado, para encontrar cuáles cambian {what} y cuánto.";
    plainBfacAskCenters: "{count} of the trials sat at the middle of every setting, to check whether the chance bends between the low and the high levels rather than changing steadily.",
        "{count} de las pruebas quedaron a la mitad de cada valor, para revisar si la probabilidad se curva entre los niveles bajo y alto en vez de cambiar de forma pareja.";
    plainBfacEffectWhat: "Each outcome is a yes or a no, so StatLab fitted a curve that keeps every chance between 0 and 1, and an effect here is how much a setting shifts the chance when it goes from its low level to its high.",
        "Cada resultado es un sí o un no, así que StatLab ajustó una curva que mantiene cada probabilidad entre 0 y 1, y un efecto aquí es cuánto mueve un valor la probabilidad cuando pasa de su nivel bajo a su nivel alto.";
    plainBfacJudged: "To tell a real effect from luck, each one is set against how much yes-or-no outcomes scatter by chance alone: an effect counts as real when luck alone would give one that large less often than the cutoff of {cutoff}.",
        "Para distinguir un efecto real del azar, cada uno se compara con cuánto se dispersan los resultados de sí o no por puro azar: un efecto cuenta como real cuando el azar solo daría uno así de grande con menos frecuencia que el umbral de {cutoff}.";
    plainBfacReal: "The data give good reason to conclude that these change {what}: {list}.",
        "Los datos dan buenas razones para concluir que estos cambian {what}: {list}.";
    plainBfacOddsUp: "{name}, which multiplies the odds of the event, its chance against the chance of not, by {ratio} from its low to its high level",
        "{name}, que multiplica las probabilidades a favor del evento, su probabilidad contra la de que no ocurra, por {ratio} de su nivel bajo a su nivel alto";
    plainBfacOddsDown: "{name}, which shrinks the odds of the event, its chance against the chance of not, to {ratio} of what they were from its low to its high level",
        "{name}, que reduce las probabilidades a favor del evento, su probabilidad contra la de que no ocurra, a {ratio} de lo que eran de su nivel bajo a su nivel alto";
    plainBfacUp: "{name}, whose high level makes the event more likely", "{name}, cuyo nivel alto hace más probable el evento";
    plainBfacDown: "{name}, whose high level makes the event less likely", "{name}, cuyo nivel alto hace menos probable el evento";
    plainBfacTogether: "{name}, which work as a team", "{name}, que trabajan en equipo";
    plainBfacNoneReal: "No setting changes {what} by more than luck alone could explain with these trials, though that is not proof that none does.",
        "Ningún valor cambia {what} más de lo que el puro azar podría explicar con estas pruebas, aunque eso no prueba que ninguno lo haga.";
    plainBfacBendsUp: "The middle trials ended in the event more often than a steady change between the low and high levels predicts, more than luck explains: the chance bends between them, so the best setting may lie inside the range rather than at an end.",
        "Las pruebas del medio terminaron en el evento más seguido de lo que predice un cambio parejo entre los niveles bajo y alto, más de lo que explica el azar: la probabilidad se curva entre ellos, así que el mejor valor puede estar dentro del rango y no en un extremo.";
    plainBfacBendsDown: "The middle trials ended in the event less often than a steady change between the low and high levels predicts, more than luck explains: the chance bends between them, so the best setting may lie inside the range rather than at an end.",
        "Las pruebas del medio terminaron en el evento menos seguido de lo que predice un cambio parejo entre los niveles bajo y alto, más de lo que explica el azar: la probabilidad se curva entre ellos, así que el mejor valor puede estar dentro del rango y no en un extremo.";
    plainBfacStraight: "The middle trials ended in the event about as often as a steady change between the low and high levels predicts, so there is no sign of a bend.",
        "Las pruebas del medio terminaron en el evento más o menos tan seguido como predice un cambio parejo entre los niveles bajo y alto, así que no hay señal de una curva.";
    detailsBfacBlocks: "The {count} blocks enter as columns coded 1 at a block and −1 at the last, and the deviance they explain is tested like a term's, by its likelihood-ratio chi-square.", "Los {count} bloques entran como columnas codificadas 1 en un bloque y −1 en el último, y la devianza que explican se prueba como la de un término, por su chi-cuadrado de razón de verosimilitud.";
    plainBfacStrayShown: "The runs stray from the model more than luck easily explains: the chance of a gap this large from luck alone is {p}. Either the model misses a setting or a bend, or the trials of one run swing together more than pure chance would make them; check both.",
        "Las corridas se apartan del modelo más de lo que el azar explica con facilidad: la probabilidad de una diferencia así de grande solo por azar es {p}. O al modelo se le escapa un valor o una curva, o las pruebas de una corrida varían juntas más de lo que el puro azar haría; revisa las dos cosas.";
    plainBfacStrayNone: "The runs stay about as close to the model as luck allows: the chance of a gap this large from luck alone is {p}, so there is no sign that it misses a pattern.",
        "Las corridas quedan tan cerca del modelo como el azar lo permite: la probabilidad de una diferencia así de grande solo por azar es {p}, así que no hay señal de que se le escape un patrón.";
    plainBfacNextReal: "Next: set the settings that matter at the levels that give the chance you want, then run a fresh batch of trials there to confirm the gain before changing the process.",
        "Siguiente paso: pon los valores que importan en los niveles que dan la probabilidad que quieres, y haz una tanda nueva de pruebas ahí para confirmar la mejora antes de cambiar el proceso.";
    plainBfacNextBend: "Next: since the chance bends, add trials between the low and high levels to find where it peaks or bottoms out.",
        "Siguiente paso: como la probabilidad se curva, agrega pruebas entre los niveles bajo y alto para encontrar dónde llega a su máximo o mínimo.";
    plainBfacNextNone: "Next: if you expected an effect, spread the low and high levels further apart or run more trials at each setting, since a yes-or-no outcome needs many trials to show a small change in its chance.",
        "Siguiente paso: si esperabas un efecto, separa más los niveles bajo y alto o haz más pruebas en cada valor, ya que un resultado de sí o no necesita muchas pruebas para mostrar un cambio pequeño en su probabilidad.";
    // The details.
    detailsBfacFit: "Maximum likelihood fit of the binomial model {equation} by Fisher's scoring, on the factors coded −1 and +1 (0 at a center point) with the terms {terms}: n = {n} runs ({corners} corner points, {centers} center points) in {k} covariate patterns, p = {p} coefficients.",
        "Ajuste por máxima verosimilitud del modelo binomial {equation} por el método de puntajes de Fisher, sobre los factores codificados −1 y +1 (0 en un punto central) con los términos {terms}: n = {n} corridas ({corners} puntos de vértice, {centers} puntos centrales) en {k} patrones de covariables, p = {p} coeficientes.";
    detailsBfacEffects: "Each effect is 2b, the change in the link from a factor's low level to its high, judged by Wald's z = b/SE(b) against z(1 − α/2) = {critical} at α = {alpha}; the effects plots draw the z values. The deviance table gives each term's, each order's, the blocks' and the curvature's likelihood-ratio χ², the rise in the deviance when they are dropped and the model refitted.",
        "Cada efecto es 2b, el cambio en el enlace del nivel bajo de un factor a su nivel alto, juzgado por la z de Wald = b/EE(b) contra z(1 − α/2) = {critical} con α = {alpha}; las gráficas de efectos dibujan los valores z. La tabla de devianza da la χ² de razón de verosimilitud de cada término, de cada orden, de los bloques y de la curvatura, el aumento de la devianza al quitarlos y reajustar el modelo.";
    detailsBfacOdds: "For the logit, the odds ratio from a factor's low level to its high is e^(2b), with the Wald interval e^(2(b ± z·SE(b))) at {level}%, for each factor in no interaction fitted.",
        "Para el logit, la razón de probabilidades del nivel bajo de un factor a su alto es e^(2b), con el intervalo de Wald e^(2(b ± z·EE(b))) al {level}%, para cada factor que no está en una interacción ajustada.";
    detailsBfacCurvature: "The center points' indicator (Ct Pt) tests curvature: its coefficient {coef} is the center points' link less what the corner points' model gives at the center, χ² = {chi}, p = {p}.",
        "El indicador de los puntos centrales (Pt Ct) prueba la curvatura: su coeficiente {coef} es el enlace de los puntos centrales menos lo que da el modelo de los vértices en el centro, χ² = {chi}, p = {p}.";
    detailsBfacReference: "StatLab maximizes the likelihood by Fisher's scoring, each step a weighted least squares by Householder QR in double-double arithmetic, and refuses data whose factors separate the outcomes. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., chapter 15; Agresti, Categorical Data Analysis, 3rd ed.",
        "StatLab maximiza la verosimilitud por el método de puntajes de Fisher, cada paso unos mínimos cuadrados ponderados por QR de Householder en aritmética doble-doble, y rechaza datos cuyos factores separan los resultados. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., capítulo 15; Agresti, Categorical Data Analysis, 3.ª ed.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The line of the deviance table of a kind.
fn table_line<'a>(value: &'a Value, kind: &str) -> Option<&'a Value> {
    value["table"].as_array()?.iter().find(|line| line["kind"].as_str() == Some(kind))
}

/// What the experiment asks about: the chance of the event, or of a trial ending in the response.
fn what(meta: &Value) -> Value {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    match meta["event"].as_str() {
        Some(event) => m("plainGlmWhatEvent", &[("response", response), ("event", json!(event))]),
        None => m("plainGlmWhatTrials", &[("response", response), ("trials", json!(meta["trials"].as_str().unwrap_or_default()))]),
    }
}

/// The readings below the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let alpha_text = num("number", alpha);
    let mut out = vec![p("bfacCodedNote")];
    out.push(p(match meta["link"].as_str() {
        Some("normit") => "glmLinkNormit",
        Some("gompit") => "glmLinkGompit",
        _ => "glmLinkLogit",
    }));
    let mut linear = meta.clone();
    linear["response"] = json!("Y′");
    out.extend(equations(&linear, value));
    if let Some(p_value) = table_line(value, "regression").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "bfacModelShown" } else { "bfacModelNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone())],
        ));
    }
    let significant: Vec<Value> = value["effects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["significant"].as_bool() == Some(true))
        .map(|e| json!(term_label(meta, &term_of(meta, &e["term"]))))
        .collect();
    out.push(if significant.is_empty() {
        m("facSignificantNone", &[("alpha", alpha_text.clone())])
    } else {
        m("facSignificant", &[("alpha", alpha_text.clone()), ("terms", list(significant))])
    });
    if let Some(p_value) = table_line(value, "curvature").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "bfacCurvatureShown" } else { "bfacCurvatureNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone())],
        ));
    }
    let goodness = &value["goodness"];
    let one_a_row = meta["trials"].is_null();
    let (test, chosen) = if one_a_row && goodness["hosmerLemeshow"].is_object() {
        ("glmHosmerTest", &goodness["hosmerLemeshow"])
    } else {
        ("glmDevianceTest", &goodness["deviance"])
    };
    if let Some(p_value) = f(&chosen["p"]) {
        out.push(m(if p_value < 0.05 { "glmFitShown" } else { "glmFitNone" }, &[("test", p(test)), ("p", super::p_shown(p_value))]));
    }
    let (mut aliased, mut confounded) = (Vec::new(), Vec::new());
    for a in value["aliased"].as_array().into_iter().flatten() {
        let label = json!(term_label(meta, &term_of(meta, &a["term"])));
        if a["blocks"].as_bool() == Some(true) { confounded.push(label) } else { aliased.push(label) }
    }
    if !aliased.is_empty() {
        out.push(m("facAliasedReading", &[("terms", list(aliased))]));
    }
    if !confounded.is_empty() {
        out.push(m("facConfoundedReading", &[("terms", list(confounded))]));
    }
    if value["aliases"].as_array().is_some_and(|chains| !chains.is_empty()) {
        out.push(p("facChainsReading"));
    }
    if let Some(unusual) = value["unusual"].as_array().filter(|u| !u.is_empty()) {
        out.push(m("regUnusualReading", &[("count", num("count", unusual.len() as f64))]));
    }
    out
}

/// Analyze binary response.
pub fn binary_factorial_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let names = factor_names(meta);
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let link = meta["link"].as_str().unwrap_or("logit");
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let centers = value["centerPoints"].as_u64().unwrap_or(0) as usize;
    let blocks = value["blocks"].as_u64().unwrap_or(1) as usize;
    let botched = value["botched"].as_u64().unwrap_or(0) as usize;
    let effects = value["effects"].as_array().cloned().unwrap_or_default();
    let ratios = value["oddsRatios"].as_array().cloned().unwrap_or_default();
    let what = what(meta);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![m(
        "plainBfacAsk",
        &[("runs", count(n)), ("factors", list(names.iter().map(|name| json!(name)).collect())), ("what", what.clone())],
    )];
    if centers > 0 {
        opening.push(m("plainBfacAskCenters", &[("count", count(centers))]));
    }
    if botched > 0 {
        opening.push(m("plainFacAskBotched", &[("count", count(botched))]));
    }
    if blocks > 1 {
        opening.push(m("plainFacAskBlocks", &[("count", count(blocks))]));
    }
    plain.push(join(opening));

    // How the effects are judged, and which are real.
    if !effects.is_empty() {
        plain.push(join(vec![p("plainBfacEffectWhat"), m("plainBfacJudged", &[("cutoff", cutoff(alpha))])]));
        let real: Vec<&Value> = effects.iter().filter(|e| e["significant"].as_bool() == Some(true)).collect();
        if real.is_empty() {
            plain.push(m("plainBfacNoneReal", &[("what", what.clone())]));
        } else {
            let mut ordered = real.clone();
            ordered.sort_by(|a, b| f(&b["standardized"]).unwrap_or(0.0).abs().total_cmp(&f(&a["standardized"]).unwrap_or(0.0).abs()));
            let mut items: Vec<Value> = ordered
                .iter()
                .take(MOST_NAMED)
                .map(|e| {
                    let term = term_of(meta, &e["term"]);
                    let effect = f(&e["effect"]).unwrap_or(0.0);
                    let name = plain_term(&names, &term);
                    if term.len() > 1 {
                        return m("plainBfacTogether", &[("name", name)]);
                    }
                    let ratio = ratios.iter().find(|r| r["factor"].as_u64() == Some(term[0] as u64)).and_then(|r| f(&r["ratio"]));
                    match ratio {
                        Some(ratio) if link == "logit" && ratio > 0.0 => m(
                            if effect < 0.0 { "plainBfacOddsDown" } else { "plainBfacOddsUp" },
                            &[("name", name), ("ratio", num("sig4", ratio))],
                        ),
                        _ => m(if effect < 0.0 { "plainBfacDown" } else { "plainBfacUp" }, &[("name", name)]),
                    }
                })
                .collect();
            if ordered.len() > MOST_NAMED {
                items.push(m("plainFacMore", &[("count", count(ordered.len() - MOST_NAMED))]));
            }
            let mut said = vec![m("plainBfacReal", &[("what", what.clone()), ("list", list(items))])];
            if real.iter().any(|e| term_of(meta, &e["term"]).len() > 1) {
                said.push(p("plainFacDepends"));
            }
            if real.len() < effects.len() {
                said.push(p("plainFacRest"));
            }
            plain.push(join(said));
        }
    }

    // How well the model sorts the outcomes.
    let mut fits = Vec::new();
    if let Some(r2) = f(&value["devianceRSquared"]) {
        fits.push(m("plainGlmExplainsBinary", &[("rsq", num("fixed2", 100.0 * r2))]));
    }
    if let Some(auc) = f(&value["auc"]) {
        fits.push(m("plainGlmAuc", &[("auc", num("fixed2", 100.0 * auc))]));
    }
    if !fits.is_empty() {
        plain.push(join(fits));
    }

    // The bend at the center points.
    let curvature = table_line(value, "curvature").and_then(|line| f(&line["p"]));
    let bend =
        value["coefficients"].as_array().into_iter().flatten().find(|c| c["kind"] == "centerPoint").and_then(|c| f(&c["coefficient"]));
    let bends = curvature.is_some_and(|p_value| p_value < alpha);
    if let (Some(_), Some(coef)) = (curvature, bend) {
        plain.push(p(if !bends {
            "plainBfacStraight"
        } else if coef > 0.0 {
            "plainBfacBendsUp"
        } else {
            "plainBfacBendsDown"
        }));
    }
    // Whether the runs stray from the model.
    let goodness = &value["goodness"];
    let one_a_row = meta["trials"].is_null();
    if one_a_row && let Some(hl_p) = f(&goodness["hosmerLemeshow"]["p"]) {
        plain.push(m(if hl_p < alpha { "plainGlmGroupsShown" } else { "plainGlmGroupsNone" }, &[("p", p_value(hl_p))]));
    } else if !one_a_row && let Some(dev_p) = f(&goodness["deviance"]["p"]) {
        plain.push(m(if dev_p < alpha { "plainBfacStrayShown" } else { "plainBfacStrayNone" }, &[("p", p_value(dev_p))]));
    }
    if value["aliases"].as_array().is_some_and(|chains| !chains.is_empty()) {
        plain.push(p("plainFacFraction"));
    }
    plain.extend(unusual_plain(value));
    let any_real = effects.iter().any(|e| e["significant"].as_bool() == Some(true));
    plain.push(p(if bends {
        "plainBfacNextBend"
    } else if any_real {
        "plainBfacNextReal"
    } else {
        "plainBfacNextNone"
    }));

    // The details.
    let equation = p(match link {
        "normit" => "detailsGlmNormit",
        "gompit" => "detailsGlmGompit",
        _ => "detailsGlmLogit",
    });
    let terms: Vec<Value> = meta["terms"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, &indices(t)))).collect();
    details.push(m(
        "detailsBfacFit",
        &[
            ("equation", equation),
            ("terms", list(terms)),
            ("n", count(n)),
            ("corners", count(value["cornerPoints"].as_u64().unwrap_or(0) as usize)),
            ("centers", count(centers)),
            ("k", count(value["patterns"].as_u64().unwrap_or(0) as usize)),
            ("p", count(rank)),
        ],
    ));
    if botched > 0 {
        details.push(m("detailsFacBotched", &[("count", count(botched))]));
    }
    if blocks > 1 {
        details.push(m("detailsBfacBlocks", &[("count", count(blocks))]));
    }
    if let (Some(d), Some(d0)) = (f(&value["deviance"]), f(&value["nullDeviance"])) {
        details.push(m(
            "detailsGlmDeviance",
            &[
                ("d", sig(d)),
                ("d0", sig(d0)),
                ("r2", num("fixed2", 100.0 * f(&value["devianceRSquared"]).unwrap_or(f64::NAN))),
                ("adj", num("fixed2", 100.0 * f(&value["devianceRSquaredAdj"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    let alpha_text = num("number", alpha);
    if let Some(critical) = f(&value["critical"]) {
        details.push(m("detailsBfacEffects", &[("critical", num("sig4", critical)), ("alpha", alpha_text.clone())]));
    }
    if !ratios.is_empty() {
        details.push(m("detailsBfacOdds", &[("level", num("number", 100.0 * (1.0 - alpha)))]));
    }
    if let (Some(line), Some(coef)) = (table_line(value, "curvature"), bend) {
        details.push(m(
            "detailsBfacCurvature",
            &[
                ("coef", sig(coef)),
                ("chi", num("fixed2", f(&line["deviance"]).unwrap_or(f64::NAN))),
                ("p", super::p_shown(f(&line["p"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    if let (Some(d), Some(pp)) = (f(&value["goodness"]["deviance"]["chi"]), f(&value["goodness"]["deviance"]["p"])) {
        let chi = f(&value["goodness"]["pearson"]["chi"]).unwrap_or(f64::NAN);
        let pearson_p = f(&value["goodness"]["pearson"]["p"]).unwrap_or(f64::NAN);
        details.push(m(
            "detailsGlmGoodness",
            &[
                ("k", count(value["patterns"].as_u64().unwrap_or(0) as usize)),
                ("d", sig(d)),
                ("chi", sig(chi)),
                ("df", count(value["goodness"]["deviance"]["df"].as_u64().unwrap_or(0) as usize)),
                ("pd", super::p_shown(pp)),
                ("pp", super::p_shown(pearson_p)),
            ],
        ));
    }
    if let Some(auc) = f(&value["auc"]) {
        details.push(m("detailsGlmAuc", &[("auc", num("fixed4", auc)), ("pct", num("fixed2", 100.0 * auc))]));
    }
    if !effects.is_empty() {
        details.push(p("detailsFacScores"));
    }
    if value["aliases"].as_array().is_some_and(|chains| !chains.is_empty()) {
        details.push(p("detailsFacAliases"));
    }
    if meta["factors"].as_array().is_some_and(|factors| factors.iter().any(|f| f["numeric"].as_bool() == Some(true))) {
        details.push(p("detailsFacUncoded"));
    }
    details.push(p("detailsBfacReference"));
    (plain, details)
}
