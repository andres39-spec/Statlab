//! In plain words and The details for the multi-vari chart and the variability chart (P5), with
//! the words of their tables, readings, charts and glossary.

use serde_json::{Value, json};

use super::{join, list, m, num, p};
use crate::scripts::multi_vari::{error_name, family_name, term_name};

words! {
    // The tables, readings, chart and glossary.
    mvWithin: "Within cells", "Dentro de las celdas";
    mvWithinOf: "{inner} (within {outer})", "{inner} (dentro de {outer})";
    mvAtEachOf: "{inner} at each {outer}", "{inner} en cada {outer}";
    mvFamilies: "Families of variation: the average range of the means at each level", "Familias de variación: el rango promedio de las medias en cada nivel";
    mvFamiliesMedian: "Families of variation: the average range of the medians at each level", "Familias de variación: el rango promedio de las medianas en cada nivel";
    mvFamily: "Family", "Familia";
    mvRange: "Average range", "Rango promedio";
    mvGroups: "Groups", "Grupos";
    mvTotal: "Total", "Total";
    mvComponentsNested: "Variance components (nested random effects)", "Componentes de varianza (efectos aleatorios anidados)";
    mvComponentsCrossed: "Variance components (crossed random effects)", "Componentes de varianza (efectos aleatorios cruzados)";
    mvSource: "Source", "Fuente";
    mvDf: "DF", "GL";
    mvSs: "SS", "SC";
    mvMs: "MS", "CM";
    mvComponent: "Variance component", "Componente de varianza";
    mvShare: "% of total", "% del total";
    mvSd: "StDev", "Desv.Est.";
    mvN: "N", "N";
    mvCellMean: "Mean", "Media";
    mvCellMedian: "Median", "Mediana";
    mvMin: "Minimum", "Mínimo";
    mvMax: "Maximum", "Máximo";
    mvCells: "Cells", "Celdas";
    mvOverall: "N = {n} values in {cells} cells; overall mean = {mean}.", "N = {n} valores en {cells} celdas; media general = {mean}.";
    mvOverallSd: "Standard deviation of all the values = {sd}.", "Desviación estándar de todos los valores = {sd}.";
    mvMissingUnbalanced: "The cells or groups do not all hold the same number of values, so no variance components are given; the families are compared by their ranges.", "Las celdas o los grupos no tienen todos el mismo número de valores, así que no se dan componentes de varianza; las familias se comparan por sus rangos.";
    mvMissingNotCrossed: "Not every combination of the factors' levels has values, so the crossed model's variance components are not given; the nested model may fit these data.", "No todas las combinaciones de los niveles de los factores tienen valores, así que no se dan los componentes de varianza del modelo cruzado; el modelo anidado puede ajustarse a estos datos.";
    mvMissingNoError: "No combination of levels repeats, so nothing is left to measure the error by and no variance components are given.", "Ninguna combinación de niveles se repite, así que no queda nada con qué medir el error y no se dan componentes de varianza.";
    mvNegative: "A variance component estimated below 0 is shown as 0.", "Un componente de varianza estimado por debajo de 0 se muestra como 0.";
    mvTitle: "Multi-vari chart of {name}", "Gráfica multi-vari de {name}";
    mvVariabilityTitle: "Variability chart of {name}", "Gráfica de variabilidad de {name}";
    mvLineMean: "Means of {name}", "Medias de {name}";
    mvLineMedian: "Medians of {name}", "Medianas de {name}";
    mvLineSd: "Standard deviation of each cell", "Desviación estándar de cada celda";
    mvSdAxis: "StDev", "Desv.Est.";
    mvReferenceMedian: "Overall median", "Mediana general";
    mvReferencePooled: "Pooled StDev", "Desv.Est. combinada";
    mvFamilyTerm: "Family of variation", "Familia de variación";
    mvComponentTerm: "Variance component", "Componente de varianza";
    glossaryMvFamily: "the variation from one level of a factor to the next within the same level of the factor above it (Seder's positional, cyclical and temporal families); its size here is the range of those levels' centers, averaged over the groups.", "la variación de un nivel de un factor al siguiente dentro del mismo nivel del factor de arriba (las familias posicional, cíclica y temporal de Seder); su tamaño aquí es el rango de los centros de esos niveles, promediado sobre los grupos.";
    glossaryMvComponent: "the part of the total variance a source contributes, when each factor's levels are taken as a random sample of the levels it could have; the components add up to the total.", "la parte de la varianza total que aporta una fuente, cuando los niveles de cada factor se toman como una muestra al azar de los niveles que podría tener; los componentes suman el total.";

    // In plain words.
    plainMvAsk: "You asked where the changes in {response} come from: {n} values sorted by {factors}, from the largest grouping to the smallest.", "Preguntaste de dónde vienen los cambios en {response}: {n} valores ordenados por {factors}, de la agrupación más grande a la más pequeña.";
    plainVcAsk: "You asked how {response} varies from one group to another: {n} values sorted by {factors}.", "Preguntaste cómo varía {response} de un grupo a otro: {n} valores ordenados por {factors}.";
    plainMvChart: "On the chart, each dot is one value and each slot one level of {inner}; the lines join the {what} at each level, so the widest swings show which kind of change matters most.", "En la gráfica, cada punto es un valor y cada espacio un nivel de {inner}; las líneas unen los {what} en cada nivel, así que las oscilaciones más amplias muestran qué tipo de cambio importa más.";
    plainVcChart: "On the chart, each dot is one value and each slot one combination of levels; the solid line joins each combination's average and the dashed lines mark the average of each level of {outer}.", "En la gráfica, cada punto es un valor y cada espacio una combinación de niveles; la línea continua une el promedio de cada combinación y las líneas punteadas marcan el promedio de cada nivel de {outer}.";
    plainVcChartOne: "On the chart, each dot is one value and each slot one level of {inner}; the line joins each level's average.", "En la gráfica, cada punto es un valor y cada espacio un nivel de {inner}; la línea une el promedio de cada nivel.";
    plainVcSdChart: "Below it, a second panel shows how far each combination's values typically sit from their own average.", "Debajo, un segundo panel muestra a qué distancia suelen quedar los valores de cada combinación de su propio promedio.";
    plainMvAverages: "averages", "promedios";
    plainMvMiddles: "middle values (half the values above, half below)", "valores del medio (la mitad de los valores arriba y la mitad abajo)";
    plainMvTop: "The {what} of the levels of {factor} span {range}.", "Los {what} de los niveles de {factor} abarcan {range}.";
    plainMvInner: "Within the same level of {outer}, the {what} of the levels of {inner} differ by {range} on average.", "Dentro del mismo nivel de {outer}, los {what} de los niveles de {inner} difieren en {range} en promedio.";
    plainMvCells: "Values that share every level differ by {range} on average.", "Los valores que comparten todos los niveles difieren en {range} en promedio.";
    plainMvShares: "Splitting the spread of all the values into where it comes from: {list}.", "Al repartir la dispersión de todos los valores según de dónde viene: {list}.";
    plainMvShareItem: "{name} {pct}%", "{name} {pct}%";
    plainMvDroppedOne: "{list} has only one level in these data, or one level within each group above it, so no change can come from it here and it is left out of the shares.", "{list} tiene un solo nivel en estos datos, o un solo nivel dentro de cada grupo de arriba, así que aquí no puede venir ningún cambio de ahí y queda fuera del reparto.";
    plainMvDroppedMany: "{list} each have only one level in these data, or one level within each group above them, so no change can come from them here and they are left out of the shares.", "{list} tienen cada uno un solo nivel en estos datos, o un solo nivel dentro de cada grupo de arriba, así que aquí no puede venir ningún cambio de ahí y quedan fuera del reparto.";
    plainMvLargest: "The largest share, {pct}%, comes from {family}: look there first.", "La parte más grande, {pct}%, viene de {family}: busca ahí primero.";
    plainMvLargestRange: "Judged by these ranges, the largest swing comes from {family}: look there first.", "A juzgar por estos rangos, la mayor oscilación viene de {family}: busca ahí primero.";
    plainMvRangesUnbalanced: "The groups do not all hold the same number of values, so the sources are compared by their ranges alone, a rougher guide.", "Los grupos no tienen todos el mismo número de valores, así que las fuentes se comparan solo por sus rangos, una guía más burda.";
    plainMvRangesNotCrossed: "Not every combination of the levels was measured, so the sources are compared by their ranges alone, a rougher guide.", "No se midieron todas las combinaciones de niveles, así que las fuentes se comparan solo por sus rangos, una guía más burda.";
    plainMvRangesNoRepeat: "No combination of levels was measured more than once, so the sources are compared by their ranges alone, a rougher guide.", "Ninguna combinación de niveles se midió más de una vez, así que las fuentes se comparan solo por sus rangos, una guía más burda.";
    plainMvFrom: "differences between the levels of {factor}", "diferencias entre los niveles de {factor}";
    plainMvFromWithin: "differences between the levels of {inner} within the same level of {outer}", "diferencias entre los niveles de {inner} dentro del mismo nivel de {outer}";
    plainMvFromCells: "differences between values that share every level", "diferencias entre valores que comparten todos los niveles";
    plainMvFromCrossed: "the way {names} combine, where how much one moves the result depends on the others", "la forma en que se combinan {names}, donde cuánto mueve uno el resultado depende de los otros";
    plainMvNextTop: "Next: find what changes between the levels of {factor}, such as a setting, a material, a shift or the time of day, and test it; the smaller sources can wait until this one is understood.", "Siguiente paso: encuentra qué cambia entre los niveles de {factor}, como un ajuste, un material, un turno o la hora del día, y pruébalo; las fuentes más pequeñas pueden esperar hasta entender esta.";
    plainMvNextInner: "Next: find what differs between the levels of {inner} within the same level of {outer}; from one unit to the next, that is often the material or how each one was set up.", "Siguiente paso: encuentra qué difiere entre los niveles de {inner} dentro del mismo nivel de {outer}; de una unidad a la siguiente, suele ser el material o cómo se preparó cada una.";
    plainMvNextWithin: "Next: the biggest changes are inside the smallest grouping, so look at what differs between values that share every level, such as the position on the part or the measuring itself; a gage study tells whether the measuring is part of it.", "Siguiente paso: los cambios más grandes están dentro de la agrupación más pequeña, así que busca qué difiere entre valores que comparten todos los niveles, como la posición en la pieza o la medición misma; un estudio del sistema de medición dice si la medición es parte de ello.";
    plainMvNextCrossed: "Next: look at the chart where the lines are not parallel, and study those factors together, since the effect of one depends on the level of the other.", "Siguiente paso: mira en la gráfica dónde las líneas no son paralelas y estudia esos factores juntos, ya que el efecto de uno depende del nivel del otro.";
    plainMvFew: "With only {n} values, these shares can move a lot from one study to the next; collect more before acting on a small difference.", "Con solo {n} valores, estas partes pueden moverse mucho de un estudio a otro; reúne más antes de actuar por una diferencia pequeña.";
    plainVcSpreadCells: "The combination with the widest scatter is {worst}, where values typically sit {high} from their own average, against {low} in {best}.", "La combinación con la mayor dispersión es {worst}, donde los valores suelen quedar a {high} de su propio promedio, frente a {low} en {best}.";
    plainVcSpreadUneven: "That is a big difference: something about {worst} makes its values less steady, so check it first.", "Esa es una diferencia grande: algo en {worst} hace sus valores menos estables, así que revísalo primero.";
    plainVcSpreadEven: "The combinations scatter about as much as each other.", "Las combinaciones se dispersan más o menos lo mismo entre sí.";
    plainVcSpreadFew: "With only {n} values in some combinations, a gap this size between the steadiest and the least steady can come from luck alone; measure more before blaming one combination.", "Con solo {n} valores en algunas combinaciones, una diferencia de este tamaño entre la más estable y la menos estable puede venir solo del azar; mide más antes de culpar a una combinación.";
    plainMvPath: "{list}", "{list}";
    plainMvTogether: "{names} together", "{names} juntos";

    // The details.
    detailsMvMethod: "Multi-vari chart of {response}: {n} values in {cells} cells of {factors}, each factor nested in the one before it; the chart joins the {center} of each group across its children at every level.", "Gráfica multi-vari de {response}: {n} valores en {cells} celdas de {factors}, cada factor anidado en el anterior; la gráfica une la {center} de cada grupo a través de sus hijos en cada nivel.";
    detailsVcMethod: "Variability chart of {response}: {n} values in {cells} cells of {factors}; each cell's mean and standard deviation, about the overall x̄ = {mean}.", "Gráfica de variabilidad de {response}: {n} valores en {cells} celdas de {factors}; la media y la desviación estándar de cada celda, alrededor de la media general x̄ = {mean}.";
    detailsMvCenterMean: "mean", "media";
    detailsMvCenterMedian: "median", "mediana";
    detailsMvFamilies: "Families of variation, each the range of the children's centers within a group of the level above, averaged over the groups with two or more (and within the cells, the average range of the cells with 2 values or more): {list}.", "Familias de variación, cada una el rango de los centros de los hijos dentro de un grupo del nivel de arriba, promediado sobre los grupos con dos o más (y dentro de las celdas, el rango promedio de las celdas con 2 valores o más): {list}.";
    detailsMvFamilyItem: "{name} R̄ = {range} (groups: {groups})", "{name} R̄ = {range} (grupos: {groups})";
    detailsMvComponents: "Variance components by the {model} random-effects analysis of variance on balanced data: each term's effects are its cell means less the effects of the terms inside it, SS = Σ e² over the values, MS = SS/DF, and the components solve E(MS_T) = σ²_e + Σ_{U ⊇ T} (N/c_U)·σ²_U, c_U the cells of U; the total is {total}: {list}.", "Componentes de varianza por el análisis de varianza de efectos aleatorios {model} con datos balanceados: los efectos de cada término son sus medias de celda menos los efectos de los términos dentro de él, SC = Σ e² sobre los valores, CM = SC/GL, y los componentes resuelven E(CM_T) = σ²_e + Σ_{U ⊇ T} (N/c_U)·σ²_U, c_U las celdas de U; el total es {total}: {list}.";
    detailsMvModelNested: "nested", "anidados";
    detailsMvModelCrossed: "crossed", "cruzados";
    detailsMvComponentItem: "{name} σ̂² = {variance} ({pct}%)", "{name} σ̂² = {variance} ({pct}%)";
    detailsMvNegative: "Estimated below 0 and shown as 0: {list}. A mean square smaller than the terms within it explain is a sign that the source adds nothing measurable.", "Estimados por debajo de 0 y mostrados como 0: {list}. Un cuadrado medio menor de lo que explican los términos dentro de él es señal de que la fuente no agrega nada medible.";
    detailsMvNegativeItem: "{name} ({estimate})", "{name} ({estimate})";
    detailsMvNoComponentsUnbalanced: "The cells or groups are unbalanced, so the components, whose expected mean squares above hold for balanced data, are not given.", "Las celdas o los grupos no están balanceados, así que no se dan los componentes, cuyos cuadrados medios esperados arriba valen para datos balanceados.";
    detailsMvNoComponentsNotCrossed: "Some combinations of the levels are empty, so the crossed model cannot be fitted; the nested model needs only each factor's levels within the one before it.", "Algunas combinaciones de niveles están vacías, así que no se puede ajustar el modelo cruzado; el modelo anidado solo necesita los niveles de cada factor dentro del anterior.";
    detailsMvNoComponentsNoError: "With one value a cell and no degrees of freedom left for the error, the components cannot be separated from it.", "Con un valor por celda y sin grados de libertad para el error, los componentes no se pueden separar de él.";
    detailsMvDropped: "Left out of the model, with 0 degrees of freedom (one level, or one level within each group of the factor before it, and the interactions it enters), so no mean square: {list}.", "Fuera del modelo, con 0 grados de libertad (un solo nivel, o un solo nivel dentro de cada grupo del factor anterior, y las interacciones en que entra), así que sin cuadrado medio: {list}.";
    detailsMvErrorTerm: "With one value a cell, the deepest term, {name}, stands in for the error.", "Con un valor por celda, el término más profundo, {name}, hace las veces del error.";
    detailsMvReference: "Multi-vari charts follow Seder (\"Diagnosis with Diagrams\", Industrial Quality Control, 1950), as Keki and Adi Bhote's World Class Quality (2nd ed., 2000) uses them to narrow a dominant-cause search to one family; the variance components follow Searle, Casella and McCulloch, Variance Components (1992), ch. 4, every factor random.", "Las gráficas multi-vari siguen a Seder (\"Diagnosis with Diagrams\", Industrial Quality Control, 1950), como World Class Quality de Keki y Adi Bhote (2.ª ed., 2000) las usa para acotar la búsqueda de la causa dominante a una familia; los componentes de varianza siguen a Searle, Casella y McCulloch, Variance Components (1992), cap. 4, con todos los factores aleatorios.";
    detailsVcReference: "Variability charts plot each cell's values under the levels of nested or crossed factors; the components follow Searle, Casella and McCulloch, Variance Components (1992), ch. 4, and Montgomery, Design and Analysis of Experiments (8th ed.), sections 13.4 and 14.1, every factor random.", "Las gráficas de variabilidad grafican los valores de cada celda bajo los niveles de factores anidados o cruzados; los componentes siguen a Searle, Casella y McCulloch, Variance Components (1992), cap. 4, y a Montgomery, Design and Analysis of Experiments (8.ª ed.), secciones 13.4 y 14.1, con todos los factores aleatorios.";
}

