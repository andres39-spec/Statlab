//! In plain words and The details for principal components (P9), with the words of their tables,
//! plots and readings.

use serde_json::{Value, json};

use super::{join, list, m, num, p};

words! {
    // Tables and plots.
    pcaEigenCorrelation: "Eigenanalysis of the correlation matrix", "Análisis de valores propios de la matriz de correlación";
    pcaEigenCovariance: "Eigenanalysis of the covariance matrix", "Análisis de valores propios de la matriz de covarianza";
    pcaComponent: "Component", "Componente";
    pcaComponentName: "PC{k}", "CP{k}";
    pcaEigenvalue: "Eigenvalue", "Valor propio";
    pcaProportion: "Proportion", "Proporción";
    pcaCumulative: "Cumulative", "Acumulada";
    pcaVariable: "Variable", "Variable";
    pcaVectors: "Eigenvectors (coefficients)", "Vectores propios (coeficientes)";
    pcaColumns: "Columns used", "Columnas usadas";
    pcaMean: "Mean", "Media";
    pcaSd: "StDev", "Desv.Est.";
    pcaCorrelationMatrix: "Correlation matrix", "Matriz de correlación";
    pcaCovarianceMatrix: "Covariance matrix", "Matriz de covarianza";
    pcaRow: "Row", "Fila";
    pcaScores: "Scores", "Puntuaciones";
    pcaScoresWord: "Score", "Puntuación";
    pcaScreeTitle: "Scree plot", "Gráfica de sedimentación";
    pcaComponentNumber: "Component number", "Número de componente";
    pcaKaiserLine: "Eigenvalue 1 (Kaiser's rule)", "Valor propio 1 (regla de Kaiser)";
    pcaAverageEigenvalue: "Average eigenvalue (Kaiser's rule)", "Valor propio medio (regla de Kaiser)";
    pcaScoreTitle: "Score plot", "Gráfica de puntuaciones";
    pcaScoreAxis: "Score on PC{k}", "Puntuación en CP{k}";
    pcaScreeKey: "Each point is one component's eigenvalue; components before the curve levels off, or above the line, are the ones worth keeping.", "Cada punto es el valor propio de un componente; los componentes antes de que la curva se aplane, o por encima de la línea, son los que vale la pena conservar.";
    pcaScoreKey: "Each point is a row, placed by its scores on the first two components.", "Cada punto es una fila, colocada según sus puntuaciones en los dos primeros componentes.";
    pcaLoadingKey: "Each line runs from the center to a column's coefficients on the first two components; columns that point the same way go together.", "Cada línea va del centro a los coeficientes de una columna en los dos primeros componentes; las columnas que apuntan hacia el mismo lado van juntas.";
    pcaLoadingTitle: "Loading plot", "Gráfica de cargas";
    pcaLoadingAxis: "Coefficient on PC{k}", "Coeficiente en CP{k}";
    // Glossary.
    glossaryPcaComponent: "a weighted sum of the columns, each standardized (correlation matrix) or centred (covariance matrix), whose weights are an eigenvector of the matrix; the components are uncorrelated and carry the variation in decreasing order.", "una suma ponderada de las columnas, cada una estandarizada (matriz de correlación) o centrada (matriz de covarianza), cuyos pesos son un vector propio de la matriz; los componentes no están correlacionados y llevan la variación en orden decreciente.";
    glossaryPcaEigenvalue: "the variance of a component's scores; the eigenvalues add up to the total variance (the number of columns, for the correlation matrix), so each one's share is its proportion.", "la varianza de las puntuaciones de un componente; los valores propios suman la varianza total (el número de columnas, en la matriz de correlación), así que la parte de cada uno es su proporción.";
    glossaryPcaVectors: "the weights of each column in a component, of length 1; a component with every sign reversed is the same component.", "los pesos de cada columna en un componente, de longitud 1; un componente con todos los signos invertidos es el mismo componente.";
    glossaryPcaScores: "a row's value on a component: its standardized or centred values times the component's coefficients.", "el valor de una fila en un componente: sus valores estandarizados o centrados por los coeficientes del componente.";
    // Readings.
    pcaReadShare: "PC1 carries {first}% of the variation and PC1 and PC2 {two}%.", "CP1 lleva el {first}% de la variación y CP1 y CP2 el {two}%.";
    pcaReadShareOne: "PC1 carries {first}% of the variation.", "CP1 lleva el {first}% de la variación.";
    pcaReadAbove: "{count} of {p} eigenvalues are above {average} (Kaiser's rule).", "{count} de {p} valores propios están por encima de {average} (regla de Kaiser).";
    pcaReadTies: "Components {list} have equal eigenvalues: their eigenvectors are not unique and are not given.", "Los componentes {list} tienen valores propios iguales: sus vectores propios no son únicos y no se dan.";
    pcaReadZeros: "{count} eigenvalues are 0: the columns are linearly dependent or there are fewer rows than columns.", "{count} valores propios son 0: las columnas son linealmente dependientes o hay menos filas que columnas.";

    // In plain words.
    plainPcaIntro: "Principal components look for a few new measures, each a weighted mix of the {p} columns, that carry most of how the {n} rows differ from one another. The first mix carries as much of that spread as any single mix can, the second as much of what is left, and so on.", "Los componentes principales buscan unas pocas medidas nuevas, cada una una mezcla ponderada de las {p} columnas, que lleven la mayor parte de cómo se diferencian entre sí las {n} filas. La primera mezcla lleva tanto de esa dispersión como puede llevar una sola mezcla, la segunda tanto como puede de lo que queda, y así sucesivamente.";
    plainPcaCorrelation: "Each column was first put on the same footing, so a column measured in large units does not count for more than the others.", "Primero cada columna se puso en pie de igualdad, así que una columna medida en unidades grandes no cuenta más que las otras.";
    plainPcaCovariance: "The columns kept their own units, so a column with a wide spread counts for more; that suits columns measured in the same units.", "Las columnas conservaron sus propias unidades, así que una columna con mucha dispersión cuenta más; eso conviene cuando las columnas se miden en las mismas unidades.";
    plainPcaShare: "The first component carries {first}% of the spread, and the first two together {two}%.", "El primer componente lleva el {first}% de la dispersión, y los dos primeros juntos el {two}%.";
    plainPcaShareOne: "The first component carries {first}% of the spread.", "El primer componente lleva el {first}% de la dispersión.";
    plainPcaKeep: "{count} of the {p} components carry more than an average column's share, a common rule of thumb for how many are worth keeping; the first {count} together carry {share}%.", "{count} de los {p} componentes llevan más que la parte de una columna promedio, una regla práctica común para decidir cuántos vale la pena conservar; los primeros {count} juntos llevan el {share}%.";
    plainPcaKeepTwo: "2 of the {p} components carry more than an average column's share, a common rule of thumb for how many are worth keeping, so those two are the ones to keep.", "2 de los {p} componentes llevan más que la parte de una columna promedio, una regla práctica común para decidir cuántos vale la pena conservar, así que esos dos son los que conviene conservar.";
    plainPcaKeepOne: "Only the first component carries more than an average column's share, a common rule of thumb for how many are worth keeping.", "Solo el primer componente lleva más que la parte de una columna promedio, una regla práctica común para decidir cuántos vale la pena conservar.";
    plainPcaKeepNone: "No component carries more than an average column's share: the columns barely move as a group, so a few mixes cannot stand in for them.", "Ningún componente lleva más que la parte de una columna promedio: las columnas casi no varían en grupo, así que unas pocas mezclas no pueden sustituirlas.";
    plainPcaFirstBoth: "The first component rises with {plus} and falls with {minus}: rows high on it are high in the first and low in the second.", "El primer componente sube con {plus} y baja con {minus}: las filas altas en él son altas en lo primero y bajas en lo segundo.";
    plainPcaFirstOne: "The first component rises with {plus}: rows high on it are high in all of them, a kind of overall level.", "El primer componente sube con {plus}: las filas altas en él son altas en todo eso, una especie de nivel general.";
    plainPcaSecondBoth: "The second component, which has nothing to do with the first, sets {plus} against {minus}.", "El segundo componente, que no tiene nada que ver con el primero, opone {plus} a {minus}.";
    plainPcaSecondOne: "The second component, which has nothing to do with the first, rises mostly with {plus}.", "El segundo componente, que no tiene nada que ver con el primero, sube sobre todo con {plus}.";
    plainPcaTies: "Components {list} carry exactly the same amount of spread, so how they split it between them is not fixed: their weights are not given.", "Los componentes {list} llevan exactamente la misma cantidad de dispersión, así que la forma en que se la reparten no está fija: no se dan sus pesos.";
    plainPcaZeros: "{count} components carry no spread at all: some columns are an exact mix of others, or there are fewer rows than columns.", "{count} componentes no llevan ninguna dispersión: algunas columnas son una mezcla exacta de otras, o hay menos filas que columnas.";
    plainPcaZerosOne: "One component carries no spread at all: some column is an exact mix of others, or there are fewer rows than columns.", "Un componente no lleva ninguna dispersión: alguna columna es una mezcla exacta de otras, o hay menos filas que columnas.";
    plainPcaLeftOut: "{count} rows had a missing value and were left out.", "{count} filas tenían un valor faltante y se dejaron fuera.";
    plainPcaLeftOutOne: "One row had a missing value and was left out.", "Una fila tenía un valor faltante y se dejó fuera.";
    plainPcaFar: "Row {row} lies far from the rest on the score plot of the first two components: check that it was measured and written down right.", "La fila {row} queda lejos del resto en la gráfica de puntuaciones de los dos primeros componentes: revisa que se haya medido y anotado bien.";
    plainPcaFew: "With only {n} rows for {p} columns, the mixes found here could change a lot with other rows.", "Con solo {n} filas para {p} columnas, las mezclas encontradas aquí podrían cambiar mucho con otras filas.";
    plainPcaNext: "Next: give the first {count} components names from the columns that weigh most in them, and look at the score plot for groups of rows or rows that stand apart.", "Siguiente: ponle nombre a los primeros {count} componentes según las columnas que más pesan en ellos, y busca en la gráfica de puntuaciones grupos de filas o filas que se aparten.";
    plainPcaNextOne: "Next: give the first component a name from the columns that weigh most in it, and look at the score plot for groups of rows or rows that stand apart.", "Siguiente: ponle nombre al primer componente según las columnas que más pesan en él, y busca en la gráfica de puntuaciones grupos de filas o filas que se aparten.";
    plainPcaNextNone: "Next: look at the columns one by one, or with other tools, since no small set of mixes sums them up.", "Siguiente: mira las columnas una por una, o con otras herramientas, ya que ningún conjunto pequeño de mezclas las resume.";

    // The details.
    detailsPcaMethod: "Principal components of the {matrix} matrix of {p} columns over {n} complete rows (listwise deletion; {left} left out): its eigenvalues by Jacobi's cyclic rotations in double-double arithmetic, λ₁ = {l1}, λ₂ = {l2}, summing to the trace {trace}; the proportion of each is λₖ/Σλ.", "Componentes principales de la matriz de {matrix} de {p} columnas en {n} filas completas (eliminación por lista; {left} fuera): sus valores propios por las rotaciones cíclicas de Jacobi en aritmética doble-doble, λ₁ = {l1}, λ₂ = {l2}, que suman la traza {trace}; la proporción de cada uno es λₖ/Σλ.";
    detailsPcaMatrixCorrelation: "correlation", "correlación";
    detailsPcaMatrixCovariance: "covariance", "covarianza";
    detailsPcaSign: "Each eigenvector has length 1 and is turned so that its largest coefficient is positive (the first of those within 10⁻⁹ of the largest in size); an eigenvector's sign is arbitrary, and other programs may report a component with every sign reversed.", "Cada vector propio tiene longitud 1 y se gira para que su coeficiente mayor sea positivo (el primero de los que están a 10⁻⁹ del mayor en tamaño); el signo de un vector propio es arbitrario, y otros programas pueden dar un componente con todos los signos invertidos.";
    detailsPcaScoresCorrelation: "Scores zₖ = Σⱼ vₖⱼ(xⱼ − x̄ⱼ)/sⱼ: centred, so each component's scores average 0 with variance λₖ; scores from data that are not centred differ only by a constant for each component.", "Puntuaciones zₖ = Σⱼ vₖⱼ(xⱼ − x̄ⱼ)/sⱼ: centradas, así que las puntuaciones de cada componente promedian 0 con varianza λₖ; las puntuaciones de datos sin centrar difieren solo en una constante por componente.";
    detailsPcaScoresCovariance: "Scores zₖ = Σⱼ vₖⱼ(xⱼ − x̄ⱼ): centred, so each component's scores average 0 with variance λₖ; scores from data that are not centred differ only by a constant for each component.", "Puntuaciones zₖ = Σⱼ vₖⱼ(xⱼ − x̄ⱼ): centradas, así que las puntuaciones de cada componente promedian 0 con varianza λₖ; las puntuaciones de datos sin centrar difieren solo en una constante por componente.";
    detailsPcaKaiser: "Kaiser's (1960) rule keeps the components whose eigenvalue exceeds the average eigenvalue ({average}; 1 for the correlation matrix): {count} here. The scree plot (Cattell, 1966) shows where the eigenvalues level off.", "La regla de Kaiser (1960) conserva los componentes cuyo valor propio supera al valor propio medio ({average}; 1 en la matriz de correlación): {count} aquí. La gráfica de sedimentación (Cattell, 1966) muestra dónde se nivelan los valores propios.";
    detailsPcaTies: "Eigenvalues within 10⁻⁹·λ₁ of each other are tied (components {list}): any rotation within their space gives eigenvectors, so none is given, nor their scores.", "Los valores propios a menos de 10⁻⁹·λ₁ entre sí están empatados (componentes {list}): cualquier rotación dentro de su espacio da vectores propios, así que no se da ninguno, ni sus puntuaciones.";
    detailsPcaZeros: "Eigenvalues at or below 10⁻¹²·λ₁ are taken as 0 ({count}): the columns are linearly dependent, or n − 1 < p.", "Los valores propios menores o iguales a 10⁻¹²·λ₁ se toman como 0 ({count}): las columnas son linealmente dependientes, o n − 1 < p.";
    detailsPcaReference: "Jolliffe, Principal Component Analysis, 2nd ed., 2002, chapters 2 and 6; NIST/SEMATECH e-Handbook of Statistical Methods, section 6.5.5.", "Jolliffe, Principal Component Analysis, 2.ª ed., 2002, capítulos 2 y 6; NIST/SEMATECH e-Handbook of Statistical Methods, sección 6.5.5.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn pct(value: f64) -> Value {
    num("fixed1", value * 100.0)
}

