//! In plain words and The details for Analyze response surface design (P7e), with the words of its
//! tables and readings.

use serde_json::{Value, json};

use super::fit_regression::{plain_term, unusual_plain};
use super::{cutoff, join, list, m, num, p};

/// The most terms In plain words names in a list.
const MOST_NAMED: usize = 8;

words! {
    // Tables.
    rsmCodedLow: "Coded −1", "Codificado −1";
    rsmCodedHigh: "Coded +1", "Codificado +1";
    rsmSquare: "  Square", "  Cuadrado";
    rsmInteraction: "  2-way interactions", "  Interacciones de 2 factores";
    rsmStationaryCaption: "Stationary point", "Punto estacionario";
    rsmCoded: "Coded", "Codificado";
    rsmUncoded: "Uncoded", "Sin codificar";
    rsmKindCaption: "The fitted surface there", "La superficie ajustada ahí";
    rsmFitAt: "Fitted {response}", "{response} ajustada";
    rsmKind: "Kind", "Tipo";
    rsmMaximum: "Maximum", "Máximo";
    rsmMinimum: "Minimum", "Mínimo";
    rsmSaddle: "Saddle point", "Punto de silla";
    rsmEigenCaption: "Eigenvalues of the quadratic part", "Valores propios de la parte cuadrática";
    rsmEigenvalue: "Eigenvalue", "Valor propio";
    // Readings.
    rsmCodedNote: "The coefficients are in coded units, −1 and +1 at each factor's levels in the Factors table and 0 at their midpoint.",
        "Los coeficientes están en unidades codificadas, −1 y +1 en los niveles de cada factor de la tabla Factores y 0 en su punto medio.";
    rsmEquationIs: "In the factors' own units, {equation}.", "En las unidades propias de los factores, {equation}.";
    rsmSignificant: "Terms significant at α = {alpha}: {terms}.", "Términos significativos con α = {alpha}: {terms}.";
    rsmSignificantNone: "No term is significant at α = {alpha}.", "Ningún término es significativo con α = {alpha}.";
    rsmLackShown: "The lack-of-fit p-value is {p}, below α = {alpha}: the model misses part of the pattern of the repeated runs; a transformation of the response or a smaller region may fit better.",
        "El valor p de la falta de ajuste es {p}, menor que α = {alpha}: el modelo pierde parte del patrón de las corridas repetidas; una transformación de la respuesta o una región más pequeña puede ajustar mejor.";
    rsmStationaryMax: "The stationary point is a maximum of the fitted surface: {response} = {fit} at {settings}.",
        "El punto estacionario es un máximo de la superficie ajustada: {response} = {fit} en {settings}.";
    rsmStationaryMin: "The stationary point is a minimum of the fitted surface: {response} = {fit} at {settings}.",
        "El punto estacionario es un mínimo de la superficie ajustada: {response} = {fit} en {settings}.";
    rsmStationarySaddle: "The stationary point is a saddle point of the fitted surface, neither a maximum nor a minimum: {response} = {fit} at {settings}.",
        "El punto estacionario es un punto de silla de la superficie ajustada, ni máximo ni mínimo: {response} = {fit} en {settings}.";
    rsmOutside: "It lies outside the values the design ran, where the model is extrapolated.",
        "Queda fuera de los valores que corrió el diseño, donde el modelo se extrapola.";
    rsmNoStationary: "No stationary point: it needs every factor's linear and squared terms in the model.",
        "No hay punto estacionario: necesita los términos lineal y cuadrado de cada factor en el modelo.";
    rsmAt: "{name} = {value}", "{name} = {value}";
    rsmComma: "{a}, {b}", "{a}; {b}";
    // In plain words.
    plainRsmAsk: "This experiment ran {runs} trials at planned settings of {factors}, some between and some beyond a low and a high level, to map how {response} rises and falls across them and where it is best.",
        "Este experimento hizo {runs} pruebas en valores planeados de {factors}, algunos entre un nivel bajo y uno alto y otros más allá, para trazar cómo sube y baja {response} entre ellos y dónde es mejor.";
    plainRsmAskCenters: "{count} of the trials sat at the middle of every setting; how much they differ from each other shows how much trials scatter by luck alone.",
        "{count} de las pruebas quedaron a la mitad de cada valor; cuánto difieren entre sí muestra cuánto se dispersan las pruebas por puro azar.";
    plainRsmModel: "The model draws a smooth curved surface through the trials: each setting can push {response} up or down, bend it so it peaks or dips inside the range, and work with another setting so that one's pull depends on the other's level.",
        "El modelo traza una superficie curva y suave por las pruebas: cada valor puede subir o bajar {response}, curvarla para que llegue a un pico o a un valle dentro del rango, y trabajar con otro valor de modo que el empuje de uno depende del nivel del otro.";
    plainRsmModelLinear: "The model draws a flat, tilted surface through the trials: each setting pushes {response} up or down at a steady rate.",
        "El modelo traza una superficie plana e inclinada por las pruebas: cada valor sube o baja {response} a un ritmo constante.";
    plainRsmJudged: "A piece of the model counts as real when luck alone would give one that large less often than the cutoff of {cutoff}.",
        "Una pieza del modelo cuenta como real cuando el puro azar daría una así de grande con menos frecuencia que el umbral de {cutoff}.";
    plainRsmReal: "The data give good reason to conclude that these shape {response}: {list}.",
        "Los datos dan buenas razones para concluir que estos dan forma a {response}: {list}.";
    plainRsmMore: "and {count} more", "y {count} más";
    plainRsmRest: "The rest show no clear sign of mattering, though that is not proof that they do nothing.",
        "Los demás no muestran señal clara de importar, aunque eso no prueba que no hagan nada.";
    plainRsmNoneReal: "No part of the surface stands out from what luck alone could give with these trials, though that is not proof that the settings do nothing.",
        "Ninguna parte de la superficie destaca sobre lo que el puro azar podría dar con estas pruebas, aunque eso no prueba que los valores no hagan nada.";
    plainRsmFits: "Together the pieces of the model account for {rsq}% of the ups and downs in {response}; trials sit a typical distance of {s} from the surface.",
        "Juntas, las piezas del modelo dan cuenta del {rsq}% de las subidas y bajadas de {response}; las pruebas quedan a una distancia típica de {s} de la superficie.";
    plainRsmSaturated: "The model has as many pieces as there were trials, so it passes through every trial and how well it fits says nothing.",
        "El modelo tiene tantas piezas como pruebas hubo, así que pasa por todas y qué tan bien ajusta no dice nada.";
    plainRsmMisses: "The trials repeated at the same settings agree with each other far better than the surface agrees with the trials, more than luck explains: the surface misses part of the real shape, so trust its predictions less.",
        "Las pruebas repetidas en los mismos valores coinciden entre sí mucho mejor que la superficie con las pruebas, más de lo que explica el azar: la superficie pierde parte de la forma real, así que confía menos en sus predicciones.";
    plainRsmPeak: "The surface reaches its highest point, about {fit}, with {settings}.",
        "La superficie llega a su punto más alto, cerca de {fit}, con {settings}.";
    plainRsmBottom: "The surface reaches its lowest point, about {fit}, with {settings}.",
        "La superficie llega a su punto más bajo, cerca de {fit}, con {settings}.";
    plainRsmSaddle: "The surface has no single top or bottom: around {settings}, where it gives about {fit}, it rises one way and falls another, like a saddle, so the best settings lie toward an edge of the range tried.",
        "La superficie no tiene una sola cima ni un solo fondo: alrededor de {settings}, donde da cerca de {fit}, sube en una dirección y baja en otra, como una silla de montar, así que los mejores valores quedan hacia un borde del rango probado.";
    plainRsmInside: "That point lies inside the range the trials covered, so the surface there rests on real trials nearby.",
        "Ese punto queda dentro del rango que cubrieron las pruebas, así que la superficie ahí se apoya en pruebas reales cercanas.";
    plainRsmOutside: "That point lies outside the range the trials covered, so it is a guess past the data rather than a finding.",
        "Ese punto queda fuera del rango que cubrieron las pruebas, así que es una suposición más allá de los datos y no un hallazgo.";
    plainRsmNoPoint: "Without a bend for every setting, the surface has no top or bottom to find inside the range; it keeps rising or falling toward an edge.",
        "Sin una curva para cada valor, la superficie no tiene cima ni fondo que encontrar dentro del rango; sigue subiendo o bajando hacia un borde.";
    plainRsmBendUnsure: "The formula has a highest or lowest point, but none of its bends stands out from what luck alone could give with these trials, so the data do not pin down where the best settings lie.",
        "La fórmula tiene un punto más alto o más bajo, pero ninguna de sus curvas destaca sobre lo que el puro azar podría dar con estas pruebas, así que los datos no precisan dónde quedan los mejores valores.";
    plainRsmAt: "{name} at {value}", "{name} en {value}";
    plainRsmNextPeak: "Next: run a few trials at those settings to confirm that {response} comes out as the surface says before changing the process; to balance {response} against other goals, use the response optimizer.",
        "Siguiente paso: haz unas pruebas en esos valores para confirmar que {response} sale como dice la superficie antes de cambiar el proceso; para equilibrar {response} con otras metas, usa el optimizador de respuesta.";
    plainRsmNextOutside: "Next: move the range of the trials toward that point and run a new design there, since the surface is only trustworthy where trials were made.",
        "Siguiente paso: mueve el rango de las pruebas hacia ese punto y haz un nuevo diseño ahí, ya que la superficie solo es confiable donde se hicieron pruebas.";
    plainRsmNextEdge: "Next: use the response optimizer to find the best settings within the range, or move the range toward the edge where {response} improves and run a new design there.",
        "Siguiente paso: usa el optimizador de respuesta para encontrar los mejores valores dentro del rango, o mueve el rango hacia el borde donde {response} mejora y haz un nuevo diseño ahí.";
    plainRsmNextNone: "Next: if you expected the settings to matter, widen their range or repeat trials so smaller changes show; another setting may matter more.",
        "Siguiente paso: si esperabas que los valores importaran, amplía su rango o repite pruebas para que se vean cambios más pequeños; puede que otro valor importe más.";
    // The details.
    detailsRsmFit: "Least squares on the factors coded (x − m)/h, m the midpoint and h half the distance of the levels coded ±1 (the Factors table), with the terms {terms}: n = {n} runs ({centers} center points), p = {p} coefficients.",
        "Mínimos cuadrados sobre los factores codificados (x − m)/h, m el punto medio y h la mitad de la distancia de los niveles codificados ±1 (la tabla Factores), con los términos {terms}: n = {n} corridas ({centers} puntos centrales), p = {p} coeficientes.";
    detailsRsmCoding: "A factor with five values set evenly about its middle (a central composite design's −α, −1, 0, +1, +α) is coded by its second and fourth values; any other by its lowest and highest.",
        "Un factor con cinco valores repartidos por igual alrededor del central (−α, −1, 0, +1, +α de un diseño central compuesto) se codifica por su segundo y cuarto valores; cualquier otro por el menor y el mayor.";
    detailsRsmGroups: "Each group of terms (linear, square, 2-way interactions) and each term is tested by its adjusted sum of squares b′V⁻¹b, V its block of (X′X)⁻¹, against MSE on {df} degrees of freedom.",
        "Cada grupo de términos (lineales, cuadrados, interacciones de 2 factores) y cada término se prueba por su suma de cuadrados ajustada b′V⁻¹b, V su bloque de (X′X)⁻¹, contra el MCE con {df} grados de libertad.";
    detailsRsmLack: "Lack of fit: F = {f} on {lack} and {pure} degrees of freedom, p = {p}, the pure error from runs repeated at the same settings and block.",
        "Falta de ajuste: F = {f} con {lack} y {pure} grados de libertad, p = {p}, el error puro de las corridas repetidas en los mismos valores y bloque.";
    detailsRsmStationary: "Stationary point x_s = −B⁻¹b/2, b the linear coefficients and B the squares' coefficients on its diagonal and half the interactions' off it: coded ({coded}), uncoded ({uncoded}), ŷ_s = b₀ + x_s′b/2 = {fit}. The eigenvalues of B, {eigen}, make it a {kind}.",
        "Punto estacionario x_s = −B⁻¹b/2, b los coeficientes lineales y B los coeficientes de los cuadrados en su diagonal y la mitad de los de las interacciones fuera de ella: codificado ({coded}), sin codificar ({uncoded}), ŷ_s = b₀ + x_s′b/2 = {fit}. Los valores propios de B, {eigen}, lo hacen un {kind}.";
    detailsRsmKindMax: "maximum (all below 0)", "máximo (todos menores que 0)";
    detailsRsmKindMin: "minimum (all above 0)", "mínimo (todos mayores que 0)";
    detailsRsmKindSaddle: "saddle point (of both signs)", "punto de silla (de ambos signos)";
    detailsRsmOutside: "The stationary point lies outside the range of the runs in at least one factor.",
        "El punto estacionario queda fuera del rango de las corridas en al menos un factor.";
    detailsRsmNoStationary: "No stationary point: the model lacks a factor's linear term or square, or B is singular.",
        "Sin punto estacionario: al modelo le falta el término lineal o el cuadrado de un factor, o B es singular.";
    detailsRsmUncoded: "The equation in uncoded units puts (x − m)/h for each factor; the blocks are left out.",
        "La ecuación en unidades sin codificar pone (x − m)/h por cada factor; los bloques quedan fuera.";
    detailsRsmReference: "Assumes independent runs and normal errors with one spread. StatLab solves the least squares by Householder QR in double-double arithmetic. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., chapter 11; Box and Draper, Response Surfaces, Mixtures, and Ridge Analyses, 2nd ed.; NIST/SEMATECH e-Handbook, section 5.3.3.6.",
        "Supone corridas independientes y errores normales con una sola dispersión. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., capítulo 11; Box y Draper, Response Surfaces, Mixtures, and Ridge Analyses, 2.ª ed.; NIST/SEMATECH e-Handbook, sección 5.3.3.6.";
    // Glossary.
    rsmSurfaceTerm: "Response surface", "Superficie de respuesta";
    glossaryRsmSurface: "a fitted equation, usually quadratic, that gives the response at any setting of the factors, so its shape (a rise, a peak, a saddle) can be studied and its best settings found.",
        "una ecuación ajustada, casi siempre cuadrática, que da la respuesta en cualquier valor de los factores, para estudiar su forma (una subida, un pico, una silla) y encontrar sus mejores valores.";
    rsmStationaryTerm: "Stationary point", "Punto estacionario";
    glossaryRsmStationary: "the settings where every slope of a fitted quadratic surface is 0: its maximum, its minimum or a saddle point, as the eigenvalues of its quadratic part tell.",
        "los valores donde todas las pendientes de una superficie cuadrática ajustada son 0: su máximo, su mínimo o un punto de silla, según digan los valores propios de su parte cuadrática.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The factors' names, from the meta.
pub fn factor_names(meta: &Value) -> Vec<String> {
    meta["factors"].as_array().into_iter().flatten().map(|f| f["name"].as_str().unwrap_or_default().to_owned()).collect()
}

/// A term's letters: "A", "A*A", "A*B".
pub fn term_label(meta: &Value, term: &[usize]) -> String {
    term.iter().map(|&f| meta["factors"][f]["letter"].as_str().unwrap_or_default()).collect::<Vec<_>>().join("*")
}

/// The term of a coefficient or a line, by its place among the meta's terms.
pub fn term_of(meta: &Value, t: &Value) -> Vec<usize> {
    t.as_u64().map(|t| indices(&meta["terms"][t as usize])).unwrap_or_default()
}

/// A term of the equation in uncoded units by the factors' names: "Constant", "Time",
/// "Time*Time", "Time*Temperature".
pub fn uncoded_label(meta: &Value, factors: &Value) -> Value {
    let names = factor_names(meta);
    let factors = indices(factors);
    if factors.is_empty() {
        return p("regConstant");
    }
    json!(factors.iter().map(|&a| names.get(a).cloned().unwrap_or_default()).collect::<Vec<_>>().join("*"))
}

/// Numbers one after another, with commas (semicolons in Spanish, whose decimal mark is a comma).
fn numbers(values: &Value) -> Value {
    values
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| num("sig6", f(v).unwrap_or(f64::NAN)))
        .reduce(|a, b| m("rsmComma", &[("a", a), ("b", b)]))
        .unwrap_or_else(|| p("plainEmpty"))
}

