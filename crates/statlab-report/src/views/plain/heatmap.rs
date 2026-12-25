//! In plain words and The details for the heatmap (P10), with the words of its map, tables and
//! readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // The map and its key.
    hmTitle: "{what} by {rows} and {columns}", "{what} por {rows} y {columns}";
    hmKey: "Each cell takes the shade of the band its value falls in, darker for higher; a cell with no data is left empty.",
        "Cada celda toma el tono de la banda en que cae su valor, más oscuro cuanto más alto; una celda sin datos queda vacía.";
    hmKeyFew: "Each cell takes the shade of the band its value falls in, darker for higher; a dot marks a cell that rests on fewer than 5 values, and a cell with no data is left empty.",
        "Cada celda toma el tono de la banda en que cae su valor, más oscuro cuanto más alto; un punto marca una celda que descansa en menos de 5 valores, y una celda sin datos queda vacía.";
    hmKeyDiverging: "Each cell takes the shade of the band its value falls in: pale near {center}, blue below it and orange above, stronger the farther away; a cell with no data is left empty.",
        "Cada celda toma el tono de la banda en que cae su valor: pálido cerca de {center}, azul por debajo y naranja por encima, más intenso cuanto más lejos; una celda sin datos queda vacía.";
    hmKeyDivergingFew: "Each cell takes the shade of the band its value falls in: pale near {center}, blue below it and orange above, stronger the farther away; a dot marks a cell that rests on fewer than 5 values, and a cell with no data is left empty.",
        "Cada celda toma el tono de la banda en que cae su valor: pálido cerca de {center}, azul por debajo y naranja por encima, más intenso cuanto más lejos; un punto marca una celda que descansa en menos de 5 valores, y una celda sin datos queda vacía.";
    hmBand: "{from} to {to}", "{from} a {to}";
    hmEmptyCell: "no data", "sin datos";
    // What the cells hold.
    hmMean: "Mean", "Media";
    hmMedian: "Median", "Mediana";
    hmSum: "Sum", "Suma";
    hmCount: "Count", "Conteo";
    hmMinimum: "Minimum", "Mínimo";
    hmMaximum: "Maximum", "Máximo";
    hmStdev: "Standard deviation", "Desviación estándar";
    hmStatisticOf: "{statistic} of {name}", "{statistic} de {name}";
    hmCountOfRows: "Count of rows", "Conteo de filas";
    // Tables.
    hmTableCaption: "{what} by {rows} and {columns}", "{what} por {rows} y {columns}";
    hmCellsMean: "Mean of the cells", "Media de las celdas";
    hmMeansCaption: "{name}: mean of the cells ({what})", "{name}: media de las celdas ({what})";
    hmExtremesCaption: "Highest and lowest cells", "Celdas más alta y más baja";
    hmRowsBehind: "Values behind it", "Valores detrás";
    hmFewCaption: "Cells that rest on fewer than 5 values", "Celdas que descansan en menos de 5 valores";
    hmFewCaptionFirst: "Cells that rest on fewer than 5 values: the first {k} of {n}, those with the fewest first",
        "Celdas que descansan en menos de 5 valores: las primeras {k} de {n}, primero las de menos valores";
    // Readings.
    hmReadHighest: "Highest cell: {row}, {column}, at {value}.", "Celda más alta: {row}, {column}, con {value}.";
    hmReadRest: "The other cells of {row} average {rowRest} and the other cells of {column} {columnRest}, against {grand} over every cell.",
        "Las otras celdas de {row} promedian {rowRest} y las otras celdas de {column} {columnRest}, contra {grand} en todas las celdas.";
    hmReadLowest: "Lowest cell: {row}, {column}, at {value}.", "Celda más baja: {row}, {column}, con {value}.";
    hmReadFlat: "Every cell holds the same value, {value}.", "Todas las celdas tienen el mismo valor, {value}.";
    hmReadSingle: "Each cell holds a single value, so its color rests on that one value.", "Cada celda tiene un solo valor, así que su color descansa en ese único valor.";
    hmReadFew: "{k} of the {n} cells with data rest on fewer than 5 values.", "{k} de las {n} celdas con datos descansan en menos de 5 valores.";
    hmReadEmpty: "Pairings with no value, left empty: {k}.", "Combinaciones sin valor, que quedan vacías: {k}.";
    hmReadBelowOne: "1 cell lies below the scale's low end, {cap}, and takes the end's shade.", "1 celda queda por debajo del extremo bajo de la escala, {cap}, y toma el tono del extremo.";
    hmReadBelow: "{k} cells lie below the scale's low end, {cap}, and take the end's shade.", "{k} celdas quedan por debajo del extremo bajo de la escala, {cap}, y toman el tono del extremo.";
    hmReadAboveOne: "1 cell lies above the scale's high end, {cap}, and takes the end's shade.", "1 celda queda por encima del extremo alto de la escala, {cap}, y toma el tono del extremo.";
    hmReadAbove: "{k} cells lie above the scale's high end, {cap}, and take the end's shade.", "{k} celdas quedan por encima del extremo alto de la escala, {cap}, y toman el tono del extremo.";
    hmReadMissingOne: "1 row was left out for a missing category or value.", "1 fila quedó fuera por faltarle una categoría o el valor.";
    hmReadMissing: "{k} rows were left out for a missing category or value.", "{k} filas quedaron fuera por faltarles una categoría o el valor.";
    // In plain words.
    plainHmMean: "the average {name}", "el promedio de {name}";
    plainHmMedian: "the middle value of {name}", "el valor de en medio de {name}";
    plainHmSum: "the total of {name}", "el total de {name}";
    plainHmCount: "how many values of {name} there are", "cuántos valores de {name} hay";
    plainHmMinimum: "the lowest {name}", "el valor más bajo de {name}";
    plainHmMaximum: "the highest {name}", "el valor más alto de {name}";
    plainHmStdev: "how much {name} varies, as the typical distance of its values from their average",
        "cuánto varía {name}, como la distancia típica de sus valores a su promedio";
    plainHmRows: "how many rows of data there are", "cuántas filas de datos hay";
    plainHmAsk: "This map shows {what} for every pairing of {rows}, down the side, with {columns}, across. Each cell's shade tells how high its value is, as heat on a weather map does, and the key beside it says what range each shade covers.",
        "Este mapa muestra {what} para cada combinación de {rows}, a un lado, con {columns}, a lo ancho. El tono de cada celda dice qué tan alto es su valor, como el calor en un mapa del tiempo, y la clave junto a él dice qué rango cubre cada tono.";
    plainHmDiverging: "Pale cells are close to {center}; blue ones are below it and orange ones above.",
        "Las celdas pálidas están cerca de {center}; las azules están por debajo y las naranjas por encima.";
    plainHmFlat: "Every cell holds {value}, so the map shows no pattern.", "Todas las celdas tienen {value}, así que el mapa no muestra ningún patrón.";
    plainHmHighLow: "The highest cell is {row} with {column}, at {value}, and the lowest is {lowRow} with {lowColumn}, at {lowValue}.",
        "La celda más alta es {row} con {column}, con {value}, y la más baja es {lowRow} con {lowColumn}, con {lowValue}.";
    plainHmAlone: "The rest of {row} averages {rowRest} and the rest of {column} {columnRest}, close to the {grand} of the whole map, so it is that one pairing that stands out, not all of {row} or all of {column}. Look for what is special when the two come together.",
        "El resto de {row} promedia {rowRest} y el resto de {column} {columnRest}, cerca del {grand} de todo el mapa, así que lo que sobresale es esa combinación, no todo {row} ni todo {column}. Busca qué pasa de especial cuando se juntan las dos.";
    plainHmLine: "The rest of {line} runs high too: it averages {lineRest} against {grand} for the whole map. So look first at what is special about {line}, not at that one cell.",
        "El resto de {line} también está alto: promedia {lineRest} contra {grand} en todo el mapa. Así que mira primero qué tiene de especial {line}, no esa única celda.";
    plainHmBoth: "The rest of {row} averages {rowRest} and the rest of {column} {columnRest}, both above the {grand} of the whole map, so {row} and {column} each run high, and they meet in that cell.",
        "El resto de {row} promedia {rowRest} y el resto de {column} {columnRest}, ambos por encima del {grand} de todo el mapa, así que {row} y {column} están altos cada uno, y se juntan en esa celda.";
    plainHmSingle: "Each cell holds a single value, so one odd day or one slip in the data colors a cell on its own.",
        "Cada celda tiene un solo valor, así que un día raro o un error en los datos basta para colorear una celda.";
    plainHmFew: "Of the {n} cells with data, {k} rest on fewer than 5 values and carry a dot: one odd value can change their color, so trust them less.",
        "De las {n} celdas con datos, {k} descansan en menos de 5 valores y llevan un punto: un valor raro puede cambiarles el color, así que confía menos en ellas.";
    plainHmFewAll: "Every cell rests on fewer than 5 values: one odd value can change a color, so trust none of them on its own.",
        "Todas las celdas descansan en menos de 5 valores: un valor raro puede cambiar un color, así que no confíes en ninguna por sí sola.";
    plainHmEmpty: "Pairings left empty: {k}. They have no data, which is not the same as zero.", "Combinaciones que quedan vacías: {k}. No tienen datos, que no es lo mismo que cero.";
    plainHmOrder: "Rows and columns that look alike were put side by side, so blocks of color come together; the order itself says nothing else.",
        "Las filas y columnas parecidas se pusieron juntas, para que los bloques de color se reúnan; el orden en sí no dice nada más.";
    plainHmNext: "A map shows where to look, not whether a pattern is more than luck. Next: look at the values behind the strongest cell, and see whether it comes back in new data. To weigh the pattern against luck, run a test on the same columns.",
        "Un mapa muestra dónde mirar, no si un patrón es más que azar. Siguiente paso: mira los valores detrás de la celda más fuerte y ve si se repite en datos nuevos. Para comparar el patrón con el azar, haz una prueba con las mismas columnas.";
    // The details.
    detailsHmCells: "Each of the {rows} × {columns} cells takes one statistic of its rows: {what}. {n} rows with a row category, a column category and a value were used.",
        "Cada una de las {rows} × {columns} celdas toma un estadístico de sus filas: {what}. Se usaron {n} filas con categoría de fila, categoría de columna y valor.";
    detailsHmEmpty: "Cells with no value: {empty}; they stay empty, which is not a 0.", "Celdas sin valor: {empty}; quedan vacías, que no es un 0.";
    detailsHmCount: "Each of the {rows} × {columns} cells counts its rows. {n} rows with both categories were used; a pairing with none counts 0.",
        "Cada una de las {rows} × {columns} celdas cuenta sus filas. Se usaron {n} filas con las dos categorías; una combinación sin ninguna cuenta 0.";
    detailsHmMeans: "The means of a row, a column and the whole map are means of the cells, every cell with data weighing alike however many rows it holds; they part from the mean of the rows themselves when the cells hold different numbers. Tabulated statistics gives the latter.",
        "Las medias de una fila, de una columna y de todo el mapa son medias de las celdas, cada celda con datos pesando igual sin importar cuántas filas tenga; difieren de la media de las propias filas cuando las celdas tienen cantidades distintas. Estadísticas tabuladas da esta última.";
    detailsHmQuartile: "The median is the value at rank (n + 1)/2, as Descriptive statistics takes it.", "La mediana es el valor en el rango (n + 1)/2, como la toma Estadísticas descriptivas.";
    detailsHmStdev: "The standard deviation has n − 1 in its denominator, so a cell with one value has none.",
        "La desviación estándar lleva n − 1 en el denominador, así que una celda con un solo valor no la tiene.";
    detailsHmSequential: "Sequential scale: one hue from light to dark, its bands parted at every multiple of the smallest round step (1, 2, 2.5 or 5 times a power of 10) that puts at most 6 breaks strictly between {low} and {high}; a value on a break belongs to the band above it.",
        "Escala secuencial: un solo tono de claro a oscuro, con bandas separadas en cada múltiplo del menor paso redondo (1, 2, 2,5 o 5 por una potencia de 10) que pone a lo más 6 cortes estrictamente entre {low} y {high}; un valor sobre un corte pertenece a la banda de arriba.";
    detailsHmDiverging: "Diverging scale about {center}: a neutral band and up to 4 of each hue, parted at {center} ± s(k − ½) for the smallest round step s (1, 2, 2.5 or 5 times a power of 10) that reaches the farther end, so equal distances either way take equally strong shades.",
        "Escala divergente alrededor de {center}: una banda neutra y hasta 4 de cada tono, separadas en {center} ± s(k − ½) con el menor paso redondo s (1, 2, 2,5 o 5 por una potencia de 10) que llega al extremo más lejano, así que distancias iguales hacia cada lado toman tonos igual de intensos.";
    detailsHmCaps: "The scale's ends were set by hand; values beyond them take the end bands' shades, and the table and each cell's label keep their own values.",
        "Los extremos de la escala se fijaron a mano; los valores más allá toman los tonos de las bandas extremas, y la tabla y la etiqueta de cada celda conservan sus valores.";
    detailsHmCluster: "Clustered order: average linkage on the Euclidean distances between the lines' cells, over the cells both lines have and scaled up for those either lacks (d² times the number of cells over the number shared), drawn in the dendrogram's order. It shows likeness, not significance.",
        "Orden agrupado: enlace promedio sobre las distancias euclidianas entre las celdas de las líneas, en las celdas que ambas tienen y ampliadas por las que falten a alguna (d² por el número de celdas entre el de compartidas), dibujado en el orden del dendrograma. Muestra parecido, no significancia.";
    detailsHmByMean: "Lines ordered by mean run from the highest mean of the cells to the lowest.", "Las líneas ordenadas por media van de la media de las celdas más alta a la más baja.";
    detailsHmTest: "A heatmap is a display, not a test: with {cells} cells, the highest stands above the rest by chance alone too. To test it, General linear model gives the row, column and interaction terms for values, and Cross tabulation and chi-square the association for counts.",
        "Un mapa de calor es una gráfica, no una prueba: con {cells} celdas, la más alta sobresale también por puro azar. Para probarlo, Modelo lineal general da los términos de fila, columna e interacción para valores, y Tabulación cruzada y chi-cuadrada la asociación para conteos.";
    detailsHmReference: "Reference: Wilkinson and Friendly, \"The History of the Cluster Heat Map\", The American Statistician 63 (2009), 179–184.",
        "Referencia: Wilkinson y Friendly, \"The History of the Cluster Heat Map\", The American Statistician 63 (2009), 179–184.";
    // Glossary.
    hmCellTerm: "Cell", "Celda";
    glossaryHmCell: "one pairing of a row's category with a column's, colored by the value of the rows of data that have both.",
        "una combinación de la categoría de una fila con la de una columna, coloreada por el valor de las filas de datos que tienen ambas.";
    glossaryHmCellsMean: "the mean of a line's cells, each cell counting once however many values are behind it.",
        "la media de las celdas de una línea, cada celda contando una vez sin importar cuántos valores haya detrás.";
    hmClusterTerm: "Clustered order", "Orden agrupado";
    glossaryHmCluster: "rows or columns whose cells are alike are drawn side by side, so blocks of color come together.",
        "las filas o columnas cuyas celdas se parecen se dibujan juntas, para que los bloques de color se reúnan.";
}

