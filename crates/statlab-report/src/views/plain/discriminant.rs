//! In plain words and The details for discriminant analysis (P11), with the words of its tables,
//! maps and readings.

use serde_json::{Value, json};
use statlab_core::incomplete::beta_inc;

use super::{join, list, m, num, p};

/// The most groups, predictors and new rows In plain words names one by one.
const MOST_GROUPS: usize = 8;
const MOST_NAMES: usize = 8;
const MOST_ROWS: usize = 8;
/// The probability below which a new row's group is a close call.
const CLOSE: f64 = 0.7;
/// The chance of a distance this large from its own group below which a new row belongs to none.
const FAR: f64 = 0.001;

words! {
    // The worksheet row of a point on a map.
    pmRow: "row {row}", "fila {row}";
    // Tables and maps.
    dscGroup: "Group", "Grupo";
    dscGroups: "Groups", "Grupos";
    dscRows: "Rows", "Filas";
    dscPrior: "Prior probability", "Probabilidad previa";
    dscLnDeterminant: "ln |S|", "ln |S|";
    dscTable: "Where the rule puts each group's rows", "Dónde pone la regla las filas de cada grupo";
    dscCrossTable: "Where it puts them when each row is held out (cross-validation)", "Dónde las pone cuando cada fila se deja fuera (validación cruzada)";
    dscTrue: "True group", "Grupo verdadero";
    dscPutIn: "Put in {group}", "Puestas en {group}";
    dscCorrect: "Correct", "Correctas";
    dscPercent: "% correct", "% correcto";
    dscTotal: "Total", "Total";
    dscTerm: "Term", "Término";
    dscConstant: "Constant", "Constante";
    dscFunctions: "Linear discriminant functions", "Funciones discriminantes lineales";
    dscDistances: "Squared distances between the groups", "Distancias al cuadrado entre los grupos";
    dscGeneralized: "Generalized squared distances to each group", "Distancias al cuadrado generalizadas a cada grupo";
    dscFrom: "From the mean of", "Desde la media de";
    dscPredicted: "Rows with no group, classified", "Filas sin grupo, clasificadas";
    dscMissed: "Rows put in another group", "Filas puestas en otro grupo";
    dscEvery: "Every row", "Todas las filas";
    dscFirst: "{what}: the first {shown} of {count}", "{what}: las primeras {shown} de {count}";
    dscRow: "Row", "Fila";
    dscPut: "Put in", "Puesta en";
    dscPutHeld: "Put in, held out", "Puesta en, dejada fuera";
    dscNotHeld: "—", "—";
    dscChance: "Probability", "Probabilidad";
    dscDistance: "Squared distance", "Distancia al cuadrado";
    dscOwnChance: "Probability of its own group", "Probabilidad de su propio grupo";
    dscOwnChanceHeld: "The same, held out", "La misma, dejada fuera";
    dscChanceOf: "P({group})", "P({group})";
    dscAxes: "Discriminant axes", "Ejes discriminantes";
    dscAxis: "Axis", "Eje";
    dscEigenvalue: "Eigenvalue", "Valor propio";
    dscAxisShare: "% between the groups", "% entre los grupos";
    dscAxisCumulative: "Cumulative %", "% acumulado";
    dscStandardized: "Standardized coefficients of the axes", "Coeficientes estandarizados de los ejes";
    dscPredictor: "Predictor", "Predictor";
    dscAxisName: "Axis {k}", "Eje {k}";
    dscAxisWithShare: "Axis {k} ({share}%)", "Eje {k} ({share}%)";
    dscMeans: "Means", "Medias";
    dscSds: "Standard deviations", "Desviaciones estándar";
    dscAll: "All", "Todas";
    dscPooled: "Pooled", "Combinada";
    dscPooledMatrix: "Pooled covariance matrix", "Matriz de covarianza combinada";
    dscGroupMatrix: "Covariance matrix of {group}", "Matriz de covarianza de {group}";
    dscScoreTitle: "Rows on the discriminant axes", "Filas en los ejes discriminantes";
    dscOddsTitle: "How strongly each row looks like one group or the other", "Qué tanto se parece cada fila a un grupo o al otro";
    dscRowAxis: "Worksheet row", "Fila de la hoja";
    dscOddsAxis: "ln of the odds of {first} over {second}", "ln de las posibilidades de {first} frente a {second}";
    dscOddsKey: "Above 0 the rule puts the row in {first}, below 0 in {second}; the farther from 0, the surer.", "Por encima de 0 la regla pone la fila en {first}, por debajo en {second}; cuanto más lejos de 0, más segura.";
    dscMapKey: "Each point is a row, in its true group's color; both axes have one scale, in standard deviations within the groups.", "Cada punto es una fila, con el color de su grupo verdadero; ambos ejes tienen una misma escala, en desviaciones estándar dentro de los grupos.";
    dscScoreKey: "Each point is a row's score on the axis, in its true group's color, in standard deviations within the groups.", "Cada punto es la puntuación de una fila en el eje, con el color de su grupo verdadero, en desviaciones estándar dentro de los grupos.";
    dscChanceWord: "Probability of a group", "Probabilidad de un grupo";
    dscDistanceWord: "Squared distance", "Distancia al cuadrado";
    dscHeldWord: "Cross-validation", "Validación cruzada";
    dscAxisWord: "Discriminant axis", "Eje discriminante";
    // Glossary.
    glossaryDscChance: "the chance that a row belongs to a group given its measurements, if the groups are spread as the method assumes (the posterior probability).", "la probabilidad de que una fila pertenezca a un grupo dadas sus mediciones, si los grupos se dispersan como supone el método (la probabilidad posterior).";
    glossaryDscDistance: "how far a row or a group lies from another, squared, in units of the spread within the groups and allowing for their correlations (Mahalanobis distance).", "qué tan lejos está una fila o un grupo de otro, al cuadrado, en unidades de la dispersión dentro de los grupos y teniendo en cuenta sus correlaciones (distancia de Mahalanobis).";
    glossaryDscHeld: "each row is classified by the rule built from all the others, so the count shows how the rule does on rows it has not seen.", "cada fila se clasifica con la regla construida con todas las demás, así que el conteo muestra cómo le va a la regla con filas que no ha visto.";
    glossaryDscAxis: "a combination of the predictors along which the groups' means lie as far apart as they can against the spread within the groups.", "una combinación de los predictores a lo largo de la cual las medias de los grupos quedan lo más separadas posible frente a la dispersión dentro de los grupos.";
    // Readings.
    dscReadCorrect: "{right} of {n} rows ({percent}%) are put in their own group.", "{right} de {n} filas ({percent}%) quedan en su propio grupo.";
    dscReadHeld: "Held out one at a time, {right} of {n} ({percent}%) are: the fairer figure.", "Dejadas fuera de una en una, {right} de {n} ({percent}%): la cifra más justa.";
    dscReadNear: "The closest groups are {a} and {b}, with a squared distance of {d}.", "Los grupos más cercanos son {a} y {b}, con una distancia al cuadrado de {d}.";
    dscReadNew: "Row {row} goes to {group}, with probability {chance}.", "La fila {row} va a {group}, con probabilidad {chance}.";
    dscReadFar: "Row {row} goes to {group} as the least far, but lies farther from every group than 999 of 1,000 of their own rows would.", "La fila {row} va a {group} por ser el menos lejano, pero está más lejos de todos los grupos que 999 de cada 1000 de sus propias filas.";
    dscReadMore: "The table classifies {count} more rows with no group.", "La tabla clasifica {count} filas más sin grupo.";
    dscReadLeftOut: "{count} rows with a group and a missing predictor were left out.", "Se dejaron fuera {count} filas con grupo y algún predictor faltante.";
    dscReadLeftOutOne: "One row with a group and a missing predictor was left out.", "Se dejó fuera una fila con grupo y algún predictor faltante.";

    // In plain words.
    plainDscIntro: "Discriminant analysis learns from rows whose group is already known how to tell the groups apart by their measurements, as an inspector who has seen many good and bad lots learns to judge a new one.", "El análisis discriminante aprende de filas cuyo grupo ya se conoce a distinguir los grupos por sus mediciones, como un inspector que ha visto muchos lotes buenos y malos aprende a juzgar uno nuevo.";
    plainDscData: "Here it learned from {n} rows in {g} groups ({groups}), measured by {names}.", "Aquí aprendió de {n} filas en {g} grupos ({groups}), medidas por {names}.";
    plainDscDataMany: "Here it learned from {n} rows in {g} groups, by {p} measurements.", "Aquí aprendió de {n} filas en {g} grupos, con {p} mediciones.";
    plainDscCorrect: "Its rule puts {right} of the {n} rows in the group they came from ({percent}%). That flatters the rule, since it was built from those very rows.", "Su regla pone {right} de las {n} filas en el grupo del que vienen ({percent}%). Eso favorece a la regla, porque se construyó con esas mismas filas.";
    plainDscHeld: "The fairer test sets each row aside in turn and judges it by a rule built from the others: that way {right} of {n} come out right ({percent}%), which is about what to expect of new ones like these.", "La prueba más justa aparta cada fila por turno y la juzga con una regla construida con las demás: así salen bien {right} de {n} ({percent}%), que es más o menos lo que cabe esperar de filas nuevas como estas.";
    plainDscNotHeld: "Run it again with the check that sets each row aside in turn to see how it would do on new ones.", "Repítelo con la comprobación que aparta cada fila por turno para ver cómo le iría con filas nuevas.";
    plainDscBetter: "Always naming the largest group would be right {base} times in {n}, so the measurements do tell the groups apart.", "Nombrar siempre el grupo más grande acertaría {base} veces de {n}, así que las mediciones sí distinguen los grupos.";
    plainDscLittle: "Always naming the largest group would be right {base} times in {n}, so the rule adds only a little.", "Nombrar siempre el grupo más grande acertaría {base} veces de {n}, así que la regla añade solo un poco.";
    plainDscNoBetter: "Always naming the largest group would be right {base} times in {n}, so on this evidence the rule is no better than that: these measurements do not tell the groups apart well enough to use.", "Nombrar siempre el grupo más grande acertaría {base} veces de {n}, así que según estos datos la regla no es mejor que eso: estas mediciones no distinguen los grupos lo bastante bien para usarla.";
    plainDscNoMix: "No row was taken for another group.", "Ninguna fila se tomó por otro grupo.";
    plainDscMixTied: "No one mistake stands out; one of them is to take {from} for {to}: {count} of {of} rows.", "Ningún error sobresale; uno de ellos es tomar {from} por {to}: {count} de {of} filas.";
    plainDscMix: "The commonest mistake is to take {from} for {to}: {count} of {of} rows.", "El error más común es tomar {from} por {to}: {count} de {of} filas.";
    plainDscMost: "With the other measurements taken into account, {name} counts most in setting the groups apart.", "Teniendo en cuenta las demás mediciones, {name} es lo que más cuenta para separar los grupos.";
    plainDscNew: "Row {row}, whose group is not known, looks like {group}: the rule gives that group a chance of {chance}.", "La fila {row}, cuyo grupo no se conoce, se parece a {group}: la regla da a ese grupo una probabilidad de {chance}.";
    plainDscNewClose: "Row {row}, whose group is not known, looks most like {group}, but with a chance of only {chance}: treat it as undecided.", "La fila {row}, cuyo grupo no se conoce, se parece más a {group}, pero con una probabilidad de solo {chance}: trátala como dudosa.";
    plainDscNewFar: "Row {row}, whose group is not known, lies far from every group, so the label {group} only says which one is the least far: it may well belong to none of them.", "La fila {row}, cuyo grupo no se conoce, está lejos de todos los grupos, así que la etiqueta {group} solo dice cuál es el menos lejano: bien puede no ser de ninguno.";
    plainDscNewMore: "The table gives the {count} other rows with no group.", "La tabla da las otras {count} filas sin grupo.";
    plainDscSure: "more than 99%", "más del 99%";
    plainDscPercent: "about {v}%", "alrededor del {v}%";
    plainDscLeftOut: "{count} rows had a missing measurement and were left out.", "{count} filas tenían una medición faltante y se dejaron fuera.";
    plainDscLeftOutOne: "One row had a missing measurement and was left out.", "Una fila tenía una medición faltante y se dejó fuera.";
    plainDscFew: "The smallest group has only {least} rows for {p} measurements, so the rule could change a good deal with other rows: several times as many rows in each group as measurements make it steadier.", "El grupo más pequeño tiene solo {least} filas para {p} mediciones, así que la regla podría cambiar bastante con otras filas: varias veces más filas en cada grupo que mediciones la hacen más firme.";
    plainDscNext: "Next: to judge a new one, type its measurements in a row of their own with the group left empty and run this again. Go by the label when its chance is high, and look closer, or measure something else, when it is a close call.", "Siguiente paso: para juzgar uno nuevo, escribe sus mediciones en una fila propia con el grupo vacío y repite el análisis. Fíate de la etiqueta cuando su probabilidad sea alta, y mira con más cuidado, o mide otra cosa, cuando sea dudosa.";
    plainDscNextOther: "Next: look for another measurement in which the groups differ, and try again with it.", "Siguiente paso: busca otra medición en la que los grupos difieran y vuelve a intentarlo con ella.";

    // The details.
    detailsDscLinear: "Linear discriminant analysis of {n} rows in {g} groups on {p} predictors: one covariance matrix S for every group, pooled within them on n − g = {df} degrees of freedom. A row goes to the group with the largest f_g(x) = x̄_gᵀS⁻¹x − ½x̄_gᵀS⁻¹x̄_g + ln p_g, the same as the least D²_g(x) − 2 ln p_g with D²_g(x) = (x − x̄_g)ᵀS⁻¹(x − x̄_g); the constants given include ln p_g.", "Análisis discriminante lineal de {n} filas en {g} grupos con {p} predictores: una sola matriz de covarianza S para todos los grupos, combinada dentro de ellos con n − g = {df} grados de libertad. Una fila va al grupo con la mayor f_g(x) = x̄_gᵀS⁻¹x − ½x̄_gᵀS⁻¹x̄_g + ln p_g, lo mismo que la menor D²_g(x) − 2 ln p_g con D²_g(x) = (x − x̄_g)ᵀS⁻¹(x − x̄_g); las constantes dadas incluyen ln p_g.";
    detailsDscQuadratic: "Quadratic discriminant analysis of {n} rows in {g} groups on {p} predictors: each group its own covariance matrix S_g on n_g − 1 degrees of freedom. A row goes to the group with the largest −½ ln|S_g| − ½D²_g(x) + ln p_g, with D²_g(x) = (x − x̄_g)ᵀS_g⁻¹(x − x̄_g). The generalized squared distances add ln|S_g|, so they are not symmetric and need not be 0 from a group to itself.", "Análisis discriminante cuadrático de {n} filas en {g} grupos con {p} predictores: cada grupo con su propia matriz de covarianza S_g con n_g − 1 grados de libertad. Una fila va al grupo con el mayor −½ ln|S_g| − ½D²_g(x) + ln p_g, con D²_g(x) = (x − x̄_g)ᵀS_g⁻¹(x − x̄_g). Las distancias al cuadrado generalizadas suman ln|S_g|, así que no son simétricas y no tienen por qué ser 0 de un grupo a sí mismo.";
    detailsDscEqual: "The prior probabilities p_g are equal, 1/{g} each.", "Las probabilidades previas p_g son iguales, 1/{g} cada una.";
    detailsDscProportional: "The prior probabilities p_g are the groups' shares of the rows, right when the rows are a random sample of what will be classified.", "Las probabilidades previas p_g son las partes de las filas de cada grupo, lo correcto cuando las filas son una muestra aleatoria de lo que se va a clasificar.";
    detailsDscGiven: "The prior probabilities p_g were given, scaled to add up to 1.", "Las probabilidades previas p_g se dieron, escaladas para sumar 1.";
    detailsDscPosterior: "The probabilities of the groups are the posterior ones, e^(s_g)/Σe^(s_h) with s_g the scores above, worked from their differences so that small ones keep their digits. They assume multivariate normal predictors in each group.", "Las probabilidades de los grupos son las posteriores, e^(s_g)/Σe^(s_h) con s_g las puntuaciones de arriba, calculadas a partir de sus diferencias para que las pequeñas conserven sus dígitos. Suponen predictores normales multivariados en cada grupo.";
    detailsDscEqualSpread: "The linear rule also assumes that the groups share one covariance matrix; when their spreads differ clearly, compare its cross-validated count with the quadratic rule's.", "La regla lineal supone además que los grupos comparten una matriz de covarianza; cuando sus dispersiones difieren claramente, compara su conteo con validación cruzada con el de la regla cuadrática.";
    detailsDscHeld: "Cross-validation leaves out one row at a time (Lachenbruch and Mickey, 1968): the row's group mean and the covariance matrix without it are worked exactly by a rank-one update, not refitted, with the prior probabilities kept as they are.", "La validación cruzada deja fuera una fila cada vez (Lachenbruch y Mickey, 1968): la media del grupo de la fila y la matriz de covarianza sin ella se calculan de forma exacta con una actualización de rango uno, sin volver a ajustar, y las probabilidades previas se mantienen como están.";
    detailsDscSkipped: "{count} rows could not be held out, since without the row a predictor no longer varies within the groups.", "{count} filas no se pudieron dejar fuera, porque sin la fila un predictor deja de variar dentro de los grupos.";
    detailsDscAxes: "The discriminant axes are the eigenvectors a of W⁻¹B, the within and between sums of squares and products, scaled so that aᵀSa = 1: at most min(p, g − 1) = {k}, with eigenvalues {list}. The standardized coefficients are a times the pooled standard deviations, each axis with its largest one positive; the sign of an axis is arbitrary.", "Los ejes discriminantes son los vectores propios a de W⁻¹B, las sumas de cuadrados y productos dentro y entre grupos, escalados para que aᵀSa = 1: como máximo mín(p, g − 1) = {k}, con valores propios {list}. Los coeficientes estandarizados son a por las desviaciones estándar combinadas, cada eje con el mayor positivo; el signo de un eje es arbitrario.";
    detailsDscTied: "Axes with equal eigenvalues are free to turn among themselves, and an axis with eigenvalue 0 separates nothing, so their coefficients are not given.", "Los ejes con valores propios iguales pueden girar libremente entre sí, y un eje con valor propio 0 no separa nada, así que no se dan sus coeficientes.";
    detailsDscFar: "A row with no group is called far from every group when even the nearest one's D² is one that fewer than 1 in 1,000 of the group's own new rows would pass: D²·n_g(ν − p + 1)/((n_g + 1)·ν·p) follows F with p and ν − p + 1 degrees of freedom, ν those of its covariance matrix.", "Una fila sin grupo se considera lejos de todos cuando incluso la D² del más cercano es una que superaría menos de 1 de cada 1000 filas nuevas del propio grupo: D²·n_g(ν − p + 1)/((n_g + 1)·ν·p) sigue una F con p y ν − p + 1 grados de libertad, ν los de su matriz de covarianza.";
    detailsDscReference: "Fisher, Annals of Eugenics 7, 1936; Johnson and Wichern, Applied Multivariate Statistical Analysis, 6th ed., chapter 11.", "Fisher, Annals of Eugenics 7, 1936; Johnson y Wichern, Applied Multivariate Statistical Analysis, 6.ª ed., capítulo 11.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn size(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}

fn count(n: f64) -> Value {
    num("count", n)
}

struct Study<'a> {
    meta: &'a Value,
    value: &'a Value,
    levels: &'a [Value],
    names: &'a [Value],
    counts: Vec<f64>,
    n: f64,
    quadratic: bool,
}

