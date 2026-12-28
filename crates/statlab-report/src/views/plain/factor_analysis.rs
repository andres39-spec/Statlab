//! In plain words and The details for factor analysis (P11), with the words of its tables, plots
//! and readings.

use serde_json::{Value, json};

use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value};

/// A loading, as a correlation, from which a variable belongs to a factor.
const STRONG: f64 = 0.5;
/// A second loading from which a variable leans on two factors, and a communality below which the
/// factors say little of it.
const ALSO: f64 = 0.4;
const ALONE: f64 = 0.3;
/// The level of the test of fit.
const ALPHA: f64 = 0.05;
/// The most factors In plain words describes.
const MOST: usize = 6;

words! {
    // Tables and plots.
    fanFactor: "Factor", "Factor";
    fanName: "Factor {k}", "Factor {k}";
    fanVariable: "Variable", "Variable";
    fanRotated: "Rotated factor loadings and communalities ({rotation} rotation)", "Cargas rotadas y comunalidades (rotación {rotation})";
    fanUnrotated: "Unrotated factor loadings and communalities", "Cargas sin rotar y comunalidades";
    fanVarimax: "varimax", "varimax";
    fanQuartimax: "quartimax", "quartimax";
    fanEquimax: "equimax", "equimax";
    fanOrthomax: "orthomax", "orthomax";
    fanCommunality: "Communality", "Comunalidad";
    fanShareOf: "% of its variance", "% de su varianza";
    fanExplained: "Variance explained", "Varianza explicada";
    fanVariance: "Variance", "Varianza";
    fanPercent: "%", "%";
    fanCumulative: "Cumulative %", "% acumulado";
    fanRotatedVariance: "Rotated variance", "Varianza rotada";
    fanRotatedPercent: "Rotated %", "% rotado";
    fanRotatedCumulative: "Rotated cumulative %", "% acumulado rotado";
    fanEigenCorrelation: "Eigenvalues of the correlation matrix", "Valores propios de la matriz de correlación";
    fanEigenCovariance: "Eigenvalues of the covariance matrix", "Valores propios de la matriz de covarianza";
    fanNumber: "Number", "Número";
    fanEigenvalue: "Eigenvalue", "Valor propio";
    fanCoefficients: "Factor score coefficients", "Coeficientes de las puntuaciones de los factores";
    fanFit: "Test that {m} factors are enough", "Prueba de que {m} factores bastan";
    fanFitOne: "Test that 1 factor is enough", "Prueba de que 1 factor basta";
    fanChi: "Chi-square", "Chi-cuadrada";
    fanDf: "DF", "GL";
    fanP: "P", "P";
    fanColumns: "Columns used", "Columnas usadas";
    fanMean: "Mean", "Media";
    fanSd: "StDev", "Desv.Est.";
    fanCorrelations: "Correlation matrix", "Matriz de correlación";
    fanCovariances: "Covariance matrix", "Matriz de covarianza";
    fanResiduals: "Residual matrix: what the factors leave of it", "Matriz residual: lo que los factores dejan de ella";
    fanScores: "Factor scores", "Puntuaciones de los factores";
    fanRow: "Row", "Fila";
    fanScree: "Scree plot", "Gráfica de sedimentación";
    fanScreeKey: "Each point is one eigenvalue; factors before the curve levels off, or above the line, are the ones worth keeping.", "Cada punto es un valor propio; los factores antes de que la curva se aplane, o por encima de la línea, son los que vale la pena conservar.";
    fanLoadingKey: "Each line runs from the center to a column's loadings on the first two factors; columns that point the same way go together.", "Cada línea va del centro a las cargas de una columna en los dos primeros factores; las columnas que apuntan hacia el mismo lado van juntas.";
    fanScoreKey: "Each point is a row, placed by its scores on the first two factors.", "Cada punto es una fila, colocada según sus puntuaciones en los dos primeros factores.";
    fanScreeAxis: "Eigenvalue number", "Número del valor propio";
    fanKaiser: "Eigenvalue 1 (Kaiser's rule)", "Valor propio 1 (regla de Kaiser)";
    fanAverage: "Average eigenvalue (Kaiser's rule)", "Valor propio medio (regla de Kaiser)";
    fanLoadingTitle: "Loading plot", "Gráfica de cargas";
    fanLoadingAxis: "Loading on factor {k}", "Carga en el factor {k}";
    fanScoreTitle: "Score plot", "Gráfica de puntuaciones";
    fanScoreAxis: "Score on factor {k}", "Puntuación en el factor {k}";
    fanLoadingWord: "Loading", "Carga";
    fanRotationWord: "Rotation", "Rotación";
    fanScoreWord: "Factor score", "Puntuación del factor";
    // Glossary.
    glossaryFanLoading: "how strongly a variable follows a factor: with the correlation matrix, their correlation, from −1 to 1.", "qué tanto sigue una variable a un factor: con la matriz de correlación, la correlación entre ambos, de −1 a 1.";
    glossaryFanCommunality: "the part of a variable's variance that the common factors explain, the sum of its squared loadings; what is left is its own (its specific variance). A rotation does not change it.", "la parte de la varianza de una variable que explican los factores comunes, la suma de sus cargas al cuadrado; lo que queda es suyo (su varianza específica). Una rotación no la cambia.";
    glossaryFanRotation: "a turn of the factors that fits the correlations just as well and makes each variable load on as few factors as it can.", "un giro de los factores que se ajusta igual de bien a las correlaciones y hace que cada variable cargue en los menos factores posibles.";
    glossaryFanScore: "a row's estimated position on a factor: its standardized values (or, with the covariance matrix, its departures from the means) times the score coefficients.", "la posición estimada de una fila en un factor: sus valores estandarizados (o, con la matriz de covarianza, sus desviaciones de las medias) por los coeficientes de las puntuaciones.";
    // Readings.
    fanReadShare: "{m} factors explain {share}% of the variance.", "{m} factores explican el {share}% de la varianza.";
    fanReadShareOne: "1 factor explains {share}% of the variance.", "1 factor explica el {share}% de la varianza.";
    fanReadGroup: "{factor}: {list}.", "{factor}: {list}.";
    fanReadLoading: "{name} ({value})", "{name} ({value})";
    fanReadAbove: "{count} of {p} eigenvalues are above {average} (Kaiser's rule).", "{count} de {p} valores propios están por encima de {average} (regla de Kaiser).";
    fanReadLow: "Communality below 0.3: {list}.", "Comunalidad por debajo de 0.3: {list}.";
    fanReadFitNo: "Test of fit: χ² = {chi} with {df} degrees of freedom, p = {p}: the factors leave some correlation unexplained at α = 0.05.", "Prueba de ajuste: χ² = {chi} con {df} grados de libertad, p = {p}: los factores dejan alguna correlación sin explicar con α = 0.05.";
    fanReadFitYes: "Test of fit: χ² = {chi} with {df} degrees of freedom, p = {p}: no evidence at α = 0.05 that more factors are needed.", "Prueba de ajuste: χ² = {chi} con {df} grados de libertad, p = {p}: no hay evidencia con α = 0.05 de que hagan falta más factores.";
    fanReadHeywood: "Heywood case: the specific variance of {list} is 0 at the maximum likelihood solution, which often means too many factors or too few rows.", "Caso Heywood: la varianza específica de {list} es 0 en la solución de máxima verosimilitud, lo que suele indicar demasiados factores o muy pocas filas.";
    fanReadTied: "Another rotation is as good as this one, so the rotated loadings are not the only ones.", "Otra rotación es tan buena como esta, así que las cargas rotadas no son las únicas.";
    fanReadResidual: "The largest correlation left between two variables is {value}, between {a} and {b}.", "La mayor correlación que queda entre dos variables es {value}, entre {a} y {b}.";
    fanReadLeftOut: "{count} rows with a missing value were left out.", "Se dejaron fuera {count} filas con algún valor faltante.";
    fanReadLeftOutOne: "One row with a missing value was left out.", "Se dejó fuera una fila con algún valor faltante.";

    // In plain words.
    plainFanIntro: "Factor analysis looks for a few hidden causes, called factors, behind the way the {p} columns rise and fall together. Nobody measured those causes directly, much as a doctor sees fever, cough and a sore throat and thinks of one illness behind the three.", "El análisis factorial busca unas pocas causas ocultas, llamadas factores, detrás de la forma en que las {p} columnas suben y bajan juntas. Nadie midió esas causas directamente, como cuando un médico ve fiebre, tos y dolor de garganta y piensa en una sola enfermedad detrás de las tres.";
    plainFanApart: "First, though: do these columns move together at all? If each went its own way, luck alone would make them look at least this tied together {chance} (that chance is the p-value, {p}). That is not rarer than the usual cutoff of {cutoff}, so there is no sign of anything shared for the factors to find: do not build on the groups below. Next: collect more rows, or columns that you expect to go together.", "Pero antes: ¿estas columnas se mueven juntas de algún modo? Si cada una fuera por su lado, el puro azar las haría parecer al menos así de ligadas {chance} (esa probabilidad es el valor p, {p}). Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal de nada compartido que los factores puedan encontrar: no te apoyes en los grupos de abajo. Siguiente paso: junta más filas, o columnas que esperes que vayan juntas.";
    detailsFanSphericity: "Bartlett's test of sphericity, that the variables are uncorrelated: χ² = −(n − 1 − (2p + 5)/6)·ln |R| = {chi} on {df} degrees of freedom, p = {p}. It assumes a multivariate normal sample.", "Prueba de esfericidad de Bartlett, de que las variables no están correlacionadas: χ² = −(n − 1 − (2p + 5)/6)·ln |R| = {chi} con {df} grados de libertad, p = {p}. Supone una muestra normal multivariada.";
    plainFanRows: "It used {n} rows.", "Usó {n} filas.";
    plainFanShare: "Here {m} factors account for {share}% of how the columns vary; the rest is each column's own.", "Aquí {m} factores dan cuenta del {share}% de cómo varían las columnas; el resto es propio de cada columna.";
    plainFanShareOne: "Here one factor accounts for {share}% of how the columns vary; the rest is each column's own.", "Aquí un factor da cuenta del {share}% de cómo varían las columnas; el resto es propio de cada columna.";
    plainFanGroup: "{factor} gathers {plus}: when one of them is high, the others tend to be high too.", "{factor} reúne {plus}: cuando uno de ellos es alto, los demás tienden a serlo también.";
    plainFanGroupOne: "{factor} gathers only {plus}, so it says little more than that column does alone.", "{factor} reúne solo {plus}, así que dice poco más que esa columna por sí sola.";
    plainFanAgainst: "{factor} sets {plus} against {minus}: when the first is high, the second tends to be low.", "{factor} opone {plus} a {minus}: cuando lo primero es alto, lo segundo tiende a ser bajo.";
    plainFanGroupNone: "{factor} has no column that follows it closely, so it may be no more than chance.", "{factor} no tiene ninguna columna que lo siga de cerca, así que puede no ser más que azar.";
    plainFanMore: "The table gives the other factors.", "La tabla da los demás factores.";
    plainFanBetween: "{list} leans on more than one factor, so do not count it wholly in either group.", "{list} se apoya en más de un factor, así que no lo cuentes por completo en ningún grupo.";
    plainFanBetweenMany: "{list} each lean on more than one factor, so do not count them wholly in one group.", "{list} se apoyan cada uno en más de un factor, así que no los cuentes por completo en un solo grupo.";
    plainFanAlone: "{list} has little to do with the factors: they explain less than 30% of how it varies.", "{list} tiene poco que ver con los factores: explican menos del 30% de cómo varía.";
    plainFanAloneMany: "{list} have little to do with the factors, which explain less than 30% of how each varies.", "{list} tienen poco que ver con los factores, que explican menos del 30% de cómo varía cada uno.";
    plainFanUnrotated: "The factors are shown as they came, not turned to line up with the groups of columns, so the first one often mixes everything. Turning them (a rotation, such as varimax) loses nothing and usually makes the groups easier to see.", "Los factores se muestran como salieron, sin girarlos para alinearlos con los grupos de columnas, así que el primero suele mezclarlo todo. Girarlos (una rotación, como varimax) no pierde nada y suele dejar ver mejor los grupos.";
    plainFanFitNo: "One question is whether these factors are enough. If they were, the chance of columns this far from what the factors say, from luck alone (the p-value), would be {p}: luck would give it {chance}. That is rarer than the usual cutoff of {cutoff}, so there is good reason to conclude that something is left over that the factors do not explain.", "Una pregunta es si estos factores bastan. Si bastaran, la probabilidad de ver columnas tan alejadas de lo que dicen los factores, solo por azar (el valor p), sería {p}: el azar lo daría {chance}. Eso es más raro que el corte habitual de {cutoff}, así que hay buenas razones para concluir que queda algo que los factores no explican.";
    plainFanFitYes: "One question is whether these factors are enough. If they were, the chance of columns this far from what the factors say, from luck alone (the p-value), would be {p}: luck would give it {chance}. That is not rarer than the usual cutoff of {cutoff}, so there is no sign that more factors are needed, though that is not proof.", "Una pregunta es si estos factores bastan. Si bastaran, la probabilidad de ver columnas tan alejadas de lo que dicen los factores, solo por azar (el valor p), sería {p}: el azar lo daría {chance}. Eso no es más raro que el corte habitual de {cutoff}, así que no hay señal de que hagan falta más factores, aunque eso no es una prueba.";
    plainFanHeywood: "Take this result with care: it says that the factors explain {list} completely, with nothing left over, which real measurements seldom allow. It often means that too many factors were asked for, or that there are too few rows.", "Toma este resultado con cuidado: dice que los factores explican {list} por completo, sin que quede nada, algo que las mediciones reales rara vez permiten. Suele indicar que se pidieron demasiados factores o que hay muy pocas filas.";
    plainFanFree: "Another way of sharing the columns out among the factors is just as good as this one, so do not read too much into which column goes with which factor.", "Otra forma de repartir las columnas entre los factores es igual de buena que esta, así que no te fíes demasiado de qué columna va con qué factor.";
    plainFanLeftOut: "{count} rows had a missing value and were left out.", "{count} filas tenían un valor faltante y se dejaron fuera.";
    plainFanLeftOutOne: "One row had a missing value and was left out.", "Una fila tenía un valor faltante y se dejó fuera.";
    plainFanFew: "With only {n} rows for {p} columns, the groups could change with other rows: a hundred rows or more, and at least five for each column, give steadier answers.", "Con solo {n} filas para {p} columnas, los grupos podrían cambiar con otras filas: cien filas o más, y al menos cinco por columna, dan respuestas más firmes.";
    plainFanNextMore: "Next: run it again with one factor more and see whether the groups still make sense.", "Siguiente paso: repítelo con un factor más y mira si los grupos siguen teniendo sentido.";
    plainFanNext: "Next: give each factor a name from the columns it gathers, check with an item analysis that each group hangs together, and then use one score for each group in place of its columns.", "Siguiente paso: ponle a cada factor un nombre según las columnas que reúne, comprueba con un análisis de ítems que cada grupo es coherente y usa después una puntuación por grupo en lugar de sus columnas.";

    // The details.
    detailsFanPrincipal: "Principal component extraction from the {matrix} matrix of {p} variables{rows}: the loadings of factor j are √λⱼ·eⱼ, with λⱼ and eⱼ the matrix's j-th eigenvalue and eigenvector (λ₁ = {l1}, λ₂ = {l2}).", "Extracción por componentes principales de la matriz de {matrix} de {p} variables{rows}: las cargas del factor j son √λⱼ·eⱼ, con λⱼ y eⱼ el j-ésimo valor propio y vector propio de la matriz (λ₁ = {l1}, λ₂ = {l2}).";
    detailsFanMl: "Maximum likelihood on the {matrix} matrix of {p} variables{rows}: the Λ and the diagonal Ψ whose Σ = ΛΛᵀ + Ψ minimize F = ln|Σ| + tr(Σ⁻¹S) − ln|S| − p, found by Newton's method on ln ψ with the exact gradient and second derivatives from {starts} starts and finished in double-double arithmetic: F = {f}.", "Máxima verosimilitud sobre la matriz de {matrix} de {p} variables{rows}: la Λ y la Ψ diagonal cuya Σ = ΛΛᵀ + Ψ minimiza F = ln|Σ| + tr(Σ⁻¹S) − ln|S| − p, halladas por el método de Newton sobre ln ψ con el gradiente y las segundas derivadas exactos desde {starts} inicios y terminadas en aritmética doble-doble: F = {f}.";
    detailsFanRows: " over {n} complete rows ({left} left out)", " en {n} filas completas ({left} fuera)";
    detailsFanTyped: ", typed as a matrix", ", escrita como matriz";
    detailsFanTypedN: ", typed as a matrix from {n} rows", ", escrita como matriz de {n} filas";
    detailsFanScale: "The solution does not depend on the units: the covariance matrix's loadings are the correlation matrix's times the standard deviations.", "La solución no depende de las unidades: las cargas de la matriz de covarianza son las de la matriz de correlación por las desviaciones estándar.";
    detailsFanMinima: "Other starts settled on other solutions that fit worse; the one given has the least F found.", "Otros inicios llegaron a otras soluciones que ajustan peor; la que se da tiene la menor F encontrada.";
    detailsFanNumber: "The number of factors was given: {m}. Kaiser's rule (eigenvalues above the average, {average}) would keep {count}.", "El número de factores se dio: {m}. La regla de Kaiser (valores propios por encima del promedio, {average}) conservaría {count}.";
    detailsFanKaiser: "The number of factors, {m}, follows Kaiser's rule: {count} eigenvalues are above the average, {average}.", "El número de factores, {m}, sigue la regla de Kaiser: {count} valores propios están por encima del promedio, {average}.";
    detailsFanTest: "Bartlett's test of fit: χ² = (n − 1 − (2p + 4m + 5)/6)·F = {factor}·{f} = {chi} with ((p − m)² − p − m)/2 = {df} degrees of freedom, p = {p}. It assumes multivariate normal rows and a large n.", "Prueba de ajuste de Bartlett: χ² = (n − 1 − (2p + 4m + 5)/6)·F = {factor}·{f} = {chi} con ((p − m)² − p − m)/2 = {df} grados de libertad, p = {p}. Supone filas normales multivariadas y una n grande.";
    detailsFanNoTest: "With {m} factors and {p} variables the test of fit has no degrees of freedom left, so the fit is not tested.", "Con {m} factores y {p} variables a la prueba de ajuste no le quedan grados de libertad, así que el ajuste no se prueba.";
    detailsFanNoN: "The test of fit needs the number of rows, which was not given or is too small.", "La prueba de ajuste necesita el número de filas, que no se dio o es demasiado pequeño.";
    detailsFanHeywood: "The specific variance of {list} is 0 at the minimum, on the edge of what is allowed (a Heywood case), where F still falls toward negative values; it is solved for exactly, those variables regressed out and the rest fitted with the factors left. Common quality software keeps each specific variance at 0.005 or more while it iterates and sets it to 0 at the end, so its other loadings can differ in the third decimal. On the edge the χ² distribution of the test is not exact.", "La varianza específica de {list} es 0 en el mínimo, en el borde de lo permitido (un caso Heywood), donde F sigue bajando hacia valores negativos; se resuelve de forma exacta, sacando esas variables por regresión y ajustando el resto con los factores que quedan. El software de calidad habitual mantiene cada varianza específica en 0.005 o más mientras itera y al final la pone en 0, así que sus otras cargas pueden diferir en el tercer decimal. En el borde la distribución χ² de la prueba no es exacta.";
    detailsFanRotation: "Orthogonal {rotation} rotation: the turn T that maximizes ΣⱼΣᵢbᵢⱼ⁴ − (γ/p)Σⱼ(Σᵢbᵢⱼ²)² over B = LT with γ = {gamma}, {normalized}, from several starts and finished by Newton's method. The rotated factors are listed by the variance they explain, the largest first, each with its largest loading positive; other programs can list them in another order or with the signs reversed.", "Rotación ortogonal {rotation}: el giro T que maximiza ΣⱼΣᵢbᵢⱼ⁴ − (γ/p)Σⱼ(Σᵢbᵢⱼ²)² sobre B = LT con γ = {gamma}, {normalized}, desde varios inicios y terminado por el método de Newton. Los factores rotados se listan por la varianza que explican, el mayor primero, cada uno con su mayor carga positiva; otros programas pueden listarlos en otro orden o con los signos invertidos.";
    detailsFanNormalized: "on rows scaled to communality 1 (Kaiser's normalization)", "sobre filas escaladas a comunalidad 1 (normalización de Kaiser)";
    detailsFanRaw: "on the loadings as they are, without Kaiser's normalization", "sobre las cargas tal cual, sin la normalización de Kaiser";
    detailsFanUnrotated: "The factors are not rotated. Any orthogonal turn of them fits as well; each is given with its largest loading positive, and its sign is arbitrary.", "Los factores no se rotan. Cualquier giro ortogonal de ellos ajusta igual; cada uno se da con su mayor carga positiva, y su signo es arbitrario.";
    detailsFanOne: "A single factor has nothing to rotate; its largest loading is given positive, and its sign is arbitrary.", "Un solo factor no tiene nada que rotar; su mayor carga se da positiva, y su signo es arbitrario.";
    detailsFanNotUnique: "Another rotation reaches the same value of the criterion, so the rotated axes are not the only best ones.", "Otra rotación alcanza el mismo valor del criterio, así que los ejes rotados no son los únicos óptimos.";
    detailsFanTies: "Equal eigenvalues leave the unrotated axes of factors {list} free to turn, so their loadings are not given.", "Valores propios iguales dejan libres para girar los ejes sin rotar de los factores {list}, así que no se dan sus cargas.";
    detailsFanScoresMl: "Score coefficients by regression, S⁻¹Λ (Thomson's method), so the scores of a factor vary a little less than 1.", "Coeficientes de las puntuaciones por regresión, S⁻¹Λ (método de Thomson), así que las puntuaciones de un factor varían un poco menos que 1.";
    detailsFanScoresPrincipal: "Score coefficients L(LᵀL)⁻¹, the least-squares ones, which for principal components are also the regression ones: each factor's scores have variance 1.", "Coeficientes de las puntuaciones L(LᵀL)⁻¹, los de mínimos cuadrados, que para componentes principales son también los de regresión: las puntuaciones de cada factor tienen varianza 1.";
    detailsFanResidual: "The factors leave correlations of {rms} on average (root mean square) between the variables; the largest is {value}, between {a} and {b}.", "Los factores dejan correlaciones de {rms} en promedio (raíz cuadrática media) entre las variables; la mayor es {value}, entre {a} y {b}.";
    detailsFanReference: "Johnson and Wichern, Applied Multivariate Statistical Analysis, 6th ed., chapter 9; Lawley and Maxwell, Factor Analysis as a Statistical Method, 2nd ed., 1971; Kaiser, Psychometrika 23, 1958 (varimax).", "Johnson y Wichern, Applied Multivariate Statistical Analysis, 6.ª ed., capítulo 9; Lawley y Maxwell, Factor Analysis as a Statistical Method, 2.ª ed., 1971; Kaiser, Psychometrika 23, 1958 (varimax).";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn count(n: usize) -> Value {
    num("count", n as f64)
}

/// A factor's name, Factor 1 and on.
pub fn factor(k: usize) -> Value {
    m("fanName", &[("k", count(k + 1))])
}

/// A study's names, its loadings as they are read (rotated when they were) and as shares of each
/// variable's standard deviation.
struct Study<'a> {
    value: &'a Value,
    names: Vec<Value>,
    factors: usize,
    /// Each variable's loadings over its standard deviation (its size in the matrix explained).
    standard: Vec<Vec<f64>>,
    /// Each variable's communality as a share of its variance.
    communality: Vec<f64>,
}