/// The line of the analysis of variance of a kind.
fn anova_line<'a>(value: &'a Value, kind: &str) -> Option<&'a Value> {
    value["anova"].as_array()?.iter().find(|line| line["kind"].as_str() == Some(kind))
}

/// The equation in uncoded units as a reading.
fn equation(meta: &Value, value: &Value) -> Option<Value> {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = factor_names(meta);
    let terms = value["equation"].as_array()?;
    let constant = terms.iter().find(|t| indices(&t["factors"]).is_empty()).and_then(|t| f(&t["coefficient"])).unwrap_or(0.0);
    let mut right = num("sig6", constant);
    for term in terms {
        let factors = indices(&term["factors"]);
        let Some(b) = f(&term["coefficient"]) else { continue };
        if factors.is_empty() || b == 0.0 {
            continue;
        }
        let name = factors.iter().map(|&i| names.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>().join("*");
        right = m(if b < 0.0 { "regMinus" } else { "regPlus" }, &[("first", right), ("coef", num("sig6", b.abs())), ("term", json!(name))]);
    }
    Some(m("rsmEquationIs", &[("equation", m("regEquation", &[("response", response), ("right", right)]))]))
}

/// The stationary point's settings, each factor at its uncoded value.
fn settings(meta: &Value, stationary: &Value, key: &str) -> Value {
    let names = factor_names(meta);
    list(
        stationary["uncoded"]
            .as_array()
            .into_iter()
            .flatten()
            .zip(&names)
            .map(|(v, name)| m(key, &[("name", json!(name)), ("value", num("sig6", f(v).unwrap_or(f64::NAN)))]))
            .collect(),
    )
}

/// The terms fitted whose p-value is below α.
fn significant(meta: &Value, value: &Value, alpha: f64) -> Vec<Vec<usize>> {
    value["coefficients"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["kind"] == "term" && f(&c["p"]).is_some_and(|p_value| p_value < alpha))
        .map(|c| term_of(meta, &c["term"]))
        .collect()
}

/// The readings below the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let alpha_text = num("number", alpha);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let mut out = vec![p("rsmCodedNote")];
    out.extend(equation(meta, value));
    if let Some(p_value) = anova_line(value, "model").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "facModelShown" } else { "facModelNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone()), ("response", response.clone())],
        ));
    }
    if f(&value["s"]).is_some_and(|s| s > 0.0) {
        let terms: Vec<Value> = significant(meta, value, alpha).iter().map(|t| json!(term_label(meta, t))).collect();
        out.push(if terms.is_empty() {
            m("rsmSignificantNone", &[("alpha", alpha_text.clone())])
        } else {
            m("rsmSignificant", &[("alpha", alpha_text.clone()), ("terms", list(terms))])
        });
    }
    if let Some(p_value) = anova_line(value, "lackOfFit").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "rsmLackShown" } else { "facLackNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone())],
        ));
    }
    let stationary = &value["stationary"];
    if stationary.is_object() {
        let key = match stationary["kind"].as_str() {
            Some("maximum") => "rsmStationaryMax",
            Some("minimum") => "rsmStationaryMin",
            _ => "rsmStationarySaddle",
        };
        out.push(m(
            key,
            &[
                ("response", response.clone()),
                ("fit", num("sig6", f(&stationary["fit"]).unwrap_or(f64::NAN))),
                ("settings", settings(meta, stationary, "rsmAt")),
            ],
        ));
        if stationary["inside"].as_bool() == Some(false) {
            out.push(p("rsmOutside"));
        }
    } else if meta["model"].as_str() == Some("full") || meta["model"].as_str() == Some("squares") {
        out.push(p("rsmNoStationary"));
    }
    let aliased: Vec<Value> =
        value["aliased"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, &term_of(meta, t)))).collect();
    if !aliased.is_empty() {
        out.push(m("facAliasedReading", &[("terms", list(aliased))]));
    }
    if let Some(unusual) = value["unusual"].as_array().filter(|u| !u.is_empty()) {
        out.push(m("regUnusualReading", &[("count", num("count", unusual.len() as f64))]));
    }
    out
}

