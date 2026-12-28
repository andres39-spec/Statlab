//! In plain words and The details for Laney's P′ and U′ charts, the Z-MR chart, the I-MR-R/S chart
//! and the zone chart (P8b), with the words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{join, m, num, p};

words! {
    // Tables and charts.
    spSummary: "Summary", "Resumen";
    spSettings: "The chart", "La gráfica";
    spItem: "Item", "Concepto";
    spValue: "Value", "Valor";
    spPlotted: "Points charted", "Puntos graficados";
    spParts: "Parts", "Partes";
    spRuns: "Runs of one part", "Corridas de una parte";
    spWeights: "Zone scores", "Puntajes de las zonas";
    spSignals: "Signals", "Señales";
    spProportionBar: "Overall proportion p̄", "Proporción global p̄";
    spRateBar: "Overall defects per unit ū", "Defectos por unidad global ū";
    spGiven: "Center line (given)", "Línea central (dada)";
    spZMovingRange: "Average moving range of the z-scores", "Rango móvil promedio de las puntuaciones z";
    spSigmaZ: "σ_z", "σ_z";
    spSigmaZGiven: "σ_z (given)", "σ_z (dada)";
    spGrandMean: "Mean", "Media";
    spMeanGiven: "Mean (given)", "Media (dada)";
    spAverageMr: "Average moving range of the means", "Rango móvil promedio de las medias";
    spSigmaMeans: "Standard deviation of the means", "Desviación estándar de las medias";
    spSigmaWithin: "Standard deviation within subgroups", "Desviación estándar dentro de subgrupos";
    spSigmaBetween: "Standard deviation between subgroups", "Desviación estándar entre subgrupos";
    spSigmaTotal: "Standard deviation, total", "Desviación estándar total";
    spSigmaGiven: "Standard deviation (given)", "Desviación estándar (dada)";
    spSigmaEstimated: "Standard deviation", "Desviación estándar";
    spPartsTable: "Each part's mean and standard deviation", "Media y desviación estándar de cada parte";
    spRunsTable: "Each run's mean and standard deviation", "Media y desviación estándar de cada corrida";
    spPart: "Part", "Parte";
    spRows: "Rows", "Filas";
    spMean: "Mean", "Media";
    spLogMean: "Mean of ln(x)", "Media de ln(x)";
    spSigmaPart: "Standard deviation", "Desviación estándar";
    spPoints: "Points", "Puntos";
    spSubgroup: "Subgroup", "Subgrupo";
    spObservation: "Observation", "Observación";
    spProportion: "Proportion", "Proporción";
    spRate: "Defects per unit", "Defectos por unidad";
    spZ: "Z", "Z";
    spMovingRange: "Moving range", "Rango móvil";
    spSubgroupMean: "Subgroup mean", "Media del subgrupo";
    spRange: "Range", "Rango";
    spStDev: "Standard deviation", "Desviación estándar";
    spScore: "Cumulative score", "Puntaje acumulado";
    spZone: "Zone", "Zona";
    spSignal: "Signal", "Señal";
    spYes: "Yes", "Sí";
    spLclOf: "LCL ({of})", "LIC ({of})";
    spUclOf: "UCL ({of})", "LSC ({of})";
    spTestsOf: "Tests failed ({of})", "Pruebas fallidas ({of})";
    spLaneyPChart: "Laney P′ chart of {name}", "Gráfica P′ de Laney de {name}";
    spLaneyUChart: "Laney U′ chart of {name}", "Gráfica U′ de Laney de {name}";
    spZChart: "Z chart of {name}", "Gráfica Z de {name}";
    spZMrChart: "Moving range of the z-scores of {name}", "Rango móvil de las puntuaciones z de {name}";
    spMeansChart: "Individuals chart of the subgroup means of {name}", "Gráfica de individuales de las medias de subgrupo de {name}";
    spMeansMrChart: "Moving range of the subgroup means of {name}", "Rango móvil de las medias de subgrupo de {name}";
    spRChart: "R chart of {name}", "Gráfica R de {name}";
    spSChart: "S chart of {name}", "Gráfica S de {name}";
    spZoneMeansChart: "Zone chart of {name}", "Gráfica de zonas de {name}";
    spScoreChart: "Cumulative zone score of {name}", "Puntaje acumulado de zonas de {name}";
    spKey: "Points past the limits or failing a test are red.", "Los puntos fuera de los límites o que fallan una prueba están en rojo.";
    spScoreKey: "Scores at or past the signal line are red.", "Los puntajes en la línea de señal o más allá están en rojo.";
    spUcl: "UCL", "LSC";
    spLcl: "LCL", "LIC";
    spCenter: "Center", "Centro";
    spSignalLine: "Signal", "Señal";
    spZero: "0", "0";
    glossarySpSigmaZ: "Laney's ratio of how much the subgroups' z-scores really vary to how much the binomial or Poisson distribution expects: the average moving range of the z-scores over d2(2) = 1.128; the limits are widened (or narrowed) by it.", "la razón de Laney entre cuánto varían de verdad las puntuaciones z de los subgrupos y cuánto espera la distribución binomial o de Poisson: el rango móvil promedio de las puntuaciones z entre d2(2) = 1.128; los límites se abren (o cierran) por ella.";
    glossarySpZ: "a value's distance from its part's mean in its part's standard deviations, so short runs of different parts share one chart about 0.", "la distancia de un valor a la media de su parte en desviaciones estándar de su parte, así que corridas cortas de partes distintas comparten una gráfica alrededor de 0.";
    glossarySpBetween: "the part of the subgroup means' variation that the variation within subgroups does not explain: √(σ̂²_x̄ − σ̂²_within·mean(1/nᵢ)), 0 when negative.", "la parte de la variación de las medias de subgrupo que la variación dentro de subgrupos no explica: √(σ̂²_x̄ − σ̂²_dentro·media(1/nᵢ)), 0 cuando es negativa.";
    glossarySpZone: "the band a point falls in, counted in standard errors from the center line: 1 within one, 2 within two, 3 within three and 4 beyond; each zone gives the point its score.", "la banda en que cae un punto, contada en errores estándar desde la línea central: 1 dentro de uno, 2 dentro de dos, 3 dentro de tres y 4 más allá; cada zona le da al punto su puntaje.";
    // Readings.
    spReadNone: "No point is past its limits or fails a test.", "Ningún punto está fuera de sus límites ni falla una prueba.";
    spReadBeyond: "{chart}: past the limits at {list}.", "{chart}: fuera de los límites en {list}.";
    spReadTest: "{chart}: test {test} fails at {list}.", "{chart}: la prueba {test} falla en {list}.";
    spReadSignals: "The cumulative score signals at {list}.", "El puntaje acumulado señala en {list}.";
    spReadNoSignal: "The cumulative score never reaches the signal line.", "El puntaje acumulado nunca llega a la línea de señal.";
    spListMore: "{list} and {more} more", "{list} y {more} más";
    // In plain words.
    plainSpLaneyP: "This control chart follows {name}, the share of items found defective in each sample, in the order the samples were taken.", "Esta gráfica de control sigue {name}, la parte de piezas defectuosas de cada muestra, en el orden en que se tomaron las muestras.";
    plainSpLaneyU: "This control chart follows {name}, the defects found per unit in each sample, in the order the samples were taken.", "Esta gráfica de control sigue {name}, los defectos por unidad de cada muestra, en el orden en que se tomaron las muestras.";
    plainSpLaneyWhy: "With large samples, the usual chart for counts draws its limits so close together that the normal ups and downs from one sample to the next look like trouble, so this chart measures how much the samples really move from one to the next and sets its limits from that.", "Con muestras grandes, la gráfica usual para conteos pone sus límites tan juntos que las subidas y bajadas normales de una muestra a la siguiente parecen problemas, así que esta gráfica mide cuánto se mueven de verdad las muestras de una a la siguiente y pone sus límites con eso.";
    plainSpLaneyWiden: "Its control limits, the edges of ordinary, expected variation, sit about the overall {what} of {rate} and are {factor} times as wide as the usual chart's.", "Sus límites de control, las orillas de la variación ordinaria y esperada, están alrededor de {what} global de {rate} y son {factor} veces tan anchos como los de la gráfica usual.";
    plainSpLaneyShare: "share", "la parte";
    plainSpLaneyRate: "defects per unit", "los defectos por unidad";
    plainSpLaneyWider: "The samples vary more than pure luck alone would make them, so a chart with the usual limits would raise many false alarms.", "Las muestras varían más de lo que haría la pura suerte, así que una gráfica con los límites usuales daría muchas falsas alarmas.";
    plainSpLaneyNarrower: "The samples vary less than pure luck alone would make them, so the limits are narrower than the usual chart's.", "Las muestras varían menos de lo que haría la pura suerte, así que los límites son más angostos que los de la gráfica usual.";
    plainSpZmr: "This control chart follows {name} in time order for short runs of different parts made on the same line.", "Esta gráfica de control sigue {name} en el orden en que se tomó, para corridas cortas de distintas partes hechas en la misma línea.";
    plainSpZmrHow: "Each value becomes how many typical distances it lies from its own part's average, so every part can share one chart whose center is zero.", "Cada valor se convierte en cuántas distancias típicas está del promedio de su propia parte, así que todas las partes pueden compartir una gráfica cuyo centro es cero.";
    plainSpZmrConstant: "That typical distance, the standard deviation, is the same for every part, worked out from the jumps between one value and the next within each run.", "Esa distancia típica, la desviación estándar, es la misma para todas las partes, calculada con los saltos entre un valor y el siguiente dentro de cada corrida.";
    plainSpZmrRelative: "That typical distance, the standard deviation, grows in step with each part's size, since the values are compared as ratios, and it comes from the jumps between one value and the next within each run.", "Esa distancia típica, la desviación estándar, crece junto con el tamaño de cada parte, porque los valores se comparan como proporciones, y sale de los saltos entre un valor y el siguiente dentro de cada corrida.";
    plainSpZmrParts: "That typical distance, the standard deviation, is each part's own, worked out from the jumps between one value and the next within that part's runs.", "Esa distancia típica, la desviación estándar, es la propia de cada parte, calculada con los saltos entre un valor y el siguiente dentro de las corridas de esa parte.";
    plainSpZmrRuns: "That typical distance, the standard deviation, is each run's own, worked out from the jumps between one value and the next within that run.", "Esa distancia típica, la desviación estándar, es la propia de cada corrida, calculada con los saltos entre un valor y el siguiente dentro de esa corrida.";
    plainSpZmrLimits: "Its control limits, the edges of ordinary, expected variation, sit three typical distances above and below zero, and the chart holds {parts} parts in {runs} runs.", "Sus límites de control, las orillas de la variación ordinaria y esperada, están a tres distancias típicas arriba y abajo de cero, y la gráfica tiene {parts} partes en {runs} corridas.";
    plainSpBw: "This control chart follows {name} in time order through the average of each small group of measurements taken together, and a second chart follows the spread inside each group.", "Esta gráfica de control sigue {name} en el orden en que se tomó, con el promedio de cada grupo pequeño de mediciones tomadas juntas, y una segunda gráfica sigue la dispersión dentro de cada grupo.";
    plainSpBwWhy: "The limits for the averages come from how much the averages really move from one group to the next, not from the spread inside a group, so a process whose groups differ a little by nature, such as batches or cavities, is not flagged all the time.", "Los límites de los promedios salen de cuánto se mueven de verdad los promedios de un grupo al siguiente, no de la dispersión dentro de un grupo, así que un proceso cuyos grupos difieren un poco por naturaleza, como lotes o cavidades, no se marca todo el tiempo.";
    plainSpBwNumbers: "A single measurement lies a typical distance, its standard deviation, of {within} from its group's average, while the averages move by a typical distance of {means} around their overall average of {mean}.", "Una medición suelta está a una distancia típica, su desviación estándar, de {within} del promedio de su grupo, mientras que los promedios se mueven una distancia típica de {means} alrededor de su promedio global de {mean}.";
    plainSpBwBetween: "Real differences between the groups add a typical distance of {between}, so a single measurement lies about {total} from the overall average.", "Las diferencias reales entre los grupos agregan una distancia típica de {between}, así que una medición suelta está a cerca de {total} del promedio global.";
    plainSpBwNoBetween: "The groups differ no more than the spread inside them explains, so a single measurement lies about {total} from the overall average.", "Los grupos no difieren más de lo que explica la dispersión dentro de ellos, así que una medición suelta está a cerca de {total} del promedio global.";
    plainSpZone: "This control chart follows {name} in time order and gives each point a score by how far it lies from the center of {mean}: {w1} within one typical distance, {w2} within two, {w3} within three and {w4} beyond.", "Esta gráfica de control sigue {name} en el orden en que se tomó y le da a cada punto un puntaje según qué tan lejos queda del centro de {mean}: {w1} dentro de una distancia típica, {w2} dentro de dos, {w3} dentro de tres y {w4} más allá.";
    plainSpZoneHow: "The scores add up while the points stay on one side of the center and start again when one crosses it, and a total of {w4} or more signals a change of the average.", "Los puntajes se suman mientras los puntos se quedan de un lado del centro y vuelven a empezar cuando uno cruza, y un total de {w4} o más señala un cambio del promedio.";
    plainSpZoneSd: "The typical distance of a single value from the center, its standard deviation, is {sigma}.", "La distancia típica de un valor suelto al centro, su desviación estándar, es {sigma}.";
    plainSpZoneSdGiven: "The typical distance of a single value from the center, its standard deviation, is {sigma}, as you gave it.", "La distancia típica de un valor suelto al centro, su desviación estándar, es {sigma}, como la diste.";
    plainSpZoneGroups: "Each point is the average of a small group of measurements taken together, so its typical distance is smaller than a single value's.", "Cada punto es el promedio de un grupo pequeño de mediciones tomadas juntas, así que su distancia típica es menor que la de un valor suelto.";
    plainSpNone: "No point passes the limits or forms an unusual pattern: the process shows no sign of a change beyond its ordinary ups and downs.", "Ningún punto pasa los límites ni forma un patrón raro: el proceso no muestra señal de un cambio más allá de sus subidas y bajadas ordinarias.";
    plainSpBeyond: "{count} of {points} points pass the limits, at {list}: something unusual happened there.", "{count} de {points} puntos pasan los límites, en {list}: ahí pasó algo fuera de lo común.";
    plainSpBeyondOne: "One of {points} points passes the limits, at {list}: something unusual happened there.", "Uno de {points} puntos pasa los límites, en {list}: ahí pasó algo fuera de lo común.";
    plainSpPatternOne: "One point ends a pattern that ordinary variation seldom makes, such as a long run on one side of the center: {list}.", "Un punto cierra un patrón que la variación ordinaria rara vez produce, como una racha larga de un lado del centro: {list}.";
    plainSpPattern: "{count} points end a pattern that ordinary variation seldom makes, such as a long run on one side of the center: {list}.", "{count} puntos cierran un patrón que la variación ordinaria rara vez produce, como una racha larga de un lado del centro: {list}.";
    plainSpJumps: "The jump from one point to the next is unusually large at {list}.", "El salto de un punto al siguiente es raramente grande en {list}.";
    plainSpSpread: "The spread inside the group is unusual at {list}.", "La dispersión dentro del grupo es rara en {list}.";
    plainSpZoneNone: "No total reaches {w4}: there is no sign that the average has moved.", "Ningún total llega a {w4}: no hay señal de que el promedio se haya movido.";
    plainSpZoneSignals: "The total reaches {w4} at {count} points, the first at {first}: the average most likely moved there.", "El total llega a {w4} en {count} puntos, el primero en {first}: lo más probable es que el promedio se haya movido ahí.";
    plainSpZoneSignal: "The total reaches {w4} at one point, {first}: the average most likely moved there.", "El total llega a {w4} en un punto, {first}: lo más probable es que el promedio se haya movido ahí.";
    plainSpNextQuiet: "Next: keep adding new points to the chart with these limits.", "Siguiente paso: sigue agregando puntos nuevos a la gráfica con estos límites.";
    plainSpNextAct: "Next: find what was different at those points, such as a batch of material, a setting, a tool or a person, fix it, and chart again.", "Siguiente paso: busca qué fue distinto en esos puntos, como un lote de material, un ajuste, una herramienta o una persona, corrígelo y vuelve a hacer la gráfica.";
    // The details.
    detailsSpLaneyP: "Laney P′ chart: p̄ = {rate}, zᵢ = (pᵢ − p̄)/σ_pᵢ with σ_pᵢ = √(p̄(1 − p̄)/nᵢ), σ_z = MR̄/d2(2) = {mr}/1.12838 = {sigmaZ}, and limits p̄ ± 3·σ_pᵢ·σ_z, between 0 and 1 (Laney, \"Improved control charts for attributes\", Quality Engineering 14, 2002).", "Gráfica P′ de Laney: p̄ = {rate}, zᵢ = (pᵢ − p̄)/σ_pᵢ con σ_pᵢ = √(p̄(1 − p̄)/nᵢ), σ_z = MR̄/d2(2) = {mr}/1.12838 = {sigmaZ}, y límites p̄ ± 3·σ_pᵢ·σ_z, entre 0 y 1 (Laney, \"Improved control charts for attributes\", Quality Engineering 14, 2002).";
    detailsSpLaneyU: "Laney U′ chart: ū = {rate}, zᵢ = (uᵢ − ū)/σ_uᵢ with σ_uᵢ = √(ū/nᵢ), σ_z = MR̄/d2(2) = {mr}/1.12838 = {sigmaZ}, and limits ū ± 3·σ_uᵢ·σ_z, at least 0 (Laney, 2002).", "Gráfica U′ de Laney: ū = {rate}, zᵢ = (uᵢ − ū)/σ_uᵢ con σ_uᵢ = √(ū/nᵢ), σ_z = MR̄/d2(2) = {mr}/1.12838 = {sigmaZ}, y límites ū ± 3·σ_uᵢ·σ_z, al menos 0 (Laney, 2002).";
    detailsSpLaneyGiven: "p̄ or ū = {rate} and σ_z = {sigmaZ}, as given or from the data.", "p̄ o ū = {rate} y σ_z = {sigmaZ}, dados o de los datos.";
    detailsSpZmr: "Z-MR chart: zᵢ = (xᵢ − x̄ₚ)/σ̂ₚ for each part p, x̄ₚ its mean (or the one given); a run is a stretch of consecutive rows of one part, and the moving ranges are taken within runs, σ̂ = MR̄/d2(2). The Z chart's limits are 0 ± 3 and the moving range chart's of the z-scores d2(2) ± 3·d3(2) = 1.128 ± 3·0.8525, from 0 to 3.686.", "Gráfica Z-MR: zᵢ = (xᵢ − x̄ₚ)/σ̂ₚ para cada parte p, x̄ₚ su media (o la dada); una corrida es un tramo de filas seguidas de una parte, y los rangos móviles se toman dentro de las corridas, σ̂ = MR̄/d2(2). Los límites de la gráfica Z son 0 ± 3 y los de la de rangos móviles de las puntuaciones z d2(2) ± 3·d3(2) = 1.128 ± 3·0.8525, de 0 a 3.686.";
    detailsSpZmrConstant: "σ̂ by constant: one σ̂ from the moving ranges of every run.", "σ̂ constante: una σ̂ con los rangos móviles de todas las corridas.";
    detailsSpZmrRelative: "σ̂ relative to size: the chart works with ln(x), so σ̂ of ln(x) is one for every part and σ of x grows with its mean.", "σ̂ relativa al tamaño: la gráfica trabaja con ln(x), así que la σ̂ de ln(x) es una para todas las partes y la σ de x crece con su media.";
    detailsSpZmrParts: "σ̂ by part: each part's σ̂ from the moving ranges of its own runs.", "σ̂ por parte: la σ̂ de cada parte con los rangos móviles de sus propias corridas.";
    detailsSpZmrRuns: "σ̂ by run: each run's σ̂ from its own moving ranges, the mean still the part's.", "σ̂ por corrida: la σ̂ de cada corrida con sus propios rangos móviles, la media sigue siendo la de la parte.";
    detailsSpBw: "I-MR-R/S chart: the I chart plots each subgroup mean x̄ᵢ about x̄̄ = {mean} with limits x̄̄ ± 3σ̂_x̄, σ̂_x̄ = MR̄/d2(2) = {mr}/1.12838 = {means}; the MR chart's limits are d2(2)σ̂_x̄ ± 3d3(2)σ̂_x̄; the within chart is an {within} chart on σ̂_within = {sigmaWithin} by {method}.", "Gráfica I-MR-R/S: la gráfica I marca cada media de subgrupo x̄ᵢ alrededor de x̄̄ = {mean} con límites x̄̄ ± 3σ̂_x̄, σ̂_x̄ = MR̄/d2(2) = {mr}/1.12838 = {means}; los límites de la gráfica MR son d2(2)σ̂_x̄ ± 3d3(2)σ̂_x̄; la gráfica dentro de subgrupos es una gráfica {within} sobre σ̂_dentro = {sigmaWithin} por {method}.";
    detailsSpBwComponents: "σ̂_between = √max(0, σ̂²_x̄ − σ̂²_within·mean(1/nᵢ)) = {between}, and σ̂_total = √(σ̂²_between + σ̂²_within) = {total}.", "σ̂_entre = √max(0, σ̂²_x̄ − σ̂²_dentro·media(1/nᵢ)) = {between}, y σ̂_total = √(σ̂²_entre + σ̂²_dentro) = {total}.";
    detailsSpMethodRbar: "Rbar (each subgroup's R/d2(n), weighted by d2²/d3²)", "Rbar (el R/d2(n) de cada subgrupo, ponderado por d2²/d3²)";
    detailsSpMethodSbar: "Sbar (each subgroup's s/c4(n), weighted by c4²/(1 − c4²))", "Sbar (el s/c4(n) de cada subgrupo, ponderado por c4²/(1 − c4²))";
    detailsSpMethodPooled: "the pooled standard deviation over c4(d + 1)", "la desviación estándar combinada entre c4(d + 1)";
    detailsSpZone: "Zone chart: each mean's zᵢ = (x̄ᵢ − μ)/(σ/√nᵢ), μ = {mean} and σ = {sigma}; zone 1 for |z| ≤ 1, 2 for |z| ≤ 2, 3 for |z| ≤ 3 and 4 beyond, scored {weights}. The score adds the point's zone score while the points stay on one side of the center line and restarts at it when a point crosses; a point on the line keeps the side. A score of {w4} or more signals{reset}.", "Gráfica de zonas: el zᵢ = (x̄ᵢ − μ)/(σ/√nᵢ) de cada media, μ = {mean} y σ = {sigma}; zona 1 para |z| ≤ 1, 2 para |z| ≤ 2, 3 para |z| ≤ 3 y 4 más allá, con puntajes {weights}. El puntaje suma el de la zona del punto mientras los puntos se quedan de un lado de la línea central y vuelve a empezar en él cuando un punto cruza; un punto sobre la línea mantiene el lado. Un puntaje de {w4} o más señala{reset}.";
    detailsSpZoneReset: ", and the next point starts afresh", ", y el siguiente punto empieza de nuevo";
    detailsSpZoneSigmaGiven: "σ is given.", "σ es dada.";
    detailsSpZoneSigmaMr: "σ is the average moving range of two values over d2(2) = 1.128.", "σ es el rango móvil promedio de dos valores entre d2(2) = 1.128.";
    detailsSpZoneSigmaWithin: "σ is estimated within subgroups by {method}.", "σ se estima dentro de subgrupos por {method}.";
    detailsSpTests: "The tests for special causes are applied to each chart as they apply: all eight to the Z and I charts, tests 1 to 4 to the Laney and within-subgroup charts, and test 1 to the moving range charts.", "Las pruebas de causas especiales se aplican a cada gráfica según corresponde: las ocho a las gráficas Z e I, las pruebas 1 a 4 a las de Laney y dentro de subgrupos, y la prueba 1 a las de rangos móviles.";
    detailsSpCount: "{count} of {points} points are past their limits or fail a test.", "{count} de {points} puntos están fuera de sus límites o fallan una prueba.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

fn label(meta: &Value, i: usize) -> String {
    meta["labels"].get(i).and_then(Value::as_str).map_or_else(|| (i + 1).to_string(), str::to_owned)
}

/// The points' labels as a list, the first ten and how many more.
fn list_of(meta: &Value, points: &[usize]) -> Value {
    let names: Vec<String> = points.iter().take(10).map(|&i| label(meta, i)).collect();
    if points.len() > 10 {
        m("spListMore", &[("list", json!(names.join(", "))), ("more", num("count", (points.len() - 10) as f64))])
    } else {
        json!(names.join(", "))
    }
}

/// Each panel's points past its limits, and its points failing each test.
fn flags(panel: &Value) -> (Vec<usize>, Vec<(u64, Vec<usize>)>) {
    let values = panel["values"].as_array().cloned().unwrap_or_default();
    let beyond = (0..values.len())
        .filter(|&i| {
            let Some(v) = values[i].as_f64() else { return false };
            f(&panel["upper"][i]).is_some_and(|u| v > u) || f(&panel["lower"][i]).is_some_and(|l| v < l)
        })
        .collect();
    let tests = panel["tests"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| (t["test"].as_u64().unwrap_or(0), indices(&t["points"])))
        .filter(|(_, points)| !points.is_empty())
        .collect();
    (beyond, tests)
}

fn panel_title(chart: &str, name: &str) -> &'static str {
    match (chart, name) {
        ("laney-p", _) => "spLaneyPChart",
        ("laney-u", _) => "spLaneyUChart",
        (_, "z") => "spZChart",
        ("z-mr", "mr") => "spZMrChart",
        (_, "i") => "spMeansChart",
        (_, "mr") => "spMeansMrChart",
        (_, "r") => "spRChart",
        (_, "s") => "spSChart",
        _ => "spZoneMeansChart",
    }
}

