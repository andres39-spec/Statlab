//! In plain words and The details for correspondence analysis (P11), with the words of its tables,
//! maps and readings.

use serde_json::{Value, json};

use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value};

/// The level of the chi-square test.
const ALPHA: f64 = 0.05;
/// A standardized residual from which a cell stands out.
const STRONG: f64 = 2.0;
/// The most cells, and the most categories of one side of an axis, In plain words names.
const MOST: usize = 3;
const MOST_SIDE: usize = 5;
/// The share of a point's own pattern below which the map shows it badly.
const POOR: f64 = 0.5;

words! {
    // Tables and maps.
    crsTest: "Test that the rows and columns are independent", "Prueba de que las filas y las columnas son independientes";
    crsChi: "Chi-square", "Chi-cuadrada";
    crsDf: "DF", "GL";
    crsP: "P", "P";
    crsTotal: "Total", "Total";
    crsInertia: "Inertia", "Inercia";
    crsAxes: "Inertia by axis", "Inercia por eje";
    crsAxis: "Axis", "Eje";
    crsPercent: "%", "%";
    crsCumulative: "Cumulative %", "% acumulado";
    crsAdjusted: "Adjusted inertia", "Inercia ajustada";
    crsAdjustedPercent: "Adjusted %", "% ajustado";
    crsRowPoints: "Rows: {name}", "Filas: {name}";
    crsColumnPoints: "Columns: {name}", "Columnas: {name}";
    crsExtraRowPoints: "Supplementary rows: {name}", "Filas suplementarias: {name}";
    crsExtraColumnPoints: "Supplementary columns: {name}", "Columnas suplementarias: {name}";
    crsCategories: "Categories", "Categorías";
    crsExtraCategories: "Supplementary categories", "Categorías suplementarias";
    crsVariable: "Variable", "Variable";
    crsCategory: "Category", "Categoría";
    crsQuality: "Quality", "Calidad";
    crsMass: "Mass", "Masa";
    crsShare: "Share of inertia", "Parte de la inercia";
    crsCoordinate: "Axis {k}", "Eje {k}";
    crsCorrelation: "Corr² {k}", "Corr² {k}";
    crsContribution: "Contribution {k}", "Contribución {k}";
    crsRowsName: "Rows", "Filas";
    crsColumnsName: "Columns", "Columnas";
    crsExtraSet: "{name} (supplementary)", "{name} (suplementaria)";
    crsCounts: "Counts", "Conteos";
    crsExpected: "Expected counts if rows and columns were independent", "Conteos esperados si filas y columnas fueran independientes";
    crsResiduals: "Standardized residuals", "Residuos estandarizados";
    crsRowProfiles: "Row profiles (% of each row)", "Perfiles de fila (% de cada fila)";
    crsColumnProfiles: "Column profiles (% of each column)", "Perfiles de columna (% de cada columna)";
    crsAxisShare: "Axis {k} ({share}%)", "Eje {k} ({share}%)";
    crsSymmetricMap: "Symmetric map", "Mapa simétrico";
    crsRowMap: "Asymmetric map: rows among the columns", "Mapa asimétrico: filas entre las columnas";
    crsColumnMap: "Asymmetric map: columns among the rows", "Mapa asimétrico: columnas entre las filas";
    crsCategoryMap: "Map of the categories", "Mapa de las categorías";
    crsSymmetricKey: "Rows near each other have similar profiles, and so do columns; a row and a column far from the center the same way go together, but the gap between them has no measure.", "Las filas cercanas entre sí tienen perfiles parecidos, y lo mismo las columnas; una fila y una columna lejos del centro hacia el mismo lado van juntas, pero la distancia entre ellas no mide nada.";
    crsRowKey: "Each column stands where a row made only of it would; each row is the average of the columns, weighed by its profile.", "Cada columna está donde estaría una fila hecha solo de ella; cada fila es el promedio de las columnas, ponderado por su perfil.";
    crsColumnKey: "Each row stands where a column made only of it would; each column is the average of the rows, weighed by its profile.", "Cada fila está donde estaría una columna hecha solo de ella; cada columna es el promedio de las filas, ponderado por su perfil.";
    crsCategoryKey: "Categories the same rows tend to have lie near each other; those near the center are common or go with nothing in particular.", "Las categorías que suelen tener las mismas filas quedan cerca unas de otras; las que están cerca del centro son comunes o no van con nada en particular.";
    crsInertiaWord: "Inertia", "Inercia";
    crsMassWord: "Mass", "Masa";
    crsQualityWord: "Quality", "Calidad";
    crsContributionWord: "Contribution", "Contribución";
    // Glossary.
    glossaryCrsInertia: "how far the table is from independence, chi-square over the total count; the axes share it out, the first taking the most it can. For several variables, how far their categories lie from the center together.", "qué tan lejos está la tabla de la independencia, la chi-cuadrada entre el conteo total; los ejes se la reparten, y el primero toma todo lo que puede. Con varias variables, qué tan lejos del centro están sus categorías en conjunto.";
    glossaryCrsMass: "a category's share of the total count, its weight in drawing the axes.", "la parte del conteo total de una categoría, su peso al trazar los ejes.";
    glossaryCrsQuality: "how much of a point's distance from the center the axes given show, from 0 to 1: the sum of its squared correlations with them.", "qué parte de la distancia de un punto al centro muestran los ejes dados, de 0 a 1: la suma de sus correlaciones al cuadrado con ellos.";
    glossaryCrsContribution: "the part of an axis's inertia that a category makes; those of one side add up to 1.", "la parte de la inercia de un eje que aporta una categoría; las de un mismo lado suman 1.";
    // Readings.
    crsReadYes: "χ² = {chi} with {df} degrees of freedom, p = {p}: evidence at α = 0.05 that the rows and columns are related.", "χ² = {chi} con {df} grados de libertad, p = {p}: hay evidencia con α = 0.05 de que las filas y las columnas están relacionadas.";
    crsReadNo: "χ² = {chi} with {df} degrees of freedom, p = {p}: no evidence at α = 0.05 that the rows and columns are related.", "χ² = {chi} con {df} grados de libertad, p = {p}: no hay evidencia con α = 0.05 de que las filas y las columnas estén relacionadas.";
    crsReadFew: "{count} of {all} expected counts are below 5, so the p-value is approximate at best.", "{count} de {all} conteos esperados están por debajo de 5, así que el valor p es, a lo sumo, aproximado.";
    crsReadShare: "The first {m} axes show {share}% of the inertia.", "Los primeros {m} ejes muestran el {share}% de la inercia.";
    crsReadShareOne: "The first axis shows {share}% of the inertia.", "El primer eje muestra el {share}% de la inercia.";
    crsReadAdjusted: "Adjusted for what each variable shares with itself, they show {share}%.", "Ajustada por lo que cada variable comparte consigo misma, muestran el {share}%.";
    crsReadMore: "{row} with {column}: {seen} against {expected} expected (standardized residual {residual}).", "{row} con {column}: {seen} frente a {expected} esperados (residuo estandarizado {residual}).";
    crsReadAxis: "Axis {k}: {plus} against {minus}.", "Eje {k}: {plus} frente a {minus}.";
    crsReadPoor: "Quality below 0.5: {list}.", "Calidad por debajo de 0.5: {list}.";
    crsReadTied: "Axes with the same inertia have no direction of their own, so their coordinates are not given.", "Los ejes con la misma inercia no tienen una dirección propia, así que no se dan sus coordenadas.";
    crsReadLeftOut: "{count} rows with a missing value were left out.", "Se dejaron fuera {count} filas con algún valor faltante.";
    crsReadLeftOutOne: "One row with a missing value was left out.", "Se dejó fuera una fila con algún valor faltante.";
    crsReadBlank: "{count} blank cells were taken as 0.", "{count} celdas vacías se tomaron como 0.";
    crsReadBlankOne: "One blank cell was taken as 0.", "Una celda vacía se tomó como 0.";

    // In plain words.
    plainCrsIntro: "Correspondence analysis draws a table of counts as a map, so that you can see which rows go with which columns without reading every cell, as a map shows which towns are neighbors faster than a list of distances does.", "El análisis de correspondencia dibuja una tabla de conteos como un mapa, para ver qué filas van con qué columnas sin leer cada celda, igual que un mapa muestra qué pueblos son vecinos más rápido que una lista de distancias.";
    plainCrsData: "This table counts {n} in {rows} rows and {columns} columns.", "Esta tabla cuenta {n} en {rows} filas y {columns} columnas.";
    plainCrsYes: "The first question is whether there is anything to map. If the rows and columns had nothing to do with each other, the chance of counts this uneven from luck alone (the p-value) would be {p}: luck would give them {chance}. That is rarer than the usual cutoff of {cutoff}, so there is good reason to conclude that some rows go with some columns.", "La primera pregunta es si hay algo que dibujar. Si las filas y las columnas no tuvieran nada que ver, la probabilidad de conteos tan desiguales solo por azar (el valor p) sería {p}: el azar los daría {chance}. Eso es más raro que el corte habitual de {cutoff}, así que hay buenas razones para concluir que algunas filas van con algunas columnas.";
    plainCrsNo: "The first question is whether there is anything to map. If the rows and columns had nothing to do with each other, the chance of counts this uneven from luck alone (the p-value) would be {p}: luck would give them {chance}. That is not rarer than the usual cutoff of {cutoff}, so what the map shows may be no more than luck: do not act on it yet.", "La primera pregunta es si hay algo que dibujar. Si las filas y las columnas no tuvieran nada que ver, la probabilidad de conteos tan desiguales solo por azar (el valor p) sería {p}: el azar los daría {chance}. Eso no es más raro que el corte habitual de {cutoff}, así que lo que muestra el mapa puede no ser más que azar: no actúes todavía por él.";
    plainCrsNoTest: "The cells are not whole counts, so there is no saying here how easily luck alone would give them.", "Las celdas no son conteos enteros, así que aquí no se puede decir con qué facilidad las daría solo el azar.";
    plainCrsFew: "Many cells would hold fewer than 5 if nothing were going on, so take that chance as rough.", "Muchas celdas tendrían menos de 5 si no pasara nada, así que toma esa probabilidad como aproximada.";
    plainCrsMore: "{row} turns up with {column} more often than it would if nothing linked them: {seen} times, against about {expected}.", "{row} aparece con {column} más veces que si nada los uniera: {seen}, frente a unas {expected}.";
    plainCrsLess: "{row} turns up with {column} less often than it would if nothing linked them: {seen} times, against about {expected}.", "{row} aparece con {column} menos veces que si nada los uniera: {seen}, frente a unas {expected}.";
    plainCrsNoCell: "No single cell stands out: the link is spread over the table.", "Ninguna celda destaca por sí sola: la relación está repartida por la tabla.";
    plainCrsMap: "The map shows {share}% of the pattern in the table. On it, a row and a column that lie far from the center on the same side go together, two rows that lie close have similar mixes, and a point near the center is close to the average. The gap between a row and a column has no measure of its own.", "El mapa muestra el {share}% del patrón de la tabla. En él, una fila y una columna que quedan lejos del centro hacia el mismo lado van juntas, dos filas cercanas tienen mezclas parecidas, y un punto cerca del centro se parece al promedio. La distancia entre una fila y una columna no tiene medida propia.";
    plainCrsMapPart: "The map shows only {share}% of the pattern in the table, so check what it suggests against the counts. On it, a row and a column that lie far from the center on the same side go together, and a point near the center is close to the average.", "El mapa muestra solo el {share}% del patrón de la tabla, así que contrasta con los conteos lo que sugiera. En él, una fila y una columna que quedan lejos del centro hacia el mismo lado van juntas, y un punto cerca del centro se parece al promedio.";
    plainCrsLine: "With only two rows or two columns, the whole pattern lies along one line, so there is no map to draw: the tables give each point's place on that line, and those on the same side of 0 go together.", "Con solo dos filas o dos columnas, todo el patrón cabe en una línea, así que no hay mapa que dibujar: las tablas dan el lugar de cada punto en esa línea, y los que están del mismo lado del 0 van juntos.";
    plainCrsOneAxis: "One direction was asked for, so there is no map to draw: the tables give each point's place on it, which shows {share}% of the pattern, and those on the same side of 0 go together.", "Se pidió una sola dirección, así que no hay mapa que dibujar: las tablas dan el lugar de cada punto en ella, que muestra el {share}% del patrón, y los que están del mismo lado del 0 van juntos.";
    plainCrsFree: "Some directions of this map are as good as others turned from them, so no places are given for them.", "Algunas direcciones de este mapa valen tanto como otras giradas respecto a ellas, así que no se dan lugares para ellas.";
    plainCrsPoor: "The map shows {list} badly, so do not judge by where that point sits.", "El mapa muestra mal {list}, así que no juzgues por el lugar de ese punto.";
    plainCrsPoorMany: "The map shows {list} badly, so do not judge by where those points sit.", "El mapa muestra mal {list}, así que no juzgues por el lugar de esos puntos.";
    plainCrsNext: "Next: start with the pairs named above and ask what sets them apart from the rest: a machine, a supplier, a way of working.", "Siguiente paso: empieza por las parejas nombradas arriba y pregunta qué las distingue del resto: una máquina, un proveedor, una forma de trabajar.";
    plainCrsNextWide: "Next: look at the groups of points on the map and ask what each group shares.", "Siguiente paso: mira los grupos de puntos del mapa y pregunta qué comparte cada grupo.";
    plainCrsNextMore: "Next: count more before reading anything into the map.", "Siguiente paso: cuenta más casos antes de sacar conclusiones del mapa.";
    plainCrsManyIntro: "Correspondence analysis of several questions draws all their answers on one map: answers that the same rows tend to give land near each other, as people with the same tastes end up at the same table, and answers that go with nothing in particular stay near the center.", "El análisis de correspondencia de varias preguntas dibuja todas sus respuestas en un mapa: las respuestas que suelen dar las mismas filas quedan cerca, como la gente con los mismos gustos acaba en la misma mesa, y las que no van con nada en particular se quedan cerca del centro.";
    plainCrsManyData: "It used {n} rows, {q} columns and their {j} different answers.", "Usó {n} filas, {q} columnas y sus {j} respuestas distintas.";
    plainCrsManyShare: "Leaving out what each column trivially shares with itself, the map shows about {share}% of what the columns have in common.", "Dejando fuera lo que cada columna comparte obviamente consigo misma, el mapa muestra alrededor del {share}% de lo que las columnas tienen en común.";
    plainCrsManyNothing: "The columns have almost nothing in common, so the map has no groups worth reading.", "Las columnas no tienen casi nada en común, así que el mapa no tiene grupos que valga la pena leer.";
    plainCrsManyFirst: "Its main direction sets {plus} apart from {minus}: rows with one of the first tend to have the others of the first, and not those of the second.", "Su dirección principal separa {plus} de {minus}: las filas con una de las primeras suelen tener las demás de las primeras, y no las segundas.";
    plainCrsManySecond: "The second sets {plus} apart from {minus}.", "La segunda separa {plus} de {minus}.";
    plainCrsManyNoTest: "The map describes these rows and does not say how much of it luck alone could draw.", "El mapa describe estas filas y no dice cuánto de él podría dibujar solo el azar.";
    plainCrsManyNext: "Next: take two columns that seem to go together and test them with a cross tabulation.", "Siguiente paso: toma dos columnas que parezcan ir juntas y ponlas a prueba con una tabulación cruzada.";
    plainCrsLeftOut: "{count} rows had a missing value and were left out.", "{count} filas tenían un valor faltante y se dejaron fuera.";
    plainCrsLeftOutOne: "One row had a missing value and was left out.", "Una fila tenía un valor faltante y se dejó fuera.";
    plainCrsBlank: "{count} blank cells were counted as 0.", "{count} celdas vacías se contaron como 0.";
    plainCrsBlankOne: "One blank cell was counted as 0.", "Una celda vacía se contó como 0.";

    // The details.
    detailsCrsSimple: "Simple correspondence analysis of a {rows} × {columns} table with n = {n}: with P = N/n and the row and column masses r and c, the standardized residuals sᵢⱼ = (pᵢⱼ − rᵢcⱼ)/√(rᵢcⱼ) have Σs² = χ²/n = {inertia}, the total inertia. The axes come from the eigenvalues of S's cross products, on the smaller side, by Jacobi's rotations in double-double arithmetic: S = UΔVᵀ, with λₖ = δₖ² the inertia of axis k.", "Análisis de correspondencia simple de una tabla de {rows} × {columns} con n = {n}: con P = N/n y las masas de filas y columnas r y c, los residuos estandarizados sᵢⱼ = (pᵢⱼ − rᵢcⱼ)/√(rᵢcⱼ) tienen Σs² = χ²/n = {inertia}, la inercia total. Los ejes salen de los valores propios de los productos cruzados de S, por el lado más pequeño, con rotaciones de Jacobi en aritmética doble-doble: S = UΔVᵀ, con λₖ = δₖ² la inercia del eje k.";
    detailsCrsTest: "Pearson's χ² = {chi} with (I − 1)(J − 1) = {df} degrees of freedom, p = {p}.", "La χ² de Pearson = {chi} con (I − 1)(J − 1) = {df} grados de libertad, p = {p}.";
    detailsCrsFew: "{count} of the {all} expected counts are below 5 (the smallest is {least}), where the χ² distribution is only approximate.", "{count} de los {all} conteos esperados están por debajo de 5 (el menor es {least}), donde la distribución χ² es solo aproximada.";
    detailsCrsNoTest: "The cells are not whole counts, so χ² = {chi} is given without a p-value.", "Las celdas no son conteos enteros, así que χ² = {chi} se da sin valor p.";
    detailsCrsPoints: "Standard coordinates are uᵢₖ/√rᵢ and vⱼₖ/√cⱼ, and principal ones √λₖ times those, the ones tabulated. A point's contribution to an axis is uᵢₖ² (or vⱼₖ²), its squared correlation with it fᵢₖ²/dᵢ², with dᵢ its chi-square distance from the center, and its quality the sum of those over the {m} axes given.", "Las coordenadas estándar son uᵢₖ/√rᵢ y vⱼₖ/√cⱼ, y las principales, las tabuladas, √λₖ por ellas. La contribución de un punto a un eje es uᵢₖ² (o vⱼₖ²), su correlación al cuadrado con él fᵢₖ²/dᵢ², con dᵢ su distancia chi-cuadrada al centro, y su calidad la suma de estas en los {m} ejes dados.";
    detailsCrsSymmetric: "The symmetric map puts rows and columns in principal coordinates, so distances among rows and among columns approximate chi-square distances, but not those between a row and a column.", "El mapa simétrico pone filas y columnas en coordenadas principales, así que las distancias entre filas y entre columnas aproximan distancias chi-cuadrada, pero no las que hay entre una fila y una columna.";
    detailsCrsRows: "The map puts the rows in principal and the columns in standard coordinates, so each row is the average of the columns weighed by its profile.", "El mapa pone las filas en coordenadas principales y las columnas en estándar, así que cada fila es el promedio de las columnas ponderado por su perfil.";
    detailsCrsColumns: "The map puts the columns in principal and the rows in standard coordinates, so each column is the average of the rows weighed by its profile.", "El mapa pone las columnas en coordenadas principales y las filas en estándar, así que cada columna es el promedio de las filas ponderado por su perfil.";
    detailsCrsExtra: "Supplementary points have no mass: each is placed by the other side's standard coordinates averaged by its profile, and changes neither the axes nor the inertia.", "Los puntos suplementarios no tienen masa: cada uno se coloca con las coordenadas estándar del otro lado promediadas por su perfil, y no cambia ni los ejes ni la inercia.";
    detailsCrsSign: "The sign of an axis is arbitrary; each is given with the row that contributes most to it on the positive side, so other programs can show it mirrored.", "El signo de un eje es arbitrario; cada uno se da con la fila que más contribuye a él en el lado positivo, así que otros programas pueden mostrarlo reflejado.";
    detailsCrsSignMany: "The sign of an axis is arbitrary; each is given with the category that contributes most to it on the positive side, so other programs can show it mirrored.", "El signo de un eje es arbitrario; cada uno se da con la categoría que más contribuye a él en el lado positivo, así que otros programas pueden mostrarlo reflejado.";
    detailsCrsTied: "Axes with equal inertias can turn among themselves, so their coordinates, squared correlations and contributions are not given.", "Los ejes con inercias iguales pueden girar entre sí, así que no se dan sus coordenadas, correlaciones al cuadrado ni contribuciones.";
    detailsCrsMultiple: "Multiple correspondence analysis: the correspondence analysis of the indicator matrix of Q = {q} variables with J = {j} categories in all over n = {n}, worked from Burt's table of the pairs of categories. Its total inertia is J/Q − 1 = {inertia} whatever the data say, and it has at most J − Q = {most} axes.", "Análisis de correspondencia múltiple: el análisis de correspondencia de la matriz indicadora de Q = {q} variables con J = {j} categorías en total sobre n = {n}, calculado a partir de la tabla de Burt de los pares de categorías. Su inercia total es J/Q − 1 = {inertia} digan lo que digan los datos, y tiene como máximo J − Q = {most} ejes.";
    detailsCrsAdjusted: "Each variable's own block of Burt's table inflates the total, so the plain percentages understate the map. The adjusted inertias are ((Q/(Q − 1))(λₖ − 1/Q))² for the axes with λₖ above 1/Q, as shares of the average inertia off that diagonal (Greenacre); the coordinates are those of the indicator matrix, not adjusted.", "El bloque propio de cada variable en la tabla de Burt infla el total, así que los porcentajes simples subestiman el mapa. Las inercias ajustadas son ((Q/(Q − 1))(λₖ − 1/Q))² para los ejes con λₖ por encima de 1/Q, como partes de la inercia media fuera de esa diagonal (Greenacre); las coordenadas son las de la matriz indicadora, sin ajustar.";
    detailsCrsNoAdjusted: "No axis has an inertia above 1/Q, what variables with nothing in common would give, so no inertia is adjusted.", "Ningún eje tiene una inercia por encima de 1/Q, la que darían variables sin nada en común, así que no se ajusta ninguna inercia.";
    detailsCrsReference: "Greenacre, Theory and Applications of Correspondence Analysis, 1984; Greenacre, Correspondence Analysis in Practice, 3rd ed., 2017.", "Greenacre, Theory and Applications of Correspondence Analysis, 1984; Greenacre, Correspondence Analysis in Practice, 3.ª ed., 2017.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn count(n: f64) -> Value {
    num("count", n)
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// A point's name: its variable's in a multiple analysis, its category's, and a short one for the
/// map, with the variable where another has a category of the same name.
pub struct Name {
    pub variable: Option<String>,
    pub level: String,
    pub short: String,
}

/// The names of these points: a table's rows or columns, or the variables' categories.
pub fn names_of(meta: &Value, points: &[Value], rows: bool) -> Vec<Name> {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let place = |value: &Value| value.as_u64().unwrap_or(0) as usize;
    let variables = items(&meta["variables"]);
    points
        .iter()
        .map(|point| {
            let at = place(&point["at"]);
            if let Some(variable) = variables.get(place(&point["variable"])) {
                let level = text(&variable["levels"][at]);
                let shared =
                    variables.iter().filter(|other| items(&other["levels"]).iter().any(|l| l.as_str() == Some(&level))).count() > 1;
                let name = text(&variable["name"]);
                Name { short: if shared { format!("{name}: {level}") } else { level.clone() }, variable: Some(name), level }
            } else {
                let level = text(&meta[if rows { "rowNames" } else { "columnNames" }][at]);
                Name { variable: None, short: level.clone(), level }
            }
        })
        .collect()
}

struct Study<'a> {
    meta: &'a Value,
    value: &'a Value,
    multiple: bool,
    kept: usize,
    axes: &'a [Value],
}

