//! The words of In plain words and The details for the Graph menu's graphs. Each view builds its
//! messages with the numbers it writes in its own table and reading (`views/graphs.rs`,
//! `spread_graphs.rs`, `relation_graphs.rs`, `category_graphs.rs`).

use serde_json::Value;

use super::share;
use super::{join, m, p};
use crate::i18n::Lang;
use crate::views::descriptive::statistic;
use crate::views::distribution_plot::short_number;
use crate::views::graphs::{data, edge_text};
use crate::views::result_strings as results;
use crate::views::results::{
    BubblePlotResult, DotRow, DotplotResult, GroupRow, GroupedResult, HistogramResult, IntervalPlotResult, IntervalRow, MatrixPlotResult,
    ScatterplotResult, TimeSeriesResult,
};
use crate::views::spread_graphs::width_decimals;
use crate::views::test_result::render;
use crate::views::{Say, tick};
use statlab_data::js;
use statlab_data::regional::Regional;

words! {
    // Histogram.
    plainHistWhat: "A histogram sorts values into bars: each bar covers a range of values, and its height counts how many values fell in that range. It shows where values are common, how widely they spread and whether they pile up on one side.", "Un histograma acomoda los valores en barras: cada barra cubre un rango de valores, y su altura cuenta cuántos valores cayeron en ese rango. Muestra dónde son comunes los valores, qué tanto se extienden y si se amontonan de un lado.";
    plainHistRow: "{name}'s {n} values fill {bars} bars from {low} to {high}; the tallest, from {barLow} to {barHigh}, holds {count} of them, so values there are the most common.", "Los {n} valores de {name} llenan {bars} barras de {low} a {high}; la más alta, de {barLow} a {barHigh}, tiene {count} de ellos, así que ahí están los valores más comunes.";
    plainHistCenter: "Their average is {mean}, and their standard deviation, the typical distance of a value from the average, is {sd}.", "Su promedio es {mean}, y su desviación estándar, la distancia típica de un valor al promedio, es {sd}.";
    plainHistSame: "All {n} values of {name} are {value}, so there is nothing to spread out.", "Los {n} valores de {name} son {value}, así que no hay nada que repartir.";
    plainHistEmpty: "{name} has no values to draw.", "{name} no tiene valores que dibujar.";
    plainHistRight: "The bars trail off further to the right than to the left: a few values run much larger than the rest.", "Las barras se alargan más hacia la derecha que hacia la izquierda: unos cuantos valores son mucho más grandes que el resto.";
    plainHistLeft: "The bars trail off further to the left than to the right: a few values run much smaller than the rest.", "Las barras se alargan más hacia la izquierda que hacia la derecha: unos cuantos valores son mucho más chicos que el resto.";
    plainHistBalanced: "The bars fall away about evenly on both sides of the middle.", "Las barras bajan más o menos parejo a los dos lados del centro.";
    plainHistFit: "The curve is the bell-shaped curve with the same average and spread, with most values near the average and fewer far from it: bars well above or below it show where the values part from a bell.", "La curva es la curva en forma de campana con el mismo promedio y la misma dispersión, con la mayoría de los valores cerca del promedio y menos lejos de él: las barras muy por encima o por debajo de ella muestran dónde los valores se apartan de una campana.";
    plainHistFew: "With fewer than 20 values the bars change a lot from one sample to the next, so don't read too much into their shape.", "Con menos de 20 valores las barras cambian mucho de una muestra a otra, así que no le leas demasiado a su forma.";
    plainHistNext: "Next: a check of whether a bell curve (most values near the middle, fewer far out) fits (in the Stat menu's basic statistics) says more than the eye can, and a control chart, which plots the values in time order, says whether the process stayed steady while they were taken, since a histogram hides the order they came in.", "Siguiente paso: revisar si les queda una campana (en las estadísticas básicas del menú Estadísticas) dice más de lo que ve el ojo, y una gráfica de control, que grafica los valores en el orden en que se tomaron, dice si el proceso se mantuvo estable mientras se tomaban, porque un histograma esconde el orden en que llegaron.";
    detailsHist: "The bars have equal width, centred on round numbers: about √N of them (5 to 25), never narrower than the finest step the data are recorded to; a value on the edge between two bars counts in the right one, and one on the outer edge of the last bar in it. Skewness is the adjusted sample coefficient G1 (0 for a symmetric shape); the reading calls the shape skewed past ±0.5 with at least 10 values.", "Las barras tienen el mismo ancho, centradas en números redondos: unas √N (de 5 a 25), nunca más angostas que el paso más fino con que se anotaron los datos; un valor en el borde entre dos barras cuenta en la de la derecha, y uno en el borde exterior de la última, en ella. La asimetría es el coeficiente muestral ajustado G1 (0 para una forma simétrica); la lectura llama sesgada a la forma pasado ±0.5 con al menos 10 valores.";
    detailsHistFit: "The curve is the normal density with the sample mean ({mean}) and standard deviation ({sd}), scaled by N times the bar width so that it reads in counts.", "La curva es la densidad normal con la media ({mean}) y la desviación estándar ({sd}) de la muestra, escalada por N por el ancho de barra para que se lea en conteos.";

    // Boxplot and individual value plot.
    plainBoxWhat: "A boxplot draws each column or group as a box: the box holds the middle half of the values, the line inside it is the median (the middle value, with half the values below it and half above), and the whiskers reach out to the farthest values that are not far from the rest.", "Un diagrama de caja dibuja cada columna o grupo como una caja: la caja tiene la mitad central de los valores, la línea de adentro es la mediana (el valor de en medio, con la mitad de los valores por debajo y la mitad por encima), y los bigotes llegan hasta los valores más lejanos que no están lejos del resto.";
    plainBoxRow: "{name}: its median is {median}, its middle half runs from {q1} to {q3}, and its whiskers from {low} to {high}.", "{name}: su mediana es {median}, su mitad central va de {q1} a {q3}, y sus bigotes de {low} a {high}.";
    plainBoxFew: "{name} has only {n} values, too few for a box to mean much.", "{name} tiene solo {n} valores, muy pocos para que una caja diga mucho.";
    plainBoxOutliers: "{count} values lie beyond the whiskers and are drawn on their own: each is an outlier, a value far from the rest, so find out what happened to them.", "{count} valores quedan más allá de los bigotes y se dibujan aparte: cada uno es un valor atípico, un valor lejos del resto, así que averigua qué les pasó.";
    plainBoxOutlierOne: "One value lies beyond the whiskers and is drawn on its own: it is an outlier, a value far from the rest, so find out what happened to it.", "Un valor queda más allá de los bigotes y se dibuja aparte: es un valor atípico, un valor lejos del resto, así que averigua qué le pasó.";
    plainBoxCompare: "{highName} has the highest median, {high}, and {lowName} the lowest, {low}.", "{highName} tiene la mediana más alta, {high}, y {lowName} la más baja, {low}.";
    plainBoxNext: "Next: boxes that barely overlap suggest the groups really differ, and a long box or whisker shows a group that varies more. Whether a gap is more than luck is for a test to say: the Stat menu's comparisons of groups, of their averages or of their medians.", "Siguiente paso: cajas que casi no se enciman sugieren que los grupos de verdad son distintos, y una caja o un bigote largo muestra un grupo que varía más. Si una diferencia es más que azar lo dice una prueba: las comparaciones de grupos del menú Estadísticas, de sus promedios o de sus medianas.";
    plainIvpWhat: "An individual value plot draws every value as a dot, column by column or group by group, so you see each one: where they bunch up, how widely they spread, and any value far from the rest.", "Una gráfica de valores individuales dibuja cada valor como un punto, columna por columna o grupo por grupo, así que ves cada uno: dónde se juntan, qué tanto se extienden y cualquier valor lejos del resto.";
    plainIvpRow: "{name}: {n} values from {min} to {max}, averaging {mean}.", "{name}: {n} valores de {min} a {max}, con promedio de {mean}.";
    plainIvpOne: "{name}: a single value, {value}.", "{name}: un solo valor, {value}.";
    plainIvpCompare: "{highName} has the highest average, {high}, and {lowName} the lowest, {low}.", "{highName} tiene el promedio más alto, {high}, y {lowName} el más bajo, {low}.";
    plainIvpNext: "Next: groups whose dots barely overlap probably differ; a comparison of their averages, in the Stat menu, says whether the gap is more than luck.", "Siguiente paso: los grupos cuyos puntos casi no se enciman probablemente son distintos; una comparación de sus promedios, en el menú Estadísticas, dice si la diferencia es más que azar.";
    plainGraphEmpty: "{name} has no values to draw.", "{name} no tiene valores que dibujar.";
    detailsBox: "The quartiles Q1 and Q3 and the median are taken at rank (N + 1)p, interpolated between neighbouring values. The whiskers reach the most extreme values within Tukey's fences, Q1 − 1.5·IQR and Q3 + 1.5·IQR (IQR = Q3 − Q1); values beyond them are drawn as outliers.", "Los cuartiles Q1 y Q3 y la mediana se toman en el rango (N + 1)p, interpolados entre valores vecinos. Los bigotes llegan a los valores más extremos dentro de las vallas de Tukey, Q1 − 1.5·RIC y Q3 + 1.5·RIC (RIC = Q3 − Q1); los valores más allá se dibujan como atípicos.";
    detailsIvp: "Each value is a point; tied values sit side by side. The mean is the sum over N and StDev the sample standard deviation with N − 1 in the divisor; the median is taken at rank (N + 1)/2.", "Cada valor es un punto; los valores empatados se ponen lado a lado. La media es la suma entre N y la desv. est. la desviación estándar muestral con N − 1 en el divisor; la mediana se toma en el rango (N + 1)/2.";

    // Time series plot.
    plainTsWhat: "A time series plot draws values in the order they were taken, joined by a line, so you see what a table hides: drifts, sudden jumps, cycles that repeat, or a value far from the rest.", "Una gráfica de series de tiempo dibuja los valores en el orden en que se tomaron, unidos por una línea, así que ves lo que una tabla esconde: derivas, saltos repentinos, ciclos que se repiten o un valor lejos del resto.";
    plainTsRow: "{name}: {n} values, from {min} at {minAt} to {max} at {maxAt}, around an average of {mean}.", "{name}: {n} valores, de {min} en {minAt} a {max} en {maxAt}, alrededor de un promedio de {mean}.";
    plainTsNext: "Next: patterns the eye finds can be luck. A run chart says whether the ups and downs are more than chance, and a control chart, which plots them in time order with lines for their ordinary range, whether the process stayed steady.", "Siguiente paso: los patrones que encuentra el ojo pueden ser azar. Una gráfica de corridas dice si las subidas y bajadas son más que casualidad, y una gráfica de control, que los grafica en el orden en que se tomaron con líneas para su rango ordinario, si el proceso se mantuvo estable.";
    detailsTs: "Each value is plotted at its position in the column (or at its stamp), in order; a missing value leaves a gap in the line. The mean is the sum over N; StDev the sample standard deviation with N − 1 in the divisor.", "Cada valor se grafica en su posición en la columna (o en su marca), en orden; un valor faltante deja un hueco en la línea. La media es la suma entre N; la desv. est. la desviación estándar muestral con N − 1 en el divisor.";

    // Dotplot.
    plainDotWhat: "A dotplot stacks a dot for each value over a number line, so the shape of the values shows at a glance: where they pile up, where they thin out, and any gaps.", "Una gráfica de puntos apila un punto por cada valor sobre una recta numérica, así que la forma de los valores se ve de un vistazo: dónde se amontonan, dónde se adelgazan y cualquier hueco.";
    plainDotRow: "{name}: {n} values from {min} to {max}, with a median of {median}, the middle value.", "{name}: {n} valores de {min} a {max}, con una mediana de {median}, el valor del medio.";
    plainDotCompare: "{highName} has the highest median, {high}, and {lowName} the lowest, {low}.", "{highName} tiene la mediana más alta, {high}, y {lowName} la más baja, {low}.";
    plainDotNext: "Next: stacks that pile up in two places can mean two machines, shifts or batches mixed together; split the data by them and draw them again.", "Siguiente paso: pilas que se amontonan en dos lugares pueden indicar dos máquinas, turnos o lotes mezclados; separa los datos por ellos y vuelve a dibujarlos.";
    detailsDot: "Values are grouped into intervals of width {width}, each centred on a multiple of it, and stacked; the width is the data's resolution when the range spans at most 60 of them, otherwise the smallest of 1, 2 or 5 times a power of ten that is at least the range / 60. The median is taken at rank (N + 1)/2.", "Los valores se agrupan en intervalos de ancho {width}, cada uno centrado en un múltiplo de él, y se apilan; el ancho es la resolución de los datos cuando el rango abarca a lo más 60 de ellos, si no, el menor de 1, 2 o 5 por una potencia de diez que sea al menos el rango / 60. La mediana se toma en el rango (N + 1)/2.";

    // Interval plot.
    plainIpWhat: "An interval plot draws each column's or group's average as a dot, with a bar around it for how sure that average is.", "Una gráfica de intervalos dibuja el promedio de cada columna o grupo como un punto, con una barra alrededor de qué tan seguro es ese promedio.";
    plainIpRowCi: "{name}: the average of its {n} values is {mean}; the true average of everything the process makes is likely between {lower} and {upper}.", "{name}: el promedio de sus {n} valores es {mean}; lo más probable es que el promedio verdadero de todo lo que hace el proceso esté entre {lower} y {upper}.";
    plainIpRowSe: "{name}: the average of its {n} values is {mean}, and the bar runs from {lower} to {upper}.", "{name}: el promedio de sus {n} valores es {mean}, y la barra va de {lower} a {upper}.";
    plainIpOne: "{name}: a single value, {value}, too few for a bar.", "{name}: un solo valor, {value}, muy pocos para una barra.";
    plainIpLikely: "Likely here means {level} confidence: a bar worked out this way catches the true average for {share} samples.", "Lo más probable quiere decir aquí {level} de confianza: una barra calculada así atrapa el promedio verdadero en {share} muestras.";
    plainIpSe: "Each bar reaches one step each side of the average, a step being about how far a sample's average typically lands from the true one. It is narrower than a likely range and says less.", "Cada barra llega un paso de cada lado del promedio, y un paso es más o menos qué tan lejos queda por lo general el promedio de una muestra del verdadero. Es más angosta que un rango probable y dice menos.";
    plainIpApart: "The bars of {low} and {high} don't overlap, which suggests their true averages really differ.", "Las barras de {low} y {high} no se enciman, lo que sugiere que sus promedios verdaderos de verdad son distintos.";
    plainIpOverlap: "The bars of {low} and {high} overlap, so these data may not be enough to tell their true averages apart.", "Las barras de {low} y {high} se enciman, así que estos datos podrían no alcanzar para distinguir sus promedios verdaderos.";
    plainIpNext: "Next: overlapping bars don't prove the averages are equal, and bars that barely miss each other are not a test. A comparison of the averages, in the Stat menu, says whether the gaps are more than luck.", "Siguiente paso: que las barras se enciman no prueba que los promedios sean iguales, y barras que apenas no se tocan no son una prueba. Una comparación de los promedios, en el menú Estadísticas, dice si las diferencias son más que azar.";
    detailsIpCi: "Each bar is the {level} confidence interval for the mean, x̄ ± t(1 − α/2, df)·s/√N, with s each group's own standard deviation and df = N − 1, or the pooled standard deviation and its degrees of freedom when the groups are pooled.", "Cada barra es el intervalo de confianza de {level} para la media, x̄ ± t(1 − α/2, gl)·s/√N, con s la desviación estándar de cada grupo y gl = N − 1, o la desviación estándar combinada y sus grados de libertad cuando los grupos se combinan.";
    detailsIpSe: "Each bar is the mean ± one standard error, s/√N, with s each group's own standard deviation.", "Cada barra es la media ± un error estándar, s/√N, con s la desviación estándar de cada grupo.";

    // Scatterplot, matrix plot and bubble plot.
    plainScatterWhat: "A scatterplot draws one dot for each row, across at one column's value and up at the other's, so you see whether the two move together: when one is larger, is the other larger too, smaller, or neither?", "Un diagrama de dispersión dibuja un punto por cada fila, a lo ancho en el valor de una columna y a lo alto en el de la otra, así que ves si las dos se mueven juntas: cuando una es más grande, ¿la otra también, es más chica, o ninguna de las dos?";
    plainScatterR: "{y} against {x}{where}: {n} points, with a correlation of {r}, a number from −1 to 1 that says how closely the two move together along a straight line ({strength}).", "{y} contra {x}{where}: {n} puntos, con una correlación de {r}, un número de −1 a 1 que dice qué tan de cerca se mueven juntas las dos a lo largo de una línea recta ({strength}).";
    plainScatterRAgain: "{y} against {x}{where}: {n} points, with a correlation of {r} ({strength}).", "{y} contra {x}{where}: {n} puntos, con una correlación de {r} ({strength}).";
    plainScatterLineAgain: "Its best straight line goes up by {slope} in {y} for each step of 1 in {x}, and explains {rsq} of the ups and downs.", "Su mejor línea recta sube {slope} en {y} por cada paso de 1 en {x}, y explica {rsq} de las subidas y bajadas.";
    plainScatterNoR: "{y} against {x}{where}: {n} points, too few or too alike to measure how they move together.", "{y} contra {x}{where}: {n} puntos, muy pocos o muy parecidos para medir cómo se mueven juntas.";
    plainScatterLine: "The straight line that fits the points best says that each step of 1 in {x} goes with a change of {slope} in {y}, and it explains {rsq} of the ups and downs in {y}.", "La línea recta que mejor les queda a los puntos dice que cada paso de 1 en {x} va con un cambio de {slope} en {y}, y explica {rsq} de las subidas y bajadas de {y}.";
    plainVeryStrong: "a very strong link", "una relación muy fuerte";
    plainStrong: "a strong link", "una relación fuerte";
    plainLinkUp: "{strength}: when one is larger, the other tends to be larger too", "{strength}: cuando una es más grande, la otra tiende a ser más grande también";
    plainLinkDown: "{strength}: when one is larger, the other tends to be smaller", "{strength}: cuando una es más grande, la otra tiende a ser más chica";
    plainModerate: "a moderate link", "una relación moderada";
    plainWeak: "a weak link", "una relación débil";
    plainNoLink: "little or no straight-line link", "poca o ninguna relación en línea recta";
    plainScatterNext: "Next: moving together is not proof that one causes the other; a third thing can drive both. A curved pattern can hide behind a small number, so always look at the dots. To test the link, use Stat › Basic Statistics › Correlation.", "Siguiente paso: moverse juntas no prueba que una cause a la otra; una tercera cosa puede mover a las dos. Un patrón curvo puede esconderse detrás de un número chico, así que siempre mira los puntos. Para probar la relación usa Estadísticas › Estadísticas básicas › Correlación.";
    plainMatrixWhat: "A matrix plot draws a small scatterplot for every pair of columns, so you can spot at once which pairs move together.", "Una matriz de gráficas dibuja un pequeño diagrama de dispersión por cada par de columnas, así que puedes ver de una vez qué pares se mueven juntos.";
    plainMatrixPair: "The pair that moves together most closely is {a} and {b}, with a correlation of {r}, a number from −1 to 1 that says how closely two columns move together along a straight line ({strength}).", "El par que se mueve junto más de cerca es {a} y {b}, con una correlación de {r}, un número de −1 a 1 que dice qué tan de cerca se mueven juntas dos columnas a lo largo de una línea recta ({strength}).";
    plainMatrixNone: "No pair has enough values to measure how its columns move together.", "Ningún par tiene suficientes valores para medir cómo se mueven juntas sus columnas.";
    plainBubbleWhat: "A bubble plot is a scatterplot whose dots grow with a third column, so it shows three things at once: across, up and size.", "Una gráfica de burbujas es un diagrama de dispersión cuyos puntos crecen con una tercera columna, así que muestra tres cosas a la vez: a lo ancho, a lo alto y el tamaño.";
    plainBubbleRow: "{n} bubbles of {y} against {x}, sized by {size}.", "{n} burbujas de {y} contra {x}, del tamaño de {size}.";
    plainBubbleR: "{y} and {x} have a correlation of {r}, a number from −1 to 1 that says how closely they move together along a straight line ({strength}).", "{y} y {x} tienen una correlación de {r}, un número de −1 a 1 que dice qué tan de cerca se mueven juntas a lo largo de una línea recta ({strength}).";
    plainBubbleNext: "Next: look for where the big bubbles sit. If they gather in one corner, the third column moves with the other two.", "Siguiente paso: busca dónde quedan las burbujas grandes. Si se juntan en una esquina, la tercera columna se mueve con las otras dos.";
    detailsScatter: "r is Pearson's correlation coefficient, Σ(x − x̄)(y − ȳ)/√(Σ(x − x̄)²·Σ(y − ȳ)²), over the rows where both columns have a value. The fitted line is the least-squares line ŷ = b₀ + b₁x, R² = r² the share of the variation in y it explains, and S the standard deviation of the points about it, with N − 2 degrees of freedom.", "r es el coeficiente de correlación de Pearson, Σ(x − x̄)(y − ȳ)/√(Σ(x − x̄)²·Σ(y − ȳ)²), sobre las filas donde las dos columnas tienen valor. La línea ajustada es la de mínimos cuadrados ŷ = b₀ + b₁x, R² = r² la parte de la variación de y que explica, y S la desviación estándar de los puntos alrededor de ella, con N − 2 grados de libertad.";
    detailsStrength: "The words for a correlation's strength: |r| of 0.9 or more very strong, 0.7 or more strong, 0.4 or more moderate, 0.2 or more weak, below that little or none.", "Las palabras para la fuerza de una correlación: |r| de 0.9 o más muy fuerte, 0.7 o más fuerte, 0.4 o más moderada, 0.2 o más débil, por debajo de eso poca o ninguna.";
    detailsBubble: "Each bubble's area is proportional to its size value; rows with a negative or missing size are left out.", "El área de cada burbuja es proporcional a su valor de tamaño; las filas con tamaño negativo o faltante se dejan fuera.";

    // Bar chart and pie chart.
    plainBarWhat: "A bar chart gives each category a bar whose height is its count or value, so the biggest and smallest stand out at once.", "Una gráfica de barras le da a cada categoría una barra cuya altura es su conteo o su valor, así que la más grande y la más chica resaltan de inmediato.";
    plainBarTop: "The tallest bar is {top}, at {topValue}, and the shortest {bottom}, at {bottomValue}.", "La barra más alta es {top}, con {topValue}, y la más baja {bottom}, con {bottomValue}.";
    plainBarNext: "Next: if a few categories hold most of the total, a Pareto chart puts them in order and shows how much fixing the biggest would gain.", "Siguiente paso: si unas cuantas categorías tienen casi todo el total, un diagrama de Pareto las pone en orden y muestra cuánto se ganaría arreglando las más grandes.";
    plainPieWhat: "A pie chart shows how a whole splits into parts: each slice's size is that category's share of the total.", "Una gráfica de pastel muestra cómo se reparte un todo en partes: el tamaño de cada rebanada es la parte del total que tiene esa categoría.";
    plainPieTop: "{name}: the biggest slice is {top}, {percent} of the {total} in all.", "{name}: la rebanada más grande es {top}, {percent} de los {total} en total.";
    plainPieNext: "Next: eyes judge angles poorly, so to compare slices of similar size read the percentages in the table, or draw a bar chart.", "Siguiente paso: el ojo juzga mal los ángulos, así que para comparar rebanadas de tamaño parecido lee los porcentajes de la tabla, o dibuja una gráfica de barras.";
    detailsBar: "Each bar's height is the chosen value: a count of the rows in its category, a value from the worksheet, or a function of a column (sum, mean, median and the rest) over its category's rows; percentages, when shown, are of the whole chart, of each category or of each stack, as chosen.", "La altura de cada barra es el valor elegido: un conteo de las filas de su categoría, un valor de la hoja, o una función de una columna (suma, media, mediana y las demás) sobre las filas de su categoría; los porcentajes, cuando se muestran, son de toda la gráfica, de cada categoría o de cada pila, según se elija.";
    detailsPie: "Each slice's angle is 360° times its share of the total; slices under the chosen share can be combined into one called Other.", "El ángulo de cada rebanada es 360° por su parte del total; las rebanadas por debajo de la parte elegida se pueden juntar en una llamada Otro.";
}