/// The rows on a table's diagonal, and all of them.
fn right(table: &Value, g: usize) -> (f64, f64) {
    let own = (0..g).map(|k| f(&table[k][k])).sum();
    let all = (0..g).flat_map(|k| (0..g).map(move |j| (k, j))).map(|(k, j)| f(&table[k][j])).sum();
    (own, all)
}

impl<'a> Study<'a> {
    fn new(meta: &'a Value, value: &'a Value) -> Self {
        let levels = meta["levels"].as_array().map_or(&[][..], Vec::as_slice);
        Study {
            meta,
            value,
            levels,
            names: meta["names"].as_array().map_or(&[][..], Vec::as_slice),
            counts: (0..levels.len()).map(|k| f(&value["counts"][k])).collect(),
            n: f(&value["n"]),
            quadratic: meta["method"] == json!("quadratic"),
        }
    }

    fn level(&self, k: usize) -> Value {
        self.levels.get(k).cloned().unwrap_or(json!(""))
    }

    fn crossed(&self) -> bool {
        self.value["cross"].is_object()
    }

    /// The two groups nearest each other with their squared distance (the linear rule's).
    fn nearest(&self) -> Option<(usize, usize, f64)> {
        if self.quadratic {
            return None;
        }
        let g = self.levels.len();
        (0..g)
            .flat_map(|a| (a + 1..g).map(move |b| (a, b)))
            .map(|(a, b)| (a, b, f(&self.value["distances"][a][b])))
            .min_by(|x, y| x.2.total_cmp(&y.2))
    }