/// A component's name, PC1 and on.
fn component(c: usize) -> Value {
    m("pcaComponentName", &[("k", num("count", (c + 1) as f64))])
}

/// The tied components, as a list of names.
fn tied(value: &Value) -> Value {
    let names: Vec<Value> = value["ties"]
        .as_array()
        .map(|ties| {
            ties.iter()
                .flat_map(|pair| {
                    let from = pair[0].as_u64().unwrap_or(0) as usize;
                    let to = pair[1].as_u64().unwrap_or(0) as usize;
                    (from..=to).map(component)
                })
                .collect()
        })
        .unwrap_or_default();
    list(names)
}

/// The columns that weigh most in a component (at least half the largest coefficient in size),
/// split by the sign of their coefficient.
fn heavy(meta: &Value, vector: &[Value]) -> (Vec<Value>, Vec<Value>) {
    let big = vector.iter().map(|v| f(v).abs()).fold(0.0, f64::max);
    let mut plus = Vec::new();
    let mut minus = Vec::new();
    for (j, v) in vector.iter().enumerate() {
        let x = f(v);
        if x.abs() >= 0.5 * big {
            let name = meta["names"].get(j).cloned().unwrap_or_else(|| json!(format!("C{}", j + 1)));
            if x > 0.0 { plus.push(name) } else { minus.push(name) }
        }
    }
    (plus, minus)
}