fn s(text: String) -> Value {
    Value::String(text)
}

fn count(value: f64) -> Value {
    s(js::number_to_string(value))
}

/// "One empty cell was left out", when some were.
fn missing(said: &mut Vec<Value>, missing: f64) {
    if missing == 1.0 {
        said.push(p("plainSumMissingOne"));
    } else if missing > 1.0 {
        said.push(m("plainSumMissing", &[("count", count(missing))]));
    }
}

fn rendered(plain: Vec<Value>, details: Vec<Value>, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    (render(&plain, 0.0, regional, lang), render(&details, 0.0, regional, lang))
}

/// The histogram: what its bars show, each column's shape, and what to do next.
pub fn histogram_story(result: &HistogramResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainHistWhat")];
    let mut details = vec![p("detailsHist")];
    for row in &result.rows {
        let name = || s(row.name.clone());
        let (edges, counts) = (&row.bins.edges, &row.bins.counts);
        if row.n == 0.0 || counts.is_empty() {
            plain.push(m("plainHistEmpty", &[("name", name())]));
            continue;
        }
        let edge = |value: f64| s(edge_text(value, row.decimals, regional));
        let at = |i: usize| edges.get(i).copied().unwrap_or(f64::NAN);
        let mut top = 0;
        for (i, &value) in counts.iter().enumerate() {
            if value > counts[top] {
                top = i;
            }
        }
        let show = |value: Option<f64>| s(statistic(value, row.decimals, regional));
        let mut said = Vec::new();
        let same = row.stdev == Some(0.0);
        match row.mean {
            Some(mean) if same => {
                said.push(m("plainHistSame", &[("n", count(row.n)), ("name", name()), ("value", s(tick(mean, row.decimals, regional)))]))
            }
            _ => {
                said.push(m(
                    "plainHistRow",
                    &[
                        ("name", name()),
                        ("n", count(row.n)),
                        ("bars", count(counts.len() as f64)),
                        ("low", edge(at(0))),
                        ("high", edge(edges.last().copied().unwrap_or(f64::NAN))),
                        ("barLow", edge(at(top))),
                        ("barHigh", edge(at(top + 1))),
                        ("count", count(counts[top])),
                    ],
                ));
                if row.mean.is_some() && row.stdev.is_some() {
                    said.push(m("plainHistCenter", &[("mean", show(row.mean)), ("sd", show(row.stdev))]));
                }
            }
        }
        missing(&mut said, row.missing);
        if !same {
            match row.skewness.filter(|_| row.n >= 10.0) {
                Some(skew) if skew > 0.5 => said.push(p("plainHistRight")),
                Some(skew) if skew < -0.5 => said.push(p("plainHistLeft")),
                Some(_) => said.push(p("plainHistBalanced")),
                None => {}
            }
            let fit = result.fit && row.mean.is_some() && row.stdev.is_some_and(|sd| sd > 0.0);
            if fit {
                said.push(p("plainHistFit"));
                details.push(m("detailsHistFit", &[("mean", show(row.mean)), ("sd", show(row.stdev))]));
            }
            if row.n < 20.0 {
                said.push(p("plainHistFew"));
            }
        }
        plain.push(join(said));
    }
    plain.push(p("plainHistNext"));
    rendered(plain, details, regional, lang)
}

