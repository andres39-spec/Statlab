//! In plain words and The details for the summaries of a column: descriptive statistics, the
//! graphical summary and the normality test. Their numbers come written as the tables write them, so
//! the plain words quote exactly what the reader sees.

use serde_json::Value;

use super::{chance, cutoff, join, list, m, p, share};
use crate::i18n::Lang;
use crate::views::descriptive::{format_statistic, statistic};
use crate::views::explain::unusual_values;
use crate::views::normality::{format_p, p_in_words, significant};
use crate::views::results::{DescriptiveResult, GraphicalSummaryResult, NormalityResult, PValue, Stats, stat};
use crate::views::test_result::render;
use crate::views::tick;
use statlab_data::js;
use statlab_data::regional::Regional;

words! {
    plainSumQuestion: "You asked for a summary of {names}: where the values sit, how much they vary and whether any look out of place.", "Pediste un resumen de {names}: dónde quedan los valores, cuánto varían y si alguno se ve fuera de lugar.";
    plainSumCount: "{name} has {n} values.", "{name} tiene {n} valores.";
    plainSumCountOne: "{name} has only 1 value, too few to say how much its values vary.", "{name} tiene solo 1 valor, muy pocos para saber cuánto varían sus valores.";
    plainSumEmpty: "{name} has no values to summarize.", "{name} no tiene valores que resumir.";
    plainSumMissingOne: "One empty cell was left out.", "Se dejó fuera una celda vacía.";
    plainSumMissing: "{count} empty cells were left out.", "Se dejaron fuera {count} celdas vacías.";
    plainSumCenter: "Their average is {mean}, and their median, the middle value with half the values below it and half above, is {median}.", "Su promedio es {mean}, y su mediana, el valor de en medio, con la mitad de los valores por debajo y la mitad por encima, es {median}.";
    plainSumSpread: "Their standard deviation, the typical distance of a value from the average, is {sd}: the smaller it is, the more alike the values are.", "Su desviación estándar, la distancia típica de un valor al promedio, es {sd}: entre más chica, más parecidos son los valores.";
    plainSumRange: "The middle half of the values lies between {q1} and {q3}, and all of them between {min} and {max}.", "La mitad central de los valores queda entre {q1} y {q3}, y todos entre {min} y {max}.";
    plainSumRangeOnly: "All of them lie between {min} and {max}.", "Todos quedan entre {min} y {max}.";
    plainSumSame: "Every value is the same, so they do not vary at all.", "Todos los valores son iguales, así que no varían nada.";
    plainSumRight: "The average sits well above the median: a few large values pull it up, so the median says better what a typical value is.", "El promedio queda bastante por encima de la mediana: unos cuantos valores grandes lo jalan hacia arriba, así que la mediana dice mejor cómo es un valor típico.";
    plainSumLeft: "The average sits well below the median: a few small values pull it down, so the median says better what a typical value is.", "El promedio queda bastante por debajo de la mediana: unos cuantos valores chicos lo jalan hacia abajo, así que la mediana dice mejor cómo es un valor típico.";
    plainSumHigh: "The largest value, {value}, is far from the rest (an outlier): it may be a mistake in recording or a real change in the process, so find out where it came from before you trust the average.", "El valor más grande, {value}, está lejos del resto (un valor atípico): puede ser un error al anotarlo o un cambio real en el proceso, así que averigua de dónde salió antes de confiar en el promedio.";
    plainSumLow: "The smallest value, {value}, is far from the rest (an outlier): it may be a mistake in recording or a real change in the process, so find out where it came from before you trust the average.", "El valor más chico, {value}, está lejos del resto (un valor atípico): puede ser un error al anotarlo o un cambio real en el proceso, así que averigua de dónde salió antes de confiar en el promedio.";
    plainSumBoth: "The smallest value, {low}, and the largest, {high}, are both far from the rest (outliers): each may be a mistake in recording or a real change in the process, so find out where they came from before you trust the average.", "El valor más chico, {low}, y el más grande, {high}, están lejos del resto (valores atípicos): cada uno puede ser un error al anotarlo o un cambio real en el proceso, así que averigua de dónde salieron antes de confiar en el promedio.";
    plainSumNext: "Next: a histogram, a chart of bars that count the values in each range, shows their shape, and a control chart, which plots them in time order, shows whether the process stayed steady while they were taken; if it did not, these numbers describe a mix of different conditions.", "Siguiente paso: un histograma, una gráfica de barras que cuenta los valores en cada rango, muestra su forma, y una gráfica de control, que los grafica en el orden en que se tomaron, muestra si el proceso se mantuvo estable mientras se tomaban; si no, estos números describen una mezcla de condiciones distintas.";

    plainBellQuestion: "Do the values of {name} follow a bell-shaped curve, with most values near the average and fewer far from it? Many methods lean on that, such as the check of whether a process fits inside its specification.", "¿Siguen los valores de {name} una curva en forma de campana, con la mayoría de los valores cerca del promedio y menos lejos de él? Muchos métodos se apoyan en eso, como el que revisa si un proceso cabe dentro de su especificación.";
    plainBellP: "The p-value, the chance of data at least this far from a bell curve if the process really made one, is {p}: luck alone would give data like these {chance}.", "El valor p, la probabilidad de ver datos al menos así de lejos de una campana si el proceso de verdad la siguiera, es {p}: el puro azar daría datos así {chance}.";
    plainBellPBelow: "The p-value, the chance of data at least this far from a bell curve if the process really made one, is {p}: luck alone would give data like these less often than {chance}.", "El valor p, la probabilidad de ver datos al menos así de lejos de una campana si el proceso de verdad la siguiera, es {p}: el puro azar daría datos así menos de {chance}.";
    plainBellPAbove: "The p-value, the chance of data at least this far from a bell curve if the process really made one, is {p}: data like these are common from a bell curve.", "El valor p, la probabilidad de ver datos al menos así de lejos de una campana si el proceso de verdad la siguiera, es {p}: datos así son comunes con una campana.";
    plainBellNot: "That is rare (below a cutoff of 5 in 100), so the values probably do not follow a bell curve. Before you use a method that needs one, find out why: a mix of two machines or shifts, a drift, or a limit the values can't pass are common causes.", "Eso es raro (menos de un umbral de 5 de cada 100), así que lo más probable es que los valores no sigan una campana. Antes de usar un método que la necesite, averigua por qué: una mezcla de dos máquinas o turnos, una deriva o un límite que los valores no pueden pasar son causas comunes.";
    plainBellFits: "That is not rare, so the data show no sign against a bell curve, though that is not proof the process makes one; the methods that need a bell curve can be used, with the plot as a second look.", "Eso no es raro, así que los datos no muestran señales en contra de una campana, aunque eso no prueba que el proceso siga una; se pueden usar los métodos que la necesitan, con la gráfica como segunda revisión.";
    plainBellLarge: "With this many values even a small departure that doesn't matter in practice shows up, so look at the plot as well: if the points stay close to the straight line, a bell curve is good enough.", "Con tantos valores hasta una diferencia chica, que en la práctica no importa, se nota, así que mira también la gráfica: si los puntos se quedan cerca de la línea recta, la campana alcanza.";
    plainBellFew: "With fewer than 20 values the check only notices large departures, so passing it is weak proof.", "Con menos de 20 valores la prueba solo nota diferencias grandes, así que pasarla es poca prueba.";
    plainBellTooFew: "{name} has too few different values to tell whether they follow a bell curve, with most values near the middle and fewer far out.", "{name} tiene muy pocos valores distintos para saber si siguen una curva en forma de campana, con la mayoría de los valores cerca del centro y menos lejos de él.";
    plainBellPlot: "On the plot, each point is a value; if they follow a bell curve the points lie close to the straight line. Points that bend away at both ends show tails longer or shorter than a bell's, and a steady curve shows values piled up on one side.", "En la gráfica, cada punto es un valor; si siguen una campana, los puntos quedan cerca de la línea recta. Puntos que se doblan en los dos extremos muestran colas más largas o más cortas que las de una campana, y una curva pareja muestra valores amontonados de un lado.";

    plainGsIntervals: "Counting everything the process makes, not only what you measured, its true average is likely between {meanLow} and {meanHigh}, and its true standard deviation between {sdLow} and {sdHigh}.", "Contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que su promedio verdadero esté entre {meanLow} y {meanHigh}, y su desviación estándar verdadera entre {sdLow} y {sdHigh}.";
    plainGsMedian: "Its true median is likely between {low} and {high}.", "Lo más probable es que su mediana verdadera esté entre {low} y {high}.";
    plainGsLikely: "Likely here means {level} confidence: a range worked out this way catches the true value for {share} samples.", "Lo más probable quiere decir aquí {level} de confianza: un rango calculado así atrapa el valor verdadero en {share} muestras.";

    detailsSumMethod: "The mean is the sum of the values over N; StDev is the sample standard deviation, with N − 1 in the divisor; SE Mean = StDev/√N. Q1, the median and Q3 are the quantiles at rank (N + 1)p, interpolated between neighbouring values (Hyndman and Fan's definition 6).", "La media es la suma de los valores entre N; la desv. est. es la desviación estándar muestral, con N − 1 en el divisor; EE de la media = desv. est./√N. Q1, la mediana y Q3 son los cuantiles en el rango (N + 1)p, interpolados entre valores vecinos (la definición 6 de Hyndman y Fan).";
    detailsSumSe: "For {name}: SE Mean = {sd}/√{n} = {se}.", "Para {name}: EE de la media = {sd}/√{n} = {se}.";
    detailsSumFences: "A value is flagged as unusual when it passes Tukey's fences, Q1 − 1.5·IQR and Q3 + 1.5·IQR (IQR = Q3 − Q1); for {name} they are {low} and {high}.", "Un valor se señala como inusual cuando pasa las vallas de Tukey, Q1 − 1.5·RIC y Q3 + 1.5·RIC (RIC = Q3 − Q1); para {name} son {low} y {high}.";
    detailsSumShape: "The shape is called skewed when Pearson's 3(mean − median)/StDev passes ±0.5, with at least 10 values.", "La forma se llama sesgada cuando el 3(media − mediana)/desv. est. de Pearson pasa de ±0.5, con al menos 10 valores.";
    detailsGsMethod: "A² is the Anderson-Darling statistic against a normal with the sample mean and standard deviation; its p-value comes from A*² = A²(1 + 0.75/N + 2.25/N²) by D'Agostino and Stephens's (1986, table 4.9) formulas, and below 0.005 only as a bound. Skewness and kurtosis are the adjusted sample coefficients G1 and G2 (bias corrected; 0 for a normal).", "A² es el estadístico de Anderson-Darling contra una normal con la media y la desviación estándar de la muestra; su valor p sale de A*² = A²(1 + 0.75/N + 2.25/N²) con las fórmulas de D'Agostino y Stephens (1986, tabla 4.9), y por debajo de 0.005 solo como cota. La asimetría y la curtosis son los coeficientes muestrales ajustados G1 y G2 (corregidos por sesgo; 0 en una normal).";
    detailsGsIntervals: "The {level} intervals: for the mean, x̄ ± t·s/√N with N − 1 degrees of freedom; for the standard deviation, from the chi-square distribution, s·√((N − 1)/χ²); for the median, the order statistics around it with the nonlinear interpolation of Hettmansperger and Sheather (1986).", "Los intervalos de {level}: para la media, x̄ ± t·s/√N con N − 1 grados de libertad; para la desviación estándar, de la distribución chi-cuadrada, s·√((N − 1)/χ²); para la mediana, los estadísticos de orden a su alrededor con la interpolación no lineal de Hettmansperger y Sheather (1986).";
    detailsNormAd: "Anderson-Darling: A² = {statistic} weighs the gaps between the data's step function and the fitted normal (mean {mean}, StDev {sd}) more heavily in the tails; its p-value, {p}, comes from A*² = A²(1 + 0.75/N + 2.25/N²) by D'Agostino and Stephens's (1986, table 4.9) formulas, and below 0.005 only as a bound.", "Anderson-Darling: A² = {statistic} pesa las brechas entre la función escalonada de los datos y la normal ajustada (media {mean}, desv. est. {sd}) más en las colas; su valor p, {p}, sale de A*² = A²(1 + 0.75/N + 2.25/N²) con las fórmulas de D'Agostino y Stephens (1986, tabla 4.9), y por debajo de 0.005 solo como cota.";
    detailsNormRj: "Ryan-Joiner: RJ = {statistic} is the correlation between the ordered values and their normal scores Φ⁻¹((i − 3/8)/(N + 1/4)), close to Shapiro-Wilk's W; its p-value, {p}, is interpolated between critical values for 10%, 5% and 1% (Ryan and Joiner's (1976) formulas up to 50 values, their fit for larger samples up to 500, and beyond that Royston's (1993) approximation for Shapiro and Francia's W' = RJ², which keeps each level true to simulation out to 20,000 values), so above 0.10 and below 0.01 it is a bound. Tied values share their average rank, so readings recorded coarsely, with many ties, can pass this test while the Anderson-Darling test rejects them.", "Ryan-Joiner: RJ = {statistic} es la correlación entre los valores ordenados y sus puntajes normales Φ⁻¹((i − 3/8)/(N + 1/4)), cercana a la W de Shapiro-Wilk; su valor p, {p}, se interpola entre valores críticos para 10%, 5% y 1% (las fórmulas de Ryan y Joiner (1976) hasta 50 valores, su ajuste para muestras mayores hasta 500, y después la aproximación de Royston (1993) para la W' de Shapiro y Francia = RJ², que mantiene cada nivel fiel a la simulación hasta 20,000 valores), así que por encima de 0.10 y por debajo de 0.01 es una cota. Los valores empatados comparten su rango promedio, así que lecturas registradas con poca resolución, con muchos empates, pueden pasar esta prueba mientras la prueba de Anderson-Darling las rechaza.";
    detailsNormKs: "Kolmogorov-Smirnov with Lilliefors's correction: KS = {statistic} is the largest gap between the data's step function and the fitted normal (mean {mean}, StDev {sd}); its p-value, {p}, is interpolated in Stephens's table for D* = D(√N − 0.01 + 0.85/√N) with an estimated mean and standard deviation (D'Agostino and Stephens, 1986, table 4.7), and is a bound outside it.", "Kolmogorov-Smirnov con la corrección de Lilliefors: KS = {statistic} es la mayor brecha entre la función escalonada de los datos y la normal ajustada (media {mean}, desv. est. {sd}); su valor p, {p}, se interpola en la tabla de Stephens para D* = D(√N − 0.01 + 0.85/√N) con media y desviación estándar estimadas (D'Agostino y Stephens, 1986, tabla 4.7), y fuera de ella es una cota.";
    detailsNormPlot: "The plot places each value at its median rank (i − 0.3)/(N + 0.4) on a normal probability scale; the line is the fitted normal.", "La gráfica pone cada valor en su rango mediano (i − 0.3)/(N + 0.4) sobre una escala de probabilidad normal; la línea es la normal ajustada.";
    detailsNormNull: "The test's null hypothesis is that the data come from a normal distribution; a p-value below α (usually 0.05) rejects it.", "La hipótesis nula de la prueba es que los datos vienen de una distribución normal; un valor p menor que α (por lo general 0.05) la rechaza.";
}

