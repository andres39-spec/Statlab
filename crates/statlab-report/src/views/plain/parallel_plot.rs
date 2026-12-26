//! In plain words and The details for the parallel coordinates plot (P10), with the words of its
//! tables and readings.

use serde_json::{Value, json};

use super::{chance, join, list, m, num, p};

words! {
    // Title and key.
    paxTitle: "Parallel coordinates plot of {axes} columns", "Gráfica de coordenadas paralelas de {axes} columnas";
    paxTitleBy: "Parallel coordinates plot of {axes} columns by {group}", "Gráfica de coordenadas paralelas de {axes} columnas por {group}";
    paxKey: "Each line is a row of the data, crossing each axis at its value; the numbers at an axis's ends are its lowest and highest places in the column's own units. A line breaks where a value is missing.",
        "Cada línea es una fila de los datos y cruza cada eje en su valor; los números en los extremos de un eje son sus lugares más bajo y más alto en las unidades de la columna. Una línea se corta donde falta un valor.";
    paxKeyGroups: "Each line is a row of the data, in its group's color, crossing each axis at its value; {top} is drawn last and thicker. The numbers at an axis's ends are in the column's own units, and a line breaks where a value is missing.",
        "Cada línea es una fila de los datos, en el color de su grupo, y cruza cada eje en su valor; {top} se dibuja al final y más gruesa. Los números en los extremos de un eje están en las unidades de la columna, y una línea se corta donde falta un valor.";
    paxRowTip: "Row {row}", "Fila {row}";
    paxRowTipGroup: "Row {row}: {group}", "Fila {row}: {group}";
    // Tables.
    paxAxesCaption: "The axes, left to right", "Los ejes, de izquierda a derecha";
    paxColumn: "Column", "Columna";
    paxMissing: "Missing", "Faltantes";
    paxMinimum: "Minimum", "Mínimo";
    paxMaximum: "Maximum", "Máximo";
    paxMean: "Mean", "Media";
    paxSd: "StDev", "Desv.Est.";
    paxBottom: "Bottom of the axis", "Pie del eje";
    paxTop: "Top of the axis", "Tope del eje";
    paxPairsCaption: "Neighboring axes", "Ejes vecinos";
    paxNeighbours: "Axes", "Ejes";
    paxBetween: "{a} – {b}", "{a} – {b}";
    paxR: "Correlation", "Correlación";
    paxP: "P-value", "Valor p";
    paxLinesShow: "The lines", "Las líneas";
    paxParallel: "Run parallel", "Van paralelas";
    paxCrossing: "Cross", "Se cruzan";
    paxNoPattern: "No clear pattern", "Sin patrón claro";
    paxGroupsCaption: "Groups", "Grupos";
    paxRows: "Rows", "Filas";
    paxComparisonCaption: "{top} against the rest, axis by axis", "{top} contra el resto, eje por eje";
    paxRest: "The rest", "El resto";
    paxApart: "Kept apart", "Separados";
    paxShare: "Share of pairs with {top} higher", "Proporción de pares con {top} más alto";
    paxYes: "Yes", "Sí";
    paxNo: "No", "No";
    // Readings.
    paxReadRows: "{rows} rows over {axes} axes.", "{rows} filas sobre {axes} ejes.";
    paxReadPartial: "Rows with a missing value, drawn in pieces: {count}.", "Filas con un valor faltante, dibujadas en tramos: {count}.";
    paxReadUngrouped: "Rows left out for having no {group}: {count}.", "Filas que quedaron fuera por no tener {group}: {count}.";
    paxReadSampled: "Only {count} rows, evenly spread over the data, are drawn; every number uses them all.",
        "Solo se dibujan {count} filas, repartidas de manera uniforme entre los datos; cada número las usa todas.";
    paxReadParallel: "Between {a} and {b} the lines run parallel (r = {r}).", "Entre {a} y {b} las líneas van paralelas (r = {r}).";
    paxReadCrossing: "Between {a} and {b} the lines cross (r = {r}).", "Entre {a} y {b} las líneas se cruzan (r = {r}).";
    paxReadNoneApart: "{top} stays apart from the rest on none of the {axes} axes.", "{top} no queda separado del resto en ninguno de los {axes} ejes.";
    paxReadApart: "{top} stays apart from the rest on {apart} of the {axes} axes; the chance that luck alone gives at least one such axis is at most {luck}.",
        "{top} queda separado del resto en {apart} de los {axes} ejes; la probabilidad de que el puro azar dé al menos un eje así es a lo más {luck}.";
    // In plain words.
    plainPaxAsk: "This plot shows every column of a row at once. Each upright line is a column, and each row of the data is a line that runs across them, crossing each one higher or lower as its value there is high or low.",
        "Esta gráfica muestra a la vez todas las columnas de una fila. Cada línea vertical es una columna, y cada fila de los datos es una línea que las recorre y cruza cada una más arriba o más abajo según su valor ahí sea alto o bajo.";
    plainPaxRange: "Each column has its own scale, from its smallest value to its largest, so two rows at the same height on different columns need not have the same value.",
        "Cada columna tiene su propia escala, de su valor más chico al más grande, así que dos filas a la misma altura en columnas distintas no tienen por qué tener el mismo valor.";
    plainPaxZ: "The columns are put on one footing: a line's height says how far its value is from that column's average, compared with how far that column's values usually are.",
        "Las columnas se ponen en igualdad de condiciones: la altura de una línea dice qué tan lejos está su valor del promedio de esa columna, comparado con lo lejos que suelen estar los valores de esa columna.";
    plainPaxCommon: "All the columns share one scale, so the same height means the same value everywhere; that makes sense only when they are in the same units.",
        "Todas las columnas comparten una escala, así que la misma altura significa el mismo valor en todas; eso tiene sentido solo cuando están en las mismas unidades.";
    plainPaxFlipped: "Drawn upside down, with the large values at the bottom: {names}.", "Dibujadas de cabeza, con los valores grandes abajo: {names}.";
    plainPaxPartial: "{count} of the {rows} rows lack a value somewhere, so their lines are drawn in pieces.",
        "A {count} de las {rows} filas les falta algún valor, así que sus líneas se dibujan en tramos.";
    plainPaxSampled: "With so many rows the picture draws only {count} of them, evenly spread; every number here uses them all.",
        "Con tantas filas la imagen dibuja solo {count}, repartidas de manera uniforme; cada número de aquí las usa todas.";
    plainPaxTogether: "{a} and {b} rise and fall together: rows high on one tend to be high on the other.",
        "{a} y {b} suben y bajan juntas: las filas altas en una tienden a ser altas en la otra.";
    plainPaxOpposite: "{a} and {b} go opposite ways: rows high on one tend to be low on the other.",
        "{a} y {b} van en sentidos opuestos: las filas altas en una tienden a ser bajas en la otra.";
    plainPaxCrossSeen: "In the picture the lines between them cross like an X.", "En la imagen las líneas entre ellas se cruzan como una X.";
    plainPaxParallelSeen: "In the picture the lines between them run side by side.", "En la imagen las líneas entre ellas van una junto a otra.";
    plainPaxMorePairs: "{count} more pairs of columns side by side show a link too; the table lists them.",
        "Otros {count} pares de columnas vecinas también muestran una relación; la tabla los lista.";
    plainPaxNoPairs: "No two columns side by side show a clear link: what their lines do there is no more than luck often gives.",
        "Ningún par de columnas vecinas muestra una relación clara: lo que hacen ahí sus líneas no es más de lo que el azar da a menudo.";
    plainPaxNeighboursOnly: "The plot compares only columns standing side by side; put two others next to each other to compare them.",
        "La gráfica compara solo columnas que están una junto a otra; pon juntas otras dos para compararlas.";
    plainPaxAboveOne: "On {names}, every row of {top} is higher than all the others.", "En {names}, cada fila de {top} es más alta que todas las demás.";
    plainPaxBelowOne: "On {names}, every row of {top} is lower than all the others.", "En {names}, cada fila de {top} es más baja que todas las demás.";
    plainPaxMixed: "On {names}, {top} and the rest overlap.", "En {names}, {top} y el resto se traslapan.";
    plainPaxNoneApart: "No column keeps {top} apart from the rest: on every one some of its rows sit among the others.",
        "Ninguna columna separa a {top} del resto: en todas, algunas de sus filas quedan entre las demás.";
    plainPaxLuckUnlikely: "If the columns had nothing to do with the groups, luck alone would split them like this on at least one column {chance}, so the split is a lead worth following.",
        "Si las columnas no tuvieran nada que ver con los grupos, el puro azar los separaría así en al menos una columna {chance}, así que la separación es una pista que vale la pena seguir.";
    plainPaxLuckLikely: "But with so few rows and this many columns to look at, luck alone would split the groups like this on at least one column {chance}, so take it as a lead to check, not a finding.",
        "Pero con tan pocas filas y tantas columnas que mirar, el puro azar separaría así a los grupos en al menos una columna {chance}, así que tómalo como una pista por revisar, no como un hallazgo.";
    plainPaxNextGroups: "Next: a picture like this points to suspects, not causes, and columns that change together cannot be told apart by it. Change the suspects one at a time, on purpose, and see whether the result follows.",
        "Siguiente paso: una imagen así señala sospechosos, no causas, y no puede distinguir entre columnas que cambian juntas. Cambia los sospechosos uno a la vez, a propósito, y ve si el resultado los sigue.";
    plainPaxNext: "Next: look for a line that leaves the bundle on some column, which marks an unusual row worth checking, and color the lines by a result such as pass or fail to see which columns go with it.",
        "Siguiente paso: busca una línea que se salga del grupo en alguna columna, que marca una fila inusual que vale la pena revisar, y colorea las líneas por un resultado, como pasa o falla, para ver qué columnas van con él.";
    // The details.
    detailsPaxRange: "Scaling: on each axis a value sits at (x − min)/(max − min), from its own column's minimum and maximum; a column with one value sits at the middle.",
        "Escala: en cada eje un valor queda en (x − mín)/(máx − mín), con el mínimo y el máximo de su propia columna; una columna con un solo valor queda a la mitad.";
    detailsPaxZ: "Scaling: each value as z = (x − x̄)/s of its own column, every axis spanning the same z, from the smallest of any column to the largest ({low} to {high}); a column with no spread sits at z = 0.",
        "Escala: cada valor como z = (x − x̄)/s de su propia columna, con todos los ejes cubriendo las mismas z, de la menor de cualquier columna a la mayor ({low} a {high}); una columna sin dispersión queda en z = 0.";
    detailsPaxCommon: "Scaling: one scale for every axis, from the smallest value of any column to the largest, in the data's own units.",
        "Escala: una sola escala para todos los ejes, del valor más chico de cualquier columna al más grande, en las unidades de los datos.";
    detailsPaxFlip: "A flipped axis is drawn at 1 less that place, so it runs from its maximum up to its minimum; the correlations in the table are the data's own, and The lines column reads them as drawn.",
        "Un eje invertido se dibuja en 1 menos ese lugar, así que va de su máximo abajo a su mínimo arriba; las correlaciones de la tabla son las de los datos, y la columna Las líneas las lee como se dibujan.";
    detailsPaxPairs: "Neighboring axes: Pearson's r over the rows with both values, with the two-sided t test of ρ = 0 on N − 2 degrees of freedom. Lines run parallel for r near 1 and cross at one place for r near −1. A pattern is named only when p < {alpha}, that is, 0.05 over the {pairs} pairs looked at (Bonferroni). A curved relationship can leave r near 0.",
        "Ejes vecinos: r de Pearson sobre las filas con ambos valores, con la prueba t bilateral de ρ = 0 con N − 2 grados de libertad. Las líneas van paralelas con r cerca de 1 y se cruzan en un punto con r cerca de −1. Un patrón se nombra solo cuando p < {alpha}, es decir, 0.05 entre los {pairs} pares revisados (Bonferroni). Una relación curva puede dejar r cerca de 0.";
    detailsPaxCompare: "{top} against the rest: on each axis, both ranges, whether they stay apart, and the share of pairs (one row of each side) in which the row of {top} is the higher, ties counting a half: Mann-Whitney's U over its largest value, n₁n₂. A share near 0 or 1 separates the sides; near 0.5 it does not.",
        "{top} contra el resto: en cada eje, ambos rangos, si quedan separados, y la proporción de pares (una fila de cada lado) en que la fila de {top} es la más alta, con los empates contando medio: la U de Mann-Whitney entre su valor máximo, n₁n₂. Una proporción cerca de 0 o de 1 separa los lados; cerca de 0.5, no.";
    detailsPaxLuck: "Luck: sides of k and n − k rows stay apart on an axis unrelated to them with probability 2/C(n, k) (no ties); the sum over the axes, {luck}, bounds the chance that at least one does. Axes that move together are not separate pieces of evidence, and the groups were not assigned at random, so separation shows association, not cause.",
        "Azar: lados de k y n − k filas quedan separados en un eje sin relación con ellos con probabilidad 2/C(n, k) (sin empates); la suma sobre los ejes, {luck}, acota la probabilidad de que al menos uno lo haga. Ejes que se mueven juntos no son evidencias separadas, y los grupos no se asignaron al azar, así que la separación muestra asociación, no causa.";
    detailsPaxReference: "References: Inselberg, \"The plane with parallel coordinates\", The Visual Computer 1 (1985), 69–91; Wegman, \"Hyperdimensional data analysis using parallel coordinates\", Journal of the American Statistical Association 85 (1990), 664–675.",
        "Referencias: Inselberg, \"The plane with parallel coordinates\", The Visual Computer 1 (1985), 69–91; Wegman, \"Hyperdimensional data analysis using parallel coordinates\", Journal of the American Statistical Association 85 (1990), 664–675.";
    // Glossary.
    paxParallelTerm: "Parallel and crossing lines", "Líneas paralelas y cruzadas";
    glossaryPaxParallel: "between two neighboring axes, lines that keep their order mean the two columns rise together; lines that cross in an X mean one falls as the other rises.",
        "entre dos ejes vecinos, líneas que conservan su orden significan que las dos columnas suben juntas; líneas que se cruzan en X significan que una baja cuando la otra sube.";
    paxApartTerm: "Kept apart", "Separados";
    glossaryPaxApart: "on that axis every value of the group is above, or below, every value of the rest.",
        "en ese eje cada valor del grupo está por encima, o por debajo, de cada valor del resto.";
    paxZTerm: "Z-score", "Puntuación z";
    glossaryPaxZ: "how many standard deviations a value lies above (or, when negative, below) its column's mean.",
        "cuántas desviaciones estándar queda un valor por encima (o, si es negativa, por debajo) de la media de su columna.";
}