/// In plain words and The details of Analyze response surface design.
pub fn surface_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = factor_names(meta);
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let centers = value["centerPoints"].as_u64().unwrap_or(0) as usize;
    let blocks = value["blocks"].as_u64().unwrap_or(1) as usize;
    let df_error = n.saturating_sub(rank);
    let judged = df_error > 0 && f(&value["s"]).is_some_and(|s| s > 0.0);
    let linear_only = meta["model"].as_str() == Some("linear");
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![m(
        "plainRsmAsk",
        &[("runs", count(n)), ("factors", list(names.iter().map(|name| json!(name)).collect())), ("response", response.clone())],
    )];
    if centers > 1 {
        opening.push(m("plainRsmAskCenters", &[("count", count(centers))]));
    }
    if blocks > 1 {
        opening.push(m("plainFacAskBlocks", &[("count", count(blocks))]));
    }
    plain.push(join(opening));

    // What the model is, and which of its pieces are real.
    let mut said = vec![m(if linear_only { "plainRsmModelLinear" } else { "plainRsmModel" }, &[("response", response.clone())])];
    let real = significant(meta, value, alpha);
    if judged {
        said.push(m("plainRsmJudged", &[("cutoff", cutoff(alpha))]));
    }
    plain.push(join(said));
    if judged {
        if real.is_empty() {
            plain.push(p("plainRsmNoneReal"));
        } else {
            let mut items: Vec<Value> = real.iter().take(MOST_NAMED).map(|t| plain_term(&names, t)).collect();
            if real.len() > MOST_NAMED {
                items.push(m("plainRsmMore", &[("count", count(real.len() - MOST_NAMED))]));
            }
            let mut said = vec![m("plainRsmReal", &[("response", response.clone()), ("list", list(items))])];
            if real.len() < value["model"].as_array().map_or(0, Vec::len) {
                said.push(p("plainRsmRest"));
            }
            plain.push(join(said));
        }
    }

    // How well the model fits, and whether it misses the shape.
    match (f(&value["rSquared"]), f(&value["s"])) {
        (Some(r2), Some(s)) if df_error > 0 => {
            plain.push(m("plainRsmFits", &[("rsq", num("fixed2", 100.0 * r2)), ("response", response.clone()), ("s", sig(s))]));
        }
        _ if df_error == 0 => plain.push(p("plainRsmSaturated")),
        _ => {}
    }
    let lack = anova_line(value, "lackOfFit");
    if lack.and_then(|line| f(&line["p"])).is_some_and(|p_value| p_value < alpha) {
        plain.push(p("plainRsmMisses"));
    }

    // The top, the bottom or the saddle.
    // A top, bottom or saddle is set by the squares; when none of them stands out from luck, the
    // formula's point is not something the data pin down.
    let bent = !judged || real.iter().any(|t| t.len() == 2 && t[0] == t[1]);
    let stationary = if bent { &value["stationary"] } else { &Value::Null };
    let kind = stationary["kind"].as_str();
    let inside = stationary["inside"].as_bool() == Some(true);
    if !bent && value["stationary"].is_object() {
        plain.push(p("plainRsmBendUnsure"));
    } else if stationary.is_object() {
        let fit = sig(f(&stationary["fit"]).unwrap_or(f64::NAN));
        let at = settings(meta, stationary, "plainRsmAt");
        let mut said = vec![match kind {
            Some("maximum") => m("plainRsmPeak", &[("fit", fit), ("settings", at)]),
            Some("minimum") => m("plainRsmBottom", &[("fit", fit), ("settings", at)]),
            _ => m("plainRsmSaddle", &[("fit", fit), ("settings", at)]),
        }];
        if kind != Some("saddle") {
            said.push(p(if inside { "plainRsmInside" } else { "plainRsmOutside" }));
        }
        plain.push(join(said));
    } else if !real.is_empty() || !judged {
        plain.push(p("plainRsmNoPoint"));
    }
    plain.extend(unusual_plain(value));
    plain.push(if stationary.is_object() && kind != Some("saddle") && inside {
        m("plainRsmNextPeak", &[("response", response.clone())])
    } else if stationary.is_object() && kind != Some("saddle") {
        p("plainRsmNextOutside")
    } else if judged && real.is_empty() {
        p("plainRsmNextNone")
    } else {
        m("plainRsmNextEdge", &[("response", response.clone())])
    });

    // The details.
    let terms: Vec<Value> = meta["terms"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, &indices(t)))).collect();
    details.push(m("detailsRsmFit", &[("terms", list(terms)), ("n", count(n)), ("centers", count(centers)), ("p", count(rank))]));
    details.push(p("detailsRsmCoding"));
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
        details.push(m("detailsRsmGroups", &[("df", count(df_error))]));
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
    if stationary.is_object() {
        let numbers = |key: &str| numbers(&stationary[key]);
        details.push(m(
            "detailsRsmStationary",
            &[
                ("coded", numbers("coded")),
                ("uncoded", numbers("uncoded")),
                ("fit", sig(f(&stationary["fit"]).unwrap_or(f64::NAN))),
                ("eigen", numbers("eigenvalues")),
                (
                    "kind",
                    p(match kind {
                        Some("maximum") => "detailsRsmKindMax",
                        Some("minimum") => "detailsRsmKindMin",
                        _ => "detailsRsmKindSaddle",
                    }),
                ),
            ],
        ));
        if !inside {
            details.push(p("detailsRsmOutside"));
        }
    } else if !linear_only && meta["model"].as_str() != Some("interactions") {
        details.push(p("detailsRsmNoStationary"));
    }
    let aliased: Vec<Value> =
        value["aliased"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, &term_of(meta, t)))).collect();
    if !aliased.is_empty() {
        details.push(m("detailsFacAliased", &[("terms", list(aliased))]));
    }
    details.push(p("detailsRsmUncoded"));
    if df_error > 0 {
        let cut = (3.0 * rank as f64 / n.max(1) as f64).min(0.99);
        details.push(m("detailsFacUnusual", &[("cut", num("fixed4", cut))]));
    }
    details.push(p("detailsRsmReference"));
    (plain, details)
}