/// What names a box: its variable, or its group when the graph is of one variable by group.
fn box_name(row: &GroupRow) -> String {
    match &row.group {
        None => row.variable.clone(),
        Some(group) => format!("{}, {group}", row.variable),
    }
}

/// The boxplot or the individual value plot: what it draws, each box or group, and how they compare.
pub fn grouped_story(result: &GroupedResult, box_plot: bool, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p(if box_plot { "plainBoxWhat" } else { "plainIvpWhat" })];
    let mut variables: Vec<&str> = Vec::new();
    for row in &result.rows {
        if !variables.contains(&row.variable.as_str()) {
            variables.push(&row.variable);
        }
    }
    let sets: Vec<Vec<&GroupRow>> = if result.group_name.is_none() {
        vec![result.rows.iter().collect()]
    } else {
        variables.iter().map(|variable| result.rows.iter().filter(|row| row.variable == *variable).collect()).collect()
    };
    for set in sets {
        let mut said = Vec::new();
        for row in if set.len() <= 12 { set.as_slice() } else { &[] } {
            let name = s(box_name(row));
            let show = |value: Option<f64>| s(statistic(value, row.decimals, regional));
            let value = |value: Option<f64>| s(data(value, row.decimals, regional));
            if row.n == 0.0 {
                said.push(m("plainGraphEmpty", &[("name", name)]));
                continue;
            }
            if box_plot {
                if row.n < 5.0 {
                    said.push(m("plainBoxFew", &[("name", name), ("n", count(row.n))]));
                } else {
                    said.push(m(
                        "plainBoxRow",
                        &[
                            ("name", name),
                            ("median", show(row.median)),
                            ("q1", show(row.q1)),
                            ("q3", show(row.q3)),
                            ("low", value(row.low)),
                            ("high", value(row.high)),
                        ],
                    ));
                }
            } else if row.n == 1.0 {
                said.push(m("plainIvpOne", &[("name", name), ("value", value(row.minimum))]));
            } else {
                said.push(m(
                    "plainIvpRow",
                    &[
                        ("name", name),
                        ("n", count(row.n)),
                        ("min", value(row.minimum)),
                        ("max", value(row.maximum)),
                        ("mean", show(row.mean)),
                    ],
                ));
            }
            missing(&mut said, row.missing);
        }
        if box_plot {
            let outliers: usize = set.iter().map(|row| row.outliers.len()).sum();
            if outliers == 1 {
                said.push(p("plainBoxOutlierOne"));
            } else if outliers > 1 {
                said.push(m("plainBoxOutliers", &[("count", count(outliers as f64))]));
            }
        }
        let present: Vec<&GroupRow> = set.iter().copied().filter(|row| row.n > 0.0).collect();
        if present.len() > 1 {
            let key = |row: &GroupRow| (if box_plot { row.median } else { row.mean }).unwrap_or(0.0);
            let low = present.iter().copied().reduce(|a, b| if key(b) < key(a) { b } else { a }).unwrap_or(present[0]);
            let high = present.iter().copied().reduce(|a, b| if key(b) > key(a) { b } else { a }).unwrap_or(present[0]);
            let label = |row: &GroupRow| s(row.group.clone().unwrap_or_else(|| row.variable.clone()));
            if key(low) != key(high) {
                said.push(m(
                    if box_plot { "plainBoxCompare" } else { "plainIvpCompare" },
                    &[
                        ("low", s(statistic(Some(key(low)), low.decimals, regional))),
                        ("lowName", label(low)),
                        ("high", s(statistic(Some(key(high)), high.decimals, regional))),
                        ("highName", label(high)),
                    ],
                ));
            }
        }
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    plain.push(p(if box_plot { "plainBoxNext" } else { "plainIvpNext" }));
    rendered(plain, vec![p(if box_plot { "detailsBox" } else { "detailsIvp" })], regional, lang)
}

