//! In plain words and The details for the contour plot, 3D surface plot and 3D wireframe plot
//! (P7), with the words of their tables and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // Titles and keys.
    svContourTitle: "Contour plot of {z} vs {y} and {x}", "Gráfica de contorno de {z} vs {y} y {x}";
    svSurfaceTitle: "Surface plot of {z} vs {y} and {x}", "Gráfica de superficie de {z} vs {y} y {x}";
    svWireframeTitle: "Wireframe plot of {z} vs {y} and {x}", "Gráfica de malla de {z} vs {y} y {x}";
    svContourKey: "{z} seen from above: each band covers the range of {z} its key names, and the lines between them are the contour levels.",
        "{z} vista desde arriba: cada banda cubre el rango de {z} que nombra su clave, y las líneas entre ellas son los niveles de contorno.";
    svContourKeyPoints: "{z} seen from above: each band covers the range of {z} its key names, the lines between them are the contour levels, and the dots are the rows the surface was spread from.",
        "{z} vista desde arriba: cada banda cubre el rango de {z} que nombra su clave, las líneas entre ellas son los niveles de contorno y los puntos son las filas de las que se extendió la superficie.";
    svSurfaceKey: "{z} as a landscape over {x} and {y}, each patch colored by the band of {z} its key names.",
        "{z} como un paisaje sobre {x} y {y}, cada parche coloreado por la banda de {z} que nombra su clave.";
    svWireframeKey: "{z} as a see-through net over {x} and {y}: a line along each value of {x} and of {y} on the grid.",
        "{z} como una red transparente sobre {x} y {y}: una línea por cada valor de {x} y de {y} en la cuadrícula.";
    // Tables.
    svGridCaption: "The grid", "La cuadrícula";
    svDrawnFrom: "Drawn from", "Dibujada a partir de";
    svOnGrid: "The data's own grid", "La propia cuadrícula de los datos";
    svOnMesh: "Rows spread over a mesh of {m} by {m}", "Filas extendidas sobre una malla de {m} por {m}";
    svValuesOf: "{name} values", "Valores de {name}";
    svRepeated: "Repeated pairs", "Pares repetidos";
    svExtremesCaption: "Highest and lowest {z}", "{z} más alta y más baja";
    svPoint: "Point", "Punto";
    svHighest: "Highest", "Más alto";
    svLowest: "Lowest", "Más bajo";
    svDifference: "Difference", "Diferencia";
    svOnEdge: "On the edge", "En el borde";
    svYes: "Yes", "Sí";
    svNo: "No", "No";
    svLevelsCaption: "Contour levels", "Niveles de contorno";
    svLevel: "Level", "Nivel";
    // Readings.
    svReadGrid: "{z} is drawn on the data's own grid: {nx} values of {x} by {ny} of {y}, each node the mean of its rows.",
        "{z} se dibuja en la propia cuadrícula de los datos: {nx} valores de {x} por {ny} de {y}, cada nodo la media de sus filas.";
    svReadMesh: "The rows do not fill a grid, so {z} is spread from {n} rows over a mesh of {m} by {m} nodes by inverse-distance weighting (power 2); the surface passes through every row and stays within the range of {z}.",
        "Las filas no llenan una cuadrícula, así que {z} se extiende de {n} filas sobre una malla de {m} por {m} nodos por ponderación inversa a la distancia (potencia 2); la superficie pasa por cada fila y se queda dentro del rango de {z}.";
    svReadRepeats: "{count} rows repeat a pair of {x} and {y} given before them.", "{count} filas repiten un par de {x} y {y} dado antes.";
    svReadHighest: "Highest {z}: {value} at {x} = {xv}, {y} = {yv}.", "{z} más alta: {value} en {x} = {xv}, {y} = {yv}.";
    svReadLowest: "Lowest {z}: {value} at {x} = {xv}, {y} = {yv}.", "{z} más baja: {value} en {x} = {xv}, {y} = {yv}.";
    svReadHighEdge: "The highest point lies on the edge of the region the data cover.", "El punto más alto queda en el borde de la región que cubren los datos.";
    svReadLowEdge: "The lowest point lies on the edge of the region the data cover.", "El punto más bajo queda en el borde de la región que cubren los datos.";
    svReadFlat: "{z} is the same everywhere, {value}: there are no contour levels.", "{z} es igual en todas partes, {value}: no hay niveles de contorno.";
    svReadMissingOne: "1 row was left out for a missing value of {x}, {y} or {z}.", "1 fila quedó fuera por faltarle un valor de {x}, {y} o {z}.";
    svReadMissing: "{count} rows were left out for a missing value of {x}, {y} or {z}.", "{count} filas quedaron fuera por faltarles un valor de {x}, {y} o {z}.";
    // In plain words.
    plainSvAskContour: "This plot is a map of how {z} changes across {x} and {y}, seen from above like a hiking map: lines join the spots where {z} is the same, and each shade between them covers a range of {z} that the key beside the plot names.",
        "Esta gráfica es un mapa de cómo cambia {z} con {x} y {y}, visto desde arriba como un mapa de excursión: las líneas unen los puntos donde {z} es igual, y cada tono entre ellas cubre un rango de {z} que nombra la clave junto a la gráfica.";
    plainSvAskSurface: "This plot draws {z} as a landscape: {x} and {y} run along the floor and the height of the land is {z}, each shade covering a range of {z} that the key beside the plot names.",
        "Esta gráfica dibuja {z} como un paisaje: {x} y {y} van por el piso y la altura del terreno es {z}, cada tono cubriendo un rango de {z} que nombra la clave junto a la gráfica.";
    plainSvAskWireframe: "This plot draws {z} as a net laid over a landscape: {x} and {y} run along the floor and the height of the net is {z}, so you can see through it to the back.",
        "Esta gráfica dibuja {z} como una red puesta sobre un paisaje: {x} y {y} van por el piso y la altura de la red es {z}, así que se ve a través de ella hasta el fondo.";
    plainSvGrid: "The {n} rows cover every pairing of {nx} values of {x} with {ny} values of {y}, so the plot draws them as they are, with nothing guessed.",
        "Las {n} filas cubren cada combinación de {nx} valores de {x} con {ny} valores de {y}, así que la gráfica las dibuja tal como son, sin adivinar nada.";
    plainSvGridRepeats: "Where a pairing was measured more than once, the plot uses the average.",
        "Donde una combinación se midió más de una vez, la gráfica usa el promedio.";
    plainSvMesh: "The {n} rows do not cover every pairing of the values, so the plot fills the gaps by blending the rows, nearer ones counting more. Between the rows the shape is a smooth guess, not a measurement, and it can show bumps around single rows that are not really there.",
        "Las {n} filas no cubren cada combinación de los valores, así que la gráfica llena los huecos mezclando las filas, contando más las más cercanas. Entre las filas la forma es una suposición suave, no una medición, y puede mostrar bultos alrededor de filas sueltas que en realidad no existen.";
    plainSvHighLow: "{z} is highest, {high}, where {x} is {hx} and {y} is {hy}, and lowest, {low}, where {x} is {lx} and {y} is {ly}: a difference of {diff}.",
        "{z} es más alta, {high}, donde {x} es {hx} y {y} es {hy}, y más baja, {low}, donde {x} es {lx} y {y} es {ly}: una diferencia de {diff}.";
    plainSvFlat: "{z} is {value} everywhere, so the plot is flat.", "{z} vale {value} en todas partes, así que la gráfica es plana.";
    plainSvHighEdge: "The highest point sits on the edge of the range the data cover, so {z} might rise further beyond it; the data cannot say.",
        "El punto más alto queda en el borde del rango que cubren los datos, así que {z} podría subir más allá; los datos no pueden decirlo.";
    plainSvHighInside: "The highest point sits inside the range the data cover, with data around it on every side.",
        "El punto más alto queda dentro del rango que cubren los datos, con datos a su alrededor por todos lados.";
    plainSvLowEdge: "The lowest point sits on the edge of the range the data cover, so {z} might fall further beyond it.",
        "El punto más bajo queda en el borde del rango que cubren los datos, así que {z} podría bajar más allá.";
    plainSvNext: "Next: a plot shows the shape but not how sure it is. To tell a real pattern from chance and to predict {z} at new settings, fit a formula of {z} on {x} and {y}, such as a response surface, and check how well it fits.",
        "Siguiente paso: una gráfica muestra la forma pero no qué tan segura es. Para distinguir un patrón real del azar y predecir {z} en valores nuevos, ajusta una fórmula de {z} sobre {x} y {y}, como una superficie de respuesta, y revisa qué tan bien ajusta.";
    plainSvNextMesh: "Next: to firm up the shape, collect more rows where they are sparse, ideally on a grid of {x} and {y}, and fit a formula of {z} on them to tell a real pattern from chance.",
        "Siguiente paso: para afianzar la forma, junta más filas donde escasean, de preferencia en una cuadrícula de {x} y {y}, y ajusta una fórmula de {z} sobre ellas para distinguir un patrón real del azar.";
    // The details.
    detailsSvGrid: "On a grid: the {nx} distinct values of {x} by the {ny} of {y}, every combination present; each node is the mean of its rows, taken in two passes ({repeats} rows repeat a combination).",
        "En cuadrícula: los {nx} valores distintos de {x} por los {ny} de {y}, con todas las combinaciones presentes; cada nodo es la media de sus filas, tomada en dos pasadas ({repeats} filas repiten una combinación).";
    detailsSvMesh: "Interpolation: a regular mesh of {m} × {m} nodes over the range of {x} and {y}; each node takes Shepard's inverse-distance mean ẑ = Σwᵢzᵢ/Σwᵢ with wᵢ = 1/dᵢ², dᵢ the distance to row i with {x} and {y} each scaled to [0, 1] by its range, every sum correctly rounded; a node on a row takes the mean of the rows there. The surface passes through every row and lies within the range of {z}.",
        "Interpolación: una malla regular de {m} × {m} nodos sobre el rango de {x} y {y}; cada nodo toma la media inversa a la distancia de Shepard ẑ = Σwᵢzᵢ/Σwᵢ con wᵢ = 1/dᵢ², dᵢ la distancia a la fila i con {x} y {y} cada una escalada a [0, 1] por su rango, cada suma redondeada correctamente; un nodo sobre una fila toma la media de las filas ahí. La superficie pasa por cada fila y queda dentro del rango de {z}.";
    detailsSvLevelsRound: "Contour levels: every multiple of the smallest round step (1, 2, 2.5 or 5 times a power of 10) that leaves at most 6 levels between the grid's lowest and highest values, {low} and {high}.",
        "Niveles de contorno: cada múltiplo del menor paso redondo (1, 2, 2,5 o 5 por una potencia de 10) que deja a lo más 6 niveles entre los valores más bajo y más alto de la cuadrícula, {low} y {high}.";
    detailsSvLevelsGiven: "Contour levels: {count} levels evenly spaced between the grid's lowest and highest values, {low} and {high}.",
        "Niveles de contorno: {count} niveles igualmente espaciados entre los valores más bajo y más alto de la cuadrícula, {low} y {high}.";
    detailsSvBands: "Each cell of the grid is split into two triangles, the value taken as linear across each; the contour lines are where it crosses a level, and each band between two levels is filled with one step of a sequential ramp of one hue.",
        "Cada celda de la cuadrícula se parte en dos triángulos, el valor tomado como lineal en cada uno; las líneas de contorno están donde cruza un nivel, y cada banda entre dos niveles se rellena con un paso de una escala secuencial de un solo tono.";
    detailsSvView: "The view is fixed, 35° round from the front and 25° above, in parallel projection; the patches are drawn from the back to the front, each colored by the band of its four corners' mean.",
        "La vista es fija, 35° girada desde el frente y 25° desde arriba, en proyección paralela; los parches se dibujan de atrás hacia adelante, cada uno coloreado por la banda de la media de sus cuatro esquinas.";
    detailsSvWire: "The view is fixed, 35° round from the front and 25° above, in parallel projection; a line runs through the nodes along each value of {x} and each value of {y}, with no hidden lines removed.",
        "La vista es fija, 35° girada desde el frente y 25° desde arriba, en proyección paralela; una línea pasa por los nodos a lo largo de cada valor de {x} y de {y}, sin quitar líneas ocultas.";
    detailsSvReference: "Reference: Shepard, \"A two-dimensional interpolation function for irregularly-spaced data\", Proceedings of the 1968 ACM National Conference, 517–524.",
        "Referencia: Shepard, \"A two-dimensional interpolation function for irregularly-spaced data\", Proceedings of the 1968 ACM National Conference, 517–524.";
    // Glossary.
    svContourTerm: "Contour line", "Línea de contorno";
    glossarySvContour: "a line joining the points where the response has the same value, as a map's lines join points of the same height.",
        "una línea que une los puntos donde la respuesta tiene el mismo valor, como las líneas de un mapa unen puntos de la misma altura.";
    svInterpolationTerm: "Interpolation", "Interpolación";
    glossarySvInterpolation: "filling in values between measured points from the points around them; between the points the result is an estimate, not a measurement.",
        "llenar valores entre puntos medidos a partir de los puntos que los rodean; entre los puntos el resultado es una estimación, no una medición.";
    svGridTerm: "Grid", "Cuadrícula";
    glossarySvGrid: "every pairing of the values of X with the values of Y, with Z known (or estimated) at each, joined into cells.",
        "cada combinación de los valores de X con los de Y, con Z conocida (o estimada) en cada una, unidas en celdas.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn count(n: u64) -> Value {
    num("count", n as f64)
}

