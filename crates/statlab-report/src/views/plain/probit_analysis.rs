//! In plain words and The details for Probit analysis (P11), with the words of its tables, plots,
//! readings and glossary beyond those the life commands share.

use serde_json::{Value, json};

use super::life_stress::{ALPHA, counts_of, f, list_of, sig, told};
use super::{chance, cutoff, join, m, num, p, p_shown, p_value};

/// The most groups and comparisons In plain words tells one by one.
const MOST_GROUPS: usize = 4;

words! {
    // The tables.
    prbStressCol: "{name}", "{name}";
    prbTriedCaption: "Units at each stress", "Unidades en cada esfuerzo";
    prbTried: "Tried", "Probadas";
    prbGave: "Gave way", "Cedieron";
    prbExpected: "Expected to", "Se esperaba";
    prbChance: "Chance by the model", "Probabilidad según el modelo";
    prbResidual: "Pearson residual", "Residuo de Pearson";
    prbGroup: "{name}", "{name}";
    prbCoefCaption: "Regression table", "Tabla de regresión";
    prbConstantOf: "Constant, {group}", "Constante, {group}";
    prbSlopeLog: "ln({name})", "ln({name})";
    prbNatural: "Natural response", "Respuesta natural";
    prbDistributionCaption: "Distribution of the stress that units withstand", "Distribución del esfuerzo que aguantan las unidades";
    prbParameterOf: "{parameter}, {group}", "{parameter}, {group}";
    prbPercentCaption: "Stress at which units give way", "Esfuerzo al que ceden las unidades";
    prbPercent: "Percent that give way", "Porcentaje que cede";
    prbHoldCaption: "Chance of holding", "Probabilidad de aguantar";
    prbHold: "Chance of holding", "Probabilidad de aguantar";
    prbStrengthCaption: "One group's strength against another's", "La resistencia de un grupo frente a la de otro";
    prbPair: "{a} against {b}", "{a} frente a {b}";
    prbRatio: "Times as strong", "Veces más resistente";
    prbGap: "Withstands more by", "Aguanta más por";
    prbChecksCaption: "Goodness of fit and comparisons", "Bondad de ajuste y comparaciones";
    prbPearson: "Pearson", "Pearson";
    prbDeviance: "Deviance", "Desviación";
    prbSlopes: "Equal slopes", "Pendientes iguales";
    prbSame: "Groups alike", "Grupos iguales";
    // The readings.
    prbReading: "{percent}% give way at a {stress} of {value} ({level}% fiducial interval {lower} to {upper}).", "El {percent} % cede con {stress} de {value} (intervalo fiducial de {level} % de {lower} a {upper}).";
    prbReadingOpen: "{percent}% give way at a {stress} of {value}; its fiducial interval has no end.", "El {percent} % cede con {stress} de {value}; su intervalo fiducial no tiene fin.";
    prbReadingGroup: "{group}: {percent}% give way at a {stress} of {value} ({level}% fiducial interval {lower} to {upper}).", "{group}: el {percent} % cede con {stress} de {value} (intervalo fiducial de {level} % de {lower} a {upper}).";
    prbReadingGroupOpen: "{group}: {percent}% give way at a {stress} of {value}; its fiducial interval has no end.", "{group}: el {percent} % cede con {stress} de {value}; su intervalo fiducial no tiene fin.";
    prbHoldReading: "At a {stress} of {value}, {share}% of the units hold ({level}% interval {lower}% to {upper}%).", "Con {stress} de {value}, aguanta el {share} % de las unidades (intervalo de {level} % de {lower} % a {upper} %).";
    prbHoldReadingGroup: "{group}: at a {stress} of {value}, {share}% of the units hold ({level}% interval {lower}% to {upper}%).", "{group}: con {stress} de {value}, aguanta el {share} % de las unidades (intervalo de {level} % de {lower} % a {upper} %).";
    prbFits: "The data show no lack of fit (Pearson p = {p}).", "Los datos no muestran falta de ajuste (Pearson p = {p}).";
    prbMisses: "The distribution does not fit these counts (Pearson p = {p}): try another one; the intervals are too narrow.", "La distribución no ajusta estos conteos (Pearson p = {p}): prueba otra; los intervalos son demasiado angostos.";
    prbGroupsShown: "The data give good reason to conclude that the groups do not withstand the same {stress} (p = {p}).", "Los datos dan buenas razones para concluir que los grupos no aguantan lo mismo en {stress} (p = {p}).";
    prbGroupsNone: "The data do not show that the groups withstand different values of {stress} (p = {p}).", "Los datos no muestran que los grupos aguanten valores distintos de {stress} (p = {p}).";
    prbSlopesShown: "The groups' slopes differ (p = {p}), so how much stronger one is depends on the percent: compare them at the percents that matter.", "Las pendientes de los grupos difieren (p = {p}), así que cuánto más resistente es uno depende del porcentaje: compáralos en los porcentajes que importan.";
    // The plots.
    prbCurveTitle: "Chance of giving way", "Probabilidad de ceder";
    prbCurveY: "Percent that give way", "Porcentaje que cede";
    prbCurveKey: "Each point is the percent that gave way of the units tried at that stress; the curve is the model's, with its {level}% limits.", "Cada punto es el porcentaje que cedió de las unidades probadas en ese esfuerzo; la curva es la del modelo, con sus límites de {level} %.";
    prbCurveKeyBare: "Each point is the percent that gave way of the units of a group tried at that stress; the curves are the model's.", "Cada punto es el porcentaje que cedió de las unidades de un grupo probadas en ese esfuerzo; las curvas son las del modelo.";
    prbModel: "Model", "Modelo";
    prbTriedPoints: "Units tried", "Unidades probadas";
    prbLineTitle: "Probability plot, {family}", "Gráfica de probabilidad, {family}";
    prbLineKey: "The same percents on the distribution's own scale, where the model is a straight line. Points along the line mean that the distribution fits; a bend means that another may fit better. Stresses where all of the units held or all gave way have no place on this scale.", "Los mismos porcentajes en la escala propia de la distribución, donde el modelo es una recta. Puntos a lo largo de la recta indican que la distribución ajusta; una curva, que otra puede ajustar mejor. Los esfuerzos donde todas las unidades aguantaron o todas cedieron no tienen lugar en esta escala.";
    prbLineKeyNatural: "The same percents less the natural response, on the distribution's own scale, where the model is a straight line. Points along the line mean that the distribution fits; a bend means that another may fit better. Stresses where all of the units held or all gave way have no place on this scale.", "Los mismos porcentajes menos la respuesta natural, en la escala propia de la distribución, donde el modelo es una recta. Puntos a lo largo de la recta indican que la distribución ajusta; una curva, que otra puede ajustar mejor. Los esfuerzos donde todas las unidades aguantaron o todas cedieron no tienen lugar en esta escala.";
    // Plain words.
    plainPrbQuestion: "How much {stress} can a unit take before it gives way? StatLab looked at {units} units, each tried once, at {count} different values of {stress}; {events} of them gave way.", "¿Cuánto aguanta una unidad en {stress} antes de ceder? StatLab miró {units} unidades, cada una probada una vez, en {count} valores distintos de {stress}; {events} de ellas cedieron.";
    plainPrbCurve: "Each test says only whether that unit was stronger or weaker than the value tried, so StatLab finds the pattern of strengths that best explains all the answers together.", "Cada prueba dice solo si esa unidad era más o menos resistente que el valor probado, así que StatLab halla el patrón de resistencias que mejor explica todas las respuestas juntas.";
    plainPrbTwo: "It expects {first} to give way at {early} or less, and half of them at {late} or less.", "Espera que {first} cedan con {early} o menos, y la mitad con {late} o menos.";
    plainPrbOne: "It expects {first} to give way at {early} or less.", "Espera que {first} cedan con {early} o menos.";
    plainPrbTwoGroup: "Of {group}, it expects {first} to give way at {early} or less, and half of them at {late} or less.", "De {group}, espera que {first} cedan con {early} o menos, y la mitad con {late} o menos.";
    plainPrbOneGroup: "Of {group}, it expects {first} to give way at {early} or less.", "De {group}, espera que {first} cedan con {early} o menos.";
    plainPrbMoreGroups: "The tables give the other {count} groups.", "Las tablas dan los otros {count} grupos.";
    plainPrbMoreGroup: "The tables give the other group.", "Las tablas dan el otro grupo.";
    plainPrbBelow: "The lowest value tried was {low}, so {early} comes from the shape assumed and not from units seen: before you count on it, try some there.", "El valor más bajo que se probó fue {low}, así que {early} viene de la forma supuesta y no de unidades vistas: antes de confiar en él, prueba algunas ahí.";
    plainPrbHold: "At {value}, about {count} of every {total} units would hold (between {low} and {high}).", "Con {value}, unas {count} de cada {total} unidades aguantarían (entre {low} y {high}).";
    plainPrbHoldAll: "At {value}, nearly every unit would hold.", "Con {value}, casi todas las unidades aguantarían.";
    plainPrbHoldNone: "At {value}, hardly any unit would hold.", "Con {value}, casi ninguna unidad aguantaría.";
    plainPrbHoldGroup: "Of {group}, about {count} of every {total} units would hold at {value} (between {low} and {high}).", "De {group}, unas {count} de cada {total} unidades aguantarían con {value} (entre {low} y {high}).";
    plainPrbWeak: "The data hardly show that a unit is likelier to give way as {stress} rises: if it made no difference, the chance of a pattern at least this strong from luck alone (the p-value) would be {p}. Try values farther apart before using these numbers.", "Los datos apenas muestran que sea más probable que una unidad ceda al subir {stress}: si no hiciera diferencia, la probabilidad de un patrón al menos así de marcado solo por azar (el valor p) sería {p}. Prueba valores más separados antes de usar estos números.";
    plainPrbGroupsYes: "Do the groups differ? If they were all equally strong, the chance of a difference at least this large from luck alone (the p-value) would be {p}: luck would give it {chance}. That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that they are not equally strong.", "¿Difieren los grupos? Si todos fueran igual de resistentes, la probabilidad de una diferencia al menos así de grande solo por azar (el valor p) sería {p}: el azar la daría {chance}. Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que no son igual de resistentes.";
    plainPrbGroupsNo: "Do the groups differ? If they were all equally strong, the chance of a difference at least this large from luck alone (the p-value) would be {p}: luck would give it {chance}. That is not rarer than the usual cutoff of {cutoff}, so there is no clear sign that they differ, though that is not proof that they are alike.", "¿Difieren los grupos? Si todos fueran igual de resistentes, la probabilidad de una diferencia al menos así de grande solo por azar (el valor p) sería {p}: el azar la daría {chance}. Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal clara de que difieran, aunque eso no prueba que sean iguales.";
    plainPrbTimes: "{a} takes {ratio} times as much as {b} (between {low} and {high}).", "{a} aguanta {ratio} veces lo que {b} (entre {low} y {high}).";
    plainPrbMore: "{a} takes {gap} more than {b} (between {low} and {high}).", "{a} aguanta {gap} más que {b} (entre {low} y {high}).";
    plainPrbApart: "That comparison takes the groups as spread alike, and these are not (luck would give a difference like theirs {chance}): which is stronger may depend on whether you look at the weakest units or at the middle ones.", "Esa comparación supone que los grupos varían igual, y estos no (el azar daría una diferencia como la suya {chance}): cuál es más resistente puede depender de si miras las unidades más débiles o las del medio.";
    plainPrbMisses: "The counts stray from the pattern more than luck allows (luck would give a mismatch like this {chance}), so the true uncertainty is larger than the ranges say. Units tried together may have shared something, or another shape may fit better: look at which points stand off the curve.", "Los conteos se apartan del patrón más de lo que permite el azar (el azar daría un desajuste así {chance}), así que la incertidumbre real es mayor de lo que dicen los rangos. Puede que las unidades probadas juntas compartieran algo, o que otra forma ajuste mejor: mira qué puntos se apartan de la curva.";
    plainPrbNaturalGiven: "You said that {share} units give way whatever they are put through, and StatLab took those out of the pattern.", "Indicaste que {share} unidades ceden pase lo que pase, y StatLab las quitó del patrón.";
    plainPrbNaturalFound: "About {count} of every {total} units seem to give way whatever they are put through (between {low} and {high}), and the numbers above say what the {stress} adds to that.", "Unas {count} de cada {total} unidades parecen ceder pase lo que pase (entre {low} y {high}), y los números de arriba dicen lo que {stress} agrega a eso.";
    plainPrbNaturalNone: "There is no sign of units that give way whatever they are put through.", "No hay señal de unidades que cedan pase lo que pase.";
    plainPrbNext: "Next: try more units near the value you care about, above and below it. A handful at each of five to ten values says more than many at two or three.", "Siguiente paso: prueba más unidades cerca del valor que te importa, por encima y por debajo. Unas cuantas en cada uno de cinco a diez valores dicen más que muchas en dos o tres.";
    // The details.
    detailsPrbModel: "Probit analysis: P(give way) = F((y − μ)/σ), y = {y}, F the {family} distribution's, fitted by maximum likelihood to {events} of {units} units at {cells} settings. ln L = {ll}, the binomial coefficients included.", "Análisis probit: P(ceder) = F((y − μ)/σ), y = {y}, F la de la distribución {family}, ajustado por máxima verosimilitud a {events} de {units} unidades en {cells} combinaciones. ln L = {ll}, con los coeficientes binomiales incluidos.";
    detailsPrbModelNatural: "Probit analysis with natural response: P(give way) = C + (1 − C)·F((y − μ)/σ), y = {y}, F the {family} distribution's, fitted by maximum likelihood to {events} of {units} units at {cells} settings. ln L = {ll}, the binomial coefficients included.", "Análisis probit con respuesta natural: P(ceder) = C + (1 − C)·F((y − μ)/σ), y = {y}, F la de la distribución {family}, ajustado por máxima verosimilitud a {events} de {units} unidades en {cells} combinaciones. ln L = {ll}, con los coeficientes binomiales incluidos.";
    detailsPrbNaturalEdge: "The likelihood is highest with C on its boundary, 0, so C has no standard error there and the other intervals take it as known.", "La verosimilitud es máxima con C en su frontera, 0, así que ahí C no tiene error estándar y los demás intervalos la toman como conocida.";
    detailsPrbFieller: "The intervals of the percentiles are fiducial, by Fieller's theorem on x = (F⁻¹(p) − a)/b, with g = z²V(b)/b² = {g}; they are not symmetric, and have no end once g reaches 1.", "Los intervalos de los percentiles son fiduciales, por el teorema de Fieller sobre x = (F⁻¹(p) − a)/b, con g = z²V(b)/b² = {g}; no son simétricos, y no tienen fin cuando g llega a 1.";
    detailsPrbOther: "The chances of holding take normal limits on F⁻¹(P), and the standard errors come from the expected information, so by the normal and logistic distributions the coefficients are those of a generalized linear model with the normit and logit links.", "Las probabilidades de aguantar toman límites normales sobre F⁻¹(P), y los errores estándar vienen de la información esperada, así que con las distribuciones normal y logística los coeficientes son los de un modelo lineal generalizado con los enlaces normit y logit.";
    detailsPrbFit: "Goodness of fit by setting: Pearson χ² = {pearson}, p = {p1}, and deviance {deviance}, p = {p2}, on {df} DF.", "Bondad de ajuste por combinación: χ² de Pearson = {pearson}, p = {p1}, y desviación {deviance}, p = {p2}, con {df} GL.";
    detailsPrbNoFit: "With as many coefficients as settings, no degrees of freedom are left to test the fit.", "Con tantos coeficientes como combinaciones, no quedan grados de libertad para probar el ajuste.";
    detailsPrbThin: "At {thin} of the {cells} settings the model expects fewer than 5 units to hold or to give way, so those chi-squares are rough.", "En {thin} de las {cells} combinaciones el modelo espera que menos de 5 unidades aguanten o cedan, así que esas chi-cuadradas son aproximadas.";
    detailsPrbHeterogeneity: "The intervals are not widened by a heterogeneity factor, χ²/DF, when the fit is poor; some texts and packages do.", "Los intervalos no se ensanchan con un factor de heterogeneidad, χ²/GL, cuando el ajuste es malo; algunos textos y programas sí lo hacen.";
    detailsPrbGroups: "One line per group with one slope: against a single line, the likelihood ratio is χ² = {chi} on {df} DF, p = {p}.", "Una recta por grupo con una sola pendiente: frente a una sola recta, la razón de verosimilitud es χ² = {chi} con {df} GL, p = {p}.";
    detailsPrbSlopes: "Slopes of their own against one slope: χ² = {chi} on {df} DF, p = {p}.", "Pendientes propias frente a una sola pendiente: χ² = {chi} con {df} GL, p = {p}.";
    detailsPrbReference: "Method: D. J. Finney, Probit Analysis, 3rd ed. (Cambridge University Press, 1971).", "Método: D. J. Finney, Probit Analysis, 3.ª ed. (Cambridge University Press, 1971).";
    // The glossary.
    prbFiducialTerm: "Fiducial interval", "Intervalo fiducial";
    glossaryPrbFiducial: "The stresses that the data cannot tell from the one estimated, found by asking which stresses would give that percent within the line's own uncertainty (Fieller's theorem). It is wider on the side with less data.", "Los esfuerzos que los datos no distinguen del estimado, hallados al preguntar qué esfuerzos darían ese porcentaje dentro de la incertidumbre de la recta (teorema de Fieller). Es más ancho del lado con menos datos.";
    prbNaturalTerm: "Natural response", "Respuesta natural";
    glossaryPrbNatural: "The share of units that give way with no stress at all, such as parts already cracked before the test.", "La proporción de unidades que ceden sin ningún esfuerzo, como las piezas ya agrietadas antes de la prueba.";
    prbDevianceTerm: "Deviance", "Desviación";
    glossaryPrbDeviance: "Twice the gap in log-likelihood between a model with its own chance at every stress and this one: large values mean that the curve misses the counts.", "El doble de la diferencia de log-verosimilitud entre un modelo con su propia probabilidad en cada esfuerzo y este: valores grandes indican que la curva no acierta los conteos.";
}