/// The readings: the points past each chart's limits and failing each test; the zone chart's signals.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let chart = meta["chart"].as_str().unwrap_or("");
    if chart == "zone" {
        let signals = indices(&value["signals"]);
        return vec![if signals.is_empty() { p("spReadNoSignal") } else { m("spReadSignals", &[("list", list_of(meta, &signals))]) }];
    }
    let mut out = Vec::new();
    for panel in value["panels"].as_array().into_iter().flatten() {
        let title = m(panel_title(chart, panel["name"].as_str().unwrap_or("")), &[("name", meta["name"].clone())]);
        let (beyond, tests) = flags(panel);
        if !beyond.is_empty() {
            out.push(m("spReadBeyond", &[("chart", title.clone()), ("list", list_of(meta, &beyond))]));
        }
        for (test, points) in tests {
            out.push(m("spReadTest", &[("chart", title.clone()), ("test", num("count", test as f64)), ("list", list_of(meta, &points))]));
        }
    }
    if out.is_empty() {
        out.push(p("spReadNone"));
    }
    out
}

fn method_words(method: &str) -> Value {
    p(match method {
        "rbar" => "detailsSpMethodRbar",
        "sbar" => "detailsSpMethodSbar",
        _ => "detailsSpMethodPooled",
    })
}