/// A cell of the table that stands out.
struct Cell {
    row: String,
    column: String,
    seen: f64,
    expected: f64,
    residual: f64,
}

impl<'a> Study<'a> {
    fn new(meta: &'a Value, value: &'a Value) -> Self {
        Study {
            meta,
            value,
            multiple: meta["analysis"] == json!("multiple"),
            kept: value["components"].as_u64().unwrap_or(1) as usize,
            axes: items(&value["axes"]),
        }
    }

    /// The percent of the inertia the first axes show, those of the map or fewer.
    fn share(&self, axes: usize) -> f64 {
        100.0 * self.axes.iter().take(axes).map(|axis| f(&axis["share"])).sum::<f64>()
    }

    fn adjusted(&self, axes: usize) -> Option<f64> {
        let shares: Vec<f64> = self.axes.iter().take(axes).filter_map(|axis| axis["adjustedShare"].as_f64()).collect();
        (!shares.is_empty()).then(|| 100.0 * shares.iter().sum::<f64>())
    }

    /// The axes In plain words speaks of: the first two at most.
    fn shown(&self) -> usize {
        self.kept.min(2)
    }

    fn tied(&self) -> bool {
        self.axes.iter().take(self.kept).any(|axis| axis["tied"] == json!(true))
    }

    /// The cells farthest from independence, the farthest first.
    fn cells(&self) -> Vec<Cell> {
        let (rows, columns) =
            (names_of(self.meta, items(&self.value["rows"]), true), names_of(self.meta, items(&self.value["columns"]), false));
        let mut cells: Vec<Cell> = rows
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                columns.iter().enumerate().map(move |(j, column)| Cell {
                    row: row.level.clone(),
                    column: column.level.clone(),
                    seen: f(&self.value["table"][i][j]),
                    expected: f(&self.value["expected"][i][j]),
                    residual: f(&self.value["residuals"][i][j]),
                })
            })
            .filter(|cell| cell.residual.abs() >= STRONG)
            .collect();
        cells.sort_by(|a, b| b.residual.abs().total_cmp(&a.residual.abs()));
        cells.truncate(MOST);
        cells
    }

    /// How many expected counts are below 5, of how many, and the least.
    fn few(&self) -> (usize, usize, f64) {
        let expected: Vec<f64> = items(&self.value["expected"]).iter().flat_map(items).map(f).collect();
        (expected.iter().filter(|v| **v < 5.0).count(), expected.len(), expected.iter().copied().fold(f64::INFINITY, f64::min))
    }

    /// Whether more than a fifth of the expected counts are below 5, or one below 1.
    fn rough(&self) -> bool {
        let (few, all, least) = self.few();
        few * 5 > all || least < 1.0
    }

    /// The categories that make more of an axis than their share, on each side of it.
    fn sides(&self, k: usize) -> Option<(Vec<Value>, Vec<Value>)> {
        let points = items(&self.value["columns"]);
        let names = names_of(self.meta, points, false);
        let average = 1.0 / points.len() as f64;
        let mut strong: Vec<usize> = (0..points.len()).filter(|&j| f(&points[j]["contributions"][k]) > average).collect();
        strong.sort_by(|&a, &b| f(&points[b]["contributions"][k]).total_cmp(&f(&points[a]["contributions"][k])));
        let side = |sign: f64| -> Vec<Value> {
            strong
                .iter()
                .filter(|&&j| f(&points[j]["coordinates"][k]) * sign > 0.0)
                .take(MOST_SIDE)
                .map(|&j| {
                    let name = &names[j];
                    json!(name.variable.as_ref().map_or_else(|| name.level.clone(), |variable| format!("{variable} “{}”", name.level)))
                })
                .collect()
        };
        let (plus, minus) = (side(1.0), side(-1.0));
        (!plus.is_empty() && !minus.is_empty()).then_some((plus, minus))
    }

    /// The points the axes given show less than half of.
    fn poor(&self) -> Vec<Value> {
        [("rows", true), ("columns", false)]
            .into_iter()
            .flat_map(|(key, rows)| {
                let points = items(&self.value[key]);
                points
                    .iter()
                    .zip(names_of(self.meta, points, rows))
                    .filter(|(point, _)| point["quality"].as_f64().is_some_and(|q| q < POOR))
            })
            .map(|(_, name)| json!(name.short))
            .collect()
    }

    fn missing(&self, prefix: &str) -> Vec<Value> {
        let mut out = Vec::new();
        for (key, word) in [("leftOut", "LeftOut"), ("blanks", "Blank")] {
            match self.value[key].as_u64().unwrap_or(0) {
                0 => {}
                1 => out.push(p(&format!("{prefix}{word}One"))),
                n => out.push(m(&format!("{prefix}{word}"), &[("count", count(n as f64))])),
            }
        }
        out
    }
}