/// Which source is largest, and how In plain words names it ("differences between the levels of
/// Hour") and says what to do next.
enum Largest {
    /// A factor's own levels: the outermost family, or a crossed factor's main effect.
    Factor(usize),
    /// A nested family at a depth of 1 or more.
    Family(usize),
    /// The spread within the cells.
    Within,
    /// A crossed term of several factors.
    Crossed(Vec<usize>),
}

fn from_message(largest: &Largest, factors: &[String]) -> Value {
    match largest {
        Largest::Factor(f) => m("plainMvFrom", &[("factor", json!(factors[*f]))]),
        Largest::Family(depth) => m("plainMvFromWithin", &[("inner", json!(factors[*depth])), ("outer", json!(factors[depth - 1]))]),
        Largest::Within => p("plainMvFromCells"),
        Largest::Crossed(term) => m("plainMvFromCrossed", &[("names", list(term.iter().map(|&f| json!(factors[f])).collect()))]),
    }
}

fn next_message(largest: &Largest, factors: &[String]) -> Value {
    match largest {
        Largest::Factor(f) => m("plainMvNextTop", &[("factor", json!(factors[*f]))]),
        Largest::Family(depth) => m("plainMvNextInner", &[("inner", json!(factors[*depth])), ("outer", json!(factors[depth - 1]))]),
        Largest::Within => p("plainMvNextWithin"),
        Largest::Crossed(_) => p("plainMvNextCrossed"),
    }
}

