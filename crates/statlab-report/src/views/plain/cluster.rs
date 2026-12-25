//! In plain words and The details for Cluster observations and Cluster variables (P9), with the
//! words of their tables, readings, dendrogram and glossary.

use serde_json::{Value, json};

use super::{join, list, m, num, p};
use crate::scripts::cluster::{distance_name, item_name, linkage_name};

words! {
    // The tables, readings, dendrogram and glossary.
    clVariable: "Variable", "Variable";
    clCorrelations: "Correlations between the variables (Pearson's r)", "Correlaciones entre las variables (r de Pearson)";
    clSteps: "Amalgamation steps", "Pasos de amalgamación";
    clStep: "Step", "Paso";
    clClustersLeft: "Clusters", "Conglomerados";
    clSimilarity: "Similarity level", "Nivel de similitud";
    clDistance: "Distance level", "Nivel de distancia";
    clJoined: "Clusters joined", "Conglomerados unidos";
    clNewCluster: "New cluster", "Conglomerado nuevo";
    clSize: "Observations", "Observaciones";
    clSizeVariables: "Variables", "Variables";
    clClusterName: "Cluster {k}", "Conglomerado {k}";
    clCluster: "Cluster", "Conglomerado";
    clMembers: "Members", "Miembros";
    clFinal: "Final partition", "Partición final";
    clFinalVariables: "Final partition", "Partición final";
    clWss: "Within-cluster sum of squares", "Suma de cuadrados dentro del conglomerado";
    clAverage: "Average distance from centroid", "Distancia promedio al centroide";
    clMaximum: "Maximum distance from centroid", "Distancia máxima al centroide";
    clCentroids: "Cluster centroids", "Centroides de los conglomerados";
    clCentroidsStandardized: "Cluster centroids (standardized values)", "Centroides de los conglomerados (valores estandarizados)";
    clMeans: "Cluster means in the data's units", "Medias de los conglomerados en las unidades de los datos";
    clOverall: "Grand centroid", "Centroide general";
    clBetween: "Distances between cluster centroids", "Distancias entre los centroides de los conglomerados";
    clMembership: "Each observation's cluster", "El conglomerado de cada observación";
    clObservation: "Observation", "Observación";
    clDendrogramObservations: "Dendrogram of the observations", "Dendrograma de las observaciones";
    clDendrogramVariables: "Dendrogram of the variables", "Dendrograma de las variables";
    clDistanceLevel: "Distance", "Distancia";
    clDendrogramKey: "Each bracket joins two clusters at the distance where they met; the final clusters are in color, and the dashed line marks where the tree is cut.", "Cada corchete une dos conglomerados a la distancia en que se juntaron; los conglomerados finales van en color y la línea punteada marca dónde se corta el árbol.";
    clDendrogramKeyVariables: "Each bracket joins two clusters of variables at the distance where they met (1 − r, or 1 − |r|); the final clusters are in color, and the dashed line marks where the tree is cut.", "Cada corchete une dos conglomerados de variables a la distancia en que se juntaron (1 − r, o 1 − |r|); los conglomerados finales van en color y la línea punteada marca dónde se corta el árbol.";
    clJoinTip: "{left} and {right} join at {height}", "{left} y {right} se unen a {height}";
    clJoinNode: "the cluster of step {step}", "el conglomerado del paso {step}";
    clLinkSingle: "single", "simple";
    clLinkComplete: "complete", "completo";
    clLinkAverage: "average", "promedio";
    clLinkCentroid: "centroid", "centroide";
    clLinkMedian: "median", "mediana";
    clLinkMcquitty: "McQuitty's", "de McQuitty";
    clLinkWard: "Ward's", "de Ward";
    clDistEuclidean: "Euclidean", "euclidiana";
    clDistSquaredEuclidean: "squared Euclidean", "euclidiana al cuadrado";
    clDistManhattan: "Manhattan", "Manhattan";
    clDistPearson: "Pearson", "de Pearson";
    clDistSquaredPearson: "squared Pearson", "de Pearson al cuadrado";
    clDistCorrelation: "correlation (1 − r)", "de correlación (1 − r)";
    clDistAbsolute: "absolute correlation (1 − |r|)", "de correlación absoluta (1 − |r|)";
    clReadObservations: "{n} observations on {p} variables, {linkage} linkage with {distance} distance; the final partition has {k} clusters.", "{n} observaciones de {p} variables, enlace {linkage} con distancia {distance}; la partición final tiene {k} conglomerados.";
    clReadVariables: "{p} variables on {n} rows, {linkage} linkage with {distance} distance; the final partition has {k} clusters.", "{p} variables en {n} filas, enlace {linkage} con distancia {distance}; la partición final tiene {k} conglomerados.";
    clReadLeftOut: "{count} rows with a missing value were left out.", "Se dejaron fuera {count} filas con un valor faltante.";
    clReadInversion: "Some joins come at a smaller distance than a join before them (an inversion), which centroid and median linkage allow.", "Algunas uniones llegan a una distancia menor que una unión anterior (una inversión), lo que permiten los enlaces centroide y mediana.";
    clLinkageTerm: "Linkage", "Enlace";
    glossaryClLinkage: "the rule for the distance between two clusters: the closest pair of members (single), the farthest (complete), the mean of all pairs (average), or the rise in the within-cluster sum of squares (Ward's).", "la regla para la distancia entre dos conglomerados: el par de miembros más cercano (simple), el más lejano (completo), el promedio de todos los pares (promedio) o el aumento de la suma de cuadrados dentro de los conglomerados (Ward).";
    clSimilarityTerm: "Similarity level", "Nivel de similitud";
    glossaryClSimilarity: "100 × (1 − d/d_max), d the distance of a join and d_max the largest distance between two items: 100 for identical items, 0 at the farthest pair.", "100 × (1 − d/d_máx), con d la distancia de una unión y d_máx la mayor distancia entre dos elementos: 100 para elementos idénticos, 0 en el par más lejano.";
    clDendrogramTerm: "Dendrogram", "Dendrograma";
    glossaryClDendrogram: "the tree of the joins: the items along the bottom and each join drawn at the distance where its two clusters met; cutting it at a height gives the clusters.", "el árbol de las uniones: los elementos abajo y cada unión dibujada a la distancia en que se juntaron sus dos conglomerados; cortarlo a una altura da los conglomerados.";

    // In plain words: cluster observations.
    plainClAskObs: "You asked which of the {n} items are alike when all {p} measurements are looked at together: {names}.", "Preguntaste cuáles de los {n} elementos se parecen cuando se miran juntas las {p} mediciones: {names}.";
    plainClHow: "StatLab starts with each item alone, joins the two most alike, then the next two, and so on until all are in one group; the tree drawing shows the order of the joins, and the lower a join sits, the more alike the items it joins.", "StatLab empieza con cada elemento solo, une los dos más parecidos, luego los dos siguientes, y así hasta que todos quedan en un grupo; el dibujo de árbol muestra el orden de las uniones, y cuanto más abajo está una unión, más se parecen los elementos que une.";
    plainClStandardized: "Each measurement was first put on the same footing, so none counts more just because of its units.", "Cada medición se puso primero en igualdad de condiciones, así que ninguna cuenta más solo por sus unidades.";
    plainClUnits: "The measurements were used in their own units, and {big} spreads about {ratio} times as widely as {small}, so it decides most of the grouping; choosing to standardize puts them on the same footing.", "Las mediciones se usaron en sus propias unidades, y {big} se dispersa unas {ratio} veces más que {small}, así que decide casi toda la agrupación; elegir estandarizar las pone en igualdad de condiciones.";
    plainClOneGroup: "Kept as one group, all {n} items stay together; ask for more groups to see how they split.", "Como un solo grupo, los {n} elementos quedan juntos; pide más grupos para ver cómo se dividen.";
    plainClEveryAlone: "Asked for as many groups as items, each item stays alone; ask for fewer groups to see which belong together.", "Al pedir tantos grupos como elementos, cada elemento queda solo; pide menos grupos para ver cuáles van juntos.";
    plainClGroups: "Cut into {k} groups.", "Cortado en {k} grupos.";
    plainClGroupHighLow: "Group {g} ({members}) runs high on {high} and low on {low}.", "El grupo {g} ({members}) va alto en {high} y bajo en {low}.";
    plainClGroupHigh: "Group {g} ({members}) runs high on {high}.", "El grupo {g} ({members}) va alto en {high}.";
    plainClGroupLow: "Group {g} ({members}) runs low on {low}.", "El grupo {g} ({members}) va bajo en {low}.";
    plainClGroupMiddle: "Group {g} ({members}) sits near the overall average on every measurement.", "El grupo {g} ({members}) queda cerca del promedio general en cada medición.";
    plainClAlone: "{name} on its own", "{name} solo";
    plainClMore: "{list} and {more} more", "{list} y {more} más";
    plainClClear: "The groups stand well apart: the last join inside a group came at a distance of {inside}, while joining two of the groups takes {next}.", "Los grupos quedan bien separados: la última unión dentro de un grupo llegó a una distancia de {inside}, mientras que unir dos de los grupos requiere {next}.";
    plainClClose: "The groups are not far apart: the last join inside a group came at a distance of {inside}, and joining two of the groups takes only {next}, so another number of groups could suit these data as well.", "Los grupos no están muy separados: la última unión dentro de un grupo llegó a una distancia de {inside}, y unir dos de los grupos requiere solo {next}, así que otro número de grupos podría servir igual para estos datos.";
    plainClJump: "The biggest jump in joining distance comes when going from {from} groups to {to}, so the tree itself points to {from} groups.", "El mayor salto en la distancia de unión llega al pasar de {from} grupos a {to}, así que el propio árbol apunta a {from} grupos.";
    plainClCrossing: "With this joining rule some joins sit lower than the joins before them, so the tree folds back on itself in places; average linkage, or Ward's rule on squared distances, avoids that.", "Con esta regla de unión algunas uniones quedan más abajo que las anteriores, así que el árbol se dobla sobre sí mismo en algunos lugares; el enlace promedio, o la regla de Ward con distancias al cuadrado, lo evita.";
    plainClLeftOut: "{count} rows were left out because they lack one of the measurements.", "Se dejaron fuera {count} filas porque les falta alguna de las mediciones.";
    plainClCaution: "Grouping always finds groups, even in data that have none, so treat these as a suggestion to check rather than a proof.", "Agrupar siempre encuentra grupos, incluso en datos que no los tienen, así que tómalos como una sugerencia que revisar y no como una prueba.";
    plainClNextObs: "Next: ask someone who knows the items whether each group makes sense, and run the grouping again with another joining rule; groups that stay the same are the ones to trust.", "Siguiente paso: pregunta a alguien que conozca los elementos si cada grupo tiene sentido, y repite la agrupación con otra regla de unión; los grupos que se mantienen son los confiables.";

    // In plain words: cluster variables.
    plainClAskVar: "You asked which of the {p} measurements carry much the same information, judged on {n} rows: {names}.", "Preguntaste cuáles de las {p} mediciones llevan casi la misma información, juzgado en {n} filas: {names}.";
    plainClHowVar: "Two measurements count as alike when they move together, rising and falling at the same time from row to row; StatLab joins the two most alike first, then the next, until all are in one group.", "Dos mediciones cuentan como parecidas cuando se mueven juntas, subiendo y bajando a la vez de una fila a otra; StatLab une primero las dos más parecidas, luego las siguientes, hasta que todas quedan en un grupo.";
    plainClHowVarAbsolute: "Two measurements count as alike when they move together, whether in the same direction or in opposite directions from row to row; StatLab joins the two most alike first, then the next, until all are in one group.", "Dos mediciones cuentan como parecidas cuando se mueven juntas, sea en la misma dirección o en direcciones opuestas de una fila a otra; StatLab une primero las dos más parecidas, luego las siguientes, hasta que todas quedan en un grupo.";
    plainClVarGroups: "Cut into {k} groups: {groups}.", "Cortado en {k} grupos: {groups}.";
    plainClVarGroup: "{list} together", "{list} juntas";
    plainClVarAlone: "{name} on its own", "{name} sola";
    plainClVarOneGroup: "Kept as one group, all {p} measurements stay together; ask for more groups to see how they split.", "Como un solo grupo, las {p} mediciones quedan juntas; pide más grupos para ver cómo se dividen.";
    plainClVarClose: "The most alike pair is {a} and {b}: they move together so closely that one tells you most of what the other does.", "El par más parecido es {a} y {b}: se mueven juntas tan de cerca que una dice casi todo lo que dice la otra.";
    plainClVarOpposite: "The most alike pair is {a} and {b}: they move together so closely, one up when the other goes down, that one tells you most of what the other does.", "El par más parecido es {a} y {b}: se mueven juntas tan de cerca, una sube cuando la otra baja, que una dice casi todo lo que dice la otra.";
    plainClVarLoose: "Even the most alike pair, {a} and {b}, only partly move together, so each measurement adds information of its own.", "Incluso el par más parecido, {a} y {b}, solo en parte se mueven juntas, así que cada medición aporta información propia.";
    plainClVarStray: "{name} barely moves with the rest of its group: on a scale where 1 means two measurements rise and fall together exactly and 0 means not at all, it sits at {r} with the others on average, so it is there only because the cut has to put every measurement somewhere.", "{name} casi no se mueve con el resto de su grupo: en una escala donde 1 significa que dos mediciones suben y bajan juntas exactamente y 0 que no lo hacen en absoluto, queda en {r} con las demás en promedio, así que está ahí solo porque el corte tiene que poner cada medición en algún lugar.";
    plainClVarStrays: "{names} barely move with the rest of their groups: on a scale where 1 means two measurements rise and fall together exactly and 0 means not at all, each sits below 0.3 with the others on average, so they are there only because the cut has to put every measurement somewhere.", "{names} casi no se mueven con el resto de sus grupos: en una escala donde 1 significa que dos mediciones suben y bajan juntas exactamente y 0 que no lo hacen en absoluto, cada una queda por debajo de 0.3 con las demás en promedio, así que están ahí solo porque el corte tiene que poner cada medición en algún lugar.";
    plainClNextVarNone: "Next: keep every measurement for now, since none moves closely enough with another to stand in for it.", "Siguiente paso: conserva todas las mediciones por ahora, ya que ninguna se mueve lo bastante de cerca con otra como para sustituirla.";
    plainClNextVarStrays: "Next: within a group whose measurements move together, one may be enough to keep; measuring all of them adds little, and putting them all into another analysis gives that information extra weight. Keep the measurements that go with no group.", "Siguiente paso: dentro de un grupo cuyas mediciones se mueven juntas, puede bastar con conservar una; medirlas todas agrega poco, y meterlas todas en otro análisis le da peso extra a esa información. Conserva las mediciones que no van con ningún grupo.";
    plainClNextVar: "Next: within a group of measurements that move together, one may be enough to keep; measuring all of them adds little, and putting them all into another analysis gives that information extra weight.", "Siguiente paso: dentro de un grupo de mediciones que se mueven juntas, puede bastar con conservar una; medirlas todas agrega poco, y meterlas todas en otro análisis le da peso extra a esa información.";

    // The details.
    detailsClMethodObs: "Hierarchical agglomerative clustering of {n} observations on {p} variables ({names}){standardized}: {distance} distance, {linkage} linkage by the Lance-Williams recursion, d_max = {dmax}, similarity s = 100(1 − d/d_max).", "Conglomerados jerárquicos aglomerativos de {n} observaciones en {p} variables ({names}){standardized}: distancia {distance}, enlace {linkage} por la recursión de Lance y Williams, d_máx = {dmax}, similitud s = 100(1 − d/d_máx).";
    detailsClStandardized: ", each standardized to z = (x − x̄)/s with s on n − 1", ", cada una estandarizada a z = (x − x̄)/s con s sobre n − 1";
    detailsClRaw: ", in the data's own units", ", en las propias unidades de los datos";
    detailsClMethodVar: "Hierarchical agglomerative clustering of {p} variables ({names}) on {n} rows: {distance} distance from Pearson's r, {linkage} linkage by the Lance-Williams recursion, similarity s = 100(1 − d/{dmax}).", "Conglomerados jerárquicos aglomerativos de {p} variables ({names}) en {n} filas: distancia {distance} a partir de la r de Pearson, enlace {linkage} por la recursión de Lance y Williams, similitud s = 100(1 − d/{dmax}).";
    detailsClRecursion: "Each join m = k ∪ l updates d(m, j) from d(k, j), d(l, j) and d(k, l): single min, complete max, average (N_k d_kj + N_l d_lj)/N_m, McQuitty (d_kj + d_lj)/2, centroid (N_k d_kj + N_l d_lj)/N_m − N_k N_l d_kl/N_m², median (d_kj + d_lj)/2 − d_kl/4, Ward ((N_j + N_k) d_kj + (N_j + N_l) d_lj − N_j d_kl)/(N_j + N_m).", "Cada unión m = k ∪ l actualiza d(m, j) a partir de d(k, j), d(l, j) y d(k, l): simple mín, completo máx, promedio (N_k d_kj + N_l d_lj)/N_m, McQuitty (d_kj + d_lj)/2, centroide (N_k d_kj + N_l d_lj)/N_m − N_k N_l d_kl/N_m², mediana (d_kj + d_lj)/2 − d_kl/4, Ward ((N_j + N_k) d_kj + (N_j + N_l) d_lj − N_j d_kl)/(N_j + N_m).";
    detailsClTies: "Distances within 10⁻¹² · d_max of the smallest count as tied, and the tie goes to the pair with the lowest numbers; the new cluster keeps the smaller number, and the final clusters are numbered by their smallest member. Common quality software does not document its order for ties, so with tied distances its joins can come in another order.", "Las distancias a no más de 10⁻¹² · d_máx de la menor cuentan como empatadas, y el empate se lo lleva el par con los números más bajos; el conglomerado nuevo conserva el número menor, y los conglomerados finales se numeran por su miembro más pequeño. El software de calidad habitual no documenta su orden para los empates, así que con distancias empatadas sus uniones pueden llegar en otro orden.";
    detailsClPartitionClusters: "Final partition into {k} clusters: the first {done} of {steps} joins.", "Partición final en {k} conglomerados: las primeras {done} de {steps} uniones.";
    detailsClPartitionSimilarity: "Final partition at similarity level {level}: the joins in order while s ≥ {level}, {done} of {steps}, leaving {k} clusters.", "Partición final al nivel de similitud {level}: las uniones en orden mientras s ≥ {level}, {done} de {steps}, que dejan {k} conglomerados.";
    detailsClWss: "Each cluster's within-cluster sum of squares Σ‖x − c‖² is in the {units} units, its average and maximum distance from the centroid c, and the distances between centroids, by the {distance} distance.", "La suma de cuadrados dentro de cada conglomerado Σ‖x − c‖² va en las unidades {units}, y su distancia promedio y máxima al centroide c, y las distancias entre centroides, con la distancia {distance}.";
    detailsClUnitsStandardized: "standardized", "estandarizadas";
    detailsClUnitsRaw: "data's own", "propias de los datos";
    detailsClNotSquared: "Ward's, centroid and median linkage are their textbook methods only on squared Euclidean distances; on {distance} distances the recursion is applied as it stands, as common quality software does, and a join can pass d_max (a similarity below 0).", "Los enlaces de Ward, centroide y mediana son sus métodos de libro solo con distancias euclidianas al cuadrado; con distancias {distance} se aplica la recursión tal cual, como lo hace el software de calidad habitual, y una unión puede pasar d_máx (una similitud menor que 0).";
    detailsClInversion: "The join levels are not monotone: centroid and median linkage can join at a smaller distance than an earlier join (an inversion), drawn as a bracket that dips.", "Los niveles de unión no son monótonos: los enlaces centroide y mediana pueden unir a una distancia menor que una unión anterior (una inversión), dibujada como un corchete que baja.";
    detailsClLeftOut: "Rows left out for a missing value in one of the columns: {count}.", "Filas dejadas fuera por un valor faltante en alguna columna: {count}.";
    detailsClClosest: "The closest pair, joined first: {a} and {b}, r = {r}.", "El par más cercano, unido primero: {a} y {b}, r = {r}.";
    detailsClReference: "Johnson and Wichern, Applied Multivariate Statistical Analysis (6th ed., 2007), section 12.3; Lance and Williams, \"A General Theory of Classificatory Sorting Strategies\", The Computer Journal 9 (1967); Ward, \"Hierarchical Grouping to Optimize an Objective Function\", JASA 58 (1963).", "Johnson y Wichern, Applied Multivariate Statistical Analysis (6.ª ed., 2007), sección 12.3; Lance y Williams, \"A General Theory of Classificatory Sorting Strategies\", The Computer Journal 9 (1967); Ward, \"Hierarchical Grouping to Optimize an Objective Function\", JASA 58 (1963).";
}

