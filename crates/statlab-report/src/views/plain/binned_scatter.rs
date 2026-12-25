//! In plain words and The details for the binned scatterplot (P10), with the words of its tables
//! and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};
use crate::scripts::binned_scatter::{edges, fullest};

words! {
    // Title and key.
    bspTitle: "Binned scatterplot of {y} vs {x}", "Gráfica de dispersión agrupada de {y} vs {x}";
    bspKeyTitle: "Points", "Puntos";
    bspKey: "Each colored bin holds the number of points its key names; bins with none are blank. The dashed line is the least-squares line through the points.",
        "Cada celda coloreada tiene la cantidad de puntos que nombra su clave; las celdas sin puntos quedan en blanco. La línea punteada es la recta de mínimos cuadrados por los puntos.";
    bspKeyLog: "Each colored bin holds the number of points its key names, the colors following the counts' logarithms; bins with none are blank. The dashed line is the least-squares line through the points.",
        "Cada celda coloreada tiene la cantidad de puntos que nombra su clave, con los colores según el logaritmo de los conteos; las celdas sin puntos quedan en blanco. La línea punteada es la recta de mínimos cuadrados por los puntos.";
    bspKeyMeans: "Each colored bin holds the number of points its key names; bins with none are blank. The circles are the mean in each strip, give or take one standard error, and the dashed line is the least-squares line through the points.",
        "Cada celda coloreada tiene la cantidad de puntos que nombra su clave; las celdas sin puntos quedan en blanco. Los círculos son la media en cada franja, más o menos un error estándar, y la línea punteada es la recta de mínimos cuadrados por los puntos.";
    bspKeyLogMeans: "Each colored bin holds the number of points its key names, the colors following the counts' logarithms; bins with none are blank. The circles are the mean in each strip, give or take one standard error, and the dashed line is the least-squares line through the points.",
        "Cada celda coloreada tiene la cantidad de puntos que nombra su clave, con los colores según el logaritmo de los conteos; las celdas sin puntos quedan en blanco. Los círculos son la media en cada franja, más o menos un error estándar, y la línea punteada es la recta de mínimos cuadrados por los puntos.";
    bspBinTip: "{x} {from} – {to}, {y} {low} – {high}: {count} points", "{x} {from} – {to}, {y} {low} – {high}: {count} puntos";
    bspHexTip: "Around {x} {cx}, {y} {cy}: {count} points", "Alrededor de {x} {cx}, {y} {cy}: {count} puntos";
    bspMeanTip: "Mean of {y} around {x} {cx}: {mean}", "Media de {y} alrededor de {x} {cx}: {mean}";
    // Tables.
    bspBinsCaption: "The bins", "Las celdas";
    bspWidthOf: "Width in {name}", "Ancho en {name}";
    bspRowsOf: "Between rows in {name}", "Entre filas en {name}";
    bspHolding: "Bins with points", "Celdas con puntos";
    bspHalf: "Bins that hold half", "Celdas que tienen la mitad";
    bspSingles: "Bins with one point", "Celdas con un punto";
    bspFullestCaption: "The fullest bins", "Las celdas más llenas";
    bspCentreOf: "{name} at the center", "{name} en el centro";
    bspCount: "Points", "Puntos";
    bspShare: "% of all", "% del total";
    bspCountsCaption: "Points in each bin", "Puntos en cada celda";
    bspRange: "{from} to {to}", "{from} a {to}";
    bspCorner: "{y} \\ {x}", "{y} \\ {x}";
    bspTotal: "Total", "Total";
    bspMeansCaption: "Mean of {y} in each strip of {x}", "Media de {y} en cada franja de {x}";
    bspMean: "Mean", "Media";
    bspSe: "SE of the mean", "EE de la media";
    bspLineCaption: "The points themselves", "Los puntos mismos";
    bspP: "P-value", "Valor p";
    bspSlope: "Slope", "Pendiente";
    bspIntercept: "Intercept", "Intersección";
    bspS: "S", "S";
    // Readings.
    bspReadBins: "{n} points fall in {bins} bins, half of them in the {half} fullest.", "{n} puntos caen en {bins} celdas, la mitad de ellos en las {half} más llenas.";
    bspReadLine: "{y} against {x}: r = {r}, slope {slope}.", "{y} contra {x}: r = {r}, pendiente {slope}.";
    bspReadMissing: "Rows left out for a missing {x} or {y}: {count}.", "Filas que quedaron fuera por faltarles {x} o {y}: {count}.";
    // In plain words.
    plainBspAsk: "This plot shows how {y} goes with {x} over {n} points. Drawing every point would pile them on top of one another, so the picture is divided into small boxes, and each box is colored by how many points fall in it, stronger for more. A blank box holds none.",
        "Esta gráfica muestra cómo va {y} con {x} en {n} puntos. Dibujar cada punto los amontonaría unos sobre otros, así que la imagen se divide en cajitas y cada una se colorea según cuántos puntos caen en ella, más intenso con más. Una cajita en blanco no tiene ninguno.";
    plainBspLog: "The colors climb by multiples rather than by equal steps, so boxes with few points still show beside very full ones.",
        "Los colores suben por múltiplos y no por pasos iguales, así que las cajitas con pocos puntos se siguen viendo junto a las muy llenas.";
    plainBspFullest: "The fullest box holds {count} points, {percent}% of all, with {x} from {from} to {to} and {y} from {low} to {high}.",
        "La cajita más llena tiene {count} puntos, {percent}% del total, con {x} de {from} a {to} y {y} de {low} a {high}.";
    plainBspFullestAround: "The fullest box holds {count} points, {percent}% of all, with {x} around {cx} and {y} around {cy}.",
        "La cajita más llena tiene {count} puntos, {percent}% del total, con {x} alrededor de {cx} y {y} alrededor de {cy}.";
    plainBspHalfOne: "It alone holds half of the points or more.", "Ella sola tiene la mitad de los puntos o más.";
    plainBspHalf: "Half of the points or more sit in just {half} of the {bins} boxes that hold any.",
        "La mitad de los puntos o más está en solo {half} de las {bins} cajitas que tienen alguno.";
    plainBspUp: "On the whole, {y} rises with {x}: each step of 1 in {x} goes with about {slope} more in {y}.",
        "En general, {y} sube con {x}: cada paso de 1 en {x} va con unos {slope} más en {y}.";
    plainBspDown: "On the whole, {y} falls as {x} rises: each step of 1 in {x} goes with about {slope} less in {y}.",
        "En general, {y} baja cuando {x} sube: cada paso de 1 en {x} va con unos {slope} menos en {y}.";
    plainBspClose: "The points follow that trend fairly closely.", "Los puntos siguen esa tendencia bastante de cerca.";
    plainBspLoose: "The points follow that trend only loosely, so it says more about averages than about any single point.",
        "Los puntos siguen esa tendencia solo a grandes rasgos, así que dice más de los promedios que de un punto cualquiera.";
    plainBspFaint: "The trend shows in the points taken together but is so faint that {x} says next to nothing about a single point.",
        "La tendencia se ve en el conjunto de los puntos pero es tan tenue que {x} no dice casi nada de un punto cualquiera.";
    plainBspNoTrend: "{y} shows no clear straight trend as {x} grows: what there is could easily be luck. A bend can hide from a straight line, so look at the shape of the crowded boxes too.",
        "{y} no muestra una tendencia recta clara cuando {x} crece: la que hay bien podría ser azar. Una curva puede esconderse de una recta, así que mira también la forma de las cajitas llenas.";
    plainBspMeans: "The circles give the average {y} in each strip of {x}: it goes from {first} in the lowest strip to {last} in the highest.",
        "Los círculos dan el promedio de {y} en cada franja de {x}: va de {first} en la franja más baja a {last} en la más alta.";
    plainBspNext: "Next: look at the faint boxes far from the crowd, since small groups of unusual points show up there, and trace where they came from. And remember that a crowded box shows where the process runs, not where it should run.",
        "Siguiente paso: mira las cajitas tenues lejos de las llenas, porque ahí aparecen los grupos pequeños de puntos inusuales, y rastrea de dónde vinieron. Y recuerda que una cajita llena muestra dónde trabaja el proceso, no dónde debería trabajar.";
    // The details.
    detailsBspAuto: "Bins: Scott's rule for two variables gives each axis a width of 3.5·s·n^(−1/4), rounded down to 1, 2, 2.5 or 5 times a power of 10 (and up again while an axis would have more than 100 bins), with the edges at whole multiples of it: {w} for {x} and {h} for {y}.",
        "Celdas: la regla de Scott para dos variables da a cada eje un ancho de 3.5·s·n^(−1/4), redondeado hacia abajo a 1, 2, 2.5 o 5 por una potencia de 10 (y de nuevo hacia arriba mientras un eje tuviera más de 100 celdas), con los bordes en múltiplos enteros del ancho: {w} para {x} y {h} para {y}.";
    detailsBspCount: "Bins: {nx} along {x} and {ny} along {y}, of equal width from the smallest value to the largest: {w} for {x} and {h} for {y}.",
        "Celdas: {nx} a lo largo de {x} y {ny} a lo largo de {y}, de igual ancho del valor más chico al más grande: {w} para {x} y {h} para {y}.";
    detailsBspWidth: "Bins: the widths given, {w} for {x} and {h} for {y}, from the edges given (or 0).",
        "Celdas: los anchos dados, {w} para {x} y {h} para {y}, desde los bordes dados (o 0).";
    detailsBspRectangles: "A bin holds the values from its lower edge up to, not including, its upper one; a value within a billionth of a width of an edge counts as on it.",
        "Una celda tiene los valores desde su borde inferior hasta el superior, sin incluirlo; un valor a menos de una milmillonésima de ancho de un borde cuenta como si estuviera en él.";
    detailsBspHexagons: "Hexagons: the centers stand in rows, every second row half a width along, and each point goes to the nearest center by (Δx/w)² + ¾(Δy/h)², with w the width and h the distance between rows.",
        "Hexágonos: los centros van en filas, una sí y otra no corrida medio ancho, y cada punto va al centro más cercano según (Δx/w)² + ¾(Δy/h)², con w el ancho y h la distancia entre filas.";
    detailsBspLinear: "Colors: seven even steps from 1 point to the fullest bin's {most}.", "Colores: siete pasos iguales de 1 punto a los {most} de la celda más llena.";
    detailsBspLog: "Colors: seven steps even in the logarithm of the count, from 1 point to the fullest bin's {most}.",
        "Colores: siete pasos iguales en el logaritmo del conteo, de 1 punto a los {most} de la celda más llena.";
    detailsBspLine: "The correlation (r = {r}, p = {p} for ρ = 0 by Student's t on {df} degrees of freedom) and the least-squares line ({y} = {b0} + {b1}·{x}, S = {s}) come from the {n} points themselves, not from the bins. The test assumes independent points: readings logged one after another often are not, and then p looks surer than it is. With this many points even a trend too small to matter can have a small p, so judge the slope by its size.",
        "La correlación (r = {r}, p = {p} para ρ = 0 por la t de Student con {df} grados de libertad) y la recta de mínimos cuadrados ({y} = {b0} + {b1}·{x}, S = {s}) salen de los {n} puntos mismos, no de las celdas. La prueba supone puntos independientes: las lecturas registradas una tras otra a menudo no lo son, y entonces p se ve más segura de lo que es. Con tantos puntos hasta una tendencia demasiado chica para importar puede tener una p pequeña, así que juzga la pendiente por su tamaño.";
    detailsBspMeans: "In each strip of {x}: the mean of {y} with its standard error s/√n from that strip's own standard deviation; a strip with one point has none.",
        "En cada franja de {x}: la media de {y} con su error estándar s/√n de la desviación estándar de la propia franja; una franja con un solo punto no tiene.";
    detailsBspReference: "References: Scott, Multivariate Density Estimation (Wiley, 1992); Carr, Littlefield, Nicholson and Littlefield, \"Scatterplot matrix techniques for large N\", Journal of the American Statistical Association 82 (1987), 424–436.",
        "Referencias: Scott, Multivariate Density Estimation (Wiley, 1992); Carr, Littlefield, Nicholson y Littlefield, \"Scatterplot matrix techniques for large N\", Journal of the American Statistical Association 82 (1987), 424–436.";
    // Glossary.
    bspBinTerm: "Bin", "Celda";
    glossaryBspBin: "a small box of the plot, a rectangle or a hexagon, whose points are counted together.",
        "una cajita de la gráfica, un rectángulo o un hexágono, cuyos puntos se cuentan juntos.";
    bspLogTerm: "Logarithmic color scale", "Escala de color logarítmica";
    glossaryBspLog: "each color step multiplies the count by about the same factor, so 1, 10 and 100 points are equally far apart.",
        "cada paso de color multiplica el conteo por casi el mismo factor, así que 1, 10 y 100 puntos quedan a la misma distancia.";
    bspSeTerm: "Standard error of the mean", "Error estándar de la media";
    glossaryBspSe: "how far a mean of this many values usually lands from the true one: the standard deviation over the square root of their number.",
        "qué tan lejos suele caer una media de esta cantidad de valores de la verdadera: la desviación estándar entre la raíz cuadrada de su número.";
}