/// The groups that the strengths' own intervals tell apart, by place.
fn told_apart(meta: &Value, value: &Value) -> Vec<Value> {
    let none = if meta["logs"].as_bool() == Some(true) { 1.0 } else { 0.0 };
    value["strengths"].as_array().into_iter().flatten().filter(|s| f(&s["lower"]) > none || f(&s["upper"]) < none).cloned().collect()
}

/// Two groups compared with the stronger first: their places, then how much more it takes (a ratio
/// on a logarithmic scale, else a difference) with its interval's ends.
pub fn stronger_first(pair: &Value, logs: bool) -> (usize, usize, [f64; 3]) {
    let at = |key: &str| pair[key].as_u64().unwrap_or(0) as usize;
    let (a, b, [size, low, high]) = (at("a"), at("b"), ["estimate", "lower", "upper"].map(|key| f(&pair[key])));
    match (size < if logs { 1.0 } else { 0.0 }, logs) {
        (false, _) => (a, b, [size, low, high]),
        (true, true) => (b, a, [1.0 / size, 1.0 / high, 1.0 / low]),
        (true, false) => (b, a, [-size, -high, -low]),
    }
}

/// The share of units that a stress leaves standing.
fn holding(stress: f64, at: &Value, group: Option<&Value>) -> Option<Value> {
    let share = f(&at["estimate"]);
    if !share.is_finite() {
        return None;
    }
    let mut values = vec![("value", num("sig6", stress))];
    if let Some(group) = group {
        values.push(("group", group.clone()));
    } else if share > 0.9995 {
        return Some(m("plainPrbHoldAll", &values));
    } else if share < 0.0005 {
        return Some(m("plainPrbHoldNone", &values));
    }
    values.extend(counts_of(at));
    Some(m(if group.is_some() { "plainPrbHoldGroup" } else { "plainPrbHold" }, &values))
}