/// How far a member must move with the rest of its group, on average, to belong there.
const STRAY: f64 = 0.3;

/// The members of a group as words: their names, the first ten and how many more.
fn members(meta: &Value, ids: &[usize]) -> Value {
    let names: Vec<Value> = ids.iter().take(10).map(|id| json!(item_name(meta, *id))).collect();
    if ids.len() > 10 { m("plainClMore", &[("list", list(names)), ("more", num("count", (ids.len() - 10) as f64))]) } else { list(names) }
}

fn ids(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().into_iter().flatten().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect()
}

/// Cluster observations or Cluster variables.
pub fn cluster_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let variables = meta["kind"].as_str() == Some("variables");
    let names: Vec<String> = meta["names"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect();
    let name_list = list(names.iter().map(|n| json!(n)).collect());
    let n = value["n"].as_f64().unwrap_or(0.0);
    let pcount = names.len() as f64;
    let groups: Vec<Vec<usize>> = value["clusters"].as_array().into_iter().flatten().map(ids).collect();
    let k = groups.len();
    let steps = value["steps"].as_array().cloned().unwrap_or_default();
    let done = value["done"].as_u64().unwrap_or(0) as usize;
    let height = |i: usize| steps.get(i).and_then(|s| s["distance"].as_f64());
    let monotone = value["monotone"].as_bool() != Some(false);
    let left = value["leftOut"].as_array().map_or(0, Vec::len);
    let linkage = meta["linkage"].as_str().unwrap_or("single");
    let distance = meta["distance"].as_str().unwrap_or("euclidean");
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    if variables {
        plain.push(join(vec![
            m("plainClAskVar", &[("p", num("count", pcount)), ("n", num("count", n)), ("names", name_list.clone())]),
            p(if distance == "absolute" { "plainClHowVarAbsolute" } else { "plainClHowVar" }),
        ]));
        let mut said = Vec::new();
        if k == 1 {
            said.push(m("plainClVarOneGroup", &[("p", num("count", pcount))]));
        } else {
            let items: Vec<Value> = groups
                .iter()
                .map(|g| {
                    if g.len() == 1 {
                        m("plainClVarAlone", &[("name", json!(item_name(meta, g[0])))])
                    } else {
                        m("plainClVarGroup", &[("list", members(meta, g))])
                    }
                })
                .collect();
            said.push(m("plainClVarGroups", &[("k", num("count", k as f64)), ("groups", list(items))]));
        }
        // The most alike pair, the first joined.
        if let Some(first) = steps.first() {
            let pair = ids(&first["joined"]);
            if let [a, b] = pair[..] {
                let r = value["correlations"][a - 1][b - 1].as_f64().unwrap_or(0.0);
                let (an, bn) = (json!(item_name(meta, a)), json!(item_name(meta, b)));
                let key = if r.abs() < 0.8 {
                    "plainClVarLoose"
                } else if r < 0.0 {
                    "plainClVarOpposite"
                } else {
                    "plainClVarClose"
                };
                said.push(m(key, &[("a", an.clone()), ("b", bn.clone())]));
                details.push(m("detailsClClosest", &[("a", an), ("b", bn), ("r", num("sig6", r))]));
            }
        }
        // Each member of a group with how far it moves with the others there, on average: below
        // 0.3 it is in the group only because the cut put it somewhere.
        let r = |a: usize, b: usize| {
            let v = value["correlations"][a - 1][b - 1].as_f64().unwrap_or(0.0);
            if distance == "absolute" { v.abs() } else { v }
        };
        let mut strays: Vec<(usize, f64)> = Vec::new();
        let mut together = false;
        for g in groups.iter().filter(|g| g.len() >= 2) {
            let mut core = 0;
            for &a in g {
                let mean = g.iter().filter(|&&b| b != a).map(|&b| r(a, b)).sum::<f64>() / (g.len() - 1) as f64;
                if mean < STRAY {
                    strays.push((a, mean));
                } else {
                    core += 1;
                }
            }
            together |= core >= 2;
        }
        strays.sort_unstable_by_key(|s| s.0);
        match strays[..] {
            [] => {}
            [(a, mean)] => said.push(m("plainClVarStray", &[("name", json!(item_name(meta, a))), ("r", num("fixed2", mean))])),
            _ => said.push(m("plainClVarStrays", &[("names", list(strays.iter().map(|s| json!(item_name(meta, s.0))).collect()))])),
        }
        if left > 0 {
            said.push(m("plainClLeftOut", &[("count", num("count", left as f64))]));
        }
        if k > 1 {
            said.push(p("plainClCaution"));
        }
        plain.push(join(said));
        plain.push(p(if !together {
            "plainClNextVarNone"
        } else if strays.is_empty() {
            "plainClNextVar"
        } else {
            "plainClNextVarStrays"
        }));
    } else {
        // The question, and how the measurements were weighed.
        let mut first =
            vec![m("plainClAskObs", &[("n", num("count", n)), ("p", num("count", pcount)), ("names", name_list.clone())]), p("plainClHow")];
        let sds = numbers(&value["sds"]);
        if meta["standardize"].as_bool() == Some(true) {
            first.push(p("plainClStandardized"));
        } else if !distance.contains("earson") && sds.len() == names.len() && sds.iter().all(|s| s.is_finite() && *s > 0.0) {
            let (big, small) =
                (0..sds.len()).fold((0, 0), |(b, s), j| (if sds[j] > sds[b] { j } else { b }, if sds[j] < sds[s] { j } else { s }));
            let ratio = sds[big] / sds[small];
            if ratio >= 10.0 {
                first.push(m(
                    "plainClUnits",
                    &[("big", json!(names[big])), ("ratio", num("count", ratio.round())), ("small", json!(names[small]))],
                ));
            }
        }
        plain.push(join(first));

        // The groups, each by the measurements it runs high or low on.
        let mut said = Vec::new();
        if k == 1 {
            said.push(m("plainClOneGroup", &[("n", num("count", n))]));
        } else if k as f64 == n {
            said.push(p("plainClEveryAlone"));
        } else {
            said.push(m("plainClGroups", &[("k", num("count", k as f64))]));
            let grand = numbers(&value["grandMeans"]);
            for (g, ids) in groups.iter().enumerate() {
                let means = numbers(&value["means"][g]);
                let mut high = Vec::new();
                let mut low = Vec::new();
                for j in 0..names.len().min(means.len()).min(grand.len()).min(sds.len()) {
                    let z = (means[j] - grand[j]) / sds[j];
                    if z >= 0.5 {
                        high.push((z, j));
                    } else if z <= -0.5 {
                        low.push((-z, j));
                    }
                }
                let named = |mut items: Vec<(f64, usize)>| {
                    items.sort_by(|a, b| b.0.total_cmp(&a.0));
                    list(items.iter().take(3).map(|(_, j)| json!(names[*j])).collect())
                };
                let who = if ids.len() == 1 { m("plainClAlone", &[("name", json!(item_name(meta, ids[0])))]) } else { members(meta, ids) };
                let values = [("g", num("count", (g + 1) as f64)), ("members", who)];
                said.push(match (high.is_empty(), low.is_empty()) {
                    (false, false) => {
                        m("plainClGroupHighLow", &[values[0].clone(), values[1].clone(), ("high", named(high)), ("low", named(low))])
                    }
                    (false, true) => m("plainClGroupHigh", &[values[0].clone(), values[1].clone(), ("high", named(high))]),
                    (true, false) => m("plainClGroupLow", &[values[0].clone(), values[1].clone(), ("low", named(low))]),
                    (true, true) => m("plainClGroupMiddle", &values),
                });
            }
        }
        plain.push(join(said));

        // How clear the cut is, and where the tree itself would cut.
        let mut said = Vec::new();
        if k > 1
            && (k as f64) < n
            && monotone
            && let (Some(inside), Some(next)) = (done.checked_sub(1).and_then(height), height(done))
        {
            let values = [("inside", num("sig6", inside)), ("next", num("sig6", next))];
            said.push(m(if next >= 2.0 * inside { "plainClClear" } else { "plainClClose" }, &values));
        }
        if monotone && steps.len() >= 3 {
            // The largest rise from one join to the next, past the first join.
            let mut best: Option<(usize, f64)> = None;
            for i in 1..steps.len() {
                if let (Some(a), Some(b)) = (height(i - 1), height(i))
                    && best.is_none_or(|(_, gap)| b - a > gap)
                {
                    best = Some((i, b - a));
                }
            }
            if let Some((i, _)) = best {
                let from = n as usize - i;
                if from != k && from > 1 {
                    said.push(m("plainClJump", &[("from", num("count", from as f64)), ("to", num("count", (from - 1) as f64))]));
                }
            }
        }
        if !monotone {
            said.push(p("plainClCrossing"));
        }
        if left > 0 {
            said.push(m("plainClLeftOut", &[("count", num("count", left as f64))]));
        }
        said.push(p("plainClCaution"));
        plain.push(join(said));
        plain.push(p("plainClNextObs"));
    }

    // The details.
    let dmax = value["dMax"].as_f64().unwrap_or(f64::NAN);
    details.insert(
        0,
        if variables {
            m(
                "detailsClMethodVar",
                &[
                    ("p", num("count", pcount)),
                    ("names", name_list.clone()),
                    ("n", num("count", n)),
                    ("distance", distance_name(distance)),
                    ("linkage", linkage_name(linkage)),
                    ("dmax", num("count", dmax)),
                ],
            )
        } else {
            m(
                "detailsClMethodObs",
                &[
                    ("n", num("count", n)),
                    ("p", num("count", pcount)),
                    ("names", name_list),
                    ("standardized", p(if meta["standardize"].as_bool() == Some(true) { "detailsClStandardized" } else { "detailsClRaw" })),
                    ("distance", distance_name(distance)),
                    ("linkage", linkage_name(linkage)),
                    ("dmax", num("sig6", dmax)),
                ],
            )
        },
    );
    details.push(p("detailsClRecursion"));
    details.push(p("detailsClTies"));
    let partition_values =
        [("k", num("count", k as f64)), ("done", num("count", done as f64)), ("steps", num("count", steps.len() as f64))];
    match meta["similarity"].as_f64().filter(|_| meta["partition"].as_str() == Some("similarity")) {
        Some(level) => {
            let mut values = partition_values.to_vec();
            values.push(("level", num("sig6", level)));
            details.push(m("detailsClPartitionSimilarity", &values));
        }
        None => details.push(m("detailsClPartitionClusters", &partition_values)),
    }
    if !variables {
        details.push(m(
            "detailsClWss",
            &[
                ("units", p(if meta["standardize"].as_bool() == Some(true) { "detailsClUnitsStandardized" } else { "detailsClUnitsRaw" })),
                ("distance", distance_name(distance)),
            ],
        ));
        if ["ward", "centroid", "median"].contains(&linkage) && distance != "squaredEuclidean" {
            details.push(m("detailsClNotSquared", &[("distance", distance_name(distance))]));
        }
    }
    if !monotone {
        details.push(p("detailsClInversion"));
    }
    if left > 0 {
        details.push(m("detailsClLeftOut", &[("count", num("count", left as f64))]));
    }
    details.push(p("detailsClReference"));
    (plain, details)
}
