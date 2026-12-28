//! In plain words and The details for Analyze factorial design (P7b), with the words of its tables,
//! effects plots and readings.

use serde_json::{Value, json};

use super::fit_regression::{plain_term, unusual_plain};
use super::{cutoff, join, list, m, num, p};

/// The most effects In plain words names in a list.
const MOST_NAMED: usize = 8;

words! {
    // Tables.
    facFactorsCaption: "Factors", "Factores";
    facFactor: "Factor", "Factor";
    facName: "Name", "Nombre";
    facLow: "Low", "Bajo";
    facHigh: "High", "Alto";
    facDesignCaption: "Design", "Diseño";
    facRuns: "Runs", "Corridas";
    facCorners: "Corner points", "Puntos de vértice";
    facCenters: "Center points", "Puntos centrales";
    facBlocks: "Blocks", "Bloques";
    facCoefCaption: "Coded coefficients", "Coeficientes codificados";
    facEffect: "Effect", "Efecto";
    facBlockCoef: "Block {block}", "Bloque {block}";
    facCtPt: "Ct Pt", "Pt Ct";
    facModel: "Model", "Modelo";
    facLinear: "  Linear", "  Lineal";
    facWay: "  {order}-way interactions", "  Interacciones de {order} factores";
    facTermLine: "    {name}", "    {name}";
    facCurvature: "  Curvature", "  Curvatura";
    facBlocksLine: "  Blocks", "  Bloques";
    facLenthCaption: "Lenth's pseudo standard error", "Pseudo error estándar de Lenth";
    facPse: "PSE", "PSE";
    facMe: "ME", "ME";
    facSme: "SME", "SME";
    facAliasedCaption: "Terms left out", "Términos excluidos";
    facSameAs: "Same column as", "Misma columna que";
    facCombination: "a combination of the terms before it", "una combinación de los términos anteriores";
    facBlocksWith: "the blocks", "los bloques";
    facNegative: "−{term}", "−{term}";
    facAliasCaption: "Alias structure (up to three-factor interactions)", "Estructura de alias (hasta interacciones de tres factores)";
    facAliases: "Aliases", "Alias";
    facEquationCaption: "Regression equation in uncoded units", "Ecuación de regresión en unidades sin codificar";
    // The effects plots.
    facParetoStd: "Pareto chart of the standardized effects", "Diagrama de Pareto de los efectos estandarizados";
    facParetoEffects: "Pareto chart of the effects", "Diagrama de Pareto de los efectos";
    facNormalStd: "Normal plot of the standardized effects", "Gráfica normal de los efectos estandarizados";
    facNormalEffects: "Normal plot of the effects", "Gráfica normal de los efectos";
    facHalfStd: "Half-normal plot of the standardized effects", "Gráfica seminormal de los efectos estandarizados";
    facHalfEffects: "Half-normal plot of the effects", "Gráfica seminormal de los efectos";
    facStdEffect: "Standardized effect", "Efecto estandarizado";
    facAbsStdEffect: "Absolute standardized effect", "Efecto estandarizado absoluto";
    facEffectAxis: "Effect", "Efecto";
    facAbsEffect: "Absolute effect", "Efecto absoluto";
    facNormalScore: "Normal score", "Puntaje normal";
    facHalfScore: "Half-normal score", "Puntaje seminormal";
    facCritical: "Critical value", "Valor crítico";
    facParetoKey: "Each bar is an effect's size, largest at the top; solid bars pass the dashed line and are significant at α = {alpha}.",
        "Cada barra es el tamaño de un efecto, el mayor arriba; las barras llenas pasan la línea punteada y son significativas con α = {alpha}.";
    facNormalKey: "Effects of noise alone fall along the line; red squares are the effects significant at α = {alpha}, off the line at either end.",
        "Los efectos del puro ruido caen sobre la línea; los cuadrados rojos son los efectos significativos con α = {alpha}, fuera de la línea en cualquier extremo.";
    facHalfKey: "Each effect's size against its half-normal score: noise falls along the line from 0; red squares are significant at α = {alpha}.",
        "El tamaño de cada efecto contra su puntaje seminormal: el ruido cae sobre la línea desde 0; los cuadrados rojos son significativos con α = {alpha}.";
    // Readings.
    facCodedNote: "The coefficients are in coded units, −1 at each factor's low level and +1 at its high; each effect is twice its coefficient, the change in the mean response from low to high.",
        "Los coeficientes están en unidades codificadas, −1 en el nivel bajo de cada factor y +1 en el alto; cada efecto es el doble de su coeficiente, el cambio en la respuesta media de bajo a alto.";
    facModelShown: "The model's p-value is {p}, below α = {alpha}: the factors explain {response} better than its mean alone.",
        "El valor p del modelo es {p}, menor que α = {alpha}: los factores explican {response} mejor que su media sola.";
    facModelNone: "The model's p-value is {p}, not below α = {alpha}: no evidence that the factors explain {response} better than its mean alone.",
        "El valor p del modelo es {p}, no menor que α = {alpha}: no hay evidencia de que los factores expliquen {response} mejor que su media sola.";
    facSignificant: "Effects significant at α = {alpha}: {terms}.", "Efectos significativos con α = {alpha}: {terms}.";
    facSignificantNone: "No effect is significant at α = {alpha}.", "Ningún efecto es significativo con α = {alpha}.";
    facLenthReading: "No degrees of freedom are left for error, so the effects are judged by Lenth's method: PSE = {pse}, ME = {me}, SME = {sme}.",
        "No quedan grados de libertad para el error, así que los efectos se juzgan por el método de Lenth: PSE = {pse}, ME = {me}, SME = {sme}.";
    facCurvatureShown: "Curvature's p-value is {p}, below α = {alpha}: the center points' mean is not where the corner points' straight lines put it.",
        "El valor p de la curvatura es {p}, menor que α = {alpha}: la media de los puntos centrales no está donde la ponen las rectas de los puntos de vértice.";
    facCurvatureNone: "Curvature's p-value is {p}, not below α = {alpha}: no sign of curvature between the low and high levels.",
        "El valor p de la curvatura es {p}, no menor que α = {alpha}: no hay señal de curvatura entre los niveles bajo y alto.";
    facLackShown: "The lack-of-fit p-value is {p}, below α = {alpha}: the model misses part of the pattern of the repeated runs; try terms of a higher order.",
        "El valor p de la falta de ajuste es {p}, menor que α = {alpha}: el modelo pierde parte del patrón de las corridas repetidas; prueba términos de orden mayor.";
    facLackNone: "The lack-of-fit p-value is {p}, not below α = {alpha}: no sign that the model misses a pattern.",
        "El valor p de la falta de ajuste es {p}, no menor que α = {alpha}: no hay señal de que el modelo pierda un patrón.";
    facAliasedReading: "Left out, being aliased with the terms before them: {terms}.", "Excluidos, por tener alias con los términos anteriores: {terms}.";
    facConfoundedReading: "Left out, being confounded with the blocks, so the difference between blocks holds them: {terms}.", "Excluidos, por estar confundidos con los bloques, así que la diferencia entre bloques los contiene: {terms}.";
    facChainsReading: "The design is a fraction, so the effects in each row of the alias table are estimated together.",
        "El diseño es una fracción, así que los efectos de cada fila de la tabla de alias se estiman juntos.";
    facEquationsMany: "The text factors have too many combinations of levels to write each one's equation; the coded coefficients give them.",
        "Los factores de texto tienen demasiadas combinaciones de niveles para escribir la ecuación de cada una; los coeficientes codificados las dan.";
    facEquationsText: "With no numeric factor, the equation in uncoded units is the coded one.", "Sin factores numéricos, la ecuación en unidades sin codificar es la codificada.";
    // In plain words.
    plainFacAsk: "This experiment ran {runs} trials, setting {factors} each at a low and a high level in a planned pattern, to find which of them move {response} and by how much.",
        "Este experimento hizo {runs} pruebas, poniendo {factors} cada uno en un nivel bajo y uno alto según un patrón planeado, para encontrar cuáles mueven {response} y cuánto.";
    plainFacAskCenters: "{count} of the trials sat at the middle of every setting, to check whether {response} bends between the low and the high levels rather than changing in a straight line.",
        "{count} de las pruebas quedaron a la mitad de cada valor, para revisar si {response} se curva entre los niveles bajo y alto en vez de cambiar en línea recta.";
    plainFacAskBotched: "In {count} of the trials a setting missed its planned level; the analysis uses each setting as it was actually run, so the results stay sound, though the settings' effects are a little less cleanly separated than the plan intended.",
        "En {count} de las pruebas un valor no quedó en su nivel planeado; el análisis usa cada valor como se corrió de verdad, así que los resultados siguen siendo válidos, aunque los efectos de los valores quedan un poco menos separados de lo que el plan buscaba.";
    plainFacAskBlocks: "The trials were run in {count} groups, such as different days or batches, and the model takes out any shift between the groups so it does not blur the settings' effects.",
        "Las pruebas se hicieron en {count} grupos, como días o lotes distintos, y el modelo quita cualquier salto entre los grupos para que no empañe los efectos de los valores.";
    plainFacEffectWhat: "An effect is how much {response} changes, on average, when a setting goes from its low level to its high level.",
        "Un efecto es cuánto cambia {response}, en promedio, cuando un valor pasa de su nivel bajo a su nivel alto.";
    plainFacJudged: "To tell a real effect from luck, each one is set against how much trials of the same settings scatter: an effect counts as real when luck alone would give one that large less often than the cutoff of {cutoff}.",
        "Para distinguir un efecto real del azar, cada uno se compara con cuánto se dispersan las pruebas de los mismos valores: un efecto cuenta como real cuando el azar solo daría uno así de grande con menos frecuencia que el umbral de {cutoff}.";
    plainFacLenth: "No trial was repeated, so there is no direct measure of how much trials scatter by luck; instead the effects are set against each other. In most experiments only a few settings matter, so the small effects show how large luck alone runs, and an effect counts as real when it is bigger than {me}, a size luck would pass less often than the cutoff of {cutoff}.",
        "Ninguna prueba se repitió, así que no hay una medida directa de cuánto se dispersan las pruebas por azar; en cambio, los efectos se comparan entre sí. En la mayoría de los experimentos solo unos pocos valores importan, así que los efectos pequeños muestran qué tan grande sale el puro azar, y un efecto cuenta como real cuando es mayor que {me}, un tamaño que el azar superaría con menos frecuencia que el umbral de {cutoff}.";
    plainFacReal: "The data give good reason to conclude that these change {response}: {list}.",
        "Los datos dan buenas razones para concluir que estos cambian {response}: {list}.";
    plainFacUp: "{name}, which raises it by {amount} from its low to its high level", "{name}, que la sube {amount} de su nivel bajo a su nivel alto";
    plainFacDown: "{name}, which lowers it by {amount} from its low to its high level", "{name}, que la baja {amount} de su nivel bajo a su nivel alto";
    plainFacTogether: "{name}, which shifts it by {amount}", "{name}, que la mueve {amount}";
    plainFacMore: "and {count} more", "y {count} más";
    plainFacDepends: "Where two or more settings show up together, they work as a team: how much one of them matters depends on the level of the other, so choose their levels as a pair rather than one at a time.",
        "Donde dos o más valores aparecen juntos, trabajan en equipo: cuánto importa uno depende del nivel del otro, así que elige sus niveles en pareja y no uno a la vez.";
    plainFacRest: "The rest show no clear sign of mattering, though that is not proof that they do nothing.",
        "Los demás no muestran señal clara de importar, aunque eso no prueba que no hagan nada.";
    plainFacNoneReal: "No setting changes {response} by more than luck alone could explain with these trials, though that is not proof that none does.",
        "Ningún valor cambia {response} más de lo que el puro azar podría explicar con estas pruebas, aunque eso no prueba que ninguno lo haga.";
    plainFacFits: "Together the settings in the model account for {rsq}% of the ups and downs in {response}; trials sit a typical distance of {s} from what the model gives.",
        "Juntos, los valores del modelo dan cuenta del {rsq}% de las subidas y bajadas de {response}; las pruebas quedan a una distancia típica de {s} de lo que da el modelo.";
    plainFacSaturated: "The model has as many pieces as there were trials, so it passes through every trial and how well it fits says nothing; the effects plots are the thing to read.",
        "El modelo tiene tantas piezas como pruebas hubo, así que pasa por todas y qué tan bien ajusta no dice nada; las gráficas de efectos son lo que hay que leer.";
    plainFacBendsUp: "The middle trials came out {amount} higher than a straight line between the low and high levels puts them, more than luck explains: {response} bends between them, so the best setting may lie inside the range rather than at an end.",
        "Las pruebas del medio salieron {amount} más alto de lo que las pone una línea recta entre los niveles bajo y alto, más de lo que explica el azar: {response} se curva entre ellos, así que el mejor valor puede estar dentro del rango y no en un extremo.";
    plainFacBendsDown: "The middle trials came out {amount} lower than a straight line between the low and high levels puts them, more than luck explains: {response} bends between them, so the best setting may lie inside the range rather than at an end.",
        "Las pruebas del medio salieron {amount} más bajo de lo que las pone una línea recta entre los niveles bajo y alto, más de lo que explica el azar: {response} se curva entre ellos, así que el mejor valor puede estar dentro del rango y no en un extremo.";
    plainFacStraight: "The middle trials sit about where a straight line between the low and high levels puts them, so there is no sign of a bend.",
        "Las pruebas del medio quedan más o menos donde las pone una línea recta entre los niveles bajo y alto, así que no hay señal de una curva.";
    plainFacFraction: "This design ran only a fraction of all the combinations, so some effects always moved in step with others; the effect shown for a setting may belong to the ones it moved with, which the alias table lists.",
        "Este diseño hizo solo una fracción de todas las combinaciones, así que algunos efectos siempre se movieron al mismo paso que otros; el efecto que se muestra para un valor puede ser de aquellos con los que se movió, que lista la tabla de alias.";
    plainFacNextReal: "Next: set the settings that matter at the levels that move {response} the way you want, then run a few trials there to confirm the gain before changing the process.",
        "Siguiente paso: pon los valores que importan en los niveles que mueven {response} como quieres, y haz unas pruebas ahí para confirmar la mejora antes de cambiar el proceso.";
    plainFacNextBend: "Next: since {response} bends, add trials between the low and high levels to find where it peaks or bottoms out.",
        "Siguiente paso: como {response} se curva, agrega pruebas entre los niveles bajo y alto para encontrar dónde llega a su máximo o mínimo.";
    plainFacNextNone: "Next: if you expected an effect, spread the low and high levels further apart or repeat trials so smaller effects show; another setting may matter more.",
        "Siguiente paso: si esperabas un efecto, separa más los niveles bajo y alto o repite pruebas para que se vean efectos más pequeños; puede que otro valor importe más.";
    // The details.
    detailsFacFit: "Least squares on the factors coded −1 and +1 (0 at a center point), with the terms {terms}: n = {n} runs ({corners} corner points, {centers} center points), p = {p} coefficients.",
        "Mínimos cuadrados sobre los factores codificados −1 y +1 (0 en un punto central), con los términos {terms}: n = {n} corridas ({corners} puntos de vértice, {centers} puntos centrales), p = {p} coeficientes.";
    detailsFacBotched: "{count} runs were set off their planned levels and enter as run, (x − m)/h, so the columns are no longer orthogonal: each effect is still 2b, its standard error from (XᵀX)⁻¹, and each term's sum of squares is adjusted for every other term.",
        "{count} corridas quedaron fuera de sus niveles planeados y entran como se corrieron, (x − m)/h, así que las columnas ya no son ortogonales: cada efecto sigue siendo 2b, su error estándar sale de (XᵀX)⁻¹ y la suma de cuadrados de cada término se ajusta por todos los demás.";
    detailsFacBlocks: "The {count} blocks enter as columns coded 1 at a block and −1 at the last, and their adjusted sum of squares is tested like a term's.",
        "Los {count} bloques entran como columnas codificadas 1 en un bloque y −1 en el último, y su suma de cuadrados ajustada se prueba como la de un término.";
    detailsFacCurvature: "The center points' indicator (Ct Pt) tests curvature: its coefficient {coef} is the center points' mean less what the corner points' model gives at the center, F = {f}, p = {p}.",
        "El indicador de los puntos centrales (Pt Ct) prueba la curvatura: su coeficiente {coef} es la media de los puntos centrales menos lo que da el modelo de los vértices en el centro, F = {f}, p = {p}.";
    detailsFacSummary: "S = √MSE = {s} on {df} degrees of freedom, R² = {r2}%, R²(adj) = {adj}%.",
        "S = √MCE = {s} con {df} grados de libertad, R² = {r2}%, R²(ajust.) = {adj}%.";
    detailsFacPress: "PRESS = Σ(eᵢ/(1 − hᵢ))² = {press}, so R²(pred) = {pred}%.", "PRESS = Σ(eᵢ/(1 − hᵢ))² = {press}, así que R²(pred.) = {pred}%.";
    detailsFacJudged: "Each effect is 2b, judged by t = b/SE(b) against t(1 − α/2, {df}) = {critical} at α = {alpha}; the effects plots draw the t values.",
        "Cada efecto es 2b, juzgado por t = b/EE(b) contra t(1 − α/2, {df}) = {critical} con α = {alpha}; las gráficas de efectos dibujan los valores t.";
    detailsFacLenth: "With no degrees of freedom for error, Lenth's (1989) method: s₀ = 1.5·median|effect|, PSE = 1.5·median of the |effect| below 2.5s₀ = {pse}, ME = t(1 − α/2, m/3)·PSE = {me} and SME = t(γ, m/3)·PSE = {sme}, γ = (1 + (1 − α)^(1/m))/2, for m = {m} effects at α = {alpha}.",
        "Sin grados de libertad para el error, el método de Lenth (1989): s₀ = 1.5·mediana|efecto|, PSE = 1.5·mediana de los |efecto| menores que 2.5s₀ = {pse}, ME = t(1 − α/2, m/3)·PSE = {me} y SME = t(γ, m/3)·PSE = {sme}, γ = (1 + (1 − α)^(1/m))/2, para m = {m} efectos con α = {alpha}.";
    detailsFacScores: "The normal plot sets each effect against Φ⁻¹((i − 0.5)/m) of its rank i, and the half-normal plot its absolute value against Φ⁻¹(0.5 + 0.5(i − 0.5)/m); the line is the effects of noise alone.",
        "La gráfica normal pone cada efecto contra Φ⁻¹((i − 0.5)/m) de su rango i, y la seminormal su valor absoluto contra Φ⁻¹(0.5 + 0.5(i − 0.5)/m); la línea son los efectos del puro ruido.";
    detailsFacAliases: "The alias chains list the effects of up to three factors whose column equals a fitted term's (+) or its negative (−) over every run; each fitted effect estimates the sum of its chain.",
        "Las cadenas de alias listan los efectos de hasta tres factores cuya columna es igual a la de un término ajustado (+) o a su negativo (−) en todas las corridas; cada efecto ajustado estima la suma de su cadena.";
    detailsFacAliased: "Aliased with the terms before them and left out: {terms}.", "Con alias en los términos anteriores y excluidos: {terms}.";
    detailsFacConfounded: "Confounded with the blocks (each column the same within every block) and left out: {terms}.", "Confundidos con los bloques (cada columna igual dentro de cada bloque) y excluidos: {terms}.";
    detailsFacUncoded: "The equation in uncoded units puts (x − m)/h for each numeric factor, m the midpoint and h half the distance of its levels; the blocks and the center points' indicator are left out.",
        "La ecuación en unidades sin codificar pone (x − m)/h por cada factor numérico, m el punto medio y h la mitad de la distancia de sus niveles; los bloques y el indicador de los puntos centrales quedan fuera.";
    detailsFacUnusual: "A run is flagged R for a standardized residual eᵢ/(S·√(1 − hᵢ)) beyond ±2 and X for a leverage hᵢ above min(3p/n, 0.99) = {cut}.",
        "Una corrida se marca R por un residuo estandarizado eᵢ/(S·√(1 − hᵢ)) más allá de ±2 y X por una influencia hᵢ mayor que mín(3p/n, 0.99) = {cut}.";
    detailsFacReference: "Assumes independent runs and normal errors with one spread. StatLab solves the least squares by Householder QR in double-double arithmetic. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., chapters 6 to 8; Lenth (1989), Technometrics 31, 469–473.",
        "Supone corridas independientes y errores normales con una sola dispersión. StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., capítulos 6 a 8; Lenth (1989), Technometrics 31, 469–473.";
    // Glossary.
    facEffectTerm: "Effect", "Efecto";
    glossaryFacEffect: "the change in the mean response when a factor goes from its low to its high level; for an interaction, half the difference between one factor's effects at the other's two levels.",
        "el cambio en la respuesta media cuando un factor pasa de su nivel bajo a su nivel alto; para una interacción, la mitad de la diferencia entre los efectos de un factor en los dos niveles del otro.";
    facAliasTerm: "Alias", "Alias";
    glossaryFacAlias: "two effects whose columns are the same, or opposite, in every run of a fractional design, so the design estimates them only together.",
        "dos efectos cuyas columnas son iguales, u opuestas, en todas las corridas de un diseño fraccionado, así que el diseño solo los estima juntos.";
    facLenthTerm: "Lenth's PSE", "PSE de Lenth";
    glossaryFacLenth: "a pseudo standard error of the effects of an unreplicated design, 1.5 times the median of the absolute effects after the largest are set aside, by which the effects are judged when no degrees of freedom are left for error.",
        "un pseudo error estándar de los efectos de un diseño sin réplicas, 1.5 veces la mediana de los efectos absolutos tras apartar los mayores, con el que se juzgan los efectos cuando no quedan grados de libertad para el error.";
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

/// A term's letters: "A", "AB", "ACD", or "A²" for a square (Analyze screening design).
pub fn term_label(meta: &Value, term: &[usize]) -> String {
    let letter = |f: usize| meta["factors"][f]["letter"].as_str().unwrap_or_default();
    if let [a, b] = term
        && a == b
    {
        return format!("{}²", letter(*a));
    }
    term.iter().map(|&f| letter(f)).collect()
}

/// The term of an effect or coefficient, by its place among the meta's terms.
pub fn term_of(meta: &Value, t: &Value) -> Vec<usize> {
    t.as_u64().map(|t| indices(&meta["terms"][t as usize])).unwrap_or_default()
}

/// The equations in uncoded units as readings, one for each combination of the text factors'
/// levels: "Temperature = High: Rate = 40.2 + 0.31 Pressure".
pub fn equations(meta: &Value, value: &Value) -> Vec<Value> {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = factor_names(meta);
    let factors = meta["factors"].as_array().cloned().unwrap_or_default();
    let text: Vec<usize> = (0..factors.len()).filter(|&i| factors[i]["numeric"].as_bool() != Some(true)).collect();
    if text.len() == factors.len() {
        return vec![p("facEquationsText")];
    }
    let equations = value["equations"].as_array().cloned().unwrap_or_default();
    if equations.is_empty() {
        return vec![p("facEquationsMany")];
    }
    equations
        .iter()
        .map(|equation| {
            let terms = equation["terms"].as_array().cloned().unwrap_or_default();
            let constant = terms.iter().find(|t| indices(&t["factors"]).is_empty()).and_then(|t| f(&t["coefficient"])).unwrap_or(0.0);
            let mut right = num("sig6", constant);
            for term in &terms {
                let factors_of = indices(&term["factors"]);
                let Some(b) = f(&term["coefficient"]) else { continue };
                if factors_of.is_empty() || b == 0.0 {
                    continue;
                }
                let name = factors_of.iter().map(|&i| names.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>().join("*");
                right = m(
                    if b < 0.0 { "regMinus" } else { "regPlus" },
                    &[("first", right), ("coef", num("sig6", b.abs())), ("term", json!(name))],
                );
            }
            let equation_text = m("regEquation", &[("response", response.clone()), ("right", right)]);
            let at: Vec<Value> = text
                .iter()
                .enumerate()
                .filter_map(|(place, &i)| {
                    let level = equation["levels"][place].as_i64()?;
                    let word = if level < 0 { &factors[i]["low"] } else { &factors[i]["high"] };
                    Some(m("fitLevelIs", &[("name", factors[i]["name"].clone()), ("level", word.clone())]))
                })
                .collect();
            if at.is_empty() { equation_text } else { m("fitEquationAt", &[("levels", list(at)), ("equation", equation_text)]) }
        })
        .collect()
}

/// The line of the analysis of variance of a kind.
fn anova_line<'a>(value: &'a Value, kind: &str) -> Option<&'a Value> {
    value["anova"].as_array()?.iter().find(|line| line["kind"].as_str() == Some(kind))
}