#[cfg(test)]
mod tests {
    use super::surface_story;
    use serde_json::{Value, json};

    fn story(square_p: f64, kind: &str) -> String {
        let meta = json!({
            "response": "Yield", "alpha": 0.05, "model": "quadratic",
            "factors": [{ "name": "Time", "letter": "A" }, { "name": "Heat", "letter": "B" }],
            "terms": [[0], [1], [0, 0], [1, 1], [0, 1]],
        });
        let coefficient = |term: usize, p: f64| json!({ "kind": "term", "term": term, "coefficient": 1.0, "p": p });
        let value = json!({
            "n": 13, "rank": 6, "centerPoints": 5, "blocks": 1, "s": 1.0, "rSquared": 0.45,
            "coefficients": [
                { "kind": "constant", "coefficient": 50.0, "p": 0.0 },
                coefficient(0, 0.853), coefficient(1, 0.444), coefficient(2, square_p), coefficient(3, 0.168), coefficient(4, 0.9),
            ],
            "stationary": { "coded": [-0.661, 0.698], "uncoded": [76.69, 173.49], "fit": 50.696, "eigenvalues": [-0.2, -0.4], "kind": kind, "inside": true },
        });
        Value::Array(surface_story(&meta, &value).0).to_string()
    }

    /// Pure noise gives a maximum inside the region about a fifth of the time (the gate review's
    /// 400 trials); with no square standing out from luck, the plain words must not announce it
    /// or send the reader to confirm it.
    #[test]
    fn a_top_rests_on_a_square_that_stands_out() {
        let noise = story(0.381, "maximum");
        assert!(noise.contains("plainRsmBendUnsure"), "{noise}");
        assert!(!noise.contains("plainRsmPeak") && !noise.contains("plainRsmNextPeak"), "{noise}");
        assert!(noise.contains("plainRsmNextNone"), "{noise}");
        let real = story(0.002, "maximum");
        assert!(real.contains("plainRsmPeak") && real.contains("plainRsmNextPeak"), "{real}");
        assert!(!real.contains("plainRsmBendUnsure"), "{real}");
    }
}
