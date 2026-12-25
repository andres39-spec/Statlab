//! In plain words and The details for Tabulated statistics (P10), with the words of its tables and
//! readings.

use serde_json::Value;

use super::{join, list, m, num, p};

words! {
    // Tables.
    tbMissing: "N*", "N*";
    tbStdev: "StDev", "Desv.Est.";
    tbVariance: "Variance", "Varianza";
    tbQ1: "Q1", "Q1";
    tbQ3: "Q3", "Q3";
    tbRowPercent: "% of row", "% de la fila";
    tbColumnPercent: "% of column", "% de la columna";
    tbTotalPercent: "% of total", "% del total";
    tbCaptionOne: "{name} by {rows}", "{name} por {rows}";
    tbLayerCaption: "{caption}, {factor}: {level}", "{caption}, {factor}: {level}";
    tbLevel: "{factor} {level}", "{factor} {level}";
    // Readings.
    tbReadRows: "{n} rows have every factor.", "{n} filas tienen todos los factores.";
    tbReadMeans: "Mean of {name}: {overall} overall, highest {highest} ({high}) and lowest {lowest} ({low}).",
        "Media de {name}: {overall} en total, la más alta {highest} ({high}) y la más baja {lowest} ({low}).";
    tbReadMissingOne: "1 row was left out for a missing factor.", "1 fila quedó fuera por faltarle un factor.";
    tbReadMissing: "{k} rows were left out for a missing factor.", "{k} filas quedaron fuera por faltarles un factor.";
    // In plain words.
    plainTbAsk: "This sorts the {n} rows of data into groups by {factors}, and works out the same numbers for each group. The lines and columns called All take every group together.",
        "Esto reparte las {n} filas de datos en grupos por {factors}, y calcula los mismos números para cada grupo. Las líneas y columnas llamadas Todos toman todos los grupos juntos.";
    plainTbMeans: "The average {name} is {overall} over all of them. Group by group it is highest for {high}, at {highest}, and lowest for {low}, at {lowest}, {gap} apart.",
        "El promedio de {name} es {overall} en total. Grupo por grupo es más alto en {high}, con {highest}, y más bajo en {low}, con {lowest}, a {gap} de distancia.";
    plainTbSame: "The average {name} is {overall}, the same in every group.", "El promedio de {name} es {overall}, igual en todos los grupos.";
    plainTbMore: "The tables give the other columns the same way.", "Las tablas dan las otras columnas de la misma forma.";
    plainTbCounts: "The largest group of {name} is {high}, with {highest} values, and the smallest is {low}, with {lowest}.",
        "El grupo más grande de {name} es {high}, con {highest} valores, y el más pequeño es {low}, con {lowest}.";
    plainTbFew: "The smallest group holds {n} values. A group that small can sit high or low because of one odd value, so do not lean on it.",
        "El grupo más pequeño tiene {n} valores. Un grupo tan pequeño puede quedar alto o bajo por un solo valor raro, así que no te apoyes en él.";
    plainTbFewOne: "The smallest group holds a single value, which says nothing about how much that group varies, so do not lean on it.",
        "El grupo más pequeño tiene un solo valor, que no dice nada de cuánto varía ese grupo, así que no te apoyes en él.";
    plainTbNone: "At least one pairing has no values at all; its cells show a star.", "Al menos una combinación no tiene ningún valor; sus celdas muestran un asterisco.";
    plainTbNext: "A table describes these data; it does not say whether the groups differ by more than luck, and some gap always shows. Next: draw the values themselves, with a boxplot for instance, and run a test that compares the averages before acting on a gap.",
        "Una tabla describe estos datos; no dice si los grupos difieren por más que azar, y siempre aparece alguna diferencia. Siguiente paso: grafica los propios valores, con una gráfica de caja por ejemplo, y haz una prueba que compare los promedios antes de actuar por una diferencia.";
    // The details.
    detailsTbCells: "Each cell takes the statistics of the rows with its levels, as Descriptive statistics works them: missing values (N*) left out, the standard deviation and variance with n − 1, the quartiles at rank (n + 1)p of the sorted values.",
        "Cada celda toma los estadísticos de las filas con sus niveles, como los calcula Estadísticas descriptivas: sin los valores faltantes (N*), la desviación estándar y la varianza con n − 1, los cuartiles en el rango (n + 1)p de los valores ordenados.";
    detailsTbMargins: "The margins (All) are worked from the rows themselves, not from the cells: the margin's mean is Σnᵢx̄ᵢ/Σnᵢ, so larger groups weigh more, and with unequal groups it can part from the mean of the means and even turn a comparison round (Simpson's paradox).",
        "Los márgenes (Todos) se calculan de las propias filas, no de las celdas: la media del margen es Σnᵢx̄ᵢ/Σnᵢ, así que los grupos más grandes pesan más, y con grupos desiguales puede apartarse de la media de las medias e incluso invertir una comparación (paradoja de Simpson).";
    detailsTbPercents: "The percents are of N, the values present in the cell: over its row's, its column's or its table's total N; with layers, within each layer.",
        "Los porcentajes son de N, los valores presentes en la celda: sobre el N total de su fila, de su columna o de su tabla; con capas, dentro de cada capa.";
    detailsTbTest: "Nothing here is a test. For one factor, One-way ANOVA compares the means and Test for equal variances the spreads; for two or three, General linear model separates each factor's effect from their interaction and from unequal group sizes.",
        "Nada de esto es una prueba. Para un factor, ANOVA de un factor compara las medias y Prueba de varianzas iguales las dispersiones; para dos o tres, Modelo lineal general separa el efecto de cada factor de su interacción y del tamaño desigual de los grupos.";
    // Glossary.
    glossaryTbAll: "every level of the factor taken together, from the rows themselves.", "todos los niveles del factor juntos, a partir de las propias filas.";
    glossaryTbCount: "how many values the group has, missing ones left out.", "cuántos valores tiene el grupo, sin contar los faltantes.";
    glossaryTbMissing: "how many of the group's rows have no value.", "cuántas filas del grupo no tienen valor.";
    glossaryTbSum: "the group's values added up.", "los valores del grupo sumados.";
    glossaryTbMean: "the average: the sum over the number of values.", "el promedio: la suma entre el número de valores.";
    glossaryTbStdev: "the standard deviation: how far the group's values typically lie from their mean.", "la desviación estándar: qué tan lejos están típicamente los valores del grupo de su media.";
    glossaryTbVariance: "the standard deviation squared, in the data's units squared.", "la desviación estándar al cuadrado, en las unidades de los datos al cuadrado.";
    glossaryTbQ1: "the first quartile: a quarter of the group's values are at or below it.", "el primer cuartil: una cuarta parte de los valores del grupo está en él o por debajo.";
    glossaryTbMedian: "the middle value once the group's values are sorted.", "el valor de en medio al ordenar los valores del grupo.";
    glossaryTbQ3: "the third quartile: three quarters of the group's values are at or below it.", "el tercer cuartil: tres cuartas partes de los valores del grupo están en él o por debajo.";
    glossaryTbRowPercent: "the cell's share of the values in its row.", "la parte que tiene la celda de los valores de su fila.";
    glossaryTbColumnPercent: "the cell's share of the values in its column.", "la parte que tiene la celda de los valores de su columna.";
    glossaryTbTotalPercent: "the cell's share of all the values in the table.", "la parte que tiene la celda de todos los valores de la tabla.";
}