/// The two explanations of a probit analysis.
pub fn probit_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let stress = json!(meta["stress"].as_str().unwrap_or_default());
    let names: Vec<Value> = meta["groups"].as_array().cloned().unwrap_or_default();
    let groups = value["groups"].as_array().cloned().unwrap_or_default();
    let percents = list_of(&meta["percents"]);
    let stresses = list_of(&meta["stresses"]);
    let level = f(&meta["level"]) / 100.0;
    let count = |v: f64| num("count", v);
    let logs = meta["logs"].as_bool() == Some(true);

    plain.push(join(vec![
        m(
            "plainPrbQuestion",
            &[
                ("stress", stress.clone()),
                ("units", count(f(&value["trials"]))),
                ("count", count(f(&meta["settings"]))),
                ("events", count(f(&value["events"]))),
            ],
        ),
        p("plainPrbCurve"),
    ]));
    let slope = value["coefficients"].as_array().and_then(|list| list.iter().find(|c| c["group"].is_null())).cloned().unwrap_or_default();
    if let Some(chance) = slope["p"].as_f64().filter(|&v| v >= ALPHA) {
        plain.push(m("plainPrbWeak", &[("stress", stress.clone()), ("p", p_value(chance))]));
    }

    // Where units give way, group by group.
    let lowest = f(&meta["span"][0]);
    let places = told(&percents);
    for (g, group) in groups.iter().enumerate().take(MOST_GROUPS) {
        let mut said = Vec::new();
        if let Some(&early) = places.first().filter(|&&k| f(&group["percentiles"][k]["estimate"]).is_finite()) {
            let at = &group["percentiles"][early];
            let first = m("plainLstOfUnits", &[("share", super::share(percents[early] / 100.0))]);
            let mut values = vec![("first", first), ("early", sig(&at["estimate"]))];
            let half = places.get(1).map(|&k| &group["percentiles"][k]["estimate"]).filter(|v| f(v).is_finite());
            if let Some(half) = half {
                values.push(("late", sig(half)));
            }
            if let Some(name) = names.get(g) {
                values.push(("group", name.clone()));
            }
            said.push(m(
                match (half.is_some(), names.is_empty()) {
                    (true, true) => "plainPrbTwo",
                    (false, true) => "plainPrbOne",
                    (true, false) => "plainPrbTwoGroup",
                    (false, false) => "plainPrbOneGroup",
                },
                &values,
            ));
            said.push(if f(&at["lower"]).is_finite() && f(&at["upper"]).is_finite() {
                m(
                    if half.is_some() { "plainLstRange" } else { "plainLstRangeOne" },
                    &[("low", sig(&at["lower"])), ("high", sig(&at["upper"])), ("share", super::share(level))],
                )
            } else {
                p("plainLstRangeNone")
            });
            if f(&at["estimate"]) < lowest {
                said.push(m("plainPrbBelow", &[("low", num("sig6", lowest)), ("early", sig(&at["estimate"]))]));
            }
        }
        said.extend(stresses.iter().enumerate().take(2).filter_map(|(k, &s)| holding(s, &group["survival"][k], names.get(g))));
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    match groups.len().saturating_sub(MOST_GROUPS) {
        0 => {}
        1 => plain.push(p("plainPrbMoreGroup")),
        more => plain.push(m("plainPrbMoreGroups", &[("count", count(more as f64))])),
    }

    // Whether the groups differ, and by how much.
    if let Some(test) = value["groupTest"]["p"].as_f64() {
        let real = test < ALPHA;
        let values = [("p", p_value(test)), ("chance", chance(test)), ("cutoff", cutoff(ALPHA))];
        let mut said = vec![m(if real { "plainPrbGroupsYes" } else { "plainPrbGroupsNo" }, &values)];
        if real {
            for s in told_apart(meta, value).iter().take(MOST_GROUPS) {
                let (a, b, [size, low, high]) = stronger_first(s, logs);
                let name = |g: usize| names.get(g).cloned().unwrap_or_default();
                let shown = |v: f64| num("sig6", v);
                let values = [
                    ("a", name(a)),
                    ("b", name(b)),
                    (if logs { "ratio" } else { "gap" }, shown(size)),
                    ("low", shown(low)),
                    ("high", shown(high)),
                ];
                said.push(m(if logs { "plainPrbTimes" } else { "plainPrbMore" }, &values));
            }
        }
        if let Some(apart) = value["slopes"]["p"].as_f64().filter(|&v| v < ALPHA) {
            said.push(m("plainPrbApart", &[("chance", chance(apart))]));
        }
        plain.push(join(said));
    }

    // Whether the curve fits, and what gives way on its own.
    let mut said = Vec::new();
    if let Some(test) = value["pearson"]["p"].as_f64().filter(|&v| v < ALPHA) {
        said.push(m("plainPrbMisses", &[("chance", chance(test))]));
    }
    let natural = f(&value["natural"]["estimate"]);
    let estimated = meta["estimateNatural"].as_bool() == Some(true);
    if estimated && (value["naturalAtZero"].as_bool() == Some(true) || natural == 0.0) {
        said.push(p("plainPrbNaturalNone"));
    } else if estimated {
        let mut values = vec![("stress", stress.clone())];
        values.extend(counts_of(&value["natural"]));
        said.push(m("plainPrbNaturalFound", &values));
    } else if natural > 0.0 {
        said.push(m("plainPrbNaturalGiven", &[("share", super::share(natural))]));
    }
    if !said.is_empty() {
        plain.push(join(said));
    }
    plain.push(p("plainPrbNext"));

    // The details.
    let two = |v: &Value| num("fixed2", f(v));
    let mut said = vec![m(
        if natural > 0.0 { "detailsPrbModelNatural" } else { "detailsPrbModel" },
        &[
            ("y", if logs { m("prbSlopeLog", &[("name", stress.clone())]) } else { stress.clone() }),
            ("family", crate::scripts::life_stress::family_name(meta)),
            ("events", count(f(&value["events"]))),
            ("units", count(f(&value["trials"]))),
            ("cells", count(f(&value["cells"]))),
            ("ll", sig(&value["logLikelihood"])),
        ],
    )];
    if value["naturalAtZero"].as_bool() == Some(true) {
        said.push(p("detailsPrbNaturalEdge"));
    }
    details.push(join(said));
    details.push(join(vec![m("detailsPrbFieller", &[("g", num("sig4", f(&value["g"])))]), p("detailsPrbOther")]));
    let mut said = Vec::new();
    if value["pearson"]["p"].is_null() {
        said.push(p("detailsPrbNoFit"));
    } else {
        said.push(m(
            "detailsPrbFit",
            &[
                ("pearson", two(&value["pearson"]["chi"])),
                ("p1", p_shown(f(&value["pearson"]["p"]))),
                ("deviance", two(&value["deviance"]["chi"])),
                ("p2", p_shown(f(&value["deviance"]["p"]))),
                ("df", count(f(&value["pearson"]["df"]))),
            ],
        ));
        if f(&value["thin"]) > 0.0 {
            said.push(m("detailsPrbThin", &[("thin", count(f(&value["thin"]))), ("cells", count(f(&value["cells"])))]));
        }
        said.push(p("detailsPrbHeterogeneity"));
    }
    details.push(join(said));
    let mut said = Vec::new();
    for (test, key) in [("groupTest", "detailsPrbGroups"), ("slopes", "detailsPrbSlopes")] {
        if value[test]["p"].is_null() {
            continue;
        }
        let test = &value[test];
        said.push(m(key, &[("chi", two(&test["chi"])), ("df", count(f(&test["df"]))), ("p", p_shown(f(&test["p"])))]));
    }
    if !said.is_empty() {
        details.push(join(said));
    }
    details.push(p("detailsPrbReference"));
    (plain, details)
}
