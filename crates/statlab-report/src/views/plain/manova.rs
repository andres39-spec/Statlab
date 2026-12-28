//! In plain words and The details for MANOVA (P11), with the words of its tables, plots and
//! readings.

use serde_json::{Value, json};

use super::fit_regression::{ALPHA, plain_term};
use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value};
use crate::scripts::fit_regression::{predictor_names, term_name};

/// The most pairs of levels In plain words names.
const MOST_PAIRS: usize = 6;

words! {
    // Tables and plots.
    manFactors: "Factors", "Factores";
    manFactor: "Factor", "Factor";
    manLevels: "Levels", "Niveles";
    manValues: "Values", "Valores";
    manResponse: "Response", "Respuesta";
    manTestsCaption: "MANOVA tests for {term} (s = {s}, m = {m}, n = {n})", "Pruebas MANOVA para {term} (s = {s}, m = {m}, n = {n})";
    manCriterion: "Criterion", "Criterio";
    manStatistic: "Test statistic", "Estadístico de prueba";
    manF: "F", "F";
    manDf1: "DF num", "GL num.";
    manDf2: "DF denom", "GL den.";
    manDf: "DF", "GL";
    manP: "P", "P";
    manFNote: "F is", "F es";
    manWilks: "Wilks' Λ", "Λ de Wilks";
    manHotelling: "Lawley-Hotelling trace", "Traza de Lawley-Hotelling";
    manPillai: "Pillai's trace", "Traza de Pillai";
    manRoy: "Roy's largest root", "Raíz mayor de Roy";
    manExact: "exact", "exacta";
    manApproximate: "approximate", "aproximada";
    manBound: "an upper bound", "una cota superior";
    manRootsCaption: "Eigenvalues of E⁻¹H for {term}", "Valores propios de E⁻¹H para {term}";
    manRoot: "Root", "Raíz";
    manEigenvalue: "Eigenvalue", "Valor propio";
    manProportion: "Proportion", "Proporción";
    manCumulative: "Cumulative", "Acumulada";
    manVectorsCaption: "Eigenvectors for {term}: the combinations of the responses that set its levels apart", "Vectores propios de {term}: las combinaciones de las respuestas que separan sus niveles";
    manCoefficient: "Root {k}", "Raíz {k}";
    manStandardized: "Root {k}, standardized", "Raíz {k}, estandarizado";
    manStandardizedWord: "Standardized coefficient", "Coeficiente estandarizado";
    manErrorRow: "Error", "Error";
    manTotalRow: "Total", "Total";
    manAnovaCaption: "Analysis of variance for {response} alone", "Análisis de varianza de {response} por separado";
    manSource: "Source", "Fuente";
    manSs: "Adj SS", "SC ajust.";
    manMs: "Adj MS", "MC ajust.";
    manSummaryCaption: "Each response's model", "El modelo de cada respuesta";
    manS: "S", "S";
    manRsq: "R-sq (%)", "R-cuad. (%)";
    manRsqAdj: "R-sq(adj) (%)", "R-cuad.(ajust.) (%)";
    manRows: "N", "N";
    manMeansCaption: "Fitted means for {term}", "Medias ajustadas para {term}";
    manPairsCaption: "Levels of {factor} compared on every response at once (F on {df1} and {df2} degrees of freedom)", "Niveles de {factor} comparados en todas las respuestas a la vez (F con {df1} y {df2} grados de libertad)";
    manLevelsPair: "Levels", "Niveles";
    manPair: "{a} − {b}", "{a} − {b}";
    manT2: "Hotelling's T²", "T² de Hotelling";
    manAdjusted: "Adjusted P (Bonferroni)", "P ajustado (Bonferroni)";
    manErrorMatrix: "E: sums of squares and cross products of the error ({df} degrees of freedom)", "E: sumas de cuadrados y productos cruzados del error ({df} grados de libertad)";
    manHypothesisMatrix: "H: adjusted sums of squares and cross products of {term} ({df} degrees of freedom)", "H: sumas de cuadrados y productos cruzados ajustadas de {term} ({df} grados de libertad)";
    manPartial: "Partial correlations of the error", "Correlaciones parciales del error";
    manPlotTitle: "Fitted means of {response}", "Medias ajustadas de {response}";
    manPlotAxis: "Mean of {response}", "Media de {response}";
    manLevelAxis: "Level", "Nivel";
    // Glossary.
    glossaryManWilks: "det(E)/det(E + H), the share of the responses' joint (generalized) variance that the term leaves unexplained: near 1 when its levels' means are alike, near 0 when they are far apart.", "det(E)/det(E + H), la parte de la varianza conjunta (generalizada) de las respuestas que el término deja sin explicar: cerca de 1 cuando las medias de sus niveles se parecen, cerca de 0 cuando están lejos.";
    glossaryManHotelling: "the sum of the eigenvalues of E⁻¹H: how far apart the levels are, added over every combination of the responses.", "la suma de los valores propios de E⁻¹H: qué tan separados están los niveles, sumado sobre todas las combinaciones de las respuestas.";
    glossaryManPillai: "the sum of λ/(1 + λ) over the eigenvalues, the share of each combination's variation that the term explains; the least disturbed by unequal spreads.", "la suma de λ/(1 + λ) sobre los valores propios, la parte de la variación de cada combinación que explica el término; la que menos se altera con dispersiones desiguales.";
    glossaryManRoy: "the largest eigenvalue alone: how far apart the levels are along the one combination that separates them most.", "solo el valor propio mayor: qué tan separados están los niveles en la única combinación que más los separa.";
    glossaryManEigenvalue: "the variation between the levels over the variation within them, for one combination of the responses.", "la variación entre los niveles sobre la variación dentro de ellos, para una combinación de las respuestas.";
    glossaryManStandardized: "a coefficient times its response's standard deviation within the settings, so that responses in different units can be compared.", "un coeficiente por la desviación estándar de su respuesta dentro de las condiciones, para poder comparar respuestas en unidades distintas.";
    // Readings.
    manReadYes: "{term}: Wilks' Λ = {value}, F = {f} on {df1} and {df2} degrees of freedom, p = {p}: the means of the responses, taken together, differ between its levels at α = {alpha}.", "{term}: Λ de Wilks = {value}, F = {f} con {df1} y {df2} grados de libertad, p = {p}: las medias de las respuestas, tomadas en conjunto, difieren entre sus niveles con α = {alpha}.";
    manReadNo: "{term}: Wilks' Λ = {value}, F = {f} on {df1} and {df2} degrees of freedom, p = {p}: no evidence at α = {alpha} that the means of the responses, taken together, differ between its levels.", "{term}: Λ de Wilks = {value}, F = {f} con {df1} y {df2} grados de libertad, p = {p}: no hay evidencia con α = {alpha} de que las medias de las respuestas, tomadas en conjunto, difieran entre sus niveles.";
    manReadSplit: "{term}: the tests disagree at α = {alpha} (Lawley-Hotelling p = {hotelling}, Pillai p = {pillai}), so the result sits near the decision line; Pillai's trace is the safer one when the spreads or the group sizes are unequal.", "{term}: las pruebas no coinciden con α = {alpha} (Lawley-Hotelling p = {hotelling}, Pillai p = {pillai}), así que el resultado queda cerca de la línea de decisión; la traza de Pillai es la más segura cuando las dispersiones o los tamaños de los grupos son desiguales.";
    manReadAliased: "{term} cannot be estimated from these data: its columns are combinations of the terms before it.", "{term} no se puede estimar con estos datos: sus columnas son combinaciones de los términos anteriores.";
    manReadRoot: "{term}: the first combination of the responses carries {share}% of the separation between its levels.", "{term}: la primera combinación de las respuestas lleva el {share}% de la separación entre sus niveles.";
    manReadPairs: "{factor}: with Bonferroni's adjustment, {list} differ on the responses taken together at α = {alpha}.", "{factor}: con el ajuste de Bonferroni, {list} difieren en el conjunto de las respuestas con α = {alpha}.";
    manReadPairsAll: "{factor}: with Bonferroni's adjustment, every level differs from every other on the responses taken together at α = {alpha}.", "{factor}: con el ajuste de Bonferroni, cada nivel difiere de todos los demás en el conjunto de las respuestas con α = {alpha}.";
    manReadPairsNone: "{factor}: with Bonferroni's adjustment, no pair of levels differs on the responses taken together at α = {alpha}.", "{factor}: con el ajuste de Bonferroni, ningún par de niveles difiere en el conjunto de las respuestas con α = {alpha}.";
    manReadPair: "{a} and {b}", "{a} y {b}";
    manPairThen: "{a}, {b}", "{a}, {b}";
    manPairLast: "{a}, and {b}", "{a}, y {b}";
    manReadLeftOut: "{count} rows with a missing value were left out.", "Se dejaron fuera {count} filas con algún valor faltante.";
    manReadLeftOutOne: "One row with a missing value was left out.", "Se dejó fuera una fila con algún valor faltante.";

    // In plain words.
    plainManAsk: "You asked whether {responses}, taken together, change with {terms}, from {n} rows where every one of them was recorded.", "Preguntaste si {responses}, tomados en conjunto, cambian con {terms}, a partir de {n} filas donde se registraron todos.";
    plainManWhy: "Looking at several results at once is like judging a dish by taste and texture together: two dishes can be alike in each and still differ in the balance between them. It is also one question instead of several, so luck gets fewer chances to fool you.", "Mirar varios resultados a la vez es como juzgar un platillo por el sabor y la textura juntos: dos platillos pueden parecerse en cada cosa y aun así diferir en el equilibrio entre ambas. También es una sola pregunta en vez de varias, así que el azar tiene menos oportunidades de engañarte.";
    plainManYes: "{term}: yes. If it made no difference to any of the results, the chance of levels this far apart from luck alone (the p-value) would be {p}: luck would give it {chance}. That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that it does make a difference.", "{term}: sí. Si no cambiara ninguno de los resultados, la probabilidad de ver niveles así de separados solo por azar (el valor p) sería {p}: el azar lo daría {chance}. Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que sí hace diferencia.";
    plainManNo: "{term}: no clear sign. If it made no difference to any of the results, the chance of levels this far apart from luck alone (the p-value) would be {p}: luck would give it {chance}. That is not rarer than the usual cutoff of {cutoff}, though that is not proof that it makes no difference.", "{term}: no hay señal clara. Si no cambiara ninguno de los resultados, la probabilidad de ver niveles así de separados solo por azar (el valor p) sería {p}: el azar lo daría {chance}. Eso no es más raro que el umbral usual de {cutoff}, aunque eso no prueba que no haga diferencia.";
    plainManAloneAll: "It shows in each of them on its own too.", "También se nota en cada uno por separado.";
    plainManAloneSome: "Looked at one by one, it shows in {list}, and luck could explain the rest.", "Vistos uno por uno, se nota en {list}, y el azar podría explicar el resto.";
    plainManAloneNone: "Looked at one by one, none of them shows it: the difference lies in the balance between them.", "Vistos uno por uno, ninguno lo muestra: la diferencia está en el equilibrio entre ellos.";
    plainManAloneOnly: "Looked at one by one, {list} would seem to change, but asking several questions gives luck several chances, so treat that as a hint only.", "Vistos uno por uno, parecería que {list} cambia, pero hacer varias preguntas le da al azar varias oportunidades, así que tómalo solo como una pista.";
    plainManBalance: "What sets the levels apart most is {plus} set against {minus}: levels high in the first for what they have of the second.", "Lo que más separa los niveles es {plus} frente a {minus}: niveles altos en lo primero para lo que tienen de lo segundo.";
    plainManSame: "What sets the levels apart most is {plus}, all moving the same way.", "Lo que más separa los niveles es {plus}, todos en el mismo sentido.";
    plainManSameOne: "What sets the levels apart most is {plus}.", "Lo que más separa los niveles es {plus}.";
    plainManPairs: "Comparing the levels of {factor} two at a time, and allowing for how many pairs that makes, {list} differ by more than luck would give.", "Comparando los niveles de {factor} de dos en dos, y tomando en cuenta cuántos pares son, {list} difieren más de lo que daría el azar.";
    plainManPairsAll: "Comparing the levels of {factor} two at a time, and allowing for how many pairs that makes, each one differs from every other by more than luck would give.", "Comparando los niveles de {factor} de dos en dos, y tomando en cuenta cuántos pares son, cada uno difiere de todos los demás más de lo que daría el azar.";
    plainManPairsNone: "Comparing the levels of {factor} two at a time, and allowing for how many pairs that makes, no single pair stands clearly apart from luck.", "Comparando los niveles de {factor} de dos en dos, y tomando en cuenta cuántos pares son, ningún par se distingue claramente del azar.";
    plainManPairsMore: "{count} more pairs", "{count} pares más";
    plainManDepends: "{factors} work together: how much one matters depends on the level of the others, so read the averages of each combination of them in the table.", "{factors} actúan juntos: cuánto importa uno depende del nivel de los demás, así que lee los promedios de cada combinación de ellos en la tabla.";
    plainManAliased: "{term} could not be worked out: some combinations of the settings it needs were never run.", "{term} no se pudo calcular: algunas combinaciones de condiciones que necesita nunca se corrieron.";
    plainManLeftOut: "{count} rows had a missing value and were left out.", "{count} filas tenían un valor faltante y se dejaron fuera.";
    plainManLeftOutOne: "One row had a missing value and was left out.", "Una fila tenía un valor faltante y se dejó fuera.";
    plainManFew: "With only {n} rows for {p} results at once, a real difference could easily go unseen here.", "Con solo {n} filas para {p} resultados a la vez, una diferencia real podría pasar inadvertida aquí.";
    plainManNextYes: "Next: read the table of averages to see which levels are better on the results that matter to you, and confirm the choice with a few new pieces.", "Siguiente paso: lee la tabla de promedios para ver qué niveles son mejores en los resultados que te importan, y confirma la elección con unas cuantas piezas nuevas.";
    plainManNextNo: "Next: if you expected a difference, collect more rows, or measure only the results that answer your question: each extra one makes a real difference harder to see.", "Siguiente paso: si esperabas una diferencia, junta más filas, o mide solo los resultados que responden tu pregunta: cada uno de más hace más difícil ver una diferencia real.";

    // The details.
    detailsManModel: "MANOVA of {p} responses ({responses}) on {terms}: each response fitted by least squares on the same design of {rank} coefficients, n = {n} complete rows and ν = {df} error degrees of freedom; each factor of k levels is k − 1 columns coded (1, 0, −1).", "MANOVA de {p} respuestas ({responses}) sobre {terms}: cada respuesta se ajusta por mínimos cuadrados con el mismo diseño de {rank} coeficientes, n = {n} filas completas y ν = {df} grados de libertad del error; cada factor de k niveles es k − 1 columnas codificadas (1, 0, −1).";
    detailsManMatrices: "E holds the error's sums of squares and cross products, and each term's H (adjusted, Type III) what E grows by when the term's columns are removed. With λ₁ ≥ λ₂ ≥ … the eigenvalues of E⁻¹H: Wilks' Λ = Π 1/(1 + λᵢ), Lawley-Hotelling's U = Σλᵢ, Pillai's V = Σλᵢ/(1 + λᵢ), Roy's λ₁.", "E contiene las sumas de cuadrados y productos cruzados del error, y la H de cada término (ajustada, tipo III) lo que crece E al quitar las columnas del término. Con λ₁ ≥ λ₂ ≥ … los valores propios de E⁻¹H: Λ de Wilks = Π 1/(1 + λᵢ), U de Lawley-Hotelling = Σλᵢ, V de Pillai = Σλᵢ/(1 + λᵢ), λ₁ de Roy.";
    detailsManF: "With p responses and q the term's degrees of freedom: s = min(p, q), m = (|p − q| − 1)/2 and n = (ν − p − 1)/2. Wilks by Rao's F on pq and rt − 2u, r = ν − (p − q + 1)/2, u = (pq − 2)/4, t = √((p²q² − 4)/(p² + q² − 5)), exact when s ≤ 2; F = 2(sn + 1)U/(s²(2m + s + 1)) and F = (2n + s + 1)V/((2m + s + 1)(s − V)), exact when s = 1; for Roy, F = λ₁(ν − d + q)/d with d = max(p, q), exact when s = 1 and otherwise an upper bound on F, so its p-value is a lower bound.", "Con p respuestas y q los grados de libertad del término: s = min(p, q), m = (|p − q| − 1)/2 y n = (ν − p − 1)/2. Wilks por la F de Rao con pq y rt − 2u, r = ν − (p − q + 1)/2, u = (pq − 2)/4, t = √((p²q² − 4)/(p² + q² − 5)), exacta cuando s ≤ 2; F = 2(sn + 1)U/(s²(2m + s + 1)) y F = (2n + s + 1)V/((2m + s + 1)(s − V)), exactas cuando s = 1; para Roy, F = λ₁(ν − d + q)/d con d = max(p, q), exacta cuando s = 1 y si no una cota superior de F, así que su valor p es una cota inferior.";
    detailsManDiffer: "Common quality software calls the first three F tests exact when s is 1 or 2, though only Wilks' is when s = 2, and gives Roy's root without an F, to be looked up in charts.", "El software de calidad habitual llama exactas a las tres primeras pruebas F cuando s es 1 o 2, aunque con s = 2 solo la de Wilks lo es, y da la raíz de Roy sin F, para buscarla en gráficas.";
    detailsManTerm: "{term}: q = {q}, Λ = {wilks}, F = {f}, p = {p}; λ₁ = {root}, {share}% of the sum.", "{term}: q = {q}, Λ = {wilks}, F = {f}, p = {p}; λ₁ = {root}, {share}% de la suma.";
    detailsManVectors: "Each eigenvector a is scaled so that aᵀ(E/ν)a = 1, a standard deviation of 1 within the settings (common quality software scales aᵀEa = 1, the same direction √ν times shorter), and turned so that its largest standardized coefficient is positive; its sign is arbitrary.", "Cada vector propio a se escala para que aᵀ(E/ν)a = 1, una desviación estándar de 1 dentro de las condiciones (el software de calidad habitual escala aᵀEa = 1, la misma dirección √ν veces más corta), y se gira para que su mayor coeficiente estandarizado sea positivo; su signo es arbitrario.";
    detailsManTies: "Roots of 0, or equal ones, have no direction of their own, so their eigenvectors are not given.", "Las raíces iguales a 0, o iguales entre sí, no tienen dirección propia, así que no se dan sus vectores propios.";
    detailsManPairs: "Pairs of levels: T² = dᵀ(E/ν)⁻¹d/h with d the difference of the fitted means and h = cᵀ(XᵀX)⁻¹c its contrast's variance factor; F = T²(ν − p + 1)/(pν) on {df1} and {df2} degrees of freedom is exact, and Bonferroni's adjustment multiplies p by the factor's number of pairs.", "Pares de niveles: T² = dᵀ(E/ν)⁻¹d/h con d la diferencia de las medias ajustadas y h = cᵀ(XᵀX)⁻¹c el factor de varianza de su contraste; F = T²(ν − p + 1)/(pν) con {df1} y {df2} grados de libertad es exacta, y el ajuste de Bonferroni multiplica p por el número de pares del factor.";
    detailsManNoMeans: "With aliased columns the fitted means are not estimable, so neither they nor the comparisons are given.", "Con columnas con alias las medias ajustadas no son estimables, así que no se dan ni ellas ni las comparaciones.";
    detailsManAssumes: "Assumes independent rows and errors that are multivariate normal with one covariance matrix at every setting; Pillai's trace is the most robust to departures, the more so with groups of equal size. References: Johnson and Wichern, Applied Multivariate Statistical Analysis, 6th ed., chapters 6 and 7; Rao, Linear Statistical Inference and Its Applications, 2nd ed., section 8c.", "Supone filas independientes y errores normales multivariados con una sola matriz de covarianza en cada condición; la traza de Pillai es la más robusta ante desviaciones, más aún con grupos de igual tamaño. Referencias: Johnson y Wichern, Applied Multivariate Statistical Analysis, 6.ª ed., capítulos 6 y 7; Rao, Linear Statistical Inference and Its Applications, 2.ª ed., sección 8c.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

fn count(n: usize) -> Value {
    num("count", n as f64)
}

/// What the readings and the story share: the names and the terms.
struct Study<'a> {
    meta: &'a Value,
    value: &'a Value,
    predictors: Vec<String>,
    terms: Vec<Vec<usize>>,
    covariates: usize,
}

