//! In plain words and The details for Analyze split-plot design (P11), with the words of its tables
//! and readings: the settings changed a whole plot at a time are judged by how much whole plots
//! scatter, and the others by how much the runs within them do.

use serde_json::{Value, json};

use super::factorial::{equations, factor_names};
use super::fit_regression::plain_term;
use super::{cutoff, join, list, m, num, p};

/// The most effects In plain words names in a list.
const MOST_NAMED: usize = 8;

words! {
    // Tables.
    splType: "Type", "Tipo";
    splHard: "Hard to change", "Difícil de cambiar";
    splEasy: "Easy to change", "Fácil de cambiar";
    splLevels: "Levels", "Niveles";
    splLevel: "Level", "Nivel";
    splWholePlot: "Whole plot", "Parcela completa";
    splWholePlots: "Whole plots", "Parcelas completas";
    splSubplots: "Subplots", "Subparcelas";
    splPlotRuns: "Runs in each whole plot", "Corridas en cada parcela completa";
    splWholeError: "Whole-plot error", "Error de parcela completa";
    splSubError: "Subplot error", "Error de subparcela";
    splCoefCaption: "Coefficients (1 at a level, −1 at the last)", "Coeficientes (1 en un nivel, −1 en el último)";
    splJudged: "Judged by", "Juzgado por";
    splSSub: "S (subplots)", "S (subparcelas)";
    splSWhole: "S (whole plots)", "S (parcelas completas)";
    splRsqWhole: "R-sq (whole plots) (%)", "R-cuad. (parcelas completas) (%)";
    splRsqSub: "R-sq (subplots) (%)", "R-cuad. (subparcelas) (%)";
    splComponentsCaption: "Variance components", "Componentes de la varianza";
    splVariance: "Variance", "Varianza";
    splShare: "% of total", "% del total";
    splDeviation: "StDev", "Desv.Est.";
    splPlotsCaption: "Whole plots", "Parcelas completas";
    splPlotTitle: "{title}: {stratum}", "{title}: {stratum}";
    splInWhole: "whole plots", "parcelas completas";
    splInSub: "subplots", "subparcelas";
    // Readings.
    splCodedNote: "The coefficients are in coded units, −1 at each factor's low level and +1 at its high; each effect is twice its coefficient.",
        "Los coeficientes están en unidades codificadas, −1 en el nivel bajo de cada factor y +1 en el alto; cada efecto es el doble de su coeficiente.";
    splLevelNote: "With a factor of more than two levels, each coefficient is how far its level stands from the mean of the levels; the last level's is minus the sum of the others.",
        "Con un factor de más de dos niveles, cada coeficiente es cuánto se aparta su nivel de la media de los niveles; el del último es menos la suma de los demás.";
    splStrataNote: "Judged by the whole-plot error: {whole}. Judged by the subplot error: {sub}.",
        "Juzgados por el error de parcela completa: {whole}. Juzgados por el error de subparcela: {sub}.";
    splSignificant: "Terms significant at α = {alpha}: {terms}.", "Términos significativos con α = {alpha}: {terms}.";
    splSignificantNone: "No term is significant at α = {alpha}.", "Ningún término es significativo con α = {alpha}.";
    splPlotsTaken: "The whole plots were worked out from the settings: runs of one block with the same levels of {hard} are one whole plot, {w} in all. If any of them was set up more than once, choose the column with the whole plots, or these tests use the wrong errors.",
        "Las parcelas completas se dedujeron de los niveles: las corridas de un bloque con los mismos niveles de {hard} son una parcela, {w} en total. Si alguna se preparó más de una vez, elige la columna con las parcelas completas, o estas pruebas usan los errores equivocados.";
    splNoWholeError: "No degrees of freedom are left for the whole-plot error, so the terms constant within the whole plots have no F test: repeat the whole plots.",
        "No quedan grados de libertad para el error de parcela completa, así que los términos constantes dentro de las parcelas no tienen prueba F: repite las parcelas completas.";
    splNoSubError: "No degrees of freedom are left for the subplot error, so the terms that change within the whole plots have no F test: repeat runs or leave out interactions.",
        "No quedan grados de libertad para el error de subparcela, así que los términos que cambian dentro de las parcelas no tienen prueba F: repite corridas o quita interacciones.";
    splLenthReading: "The {stratum} are judged by Lenth's method: PSE = {pse}, ME = {me}, SME = {sme}.",
        "Los efectos de las {stratum} se juzgan por el método de Lenth: PSE = {pse}, ME = {me}, SME = {sme}.";
    splZeroComponent: "The whole plots differ by no more than their runs' own scatter would make them, so their variance component is set to 0.",
        "Las parcelas completas difieren no más de lo que haría la propia dispersión de sus corridas, así que su componente de varianza se pone en 0.";
    splAliased: "Left out, being combinations of the terms and blocks before them: {terms}.", "Excluidos, por ser combinaciones de los términos y bloques anteriores: {terms}.";
    splUnusual: "{count} runs lie more than 2 standard deviations from the fit within their whole plot.", "{count} corridas quedan a más de 2 desviaciones estándar del ajuste dentro de su parcela.";
    splUnusualOne: "1 run lies more than 2 standard deviations from the fit within its whole plot.", "1 corrida queda a más de 2 desviaciones estándar del ajuste dentro de su parcela.";
    // In plain words.
    plainSplAsk: "Some settings are slow or costly to change, so this experiment set {hard} once for a whole group of {m} runs and then changed {easy} from run to run within the group. It ran {w} such groups, {n} runs in all, to find which settings move {response}.",
        "Algunos valores son lentos o caros de cambiar, así que este experimento puso {hard} una sola vez para todo un grupo de {m} corridas y luego cambió {easy} de corrida en corrida dentro del grupo. Hizo {w} de esos grupos, {n} corridas en total, para encontrar qué valores mueven {response}.";
    plainSplBlocks: "The groups were run in {count} rounds, such as different days or batches, and the model takes out any shift between the rounds.",
        "Los grupos se hicieron en {count} rondas, como días o lotes distintos, y el modelo quita cualquier salto entre las rondas.";
    plainSplTwo: "That calls for two yardsticks. Every time {hard} is set up again, the whole group can land a little high or a little low by luck, and all its runs move with it. So {hard} is judged by how much whole groups differ, and the rest by how much runs within one group differ. Judging everything by the runs alone would make {hard} look surer than it is.",
        "Eso pide dos varas de medir. Cada vez que se vuelve a poner {hard}, el grupo entero puede salir un poco alto o un poco bajo por azar, y todas sus corridas se mueven con él. Por eso {hard} se juzga por cuánto difieren los grupos enteros, y lo demás por cuánto difieren las corridas dentro de un grupo. Juzgar todo solo por las corridas haría que {hard} pareciera más seguro de lo que es.";
    plainSplTaken: "One thing to check first: no column says which group each run belongs to, so runs with the same settings of {hard} in the same round were taken as one group. If {hard} was set up more than once with the same settings, the groups are wrong and so is what follows; run this again with the column of groups.",
        "Algo por comprobar primero: ninguna columna dice a qué grupo pertenece cada corrida, así que las corridas con los mismos valores de {hard} en la misma ronda se tomaron como un solo grupo. Si {hard} se preparó más de una vez con los mismos valores, los grupos están mal, y también lo que sigue; vuelve a correr esto con la columna de los grupos.";
    plainSplJudged: "A change counts as real when luck alone would give one that large less often than the cutoff of {cutoff}.",
        "Un cambio cuenta como real cuando el azar solo daría uno así de grande con menos frecuencia que el umbral de {cutoff}.";
    plainSplWholeReal: "Among the settings changed a whole group at a time, the data give good reason to conclude that these change {response}: {list}.",
        "Entre los valores que se cambiaron un grupo entero a la vez, los datos dan buenas razones para concluir que estos cambian {response}: {list}.";
    plainSplSubReal: "Among what changed from run to run, the data give good reason to conclude that these change {response}: {list}.",
        "Entre lo que cambió de corrida en corrida, los datos dan buenas razones para concluir que estos cambian {response}: {list}.";
    plainSplWholeNone: "For {list}, the difference between the groups is no larger than luck among {w} groups could give, though that is not proof that it does nothing.",
        "Para {list}, la diferencia entre los grupos no es mayor de lo que el azar podría dar entre {w} grupos, aunque eso no prueba que no haga nada.";
    plainSplSubNone: "Nothing that changed from run to run moves {response} by more than luck alone could explain, though that is not proof that none does.",
        "Nada de lo que cambió de corrida en corrida mueve {response} más de lo que el puro azar podría explicar, aunque eso no prueba que nada lo haga.";
    plainSplWholeUnknown: "There were too few groups to tell how much whole groups differ by luck, so the experiment cannot say whether {hard} matters.",
        "Hubo muy pocos grupos para saber cuánto difieren los grupos enteros por azar, así que el experimento no puede decir si {hard} importa.";
    plainSplSubUnknown: "There were too few runs in the groups to tell how much runs differ by luck, so the experiment cannot say which of the other settings matter.",
        "Hubo muy pocas corridas en los grupos para saber cuánto difieren las corridas por azar, así que el experimento no puede decir cuáles de los demás valores importan.";
    plainSplLevelsChange: "{name}, whose levels average from {low} to {high}", "{name}, cuyos niveles promedian de {low} a {high}";
    plainSplWorksWith: "{name}, whose joint settings move it", "{name}, cuyos valores en conjunto la mueven";
    plainSplBoth: "Apart from the settings, a whole group lands a typical distance of {whole} above or below what its settings give, and a run lands a typical distance of {sub} from the rest of its group.",
        "Aparte de los valores, un grupo entero queda a una distancia típica de {whole} por encima o por debajo de lo que dan sus valores, y una corrida queda a una distancia típica de {sub} del resto de su grupo.";
    plainSplSame: "Apart from the settings, whole groups differ no more than their runs' own scatter, a typical distance of {sub}, would make them, so setting up again brings no clear shift of its own.",
        "Aparte de los valores, los grupos enteros difieren no más de lo que haría la propia dispersión de sus corridas, una distancia típica de {sub}, así que volver a preparar no trae un salto claro propio.";
    plainSplUnusual: "Look again at {rows}, far from the other runs of the same group, and check for a slip in the setting or the reading.",
        "Vuelve a mirar {rows}, lejos de las demás corridas del mismo grupo, y revisa si hubo un descuido en el valor o en la lectura.";
    plainSplNextGroups: "Next: what the experiment can say about {hard} comes from the number of groups, not the number of runs. To see a smaller change, set up more groups, even with fewer runs in each.",
        "Siguiente paso: lo que el experimento puede decir de {hard} sale del número de grupos, no del número de corridas. Para ver un cambio más pequeño, prepara más grupos, aunque cada uno tenga menos corridas.";
    // The details.
    detailsSplModel: "Model: response = constant + terms ({terms}) + whole-plot error (variance σ²_WP) + subplot error (variance σ²), by the exact analysis of variance of a balanced design: N = {n} runs in W = {w} whole plots of m = {m}.",
        "Modelo: respuesta = constante + términos ({terms}) + error de parcela completa (varianza σ²_PC) + error de subparcela (varianza σ²), por el análisis de varianza exacto de un diseño balanceado: N = {n} corridas en W = {w} parcelas completas de m = {m}.";
    detailsSplBlocks: "The {count} blocks enter as columns coded 1 at a block and −1 at the last, and are tested by the whole-plot error.",
        "Los {count} bloques entran como columnas codificadas 1 en un bloque y −1 en el último, y se prueban con el error de parcela completa.";
    detailsSplWhole: "Terms whose columns are constant within every whole plot ({terms}) are tested by F = MS/MS_WP, with E(MS_WP) = σ² + m·σ²_WP: MS_WP = {ms} on {df} degrees of freedom.",
        "Los términos cuyas columnas son constantes dentro de cada parcela completa ({terms}) se prueban con F = CM/CM_PC, con E(CM_PC) = σ² + m·σ²_PC: CM_PC = {ms} con {df} grados de libertad.";
    detailsSplSub: "Terms whose columns add up to 0 within every whole plot ({terms}) are tested by F = MS/MS_SP, with E(MS_SP) = σ²: MS_SP = {ms} on {df} degrees of freedom.",
        "Los términos cuyas columnas suman 0 dentro de cada parcela completa ({terms}) se prueban con F = CM/CM_SP, con E(CM_SP) = σ²: CM_SP = {ms} con {df} grados de libertad.";
    detailsSplComponents: "Variance components: σ̂² = MS_SP = {sub} and σ̂²_WP = (MS_WP − MS_SP)/m = {whole}, so S (subplots) = {s} and S (whole plots) = {sw}.",
        "Componentes de varianza: σ̂² = CM_SP = {sub} y σ̂²_PC = (CM_PC − CM_SP)/m = {whole}, así que S (subparcelas) = {s} y S (parcelas completas) = {sw}.";
    detailsSplNegative: "The estimate below 0 is taken as 0; the F tests keep MS_WP as it is.", "La estimación menor que 0 se toma como 0; las pruebas F conservan CM_PC tal como sale.";
    detailsSplPooled: "Taking every run as set up anew would pool both errors into one mean square, {pooled} on {df} degrees of freedom, and give {term} an F of {wrong} instead of {right}.",
        "Tomar cada corrida como preparada de nuevo juntaría los dos errores en un solo cuadrado medio, {pooled} con {df} grados de libertad, y daría a {term} una F de {wrong} en vez de {right}.";
    detailsSplR2: "R² = {r2}%; R² (whole plots) = 1 − SS_WP/(the sum of squares between the whole plots, less the blocks') = {rw}%, and R² (subplots) = 1 − SS_SP/(the sum of squares within them) = {rs}%.",
        "R² = {r2}%; R² (parcelas completas) = 1 − SC_PC/(la suma de cuadrados entre las parcelas, menos la de los bloques) = {rw}%, y R² (subparcelas) = 1 − SC_SP/(la suma de cuadrados dentro de ellas) = {rs}%.";
    detailsSplReplicates: "The blocks' interactions with the terms that change within the whole plots are pooled into the subplot error, as common quality software does; some texts (Montgomery, section 14.4) test them apart.",
        "Las interacciones de los bloques con los términos que cambian dentro de las parcelas se juntan en el error de subparcela, como hace el software de calidad habitual; algunos textos (Montgomery, sección 14.4) las prueban aparte.";
    detailsSplLenth: "With no degrees of freedom for the {stratum}' error, Lenth's (1989) method on their {m} effects: PSE = {pse}, ME = {me} and SME = {sme} at α = {alpha}.",
        "Sin grados de libertad para el error de las {stratum}, el método de Lenth (1989) sobre sus {m} efectos: PSE = {pse}, ME = {me} y SME = {sme} con α = {alpha}.";
    detailsSplResiduals: "The residuals are the subplots', each run less its fit and its whole plot's own residual, standardized by √(MS_SP·(1 − 1/m − hᵢ)); a whole plot's is standardized by √(MS_WP·(1 − h)/m). A run is listed beyond ±2.",
        "Los residuos son los de las subparcelas, cada corrida menos su ajuste y el residuo propio de su parcela, estandarizados por √(CM_SP·(1 − 1/m − hᵢ)); el de una parcela completa, por √(CM_PC·(1 − h)/m). Una corrida se lista más allá de ±2.";
    detailsSplReference: "Assumes independent whole plots and independent runs within them, with normal errors of one spread each. The exact tests need whole plots of one size, balanced within; other designs need a mixed model by restricted maximum likelihood. Reference: Montgomery, Design and Analysis of Experiments, 8th ed., section 14.4.",
        "Supone parcelas completas independientes y corridas independientes dentro de ellas, con errores normales de una sola dispersión cada uno. Las pruebas exactas necesitan parcelas de un mismo tamaño, balanceadas por dentro; otros diseños necesitan un modelo mixto por máxima verosimilitud restringida. Referencia: Montgomery, Design and Analysis of Experiments, 8.ª ed., sección 14.4.";
    // Glossary.
    splWholeTerm: "Whole plot and subplot", "Parcela completa y subparcela";
    glossarySplWhole: "a whole plot is a group of runs made at one setting of the factors that are hard to change; a subplot is one run within it. The names come from field trials, where a plot of land got one irrigation and its strips different seeds.",
        "una parcela completa es un grupo de corridas hechas con un solo ajuste de los factores difíciles de cambiar; una subparcela es una corrida dentro de ella. Los nombres vienen de los ensayos de campo, donde una parcela de tierra recibía un riego y sus franjas semillas distintas.";
    splErrorTerm: "Whole-plot and subplot error", "Error de parcela completa y de subparcela";
    glossarySplError: "the whole-plot error is how much whole plots at the same settings differ, and judges the factors that are hard to change; the subplot error is how much runs within a whole plot differ beyond their settings, and judges the rest.",
        "el error de parcela completa es cuánto difieren las parcelas con los mismos ajustes, y juzga los factores difíciles de cambiar; el error de subparcela es cuánto difieren las corridas dentro de una parcela más allá de sus ajustes, y juzga los demás.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn term_of(meta: &Value, t: &Value) -> Vec<usize> {
    let term = t.as_u64().map(|t| &meta["terms"][t as usize]);
    term.and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// A term by its factors' names: "Temperature*Voltage".
pub fn term_name(meta: &Value, t: &Value) -> String {
    let names = factor_names(meta);
    term_of(meta, t).iter().filter_map(|&f| names.get(f).cloned()).collect::<Vec<_>>().join("*")
}

/// A term's column by its factors' names and levels: "Method (B)*Speed (High)".
pub fn level_name(meta: &Value, t: &Value, levels: &Value) -> String {
    let names = factor_names(meta);
    term_of(meta, t)
        .iter()
        .enumerate()
        .filter_map(|(i, &f)| {
            let count = meta["factors"][f]["levels"].as_array()?.len();
            let level = levels[i].as_u64()? as usize;
            // A factor of two levels is coded +1 at the second.
            let at = if count == 2 { 1 } else { level };
            Some(format!("{} ({})", names.get(f)?, meta["factors"][f]["levels"][at].as_str()?))
        })
        .collect::<Vec<_>>()
        .join("*")
}

/// The analysis of variance's lines of a kind.
fn lines<'a>(value: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    value["anova"].as_array().into_iter().flatten().filter(move |line| line["kind"].as_str() == Some(kind))
}