fn s(text: String) -> Value {
    Value::String(text)
}

/// One column's numbers, written as its table writes them.
pub struct Column {
    pub name: String,
    pub n: f64,
    pub missing: f64,
    pub mean: Option<String>,
    pub median: Option<String>,
    pub sd: Option<String>,
    pub q1: Option<String>,
    pub q3: Option<String>,
    pub min: Option<String>,
    pub max: Option<String>,
    /// Pearson's 3 (mean − median) / StDev, for the shape.
    pub skew: Option<f64>,
    pub high: Option<String>,
    pub low: Option<String>,
    pub same: bool,
}

/// A column of descriptive statistics, as the table writes it.
pub fn column(name: &str, stats: &Stats, decimals: f64, regional: Regional) -> Column {
    let get = |key: &str| stat(stats, key);
    let show = |key: &str| get(key).map(|value| statistic(Some(value), decimals, regional));
    let unusual = unusual_values(stats);
    let skew = match (get("Mean"), get("Median"), get("StDev")) {
        (Some(mean), Some(median), Some(sd)) if sd > 0.0 => Some(3.0 * (mean - median) / sd),
        _ => None,
    };
    Column {
        name: name.to_owned(),
        n: get("N").unwrap_or(0.0),
        missing: get("N*").unwrap_or(0.0),
        mean: show("Mean"),
        median: show("Median"),
        sd: show("StDev"),
        q1: show("Q1"),
        q3: show("Q3"),
        min: show("Minimum"),
        max: show("Maximum"),
        skew,
        high: unusual.high.and(show("Maximum")),
        low: unusual.low.and(show("Minimum")),
        same: get("StDev") == Some(0.0),
    }
}