    /// Whether a new row lies farther from its nearest group than 999 of 1,000 of the group's own.
    fn far(&self, row: &Value) -> bool {
        let p = self.names.len() as f64;
        !(0..self.levels.len()).any(|k| {
            let own = self.counts[k];
            let nu = if self.quadratic { own - 1.0 } else { self.n - self.levels.len() as f64 };
            let rest = nu - p + 1.0;
            if rest <= 0.0 {
                return true;
            }
            let ratio = f(&row["distances"][k]) * own / ((own + 1.0) * nu);
            // P(F > ratio·rest/p) with p and rest degrees of freedom.
            beta_inc(rest / 2.0, p / 2.0, 1.0 / (1.0 + ratio), ratio / (1.0 + ratio), false) >= FAR
        })
    }

    fn left_out(&self, one: &str, many: &str) -> Option<Value> {
        match size(&self.value["leftOut"]) {
            0 => None,
            1 => Some(p(one)),
            left => Some(m(many, &[("count", count(left as f64))])),
        }
    }
}

fn percent(right: f64, all: f64) -> Value {
    num("fixed1", 100.0 * right / all)
}

/// The readings of a discriminant analysis.
pub fn discriminant_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let study = Study::new(meta, value);
    let g = study.levels.len();
    let counted = |key: &str, table: &Value| {
        let (own, all) = right(table, g);
        m(key, &[("right", count(own)), ("n", count(all)), ("percent", percent(own, all))])
    };
    let mut out = vec![counted("dscReadCorrect", &value["table"])];
    if study.crossed() && right(&value["cross"]["table"], g).1 > 0.0 {
        out.push(counted("dscReadHeld", &value["cross"]["table"]));
    }
    if let Some((a, b, d)) = study.nearest() {
        out.push(m("dscReadNear", &[("a", study.level(a)), ("b", study.level(b)), ("d", num("sig4", d))]));
    }
    let new = value["predicted"].as_array().map_or(&[][..], Vec::as_slice);
    for row in new.iter().take(MOST_ROWS) {
        let k = size(&row["placed"]);
        let key = if study.far(row) { "dscReadFar" } else { "dscReadNew" };
        let mut values = vec![("row", count(f(&row["row"]) + 1.0)), ("group", study.level(k))];
        if key == "dscReadNew" {
            values.push(("chance", num("fixed3", f(&row["posteriors"][k]))));
        }
        out.push(m(key, &values));
    }
    if new.len() > MOST_ROWS {
        out.push(m("dscReadMore", &[("count", count((new.len() - MOST_ROWS) as f64))]));
    }
    out.extend(study.left_out("dscReadLeftOutOne", "dscReadLeftOut"));
    out
}