/// The readings of a correspondence analysis.
pub fn correspondence_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let study = Study::new(meta, value);
    let mut out = Vec::new();
    if let Some(chance) = value["p"].as_f64() {
        out.push(m(
            if chance < ALPHA { "crsReadYes" } else { "crsReadNo" },
            &[("chi", num("fixed2", f(&value["chiSquare"]))), ("df", count(f(&value["df"]))), ("p", p_shown(chance))],
        ));
        if study.rough() {
            let (few, all, _) = study.few();
            out.push(m("crsReadFew", &[("count", count(few as f64)), ("all", count(all as f64))]));
        }
    }
    out.push(if study.kept == 1 {
        m("crsReadShareOne", &[("share", num("fixed1", study.share(1)))])
    } else {
        m("crsReadShare", &[("m", count(study.kept as f64)), ("share", num("fixed1", study.share(study.kept)))])
    });
    if let Some(share) = study.adjusted(study.kept) {
        out.push(m("crsReadAdjusted", &[("share", num("fixed1", share))]));
    }
    if study.multiple {
        for k in 0..study.shown() {
            if let Some((plus, minus)) = study.sides(k) {
                out.push(m("crsReadAxis", &[("k", count(k as f64 + 1.0)), ("plus", list(plus)), ("minus", list(minus))]));
            }
        }
    } else {
        out.extend(study.cells().into_iter().map(|cell| {
            m(
                "crsReadMore",
                &[
                    ("row", json!(cell.row)),
                    ("column", json!(cell.column)),
                    ("seen", num("number", cell.seen)),
                    ("expected", num("fixed1", cell.expected)),
                    ("residual", num("fixed2", cell.residual)),
                ],
            )
        }));
    }
    let poor = study.poor();
    if !poor.is_empty() && poor.len() <= 12 {
        out.push(m("crsReadPoor", &[("list", list(poor))]));
    }
    if study.tied() {
        out.push(p("crsReadTied"));
    }
    out.extend(study.missing("crsRead"));
    out
}