fn count(value: f64) -> Value {
    s(js::number_to_string(value))
}

/// What one column's numbers say, a paragraph.
pub fn column_paragraph(c: &Column) -> Value {
    let name = || s(c.name.clone());
    let mut said = Vec::new();
    if c.n == 0.0 {
        said.push(m("plainSumEmpty", &[("name", name())]));
    } else if c.n == 1.0 {
        said.push(m("plainSumCountOne", &[("name", name())]));
    } else {
        said.push(m("plainSumCount", &[("name", name()), ("n", count(c.n))]));
    }
    if c.missing == 1.0 {
        said.push(p("plainSumMissingOne"));
    } else if c.missing > 1.0 {
        said.push(m("plainSumMissing", &[("count", count(c.missing))]));
    }
    if c.n < 2.0 {
        return join(said);
    }
    if let (Some(mean), Some(median)) = (&c.mean, &c.median) {
        said.push(m("plainSumCenter", &[("mean", s(mean.clone())), ("median", s(median.clone()))]));
    }
    if c.same {
        said.push(p("plainSumSame"));
        return join(said);
    }
    if let Some(sd) = &c.sd {
        said.push(m("plainSumSpread", &[("sd", s(sd.clone()))]));
    }
    match (&c.q1, &c.q3, &c.min, &c.max) {
        (Some(q1), Some(q3), Some(min), Some(max)) => {
            said.push(m("plainSumRange", &[("q1", s(q1.clone())), ("q3", s(q3.clone())), ("min", s(min.clone())), ("max", s(max.clone()))]))
        }
        (_, _, Some(min), Some(max)) => said.push(m("plainSumRangeOnly", &[("min", s(min.clone())), ("max", s(max.clone()))])),
        _ => {}
    }
    if c.n >= 10.0 {
        match c.skew {
            Some(skew) if skew > 0.5 => said.push(p("plainSumRight")),
            Some(skew) if skew < -0.5 => said.push(p("plainSumLeft")),
            _ => {}
        }
    }
    match (&c.low, &c.high) {
        (Some(low), Some(high)) => said.push(m("plainSumBoth", &[("low", s(low.clone())), ("high", s(high.clone()))])),
        (None, Some(value)) => said.push(m("plainSumHigh", &[("value", s(value.clone()))])),
        (Some(value), None) => said.push(m("plainSumLow", &[("value", s(value.clone()))])),
        (None, None) => {}
    }
    join(said)
}