/// The terms left out: those aliased with the terms before them, and those confounded with the
/// blocks, by their letters.
fn aliased_and_confounded(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (mut aliased, mut confounded) = (Vec::new(), Vec::new());
    for a in value["aliased"].as_array().into_iter().flatten() {
        let label = json!(term_label(meta, &term_of(meta, &a["term"])));
        if a["blocks"].as_bool() == Some(true) { confounded.push(label) } else { aliased.push(label) }
    }
    (aliased, confounded)
}

/// The readings below the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let alpha_text = num("number", alpha);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let mut out = vec![p("facCodedNote")];
    out.extend(equations(meta, value));
    if let Some(p_value) = anova_line(value, "model").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "facModelShown" } else { "facModelNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone()), ("response", response.clone())],
        ));
    }
    if let Some(lenth) = value["lenth"].as_object() {
        let at = |key: &str| num("sig4", lenth.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN));
        out.push(m("facLenthReading", &[("pse", at("pse")), ("me", at("me")), ("sme", at("sme"))]));
    }
    let effects = value["effects"].as_array().cloned().unwrap_or_default();
    if value["critical"].is_number() || value["lenth"].is_object() {
        let significant: Vec<Value> = effects
            .iter()
            .filter(|e| e["significant"].as_bool() == Some(true))
            .map(|e| json!(term_label(meta, &term_of(meta, &e["term"]))))
            .collect();
        out.push(if significant.is_empty() {
            m("facSignificantNone", &[("alpha", alpha_text.clone())])
        } else {
            m("facSignificant", &[("alpha", alpha_text.clone()), ("terms", list(significant))])
        });
    }
    if let Some(p_value) = anova_line(value, "curvature").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "facCurvatureShown" } else { "facCurvatureNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone())],
        ));
    }
    if let Some(p_value) = anova_line(value, "lackOfFit").and_then(|line| f(&line["p"])) {
        out.push(m(
            if p_value < alpha { "facLackShown" } else { "facLackNone" },
            &[("p", super::p_shown(p_value)), ("alpha", alpha_text.clone())],
        ));
    }
    let (aliased, confounded) = aliased_and_confounded(meta, value);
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