/// Each variable's own variance in the matrix the factors explain.
pub fn own_variance(value: &Value, j: usize) -> f64 {
    f(&value["matrix"][j][j])
}

/// The loadings read: the rotated ones when there are some.
pub fn shown_loadings(value: &Value) -> &Value {
    if value["rotated"].is_object() { &value["rotated"]["loadings"] } else { &value["loadings"] }
}

impl<'a> Study<'a> {
    fn new(meta: &Value, value: &'a Value) -> Self {
        let loadings = shown_loadings(value).as_array().cloned().unwrap_or_default();
        let names = (0..loadings.len()).map(|j| meta["names"].get(j).cloned().unwrap_or_else(|| json!(format!("C{}", j + 1)))).collect();
        let standard = loadings
            .iter()
            .enumerate()
            .map(|(j, row)| {
                let size = own_variance(value, j).sqrt();
                row.as_array().into_iter().flatten().map(|v| f(v) / size).collect()
            })
            .collect();
        let communality = (0..loadings.len()).map(|j| f(&value["communality"][j]) / own_variance(value, j)).collect();
        Study { value, names, factors: value["factors"].as_u64().unwrap_or(1) as usize, standard, communality }
    }

    /// The variables that load strongly on a factor, the strongest first: those with a loading
    /// above 0 and those below.
    fn group(&self, k: usize) -> (Vec<Value>, Vec<Value>) {
        let mut strong: Vec<usize> = (0..self.names.len()).filter(|&j| self.standard[j][k].abs() >= STRONG).collect();
        strong.sort_by(|&a, &b| self.standard[b][k].abs().total_cmp(&self.standard[a][k].abs()));
        let side = |sign: f64| strong.iter().filter(|&&j| self.standard[j][k] * sign > 0.0).map(|&j| self.names[j].clone()).collect();
        (side(1.0), side(-1.0))
    }