/// The time series plot: what it draws, each series' range and where it was reached.
pub fn time_series_story(result: &TimeSeriesResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainTsWhat")];
    let at = |index: Option<usize>| -> String {
        match &result.stamps {
            Some(stamps) => index.and_then(|i| stamps.get(i)).filter(|stamp| !stamp.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
            None => Say(lang).v(results::graphPoint, &[("i", &index.map_or("0".to_owned(), |i| (i + 1).to_string()))]),
        }
    };
    for row in &result.rows {
        let mut said = Vec::new();
        match (row.minimum, row.maximum) {
            (Some(minimum), Some(maximum)) if row.n > 0.0 => {
                let min_at = row.values.iter().position(|value| *value == Some(minimum));
                let max_at = row.values.iter().position(|value| *value == Some(maximum));
                said.push(m(
                    "plainTsRow",
                    &[
                        ("name", s(row.name.clone())),
                        ("n", count(row.n)),
                        ("min", s(data(Some(minimum), row.decimals, regional))),
                        ("minAt", s(at(min_at))),
                        ("max", s(data(Some(maximum), row.decimals, regional))),
                        ("maxAt", s(at(max_at))),
                        ("mean", s(statistic(row.mean, row.decimals, regional))),
                    ],
                ));
            }
            _ => said.push(m("plainGraphEmpty", &[("name", s(row.name.clone()))])),
        }
        missing(&mut said, row.missing);
        plain.push(join(said));
    }
    plain.push(p("plainTsNext"));
    rendered(plain, vec![p("detailsTs")], regional, lang)
}

/// A row's name: its variable, or the variable and its group.
fn row_name(variable: &str, group: Option<&str>) -> Value {
    s(match group {
        None => variable.to_owned(),
        Some(group) => format!("{variable}, {group}"),
    })
}

/// Rows by graph: all together, or one variable's groups at a time.
fn sets<R>(rows: &[R], grouped: bool, variable: impl Fn(&R) -> &str) -> Vec<Vec<&R>> {
    if !grouped {
        return vec![rows.iter().collect()];
    }
    let mut names: Vec<&str> = Vec::new();
    for row in rows {
        if !names.contains(&variable(row)) {
            names.push(variable(row));
        }
    }
    names.iter().map(|name| rows.iter().filter(|row| variable(row) == *name).collect()).collect()
}

/// The dotplot: what it draws, each column or group, and how their medians compare.
pub fn dotplot_story(result: &DotplotResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainDotWhat")];
    for set in sets(&result.rows, result.group_name.is_some(), |row: &DotRow| row.variable.as_str()) {
        let mut said = Vec::new();
        for row in if set.len() <= 12 { set.as_slice() } else { &[] } {
            let name = row_name(&row.variable, row.group.as_deref());
            let value = |value: Option<f64>| s(data(value, row.decimals, regional));
            if row.n == 0.0 {
                said.push(m("plainGraphEmpty", &[("name", name)]));
                continue;
            }
            if row.n == 1.0 {
                said.push(m("plainIvpOne", &[("name", name), ("value", value(row.minimum))]));
            } else {
                said.push(m(
                    "plainDotRow",
                    &[
                        ("name", name),
                        ("n", count(row.n)),
                        ("min", value(row.minimum)),
                        ("max", value(row.maximum)),
                        ("median", s(statistic(row.median, row.decimals, regional))),
                    ],
                ));
            }
            missing(&mut said, row.missing);
        }
        let present: Vec<&DotRow> = set.iter().copied().filter(|row| row.n > 0.0 && row.median.is_some()).collect();
        if present.len() > 1 {
            let median = |row: &DotRow| row.median.unwrap_or(f64::NAN);
            let (mut low, mut high) = (present[0], present[0]);
            for &row in &present[1..] {
                if median(row) < median(low) {
                    low = row;
                }
                if median(row) > median(high) {
                    high = row;
                }
            }
            let label = |row: &DotRow| s(row.group.clone().unwrap_or_else(|| row.variable.clone()));
            if low.median != high.median {
                said.push(m(
                    "plainDotCompare",
                    &[
                        ("low", s(statistic(low.median, low.decimals, regional))),
                        ("lowName", label(low)),
                        ("high", s(statistic(high.median, high.decimals, regional))),
                        ("highName", label(high)),
                    ],
                ));
            }
        }
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    plain.push(p("plainDotNext"));
    let width = s(tick(result.width, width_decimals(result.width), regional));
    rendered(plain, vec![m("detailsDot", &[("width", width)])], regional, lang)
}

/// The interval plot: what its bars mean, each average with its bar, and whether bars overlap.
pub fn interval_story(result: &IntervalPlotResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let ci = result.bars == "ci";
    let level_number = result.level.unwrap_or(95.0);
    let level = s(tick(level_number, if level_number.fract() == 0.0 { 0.0 } else { 1.0 }, regional) + "%");
    let mut plain = vec![p("plainIpWhat")];
    let mut bars = false;
    for set in sets(&result.rows, result.group_name.is_some(), |row: &IntervalRow| row.variable.as_str()) {
        let mut said = Vec::new();
        for row in if set.len() <= 12 { set.as_slice() } else { &[] } {
            let name = row_name(&row.variable, row.group.as_deref());
            let show = |value: Option<f64>| s(statistic(value, row.decimals, regional));
            if row.n == 0.0 {
                said.push(m("plainGraphEmpty", &[("name", name)]));
            } else if row.lower.is_none() {
                said.push(m("plainIpOne", &[("name", name), ("value", s(data(row.mean, row.decimals, regional)))]));
            } else {
                bars = true;
                said.push(m(
                    if ci { "plainIpRowCi" } else { "plainIpRowSe" },
                    &[
                        ("name", name),
                        ("n", count(row.n)),
                        ("mean", show(row.mean)),
                        ("lower", show(row.lower)),
                        ("upper", show(row.upper)),
                    ],
                ));
            }
            missing(&mut said, row.missing);
        }
        let present: Vec<&IntervalRow> =
            set.iter().copied().filter(|row| row.mean.is_some() && row.lower.is_some() && row.upper.is_some()).collect();
        if ci && present.len() > 1 {
            let mean = |row: &IntervalRow| row.mean.unwrap_or(f64::NAN);
            let (mut low, mut high) = (0, 0);
            for i in 1..present.len() {
                if mean(present[i]) < mean(present[low]) {
                    low = i;
                }
                if mean(present[i]) > mean(present[high]) {
                    high = i;
                }
            }
            let (low, high) = (present[low], present[high]);
            if !std::ptr::eq(low, high) && low.mean != high.mean {
                let label = |row: &IntervalRow| s(row.group.clone().unwrap_or_else(|| row.variable.clone()));
                let apart = low.upper.unwrap_or(f64::NAN) < high.lower.unwrap_or(f64::NAN);
                said.push(m(if apart { "plainIpApart" } else { "plainIpOverlap" }, &[("low", label(low)), ("high", label(high))]));
            }
        }
        if !said.is_empty() {
            plain.push(join(said));
        }
    }
    if bars {
        plain.push(if ci {
            m("plainIpLikely", &[("level", level.clone()), ("share", share(level_number / 100.0))])
        } else {
            p("plainIpSe")
        });
    }
    plain.push(p("plainIpNext"));
    let details = if ci { m("detailsIpCi", &[("level", level)]) } else { p("detailsIpSe") };
    rendered(plain, vec![details], regional, lang)
}

/// How strong and which way a straight-line link is, from r.
fn link(r: f64) -> Value {
    let a = r.abs();
    if a < 0.2 {
        return p("plainNoLink");
    }
    let strength = p(if a >= 0.9 {
        "plainVeryStrong"
    } else if a >= 0.7 {
        "plainStrong"
    } else if a >= 0.4 {
        "plainModerate"
    } else {
        "plainWeak"
    });
    m(if r > 0.0 { "plainLinkUp" } else { "plainLinkDown" }, &[("strength", strength)])
}

fn r3(r: f64, regional: Regional) -> Value {
    s(tick(r, 3.0, regional))
}

/// The scatterplot: what it draws, each pair's correlation and fitted line.
pub fn scatter_story(result: &ScatterplotResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainScatterWhat")];
    let linear = result.line == "linear";
    let mut told = false;
    for pair in &result.pairs {
        let mut said = Vec::new();
        let (y, x) = (s(pair.y.name.clone()), s(pair.x.name.clone()));
        for group in pair.groups.iter().filter(|group| !group.x.is_empty()) {
            let place = s(group.group.as_ref().map_or_else(String::new, |group| format!(" ({group})")));
            let n = count(group.x.len() as f64);
            let again = told;
            said.push(match group.fit.r {
                Some(r) => m(
                    if again { "plainScatterRAgain" } else { "plainScatterR" },
                    &[("y", y.clone()), ("x", x.clone()), ("where", place), ("n", n), ("r", r3(r, regional)), ("strength", link(r))],
                ),
                None => m("plainScatterNoR", &[("y", y.clone()), ("x", x.clone()), ("where", place), ("n", n)]),
            });
            if let (true, Some(slope), Some(_), Some(rsq)) = (linear, group.fit.slope, group.fit.intercept, group.fit.rsq) {
                said.push(m(
                    if again { "plainScatterLineAgain" } else { "plainScatterLine" },
                    &[
                        ("x", x.clone()),
                        ("y", y.clone()),
                        ("slope", s(short_number(slope, regional))),
                        ("rsq", s(format!("{}%", tick(rsq * 100.0, 1.0, regional)))),
                    ],
                ));
            }
            told = told || group.fit.r.is_some();
        }
        if said.is_empty() {
            said.push(m("plainGraphEmpty", &[("name", s(format!("{} / {}", pair.y.name, pair.x.name)))]));
        }
        plain.push(join(said));
    }
    plain.push(p("plainScatterNext"));
    rendered(plain, vec![p("detailsScatter"), p("detailsStrength")], regional, lang)
}

/// The matrix plot: what it draws and the pair that moves together most closely.
pub fn matrix_story(result: &MatrixPlotResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let mut plain = vec![p("plainMatrixWhat")];
    let names: Vec<&str> = result.variables.iter().map(|v| v.name.as_str()).collect();
    let r_at = |i: usize, j: usize| result.r.get(i).and_then(|row| row.get(j)).copied().flatten();
    let mut best: Option<(usize, usize, f64)> = None;
    for i in 0..names.len() {
        for j in 0..i {
            if let Some(r) = r_at(i, j)
                && best.is_none_or(|(_, _, top)| r.abs() > top.abs())
            {
                best = Some((i, j, r));
            }
        }
    }
    plain.push(match best {
        Some((i, j, r)) => m(
            "plainMatrixPair",
            &[("a", s(names[j].to_owned())), ("b", s(names[i].to_owned())), ("r", r3(r, regional)), ("strength", link(r))],
        ),
        None => p("plainMatrixNone"),
    });
    plain.push(p("plainScatterNext"));
    rendered(plain, vec![p("detailsScatter"), p("detailsStrength")], regional, lang)
}

/// The bubble plot: what it draws, how many bubbles and how the two axes move together.
pub fn bubble_story(result: &BubblePlotResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let (y, x) = (s(result.y.name.clone()), s(result.x.name.clone()));
    let mut said = vec![m(
        "plainBubbleRow",
        &[("n", count(result.points.len() as f64)), ("y", y.clone()), ("x", x.clone()), ("size", s(result.size.name.clone()))],
    )];
    if let Some(r) = result.r {
        said.push(m("plainBubbleR", &[("y", y), ("x", x), ("r", r3(r, regional)), ("strength", link(r))]));
    }
    let plain = vec![p("plainBubbleWhat"), join(said), p("plainBubbleNext")];
    rendered(plain, vec![p("detailsScatter"), p("detailsStrength"), p("detailsBubble")], regional, lang)
}