/// How many variables In plain words tells one by one.
const TOLD: usize = 3;

/// In plain words and The details of tabulated statistics.
pub fn tabulated_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let empty = Vec::new();
    let factors = meta["factors"].as_array().unwrap_or(&empty);
    let names = meta["names"].as_array().unwrap_or(&empty);
    let statistics: Vec<&str> = meta["statistics"].as_array().unwrap_or(&empty).iter().filter_map(Value::as_str).collect();
    let labels = crate::scripts::tabulated::labels(meta, value).unwrap_or_default();
    let place = |name: &str| statistics.iter().position(|s| *s == name);
    let (rows, columns) = (labels.first().map_or(0, Vec::len), labels.get(1).map_or(1, Vec::len));
    // A cell's levels in words: "Line A and Shift 2".
    let group = |i: usize, j: usize| {
        let level = |f: usize, at: usize| m("tbLevel", &[("factor", factors[f].clone()), ("level", labels[f][at].clone())]);
        let mut parts = vec![level(0, i)];
        if labels.len() > 1 {
            parts.push(level(1, j));
        }
        list(parts)
    };
    // The table of every layer together, for each variable.
    let whole = |v: usize| value["cells"][v].as_array().and_then(|layers| layers.last()).and_then(Value::as_array);

    let n = value["N"].as_u64().unwrap_or(0);
    let mut plain = vec![m("plainTbAsk", &[("n", num("count", n as f64)), ("factors", list(factors.clone()))])];
    let mut told = Vec::new();
    let mut smallest = None::<f64>;
    let mut none = false;
    for (v, name) in names.iter().enumerate() {
        let Some(layer) = whole(v) else { continue };
        if let Some(at) = place("count") {
            for line in layer.iter().take(rows) {
                for cell in line.as_array().unwrap_or(&empty).iter().take(columns) {
                    match cell.get(at).and_then(Value::as_f64) {
                        Some(count) if count > 0.0 => smallest = Some(smallest.map_or(count, |least| least.min(count))),
                        _ => none = true,
                    }
                }
            }
        }
        if v >= TOLD {
            continue;
        }
        let ends = |at: usize| crate::scripts::tabulated::extremes(layer, rows, columns, at);
        if let Some(at) = place("mean") {
            let format = crate::scripts::tabulated::mean_format(meta, v);
            let overall = layer.last().and_then(Value::as_array).and_then(|line| line.last()).and_then(|cell| cell[at].as_f64());
            let Some(overall) = overall else { continue };
            told.push(match ends(at) {
                Some((high, low)) => m(
                    "plainTbMeans",
                    &[
                        ("name", name.clone()),
                        ("overall", num(&format, overall)),
                        ("high", group(high.0, high.1)),
                        ("highest", num(&format, high.2)),
                        ("low", group(low.0, low.1)),
                        ("lowest", num(&format, low.2)),
                        ("gap", num(&format, high.2 - low.2)),
                    ],
                ),
                None => m("plainTbSame", &[("name", name.clone()), ("overall", num(&format, overall))]),
            });
        } else if let Some((high, low)) = place("count").and_then(ends) {
            told.push(m(
                "plainTbCounts",
                &[
                    ("name", name.clone()),
                    ("high", group(high.0, high.1)),
                    ("highest", num("count", high.2)),
                    ("low", group(low.0, low.1)),
                    ("lowest", num("count", low.2)),
                ],
            ));
        }
    }
    if names.len() > TOLD && !told.is_empty() {
        told.push(p("plainTbMore"));
    }
    if !told.is_empty() {
        plain.push(join(told));
    }
    let mut trust = Vec::new();
    match smallest {
        Some(1.0) => trust.push(p("plainTbFewOne")),
        Some(least) if least < 5.0 => trust.push(m("plainTbFew", &[("n", num("count", least))])),
        _ => {}
    }
    if none {
        trust.push(p("plainTbNone"));
    }
    if !trust.is_empty() {
        plain.push(join(trust));
    }
    plain.push(p("plainTbNext"));

    let mut details = vec![p("detailsTbCells"), p("detailsTbMargins")];
    if statistics.iter().any(|s| s.ends_with("Percent")) {
        details.push(p("detailsTbPercents"));
    }
    details.push(p("detailsTbTest"));
    (plain, details)
}