/// The details of a column's statistics: the method, its standard error and its fences.
fn column_details(rows: &[(&str, &Stats, f64)], regional: Regional) -> Vec<Value> {
    let mut details = vec![p("detailsSumMethod")];
    let mut worked = Vec::new();
    for (name, stats, decimals) in rows {
        let get = |key: &str| stat(stats, key);
        let show = |value: f64| format_statistic(Some(value), false, *decimals, regional);
        if let (Some(sd), Some(n), Some(se)) = (get("StDev"), get("N"), get("SE Mean"))
            && n > 1.0
        {
            worked.push(m("detailsSumSe", &[("name", s((*name).to_owned())), ("sd", s(show(sd))), ("n", count(n)), ("se", s(show(se)))]));
        }
        let unusual = unusual_values(stats);
        if let (true, Some(q1), Some(q3)) = (unusual.high.is_some() || unusual.low.is_some(), get("Q1"), get("Q3")) {
            let iqr = q3 - q1;
            worked.push(m(
                "detailsSumFences",
                &[("name", s((*name).to_owned())), ("low", s(show(q1 - 1.5 * iqr))), ("high", s(show(q3 + 1.5 * iqr)))],
            ));
        }
    }
    details.extend(worked);
    details.push(p("detailsSumShape"));
    details
}