impl<'a> Study<'a> {
    fn new(meta: &'a Value, value: &'a Value) -> Self {
        Study {
            meta,
            value,
            predictors: predictor_names(meta),
            terms: meta["terms"].as_array().into_iter().flatten().map(indices).collect(),
            covariates: meta["continuous"].as_array().map_or(0, Vec::len),
        }
    }

    fn tests(&self) -> impl Iterator<Item = (usize, &'a Value)> {
        self.value["terms"].as_array().into_iter().flatten().filter_map(|entry| Some((entry["term"].as_u64()? as usize, entry)))
    }

    fn name(&self, t: usize) -> Value {
        json!(self.terms.get(t).map_or(String::new(), |term| term_name(&self.predictors, term)))
    }

    /// The pairs of a factor's levels: those apart at α, named, and how many pairs there are.
    fn pairs_apart(&self, comparison: &Value) -> (Vec<Value>, usize) {
        let factor = comparison["factor"].as_u64().unwrap_or(0) as usize;
        let level = |at: &Value| self.meta["categorical"][factor]["levels"][at.as_u64().unwrap_or(0) as usize].clone();
        let pairs = comparison["pairs"].as_array().cloned().unwrap_or_default();
        let apart = pairs
            .iter()
            .filter(|pair| f(&pair["adjusted"]).is_some_and(|p_value| p_value < ALPHA))
            .map(|pair| m("manReadPair", &[("a", level(&pair["i"])), ("b", level(&pair["j"]))]))
            .collect();
        (apart, pairs.len())
    }