/// The terms of a stratum in the model, by name.
fn stratum_terms(meta: &Value, value: &Value, whole: bool) -> Vec<Value> {
    lines(value, "term").filter(|line| line["whole"].as_bool() == Some(whole)).map(|line| json!(term_name(meta, &line["term"]))).collect()
}

/// Whether Lenth's method judged a stratum, and what it marked.
fn stratum(value: &Value, whole: bool) -> Option<&Value> {
    value["strata"].as_array()?.iter().find(|s| s["whole"].as_bool() == Some(whole))
}

/// The terms that stand out in a stratum, or nothing when it has no error to judge them by.
fn standing_out(value: &Value, whole: bool, alpha: f64) -> Option<Vec<Value>> {
    let own: Vec<&Value> = lines(value, "term").filter(|line| line["whole"].as_bool() == Some(whole)).collect();
    if own.iter().any(|line| line["p"].is_number()) {
        return Some(own.iter().filter(|line| f(&line["p"]).is_some_and(|p| p < alpha)).map(|line| line["term"].clone()).collect());
    }
    let judged = stratum(value, whole).filter(|s| s["lenth"].is_object())?;
    Some(judged["effects"].as_array()?.iter().filter(|e| e["significant"].as_bool() == Some(true)).map(|e| e["term"].clone()).collect())
}