fn names(names: Vec<String>) -> Value {
    list(names.into_iter().map(s).collect())
}

/// Descriptive statistics: the question, a paragraph a column, and what to do next.
pub fn descriptive_story(result: &DescriptiveResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![m("plainSumQuestion", &[("names", names(result.rows.iter().map(|row| row.name.clone()).collect()))])];
    plain.extend(result.rows.iter().map(|row| column_paragraph(&column(&row.name, &row.stats, row.decimals, regional))));
    plain.push(p("plainSumNext"));
    let rows: Vec<(&str, &Stats, f64)> = result.rows.iter().map(|row| (row.name.as_str(), &row.stats, row.decimals)).collect();
    let details = vec![join(column_details(&rows, regional))];
    (render(&plain, 0.0, regional, lang), render(&details, 0.0, regional, lang))
}

/// Whether a bell curve fits, from a p-value that may be a bound, a paragraph.
fn bell_answer(pv: &PValue, n: f64, regional: Regional, lang: Lang) -> Vec<Value> {
    let words = s(p_in_words(pv, regional, lang));
    let mut said = vec![match pv.bound.as_deref() {
        Some("<") => m("plainBellPBelow", &[("p", words), ("chance", cutoff(pv.value))]),
        Some(">") => m("plainBellPAbove", &[("p", words)]),
        _ => m("plainBellP", &[("p", words), ("chance", chance(pv.value))]),
    }];
    if significant(pv) {
        said.push(p("plainBellNot"));
        if n > 500.0 {
            said.push(p("plainBellLarge"));
        }
    } else {
        said.push(p("plainBellFits"));
        if n < 20.0 {
            said.push(p("plainBellFew"));
        }
    }
    said
}

