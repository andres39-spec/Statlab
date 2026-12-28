//! In plain words and The details for the expanded gage R&R (P11), with the words of its tables and
//! readings; what it shares with the crossed study is `gage.rs`'s.

use serde_json::{Value, json};

use super::fit_regression::plain_term;
use super::gage::{chart_details, evaluation_details, field, groups_told, study_answer};
use super::{join, list, m, num, p, p_detail};
use crate::scripts::mixed_model::{indices, level_label, term_label};

words! {
    // Tables and readings.
    gageXRole: "Counts as", "Cuenta como";
    gageXRoleGage: "Measuring system", "Sistema de medición";
    gageXAnova: "Analysis of variance", "Análisis de varianza";
    gageXAnovaFull: "Analysis of variance with every term", "Análisis de varianza con todos los términos";
    gageXAnovaReduced: "Analysis of variance without the interactions left out", "Análisis de varianza sin las interacciones que se dejaron fuera";
    gageXTest: "Test", "Prueba";
    gageXMeans: "Mean of the readings at each level", "Media de las lecturas en cada nivel";
    gageXExact: "Exact", "Exacta";
    gageXApproximate: "Approximate", "Aproximada";
    gageXEmsCaption: "Expected mean squares", "Cuadrados medios esperados";
    gageXEms: "Expected mean square", "Cuadrado medio esperado";
    gageXRemoved: "Left out, each with a p-value of at least α = {alpha}: {terms}. Their sums of squares join repeatability's, and the other terms are fitted again.",
        "Se dejaron fuera, cada una con un valor p de al menos α = {alpha}: {terms}. Sus sumas de cuadrados se unen a la de la repetibilidad y los demás términos se ajustan otra vez.";
    gageXKept: "Every interaction stays: each has a p-value below α = {alpha}, or no test, or is part of one that has.",
        "Todas las interacciones se quedan: cada una tiene un valor p menor que α = {alpha}, o no tiene prueba, o es parte de una así.";
    gageXApproximateNote: "A test marked approximate divides by a combination of mean squares, on Satterthwaite's degrees of freedom.",
        "Una prueba marcada como aproximada divide entre una combinación de cuadrados medios, con los grados de libertad de Satterthwaite.";
    gageXNegative: "{term}: its variance was estimated below 0 ({value}), which no variance can be, so it counts as 0.",
        "{term}: su varianza se estimó por debajo de 0 ({value}), lo que ninguna varianza puede ser, así que cuenta como 0.";
    gageXFixedNote: "Fixed, so its line is the mean of its levels' squared effects rather than a variance: {terms}. It speaks of those levels alone.",
        "Fijo, así que su línea es la media de los efectos al cuadrado de sus niveles y no una varianza: {terms}. Habla solo de esos niveles.";
    gageXHistoricalTerms: "The historical standard deviation gives the process's variation as a whole, so its terms have no lines of their own: {terms}.",
        "La desviación estándar histórica da la variación del proceso en conjunto, así que sus términos no tienen líneas propias: {terms}.";
    gageXNoCharts: "The charts by operator need every operator to read each of their parts the same number of times, from 2 to 100, which these readings don't, so they are left out.",
        "Las gráficas por operador necesitan que cada operador lea cada una de sus piezas el mismo número de veces, de 2 a 100, y estas lecturas no lo cumplen, así que no se dan.";
    gageXRangeNote: "On the charts by operator, each range is over all of an operator's readings of a part, so it holds the differences between the other factors' levels too: {terms}.",
        "En las gráficas por operador, cada rango es sobre todas las lecturas de una pieza por un operador, así que también incluye las diferencias entre los niveles de los otros factores: {terms}.";
    glossaryGageXReproducibility: "the variation from everything that changed in the measuring besides the part: different operators, gages, stations or days, and how they work together.",
        "la variación de todo lo que cambió en la medición además de la pieza: distintos operadores, instrumentos, estaciones o días, y cómo se combinan.";
    glossaryGageXRepeatability: "the variation when the same part is measured again with every factor of the study the same: the gage's own scatter.",
        "la variación cuando la misma pieza es medida otra vez con todos los factores del estudio iguales: la dispersión propia del instrumento.";
    gageXEmsTerm: "Expected mean square", "Cuadrado medio esperado";
    glossaryGageXEms: "what a term's mean square would average over many studies like this one, written with the variances it holds; the variances are found by setting each mean square equal to it.",
        "lo que promediaría el cuadrado medio de un término en muchos estudios como este, escrito con las varianzas que contiene; las varianzas se hallan igualando cada cuadrado medio a él.";

    // In plain words.
    plainGageXDesign: "The study has {n} readings of {parts} parts, and besides the parts it changed {others}, so StatLab can tell how much scatter each of them adds.",
        "El estudio tiene {n} lecturas de {parts} piezas, y además de las piezas cambió {others}, así que StatLab puede decir cuánta dispersión agrega cada uno.";
    plainGageXDesignOnly: "The study has {n} readings of {parts} parts.", "El estudio tiene {n} lecturas de {parts} piezas.";
    plainGageXSources: "Of the measuring system's scatter, repeatability, the scatter when the same part is measured again with everything else the same, has a typical size of {repeat}; everything else that changed in the measuring adds up to a typical size of {rest}.",
        "De la dispersión del sistema de medición, la repetibilidad, la dispersión cuando la misma pieza es medida otra vez con todo lo demás igual, tiene un tamaño típico de {repeat}; todo lo demás que cambió en la medición suma un tamaño típico de {rest}.";
    plainGageXMostRepeat: "The largest piece is the gage giving different readings on the same part.", "La parte más grande es el instrumento dando lecturas distintas en la misma pieza.";
    plainGageXMostTerm: "The largest piece is {term}, with a typical size of {sd}: readings taken at one of its levels run higher or lower than at another.",
        "La parte más grande es {term}, con un tamaño típico de {sd}: las lecturas tomadas en uno de sus niveles salen más altas o más bajas que en otro.";
    plainGageXEnds: "{high} read highest, {top} on average, and {low} lowest, {bottom}.", "{high} leyó más alto, {top} en promedio, y {low} más bajo, {bottom}.";
    plainGageXMostTogether: "The largest piece is {term}, with a typical size of {sd}: how far apart the readings of one are depends on the other.",
        "La parte más grande es {term}, con un tamaño típico de {sd}: qué tan separadas quedan las lecturas de uno depende del otro.";
    plainGageXRough: "That size rests on only {levels} levels, so take it as rough.", "Ese tamaño se apoya en solo {levels} niveles, así que tómalo como aproximado.";
    plainGageXThese: "You took its levels as the only ones there are, so that size speaks of those alone.", "Tomaste sus niveles como los únicos que hay, así que ese tamaño habla solo de ellos.";
    plainGageXNothing: "For {terms}, the readings show no scatter beyond what the repeats' own ups and downs would give, so it counts as 0 here; that is not proof that there is none.",
        "En {terms}, las lecturas no muestran dispersión más allá de la que darían las subidas y bajadas de las propias repeticiones, así que aquí cuenta como 0; eso no prueba que no haya.";
    plainGageXNextTerm: "Next: work on {term}, the largest piece: find out why its levels read differently (a zero set apart, wear, a different way of holding the part), bring them into line, and run the study again.",
        "Siguiente paso: trabaja en {term}, la parte más grande: averigua por qué sus niveles leen distinto (un cero desajustado, desgaste, otra forma de sujetar la pieza), ponlos de acuerdo y repite el estudio.";

    // The details.
    detailsGageXModel: "Expanded gage R&R by the general linear model on n = {n} readings, with terms {terms}; random factors: {random}. Each factor is coded (1, 0, −1), within each combination of the factors it is nested in, the terms are fitted together by least squares, and each sum of squares is the adjusted one, what the term adds after all the others.",
        "R&R ampliado por el modelo lineal general con n = {n} lecturas y los términos {terms}; factores aleatorios: {random}. Cada factor se codifica (1, 0, −1), dentro de cada combinación de los factores en que está anidado, los términos se ajustan juntos por mínimos cuadrados, y cada suma de cuadrados es la ajustada, lo que el término agrega después de todos los demás.";
    detailsGageXNoneRandom: "none", "ninguno";
    detailsGageXRemoved: "With every term, the p-values of {terms} are at least α = {alpha}, so those interactions leave together and the rest are fitted again.",
        "Con todos los términos, los valores p de {terms} son de al menos α = {alpha}, así que esas interacciones salen juntas y el resto se ajusta otra vez.";
    detailsGageXTermP: "{term} (p = {p})", "{term} (p = {p})";
    detailsGageXEms: "A term that holds a random factor is random, each of its levels a draw of its own (the unrestricted model). The mean square of a term s has expectation σ² + Σc·σ²(t) over the random terms t, with c = tr(Zₜ'HₛZₜ)/dfₛ by Hartley's synthesis, plus its own fixed effects if it is fixed; setting the random terms' mean squares equal to their expectations gives σ²(repeatability) = {mse}{list}.",
        "Un término que contiene un factor aleatorio es aleatorio, y cada uno de sus niveles una extracción propia (el modelo no restringido). El cuadrado medio de un término s tiene esperanza σ² + Σc·σ²(t) sobre los términos aleatorios t, con c = tr(Zₜ'HₛZₜ)/glₛ por la síntesis de Hartley, más sus propios efectos fijos si es fijo; igualar los cuadrados medios de los términos aleatorios a sus esperanzas da σ²(repetibilidad) = {mse}{list}.";
    detailsGageXAnd: ", {list}", ", {list}";
    detailsGageXVariance: "{of}({term}) = {v}", "{of}({term}) = {v}";
    detailsGageXNegative: "An estimate below 0 counts as 0, as in the crossed study: {terms}.", "Una estimación menor que 0 cuenta como 0, como en el estudio cruzado: {terms}.";
    detailsGageXFixed: "A fixed term has no variance; in its place goes φ = Σα²/a, the mean of the squared effects of its a combinations of levels: {list}.",
        "Un término fijo no tiene varianza; en su lugar va φ = Σα²/a, la media de los efectos al cuadrado de sus a combinaciones de niveles: {list}.";
    detailsGageXTests: "F divides a term's mean square by the mean square, or the combination of random mean squares, that has the same expectation when the term does nothing.",
        "F divide el cuadrado medio de un término entre el cuadrado medio, o la combinación de cuadrados medios aleatorios, que tiene la misma esperanza cuando el término no hace nada.";
    detailsGageXApproximate: "That takes a combination for {terms}, so the test is approximate, with Satterthwaite's degrees of freedom, (Σaᵢ·MSᵢ)²/Σ[(aᵢ·MSᵢ)²/νᵢ].",
        "Eso requiere una combinación para {terms}, así que la prueba es aproximada, con los grados de libertad de Satterthwaite, (Σaᵢ·MCᵢ)²/Σ[(aᵢ·MCᵢ)²/νᵢ].";
    detailsGageXProcess: "Part-to-part holds {process}; reproducibility holds {gage}.", "La variación de pieza a pieza contiene {process}; la reproducibilidad contiene {gage}.";
    detailsGageXSame: "A balanced study of parts and operators alone gives the crossed or nested gage R&R's numbers.",
        "Un estudio balanceado con solo piezas y operadores da los números del R&R cruzado o anidado.";
    detailsGageXReference: "The expected mean squares follow Hartley (Biometrics, 1967) and the approximate tests Satterthwaite (Biometrics Bulletin, 1946); AIAG's Measurement Systems Analysis (4th ed., 2010) reads a gage R&R under 10% of the study variation or the tolerance as acceptable, 10% to 30% as possibly acceptable and over 30% as not; see also Burdick, Borror and Montgomery (Design and Analysis of Gauge R&R Studies, 2005).",
        "Los cuadrados medios esperados siguen a Hartley (Biometrics, 1967) y las pruebas aproximadas a Satterthwaite (Biometrics Bulletin, 1946); el manual Measurement Systems Analysis de AIAG (4.ª ed., 2010) considera aceptable un R&R menor que el 10% de la variación del estudio o de la tolerancia, posiblemente aceptable del 10% al 30% y no aceptable más del 30%; véase también Burdick, Borror y Montgomery (Design and Analysis of Gauge R&R Studies, 2005).";
}