/// The names of the factors that are hard to change.
fn hard_names(meta: &Value) -> Vec<Value> {
    let factors = meta["factors"].as_array().into_iter().flatten();
    factors.filter(|f| f["hard"].as_bool() == Some(true)).map(|f| json!(f["name"].as_str().unwrap_or_default())).collect()
}

/// The readings below the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let alpha_text = num("number", alpha);
    let two = meta["factors"].as_array().is_some_and(|fs| fs.iter().all(|f| f["levels"].as_array().map_or(0, Vec::len) == 2));
    let mut out = vec![p(if two { "splCodedNote" } else { "splLevelNote" })];
    if two {
        out.extend(equations(meta, value));
    }
    if meta["plotsFromSettings"].as_bool() == Some(true) {
        let hard = list(hard_names(meta));
        out.push(m("splPlotsTaken", &[("hard", hard), ("w", num("count", value["wholePlots"].as_f64().unwrap_or(f64::NAN)))]));
    }
    let (whole, sub) = (stratum_terms(meta, value, true), stratum_terms(meta, value, false));
    if !whole.is_empty() && !sub.is_empty() {
        out.push(m("splStrataNote", &[("whole", list(whole.clone())), ("sub", list(sub.clone()))]));
    }
    let found = [standing_out(value, true, alpha), standing_out(value, false, alpha)];
    if found.iter().any(Option::is_some) {
        let terms: Vec<Value> = found.iter().flatten().flatten().map(|t| json!(term_name(meta, t))).collect();
        out.push(if terms.is_empty() {
            m("splSignificantNone", &[("alpha", alpha_text.clone())])
        } else {
            m("splSignificant", &[("alpha", alpha_text.clone()), ("terms", list(terms))])
        });
    }
    let df = |kind: &str| lines(value, kind).next().and_then(|line| f(&line["df"])).unwrap_or(0.0);
    if df("wholePlotError") == 0.0 && !whole.is_empty() {
        out.push(p("splNoWholeError"));
    }
    if df("subplotError") == 0.0 && !sub.is_empty() {
        out.push(p("splNoSubError"));
    }
    for whole in [true, false] {
        if let Some(lenth) = stratum(value, whole).and_then(|s| s["lenth"].as_object()) {
            let at = |key: &str| num("sig4", lenth.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN));
            let name = p(if whole { "splInWhole" } else { "splInSub" });
            out.push(m("splLenthReading", &[("stratum", name), ("pse", at("pse")), ("me", at("me")), ("sme", at("sme"))]));
        }
    }
    if f(&value["varianceWholeRaw"]).is_some_and(|v| v < 0.0) {
        out.push(p("splZeroComponent"));
    }
    let aliased: Vec<Value> = value["aliased"].as_array().into_iter().flatten().map(|t| json!(term_name(meta, t))).collect();
    if !aliased.is_empty() {
        out.push(m("splAliased", &[("terms", list(aliased))]));
    }
    match value["unusual"].as_array().map_or(0, Vec::len) {
        0 => {}
        1 => out.push(p("splUnusualOne")),
        many => out.push(m("splUnusual", &[("count", num("count", many as f64))])),
    }
    out
}