/// In plain words and The details of a binned scatterplot.
pub fn binned_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let none = Vec::new();
    let (x, y) = (json!(meta["x"].as_str().unwrap_or_default()), json!(meta["y"].as_str().unwrap_or_default()));
    let both = [("x", x.clone()), ("y", y.clone())];
    let with = |key: &str, more: &[(&'static str, Value)]| {
        let mut values = both.to_vec();
        values.extend(more.iter().cloned());
        m(key, &values)
    };
    let f = |key: &str| value[key].as_f64().unwrap_or(f64::NAN);
    let count = |v: f64| num("count", v);
    let cells = value["cells"].as_array().unwrap_or(&none);
    let columns = value["columns"].as_array().unwrap_or(&none);
    let hexagons = meta["shape"] == "hexagons";
    let log = meta["scale"] == "log";
    let (n, most, half) = (f("N"), f("fullest"), f("half"));
    let (r, pv, slope) = (f("r"), f("p"), f("slope"));
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    let mut said = vec![with("plainBspAsk", &[("n", count(n))])];
    if log {
        said.push(p("plainBspLog"));
    }
    plain.push(join(said));
    let mut said = Vec::new();
    if let Some(cell) = fullest(cells).first() {
        let held = [("count", count(most)), ("percent", num("fixed1", 100.0 * most / n))];
        let sig = |v: f64| num("sig6", v);
        if hexagons {
            let centre = |key: &str| sig(cell[key].as_f64().unwrap_or(f64::NAN));
            said.push(with("plainBspFullestAround", &[held[0].clone(), held[1].clone(), ("cx", centre("x")), ("cy", centre("y"))]));
        } else if let Some([a, b, low, high]) = edges(value, cell) {
            said.push(with(
                "plainBspFullest",
                &[held[0].clone(), held[1].clone(), ("from", sig(a)), ("to", sig(b)), ("low", sig(low)), ("high", sig(high))],
            ));
        }
    }
    said.push(if half <= 1.0 {
        p("plainBspHalfOne")
    } else {
        m("plainBspHalf", &[("half", count(half)), ("bins", count(cells.len() as f64))])
    });
    plain.push(join(said));
    let mut said = Vec::new();
    if pv < 0.05 {
        said.push(with(if slope < 0.0 { "plainBspDown" } else { "plainBspUp" }, &[("slope", num("sig3", slope.abs()))]));
        said.push(with(
            match r.abs() {
                size if size >= 0.7 => "plainBspClose",
                size if size >= 0.2 => "plainBspLoose",
                _ => "plainBspFaint",
            },
            &[],
        ));
    } else {
        said.push(with("plainBspNoTrend", &[]));
    }
    if let (Some(first), Some(last)) = (columns.first(), columns.last())
        && columns.len() > 1
    {
        let mean = |c: &Value| num("sig4", c["mean"].as_f64().unwrap_or(f64::NAN));
        said.push(with("plainBspMeans", &[("first", mean(first)), ("last", mean(last))]));
    }
    plain.push(join(said));
    plain.push(p("plainBspNext"));

    let sizes = [("w", num("sig6", f("xWidth"))), ("h", num("sig6", f("yWidth")))];
    details.push(match meta["rule"].as_str() {
        Some("count") => {
            with("detailsBspCount", &[sizes[0].clone(), sizes[1].clone(), ("nx", count(f("xBins"))), ("ny", count(f("yBins")))])
        }
        Some("width") => with("detailsBspWidth", &sizes),
        _ => with("detailsBspAuto", &sizes),
    });
    details.push(p(if hexagons { "detailsBspHexagons" } else { "detailsBspRectangles" }));
    details.push(m(if log { "detailsBspLog" } else { "detailsBspLinear" }, &[("most", count(most))]));
    details.push(with(
        "detailsBspLine",
        &[
            ("r", num("fixed3", r)),
            ("p", super::p_shown(pv)),
            ("df", count(n - 2.0)),
            ("b0", num("sig4", f("intercept"))),
            ("b1", num("sig4", slope)),
            ("s", num("sig4", f("s"))),
            ("n", count(n)),
        ],
    ));
    if !columns.is_empty() {
        details.push(with("detailsBspMeans", &[]));
    }
    details.push(p("detailsBspReference"));
    (plain, details)
}