    fn named(&self, keep: impl Fn(usize) -> bool) -> Vec<Value> {
        (0..self.names.len()).filter(|&j| keep(j)).map(|j| self.names[j].clone()).collect()
    }

    /// The variables that lean on more than one factor.
    fn between(&self) -> Vec<Value> {
        self.named(|j| self.standard[j].iter().filter(|v| v.abs() >= ALSO).count() > 1)
    }

    fn alone(&self) -> Vec<Value> {
        self.named(|j| self.communality[j] < ALONE)
    }

    fn heywood(&self) -> Vec<Value> {
        let at: Vec<u64> = self.value["heywood"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect();
        self.named(|j| at.contains(&(j as u64)))
    }

    fn share(&self) -> Value {
        num("fixed1", 100.0 * self.value["share"].as_array().into_iter().flatten().map(f).sum::<f64>())
    }

    fn free(&self) -> bool {
        let rotated = &self.value["rotated"];
        rotated.is_object() && (rotated["unique"] != json!(true) || rotated["fixed"] != json!(true))
    }

    fn average(&self) -> Value {
        num("sig4", f(&self.value["total"]) / self.names.len() as f64)
    }

    fn left_out(&self, one: &str, many: &str) -> Option<Value> {
        match self.value["leftOut"].as_u64().unwrap_or(0) {
            0 => None,
            1 => Some(p(one)),
            left => Some(m(many, &[("count", num("count", left as f64))])),
        }
    }
}

/// The p-value of the test of fit, with its statistic and degrees of freedom.
fn fit(value: &Value) -> Option<(f64, f64, f64)> {
    let test = &value["test"];
    Some((test["p"].as_f64()?, f(&test["chi"]), f(&test["df"])))
}

/// The readings of a factor analysis.
pub fn factor_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let study = Study::new(meta, value);
    let mut out = vec![if study.factors == 1 {
        m("fanReadShareOne", &[("share", study.share())])
    } else {
        m("fanReadShare", &[("m", count(study.factors)), ("share", study.share())])
    }];
    for k in 0..study.factors {
        let mut strong: Vec<usize> = (0..study.names.len()).filter(|&j| study.standard[j][k].abs() >= STRONG).collect();
        strong.sort_by(|&a, &b| study.standard[b][k].abs().total_cmp(&study.standard[a][k].abs()));
        if !strong.is_empty() {
            let named = strong
                .iter()
                .take(12)
                .map(|&j| m("fanReadLoading", &[("name", study.names[j].clone()), ("value", num("fixed3", study.standard[j][k]))]))
                .collect();
            out.push(m("fanReadGroup", &[("factor", factor(k)), ("list", list(named))]));
        }
    }
    out.push(m(
        "fanReadAbove",
        &[("count", num("count", f(&value["above"]))), ("p", count(study.names.len())), ("average", study.average())],
    ));
    if let Some((p_fit, chi, df)) = fit(value) {
        out.push(m(
            if p_fit < ALPHA { "fanReadFitNo" } else { "fanReadFitYes" },
            &[("chi", num("fixed2", chi)), ("df", num("count", df)), ("p", p_shown(p_fit))],
        ));
    }
    if !study.heywood().is_empty() {
        out.push(m("fanReadHeywood", &[("list", list(study.heywood()))]));
    }
    if study.free() {
        out.push(p("fanReadTied"));
    }
    if !study.alone().is_empty() {
        out.push(m("fanReadLow", &[("list", list(study.alone()))]));
    }
    let largest = &value["largest"];
    if let (Some(i), Some(j)) = (largest["i"].as_u64(), largest["j"].as_u64()) {
        out.push(m(
            "fanReadResidual",
            &[
                ("value", num("fixed3", f(&largest["value"]))),
                ("a", study.names[i as usize].clone()),
                ("b", study.names[j as usize].clone()),
            ],
        ));
    }
    out.extend(study.left_out("fanReadLeftOutOne", "fanReadLeftOut"));
    out
}

