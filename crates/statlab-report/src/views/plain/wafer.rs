//! In plain words and The details for the wafer plot (P10), with the words of its tables and
//! readings.

use serde_json::{Value, json};

use super::{chance, join, m, num, p};
use crate::scripts::wafer::{QUADRANTS, cutoff, ring_ends, side};

words! {
    // Titles and keys.
    wfTitle: "Wafer plot of {name}", "Gráfica de oblea de {name}";
    wfTitleBy: "Wafer plot of {name} by {wafer}", "Gráfica de oblea de {name} por {wafer}";
    wfTitleStack: "Wafer plot of {name}, {count} wafers stacked", "Gráfica de oblea de {name}, {count} obleas apiladas";
    wfKeySequential: "Each site at its place on the wafer, colored by {name}, the strongest color the highest; {notch}.{smooth}",
        "Cada sitio en su lugar en la oblea, coloreado según {name}, con el color más intenso para el más alto; {notch}.{smooth}";
    wfKeyDiverging: "Each site at its place on the wafer, colored by how far {name} lies below (blue) or above (orange) the target, {target}; {notch}.{smooth}",
        "Cada sitio en su lugar en la oblea, coloreado según qué tan por debajo (azul) o por encima (naranja) del objetivo, {target}, queda {name}; {notch}.{smooth}";
    wfKeyCodes: "Each die at its place on the wafer, colored by its {name}, with a quiet color for those that pass; {notch}.{smooth}",
        "Cada dado en su lugar en la oblea, coloreado según su {name}, con un color discreto para los que pasan; {notch}.{smooth}";
    wfKeySmooth: " The shading between the sites is interpolated, not measured.", " El sombreado entre los sitios es interpolado, no medido.";
    wfNotchBottom: "the notch is at the bottom", "la muesca está abajo";
    wfNotchTop: "the notch is at the top", "la muesca está arriba";
    wfNotchLeft: "the notch is on the left", "la muesca está a la izquierda";
    wfNotchRight: "the notch is on the right", "la muesca está a la derecha";
    wfOther: "Other", "Otros";
    wfSiteTip: "({x}, {y}): {value}", "({x}, {y}): {value}";
    wfSiteTipOut: "({x}, {y}): {value}, in the edge exclusion", "({x}, {y}): {value}, en la exclusión del borde";
    wfPercentPass: "{value}% pass", "{value}% pasa";
    // Tables.
    wfSummaryCaption: "{name} over the wafer", "{name} en la oblea";
    wfYieldCaption: "Yield by {name}", "Rendimiento según {name}";
    wfSites: "Sites", "Sitios";
    wfDies: "Dies", "Dados";
    wfExcluded: "At the edge, left out", "En el borde, fuera";
    wfMean: "Mean", "Media";
    wfSd: "StDev", "Desv.Est.";
    wfMin: "Minimum", "Mínimo";
    wfMax: "Maximum", "Máximo";
    wfByRange: "Non-uniformity by range, %", "No uniformidad por rango, %";
    wfBySigma: "Non-uniformity by σ, %", "No uniformidad por σ, %";
    wfPassed: "Pass", "Pasan";
    wfYield: "Yield, %", "Rendimiento, %";
    wfCodesCaption: "Dies of each code", "Dados de cada código";
    wfCounts: "Counted as", "Cuenta como";
    wfPass: "Pass", "Pasa";
    wfFail: "Fail", "Falla";
    wfShare: "% of all", "% del total";
    wfRingsCaption: "Rings, from the center out", "Anillos, del centro hacia afuera";
    wfRingYieldCaption: "Yield by ring, from the center out", "Rendimiento por anillo, del centro hacia afuera";
    wfRing: "Radius", "Radio";
    wfQuadrantCaption: "Yield by quadrant", "Rendimiento por cuadrante";
    wfQuadrant: "Quadrant", "Cuadrante";
    wfRight: "right", "la derecha";
    wfUpperRight: "upper right", "arriba a la derecha";
    wfUp: "top", "arriba";
    wfUpperLeft: "upper left", "arriba a la izquierda";
    wfLeft: "left", "la izquierda";
    wfLowerLeft: "lower left", "abajo a la izquierda";
    wfDown: "bottom", "abajo";
    wfLowerRight: "lower right", "abajo a la derecha";
    wfPatternCaption: "Patterns across the wafer", "Patrones en la oblea";
    wfPattern: "Pattern", "Patrón";
    wfBowl: "Edge less center", "Borde menos centro";
    wfTilt: "Side to side, edge to edge", "De lado a lado, de borde a borde";
    wfChange: "Change", "Cambio";
    wfTowardHead: "Higher toward", "Más alto hacia";
    wfToward: "{side} ({degrees}°)", "{side} ({degrees}°)";
    wfF: "F-value", "Valor F";
    wfDf: "Error DF", "GL del error";
    wfP: "P-value", "Valor p";
    wfLowestCaption: "The lowest ring and quadrant against the rest", "El anillo y el cuadrante más bajos contra el resto";
    wfPart: "Part", "Parte";
    wfWhich: "Which", "Cuál";
    wfLowestRing: "Ring", "Anillo";
    wfLowestQuadrant: "Quadrant", "Cuadrante";
    wfRingFromTo: "{from} to {to} mm", "{from} a {to} mm";
    // Readings.
    wfReadGiven: "The wafer is {diameter} mm across, as given; the farthest site lies {farthest} mm from the center.",
        "La oblea mide {diameter} mm, como se dio; el sitio más lejano queda a {farthest} mm del centro.";
    wfReadStandard: "The wafer is drawn {diameter} mm across, the smallest usual size that holds every site; the farthest lies {farthest} mm from the center.",
        "La oblea se dibuja de {diameter} mm, el menor tamaño usual que contiene todos los sitios; el más lejano queda a {farthest} mm del centro.";
    wfReadExcluded: "Sites within {mm} mm of the edge are drawn hollow and left out of the numbers: {count}.",
        "Los sitios a menos de {mm} mm del borde se dibujan huecos y quedan fuera de los números: {count}.";
    wfOn: "{wafer}: {text}", "{wafer}: {text}";
    wfReadDome: "The center is higher than the edge by about {size}.", "El centro es más alto que el borde por unos {size}.";
    wfReadDish: "The edge is higher than the center by about {size}.", "El borde es más alto que el centro por unos {size}.";
    wfReadTilt: "The values rise toward the {side}, by about {size} from edge to edge.", "Los valores suben hacia {side}, unos {size} de borde a borde.";
    wfReadRing: "The ring from {from} to {to} mm yields less than the rest.", "El anillo de {from} a {to} mm rinde menos que el resto.";
    wfReadQuadrant: "The {side} quadrant yields less than the rest.", "El cuadrante de {side} rinde menos que el resto.";
    wfReadNone: "No pattern across the wafer stands out from chance.", "Ningún patrón en la oblea se distingue del azar.";
    wfReadMissing: "Rows left out for a missing position, value or wafer: {count}.", "Filas que quedaron fuera por faltarles posición, valor u oblea: {count}.";
    // In plain words.
    plainWfAsk: "This map puts each reading of {name} at the place on the wafer where it was taken, like a weather map that colors each town by its temperature. It shows where the values are high or low, which an average hides.",
        "Este mapa pone cada lectura de {name} en el lugar de la oblea donde se tomó, como un mapa del clima que colorea cada ciudad según su temperatura. Muestra dónde los valores son altos o bajos, lo que un promedio esconde.";
    plainWfAskCodes: "This map puts each die, one small chip of the wafer, at its place and colors it by its {name}. It shows where the bad ones sit, which a total hides.",
        "Este mapa pone cada dado, un pequeño chip de la oblea, en su lugar y lo colorea según su {name}. Muestra dónde quedan los malos, lo que un total esconde.";
    plainWfMaps: "Each of the {count} wafers has its own map, all on one color scale, so the maps can be compared.",
        "Cada una de las {count} obleas tiene su propio mapa, todos con una misma escala de color, así que los mapas se pueden comparar.";
    plainWfStack: "The {count} wafers are laid on top of one another: each place shows them all together, so what stands out is what they share.",
        "Las {count} obleas van una encima de otra: cada lugar las muestra todas juntas, así que lo que resalta es lo que comparten.";
    plainWfSummary: "The {n} sites average {mean}, from {min} to {max}.", "Los {n} sitios promedian {mean}, de {min} a {max}.";
    plainWfTargetBelow: "The average is {gap} below the target of {target}.", "El promedio queda {gap} por debajo del objetivo de {target}.";
    plainWfTargetAbove: "The average is {gap} above the target of {target}.", "El promedio queda {gap} por encima del objetivo de {target}.";
    plainWfTargetOn: "The average is on the target of {target}.", "El promedio está en el objetivo de {target}.";
    plainWfEven: "Half of the distance from lowest to highest is {percent}% of the average, a common measure of how uneven a wafer is.",
        "La mitad de la distancia del más bajo al más alto es {percent}% del promedio, una medida común de qué tan dispareja es una oblea.";
    plainWfAverages: "The wafers' averages run from {low} ({lowest}) to {high} ({highest}).", "Los promedios de las obleas van de {low} ({lowest}) a {high} ({highest}).";
    plainWfDome: "The values are higher at the center and lower at the edge, by about {size}.", "Los valores son más altos en el centro y más bajos en el borde, por unos {size}.";
    plainWfDish: "The values are lower at the center and higher at the edge, by about {size}.", "Los valores son más bajos en el centro y más altos en el borde, por unos {size}.";
    plainWfTilt: "They also lean to one side: they rise toward the {side} of the map, by about {size} from edge to edge.",
        "También se inclinan hacia un lado: suben hacia {side} del mapa, unos {size} de borde a borde.";
    plainWfTiltAlone: "The values lean to one side: they rise toward the {side} of the map, by about {size} from edge to edge.",
        "Los valores se inclinan hacia un lado: suben hacia {side} del mapa, unos {size} de borde a borde.";
    plainWfSure: "If the values were scattered over the wafer with no pattern, luck alone would give one this strong {chance}.",
        "Si los valores estuvieran repartidos por la oblea sin ningún patrón, el puro azar daría uno así de fuerte {chance}.";
    plainWfSureBoth: "If the values were scattered over the wafer with no pattern, luck alone would give the weaker of the two {chance}.",
        "Si los valores estuvieran repartidos por la oblea sin ningún patrón, el puro azar daría el más débil de los dos {chance}.";
    plainWfNoPattern: "No change from center to edge or from side to side stands out: the differences between sites are no more than luck often gives. A small spot or a scratch can still show on the map, so look at it too.",
        "Ningún cambio del centro al borde ni de un lado al otro se distingue: las diferencias entre sitios no son más de lo que el azar da a menudo. Una mancha pequeña o un rayón todavía pueden verse en el mapa, así que míralo también.";
    plainWfTooFew: "There are too few sites, or they lie too much alike, to judge a change from center to edge or from side to side.",
        "Hay muy pocos sitios, o están colocados de forma muy parecida, para juzgar un cambio del centro al borde o de un lado al otro.";
    plainWfFlat: "Every site reads the same.", "Todos los sitios dan lo mismo.";
    plainWfManyBowl: "A difference between center and edge stands out on {found}.", "Una diferencia entre el centro y el borde se distingue en {found}.";
    plainWfManyTilt: "A lean from one side to the other stands out on {found}.", "Una inclinación de un lado al otro se distingue en {found}.";
    plainWfManyRing: "One ring with fewer good dies than the rest stands out on {found}.",
        "Un anillo con menos dados buenos que el resto se distingue en {found}.";
    plainWfManyQuadrant: "One quarter of the wafer with fewer good dies than the rest stands out on {found}.",
        "Un cuarto de la oblea con menos dados buenos que el resto se distingue en {found}.";
    plainWfAllOf: "all {count} wafers", "las {count} obleas";
    plainWfNoneOf: "none of the {count} wafers", "ninguna de las {count} obleas";
    plainWfSomeOf: "{found} of the {count} wafers", "{found} de las {count} obleas";
    plainWfSmooth: "The shading between the sites is a smooth guess from the readings around it, not a measurement; the dots are what was measured.",
        "El sombreado entre los sitios es una suposición suave a partir de las lecturas a su alrededor, no una medición; los puntos son lo que se midió.";
    plainWfYield: "Of the {n} dies, {passes} are good: {percent}%.", "De los {n} dados, {passes} son buenos: {percent}%.";
    plainWfYields: "The wafers' shares of good dies run from {low}% ({lowest}) to {high}% ({highest}).", "La proporción de dados buenos va de {low}% ({lowest}) a {high}% ({highest}).";
    plainWfWorst: "The most common failure is {code}, on {count} dies.", "La falla más común es {code}, en {count} dados.";
    plainWfRing: "The ring between {from} and {to} mm from the center does worst, with {percent}% good, further below the rest than luck would easily give.",
        "El anillo entre {from} y {to} mm del centro es el peor, con {percent}% de buenos, más por debajo del resto de lo que el azar daría fácilmente.";
    plainWfQuadrant: "The {side} quarter does worst, with {percent}% good, further below the rest than luck would easily give.",
        "El cuarto de {side} es el peor, con {percent}% de buenos, más por debajo del resto de lo que el azar daría fácilmente.";
    plainWfNoPart: "No ring and no quarter of the wafer does worse than the rest by more than luck often gives. A line of failing dies can still show on the map, so look at it too.",
        "Ningún anillo y ningún cuarto de la oblea es peor que el resto por más de lo que el azar da a menudo. Una línea de dados malos todavía puede verse en el mapa, así que míralo también.";
    plainWfNextOne: "Next: map a few more wafers. A pattern that comes back in the same place points to the machine, and one that moves from wafer to wafer points to the material or the handling.",
        "Siguiente paso: haz el mapa de algunas obleas más. Un patrón que vuelve en el mismo lugar señala a la máquina, y uno que se mueve de oblea en oblea señala al material o al manejo.";
    plainWfNextMany: "Next: see whether the same pattern comes back in the same place on every wafer, which points to the machine, or moves from wafer to wafer, which points to the material or the handling.",
        "Siguiente paso: ve si el mismo patrón vuelve en el mismo lugar en cada oblea, lo que señala a la máquina, o se mueve de oblea en oblea, lo que señala al material o al manejo.";
    // The details.
    detailsWfPlaces: "Sites: positions in mm from the wafer's center, x to the right and y up, on a wafer {diameter} mm across; rows at the same position are one site, its value the mean of its readings.",
        "Sitios: posiciones en mm desde el centro de la oblea, x hacia la derecha e y hacia arriba, en una oblea de {diameter} mm; las filas con la misma posición son un sitio, cuyo valor es la media de sus lecturas.";
    detailsWfPlacesCodes: "Dies: positions in mm from the wafer's center, x to the right and y up, on a wafer {diameter} mm across; every row counts once, so a die tested twice counts twice.",
        "Dados: posiciones en mm desde el centro de la oblea, x hacia la derecha e y hacia arriba, en una oblea de {diameter} mm; cada fila cuenta una vez, así que un dado probado dos veces cuenta dos veces.";
    detailsWfUniform: "Non-uniformity, by the two usual definitions: (max − min)/(2·x̄)·100% by the range and s/x̄·100% by the standard deviation over the sites. Companies differ in which one they use and in the edge they leave out, so state both.",
        "No uniformidad, por las dos definiciones usuales: (máx − mín)/(2·x̄)·100% por el rango y s/x̄·100% por la desviación estándar entre los sitios. Las empresas difieren en cuál usan y en el borde que dejan fuera, así que indica ambas cosas.";
    detailsWfRings: "Rings: {rings} of equal width, {width} mm; a site on a border belongs to the outer one.", "Anillos: {rings} de igual ancho, {width} mm; un sitio en un límite pertenece al de afuera.";
    detailsWfPattern: "Patterns: least squares of v = b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)² over the sites, R the wafer's radius. The edge less the center is b₃; the side-to-side change from edge to edge is 2√(b₁² + b₂²), toward the angle of (b₁, b₂) counterclockwise from +x. Each is tested by the F test of what the fit loses without it, with the other in the model, and is named only when p < {alpha}: 0.05 over the patterns looked at (Bonferroni).",
        "Patrones: mínimos cuadrados de v = b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)² sobre los sitios, con R el radio de la oblea. El borde menos el centro es b₃; el cambio de lado a lado, de borde a borde, es 2√(b₁² + b₂²), hacia el ángulo de (b₁, b₂) en sentido antihorario desde +x. Cada uno se prueba con la prueba F de lo que el ajuste pierde sin él, con el otro en el modelo, y se nombra solo cuando p < {alpha}: 0.05 entre los patrones revisados (Bonferroni).";
    detailsWfNear: "The tests take the scatter about this surface as independent from site to site. Neighboring sites are often alike, which makes p look surer than it is, so a named pattern is a lead to confirm on more wafers.",
        "Las pruebas toman la dispersión alrededor de esta superficie como independiente de un sitio a otro. Los sitios vecinos suelen parecerse, lo que hace que p se vea más segura de lo que es, así que un patrón nombrado es una pista por confirmar en más obleas.";
    detailsWfYield: "Yield: passing dies over all dies. The lowest ring and the lowest quadrant are each compared with the rest of the wafer by Fisher's exact test, two-sided, its p-value multiplied by the rings or quadrants compared (Bonferroni), since the lowest was picked by looking; each is named only when that p < {alpha}. Failures in a cluster are not independent, which makes p look surer than it is.",
        "Rendimiento: dados que pasan entre todos los dados. El anillo y el cuadrante más bajos se comparan cada uno con el resto de la oblea por la prueba exacta de Fisher, bilateral, con su valor p multiplicado por los anillos o cuadrantes comparados (Bonferroni), porque el más bajo se eligió mirando; cada uno se nombra solo cuando esa p < {alpha}. Las fallas agrupadas no son independientes, lo que hace que p se vea más segura de lo que es.";
    detailsWfQuadrants: "A die on an axis belongs to the quadrant that follows it counterclockwise; one at the exact center to none.",
        "Un dado sobre un eje pertenece al cuadrante que lo sigue en sentido antihorario; uno en el centro exacto, a ninguno.";
    detailsWfShading: "Shading: Shepard's inverse-distance mean of the sites (weights 1/d²) on a {mesh} × {mesh} mesh, straight between its nodes. It passes through every site and never goes beyond the measured values, but with few sites most of it is interpolation.",
        "Sombreado: la media inversa a la distancia de Shepard de los sitios (pesos 1/d²) en una malla de {mesh} × {mesh}, recta entre sus nodos. Pasa por cada sitio y nunca se sale de los valores medidos, pero con pocos sitios la mayor parte es interpolación.";
    detailsWfColors: "Colors: seven even steps from the lowest site to the highest, the same on every map.", "Colores: siete pasos iguales del sitio más bajo al más alto, los mismos en todos los mapas.";
    detailsWfColorsTarget: "Colors: seven even steps centered on the target, {target}, reaching as far on both sides as the farthest site, the same on every map.",
        "Colores: siete pasos iguales centrados en el objetivo, {target}, que llegan igual de lejos por ambos lados que el sitio más alejado, los mismos en todos los mapas.";
    // Glossary.
    wfNonuniformityTerm: "Non-uniformity", "No uniformidad";
    glossaryWfNonuniformity: "how uneven the values are over the wafer, as a percentage of their mean: by half the range, or by the standard deviation.",
        "qué tan disparejos son los valores en la oblea, como porcentaje de su media: por la mitad del rango o por la desviación estándar.";
    wfPatternTerm: "Center-to-edge and side-to-side", "De centro a borde y de lado a lado";
    glossaryWfPattern: "a dome or a dish has its center above or below its edge; a tilt rises from one side of the wafer to the other.",
        "un domo o un plato tiene el centro por encima o por debajo del borde; una inclinación sube de un lado de la oblea al otro.";
    wfYieldTerm: "Yield", "Rendimiento";
    glossaryWfYield: "the percentage of dies that pass.", "el porcentaje de dados que pasan.";
    wfNotchTerm: "Notch", "Muesca";
    glossaryWfNotch: "the small cut in a wafer's edge that marks its orientation; keep it in the same place on every map.",
        "el pequeño corte en el borde de una oblea que marca su orientación; mantenla en el mismo lugar en cada mapa.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

/// The sentences about one map's pattern, and the paragraph on how sure it is.
fn one_pattern(values: &Value, level: f64) -> (Vec<Value>, Option<Value>) {
    let (bowl, tilt) = (&values["bowl"], &values["tilt"]);
    if f(&values["min"]) == f(&values["max"]) {
        return (vec![p("plainWfFlat")], None);
    }
    let judged = |pattern: &Value| f(&pattern["p"]);
    if judged(bowl).is_none() && judged(tilt).is_none() {
        return (vec![p("plainWfTooFew")], None);
    }
    let named = |pattern: &Value| judged(pattern).filter(|p| *p < level);
    let mut said = Vec::new();
    if named(bowl).is_some() {
        let size = f(&bowl["size"]).unwrap_or(0.0);
        said.push(m(if size < 0.0 { "plainWfDome" } else { "plainWfDish" }, &[("size", num("sig3", size.abs()))]));
    }
    if named(tilt).is_some() {
        let toward = p(side(f(&tilt["direction"]).unwrap_or(0.0)));
        said.push(m(
            if said.is_empty() { "plainWfTiltAlone" } else { "plainWfTilt" },
            &[("side", toward), ("size", num("sig3", f(&tilt["size"]).unwrap_or(f64::NAN)))],
        ));
    }
    let sure = match (named(bowl), named(tilt)) {
        (Some(a), Some(b)) => Some(m("plainWfSureBoth", &[("chance", chance(a.max(b)))])),
        (Some(a), None) | (None, Some(a)) => Some(m("plainWfSure", &[("chance", chance(a))])),
        (None, None) => None,
    };
    if said.is_empty() {
        said.push(p("plainWfNoPattern"));
    }
    (said, sure)
}

/// In plain words and The details of a wafer plot.
pub fn wafer_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let none = Vec::new();
    let maps = value["maps"].as_array().unwrap_or(&none);
    let wafers = meta["wafers"].as_array().unwrap_or(&none);
    let codes = meta["codes"].as_array().unwrap_or(&none);
    let passes = meta["passes"].as_array().unwrap_or(&none);
    let name = json!(meta["value"].as_str().unwrap_or_default());
    let by_code = meta["byCode"].as_bool() == Some(true);
    let rings = meta["rings"].as_f64().unwrap_or(3.0) as usize;
    let several = maps.len() > 1;
    let stacked = maps.first().is_some_and(|map| map["wafer"].is_null()) && wafers.len() > 1;
    let level = cutoff(maps.len());
    let count = |v: usize| num("count", v as f64);
    let named = |map: &Value| map["wafer"].as_u64().and_then(|w| wafers.get(w as usize)).cloned().unwrap_or(json!(""));
    // How many of the maps show a pattern, in words.
    let of_all = |found: usize| match found {
        0 => m("plainWfNoneOf", &[("count", count(maps.len()))]),
        all if all == maps.len() => m("plainWfAllOf", &[("count", count(all))]),
        some => m("plainWfSomeOf", &[("found", count(some)), ("count", count(maps.len()))]),
    };
    let below = |p: &Value| f(p).is_some_and(|p| p < level);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    let mut said = vec![m(if by_code { "plainWfAskCodes" } else { "plainWfAsk" }, &[("name", name)])];
    if several {
        said.push(m("plainWfMaps", &[("count", count(maps.len()))]));
    } else if stacked {
        said.push(m("plainWfStack", &[("count", count(wafers.len()))]));
    }
    plain.push(join(said));

    // The maps with the lowest and the highest of a number.
    let ends = |of: &dyn Fn(&Value) -> Option<f64>| {
        let held: Vec<(&Value, f64)> = maps.iter().filter_map(|map| Some((map, of(map)?))).collect();
        let low = held.iter().min_by(|a, b| a.1.total_cmp(&b.1)).copied()?;
        let high = held.iter().max_by(|a, b| a.1.total_cmp(&b.1)).copied()?;
        Some((low, high))
    };
    let single = maps.first().unwrap_or(&Value::Null);
    if by_code {
        let of = |map: &Value, key: &str| map["yields"][key].as_u64().unwrap_or(0) as usize;
        let (n, good) = maps.iter().fold((0, 0), |sum, map| (sum.0 + of(map, "N"), sum.1 + of(map, "passes")));
        let percent = |good: usize, n: usize| num("fixed1", 100.0 * good as f64 / n.max(1) as f64);
        let mut said = vec![m("plainWfYield", &[("n", count(n)), ("passes", count(good)), ("percent", percent(good, n))])];
        if several && let Some((low, high)) = ends(&|map| f(&map["yields"]["yield"])) {
            said.push(m(
                "plainWfYields",
                &[("low", num("fixed1", low.1)), ("lowest", named(low.0)), ("high", num("fixed1", high.1)), ("highest", named(high.0))],
            ));
        }
        let total = |c: usize| maps.iter().map(|map| map["yields"]["codes"][c].as_u64().unwrap_or(0) as usize).sum::<usize>();
        let failing: Vec<(usize, usize)> =
            (0..codes.len()).filter(|&c| passes.get(c).and_then(Value::as_bool) == Some(false)).map(|c| (c, total(c))).collect();
        if failing.len() > 1
            && let Some(&(c, dies)) = failing.iter().rev().max_by_key(|(_, dies)| *dies)
            && dies > 0
        {
            said.push(m("plainWfWorst", &[("code", codes[c].clone()), ("count", count(dies))]));
        }
        plain.push(join(said));
        let mut said = Vec::new();
        if several {
            let found = |key: &str| maps.iter().filter(|map| below(&map["yields"][key])).count();
            said.push(m("plainWfManyRing", &[("found", of_all(found("ringP")))]));
            said.push(m("plainWfManyQuadrant", &[("found", of_all(found("quadrantP")))]));
        } else {
            let y = &single["yields"];
            if let Some(k) = y["lowestRing"].as_u64().filter(|_| below(&y["ringP"])) {
                let [a, b] = ring_ends(value, rings, k as usize);
                let share = f(&y["rings"][k as usize]["yield"]).unwrap_or(f64::NAN);
                said.push(m("plainWfRing", &[("from", num("sig3", a)), ("to", num("sig3", b)), ("percent", num("fixed1", share))]));
            }
            if let Some(k) = y["lowestQuadrant"].as_u64().filter(|_| below(&y["quadrantP"])) {
                let share = f(&y["quadrants"][k as usize]["yield"]).unwrap_or(f64::NAN);
                said.push(m("plainWfQuadrant", &[("side", p(QUADRANTS[(k as usize).min(3)])), ("percent", num("fixed1", share))]));
            }
            if said.is_empty() {
                said.push(p("plainWfNoPart"));
            }
        }
        plain.push(join(said));
    } else {
        let v = &single["values"];
        if several {
            if let Some((low, high)) = ends(&|map| f(&map["values"]["mean"])) {
                plain.push(m(
                    "plainWfAverages",
                    &[("low", num("stat", low.1)), ("lowest", named(low.0)), ("high", num("stat", high.1)), ("highest", named(high.0))],
                ));
            }
            let found = |key: &str| maps.iter().filter(|map| below(&map["values"][key]["p"])).count();
            plain.push(join(vec![
                m("plainWfManyBowl", &[("found", of_all(found("bowl")))]),
                m("plainWfManyTilt", &[("found", of_all(found("tilt")))]),
            ]));
        } else {
            let mean = f(&v["mean"]).unwrap_or(f64::NAN);
            let mut said = vec![m(
                "plainWfSummary",
                &[
                    ("n", count(single["N"].as_u64().unwrap_or(0) as usize)),
                    ("mean", num("stat", mean)),
                    ("min", num("sig6", f(&v["min"]).unwrap_or(f64::NAN))),
                    ("max", num("sig6", f(&v["max"]).unwrap_or(f64::NAN))),
                ],
            )];
            if let Some(target) = f(&meta["target"]) {
                let key = match mean - target {
                    gap if gap < 0.0 => "plainWfTargetBelow",
                    gap if gap > 0.0 => "plainWfTargetAbove",
                    _ => "plainWfTargetOn",
                };
                let gap = num("sig3", (mean - target).abs());
                let target = num("sig6", target);
                said.push(if key == "plainWfTargetOn" {
                    m(key, &[("target", target)])
                } else {
                    m(key, &[("gap", gap), ("target", target)])
                });
            }
            if let Some(percent) = f(&v["byRange"]) {
                said.push(m("plainWfEven", &[("percent", num("fixed2", percent))]));
            }
            plain.push(join(said));
            let (said, sure) = one_pattern(v, level);
            plain.push(join(said));
            plain.extend(sure);
        }
        if meta["smooth"].as_bool() == Some(true) {
            plain.push(p("plainWfSmooth"));
        }
    }
    plain.push(p(if several || stacked { "plainWfNextMany" } else { "plainWfNextOne" }));

    let diameter = f(&value["diameter"]).unwrap_or(f64::NAN);
    details.push(m(if by_code { "detailsWfPlacesCodes" } else { "detailsWfPlaces" }, &[("diameter", num("sig6", diameter))]));
    if !by_code {
        details.push(p("detailsWfUniform"));
    }
    details.push(m("detailsWfRings", &[("rings", count(rings)), ("width", num("sig4", diameter / 2.0 / rings.max(1) as f64))]));
    let alpha = [("alpha", num("sig3", level))];
    if by_code {
        details.push(p("detailsWfQuadrants"));
        details.push(m("detailsWfYield", &alpha));
    } else {
        details.push(m("detailsWfPattern", &alpha));
        details.push(p("detailsWfNear"));
        details.push(match f(&meta["target"]).filter(|_| meta["diverging"].as_bool() == Some(true)) {
            Some(target) => m("detailsWfColorsTarget", &[("target", num("sig6", target))]),
            None => p("detailsWfColors"),
        });
        if meta["smooth"].as_bool() == Some(true) {
            let mesh = single["shading"].as_array().map_or(41, Vec::len);
            details.push(m("detailsWfShading", &[("mesh", count(mesh))]));
        }
    }
    (plain, details)
}