/// In plain words and The details of Analyze factorial design.
pub fn factorial_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = factor_names(meta);
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let centers = value["centerPoints"].as_u64().unwrap_or(0) as usize;
    let blocks = value["blocks"].as_u64().unwrap_or(1) as usize;
    let effects = value["effects"].as_array().cloned().unwrap_or_default();
    let judged = value["critical"].is_number();
    let lenth = value["lenth"].as_object().cloned();
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let mut opening = vec![m(
        "plainFacAsk",
        &[("runs", count(n)), ("factors", list(names.iter().map(|name| json!(name)).collect())), ("response", response.clone())],
    )];
    if centers > 0 {
        opening.push(m("plainFacAskCenters", &[("count", count(centers)), ("response", response.clone())]));
    }
    let botched = value["botched"].as_u64().unwrap_or(0) as usize;
    if botched > 0 {
        opening.push(m("plainFacAskBotched", &[("count", count(botched))]));
    }
    if blocks > 1 {
        opening.push(m("plainFacAskBlocks", &[("count", count(blocks))]));
    }
    plain.push(join(opening));

    // How the effects are judged, and which are real.
    if !effects.is_empty() && (judged || lenth.is_some()) {
        let mut said = vec![m("plainFacEffectWhat", &[("response", response.clone())])];
        if let Some(lenth) = &lenth {
            let me = lenth.get("me").and_then(Value::as_f64).unwrap_or(f64::NAN);
            said.push(m("plainFacLenth", &[("me", sig(me)), ("cutoff", cutoff(alpha))]));
        } else {
            said.push(m("plainFacJudged", &[("cutoff", cutoff(alpha))]));
        }
        plain.push(join(said));
        let real: Vec<&Value> = effects.iter().filter(|e| e["significant"].as_bool() == Some(true)).collect();
        if real.is_empty() {
            plain.push(m("plainFacNoneReal", &[("response", response.clone())]));
        } else {
            let mut ordered = real.clone();
            ordered.sort_by(|a, b| f(&b["effect"]).unwrap_or(0.0).abs().total_cmp(&f(&a["effect"]).unwrap_or(0.0).abs()));
            let mut items: Vec<Value> = ordered
                .iter()
                .take(MOST_NAMED)
                .map(|e| {
                    let term = term_of(meta, &e["term"]);
                    let effect = f(&e["effect"]).unwrap_or(0.0);
                    let key = if term.len() > 1 {
                        "plainFacTogether"
                    } else if effect < 0.0 {
                        "plainFacDown"
                    } else {
                        "plainFacUp"
                    };
                    m(key, &[("name", plain_term(&names, &term)), ("amount", sig(effect.abs()))])
                })
                .collect();
            if ordered.len() > MOST_NAMED {
                items.push(m("plainFacMore", &[("count", count(ordered.len() - MOST_NAMED))]));
            }
            let mut said = vec![m("plainFacReal", &[("response", response.clone()), ("list", list(items))])];
            if real.iter().any(|e| term_of(meta, &e["term"]).len() > 1) {
                said.push(p("plainFacDepends"));
            }
            if real.len() < effects.len() {
                said.push(p("plainFacRest"));
            }
            plain.push(join(said));
        }
    }

    // How well the model fits.
    let df_error = n.saturating_sub(rank);
    match (f(&value["rSquared"]), f(&value["s"])) {
        (Some(r2), Some(s)) if df_error > 0 => {
            plain.push(m("plainFacFits", &[("rsq", num("fixed2", 100.0 * r2)), ("response", response.clone()), ("s", sig(s))]));
        }
        _ if df_error == 0 => plain.push(p("plainFacSaturated")),
        _ => {}
    }

    // The bend at the center points.
    let curvature = anova_line(value, "curvature").and_then(|line| f(&line["p"]));
    let bend =
        value["coefficients"].as_array().into_iter().flatten().find(|c| c["kind"] == "centerPoint").and_then(|c| f(&c["coefficient"]));
    let bends = curvature.is_some_and(|p_value| p_value < alpha);
    if let (Some(_), Some(coef)) = (curvature, bend) {
        plain.push(if bends {
            m(
                if coef > 0.0 { "plainFacBendsUp" } else { "plainFacBendsDown" },
                &[("amount", sig(coef.abs())), ("response", response.clone())],
            )
        } else {
            p("plainFacStraight")
        });
    }
    if value["aliases"].as_array().is_some_and(|chains| !chains.is_empty()) {
        plain.push(p("plainFacFraction"));
    }
    plain.extend(unusual_plain(value));
    let any_real = effects.iter().any(|e| e["significant"].as_bool() == Some(true));
    plain.push(if bends {
        m("plainFacNextBend", &[("response", response.clone())])
    } else if any_real {
        m("plainFacNextReal", &[("response", response.clone())])
    } else {
        p("plainFacNextNone")
    });

    // The details.
    let terms: Vec<Value> = meta["terms"].as_array().into_iter().flatten().map(|t| json!(term_label(meta, &indices(t)))).collect();
    details.push(m(
        "detailsFacFit",
        &[
            ("terms", list(terms)),
            ("n", count(n)),
            ("corners", count(value["cornerPoints"].as_u64().unwrap_or(0) as usize)),
            ("centers", count(centers)),
            ("p", count(rank)),
        ],
    ));
    if botched > 0 {
        details.push(m("detailsFacBotched", &[("count", count(botched))]));
    }
    if blocks > 1 {
        details.push(m("detailsFacBlocks", &[("count", count(blocks))]));
    }
    if let (Some(line), Some(coef)) = (anova_line(value, "curvature"), bend) {
        details.push(m(
            "detailsFacCurvature",
            &[
                ("coef", sig(coef)),
                ("f", num("fixed2", f(&line["f"]).unwrap_or(f64::NAN))),
                ("p", super::p_shown(f(&line["p"]).unwrap_or(f64::NAN))),
            ],
        ));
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
    let alpha_text = num("number", alpha);
    if let Some(critical) = f(&value["critical"]) {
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
    if value["aliases"].as_array().is_some_and(|chains| !chains.is_empty()) {
        details.push(p("detailsFacAliases"));
    }
    let (aliased, confounded) = aliased_and_confounded(meta, value);
    if !aliased.is_empty() {
        details.push(m("detailsFacAliased", &[("terms", list(aliased))]));
    }
    if !confounded.is_empty() {
        details.push(m("detailsFacConfounded", &[("terms", list(confounded))]));
    }
    if meta["factors"].as_array().is_some_and(|factors| factors.iter().any(|f| f["numeric"].as_bool() == Some(true))) {
        details.push(p("detailsFacUncoded"));
    }
    if df_error > 0 {
        let cut = (3.0 * rank as f64 / n.max(1) as f64).min(0.99);
        details.push(m("detailsFacUnusual", &[("cut", num("fixed4", cut))]));
    }
    details.push(p("detailsFacReference"));
    (plain, details)
}