    fn comparison(&self, t: usize) -> Option<&'a Value> {
        self.value["comparisons"].as_array().into_iter().flatten().find(|entry| entry["term"].as_u64() == Some(t as u64))
    }
}

/// Pairs of levels as a list in words, each pair with an "and" of its own: "A and B, and B and C".
fn pair_list(pairs: Vec<Value>) -> Value {
    let last = pairs.len().saturating_sub(1);
    let mut pairs = pairs.into_iter();
    let first = pairs.next().unwrap_or_else(|| p("plainEmpty"));
    pairs.enumerate().fold(first, |all, (k, pair)| m(if k + 1 == last { "manPairLast" } else { "manPairThen" }, &[("a", all), ("b", pair)]))
}

/// The readings of a MANOVA.
pub fn manova_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let study = Study::new(meta, value);
    let alpha = num("number", ALPHA);
    let mut out = Vec::new();
    for (t, entry) in study.tests() {
        let term = study.name(t);
        let wilks = &entry["wilks"];
        let Some(p_wilks) = f(&wilks["p"]) else {
            if entry["df"] == json!(0) {
                out.push(m("manReadAliased", &[("term", term)]));
            }
            continue;
        };
        let values = [
            ("term", term.clone()),
            ("value", num("sig4", f(&wilks["value"]).unwrap_or(f64::NAN))),
            ("f", num("fixed2", f(&wilks["f"]).unwrap_or(f64::NAN))),
            ("df1", num("df", f(&wilks["df1"]).unwrap_or(f64::NAN))),
            ("df2", num("df", f(&wilks["df2"]).unwrap_or(f64::NAN))),
            ("p", p_shown(p_wilks)),
            ("alpha", alpha.clone()),
        ];
        out.push(m(if p_wilks < ALPHA { "manReadYes" } else { "manReadNo" }, &values));
        if let (Some(hotelling), Some(pillai)) = (f(&entry["hotelling"]["p"]), f(&entry["pillai"]["p"]))
            && [hotelling, pillai].iter().any(|p_value| (*p_value < ALPHA) != (p_wilks < ALPHA))
        {
            out.push(m(
                "manReadSplit",
                &[("term", term.clone()), ("alpha", alpha.clone()), ("hotelling", p_shown(hotelling)), ("pillai", p_shown(pillai))],
            ));
        }
        if p_wilks < ALPHA
            && entry["s"].as_u64().unwrap_or(1) > 1
            && let Some(share) = f(&entry["proportion"][0])
        {
            out.push(m("manReadRoot", &[("term", term.clone()), ("share", num("fixed1", 100.0 * share))]));
        }
        if let Some(comparison) = study.comparison(t).filter(|_| p_wilks < ALPHA) {
            let (mut apart, pairs) = study.pairs_apart(comparison);
            if pairs > 1 {
                if apart.is_empty() || apart.len() == pairs {
                    let key = if apart.is_empty() { "manReadPairsNone" } else { "manReadPairsAll" };
                    out.push(m(key, &[("factor", term), ("alpha", alpha.clone())]));
                } else {
                    if apart.len() > 2 * MOST_PAIRS {
                        let more = apart.len() - 2 * MOST_PAIRS;
                        apart.truncate(2 * MOST_PAIRS);
                        apart.push(m("plainManPairsMore", &[("count", count(more))]));
                    }
                    out.push(m("manReadPairs", &[("factor", term), ("list", pair_list(apart)), ("alpha", alpha.clone())]));
                }
            }
        }
    }
    match value_left_out(meta) {
        0 => {}
        1 => out.push(p("manReadLeftOutOne")),
        left => out.push(m("manReadLeftOut", &[("count", count(left))])),
    }
    out
}

