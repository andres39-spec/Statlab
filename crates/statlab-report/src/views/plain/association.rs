//! In plain words and The details for correlation, covariance, the outlier tests and the
//! goodness-of-fit test for Poisson (P2c). The reader writes them into the saved result.

use serde_json::{Value, json};

use super::basic::sample_name;
use super::{alpha_of, chance, cutoff, join, m, num, p, p_detail, p_value, share};

words! {
    plainAssocCorrelationAsk: "You asked whether {a} and {b} move together.", "Preguntaste si {a} y {b} se mueven juntos.";
    plainAssocCorrelationSeen: "Over the {n} rows that have both, their correlation, a number from -1 to 1 that says how closely the two move together along a straight line, is {r}: {strength}, {direction}.", "En las {n} filas que tienen los dos, su correlación, un número de -1 a 1 que dice qué tanto se mueven juntos siguiendo una línea recta, es {r}: {strength}, {direction}.";
    plainAssocRankSeen: "Over the {n} rows that have both, their rank correlation, a number from -1 to 1 that says how closely the two move together in one direction, straight or curved, is {r}: {strength}, {direction}.", "En las {n} filas que tienen los dos, su correlación de rangos, un número de -1 a 1 que dice qué tanto se mueven juntos en una misma dirección, en línea recta o en curva, es {r}: {strength}, {direction}.";
    plainAssocNone: "almost no pattern", "casi ningún patrón";
    plainAssocWeak: "a weak pattern", "un patrón débil";
    plainAssocModerate: "a moderate pattern", "un patrón moderado";
    plainAssocStrong: "a strong pattern", "un patrón fuerte";
    plainAssocVeryStrong: "a very strong pattern", "un patrón muy fuerte";
    plainAssocUp: "where one tends to be high when the other is high", "en el que uno tiende a ser alto cuando el otro es alto";
    plainAssocDown: "where one tends to be low when the other is high", "en el que uno tiende a ser bajo cuando el otro es alto";
    plainAssocFlat: "with no clear direction", "sin una dirección clara";
    plainAssocYes: "So the answer is yes: the data give good reason to conclude that they move together in everything the process makes, not only in these rows.", "Así que la respuesta es sí: los datos dan buenas razones para concluir que se mueven juntos en todo lo que hace el proceso, no solo en estas filas.";
    plainAssocNo: "But these data can't tell whether they really move together: a pattern this weak could come from luck alone.", "Pero estos datos no alcanzan para saber si de verdad se mueven juntos: un patrón así de débil podría deberse solo al azar.";
    plainAssocHowSure: "How sure is that? The p-value tells you: it is the chance of a pattern at least this strong from luck alone, if the two did not move together at all. Here it is {p}, so luck alone would give one {chance}.", "¿Qué tan seguro es eso? El valor p te lo dice: es la probabilidad de ver un patrón al menos así de fuerte solo por azar, si los dos no se movieran juntos en absoluto. Aquí es {p}, así que el puro azar daría uno así {chance}.";
    plainAssocBelow: "You chose a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck). This is rarer than that, so luck is a poor explanation.", "Elegiste un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar). Esto es más raro, así que el azar no lo explica bien.";
    plainAssocAbove: "You chose a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck). This is not that rare, so luck could explain it. That does not prove they are unrelated; it only means these data are not enough to tell.", "Elegiste un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar). Esto no es tan raro, así que el azar podría explicarlo. Eso no prueba que no tengan relación; solo quiere decir que estos datos no alcanzan para saberlo.";
    plainAssocRange: "Counting everything the process makes, the true value is likely between {lower} and {upper}. Likely here means {level} confidence: a range worked out this way catches the true value for {share} samples.", "Contando todo lo que hace el proceso, lo más probable es que el valor verdadero esté entre {lower} y {upper}. Lo más probable quiere decir aquí {level} de confianza: un rango calculado así atrapa el valor verdadero en {share} muestras.";
    plainAssocNoPair: "{a} and {b} share too few rows, or one of them has no spread, so there is nothing to measure.", "{a} y {b} comparten muy pocas filas, o uno de ellos no varía, así que no hay nada que medir.";
    plainAssocCause: "Moving together is not the same as one causing the other: a third thing, such as the time of day or the batch of material, can drive both.", "Moverse juntos no es lo mismo que uno cause al otro: una tercera cosa, como la hora del día o el lote de material, puede mover a los dos.";
    plainAssocStraight: "This number sees only straight-line patterns, and a few far-off points can fool it; a scatterplot of the two shows a curve or such points at a glance.", "Este número solo ve patrones en línea recta, y unos cuantos puntos alejados pueden engañarlo; una gráfica de dispersión de los dos te muestra de un vistazo una curva o esos puntos.";
    plainAssocRanks: "This version first puts each column's values in order and uses their places, so far-off values matter less, and a steady curve counts as fully as a straight line.", "Esta versión primero ordena los valores de cada columna y usa sus lugares, así que los valores alejados pesan menos, y una curva constante cuenta igual que una línea recta.";
    plainAssocNext: "Next: plot the two against each other, and before changing one to move the other, confirm the link with a planned trial.", "Siguiente paso: grafica uno contra el otro, y antes de cambiar uno para mover al otro, confirma la relación con una prueba planeada.";

    plainAssocCovarianceWhat: "Covariance says whether two columns move together: it is above 0 when one tends to be high when the other is high, and below 0 when one tends to be low when the other is high.", "La covarianza dice si dos columnas se mueven juntas: es mayor que 0 cuando una tiende a ser alta cuando la otra es alta, y menor que 0 cuando una tiende a ser baja cuando la otra es alta.";
    plainAssocCovariancePair: "{a} with {b}: {value}, so they tend to move {way}.", "{a} con {b}: {value}, así que tienden a moverse {way}.";
    plainAssocSameWay: "the same way", "en el mismo sentido";
    plainAssocOppositeWays: "in opposite ways", "en sentidos opuestos";
    plainAssocNoWay: "independently", "por separado";
    plainAssocCovarianceUnits: "Its size depends on the units of both columns (change grams to kilograms and it shrinks a thousand times), so it cannot tell how strong a pattern is.", "Su tamaño depende de las unidades de las dos columnas (cambia gramos por kilogramos y se hace mil veces más chica), así que no dice qué tan fuerte es un patrón.";
    plainAssocCovarianceDiagonal: "Down the diagonal, each column is paired with itself, which measures its own spread.", "En la diagonal, cada columna va con ella misma, y eso mide su propia dispersión.";
    plainAssocCovarianceNext: "Next: Stat › Basic Statistics › Correlation puts the same patterns on a scale from -1 to 1, which tells how strongly each pair moves together.", "Siguiente paso: Estadísticas › Estadística básica › Correlación pone los mismos patrones en una escala de -1 a 1, que dice qué tanto se mueve junta cada pareja.";

    plainAssocOutlierAsk: "You asked whether the {side} value of {name}, {value} in row {row}, is an outlier: a value so far from the rest that it likely came from something different, such as a typing error, a different part or a fault.", "Preguntaste si el valor {side} de {name}, {value} en la fila {row}, es atípico: un valor tan lejos del resto que probablemente vino de algo distinto, como un error al capturar, otra pieza o una falla.";
    plainAssocSmallest: "smallest", "más chico";
    plainAssocLargest: "largest", "más grande";
    plainAssocOutlierYes: "So the answer is yes: the data give good reason to treat it as an outlier.", "Así que la respuesta es sí: los datos dan buenas razones para tratarlo como atípico.";
    plainAssocOutlierNo: "These data can't show that it is one: a value this far out could come from luck alone.", "Estos datos no alcanzan para mostrar que lo sea: un valor así de alejado podría deberse solo al azar.";
    plainAssocOutlierHowSure: "The p-value is the chance that a value at least this far out turns up from luck alone, if every value came from the same steady process. Here it is {p}, so luck alone would give one {chance}.", "El valor p es la probabilidad de que salga un valor al menos así de alejado solo por azar, si todos los valores vinieran del mismo proceso estable. Aquí es {p}, así que el puro azar daría uno así {chance}.";
    plainAssocOutlierBound: "When either end is tested, this chance is a little higher than the true one, so the test leans toward keeping the value.", "Cuando se prueban los dos extremos, esta probabilidad es un poco mayor que la verdadera, así que la prueba tiende a conservar el valor.";
    plainAssocOutlierCutoff: "Your cutoff is {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "Tu umbral es de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainAssocOutlierNoTest: "{name} has too few values to test.", "{name} tiene muy pocos valores para probarlo.";
    plainAssocOutlierBell: "The test assumes that, apart from the suspect value, the values follow a bell-shaped curve: most values near the average and fewer far from it. A histogram, a chart of bars that count the values in each range, shows whether they do.", "La prueba supone que, aparte del valor sospechoso, los valores siguen una curva en forma de campana: la mayoría de los valores cerca del promedio y menos lejos de él. Un histograma, una gráfica de barras que cuenta los valores en cada rango, te muestra si es así.";
    plainAssocDixonNear: "By design, this version measures the gap past the suspect value's nearest neighbor, so two suspects side by side do not hide each other.", "A propósito, esta versión mide el hueco más allá del vecino más cercano del valor sospechoso, para que dos sospechosos juntos no se escondan uno al otro.";
    plainAssocDixonFarOne: "It also leaves out the value at the other end, so a suspect there does not hide this one.", "También deja fuera el valor del otro extremo, para que un sospechoso ahí no esconda a este.";
    plainAssocDixonFar: "It also leaves out the {count} values at the other end, so suspects there do not hide this one.", "También deja fuera los {count} valores del otro extremo, para que los sospechosos ahí no escondan a este.";
    plainAssocOutlierNextFound: "Next: find out what happened in that row before you drop it. A far-off value with a cause teaches you about the process; one with no cause found stays in the data.", "Siguiente paso: averigua qué pasó en esa fila antes de quitarla. Un valor alejado con una causa te enseña algo del proceso; uno sin causa encontrada se queda en los datos.";
    plainAssocOutlierNextNone: "Next: keep the value; nothing here shows that it does not belong.", "Siguiente paso: conserva el valor; nada aquí muestra que no pertenezca.";

    plainAssocPoissonAsk: "You asked whether the counts in {name} behave like events that happen at random, one independent of the next, at a steady average rate (like typing errors on a page): what is called a Poisson pattern.", "Preguntaste si los conteos de {name} se comportan como sucesos que pasan al azar, uno independiente del siguiente, a un ritmo promedio constante (como los errores de captura en una página): lo que se llama un patrón de Poisson.";
    plainAssocPoissonSeen: "Their average is {mean}, and the table compares how often each count turned up with how often such events would give it.", "Su promedio es {mean}, y la tabla compara cuántas veces salió cada conteo con cuántas veces lo darían sucesos así.";
    plainAssocPoissonHistorical: "Their average is {mean}, measured here against a past average of {lambda}; the table compares how often each count turned up with how often such events would give it.", "Su promedio es {mean}, comparado aquí con un promedio anterior de {lambda}; la tabla compara cuántas veces salió cada conteo con cuántas veces lo darían sucesos así.";
    plainAssocPoissonNo: "So the answer is no: the data give good reason to conclude that the counts do not behave that way. They bunch up or spread out more than random events would, which often means a cause that comes and goes.", "Así que la respuesta es no: los datos dan buenas razones para concluir que los conteos no se comportan así. Se amontonan o se dispersan más de lo que lo harían sucesos al azar, y eso suele indicar una causa que va y viene.";
    plainAssocPoissonYes: "These data give no reason to doubt it: the counts are close enough to what such events give.", "Estos datos no dan razón para dudarlo: los conteos se acercan lo suficiente a lo que dan sucesos así.";
    plainAssocPoissonHowSure: "The p-value is the chance of counts at least this far from that pattern from luck alone, if they did follow it. Here it is {p}, so luck alone would give counts like these {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de ver conteos al menos así de lejos de ese patrón solo por azar, si de verdad lo siguieran. Aquí es {p}, así que el puro azar daría conteos así {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainAssocPoissonNotProof: "That does not prove they follow it; a small sample can miss a difference.", "Eso no prueba que lo sigan; una muestra pequeña puede no notar una diferencia.";
    plainAssocPoissonNoTest: "There are too few groups of counts to test.", "Hay muy pocos grupos de conteos para probarlo.";
    plainAssocPoissonSmall: "Some groups expect fewer than 5 counts, which makes this check rough; more data make it firmer.", "Algunos grupos esperan menos de 5 conteos, y eso vuelve tosca esta revisión; con más datos se vuelve más firme.";
    plainAssocPoissonNextNo: "Next: charts for counts (the C and U charts) take this pattern for granted, so look for the cause of the extra bunching before you chart these counts.", "Siguiente paso: las gráficas de conteos (las gráficas C y U) dan este patrón por hecho, así que busca la causa del amontonamiento antes de graficar estos conteos.";
    plainAssocPoissonNextYes: "Next: a C chart or U chart can watch these counts over time.", "Siguiente paso: una gráfica C o U puede vigilar estos conteos con el tiempo.";

    detailsAssocPearson: "Pearson's r = Σ(x − x̄)(y − ȳ)/√(Σ(x − x̄)²·Σ(y − ȳ)²) = {r} for {a} and {b} over n = {n} rows; the test of H₀: ρ = 0 takes t = r√(n − 2)/√(1 − r²) with n − 2 degrees of freedom, p = {p}; the interval is tanh(atanh r ± z*/√(n − 3)).", "La r de Pearson = Σ(x − x̄)(y − ȳ)/√(Σ(x − x̄)²·Σ(y − ȳ)²) = {r} para {a} y {b} con n = {n} filas; la prueba de H₀: ρ = 0 toma t = r√(n − 2)/√(1 − r²) con n − 2 grados de libertad, p = {p}; el intervalo es tanh(atanh r ± z*/√(n − 3)).";
    detailsAssocSpearman: "Spearman's ρ = Pearson's r on the ranks (ties given their average rank) = {r} for {a} and {b} over n = {n} rows; the test of H₀: ρ = 0 takes t = r√(n − 2)/√(1 − r²) with n − 2 degrees of freedom, p = {p}; the interval is Fisher's z with Bonett and Wright's standard error, tanh(atanh r ± z*·√((1 + r²/2)/(n − 3))).", "La ρ de Spearman = la r de Pearson sobre los rangos (los empates con su rango promedio) = {r} para {a} y {b} con n = {n} filas; la prueba de H₀: ρ = 0 toma t = r√(n − 2)/√(1 − r²) con n − 2 grados de libertad, p = {p}; el intervalo es la z de Fisher con el error estándar de Bonett y Wright, tanh(atanh r ± z*·√((1 + r²/2)/(n − 3))).";
    detailsAssocCorrelationReference: "Assumes independent pairs; Pearson's test assumes the pairs bivariate normal, and measures linear association only. Reference: Fisher (1921), Metron 1, 3–32; Bonett and Wright (2000), Psychometrika 65, 23–28.", "Supone pares independientes; la prueba de Pearson supone los pares normales bivariados y mide solo asociación lineal. Referencia: Fisher (1921), Metron 1, 3–32; Bonett y Wright (2000), Psychometrika 65, 23–28.";
    detailsAssocCovariance: "s_xy = Σ(x − x̄)(y − ȳ)/(n − 1) over the rows where both have a value; the diagonal is each column's s², and r = s_xy/(s_x·s_y). Reference: Montgomery and Runger, Applied Statistics and Probability for Engineers, section 5-2.", "s_xy = Σ(x − x̄)(y − ȳ)/(n − 1) en las filas donde ambas tienen valor; la diagonal es la s² de cada columna, y r = s_xy/(s_x·s_y). Referencia: Montgomery y Runger, Applied Statistics and Probability for Engineers, sección 5-2.";
    detailsAssocGrubbs: "Grubbs' test for {name}: G = max|x − x̄|/s = {g} (n = {n}, x̄ = {mean}, s = {sd}); with t² = n(n − 2)G²/((n − 1)² − nG²), one end's p-value is min(1, n·P(T > t)) for Student's t with n − 2 degrees of freedom, doubled for either end: p = {p}.", "Prueba de Grubbs para {name}: G = max|x − x̄|/s = {g} (n = {n}, x̄ = {mean}, s = {sd}); con t² = n(n − 2)G²/((n − 1)² − nG²), el valor p de un extremo es min(1, n·P(T > t)) para la t de Student con n − 2 grados de libertad, el doble para cualquiera de los dos: p = {p}.";
    detailsAssocDixon: "Dixon's {ratio} for {name} = {r} (n = {n}); its p-value is the exact chance of a larger ratio from normal data, a double integral over the order statistics, and for either end twice the larger end's, a bound slightly above the exact chance: p = {p}.", "La {ratio} de Dixon para {name} = {r} (n = {n}); su valor p es la probabilidad exacta de una razón mayor con datos normales, una integral doble sobre los estadísticos de orden, y para cualquiera de los dos extremos el doble del mayor, una cota un poco arriba de la probabilidad exacta: p = {p}.";
    detailsAssocOutlierReference: "Assumes the values, apart from the suspect one, are a normal sample. Reference: Grubbs (1969), Technometrics 11, 1–21; Dixon (1950), Annals of Mathematical Statistics 21, 488–506, and (1951) 22, 68–78.", "Supone que los valores, aparte del sospechoso, son una muestra normal. Referencia: Grubbs (1969), Technometrics 11, 1–21; Dixon (1950), Annals of Mathematical Statistics 21, 488–506, y (1951) 22, 68–78.";
    detailsAssocPoisson: "λ = {lambda}; χ² = Σ(O − E)²/E = {statistic} over the {k} categories, with {df} degrees of freedom (categories minus 1, and 1 more when λ is the sample mean): p = {p}, at α = 0.05.", "λ = {lambda}; χ² = Σ(O − E)²/E = {statistic} en las {k} categorías, con {df} grados de libertad (categorías menos 1, y 1 más cuando λ es la media de la muestra): p = {p}, con α = 0.05.";
    detailsAssocPoissonReference: "Assumes independent counts; the chi-square approximation wants expected counts of about 5 or more. Reference: Montgomery and Runger, section 9-7.", "Supone conteos independientes; la aproximación chi-cuadrada pide conteos esperados de 5 o más. Referencia: Montgomery y Runger, sección 9-7.";
}