/// The readings of principal components.
pub fn pca_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let cumulative = value["cumulative"].as_array().cloned().unwrap_or_default();
    let mut out = vec![if cumulative.len() >= 2 {
        m("pcaReadShare", &[("first", pct(f(&cumulative[0]))), ("two", pct(f(&cumulative[1])))])
    } else {
        m("pcaReadShareOne", &[("first", pct(f(&cumulative[0])))])
    }];
    let eigenvalues = value["eigenvalues"].as_array().cloned().unwrap_or_default();
    let average = eigenvalues.iter().map(f).sum::<f64>() / eigenvalues.len().max(1) as f64;
    out.push(m(
        "pcaReadAbove",
        &[("count", num("count", f(&value["above"]))), ("p", num("count", eigenvalues.len() as f64)), ("average", num("sig4", average))],
    ));
    if value["ties"].as_array().is_some_and(|t| !t.is_empty()) {
        out.push(m("pcaReadTies", &[("list", tied(value))]));
    }
    if value["zeros"].as_u64().unwrap_or(0) > 0 {
        out.push(m("pcaReadZeros", &[("count", num("count", f(&value["zeros"])))]));
    }
    out
}

/// The row farthest from the centre of the score plot, when it lies past where about 1 row in a
/// thousand would of bell-shaped data (a squared distance of 13.8 in units of the eigenvalues).
fn far_row(value: &Value) -> Option<u64> {
    let (l1, l2) = (f(&value["eigenvalues"][0]), f(&value["eigenvalues"][1]));
    if !(l1 > 0.0 && l2 > 0.0) || !value["vectors"][1].is_array() || !value["vectors"][0].is_array() {
        return None;
    }
    let scores = value["scores"].as_array()?;
    let (mut best, mut at) = (13.8, None);
    for (i, row) in scores.iter().enumerate() {
        let d = f(&row[0]).powi(2) / l1 + f(&row[1]).powi(2) / l2;
        if d > best {
            best = d;
            at = value["rows"][i].as_u64();
        }
    }
    at.map(|i| i + 1)
}