/// In plain words and The details of a correspondence analysis.
pub fn correspondence_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let study = Study::new(meta, value);
    if study.multiple { several(&study) } else { table(&study) }
}

/// The story of a table's rows and columns.
fn table(study: &Study) -> (Vec<Value>, Vec<Value>) {
    let value = study.value;
    let (rows, columns) = (items(&value["rows"]).len(), items(&value["columns"]).len());
    let mut plain = vec![join(vec![
        p("plainCrsIntro"),
        m("plainCrsData", &[("n", num("number", f(&value["n"]))), ("rows", count(rows as f64)), ("columns", count(columns as f64))]),
    ])];
    let linked = value["p"].as_f64().map(|p| p < ALPHA);
    let mut whether = match value["p"].as_f64() {
        Some(p) => vec![m(
            if p < ALPHA { "plainCrsYes" } else { "plainCrsNo" },
            &[("p", p_value(p)), ("chance", chance(p)), ("cutoff", cutoff(ALPHA))],
        )],
        None => vec![p("plainCrsNoTest")],
    };
    if linked.is_some() && study.rough() {
        whether.push(p("plainCrsFew"));
    }
    plain.push(join(whether));

    let cells = if linked == Some(false) { Vec::new() } else { study.cells() };
    let named = !cells.is_empty();
    if named {
        plain.push(join(
            cells
                .into_iter()
                .map(|cell| {
                    m(
                        if cell.residual > 0.0 { "plainCrsMore" } else { "plainCrsLess" },
                        &[
                            ("row", json!(cell.row)),
                            ("column", json!(cell.column)),
                            ("seen", num("number", cell.seen)),
                            ("expected", num("fixed1", cell.expected)),
                        ],
                    )
                })
                .collect(),
        ));
    } else if linked == Some(true) {
        plain.push(p("plainCrsNoCell"));
    }

    let share = study.share(study.shown());
    let mut map = vec![if study.tied() {
        p("plainCrsFree")
    } else if study.kept == 1 {
        if study.axes.len() == 1 { p("plainCrsLine") } else { m("plainCrsOneAxis", &[("share", num("fixed1", share))]) }
    } else {
        m(if share < 70.0 { "plainCrsMapPart" } else { "plainCrsMap" }, &[("share", num("fixed1", share))])
    }];
    let poor = study.poor();
    match poor.len() {
        0 => {}
        1 => map.push(m("plainCrsPoor", &[("list", list(poor))])),
        2..=12 => map.push(m("plainCrsPoorMany", &[("list", list(poor))])),
        _ => {}
    }
    map.extend(study.missing("plainCrs"));
    plain.push(join(map));
    plain.push(p(match (linked, named) {
        (Some(false), _) => "plainCrsNextMore",
        (_, true) => "plainCrsNext",
        _ => "plainCrsNextWide",
    }));

    let mut details = vec![m(
        "detailsCrsSimple",
        &[
            ("rows", count(rows as f64)),
            ("columns", count(columns as f64)),
            ("n", num("number", f(&value["n"]))),
            ("inertia", num("sig5", f(&value["inertia"]))),
        ],
    )];
    let chi = ("chi", num("sig6", f(&value["chiSquare"])));
    let mut test = match value["p"].as_f64() {
        Some(chance) => vec![m("detailsCrsTest", &[chi, ("df", count(f(&value["df"]))), ("p", p_shown(chance))])],
        None => vec![m("detailsCrsNoTest", &[chi])],
    };
    let (few, all, least) = study.few();
    if few > 0 && linked.is_some() {
        test.push(m("detailsCrsFew", &[("count", count(few as f64)), ("all", count(all as f64)), ("least", num("sig3", least))]));
    }
    details.push(join(test));
    details.push(m("detailsCrsPoints", &[("m", count(study.kept as f64))]));
    let mut map = vec![p(match study.meta["map"].as_str() {
        Some("rows") => "detailsCrsRows",
        Some("columns") => "detailsCrsColumns",
        _ => "detailsCrsSymmetric",
    })];
    if !items(&value["extraRows"]).is_empty() || !items(&value["extraColumns"]).is_empty() {
        map.push(p("detailsCrsExtra"));
    }
    map.push(p(if study.tied() { "detailsCrsTied" } else { "detailsCrsSign" }));
    details.push(join(map));
    details.push(p("detailsCrsReference"));
    (plain, details)
}