/// A column's name by index.
fn column(meta: &Value, index: usize) -> Value {
    match meta["names"].get(index).or_else(|| meta["columns"].get(index)) {
        Some(Value::String(name)) => json!(name),
        _ => p("testSample"),
    }
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// How strong a correlation is, in words.
fn strength(r: f64) -> Value {
    p(match r.abs() {
        r if r < 0.1 => "plainAssocNone",
        r if r < 0.3 => "plainAssocWeak",
        r if r < 0.5 => "plainAssocModerate",
        r if r < 0.8 => "plainAssocStrong",
        _ => "plainAssocVeryStrong",
    })
}

/// In plain words and The details of correlation, covariance, an outlier test or the Poisson fit.
pub fn association_story(test: &str, meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let alpha = alpha_of(level);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    match test {
        "correlation" => {
            let spearman = meta["method"].as_str() == Some("spearman");
            let mut any = false;
            for pair in value["pairs"].as_array().into_iter().flatten() {
                let (i, j) = (pair["first"].as_u64().unwrap_or(0) as usize, pair["second"].as_u64().unwrap_or(1) as usize);
                let (a, b) = (column(meta, i), column(meta, j));
                let Some(r) = pair["r"].as_f64() else {
                    plain.push(m("plainAssocNoPair", &[("a", a), ("b", b)]));
                    continue;
                };
                any = true;
                let direction = p(match r {
                    r if r.abs() < 0.1 => "plainAssocFlat",
                    r if r > 0.0 => "plainAssocUp",
                    _ => "plainAssocDown",
                });
                let mut opening = vec![
                    m("plainAssocCorrelationAsk", &[("a", a.clone()), ("b", b.clone())]),
                    m(
                        if spearman { "plainAssocRankSeen" } else { "plainAssocCorrelationSeen" },
                        &[
                            ("n", n("count", &pair["N"])),
                            ("r", n("fixed4", &pair["r"])),
                            ("strength", strength(r)),
                            ("direction", direction),
                        ],
                    ),
                ];
                if let Some(pv) = pair["p"].as_f64() {
                    let below = pv < alpha;
                    opening.push(p(if below { "plainAssocYes" } else { "plainAssocNo" }));
                    plain.push(join(opening));
                    plain.push(join(vec![
                        m("plainAssocHowSure", &[("p", p_value(pv)), ("chance", chance(pv))]),
                        m(if below { "plainAssocBelow" } else { "plainAssocAbove" }, &[("cutoff", cutoff(alpha))]),
                    ]));
                } else {
                    plain.push(join(opening));
                }
                if let (Some(_), Some(_)) = (pair["lower"].as_f64(), pair["upper"].as_f64()) {
                    plain.push(m(
                        "plainAssocRange",
                        &[
                            ("lower", n("fixed4", &pair["lower"])),
                            ("upper", n("fixed4", &pair["upper"])),
                            ("level", num("percent", level)),
                            ("share", share(level)),
                        ],
                    ));
                }
                details.push(m(
                    if spearman { "detailsAssocSpearman" } else { "detailsAssocPearson" },
                    &[
                        ("r", n("fixed4", &pair["r"])),
                        ("a", a),
                        ("b", b),
                        ("n", n("count", &pair["N"])),
                        ("p", p_detail(pair["p"].as_f64(), level)),
                    ],
                ));
            }
            if any {
                plain.push(join(vec![p("plainAssocCause"), p(if spearman { "plainAssocRanks" } else { "plainAssocStraight" })]));
                plain.push(p("plainAssocNext"));
            }
            details.push(p("detailsAssocCorrelationReference"));
        }
        "covariance" => {
            let mut pairs = vec![p("plainAssocCovarianceWhat")];
            let matrix = value["matrix"].as_array().cloned().unwrap_or_default();
            for (i, row) in matrix.iter().enumerate() {
                for (j, cell) in row.as_array().into_iter().flatten().enumerate().take(i) {
                    let Some(covariance) = cell.as_f64() else { continue };
                    let way = p(match covariance {
                        c if c > 0.0 => "plainAssocSameWay",
                        c if c < 0.0 => "plainAssocOppositeWays",
                        _ => "plainAssocNoWay",
                    });
                    pairs.push(m(
                        "plainAssocCovariancePair",
                        &[("a", column(meta, i)), ("b", column(meta, j)), ("value", n("sig6", cell)), ("way", way)],
                    ));
                }
            }
            plain.push(join(pairs));
            plain.push(join(vec![p("plainAssocCovarianceUnits"), p("plainAssocCovarianceDiagonal")]));
            plain.push(p("plainAssocCovarianceNext"));
            details.push(p("detailsAssocCovariance"));
        }
        "outlier" => {
            let samples = value["samples"].as_array().cloned().unwrap_or_default();
            let count = samples.len();
            let method = meta["method"].as_str().unwrap_or("grubbs");
            let ratio = match method {
                "r10" => Some(("r₁₀", 1, 0)),
                "r11" => Some(("r₁₁", 1, 1)),
                "r12" => Some(("r₁₂", 1, 2)),
                "r20" => Some(("r₂₀", 2, 0)),
                "r21" => Some(("r₂₁", 2, 1)),
                "r22" => Some(("r₂₂", 2, 2)),
                _ => None,
            };
            let either = !matches!(meta["alternative"].as_str(), Some("smallest" | "largest"));
            let mut found = false;
            for (index, sample) in samples.iter().enumerate() {
                let name = sample_name(meta, index, count);
                let Some(pv) = sample["p"].as_f64() else {
                    plain.push(m("plainAssocOutlierNoTest", &[("name", name)]));
                    continue;
                };
                let below = pv < alpha;
                found |= below;
                let side = p(if sample["side"].as_str() == Some("smallest") { "plainAssocSmallest" } else { "plainAssocLargest" });
                plain.push(join(vec![
                    m(
                        "plainAssocOutlierAsk",
                        &[
                            ("side", side),
                            ("name", name.clone()),
                            ("value", n("data", &sample["value"])),
                            ("row", num("count", sample["row"].as_f64().unwrap_or(f64::NAN) + 1.0)),
                        ],
                    ),
                    p(if below { "plainAssocOutlierYes" } else { "plainAssocOutlierNo" }),
                ]));
                let mut sure = vec![m("plainAssocOutlierHowSure", &[("p", p_value(pv)), ("chance", chance(pv))])];
                if either && ratio.is_some() {
                    sure.push(p("plainAssocOutlierBound"));
                }
                sure.push(m("plainAssocOutlierCutoff", &[("cutoff", cutoff(alpha))]));
                plain.push(join(sure));
                details.push(match ratio {
                    Some((symbol, _, _)) => m(
                        "detailsAssocDixon",
                        &[
                            ("ratio", json!(symbol)),
                            ("name", name),
                            ("r", n("fixed3", &sample["r"])),
                            ("n", n("count", &sample["N"])),
                            ("p", p_detail(Some(pv), level)),
                        ],
                    ),
                    None => m(
                        "detailsAssocGrubbs",
                        &[
                            ("name", name),
                            ("g", n("fixed3", &sample["G"])),
                            ("n", n("count", &sample["N"])),
                            ("mean", n("stat", &sample["mean"])),
                            ("sd", n("stat", &sample["stdev"])),
                            ("p", p_detail(Some(pv), level)),
                        ],
                    ),
                });
            }
            let mut leans = vec![p("plainAssocOutlierBell")];
            if let Some((_, near, far)) = ratio {
                if near == 2 {
                    leans.push(p("plainAssocDixonNear"));
                }
                match far {
                    0 => {}
                    1 => leans.push(p("plainAssocDixonFarOne")),
                    far => leans.push(m("plainAssocDixonFar", &[("count", num("count", far as f64))])),
                }
            }
            plain.push(join(leans));
            plain.push(p(if found { "plainAssocOutlierNextFound" } else { "plainAssocOutlierNextNone" }));
            details.push(p("detailsAssocOutlierReference"));
        }
        "poisson-fit" => {
            let name = column(meta, 0);
            let historical = meta["historical"].is_number();
            let seen = if historical {
                m("plainAssocPoissonHistorical", &[("mean", n("fixed4", &value["mean"])), ("lambda", n("number", &value["lambda"]))])
            } else {
                m("plainAssocPoissonSeen", &[("mean", n("fixed4", &value["mean"]))])
            };
            let mut opening = vec![m("plainAssocPoissonAsk", &[("name", name)]), seen];
            let categories = value["categories"].as_array().cloned().unwrap_or_default();
            let small = categories.iter().filter(|category| category["expected"].as_f64().is_some_and(|e| e < 5.0)).count();
            let poor = match value["p"].as_f64() {
                Some(pv) => {
                    let below = pv < 0.05;
                    opening.push(p(if below { "plainAssocPoissonNo" } else { "plainAssocPoissonYes" }));
                    plain.push(join(opening));
                    let mut sure =
                        vec![m("plainAssocPoissonHowSure", &[("p", p_value(pv)), ("chance", chance(pv)), ("cutoff", cutoff(0.05))])];
                    if !below {
                        sure.push(p("plainAssocPoissonNotProof"));
                    }
                    plain.push(join(sure));
                    below
                }
                None => {
                    opening.push(p("plainAssocPoissonNoTest"));
                    plain.push(join(opening));
                    false
                }
            };
            if small * 5 > categories.len() {
                plain.push(p("plainAssocPoissonSmall"));
            }
            plain.push(p(if poor { "plainAssocPoissonNextNo" } else { "plainAssocPoissonNextYes" }));
            details.push(m(
                "detailsAssocPoisson",
                &[
                    ("lambda", n("fixed4", &value["lambda"])),
                    ("statistic", n("fixed5", &value["statistic"])),
                    ("k", num("count", categories.len() as f64)),
                    ("df", n("df", &value["df"])),
                    ("p", p_detail(value["p"].as_f64(), 0.95)),
                ],
            ));
            details.push(p("detailsAssocPoissonReference"));
        }
        _ => {}
    }
    (plain, details)
}