fn count(n: u64) -> Value {
    num("count", n as f64)
}

/// The most linked pairs told one by one; the rest are counted.
const MOST_PAIRS: usize = 3;

/// In plain words and The details of a parallel coordinates plot.
pub fn parallel_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let none = Vec::new();
    let names = meta["names"].as_array().unwrap_or(&none);
    let labels = meta["labels"].as_array().unwrap_or(&none);
    let pairs = value["pairs"].as_array().unwrap_or(&none);
    let of = |k: usize| names.get(k).cloned().unwrap_or(json!(""));
    let as_name = |k: usize| m("anomName", &[("name", of(k))]);
    let scale = meta["scale"].as_str().unwrap_or("range");
    let rows = value["rows"].as_u64().unwrap_or(0);
    let flipped: Vec<usize> =
        meta["flipped"].as_array().unwrap_or(&none).iter().enumerate().filter(|(_, v)| v.as_bool() == Some(true)).map(|(k, _)| k).collect();
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    plain.push(p("plainPaxAsk"));
    let mut said = vec![p(match scale {
        "z" => "plainPaxZ",
        "common" => "plainPaxCommon",
        _ => "plainPaxRange",
    })];
    if !flipped.is_empty() {
        said.push(m("plainPaxFlipped", &[("names", list(flipped.iter().map(|&k| as_name(k)).collect()))]));
    }
    let partial = value["partial"].as_u64().unwrap_or(0);
    if partial > 0 {
        said.push(m("plainPaxPartial", &[("count", count(partial)), ("rows", count(rows))]));
    }
    let drawn = value["lines"].as_array().map_or(0, Vec::len) as u64;
    if drawn < rows {
        said.push(m("plainPaxSampled", &[("count", count(drawn))]));
    }
    plain.push(join(said));

    let comparison = value["comparison"].as_object();
    if let Some(comparison) = comparison {
        let top = comparison["group"].as_u64().and_then(|g| labels.get(g as usize)).cloned().unwrap_or(json!(""));
        let axes = comparison["axes"].as_array().unwrap_or(&none);
        let (mut above, mut below, mut mixed) = (Vec::new(), Vec::new(), Vec::new());
        for (k, axis) in axes.iter().enumerate() {
            match (axis["apart"].as_bool(), axis["share"].as_f64()) {
                (Some(true), Some(share)) if share > 0.5 => above.push(as_name(k)),
                (Some(true), _) => below.push(as_name(k)),
                (_, Some(_)) => mixed.push(as_name(k)),
                _ => {}
            }
        }
        if above.is_empty() && below.is_empty() {
            plain.push(m("plainPaxNoneApart", &[("top", top.clone())]));
        } else {
            let mut said = Vec::new();
            for (key, found) in [("plainPaxAboveOne", above), ("plainPaxBelowOne", below), ("plainPaxMixed", mixed)] {
                if !found.is_empty() {
                    said.push(m(key, &[("names", list(found)), ("top", top.clone())]));
                }
            }
            plain.push(join(said));
            let luck = comparison["luck"].as_f64().unwrap_or(1.0);
            plain.push(m(if luck < 0.05 { "plainPaxLuckUnlikely" } else { "plainPaxLuckLikely" }, &[("chance", chance(luck))]));
        }
    }

    let mut said = Vec::new();
    let mut linked: Vec<(usize, &Value, bool)> = pairs
        .iter()
        .enumerate()
        .filter_map(|(k, pair)| Some((k, pair, crate::scripts::parallel_plot::pattern(pair, pairs.len())?)))
        .collect();
    let strength = |pair: &Value| pair["r"].as_f64().unwrap_or(0.0).abs();
    linked.sort_by(|a, b| strength(b.1).total_cmp(&strength(a.1)));
    let more = linked.len().saturating_sub(MOST_PAIRS);
    for (k, pair, shown) in linked.into_iter().take(MOST_PAIRS) {
        let together = pair["r"].as_f64().unwrap_or(0.0) > 0.0;
        said.push(m(if together { "plainPaxTogether" } else { "plainPaxOpposite" }, &[("a", of(k)), ("b", of(k + 1))]));
        said.push(p(if shown { "plainPaxParallelSeen" } else { "plainPaxCrossSeen" }));
    }
    if said.is_empty() {
        said.push(p("plainPaxNoPairs"));
    }
    if more > 0 {
        said.push(m("plainPaxMorePairs", &[("count", count(more as u64))]));
    }
    if names.len() > 2 {
        said.push(p("plainPaxNeighboursOnly"));
    }
    plain.push(join(said));
    plain.push(p(if comparison.is_some() { "plainPaxNextGroups" } else { "plainPaxNext" }));

    details.push(match scale {
        "z" => {
            // The z at an axis's ends, from any axis with a spread.
            let ends = value["axes"].as_array().unwrap_or(&none).iter().find_map(|axis| {
                let (mean, sd) = (axis["mean"].as_f64()?, axis["sd"].as_f64().filter(|sd| *sd > 0.0)?);
                let (a, b) = ((axis["bottom"].as_f64()? - mean) / sd, (axis["top"].as_f64()? - mean) / sd);
                Some((a.min(b), a.max(b)))
            });
            let (low, high) = ends.unwrap_or((0.0, 0.0));
            m("detailsPaxZ", &[("low", num("fixed2", low)), ("high", num("fixed2", high))])
        }
        "common" => p("detailsPaxCommon"),
        _ => p("detailsPaxRange"),
    });
    if !flipped.is_empty() {
        details.push(p("detailsPaxFlip"));
    }
    details.push(m("detailsPaxPairs", &[("alpha", num("sig3", 0.05 / pairs.len().max(1) as f64)), ("pairs", count(pairs.len() as u64))]));
    if let Some(comparison) = comparison {
        let top = comparison["group"].as_u64().and_then(|g| labels.get(g as usize)).cloned().unwrap_or(json!(""));
        details.push(m("detailsPaxCompare", &[("top", top)]));
        details.push(m("detailsPaxLuck", &[("luck", num("sig3", comparison["luck"].as_f64().unwrap_or(f64::NAN)))]));
    }
    details.push(p("detailsPaxReference"));
    (plain, details)
}