/// The graphical summary: each column's numbers, whether a bell curve fits and the likely ranges.
pub fn graphical_summary_story(result: &GraphicalSummaryResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![m("plainSumQuestion", &[("names", names(result.rows.iter().map(|row| row.name.clone()).collect()))])];
    let level = s(tick(result.confidence * 100.0, 0.0, regional) + "%");
    let mut intervals = false;
    for row in &result.rows {
        let c = column(&row.name, &row.stats, row.decimals, regional);
        plain.push(column_paragraph(&c));
        let n = stat(&row.stats, "N").unwrap_or(0.0);
        let mut more = Vec::new();
        match &row.p {
            Some(pv) if n >= 3.0 && !c.same => {
                more.push(m("plainBellQuestion", &[("name", s(row.name.clone()))]));
                more.extend(bell_answer(pv, n, regional, lang));
            }
            _ => {}
        }
        let get = |key: &str| stat(&row.stats, key).map(|value| s(statistic(Some(value), row.decimals, regional)));
        if let (Some(mean_low), Some(mean_high), Some(sd_low), Some(sd_high)) =
            (get("Mean lower"), get("Mean upper"), get("StDev lower"), get("StDev upper"))
        {
            more.push(m("plainGsIntervals", &[("meanLow", mean_low), ("meanHigh", mean_high), ("sdLow", sd_low), ("sdHigh", sd_high)]));
            if let (Some(low), Some(high)) = (get("Median lower"), get("Median upper")) {
                more.push(m("plainGsMedian", &[("low", low), ("high", high)]));
            }
            if !intervals {
                more.push(m("plainGsLikely", &[("level", level.clone()), ("share", share(result.confidence))]));
                intervals = true;
            }
        }
        if !more.is_empty() {
            plain.push(join(more));
        }
    }
    plain.push(p("plainSumNext"));
    let rows: Vec<(&str, &Stats, f64)> = result.rows.iter().map(|row| (row.name.as_str(), &row.stats, row.decimals)).collect();
    let details = vec![join(column_details(&rows, regional)), p("detailsGsMethod"), m("detailsGsIntervals", &[("level", level)])];
    (render(&plain, 0.0, regional, lang), render(&details, 0.0, regional, lang))
}

/// The normality test: the question, the answer with how sure it is, and how to read the plot.
pub fn normality_story(result: &NormalityResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let name = s(result.name.clone());
    let mut plain = Vec::new();
    match (&result.p, result.statistic) {
        (Some(pv), Some(_)) if result.n >= 3.0 => {
            let mut said = vec![m("plainBellQuestion", &[("name", name.clone())])];
            said.extend(bell_answer(pv, result.n, regional, lang));
            plain.push(join(said));
            plain.push(p("plainBellPlot"));
        }
        _ => plain.push(m("plainBellTooFew", &[("name", name)])),
    }
    let show = |value: Option<f64>| s(statistic(value, result.decimals, regional));
    let values = [
        ("statistic", s(result.statistic.map_or("*".to_owned(), |value| tick(value, 3.0, regional)))),
        ("p", s(format_p(result.p.as_ref(), regional))),
        ("mean", show(result.mean)),
        ("sd", show(result.stdev)),
    ];
    let key = match result.test.as_str() {
        "ad" => "detailsNormAd",
        "rj" => "detailsNormRj",
        _ => "detailsNormKs",
    };
    let details = vec![join(vec![m(key, &values), p("detailsNormNull")]), p("detailsNormPlot")];
    (render(&plain, 0.0, regional, lang), render(&details, 0.0, regional, lang))
}