/// The story of several variables' categories.
fn several(study: &Study) -> (Vec<Value>, Vec<Value>) {
    let value = study.value;
    let points = items(&value["columns"]);
    let mut variables: Vec<u64> = points.iter().filter_map(|point| point["variable"].as_u64()).collect();
    variables.dedup();
    let (q, j) = (variables.len() as f64, points.len() as f64);
    let mut plain = vec![join(vec![
        p("plainCrsManyIntro"),
        m("plainCrsManyData", &[("n", num("number", f(&value["n"]))), ("q", count(q)), ("j", count(j))]),
    ])];
    let mut map = Vec::new();
    match study.adjusted(study.shown()) {
        Some(share) => {
            if study.kept > 1 {
                map.push(m("plainCrsManyShare", &[("share", num("fixed0", share))]));
            }
            if let Some((plus, minus)) = study.sides(0) {
                map.push(m("plainCrsManyFirst", &[("plus", list(plus)), ("minus", list(minus))]));
                if study.kept > 1
                    && study.axes[1]["adjustedShare"].is_number()
                    && let Some((plus, minus)) = study.sides(1)
                {
                    map.push(m("plainCrsManySecond", &[("plus", list(plus)), ("minus", list(minus))]));
                }
            }
        }
        None => map.push(p("plainCrsManyNothing")),
    }
    if study.tied() {
        map.push(p("plainCrsFree"));
    }
    plain.push(join(map));
    let mut care = vec![p("plainCrsManyNoTest")];
    care.extend(study.missing("plainCrs"));
    plain.push(join(care));
    plain.push(p("plainCrsManyNext"));

    let mut details = vec![m(
        "detailsCrsMultiple",
        &[
            ("q", count(q)),
            ("j", count(j)),
            ("n", num("number", f(&value["n"]))),
            ("inertia", num("sig5", f(&value["inertia"]))),
            ("most", count(j - q)),
        ],
    )];
    details.push(p(if study.adjusted(study.axes.len()).is_some() { "detailsCrsAdjusted" } else { "detailsCrsNoAdjusted" }));
    details.push(m("detailsCrsPoints", &[("m", count(study.kept as f64))]));
    let mut map = Vec::new();
    if !items(&value["extraColumns"]).is_empty() {
        map.push(p("detailsCrsExtra"));
    }
    map.push(p(if study.tied() { "detailsCrsTied" } else { "detailsCrsSignMany" }));
    details.push(join(map));
    details.push(p("detailsCrsReference"));
    (plain, details)
}