/// In plain words and The details of a factor analysis.
pub fn factor_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let study = Study::new(meta, value);
    let (p_count, factors) = (study.names.len(), study.factors);
    let n = value["n"].as_u64();
    let ml = meta["method"] == json!("ml");
    let covariance = meta["matrix"] == json!("covariance");
    let rotated = value["rotated"].is_object();

    let mut intro = vec![m("plainFanIntro", &[("p", count(p_count))])];
    intro.extend(n.map(|n| m("plainFanRows", &[("n", num("count", n as f64))])));
    intro.push(if factors == 1 {
        m("plainFanShareOne", &[("share", study.share())])
    } else {
        m("plainFanShare", &[("m", count(factors)), ("share", study.share())])
    });
    let mut plain = vec![join(intro)];
    let apart = value["sphericity"]["p"].as_f64().filter(|p| *p >= ALPHA);
    if let Some(p_apart) = apart {
        plain.push(m("plainFanApart", &[("p", p_value(p_apart)), ("chance", chance(p_apart)), ("cutoff", cutoff(ALPHA))]));
    }

    // What each factor gathers.
    let mut groups = Vec::new();
    if !rotated && factors > 1 {
        groups.push(p("plainFanUnrotated"));
    }
    for k in 0..factors.min(MOST) {
        if study.standard.iter().any(|row| !row[k].is_finite()) {
            continue;
        }
        let (plus, minus) = study.group(k);
        groups.push(match (plus.len(), minus.len()) {
            (0, 0) => m("plainFanGroupNone", &[("factor", factor(k))]),
            (1, 0) => m("plainFanGroupOne", &[("factor", factor(k)), ("plus", list(plus))]),
            (_, 0) => m("plainFanGroup", &[("factor", factor(k)), ("plus", list(plus))]),
            _ => m("plainFanAgainst", &[("factor", factor(k)), ("plus", list(plus)), ("minus", list(minus))]),
        });
    }
    if factors > MOST {
        groups.push(p("plainFanMore"));
    }
    if rotated {
        let between = study.between();
        match between.len() {
            0 => {}
            1 => groups.push(m("plainFanBetween", &[("list", list(between))])),
            _ => groups.push(m("plainFanBetweenMany", &[("list", list(between))])),
        }
    }
    let alone = study.alone();
    match alone.len() {
        0 => {}
        1 => groups.push(m("plainFanAlone", &[("list", list(alone))])),
        _ => groups.push(m("plainFanAloneMany", &[("list", list(alone))])),
    }
    plain.push(join(groups));

    // Whether the factors are enough, and anything odd.
    let enough = fit(value).map(|(p_fit, _, _)| p_fit >= ALPHA);
    if let Some((p_fit, _, _)) = fit(value) {
        plain.push(m(
            if p_fit < ALPHA { "plainFanFitNo" } else { "plainFanFitYes" },
            &[("p", p_value(p_fit)), ("chance", chance(p_fit)), ("cutoff", cutoff(ALPHA))],
        ));
    }
    let mut odd = Vec::new();
    if !study.heywood().is_empty() {
        odd.push(m("plainFanHeywood", &[("list", list(study.heywood()))]));
    }
    if study.free() {
        odd.push(p("plainFanFree"));
    }
    odd.extend(study.left_out("plainFanLeftOutOne", "plainFanLeftOut"));
    if let Some(n) = n.filter(|&n| n < 100 || n < 5 * p_count as u64) {
        odd.push(m("plainFanFew", &[("n", num("count", n as f64)), ("p", count(p_count))]));
    }
    if !odd.is_empty() {
        plain.push(join(odd));
    }
    let room = p_count.checked_sub(factors + 1).is_some_and(|left| left.pow(2) > p_count + factors);
    if apart.is_none() {
        plain.push(p(if enough == Some(false) && room && study.heywood().is_empty() { "plainFanNextMore" } else { "plainFanNext" }));
    }

    // The details.
    let rows = match (meta["typed"] == json!(true), n) {
        (false, Some(n)) => m("detailsFanRows", &[("n", num("count", n as f64)), ("left", num("count", f(&value["leftOut"])))]),
        (_, Some(n)) => m("detailsFanTypedN", &[("n", num("count", n as f64))]),
        _ => p("detailsFanTyped"),
    };
    let matrix = p(if covariance { "detailsPcaMatrixCovariance" } else { "detailsPcaMatrixCorrelation" });
    let test = &value["test"];
    let mut method = vec![if ml {
        let starts = 3 + if p_count <= 15 { p_count } else { 0 };
        m(
            "detailsFanMl",
            &[("matrix", matrix), ("p", count(p_count)), ("rows", rows), ("starts", count(starts)), ("f", num("sig5", f(&test["f"])))],
        )
    } else {
        m(
            "detailsFanPrincipal",
            &[
                ("matrix", matrix),
                ("p", count(p_count)),
                ("rows", rows),
                ("l1", num("sig5", f(&value["eigenvalues"][0]))),
                ("l2", num("sig5", f(&value["eigenvalues"][1]))),
            ],
        )
    }];
    if ml && covariance {
        method.push(p("detailsFanScale"));
    }
    if test["minima"].as_u64().unwrap_or(1) > 1 {
        method.push(p("detailsFanMinima"));
    }
    let mut details = vec![join(method)];
    details.push(m(
        if meta["asked"].is_null() { "detailsFanKaiser" } else { "detailsFanNumber" },
        &[("m", count(factors)), ("average", study.average()), ("count", num("count", f(&value["above"])))],
    ));
    let ball = &value["sphericity"];
    if let Some(p_ball) = ball["p"].as_f64() {
        details.push(m(
            "detailsFanSphericity",
            &[("chi", num("fixed2", f(&ball["chi"]))), ("df", num("count", f(&ball["df"]))), ("p", super::p_shown(p_ball))],
        ));
    }
    if !study.heywood().is_empty() {
        details.push(m("detailsFanHeywood", &[("list", list(study.heywood()))]));
    }
    if ml {
        details.push(match (fit(value), test["df"].as_u64()) {
            (Some((p_fit, chi, df)), _) => m(
                "detailsFanTest",
                &[
                    ("factor", num("sig5", f(&test["factor"]))),
                    ("f", num("sig5", f(&test["f"]))),
                    ("chi", num("sig5", chi)),
                    ("df", num("count", df)),
                    ("p", p_shown(p_fit)),
                ],
            ),
            (None, Some(0)) => m("detailsFanNoTest", &[("m", count(factors)), ("p", count(p_count))]),
            _ => p("detailsFanNoN"),
        });
    }
    let mut turned = vec![if rotated {
        m(
            "detailsFanRotation",
            &[
                ("rotation", rotation_word(meta)),
                ("gamma", num("number", f(&value["rotated"]["gamma"]))),
                ("normalized", p(if meta["normalize"] == json!(true) { "detailsFanNormalized" } else { "detailsFanRaw" })),
            ],
        )
    } else {
        p(if factors == 1 { "detailsFanOne" } else { "detailsFanUnrotated" })
    }];
    if study.free() {
        turned.push(p("detailsFanNotUnique"));
    }
    let ties: Vec<Value> =
        value["ties"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|k| num("count", (k + 1) as f64)).collect();
    if !ties.is_empty() {
        turned.push(m("detailsFanTies", &[("list", list(ties))]));
    }
    details.push(join(turned));
    details.push(p(if ml { "detailsFanScoresMl" } else { "detailsFanScoresPrincipal" }));
    let largest = &value["largest"];
    if let (Some(i), Some(j)) = (largest["i"].as_u64(), largest["j"].as_u64()) {
        details.push(m(
            "detailsFanResidual",
            &[
                ("rms", num("sig3", f(&value["rms"]))),
                ("value", num("sig3", f(&largest["value"]))),
                ("a", study.names[i as usize].clone()),
                ("b", study.names[j as usize].clone()),
            ],
        ));
    }
    details.push(p("detailsFanReference"));
    (plain, details)
}

/// The rotation's name.
pub fn rotation_word(meta: &Value) -> Value {
    p(match meta["rotation"].as_str() {
        Some("quartimax") => "fanQuartimax",
        Some("equimax") => "fanEquimax",
        Some("orthomax") => "fanOrthomax",
        _ => "fanVarimax",
    })
}