/// A source's name in plain words: a crossed term of several factors as those factors together.
fn plain_term(term: &[usize], factors: &[String], nested: bool) -> Value {
    if !nested && term.len() > 1 {
        m("plainMvTogether", &[("names", list(term.iter().map(|&f| json!(factors[f])).collect()))])
    } else {
        term_name(term, factors, nested)
    }
}

fn term_of(source: &Value) -> Option<Vec<usize>> {
    source["term"].as_array().map(|term| term.iter().filter_map(|f| f.as_u64().map(|f| f as usize)).collect())
}

/// The multi-vari chart or the variability chart.
pub fn variation_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let factors: Vec<String> = meta["factors"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(str::to_owned)).collect();
    let levels: Vec<Vec<String>> = meta["levels"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|names| names.as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect())
        .collect();
    let variability = meta["kind"].as_str() == Some("variability");
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let k = factors.len().max(1);
    let n = value["n"].as_f64().unwrap_or(0.0);
    let cells = value["cells"].as_array().cloned().unwrap_or_default();
    let families = value["families"].as_array().cloned().unwrap_or_default();
    let components = &value["components"];
    let nested = components["model"].as_str() != Some("crossed");
    let median = value["center"].as_str() == Some("median");
    let names = list(factors.iter().map(|f| json!(f)).collect());
    let stat = |x: &Value| num("stat", x.as_f64().unwrap_or(f64::NAN));
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    if factors.is_empty() {
        return (plain, details);
    }

    // The question and the chart.
    let ask = m(
        if variability { "plainVcAsk" } else { "plainMvAsk" },
        &[("response", response.clone()), ("n", num("count", n)), ("factors", names.clone())],
    );
    let what = p(if median { "plainMvMiddles" } else { "plainMvAverages" });
    let chart = if !variability {
        m("plainMvChart", &[("inner", json!(factors[k - 1])), ("what", what.clone())])
    } else if k >= 2 {
        m("plainVcChart", &[("outer", json!(factors[0]))])
    } else {
        m("plainVcChartOne", &[("inner", json!(factors[0]))])
    };
    let mut first = vec![ask, chart];
    if variability && meta["sdChart"].as_bool() == Some(true) {
        first.push(p("plainVcSdChart"));
    }
    plain.push(join(first));

    // The families by their ranges.
    let mut said = Vec::new();
    for (depth, family) in families.iter().enumerate() {
        if family["range"].is_null() {
            continue;
        }
        said.push(if depth == 0 {
            m("plainMvTop", &[("what", what.clone()), ("factor", json!(factors[0])), ("range", stat(&family["range"]))])
        } else {
            m(
                "plainMvInner",
                &[
                    ("outer", json!(factors[depth - 1])),
                    ("what", what.clone()),
                    ("inner", json!(factors[depth])),
                    ("range", stat(&family["range"])),
                ],
            )
        });
    }
    if !value["within"].is_null() {
        said.push(m("plainMvCells", &[("range", stat(&value["within"]))]));
    }
    if !said.is_empty() {
        plain.push(join(said));
    }

    // The largest source: by the components where there are some, else by the ranges.
    let mut said = Vec::new();
    let largest = if components.is_object() {
        let mut sources: Vec<(Option<Vec<usize>>, f64, Value)> = components["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| (term_of(s), s["share"].as_f64().unwrap_or(0.0), plain_term(&term_of(s).unwrap_or_default(), &factors, nested)))
            .collect();
        let error = &components["error"];
        sources.push((term_of(error), error["share"].as_f64().unwrap_or(0.0), error_name(error, &factors, nested)));
        let items: Vec<Value> = sources
            .iter()
            .map(|(_, share, name)| m("plainMvShareItem", &[("name", name.clone()), ("pct", num("fixed2", share * 100.0))]))
            .collect();
        said.push(m("plainMvShares", &[("list", list(items))]));
        // The factors with one level, left out: in the crossed model each alone (its interactions
        // go with it), in the nested one the innermost factor of each term.
        let mut alone: Vec<usize> = components["dropped"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|term| {
                let term: Vec<usize> = term.as_array()?.iter().filter_map(|f| f.as_u64().map(|f| f as usize)).collect();
                if nested { term.last().copied() } else { (term.len() == 1).then(|| term[0]) }
            })
            .collect();
        alone.dedup();
        if !alone.is_empty() {
            said.push(m(
                if alone.len() == 1 { "plainMvDroppedOne" } else { "plainMvDroppedMany" },
                &[("list", list(alone.iter().map(|&f| json!(factors[f])).collect()))],
            ));
        }
        let best = sources.iter().enumerate().fold(0, |best, (i, s)| if s.1 > sources[best].1 { i } else { best });
        let (term, share, _) = &sources[best];
        let largest = match term {
            None => Largest::Within,
            Some(term) if term.len() == 1 => Largest::Factor(term[0]),
            Some(term) if nested => Largest::Family(term.len() - 1),
            Some(term) => Largest::Crossed(term.clone()),
        };
        said.push(m("plainMvLargest", &[("pct", num("fixed2", share * 100.0)), ("family", from_message(&largest, &factors))]));
        Some(largest)
    } else {
        said.push(p(match value["missing"].as_str() {
            Some("notCrossed") => "plainMvRangesNotCrossed",
            Some("noError") => "plainMvRangesNoRepeat",
            _ => "plainMvRangesUnbalanced",
        }));
        let mut best: Option<(Largest, f64)> = None;
        for (depth, family) in families.iter().enumerate() {
            if let Some(range) = family["range"].as_f64().filter(|r| best.as_ref().is_none_or(|(_, b)| r > b)) {
                best = Some((if depth == 0 { Largest::Factor(0) } else { Largest::Family(depth) }, range));
            }
        }
        if let Some(range) = value["within"].as_f64().filter(|r| best.as_ref().is_none_or(|(_, b)| r > b)) {
            best = Some((Largest::Within, range));
        }
        best.map(|(largest, _)| {
            said.push(m("plainMvLargestRange", &[("family", from_message(&largest, &factors))]));
            largest
        })
    };
    // The variability chart: the steadiest and least steady cells.
    if variability {
        let sds: Vec<(usize, f64)> = cells.iter().enumerate().filter_map(|(i, cell)| Some((i, cell["sd"].as_f64()?))).collect();
        if sds.len() >= 2 {
            let (worst, high) = sds.iter().copied().fold(sds[0], |a, b| if b.1 > a.1 { b } else { a });
            let (best, low) = sds.iter().copied().fold(sds[0], |a, b| if b.1 < a.1 { b } else { a });
            let path_name = |i: usize| -> Value {
                let path: Vec<Value> = cells[i]["path"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .filter_map(|(f, l)| levels.get(f)?.get(l.as_u64()? as usize).map(|name| json!(format!("{} {name}", factors[f]))))
                    .collect();
                m("plainMvPath", &[("list", list(path))])
            };
            if high > low {
                said.push(m(
                    "plainVcSpreadCells",
                    &[("worst", path_name(worst)), ("high", num("stat", high)), ("low", num("stat", low)), ("best", path_name(best))],
                ));
            }
            let fewest = cells.iter().filter_map(|cell| cell["n"].as_f64()).fold(f64::INFINITY, f64::min);
            said.push(if high <= 2.0 * low {
                p("plainVcSpreadEven")
            } else if fewest < 10.0 {
                m("plainVcSpreadFew", &[("n", num("count", fewest))])
            } else {
                m("plainVcSpreadUneven", &[("worst", path_name(worst))])
            });
        }
    }
    if !said.is_empty() {
        plain.push(join(said));
    }
    // What to do next.
    let mut last = Vec::new();
    if let Some(largest) = &largest {
        last.push(next_message(largest, &factors));
    }
    if n < 20.0 {
        last.push(m("plainMvFew", &[("n", num("count", n))]));
    }
    if !last.is_empty() {
        plain.push(join(last));
    }

    // The details.
    details.push(if variability {
        m(
            "detailsVcMethod",
            &[
                ("response", response.clone()),
                ("n", num("count", n)),
                ("cells", num("count", cells.len() as f64)),
                ("factors", names.clone()),
                ("mean", stat(&value["mean"])),
            ],
        )
    } else {
        m(
            "detailsMvMethod",
            &[
                ("response", response.clone()),
                ("n", num("count", n)),
                ("cells", num("count", cells.len() as f64)),
                ("factors", names.clone()),
                ("center", p(if median { "detailsMvCenterMedian" } else { "detailsMvCenterMean" })),
            ],
        )
    });
    let mut items: Vec<Value> = families
        .iter()
        .enumerate()
        .filter(|(_, family)| !family["range"].is_null())
        .map(|(depth, family)| {
            m(
                "detailsMvFamilyItem",
                &[
                    ("name", family_name(depth, &factors, nested)),
                    ("range", stat(&family["range"])),
                    ("groups", num("count", family["groups"].as_f64().unwrap_or(0.0))),
                ],
            )
        })
        .collect();
    if !value["within"].is_null() {
        items.push(m(
            "detailsMvFamilyItem",
            &[
                ("name", p("mvWithin")),
                ("range", stat(&value["within"])),
                ("groups", num("count", value["withinCells"].as_f64().unwrap_or(0.0))),
            ],
        ));
    }
    if !items.is_empty() {
        details.push(m("detailsMvFamilies", &[("list", list(items))]));
    }
    if components.is_object() {
        let mut sources: Vec<&Value> = components["sources"].as_array().into_iter().flatten().collect();
        sources.push(&components["error"]);
        let named = |source: &Value, last: bool| {
            if last { error_name(source, &factors, nested) } else { term_name(&term_of(source).unwrap_or_default(), &factors, nested) }
        };
        let count = sources.len();
        let items: Vec<Value> = sources
            .iter()
            .enumerate()
            .map(|(i, source)| {
                m(
                    "detailsMvComponentItem",
                    &[
                        ("name", named(source, i + 1 == count)),
                        ("variance", num("sig6", source["variance"].as_f64().unwrap_or(f64::NAN))),
                        ("pct", num("fixed2", source["share"].as_f64().map_or(f64::NAN, |s| s * 100.0))),
                    ],
                )
            })
            .collect();
        details.push(m(
            "detailsMvComponents",
            &[
                ("model", p(if nested { "detailsMvModelNested" } else { "detailsMvModelCrossed" })),
                ("total", num("sig6", components["total"].as_f64().unwrap_or(f64::NAN))),
                ("list", list(items)),
            ],
        ));
        let negative: Vec<Value> = sources[..count - 1]
            .iter()
            .filter(|s| s["estimate"].as_f64().is_some_and(|e| e < 0.0))
            .map(|s| {
                m(
                    "detailsMvNegativeItem",
                    &[("name", named(s, false)), ("estimate", num("sig4", s["estimate"].as_f64().unwrap_or(f64::NAN)))],
                )
            })
            .collect();
        if !negative.is_empty() {
            details.push(m("detailsMvNegative", &[("list", list(negative))]));
        }
        let dropped: Vec<Value> = components["dropped"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|term| {
                let term: Vec<usize> = term.as_array().into_iter().flatten().filter_map(|f| f.as_u64().map(|f| f as usize)).collect();
                term_name(&term, &factors, nested)
            })
            .collect();
        if !dropped.is_empty() {
            details.push(m("detailsMvDropped", &[("list", list(dropped))]));
        }
        if !components["error"]["term"].is_null() {
            details.push(m("detailsMvErrorTerm", &[("name", error_name(&components["error"], &factors, nested))]));
        }
    } else {
        details.push(p(match value["missing"].as_str() {
            Some("notCrossed") => "detailsMvNoComponentsNotCrossed",
            Some("noError") => "detailsMvNoComponentsNoError",
            _ => "detailsMvNoComponentsUnbalanced",
        }));
    }
    details.push(p(if variability { "detailsVcReference" } else { "detailsMvReference" }));
    (plain, details)
}
