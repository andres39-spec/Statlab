//! In plain words and The details for the tables (P2e): tally, cross tabulation and chi-square, and
//! the chi-square goodness-of-fit test. The reader writes them into the saved result.

use serde_json::{Value, json};

use super::{chance, cutoff, join, m, num, p, p_detail, p_value};

/// The tables' level of significance, as the reader takes it.
const ALPHA: f64 = 0.05;

words! {
    plainTablesTally: "{name} has {n} values in {k} categories. The most common is {level}: {count} of them, {percent}% of all.", "{name} tiene {n} valores en {k} categorías. La más común es {level}: {count} de ellos, el {percent}% del total.";
    plainTablesTallyEmpty: "{name} has no values to count.", "{name} no tiene valores para contar.";
    plainTablesTallyNext: "Next: if a few categories hold most of the values, a Pareto chart puts them in order so you can tackle the biggest first.", "Siguiente paso: si unas cuantas categorías tienen la mayoría de los valores, un diagrama de Pareto las ordena para que ataques primero las más grandes.";
    plainTablesCrossAsk: "You asked whether {columns} is linked to {rows}: whether the mix of {columns} changes from one {rows} to another.", "Preguntaste si {columns} está ligado a {rows}: si la mezcla de {columns} cambia de un valor de {rows} a otro.";
    plainTablesCrossSeen: "The table holds {n} counts.", "La tabla reúne {n} conteos.";
    plainTablesCrossYes: "The answer is yes: the data give good reason to conclude that the mix changes, so the two are linked.", "La respuesta es sí: los datos dan buenas razones para concluir que la mezcla cambia, así que los dos están ligados.";
    plainTablesCrossNo: "These data can't show a link: differences like these could come from luck alone.", "Estos datos no alcanzan para mostrar una relación: diferencias así podrían deberse solo al azar.";
    plainTablesCrossHowSure: "The p-value is the chance of a table at least this far from an unchanging mix from luck alone, if the two were not linked. Here it is {p}, so luck alone would give one {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de ver una tabla al menos así de lejos de una mezcla que no cambia solo por azar, si los dos no estuvieran ligados. Aquí es {p}, así que el puro azar daría una así {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainTablesFisher: "For a table this small, an exact count of every possible table gives a chance of {p}.", "Para una tabla así de chica, contar de forma exacta todas las tablas posibles da una probabilidad de {p}.";
    plainTablesCrossHowSureExact: "The p-value is the chance of a table at least this far from an unchanging mix from luck alone, if the two were not linked, found by counting every possible table with the same totals exactly. Here it is {p}, so luck alone would give one {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de ver una tabla al menos así de lejos de una mezcla que no cambia solo por azar, si los dos no estuvieran ligados, hallada al contar de forma exacta todas las tablas posibles con los mismos totales. Aquí es {p}, así que el puro azar daría una así {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainTablesQuickDiffers: "The quicker approximate test gives {p}, on the other side of the cutoff; for a table this small, trust the exact count.", "La prueba aproximada, más rápida, da {p}, del otro lado del umbral; para una tabla así de chica, confía en el conteo exacto.";
    plainTablesNoTest: "There are too few categories with counts to test for a link.", "Hay muy pocas categorías con conteos para probar si hay relación.";
    plainTablesSmall: "Some cells expect fewer than 5 counts, which makes this answer rough.", "Algunas celdas esperan menos de 5 conteos, y eso vuelve tosca esta respuesta.";
    plainTablesCrossNextYes: "Next: look at the cells whose counts stray most from an unchanging mix (the contributions table, which the dialog can add, shows them); they point to where the link is.", "Siguiente paso: revisa las celdas cuyos conteos más se alejan de una mezcla que no cambia (la tabla de contribuciones, que el cuadro de diálogo puede agregar, las muestra); ahí está la relación.";
    plainTablesNextCount: "Next: if a difference would matter to you, count more; with more counts a smaller one shows.", "Siguiente paso: si una diferencia te importaría, cuenta más; con más conteos se nota una más chica.";
    plainTablesFitAsk: "You asked whether the counts in {name} match {shares}.", "Preguntaste si los conteos de {name} coinciden con {shares}.";
    plainTablesFitEqual: "the same share in each of the {k} categories", "la misma proporción en cada una de las {k} categorías";
    plainTablesFitHistorical: "the shares of the past counts you gave", "las proporciones de los conteos anteriores que diste";
    plainTablesFitSpecific: "the shares you gave", "las proporciones que diste";
    plainTablesFitYes: "The answer is no: the data give good reason to conclude that the counts do not match those shares.", "La respuesta es no: los datos dan buenas razones para concluir que los conteos no coinciden con esas proporciones.";
    plainTablesFitNo: "These data give no reason to doubt that they match: the gaps could come from luck alone.", "Estos datos no dan razón para dudar que coincidan: las diferencias podrían deberse solo al azar.";
    plainTablesFitHowSure: "The p-value is the chance of counts at least this far from those shares from luck alone, if the shares held. Here it is {p}, so luck alone would give counts like these {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de ver conteos al menos así de lejos de esas proporciones solo por azar, si las proporciones se cumplieran. Aquí es {p}, así que el puro azar daría conteos así {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainTablesFitNoTest: "There are too few categories to test.", "Hay muy pocas categorías para probarlo.";
    plainTablesFitNextYes: "Next: the contributions column shows which categories stray most from the shares; start there.", "Siguiente paso: la columna de contribuciones muestra qué categorías se alejan más de las proporciones; empieza por ahí.";
    plainTablesIndependent: "The answer assumes each count is a separate item, with nothing linking one to the next.", "La respuesta supone que cada conteo es un elemento distinto, sin nada que una a uno con el siguiente.";

    detailsTablesTally: "Each percent is the count over N, times 100; the cumulative columns add them up in the order shown.", "Cada porcentaje es el conteo entre N, por 100; las columnas acumuladas los suman en el orden mostrado.";
    detailsTablesCross: "Pearson's χ² = Σ(O − E)²/E = {chi} and the likelihood ratio G² = 2ΣO·ln(O/E) = {g}, with E = row total × column total/N and (r − 1)(c − 1) = {df} degrees of freedom: p = {p} and {pg}.", "La χ² de Pearson = Σ(O − E)²/E = {chi} y la razón de verosimilitud G² = 2ΣO·ln(O/E) = {g}, con E = total de fila × total de columna/N y (r − 1)(c − 1) = {df} grados de libertad: p = {p} y {pg}.";
    detailsTablesFisher: "Fisher's exact test of the 2 × 2 table sums the hypergeometric probabilities, given both margins, of every table no more likely than the observed one: p = {p}.", "La prueba exacta de Fisher de la tabla de 2 × 2 suma las probabilidades hipergeométricas, dados los dos márgenes, de toda tabla no más probable que la observada: p = {p}.";
    detailsTablesCrossReference: "Assumes independent observations; the chi-square approximation wants expected counts of about 5 or more. Reference: Agresti, Categorical Data Analysis, 3rd ed., sections 3.2 and 3.5.", "Supone observaciones independientes; la aproximación chi-cuadrada pide conteos esperados de 5 o más. Referencia: Agresti, Categorical Data Analysis, 3.ª ed., secciones 3.2 y 3.5.";
    detailsTablesFit: "χ² = Σ(O − E)²/E = {chi}, with E = N × the test proportion and k − 1 = {df} degrees of freedom: p = {p}, at α = 0.05.", "χ² = Σ(O − E)²/E = {chi}, con E = N × la proporción de prueba y k − 1 = {df} grados de libertad: p = {p}, con α = 0.05.";
    detailsTablesFitReference: "Assumes independent counts and expected counts of about 5 or more. Reference: Montgomery and Runger, section 9-7.", "Supone conteos independientes y conteos esperados de 5 o más. Referencia: Montgomery y Runger, sección 9-7.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// A label as text, as the tables show it.
fn text(value: &Value) -> Value {
    match value {
        Value::String(_) => value.clone(),
        Value::Null => json!(""),
        other => json!(other.to_string()),
    }
}

/// How sure a test of a table is, and whether it found something.
fn sure(key: &str, pv: f64) -> Value {
    m(key, &[("p", p_value(pv)), ("chance", chance(pv)), ("cutoff", cutoff(ALPHA))])
}

/// In plain words and The details of a table.
pub fn tables_story(command: &str, meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    match command {
        "stat.tables.tally" => {
            let names = meta["names"].as_array().cloned().unwrap_or_default();
            let levels = meta["levels"].as_array().cloned().unwrap_or_default();
            let mut said = Vec::new();
            for ((name, labels), column) in names.iter().zip(&levels).zip(value["columns"].as_array().into_iter().flatten()) {
                let labels = labels.as_array().cloned().unwrap_or_default();
                let counts: Vec<f64> = column["counts"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
                let top = counts.iter().enumerate().fold(None, |best: Option<usize>, (i, &count)| match best {
                    Some(b) if counts[b] >= count => Some(b),
                    _ => Some(i),
                });
                let total = column["N"].as_f64().unwrap_or(0.0);
                said.push(match top {
                    Some(i) if total > 0.0 => m(
                        "plainTablesTally",
                        &[
                            ("name", name.clone()),
                            ("n", n("count", &column["N"])),
                            ("k", num("count", labels.len() as f64)),
                            ("level", text(labels.get(i).unwrap_or(&Value::Null))),
                            ("count", num("count", counts[i])),
                            ("percent", n("fixed2", &column["percents"][i])),
                        ],
                    ),
                    _ => m("plainTablesTallyEmpty", &[("name", name.clone())]),
                });
            }
            plain.push(join(said));
            plain.push(p("plainTablesTallyNext"));
            details.push(p("detailsTablesTally"));
        }
        "stat.tables.cross-tabulation" => {
            let (rows, columns) = (meta["rowName"].clone(), meta["columnName"].clone());
            let mut opening = vec![
                m("plainTablesCrossAsk", &[("rows", rows), ("columns", columns)]),
                m("plainTablesCrossSeen", &[("n", n("count", &value["N"]))]),
            ];
            let pearson = &value["pearson"];
            // A 2 × 2 table's verdict is Fisher's exact test's, which the approximate chi-square can
            // contradict when counts are small (M4 review: 5, 1 / 1, 5 read as linked at p 0.021,
            // where the exact count gives 0.080).
            let fisher = value["fisher"].as_f64();
            let found = match (pearson["p"].as_f64(), fisher) {
                (Some(quick), Some(exact)) => {
                    opening.push(p(if exact < ALPHA { "plainTablesCrossYes" } else { "plainTablesCrossNo" }));
                    plain.push(join(opening));
                    let mut sure_of = vec![sure("plainTablesCrossHowSureExact", exact)];
                    if (quick < ALPHA) != (exact < ALPHA) {
                        sure_of.push(m("plainTablesQuickDiffers", &[("p", p_value(quick))]));
                    }
                    plain.push(join(sure_of));
                    Some(exact < ALPHA)
                }
                (Some(pv), None) => {
                    opening.push(p(if pv < ALPHA { "plainTablesCrossYes" } else { "plainTablesCrossNo" }));
                    plain.push(join(opening));
                    plain.push(join(vec![sure("plainTablesCrossHowSure", pv)]));
                    Some(pv < ALPHA)
                }
                (None, _) => {
                    opening.push(p("plainTablesNoTest"));
                    plain.push(join(opening));
                    None
                }
            };
            let mut leans = vec![p("plainTablesIndependent")];
            if value["small"].as_f64().is_some_and(|small| small > 0.0) && pearson.is_object() && fisher.is_none() {
                leans.push(p("plainTablesSmall"));
            }
            plain.push(join(leans));
            plain.push(p(if found == Some(true) { "plainTablesCrossNextYes" } else { "plainTablesNextCount" }));
            if pearson.is_object() {
                let likelihood = &value["likelihood"];
                details.push(m(
                    "detailsTablesCross",
                    &[
                        ("chi", n("fixed4", &pearson["statistic"])),
                        ("g", n("fixed4", &likelihood["statistic"])),
                        ("df", n("df", &pearson["df"])),
                        ("p", p_detail(pearson["p"].as_f64(), 1.0 - ALPHA)),
                        ("pg", p_detail(likelihood["p"].as_f64(), 1.0 - ALPHA)),
                    ],
                ));
            }
            if value["fisher"].is_number() {
                details.push(m("detailsTablesFisher", &[("p", p_detail(value["fisher"].as_f64(), 1.0 - ALPHA))]));
            }
            details.push(p("detailsTablesCrossReference"));
        }
        _ => {
            let k = value["categories"].as_array().map_or(0, Vec::len);
            let shares = match meta["test"].as_str() {
                Some("equal") => m("plainTablesFitEqual", &[("k", num("count", k as f64))]),
                Some("historical") => p("plainTablesFitHistorical"),
                _ => p("plainTablesFitSpecific"),
            };
            let mut opening = vec![m("plainTablesFitAsk", &[("name", text(&meta["name"])), ("shares", shares)])];
            let found = match value["p"].as_f64() {
                Some(pv) => {
                    opening.push(p(if pv < ALPHA { "plainTablesFitYes" } else { "plainTablesFitNo" }));
                    plain.push(join(opening));
                    plain.push(sure("plainTablesFitHowSure", pv));
                    Some(pv < ALPHA)
                }
                None => {
                    opening.push(p("plainTablesFitNoTest"));
                    plain.push(join(opening));
                    None
                }
            };
            let mut leans = vec![p("plainTablesIndependent")];
            if value["small"].as_f64().is_some_and(|small| small * 5.0 > k as f64) {
                leans.push(p("plainTablesSmall"));
            }
            plain.push(join(leans));
            plain.push(p(if found == Some(true) { "plainTablesFitNextYes" } else { "plainTablesNextCount" }));
            details.push(m(
                "detailsTablesFit",
                &[
                    ("chi", n("fixed4", &value["statistic"])),
                    ("df", n("df", &value["df"])),
                    ("p", p_detail(value["p"].as_f64(), 1.0 - ALPHA)),
                ],
            ));
            details.push(p("detailsTablesFitReference"));
        }
    }
    (plain, details)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 × 2 table's verdict follows Fisher's exact test where the approximate chi-square falls
    /// on the other side of the cutoff (M4 review: 5, 1 / 1, 5 read as linked at p 0.021).
    #[test]
    fn a_two_by_two_table_reads_by_the_exact_test() {
        let meta = json!({ "rowName": "Line", "columnName": "Result" });
        let value = json!({ "N": 12, "pearson": { "p": 0.0209 }, "likelihood": { "p": 0.0167 }, "fisher": 0.0801, "small": 4 });
        let (plain, _) = tables_story("stat.tables.cross-tabulation", &meta, &value);
        let text = serde_json::to_string(&plain).unwrap();
        assert!(text.contains("plainTablesCrossNo") && !text.contains("plainTablesCrossYes"), "{text}");
        assert!(text.contains("plainTablesCrossHowSureExact") && text.contains("plainTablesQuickDiffers"), "{text}");
        assert!(!text.contains("plainTablesSmall"), "{text}");
        // Larger tables keep the chi-square's verdict.
        let value = json!({ "N": 120, "pearson": { "p": 0.0209 }, "likelihood": { "p": 0.0167 }, "fisher": null, "small": 0 });
        let text = serde_json::to_string(&tables_story("stat.tables.cross-tabulation", &meta, &value).0).unwrap();
        assert!(text.contains("plainTablesCrossYes") && !text.contains("QuickDiffers"), "{text}");
    }
}