/// In plain words and The details of a contour, surface or wireframe plot.
pub fn surface_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = |key: &str| json!(meta[key].as_str().unwrap_or_default());
    let (x, y, z) = (name("x"), name("y"), name("z"));
    let kind = meta["kind"].as_str().unwrap_or("contour");
    let sig = |v: &Value| num("sig6", f(v).unwrap_or(f64::NAN));
    let grid = value["grid"].as_bool() == Some(true);
    let n = value["N"].as_u64().unwrap_or(0);
    let (nx, ny) = (value["xs"].as_array().map_or(0, Vec::len) as u64, value["ys"].as_array().map_or(0, Vec::len) as u64);
    let repeats = value["repeats"].as_u64().unwrap_or(0);
    let mesh = meta["mesh"].as_u64().unwrap_or(25);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    let ask = match kind {
        "surface" => "plainSvAskSurface",
        "wireframe" => "plainSvAskWireframe",
        _ => "plainSvAskContour",
    };
    plain.push(m(ask, &[("x", x.clone()), ("y", y.clone()), ("z", z.clone())]));
    if grid {
        let mut said = vec![m("plainSvGrid", &[("n", count(n)), ("nx", count(nx)), ("x", x.clone()), ("ny", count(ny)), ("y", y.clone())])];
        if repeats > 0 {
            said.push(p("plainSvGridRepeats"));
        }
        plain.push(join(said));
    } else {
        plain.push(m("plainSvMesh", &[("n", count(n))]));
    }
    let (high, low) = (&value["highest"], &value["lowest"]);
    let (z_high, z_low) = (f(&high["z"]), f(&low["z"]));
    if z_high == z_low {
        plain.push(m("plainSvFlat", &[("z", z.clone()), ("value", sig(&high["z"]))]));
    } else {
        let mut said = vec![m(
            "plainSvHighLow",
            &[
                ("z", z.clone()),
                ("high", sig(&high["z"])),
                ("x", x.clone()),
                ("hx", sig(&high["x"])),
                ("y", y.clone()),
                ("hy", sig(&high["y"])),
                ("low", sig(&low["z"])),
                ("lx", sig(&low["x"])),
                ("ly", sig(&low["y"])),
                ("diff", sig(&crate::scripts::surface_grid::difference(high, low))),
            ],
        )];
        said.push(if high["edge"].as_bool() == Some(true) { m("plainSvHighEdge", &[("z", z.clone())]) } else { p("plainSvHighInside") });
        if low["edge"].as_bool() == Some(true) {
            said.push(m("plainSvLowEdge", &[("z", z.clone())]));
        }
        plain.push(join(said));
    }
    plain.push(if grid {
        m("plainSvNext", &[("x", x.clone()), ("y", y.clone()), ("z", z.clone())])
    } else {
        m("plainSvNextMesh", &[("x", x.clone()), ("y", y.clone()), ("z", z.clone())])
    });

    details.push(if grid {
        m("detailsSvGrid", &[("nx", count(nx)), ("x", x.clone()), ("ny", count(ny)), ("y", y.clone()), ("repeats", count(repeats))])
    } else {
        m("detailsSvMesh", &[("m", count(mesh)), ("x", x.clone()), ("y", y.clone()), ("z", z.clone())])
    });
    if kind != "wireframe" {
        let levels = value["levels"].as_array().map_or(0, Vec::len) as u64;
        let (lo, hi) = (sig(&value["zMin"]), sig(&value["zMax"]));
        let given = meta["levels"].as_u64().unwrap_or(0);
        if levels > 0 {
            details.push(if given > 0 {
                m("detailsSvLevelsGiven", &[("count", count(given)), ("low", lo), ("high", hi)])
            } else {
                m("detailsSvLevelsRound", &[("low", lo), ("high", hi)])
            });
        }
    }
    details.push(match kind {
        "surface" => p("detailsSvView"),
        "wireframe" => m("detailsSvWire", &[("x", x.clone()), ("y", y.clone())]),
        _ => p("detailsSvBands"),
    });
    if !grid {
        details.push(p("detailsSvReference"));
    }
    (plain, details)
}