/// In plain words and The details of a discriminant analysis.
pub fn discriminant_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let study = Study::new(meta, value);
    let (g, p_count) = (study.levels.len(), study.names.len());

    let what = if g <= MOST_GROUPS && p_count <= MOST_NAMES {
        m(
            "plainDscData",
            &[
                ("n", count(study.n)),
                ("g", count(g as f64)),
                ("groups", list(study.levels.to_vec())),
                ("names", list(study.names.to_vec())),
            ],
        )
    } else {
        m("plainDscDataMany", &[("n", count(study.n)), ("g", count(g as f64)), ("p", count(p_count as f64))])
    };
    let mut plain = vec![join(vec![p("plainDscIntro"), what])];

    // How well the rule does, by the fairer count where there is one, against naming one group.
    let (own, all) = right(&value["table"], g);
    let mut score = vec![m("plainDscCorrect", &[("right", count(own)), ("n", count(all)), ("percent", percent(own, all))])];
    let held = study.crossed().then(|| right(&value["cross"]["table"], g)).filter(|(_, all)| *all > 0.0);
    match held {
        Some((own, all)) => {
            score.push(m("plainDscHeld", &[("right", count(own)), ("n", count(all)), ("percent", percent(own, all))]));
        }
        None => score.push(p("plainDscNotHeld")),
    }
    let (fair, of) = held.unwrap_or((own, all));
    let base = study.counts.iter().copied().fold(0.0, f64::max);
    // The mistakes the rule removes, of those that naming the largest group would make.
    let gain = (fair / of - base / study.n) / (1.0 - base / study.n);
    let poor = gain <= 0.0;
    score.push(m(
        if poor {
            "plainDscNoBetter"
        } else if gain < 0.25 {
            "plainDscLittle"
        } else {
            "plainDscBetter"
        },
        &[("base", count(base)), ("n", count(study.n))],
    ));
    plain.push(join(score));

    // The commonest mistake, and the predictor that counts most.
    let table = if held.is_some() { &value["cross"]["table"] } else { &value["table"] };
    let mixed = || (0..g).flat_map(|k| (0..g).map(move |j| (k, j))).filter(|(k, j)| k != j).map(|(k, j)| (k, j, f(&table[k][j])));
    let mix = mixed().fold(None::<(usize, usize, f64)>, |best, one| if best.is_none_or(|b| one.2 > b.2) { Some(one) } else { best });
    let mut what = Vec::new();
    match mix {
        Some((k, j, times)) if times > 0.0 => what.push(m(
            if mixed().filter(|one| one.2 == times).count() > 1 { "plainDscMixTied" } else { "plainDscMix" },
            &[
                ("from", study.level(k)),
                ("to", study.level(j)),
                ("count", count(times)),
                ("of", count((0..g).map(|to| f(&table[k][to])).sum())),
            ],
        )),
        _ => what.push(p("plainDscNoMix")),
    }
    let axis = &value["axes"]["standardized"][0];
    if p_count > 1
        && !poor
        && let Some(coefficients) = axis.as_array()
    {
        let most = (0..p_count).max_by(|&a, &b| f(&coefficients[a]).abs().total_cmp(&f(&coefficients[b]).abs()));
        if let Some(j) = most {
            what.push(m("plainDscMost", &[("name", study.names[j].clone())]));
        }
    }
    plain.push(join(what));

    // The rows with no group.
    let new = value["predicted"].as_array().map_or(&[][..], Vec::as_slice);
    let any_far = new.iter().any(|row| study.far(row));
    if !new.is_empty() {
        let mut rows: Vec<Value> = new
            .iter()
            .take(MOST_ROWS)
            .map(|row| {
                let k = size(&row["placed"]);
                let chance = f(&row["posteriors"][k]);
                let at = ("row", count(f(&row["row"]) + 1.0));
                if study.far(row) {
                    return m("plainDscNewFar", &[at, ("group", study.level(k))]);
                }
                let said = if chance > 0.99 { p("plainDscSure") } else { m("plainDscPercent", &[("v", num("fixed0", 100.0 * chance))]) };
                m(if chance < CLOSE { "plainDscNewClose" } else { "plainDscNew" }, &[at, ("group", study.level(k)), ("chance", said)])
            })
            .collect();
        if new.len() > MOST_ROWS {
            rows.push(m("plainDscNewMore", &[("count", count((new.len() - MOST_ROWS) as f64))]));
        }
        plain.push(join(rows));
    }
    let least = study.counts.iter().copied().fold(f64::INFINITY, f64::min);
    let mut odd: Vec<Value> = study.left_out("plainDscLeftOutOne", "plainDscLeftOut").into_iter().collect();
    if least < 5.0 * p_count as f64 {
        odd.push(m("plainDscFew", &[("least", count(least)), ("p", count(p_count as f64))]));
    }
    if !odd.is_empty() {
        plain.push(join(odd));
    }
    plain.push(p(if poor { "plainDscNextOther" } else { "plainDscNext" }));

    // The details.
    let mut method = vec![m(
        if study.quadratic { "detailsDscQuadratic" } else { "detailsDscLinear" },
        &if study.quadratic {
            vec![("n", count(study.n)), ("g", count(g as f64)), ("p", count(p_count as f64))]
        } else {
            vec![("n", count(study.n)), ("g", count(g as f64)), ("p", count(p_count as f64)), ("df", count(study.n - g as f64))]
        },
    )];
    method.push(match study.meta["prior"].as_str() {
        Some("proportional") => p("detailsDscProportional"),
        Some("given") => p("detailsDscGiven"),
        _ => m("detailsDscEqual", &[("g", count(g as f64))]),
    });
    let mut details = vec![join(method)];
    let mut sure = vec![p("detailsDscPosterior")];
    if !study.quadratic {
        sure.push(p("detailsDscEqualSpread"));
    }
    details.push(join(sure));
    if study.crossed() {
        let mut held = vec![p("detailsDscHeld")];
        let skipped = f(&value["cross"]["skipped"]);
        if skipped > 0.0 {
            held.push(m("detailsDscSkipped", &[("count", count(skipped))]));
        }
        details.push(join(held));
    }
    let axes = &value["axes"];
    let eigenvalues = axes["eigenvalues"].as_array().map_or(&[][..], Vec::as_slice);
    let mut on_axes = vec![m(
        "detailsDscAxes",
        &[("k", count(eigenvalues.len() as f64)), ("list", list(eigenvalues.iter().map(|v| num("sig4", f(v))).collect()))],
    )];
    if axes["standardized"].as_array().is_some_and(|axes| axes.iter().any(Value::is_null)) {
        on_axes.push(p("detailsDscTied"));
    }
    details.push(join(on_axes));
    if any_far {
        details.push(p("detailsDscFar"));
    }
    details.push(p("detailsDscReference"));
    (plain, details)
}