pub fn special_chart_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let chart = meta["chart"].as_str().unwrap_or("");
    let name = meta["name"].clone();
    let stat = |x: f64| num("stat", x);
    let number = |x: f64| num("number", x);
    let count = |n: usize| num("count", n as f64);
    let panels: Vec<Value> = value["panels"].as_array().cloned().unwrap_or_default();
    let points = value["plotted"].as_u64().unwrap_or(0) as usize;
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // Every flagged point, and those on the first panel by limits and by patterns.
    let mut flagged: Vec<usize> = Vec::new();
    let mut main_beyond = Vec::new();
    let mut main_pattern = Vec::new();
    let mut other: Vec<(String, Vec<usize>)> = Vec::new();
    for (k, panel) in panels.iter().enumerate() {
        let (beyond, tests) = flags(panel);
        let mut all: Vec<usize> = beyond.clone();
        for (test, points) in &tests {
            all.extend(points);
            if k == 0 && *test != 1 {
                main_pattern.extend(points);
            }
        }
        all.sort_unstable();
        all.dedup();
        flagged.extend(&all);
        if k == 0 {
            main_beyond = beyond;
        } else if !all.is_empty() {
            other.push((panel["name"].as_str().unwrap_or("").to_owned(), all));
        }
    }
    flagged.sort_unstable();
    flagged.dedup();
    main_pattern.sort_unstable();
    main_pattern.dedup();
    main_pattern.retain(|i| !main_beyond.contains(i));

    match chart {
        "laney-p" | "laney-u" => {
            let laney_p = chart == "laney-p";
            let rate = f(&value["rate"]).unwrap_or(f64::NAN);
            let sigma_z = f(&value["sigmaZ"]).unwrap_or(f64::NAN);
            plain.push(join(vec![
                m(if laney_p { "plainSpLaneyP" } else { "plainSpLaneyU" }, &[("name", name.clone())]),
                p("plainSpLaneyWhy"),
            ]));
            plain.push(join(vec![
                m(
                    "plainSpLaneyWiden",
                    &[
                        ("what", p(if laney_p { "plainSpLaneyShare" } else { "plainSpLaneyRate" })),
                        ("rate", stat(rate)),
                        ("factor", stat(sigma_z)),
                    ],
                ),
                p(if sigma_z >= 1.0 { "plainSpLaneyWider" } else { "plainSpLaneyNarrower" }),
            ]));
            details.push(m(
                if laney_p { "detailsSpLaneyP" } else { "detailsSpLaneyU" },
                &[("rate", stat(rate)), ("mr", stat(f(&value["averageMovingRange"]).unwrap_or(f64::NAN))), ("sigmaZ", stat(sigma_z))],
            ));
            if value["rateGiven"] == json!(true) || value["sigmaZGiven"] == json!(true) {
                details.push(m("detailsSpLaneyGiven", &[("rate", stat(rate)), ("sigmaZ", stat(sigma_z))]));
            }
        }
        "z-mr" => {
            let by = meta["sigmaBy"].as_str().unwrap_or("constant");
            let parts = {
                let mut names: Vec<&str> = value["groups"].as_array().into_iter().flatten().filter_map(|g| g["part"].as_str()).collect();
                names.sort_unstable();
                names.dedup();
                names.len()
            };
            plain.push(join(vec![
                m("plainSpZmr", &[("name", name.clone())]),
                p("plainSpZmrHow"),
                p(match by {
                    "relative" => "plainSpZmrRelative",
                    "parts" => "plainSpZmrParts",
                    "runs" => "plainSpZmrRuns",
                    _ => "plainSpZmrConstant",
                }),
            ]));
            plain.push(m("plainSpZmrLimits", &[("parts", count(parts)), ("runs", count(value["runs"].as_u64().unwrap_or(0) as usize))]));
            details.push(join(vec![
                p("detailsSpZmr"),
                p(match by {
                    "relative" => "detailsSpZmrRelative",
                    "parts" => "detailsSpZmrParts",
                    "runs" => "detailsSpZmrRuns",
                    _ => "detailsSpZmrConstant",
                }),
            ]));
        }
        "i-mr-r-s" => {
            let between = f(&value["sigmaBetween"]).unwrap_or(f64::NAN);
            let total = f(&value["sigmaTotal"]).unwrap_or(f64::NAN);
            plain.push(join(vec![m("plainSpBw", &[("name", name.clone())]), p("plainSpBwWhy")]));
            plain.push(join(vec![
                m(
                    "plainSpBwNumbers",
                    &[
                        ("within", stat(f(&value["sigmaWithin"]).unwrap_or(f64::NAN))),
                        ("means", stat(f(&value["sigmaMeans"]).unwrap_or(f64::NAN))),
                        ("mean", stat(f(&value["mean"]).unwrap_or(f64::NAN))),
                    ],
                ),
                if between > 0.0 {
                    m("plainSpBwBetween", &[("between", stat(between)), ("total", stat(total))])
                } else {
                    m("plainSpBwNoBetween", &[("total", stat(total))])
                },
            ]));
            details.push(m(
                "detailsSpBw",
                &[
                    ("mean", stat(f(&value["mean"]).unwrap_or(f64::NAN))),
                    ("mr", stat(f(&value["averageMovingRange"]).unwrap_or(f64::NAN))),
                    ("means", stat(f(&value["sigmaMeans"]).unwrap_or(f64::NAN))),
                    ("within", json!(if meta["within"] == json!("s") { "S" } else { "R" })),
                    ("sigmaWithin", stat(f(&value["sigmaWithin"]).unwrap_or(f64::NAN))),
                    ("method", method_words(meta["sigmaMethod"].as_str().unwrap_or("rbar"))),
                ],
            ));
            details.push(m("detailsSpBwComponents", &[("between", stat(between)), ("total", stat(total))]));
        }
        _ => {
            let weights: Vec<f64> = value["weights"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
            let w = |k: usize| number(weights.get(k).copied().unwrap_or(f64::NAN));
            let mean = f(&value["mean"]).unwrap_or(f64::NAN);
            let sigma = f(&value["sigma"]).unwrap_or(f64::NAN);
            let individuals = value["sizes"].as_array().into_iter().flatten().all(|n| n.as_u64().unwrap_or(0) <= 1);
            let mut opening = vec![
                m("plainSpZone", &[("name", name.clone()), ("mean", stat(mean)), ("w1", w(0)), ("w2", w(1)), ("w3", w(2)), ("w4", w(3))]),
                m("plainSpZoneHow", &[("w4", w(3))]),
            ];
            opening.push(m(
                if value["sigmaGiven"] == json!(true) { "plainSpZoneSdGiven" } else { "plainSpZoneSd" },
                &[("sigma", stat(sigma))],
            ));
            if !individuals {
                opening.push(p("plainSpZoneGroups"));
            }
            plain.push(join(opening));
            let signals = indices(&value["signals"]);
            plain.push(if signals.is_empty() {
                m("plainSpZoneNone", &[("w4", w(3))])
            } else {
                m(
                    if signals.len() == 1 { "plainSpZoneSignal" } else { "plainSpZoneSignals" },
                    &[("w4", w(3)), ("count", count(signals.len())), ("first", json!(label(meta, signals[0])))],
                )
            });
            plain.push(p(if signals.is_empty() { "plainSpNextQuiet" } else { "plainSpNextAct" }));
            let shown: Vec<String> = weights.iter().map(|x| statlab_data::js::number_to_string(*x)).collect();
            details.push(m(
                "detailsSpZone",
                &[
                    ("mean", stat(mean)),
                    ("sigma", stat(sigma)),
                    ("weights", json!(shown.join(", "))),
                    ("w4", w(3)),
                    ("reset", if meta["reset"] == json!(false) { json!("") } else { p("detailsSpZoneReset") }),
                ],
            ));
            details.push(if value["sigmaGiven"] == json!(true) {
                p("detailsSpZoneSigmaGiven")
            } else if individuals {
                p("detailsSpZoneSigmaMr")
            } else {
                m("detailsSpZoneSigmaWithin", &[("method", method_words(meta["sigmaMethod"].as_str().unwrap_or("pooled")))])
            });
            return (plain, details);
        }
    }

    // The verdict, for every chart but the zone chart.
    if flagged.is_empty() {
        plain.push(p("plainSpNone"));
    } else {
        let mut said = Vec::new();
        if !main_beyond.is_empty() {
            said.push(m(
                if main_beyond.len() == 1 { "plainSpBeyondOne" } else { "plainSpBeyond" },
                &[("count", count(main_beyond.len())), ("points", count(points)), ("list", list_of(meta, &main_beyond))],
            ));
        }
        if !main_pattern.is_empty() {
            said.push(m(
                if main_pattern.len() == 1 { "plainSpPatternOne" } else { "plainSpPattern" },
                &[("count", count(main_pattern.len())), ("list", list_of(meta, &main_pattern))],
            ));
        }
        for (panel, list) in &other {
            said.push(m(if panel == "mr" { "plainSpJumps" } else { "plainSpSpread" }, &[("list", list_of(meta, list))]));
        }
        plain.push(join(said));
    }
    plain.push(p(if flagged.is_empty() { "plainSpNextQuiet" } else { "plainSpNextAct" }));
    details.push(p("detailsSpTests"));
    details.push(m("detailsSpCount", &[("count", count(flagged.len())), ("points", count(points))]));
    (plain, details)
}