fn value_left_out(meta: &Value) -> usize {
    meta["leftOut"].as_u64().unwrap_or(0) as usize
}

/// The responses that weigh most in the first root (at least half the largest standardized
/// coefficient), split by sign.
fn heavy(responses: &[Value], standardized: &Value) -> Option<(Vec<Value>, Vec<Value>)> {
    let weights: Vec<f64> = standardized.as_array()?.iter().map(|v| f(v).unwrap_or(0.0)).collect();
    let big = weights.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    let side = |sign: f64| -> Vec<Value> {
        weights.iter().zip(responses).filter(|(w, _)| **w * sign >= 0.5 * big).map(|(_, name)| name.clone()).collect()
    };
    Some((side(1.0), side(-1.0)))
}

/// In plain words and The details of a MANOVA.
pub fn manova_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let study = Study::new(meta, value);
    let responses: Vec<Value> = meta["responses"].as_array().cloned().unwrap_or_default();
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let predictors: Vec<Value> = study.predictors.iter().map(|name| json!(name)).collect();
    plain.push(join(vec![
        m("plainManAsk", &[("responses", list(responses.clone())), ("terms", list(predictors)), ("n", count(n))]),
        p("plainManWhy"),
    ]));

    // Each term: whether it makes a difference, where it shows and which levels differ.
    let mut any = false;
    for (t, entry) in study.tests() {
        let term = plain_term(&study.predictors, &study.terms[t]);
        let Some(p_wilks) = f(&entry["wilks"]["p"]) else {
            if entry["df"] == json!(0) {
                plain.push(m("plainManAliased", &[("term", term)]));
            }
            continue;
        };
        let real = p_wilks < ALPHA;
        any |= real;
        let mut said = vec![m(
            if real { "plainManYes" } else { "plainManNo" },
            &[("term", term), ("p", p_value(p_wilks)), ("chance", chance(p_wilks)), ("cutoff", cutoff(ALPHA))],
        )];
        let alone: Vec<Value> = value["responses"]
            .as_array()
            .into_iter()
            .flatten()
            .zip(&responses)
            .filter(|(response, _)| f(&response["terms"][t]["p"]).is_some_and(|p_value| p_value < ALPHA))
            .map(|(_, name)| name.clone())
            .collect();
        if real {
            said.push(if alone.is_empty() {
                p("plainManAloneNone")
            } else if alone.len() == responses.len() {
                p("plainManAloneAll")
            } else {
                m("plainManAloneSome", &[("list", list(alone))])
            });
            if let Some((plus, minus)) = heavy(&responses, &entry["standardized"][0]) {
                said.push(match (plus.len(), minus.is_empty()) {
                    (1, true) => m("plainManSameOne", &[("plus", list(plus))]),
                    (_, true) => m("plainManSame", &[("plus", list(plus))]),
                    _ => m("plainManBalance", &[("plus", list(plus)), ("minus", list(minus))]),
                });
            }
        } else if !alone.is_empty() {
            said.push(m("plainManAloneOnly", &[("list", list(alone))]));
        }
        plain.push(join(said));
        if !real {
            continue;
        }
        if study.terms[t].len() > 1 && study.terms[t].iter().all(|&k| k >= study.covariates) {
            let factors = study.terms[t].iter().map(|&k| json!(study.predictors[k])).collect();
            plain.push(m("plainManDepends", &[("factors", list(factors))]));
        } else if let Some(comparison) = study.comparison(t) {
            let (mut apart, pairs) = study.pairs_apart(comparison);
            if pairs > 1 {
                plain.push(if apart.is_empty() {
                    m("plainManPairsNone", &[("factor", study.name(t))])
                } else if apart.len() == pairs {
                    m("plainManPairsAll", &[("factor", study.name(t))])
                } else {
                    if apart.len() > MOST_PAIRS {
                        let more = apart.len() - MOST_PAIRS;
                        apart.truncate(MOST_PAIRS);
                        apart.push(m("plainManPairsMore", &[("count", count(more))]));
                    }
                    m("plainManPairs", &[("factor", study.name(t)), ("list", pair_list(apart))])
                });
            }
        }
    }
    let mut notes = Vec::new();
    match value_left_out(meta) {
        0 => {}
        1 => notes.push(p("plainManLeftOutOne")),
        left => notes.push(m("plainManLeftOut", &[("count", count(left))])),
    }
    let df = value["dfError"].as_u64().unwrap_or(0) as usize;
    if !any && df < 5 * responses.len() {
        notes.push(m("plainManFew", &[("n", count(n)), ("p", count(responses.len()))]));
    }
    notes.push(p(if any { "plainManNextYes" } else { "plainManNextNo" }));
    plain.push(join(notes));

    // The details.
    let term_names = list((0..study.terms.len()).map(|t| study.name(t)).collect());
    details.push(m(
        "detailsManModel",
        &[
            ("p", count(responses.len())),
            ("responses", list(responses.clone())),
            ("terms", term_names),
            ("rank", count(value["rank"].as_u64().unwrap_or(0) as usize)),
            ("n", count(n)),
            ("df", count(df)),
        ],
    ));
    details.push(p("detailsManMatrices"));
    details.push(join(vec![p("detailsManF"), p("detailsManDiffer")]));
    let mut unique = true;
    for (t, entry) in study.tests() {
        let Some(p_wilks) = f(&entry["wilks"]["p"]) else { continue };
        details.push(m(
            "detailsManTerm",
            &[
                ("term", study.name(t)),
                ("q", count(entry["df"].as_u64().unwrap_or(0) as usize)),
                ("wilks", num("sig5", f(&entry["wilks"]["value"]).unwrap_or(f64::NAN))),
                ("f", num("sig5", f(&entry["wilks"]["f"]).unwrap_or(f64::NAN))),
                ("p", p_shown(p_wilks)),
                ("root", num("sig5", f(&entry["eigenvalues"][0]).unwrap_or(f64::NAN))),
                ("share", num("fixed1", 100.0 * f(&entry["proportion"][0]).unwrap_or(f64::NAN))),
            ],
        ));
        unique &= entry["vectors"].as_array().is_some_and(|vectors| vectors.iter().all(Value::is_array));
    }
    let mut vectors = vec![p("detailsManVectors")];
    if !unique {
        vectors.push(p("detailsManTies"));
    }
    details.push(join(vectors));
    if value["means"].is_null() {
        details.push(p("detailsManNoMeans"));
    } else if let Some(comparison) = value["comparisons"].as_array().and_then(|all| all.first()) {
        details.push(m(
            "detailsManPairs",
            &[
                ("df1", num("count", f(&comparison["df1"]).unwrap_or(f64::NAN))),
                ("df2", num("count", f(&comparison["df2"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    details.push(p("detailsManAssumes"));
    (plain, details)
}