/// The levels below which a random term's size is called rough.
const FEW_LEVELS: usize = 6;

/// The levels of a factor alone in a term whose readings average highest and lowest.
fn ends(meta: &Value, value: &Value, term: &[usize]) -> Option<Value> {
    let &[f] = term else { return None };
    let each = value["means"].as_array()?.iter().find(|each| each["factor"] == json!(f))?;
    let inside: Vec<usize> = indices(&meta["above"][f]).into_iter().chain([f]).collect();
    let mut told: Vec<(String, f64)> = each["levels"]
        .as_array()?
        .iter()
        .zip(each["means"].as_array()?)
        .filter_map(|(levels, mean)| Some((level_label(meta, &[f], &inside, &indices(levels)), mean.as_f64()?)))
        .collect();
    told.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (low, high) = (told.first()?, told.last()?);
    let shown = [("high", json!(high.0)), ("top", num("stat", high.1)), ("low", json!(low.0)), ("bottom", num("stat", low.1))];
    (high.1 > low.1).then(|| m("plainGageXEnds", &shown))
}

/// The expanded gage R&R study.
pub fn expanded_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let names: Vec<String> = factors.iter().map(|factor| factor["name"].as_str().unwrap_or_default().to_owned()).collect();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_of = |row: &Value| row["term"].as_u64().and_then(|t| terms.get(t as usize)).cloned().unwrap_or_default();
    let label = |row: &Value| json!(term_label(meta, &term_of(row)));
    let of = |row: &Value, key: &str| row[key].as_f64().unwrap_or(f64::NAN);
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    // A part nested in another factor is one part in each of its levels.
    let parts = value["means"][0]["levels"].as_array().map_or(0, Vec::len);
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let repeat = field(value, "repeatability", "stdev");
    let rest = field(value, "reproducibility", "stdev");
    let own: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    let gage: Vec<&Value> = own.iter().filter(|row| row["process"] == json!(false)).collect();
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question and the study.
    let used: Vec<usize> = (1..names.len()).filter(|f| terms.iter().any(|term| term.contains(f))).collect();
    let design = if used.is_empty() {
        m("plainGageXDesignOnly", &[("n", count(n)), ("parts", count(parts))])
    } else {
        let others = list(used.iter().map(|&f| json!(names[f])).collect());
        m("plainGageXDesign", &[("n", count(n)), ("parts", count(parts)), ("others", others)])
    };
    plain.push(join(vec![m("plainGageAsk", &[("measurement", meta["measurement"].clone())]), design]));
    plain.push(study_answer(meta, value));
    // Where the measuring system's scatter comes from.
    let largest =
        gage.iter().copied().max_by(|a, b| of(a, "variance").total_cmp(&of(b, "variance"))).filter(|row| of(row, "stdev") > repeat);
    if gage.is_empty() {
        plain.push(m("plainGageOneOperator", &[("repeat", sig(repeat))]));
    } else {
        let mut said = vec![m("plainGageXSources", &[("repeat", sig(repeat)), ("rest", sig(rest))])];
        match largest {
            None if repeat > 0.0 => said.push(p("plainGageXMostRepeat")),
            None => {}
            Some(row) => {
                let term = term_of(row);
                let key = if term.len() > 1 { "plainGageXMostTogether" } else { "plainGageXMostTerm" };
                said.push(m(key, &[("term", plain_term(&names, &term)), ("sd", sig(of(row, "stdev")))]));
                said.extend(ends(meta, value, &term));
                let levels = row["levels"].as_u64().unwrap_or(0) as usize;
                if row["fixed"] == json!(true) {
                    said.push(p("plainGageXThese"));
                } else if levels < FEW_LEVELS {
                    said.push(m("plainGageXRough", &[("levels", count(levels))]));
                }
            }
        }
        let nothing: Vec<Value> =
            gage.iter().filter(|row| of(row, "variance") == 0.0).map(|row| plain_term(&names, &term_of(row))).collect();
        said.extend(nothing.into_iter().map(|term| m("plainGageXNothing", &[("terms", term)])));
        plain.push(join(said));
    }
    plain.push(groups_told(value));
    plain.push(p(if value["historicalUsed"] == json!(true) { "plainGageHistory" } else { "plainGageSample" }));
    let (study, tolerance) = (field(value, "gage", "studyPercent"), field(value, "gage", "tolerancePercent"));
    let worst = if tolerance.is_finite() { study.max(tolerance) } else { study };
    let enough = value["ndc"].as_u64().is_none_or(|ndc| ndc >= 5);
    plain.push(if worst < 10.0 && enough {
        p("plainGageNextGood")
    } else if worst <= 30.0 && enough {
        p("plainGageNextMaybe")
    } else {
        match largest {
            Some(row) => m("plainGageXNextTerm", &[("term", plain_term(&names, &term_of(row)))]),
            None => p("plainGageNextRepeat"),
        }
    });

    // The details: the model, the terms left out, the variances and the tests.
    let random: Vec<Value> =
        factors.iter().zip(&names).filter(|(factor, _)| factor["random"] == json!(true)).map(|(_, name)| json!(name)).collect();
    let every: Vec<Value> = terms.iter().map(|term| json!(term_label(meta, term))).collect();
    let mut model = vec![m(
        "detailsGageXModel",
        &[("n", count(n)), ("terms", list(every)), ("random", if random.is_empty() { p("detailsGageXNoneRandom") } else { list(random) })],
    )];
    let kept = indices(&value["kept"]);
    let removed: Vec<Value> = value["anova"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["term"].as_u64().is_some_and(|t| !kept.contains(&(t as usize))))
        .map(|row| m("detailsGageXTermP", &[("term", label(row)), ("p", p_detail(row["p"].as_f64(), 1.0 - alpha))]))
        .collect();
    if !removed.is_empty() {
        model.push(m("detailsGageXRemoved", &[("terms", list(removed)), ("alpha", num("number", alpha))]));
    }
    details.push(join(model));
    let table = if value["reduced"].is_null() { &value["anova"] } else { &value["reduced"] };
    let rows: Vec<Value> = table.as_array().cloned().unwrap_or_default();
    let shown = |fixed: bool, key: &'static str| -> Vec<Value> {
        own.iter()
            .filter(|row| row["fixed"] == json!(fixed) && row["estimate"].is_number())
            .map(|row| {
                m("detailsGageXVariance", &[("of", json!(if fixed { "φ" } else { "σ²" })), ("term", label(row)), ("v", sig(of(row, key)))])
            })
            .collect()
    };
    let variances = shown(false, "estimate");
    let mse = rows.iter().find(|row| row["source"] == "repeatability").map_or(f64::NAN, |row| of(row, "ms"));
    let mut ems = vec![m(
        "detailsGageXEms",
        &[("mse", sig(mse)), ("list", if variances.is_empty() { json!("") } else { m("detailsGageXAnd", &[("list", list(variances))]) })],
    )];
    let negative: Vec<Value> = own.iter().filter(|row| row["fixed"] == json!(false) && of(row, "estimate") < 0.0).map(label).collect();
    if !negative.is_empty() {
        ems.push(m("detailsGageXNegative", &[("terms", list(negative))]));
    }
    let fixed = shown(true, "estimate");
    if !fixed.is_empty() {
        ems.push(m("detailsGageXFixed", &[("list", list(fixed))]));
    }
    details.push(join(ems));
    let approximate: Vec<Value> =
        rows.iter().filter(|row| row["term"].is_number() && row["f"].is_number() && row["exact"] == json!(false)).map(label).collect();
    let mut tests = vec![p("detailsGageXTests")];
    if !approximate.is_empty() {
        tests.push(m("detailsGageXApproximate", &[("terms", list(approximate))]));
    }
    details.push(join(tests));
    // What each side holds, and the evaluation.
    let process = indices(&meta["process"]);
    let (inner, outer): (Vec<usize>, Vec<usize>) =
        kept.iter().partition(|&&t| terms.get(t).is_some_and(|term| term.iter().all(|f| process.contains(f))));
    let names_of =
        |places: Vec<usize>| list(places.into_iter().filter_map(|t| terms.get(t)).map(|term| json!(term_label(meta, term))).collect());
    let mut evaluation = Vec::new();
    if !outer.is_empty() {
        evaluation.push(m("detailsGageXProcess", &[("process", names_of(inner)), ("gage", names_of(outer))]));
    }
    evaluation.push(evaluation_details(meta, value));
    details.push(join(evaluation));
    if !value["charts"].is_null() {
        details.push(chart_details(value));
    }
    details.push(join(vec![p("detailsGageXSame"), p("detailsGageXReference")]));
    (plain, details)
}