/// In plain words and The details of principal components.
pub fn pca_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let eigenvalues: Vec<f64> = value["eigenvalues"].as_array().map(|e| e.iter().map(f).collect()).unwrap_or_default();
    let cumulative: Vec<f64> = value["cumulative"].as_array().map(|e| e.iter().map(f).collect()).unwrap_or_default();
    let p_count = eigenvalues.len();
    let n = f(&value["n"]);
    let covariance = value["covariance"] == json!(true);
    let above = value["above"].as_u64().unwrap_or(0) as usize;

    let mut plain = vec![join(vec![
        m("plainPcaIntro", &[("p", num("count", p_count as f64)), ("n", num("count", n))]),
        p(if covariance { "plainPcaCovariance" } else { "plainPcaCorrelation" }),
    ])];

    // How much the first components carry, and how many to keep.
    let mut answer = vec![if p_count >= 2 {
        m("plainPcaShare", &[("first", pct(cumulative[0])), ("two", pct(cumulative[1]))])
    } else {
        m("plainPcaShareOne", &[("first", pct(cumulative[0]))])
    }];
    answer.push(match above {
        0 => p("plainPcaKeepNone"),
        1 => p("plainPcaKeepOne"),
        // The first two's share is already given just before.
        2 => m("plainPcaKeepTwo", &[("p", num("count", p_count as f64))]),
        count => m(
            "plainPcaKeep",
            &[("count", num("count", count as f64)), ("p", num("count", p_count as f64)), ("share", pct(cumulative[count - 1]))],
        ),
    });
    plain.push(join(answer));

    // What the first two components mean.
    let vectors = value["vectors"].as_array().cloned().unwrap_or_default();
    let mut meaning = Vec::new();
    for (c, (both, one)) in [("plainPcaFirstBoth", "plainPcaFirstOne"), ("plainPcaSecondBoth", "plainPcaSecondOne")].into_iter().enumerate()
    {
        let Some(vector) = vectors.get(c).and_then(Value::as_array) else { break };
        let (mut plus, mut minus) = heavy(meta, vector);
        if plus.is_empty() {
            std::mem::swap(&mut plus, &mut minus);
        }
        meaning.push(if minus.is_empty() {
            m(one, &[("plus", list(plus))])
        } else {
            m(both, &[("plus", list(plus)), ("minus", list(minus))])
        });
    }
    if !meaning.is_empty() {
        plain.push(join(meaning));
    }

    // Anything odd.
    let mut warnings = Vec::new();
    if value["ties"].as_array().is_some_and(|t| !t.is_empty()) {
        warnings.push(m("plainPcaTies", &[("list", tied(value))]));
    }
    match value["zeros"].as_u64().unwrap_or(0) {
        0 => {}
        1 => warnings.push(p("plainPcaZerosOne")),
        count => warnings.push(m("plainPcaZeros", &[("count", num("count", count as f64))])),
    }
    match value["leftOut"].as_u64().unwrap_or(0) {
        0 => {}
        1 => warnings.push(p("plainPcaLeftOutOne")),
        count => warnings.push(m("plainPcaLeftOut", &[("count", num("count", count as f64))])),
    }
    if let Some(row) = far_row(value) {
        warnings.push(m("plainPcaFar", &[("row", num("count", row as f64))]));
    }
    if n < 3.0 * p_count as f64 {
        warnings.push(m("plainPcaFew", &[("n", num("count", n)), ("p", num("count", p_count as f64))]));
    }
    if !warnings.is_empty() {
        plain.push(join(warnings));
    }
    plain.push(match above {
        0 => p("plainPcaNextNone"),
        1 => p("plainPcaNextOne"),
        count => m("plainPcaNext", &[("count", num("count", count as f64))]),
    });

    // The details.
    let trace: f64 = eigenvalues.iter().sum();
    let mut details = vec![m(
        "detailsPcaMethod",
        &[
            ("matrix", p(if covariance { "detailsPcaMatrixCovariance" } else { "detailsPcaMatrixCorrelation" })),
            ("p", num("count", p_count as f64)),
            ("n", num("count", n)),
            ("left", num("count", f(&value["leftOut"]))),
            ("l1", num("sig6", eigenvalues[0])),
            ("l2", num("sig6", eigenvalues.get(1).copied().unwrap_or(f64::NAN))),
            ("trace", num("sig6", trace)),
        ],
    )];
    details.push(p("detailsPcaSign"));
    details.push(p(if covariance { "detailsPcaScoresCovariance" } else { "detailsPcaScoresCorrelation" }));
    details.push(m("detailsPcaKaiser", &[("average", num("sig6", trace / p_count as f64)), ("count", num("count", above as f64))]));
    if value["ties"].as_array().is_some_and(|t| !t.is_empty()) {
        details.push(m("detailsPcaTies", &[("list", tied(value))]));
    }
    if value["zeros"].as_u64().unwrap_or(0) > 0 {
        details.push(m("detailsPcaZeros", &[("count", num("count", f(&value["zeros"])))]));
    }
    details.push(p("detailsPcaReference"));
    (plain, details)
}