/// A term that stands out, as In plain words lists it, with how far it moves the response.
fn change(meta: &Value, value: &Value, names: &[String], t: &Value) -> Value {
    let term = term_of(meta, t);
    let sig = |x: f64| num("sig6", x);
    let effect = value["coefficients"].as_array().into_iter().flatten().find(|c| c["term"] == *t).and_then(|c| f(&c["effect"]));
    let name = plain_term(names, &term);
    if let Some(effect) = effect {
        let key = match (term.len(), effect < 0.0) {
            (1, true) => "plainFacDown",
            (1, false) => "plainFacUp",
            _ => "plainFacTogether",
        };
        return m(key, &[("name", name), ("amount", sig(effect.abs()))]);
    }
    if let [own] = term.as_slice() {
        let means: Vec<f64> = value["means"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|mean| mean["factor"].as_u64() == Some(*own as u64))
            .filter_map(|mean| f(&mean["mean"]))
            .collect();
        let (low, high) = means.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &v| (low.min(v), high.max(v)));
        return m("plainSplLevelsChange", &[("name", name), ("low", sig(low)), ("high", sig(high))]);
    }
    m("plainSplWorksWith", &[("name", name)])
}

/// In plain words and The details of Analyze split-plot design.
pub fn split_plot_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = factor_names(meta);
    let alpha = f(&meta["alpha"]).unwrap_or(0.05);
    let count = |key: &str| num("count", value[key].as_f64().unwrap_or(f64::NAN));
    let sig = |x: Option<f64>| num("sig6", x.unwrap_or(f64::NAN));
    let is_hard = |i: usize| meta["factors"][i]["hard"].as_bool() == Some(true);
    let named = |hard: bool| list((0..names.len()).filter(|&i| is_hard(i) == hard).map(|i| json!(names[i])).collect());
    let blocks = value["blocks"].as_u64().unwrap_or(1);
    let (whole, sub) = (stratum_terms(meta, value, true), stratum_terms(meta, value, false));
    let (found_whole, found_sub) = (standing_out(value, true, alpha), standing_out(value, false, alpha));
    let (s, s_whole) = (f(&value["s"]), f(&value["sWhole"]));
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question, and why it takes two yardsticks.
    let mut opening = vec![m(
        "plainSplAsk",
        &[
            ("hard", named(true)),
            ("easy", named(false)),
            ("m", count("plotRuns")),
            ("w", count("wholePlots")),
            ("n", count("n")),
            ("response", response.clone()),
        ],
    )];
    if blocks > 1 {
        opening.push(m("plainSplBlocks", &[("count", count("blocks"))]));
    }
    plain.push(join(opening));
    plain.push(m("plainSplTwo", &[("hard", named(true))]));
    if meta["plotsFromSettings"].as_bool() == Some(true) {
        plain.push(m("plainSplTaken", &[("hard", named(true))]));
    }

    // What stands out, by each yardstick.
    let mut said = vec![m("plainSplJudged", &[("cutoff", cutoff(alpha))])];
    let listed = |terms: &[Value]| {
        let mut items: Vec<Value> = terms.iter().take(MOST_NAMED).map(|t| change(meta, value, &names, t)).collect();
        if terms.len() > MOST_NAMED {
            items.push(m("plainFacMore", &[("count", num("count", (terms.len() - MOST_NAMED) as f64))]));
        }
        list(items)
    };
    if !whole.is_empty() {
        let quiet: Vec<Value> = lines(value, "term")
            .filter(|line| line["whole"].as_bool() == Some(true))
            .filter(|line| found_whole.as_ref().is_some_and(|found| !found.contains(&line["term"])))
            .map(|line| plain_term(&names, &term_of(meta, &line["term"])))
            .collect();
        match &found_whole {
            None => said.push(m("plainSplWholeUnknown", &[("hard", named(true))])),
            Some(found) => {
                if !found.is_empty() {
                    said.push(m("plainSplWholeReal", &[("response", response.clone()), ("list", listed(found))]));
                }
                if !quiet.is_empty() {
                    said.push(m("plainSplWholeNone", &[("list", list(quiet)), ("w", count("wholePlots"))]));
                }
            }
        }
    }
    if !sub.is_empty() {
        said.push(match &found_sub {
            None => p("plainSplSubUnknown"),
            Some(found) if found.is_empty() => m("plainSplSubNone", &[("response", response.clone())]),
            Some(found) => m("plainSplSubReal", &[("response", response.clone()), ("list", listed(found))]),
        });
        if found_sub.as_ref().is_some_and(|found| !found.is_empty() && found.len() < sub.len()) {
            said.push(p("plainFacRest"));
        }
    }
    let real: Vec<&Value> = found_whole.iter().flatten().chain(found_sub.iter().flatten()).collect();
    if real.iter().any(|t| term_of(meta, t).len() > 1) {
        said.push(p("plainFacDepends"));
    }
    plain.push(join(said));

    // The two scatters.
    if let (Some(s), Some(s_whole)) = (s, s_whole) {
        plain.push(if s_whole > 0.0 {
            m("plainSplBoth", &[("whole", sig(Some(s_whole))), ("sub", sig(Some(s)))])
        } else {
            m("plainSplSame", &[("sub", sig(Some(s)))])
        });
    }
    let odd: Vec<Value> = value["unusual"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MOST_NAMED)
        .map(|u| num("count", f(&u["row"]).unwrap_or(f64::NAN)))
        .collect();
    if let Some(first) = odd.first() {
        let rows = if odd.len() == 1 { m("plainRegRow", &[("row", first.clone())]) } else { m("plainRegRows", &[("rows", list(odd))]) };
        plain.push(m("plainSplUnusual", &[("rows", rows)]));
    }
    // What to do next.
    let mut next = vec![if real.is_empty() { p("plainFacNextNone") } else { m("plainFacNextReal", &[("response", response.clone())]) }];
    if found_whole.as_ref().is_none_or(Vec::is_empty) {
        next.push(m("plainSplNextGroups", &[("hard", named(true))]));
    }
    plain.extend(next);

    // The details.
    let terms: Vec<Value> = whole.iter().chain(&sub).cloned().collect();
    details.push(m("detailsSplModel", &[("terms", list(terms)), ("n", count("n")), ("w", count("wholePlots")), ("m", count("plotRuns"))]));
    let error = |kind: &str| lines(value, kind).next().map(|line| (f(&line["df"]).unwrap_or(0.0), f(&line["ss"]), f(&line["ms"])));
    let (whole_error, sub_error) = (error("wholePlotError"), error("subplotError"));
    for (key, terms, error) in [("detailsSplWhole", &whole, whole_error), ("detailsSplSub", &sub, sub_error)] {
        if let (false, Some((df, _, Some(ms)))) = (terms.is_empty(), error) {
            details.push(m(key, &[("terms", list(terms.clone())), ("ms", sig(Some(ms))), ("df", num("count", df))]));
        }
    }
    if let (Some(raw), Some(sub), Some(s), Some(s_whole)) = (f(&value["varianceWholeRaw"]), f(&value["variance"]), s, s_whole) {
        let mut said = vec![m(
            "detailsSplComponents",
            &[("sub", sig(Some(sub))), ("whole", sig(Some(raw))), ("s", sig(Some(s))), ("sw", sig(Some(s_whole)))],
        )];
        if raw < 0.0 {
            said.push(p("detailsSplNegative"));
        }
        details.push(join(said));
    }
    // What a completely randomized analysis would have made of the first whole-plot term.
    if let (Some((df_whole, Some(ss_whole), Some(_))), Some((df_sub, Some(ss_sub), Some(_)))) = (whole_error, sub_error)
        && let Some(line) = lines(value, "term").find(|line| line["whole"].as_bool() == Some(true))
        && let (Some(ms), Some(right)) = (f(&line["ms"]), f(&line["f"]))
        && ss_whole + ss_sub > 0.0
    {
        let df = df_whole + df_sub;
        let pooled = (ss_whole + ss_sub) / df;
        details.push(m(
            "detailsSplPooled",
            &[
                ("pooled", sig(Some(pooled))),
                ("df", num("count", df)),
                ("term", json!(term_name(meta, &line["term"]))),
                ("wrong", num("fixed2", ms / pooled)),
                ("right", num("fixed2", right)),
            ],
        ));
    }
    if let (Some(r2), Some(rw), Some(rs)) = (f(&value["rSquared"]), f(&value["rSquaredWhole"]), f(&value["rSquaredSub"])) {
        let pct = |r: f64| num("fixed2", 100.0 * r);
        details.push(m("detailsSplR2", &[("r2", pct(r2)), ("rw", pct(rw)), ("rs", pct(rs))]));
    }
    if blocks > 1 {
        details.push(m("detailsSplBlocks", &[("count", count("blocks"))]));
        details.push(p("detailsSplReplicates"));
    }
    for whole in [true, false] {
        let Some(own) = stratum(value, whole) else { continue };
        let Some(lenth) = own["lenth"].as_object() else { continue };
        let at = |key: &str| num("sig4", lenth.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN));
        details.push(m(
            "detailsSplLenth",
            &[
                ("stratum", p(if whole { "splInWhole" } else { "splInSub" })),
                ("m", num("count", own["effects"].as_array().map_or(0, Vec::len) as f64)),
                ("pse", at("pse")),
                ("me", at("me")),
                ("sme", at("sme")),
                ("alpha", num("number", alpha)),
            ],
        ));
    }
    if value["strata"].as_array().is_some_and(|strata| strata.iter().any(|s| s["effects"].as_array().is_some_and(|e| e.len() >= 3))) {
        details.push(p("detailsFacScores"));
    }
    if value["equations"].as_array().is_some_and(|e| !e.is_empty())
        && meta["factors"].as_array().is_some_and(|fs| fs.iter().any(|f| f["numeric"].as_bool() == Some(true)))
    {
        details.push(p("detailsFacUncoded"));
    }
    details.push(p("detailsSplResiduals"));
    details.push(p("detailsSplReference"));
    (plain, details)
}