/// In plain words and The details of a heatmap.
pub fn heatmap_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let text = |key: &str| json!(meta[key].as_str().unwrap_or_default());
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let count = |key: &str| value[key].as_u64().unwrap_or(0);
    let counts = |n: u64| num("count", n as f64);
    let (rows, columns) = (text("rowName"), text("columnName"));
    let (cell_format, mean_format) = crate::scripts::heatmap::formats(meta, value);
    let statistic = meta["statistic"].as_str().unwrap_or("mean");
    let what = match meta["valueName"].as_str() {
        None => p("plainHmRows"),
        Some(name) => m(
            match statistic {
                "median" => "plainHmMedian",
                "sum" => "plainHmSum",
                "count" => "plainHmCount",
                "minimum" => "plainHmMinimum",
                "maximum" => "plainHmMaximum",
                "stdev" => "plainHmStdev",
                _ => "plainHmMean",
            },
            &[("name", json!(name))],
        ),
    };
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    let mut said = vec![m("plainHmAsk", &[("what", what), ("rows", rows.clone()), ("columns", columns.clone())])];
    let center = number(&meta["center"]);
    if center.is_finite() {
        said.push(m("plainHmDiverging", &[("center", num("sig6", center))]));
    }
    plain.push(join(said));

    // A level with its factor's name when it is a bare number: "Hour 3" rather than "3".
    let level = |name: &str, levels: &str, index: &Value| -> Value {
        let label = index.as_u64().and_then(|i| meta[levels][i as usize].as_str()).unwrap_or_default();
        if label.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            m("tbLevel", &[("factor", text(name)), ("level", json!(label))])
        } else {
            json!(label)
        }
    };
    let (high, low) = (&value["highest"], &value["lowest"]);
    let (top, grand) = (number(&high["value"]), number(&value["grand"]));
    if high["value"] == low["value"] {
        plain.push(m("plainHmFlat", &[("value", num(&cell_format, top))]));
    } else {
        let (row, column) = (level("rowName", "rowLevels", &high["row"]), level("columnName", "columnLevels", &high["column"]));
        let mut said = vec![m(
            "plainHmHighLow",
            &[
                ("row", row.clone()),
                ("column", column.clone()),
                ("value", num(&cell_format, top)),
                ("lowRow", level("rowName", "rowLevels", &low["row"])),
                ("lowColumn", level("columnName", "columnLevels", &low["column"])),
                ("lowValue", num(&cell_format, number(&low["value"]))),
            ],
        )];
        let (row_rest, column_rest) = (number(&high["rowRest"]), number(&high["columnRest"]));
        if row_rest.is_finite() && column_rest.is_finite() {
            // A line runs high too when its other cells stand at least a third of the way from the
            // map's mean to the highest cell.
            let runs_high = |rest: f64| rest - grand >= (top - grand) / 3.0;
            let mean = |v: f64| num(&mean_format, v);
            said.push(match (runs_high(row_rest), runs_high(column_rest)) {
                (true, false) => m("plainHmLine", &[("line", row), ("lineRest", mean(row_rest)), ("grand", mean(grand))]),
                (false, true) => m("plainHmLine", &[("line", column), ("lineRest", mean(column_rest)), ("grand", mean(grand))]),
                (both, _) => m(
                    if both { "plainHmBoth" } else { "plainHmAlone" },
                    &[
                        ("row", row),
                        ("column", column),
                        ("rowRest", mean(row_rest)),
                        ("columnRest", mean(column_rest)),
                        ("grand", mean(grand)),
                    ],
                ),
            });
        }
        plain.push(join(said));
    }
    let counted = meta["valueName"].is_null();
    let (few, filled) = (count("few"), count("filled"));
    let mut trust = Vec::new();
    if !counted {
        if count("single") == filled {
            trust.push(p("plainHmSingle"));
        } else if few == filled {
            trust.push(p("plainHmFewAll"));
        } else if few > 0 {
            trust.push(m("plainHmFew", &[("k", counts(few)), ("n", counts(filled))]));
        }
    }
    if count("empty") > 0 {
        trust.push(m("plainHmEmpty", &[("k", counts(count("empty")))]));
    }
    let clustered = meta["rowOrder"] == "cluster" || meta["columnOrder"] == "cluster";
    if clustered {
        trust.push(p("plainHmOrder"));
    }
    if !trust.is_empty() {
        plain.push(join(trust));
    }
    plain.push(p("plainHmNext"));

    let (nr, nc) = (value["rows"].as_array().map_or(0, Vec::len) as u64, value["columns"].as_array().map_or(0, Vec::len) as u64);
    let mut cells = vec![if counted {
        m("detailsHmCount", &[("rows", counts(nr)), ("columns", counts(nc)), ("n", counts(count("N")))])
    } else {
        m(
            "detailsHmCells",
            &[
                ("rows", counts(nr)),
                ("columns", counts(nc)),
                ("what", crate::scripts::heatmap::values_name(meta)),
                ("n", counts(count("N"))),
            ],
        )
    }];
    if !counted && count("empty") > 0 {
        cells.push(m("detailsHmEmpty", &[("empty", counts(count("empty")))]));
    }
    if !counted && statistic == "median" {
        cells.push(p("detailsHmQuartile"));
    } else if !counted && statistic == "stdev" {
        cells.push(p("detailsHmStdev"));
    }
    details.push(join(cells));
    details.push(p("detailsHmMeans"));
    let (bottom, top) = (number(&low["value"]), number(&high["value"]));
    let end = |key: &str, own: f64| num("sig6", meta[key].as_f64().unwrap_or(own));
    let mut scale = vec![if center.is_finite() {
        m("detailsHmDiverging", &[("center", num("sig6", center))])
    } else {
        m("detailsHmSequential", &[("low", end("low", bottom)), ("high", end("high", top))])
    }];
    if !meta["low"].is_null() || !meta["high"].is_null() {
        scale.push(p("detailsHmCaps"));
    }
    details.push(join(scale));
    if clustered {
        details.push(p("detailsHmCluster"));
    }
    if meta["rowOrder"] == "mean" || meta["columnOrder"] == "mean" {
        details.push(p("detailsHmByMean"));
    }
    details.push(m("detailsHmTest", &[("cells", counts(filled))]));
    if clustered {
        details.push(p("detailsHmReference"));
    }
    (plain, details)
}
