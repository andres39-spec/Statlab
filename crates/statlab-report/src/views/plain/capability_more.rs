//! In plain words and The details for capability beyond the normal (P8d): nonnormal, nonparametric,
//! between/within, batch, binomial and Poisson capability and the Box-Cox transformation, with the
//! words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{chance, cutoff, join, m, num, p, share};

words! {
    // Tables and charts.
    cmItem: "Item", "Concepto";
    cmValue: "Value", "Valor";
    cmIndex: "Index", "Índice";
    cmSummary: "Summary", "Resumen";
    cmFitTable: "The data and the fitted distribution", "Los datos y la distribución ajustada";
    cmMethodTable: "The method", "El método";
    cmDistribution: "Distribution", "Distribución";
    cmDist_lognormal: "Lognormal", "Lognormal";
    cmDist_weibull: "Weibull", "Weibull";
    cmDist_gamma: "Gamma", "Gamma";
    cmDist_exponential: "Exponential", "Exponencial";
    cmDist_smallest_extreme: "Smallest extreme value", "Valor extremo mínimo";
    cmDist_largest_extreme: "Largest extreme value", "Valor extremo máximo";
    cmN: "N", "N";
    cmMean: "Mean", "Media";
    cmSd: "StDev", "Desv. est.";
    cmLsl: "LSL", "LIE";
    cmUsl: "USL", "LSE";
    cmLogLocation: "Location (mean of ln x)", "Ubicación (media de ln x)";
    cmLogScale: "Scale (StDev of ln x)", "Escala (desv. est. de ln x)";
    cmShape: "Shape", "Forma";
    cmScale: "Scale", "Escala";
    cmExpMean: "Mean", "Media";
    cmLocation: "Location", "Ubicación";
    cmAd: "Anderson-Darling A²", "A² de Anderson-Darling";
    cmAdP: "P-value of A²", "Valor p de A²";
    cmPercentileTable: "Percentiles", "Percentiles";
    cmP00135: "0.135th percentile", "Percentil 0.135";
    cmP50: "50th percentile (median)", "Percentil 50 (mediana)";
    cmP99865: "99.865th percentile", "Percentil 99.865";
    cmPercentileIndices: "Overall capability (percentile method)", "Capacidad general (método de percentiles)";
    cmZIndices: "Overall capability (Z method)", "Capacidad general (método Z)";
    cmPp: "Pp", "Pp";
    cmPpl: "PPL", "PPL";
    cmPpu: "PPU", "PPU";
    cmPpk: "Ppk", "Ppk";
    cmZLsl: "Z.LSL", "Z.LIE";
    cmZUsl: "Z.USL", "Z.LSE";
    cmPpkZ: "Ppk (Z.LSL and Z.USL over 3)", "Ppk (Z.LIE y Z.LSE entre 3)";
    cmZBench: "Z.bench", "Z.bench";
    cmPerformance: "Performance", "Desempeño";
    cmBelowLsl: "Below LSL", "Debajo del LIE";
    cmAboveUsl: "Above USL", "Arriba del LSE";
    cmOutside: "Outside the specification", "Fuera de la especificación";
    cmPpmObserved: "Observed PPM", "PPM observadas";
    cmPpmExpected: "Expected PPM", "PPM esperadas";
    cmCountHead: "Count", "Conteo";
    cmObservedTable: "Observed performance", "Desempeño observado";
    cmIndices: "Capability", "Capacidad";
    cmFromPercentiles: "From the data's percentiles", "Con los percentiles de los datos";
    cmIfNormal: "If the data were normal", "Si los datos fueran normales";
    cmBoundTable: "Upper bound on the share outside", "Límite superior de la parte fuera";
    cmBoundPpm: "PPM outside, upper {level} bound", "PPM fuera, límite superior al {level}";
    cmLambdaTable: "Box-Cox λ", "λ de Box-Cox";
    cmLambdaHat: "Best λ (maximum likelihood)", "Mejor λ (máxima verosimilitud)";
    cmLambdaLower: "Lower end of the 95% interval", "Extremo inferior del intervalo de 95%";
    cmLambdaUpper: "Upper end of the 95% interval", "Extremo superior del intervalo de 95%";
    cmLambdaUsed: "λ used", "λ usada";
    cmTransformedTable: "The transformed data", "Los datos transformados";
    cmTMean: "Mean of the transformed data", "Media de los datos transformados";
    cmTSd: "StDev of the transformed data", "Desv. est. de los datos transformados";
    cmTLsl: "Transformed LSL", "LIE transformado";
    cmTUsl: "Transformed USL", "LSE transformado";
    cmSpreads: "The spread", "La variación";
    cmSubgroups: "Subgroups", "Subgrupos";
    cmSdWithin: "StDev within", "Desv. est. dentro";
    cmSdOfMeans: "StDev of the subgroup means (average moving range / 1.12838)", "Desv. est. de las medias de los subgrupos (rango móvil promedio / 1.12838)";
    cmSdBetween: "StDev between", "Desv. est. entre";
    cmSdBw: "StDev between/within", "Desv. est. entre/dentro";
    cmSdOverall: "StDev overall", "Desv. est. general";
    cmSdTotal: "StDev total", "Desv. est. total";
    cmN0: "Batch size for the components (n₀)", "Tamaño de lote para los componentes (n₀)";
    cmBwHead: "Between/within (Cp, Cpk)", "Entre/dentro (Cp, Cpk)";
    cmOverallHead: "Overall (Pp, Ppk)", "General (Pp, Ppk)";
    cmWithinHead: "Within only", "Solo dentro";
    cmWithinBatchHead: "Within batches", "Dentro de los lotes";
    cmTotalHead: "Total", "Total";
    cmSpreadRow: "Both limits (Cp or Pp)", "Ambos límites (Cp o Pp)";
    cmLowerRow: "Lower limit (CPL or PPL)", "Límite inferior (CPL o PPL)";
    cmUpperRow: "Upper limit (CPU or PPU)", "Límite superior (CPU o PPU)";
    cmKRow: "Nearer limit (Cpk or Ppk)", "Límite más cercano (Cpk o Ppk)";
    cmPpmExpectedRow: "Expected PPM outside", "PPM esperadas fuera";
    cmAnovaTable: "Analysis of variance of the batches", "Análisis de varianza de los lotes";
    cmSource: "Source", "Fuente";
    cmDf: "DF", "GL";
    cmSs: "SS", "SC";
    cmMs: "MS", "CM";
    cmF: "F", "F";
    cmP: "P", "P";
    cmBetweenBatches: "Between batches", "Entre lotes";
    cmWithinBatches: "Within batches", "Dentro de los lotes";
    cmTotalRow: "Total", "Total";
    cmBatches: "Batches", "Lotes";
    cmBatchTable: "Each batch", "Cada lote";
    cmBatch: "Batch", "Lote";
    cmCounts: "The counts", "Los conteos";
    cmDefectives: "Defectives", "Defectuosos";
    cmItems: "Items inspected", "Artículos inspeccionados";
    cmSamples: "Samples", "Muestras";
    cmDefects: "Defects", "Defectos";
    cmUnits: "Units inspected", "Unidades inspeccionadas";
    cmOpportunities: "Opportunities per unit", "Oportunidades por unidad";
    cmEstimates: "Estimates", "Estimaciones";
    cmEstimate: "Estimate", "Estimación";
    cmLowerCi: "Lower {level} bound", "Límite inferior al {level}";
    cmUpperCi: "Upper {level} bound", "Límite superior al {level}";
    cmPercentDefective: "% defective", "% defectuoso";
    cmPpmDefective: "PPM defective", "PPM defectuosas";
    cmProcessZ: "Process Z", "Z del proceso";
    cmDpu: "Mean defects per unit (DPU)", "Defectos medios por unidad (DPU)";
    cmYield: "First-pass yield (%)", "Rendimiento a la primera (%)";
    cmDpmo: "Defects per million opportunities (DPMO)", "Defectos por millón de oportunidades (DPMO)";
    cmValueOf: "{name}", "{name}";
    cmCount: "Count", "Conteo";
    cmHistogramKey: "Each bar counts the values in its range.", "Cada barra cuenta los valores en su rango.";
    cmHistogram: "Histogram of {name}", "Histograma de {name}";
    cmHistogramFit: "Histogram of {name} with the fitted distribution", "Histograma de {name} con la distribución ajustada";
    cmHistogramTransformed: "Histogram of {name} after the transformation", "Histograma de {name} después de la transformación";
    cmTransformedAxis: "Transformed value", "Valor transformado";
    cmLslLine: "LSL", "LIE";
    cmUslLine: "USL", "LSE";
    cmLowPctLine: "0.135th percentile", "percentil 0.135";
    cmHighPctLine: "99.865th percentile", "percentil 99.865";
    cmProfileTitle: "Box-Cox profile likelihood of {name}", "Verosimilitud de perfil de Box-Cox de {name}";
    cmLambdaAxis: "λ", "λ";
    cmProfileAxis: "Log-likelihood less its highest", "Log-verosimilitud menos la más alta";
    cmProfileLine: "Profile log-likelihood", "Log-verosimilitud de perfil";
    cmProfileCut: "The 95% interval's cut", "El corte del intervalo de 95%";
    cmProfileKey: "The best λ is marked; every λ above the dashed line is inside the 95% interval.", "La mejor λ está marcada; cada λ arriba de la línea punteada está dentro del intervalo de 95%.";
    cmMeansChart: "Subgroup means of {name}", "Medias de los subgrupos de {name}";
    cmSubgroup: "Subgroup", "Subgrupo";
    cmSubgroupMean: "Subgroup mean", "Media del subgrupo";
    cmMeansKey: "Limits at the mean ± 3 StDev of the subgroup means; points past them are red.", "Límites en la media ± 3 desv. est. de las medias de los subgrupos; los puntos fuera están en rojo.";
    cmUclLine: "UCL", "LSC";
    cmMeanLine: "Mean", "Media";
    cmLclLine: "LCL", "LIC";
    cmBatchChart: "Batch means of {name}", "Medias de los lotes de {name}";
    cmBatchMean: "Batch mean", "Media del lote";
    cmBatchKey: "Each batch's mean against the specification limits; means past them are red.", "La media de cada lote contra los límites de especificación; las medias fuera están en rojo.";
    cmPChart: "P chart of {name}", "Gráfica P de {name}";
    cmUChart: "U chart of {name}", "Gráfica U de {name}";
    cmSample: "Sample", "Muestra";
    cmPercentAxis: "% defective", "% defectuoso";
    cmDpuAxis: "Defects per unit", "Defectos por unidad";
    cmRateKey: "Limits 3 standard deviations from the mean for each sample's size; points past them are red.", "Límites a 3 desviaciones estándar de la media según el tamaño de cada muestra; los puntos fuera están en rojo.";
    cmMeanPercentLine: "Mean % defective", "% defectuoso medio";
    cmMeanDpuLine: "Mean DPU", "DPU media";
    cmCumulativeP: "Cumulative % defective of {name}", "% defectuoso acumulado de {name}";
    cmCumulativeU: "Cumulative DPU of {name}", "DPU acumulada de {name}";
    cmCumulativeLine: "Through each sample", "Hasta cada muestra";
    cmCumulativeKey: "The estimate from the samples so far; once it levels off, there are samples enough.", "La estimación con las muestras hasta ese punto; cuando se estabiliza, hay muestras suficientes.";
    cmDefectivesTerm: "Defective", "Defectuoso";
    cmPercentileTerm: "Percentile method", "Método de percentiles";
    cmLambdaTerm: "Box-Cox λ", "λ de Box-Cox";
    glossaryCmDefective: "an item that fails at least one requirement and is counted once, however many defects it has.", "un artículo que no cumple al menos un requisito y se cuenta una vez, tenga los defectos que tenga.";
    glossaryCmProcessZ: "the point of a standard normal distribution beyond which the share defective lies: Φ⁻¹(1 − p̄).", "el punto de una distribución normal estándar más allá del cual queda la fracción defectuosa: Φ⁻¹(1 − p̄).";
    glossaryCmDpu: "the defects counted divided by the units inspected; a unit can have several defects.", "los defectos contados divididos entre las unidades inspeccionadas; una unidad puede tener varios defectos.";
    glossaryCmYield: "the share of units expected with no defect at all, e^(−DPU) when defects follow a Poisson distribution.", "la parte de unidades que se espera sin ningún defecto, e^(−DPU) cuando los defectos siguen una distribución de Poisson.";
    glossaryCmLambda: "the power λ that the Box-Cox transformation raises the data to, y = x^λ, with ln x at λ = 0, chosen to make the data as close to normal as it can.", "la potencia λ a la que la transformación de Box-Cox eleva los datos, y = x^λ, con ln x en λ = 0, elegida para dejar los datos lo más cerca posible de lo normal.";
    glossaryCmBetween: "the standard deviation of the subgroup means beyond what the variation within subgroups explains: √(σ_x̄² − σ_W²/n).", "la desviación estándar de las medias de los subgrupos más allá de lo que explica la variación dentro de los subgrupos: √(σ_x̄² − σ_W²/n).";
    glossaryCmBetweenBatch: "the standard deviation of the true batch means, from the batches' analysis of variance: √((MSB − MSW)/n₀).", "la desviación estándar de las medias verdaderas de los lotes, del análisis de varianza de los lotes: √((CMB − CMD)/n₀).";
    glossaryCmPercentile: "capability read from the 0.135th, 50th and 99.865th percentiles in place of the mean ± 3 standard deviations, which they equal for normal data.", "capacidad leída de los percentiles 0.135, 50 y 99.865 en lugar de la media ± 3 desviaciones estándar, a las que igualan con datos normales.";
    glossaryCmZBench: "the Z of the total share expected outside the specification: Φ⁻¹(1 − P(out)).", "la Z de la parte total que se espera fuera de la especificación: Φ⁻¹(1 − P(fuera)).";
    // Readings.
    cmReadPpk: "Ppk = {ppk}.", "Ppk = {ppk}.";
    cmReadLambda: "Best λ = {lambda}; λ used = {used}.", "Mejor λ = {lambda}; λ usada = {used}.";
    cmReadBw: "Between/within Cpk = {cpk}; overall Ppk = {ppk}.", "Cpk entre/dentro = {cpk}; Ppk general = {ppk}.";
    cmReadBatch: "Ppk within batches = {within}; in total = {total}; the batches' F test p = {p}.", "Ppk dentro de los lotes = {within}; total = {total}; p de la prueba F de los lotes = {p}.";
    cmReadBinomial: "{percent}% defective; process Z = {z}.", "{percent}% defectuoso; Z del proceso = {z}.";
    cmReadPoisson: "DPU = {dpu}.", "DPU = {dpu}.";
    cmReadNone: "No index: give a specification limit.", "Sin índice: da un límite de especificación.";
    // In plain words.
    cmPlainShape_lognormal: "a lopsided curve with a long tail toward high values", "una curva chueca con una cola larga hacia los valores altos";
    cmPlainShape_weibull: "a flexible curve often used for strengths and lifetimes", "una curva flexible que se usa mucho para resistencias y duraciones";
    cmPlainShape_gamma: "a lopsided curve with a tail toward high values", "una curva chueca con una cola hacia los valores altos";
    cmPlainShape_exponential: "a curve that is highest at 0 and falls off steadily", "una curva que es más alta en 0 y baja de manera constante";
    cmPlainShape_smallest_extreme: "a lopsided curve with a long tail toward low values", "una curva chueca con una cola larga hacia los valores bajos";
    cmPlainShape_largest_extreme: "a lopsided curve with a long tail toward high values", "una curva chueca con una cola larga hacia los valores altos";
    cmPlainNonnormal: "Rather than a bell-shaped curve, with most values near the middle and the rest spread evenly to both sides, this check fits {shape} to the {n} values of {name}, and reads their spread from it.", "En lugar de una curva en forma de campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados, esta revisión ajusta {shape} a los {n} valores de {name}, y lee su variación de ella.";
    cmPlainScore: "The main score, Ppk, is {ppk}. It compares the room between the middle value and the nearer end of the specification with the room the process itself needs on that side, out to where only about 1 value in 740 goes past: at 1 the ordinary spread just reaches that end, and 1.33 or more is the usual minimum, which leaves room to spare.", "La calificación principal, Ppk, es {ppk}. Compara el espacio entre el valor del medio y el extremo más cercano de la especificación con el espacio que el proceso mismo necesita de ese lado, hasta donde solo cerca de 1 valor de cada 740 se pasa: en 1 la variación ordinaria apenas llega a ese extremo, y 1.33 o más es el mínimo usual, que deja margen.";
    cmPlainFitPpm: "The fitted curve predicts about {ppm} parts per million outside the specification.", "La curva ajustada predice unas {ppm} piezas por millón fuera de la especificación.";
    cmPlainFitCheck: "Check on the histogram, whose bars count the values in each range, that the curve follows them; if it does not, try another shape or the version of this check that reads the spread from the data alone.", "Revisa en el histograma, cuyas barras cuentan los valores en cada rango, que la curva las siga; si no, prueba otra forma o la versión de esta revisión que lee la variación solo de los datos.";
    cmPlainFitGood: "A test of how well the curve fits finds nothing wrong with it.", "Una prueba de qué tan bien ajusta la curva no le encuentra nada mal.";
    cmPlainFitPoor: "A test of how well the curve fits says it does not: data this far from it would turn up {chance} if the curve were right. So the score may mislead; try another shape.", "Una prueba de qué tan bien ajusta la curva dice que no ajusta: datos tan lejos de ella saldrían {chance} si la curva fuera la correcta. Así que la calificación podría engañar; prueba otra forma.";
    cmPlainFitPoorBelow: "A test of how well the curve fits says it does not: data this far from it would turn up less often than {chance} if the curve were right. So the score may mislead; try another shape.", "Una prueba de qué tan bien ajusta la curva dice que no ajusta: datos tan lejos de ella saldrían menos de {chance} si la curva fuera la correcta. Así que la calificación podría engañar; prueba otra forma.";
    cmPlainDataAlone: "This check assumes no shape for the {n} values of {name}: it reads their spread straight from the data, from the values that leave about 1 in 740 below and above them.", "Esta revisión no supone ninguna forma para los {n} valores de {name}: lee su variación directamente de los datos, de los valores que dejan cerca de 1 de cada 740 por debajo y por arriba.";
    cmPlainFew: "With fewer than about 740 values those ends are simply the smallest and largest values, so the score is rough; more data would settle it.", "Con menos de unos 740 valores esos extremos son simplemente el valor más chico y el más grande, así que la calificación es aproximada; más datos la afinarían.";
    cmPlainBoundNone: "None of the values falls outside the specification; even so, the long-run share outside could be as high as {ppm} parts per million, a bound worked out so that it catches the true share {share} times.", "Ninguno de los valores queda fuera de la especificación; aun así, la parte fuera a la larga podría llegar a {ppm} piezas por millón, un límite calculado para que atrape la parte verdadera {share} veces.";
    cmPlainBound: "{count} of the values fall outside the specification, and the long-run share outside could be as high as {ppm} parts per million, a bound worked out so that it catches the true share {share} times.", "{count} de los valores quedan fuera de la especificación, y la parte fuera a la larga podría llegar a {ppm} piezas por millón, un límite calculado para que atrape la parte verdadera {share} veces.";
    cmPlainIfBell: "If the values were bell-shaped, with most values near the middle, the score would be {normal}.", "Si los valores tuvieran forma de campana, con la mayoría de los valores cerca del centro, la calificación sería {normal}.";
    cmPlainBoxCox: "This tool looks for an exponent, a number to raise the {n} values of {name} to, so that they come out bell-shaped, with most values near the middle and the rest spread evenly to both sides, the shape many checks of a process need.", "Esta herramienta busca un exponente, un número al cual elevar los {n} valores de {name}, para que queden en forma de campana, con la mayoría de los valores cerca del centro y el resto repartido parejo a los dos lados, la forma que necesitan muchas revisiones de un proceso.";
    cmPlainPowerRange: "The best exponent is {lambda}, and any exponent from {lower} to {upper} would do about as well.", "El mejor exponente es {lambda}, y cualquier exponente de {lower} a {upper} serviría casi igual de bien.";
    cmPlainPowerBest: "The best exponent is {lambda}.", "El mejor exponente es {lambda}.";
    cmPlainUsed: "This check uses {used}{what}.", "Esta revisión usa {used}{what}.";
    cmPlainUsedLog: ", which works like taking each value's logarithm", ", que equivale a sacar el logaritmo de cada valor";
    cmPlainUsedRoot: ", the square root", ", la raíz cuadrada";
    cmPlainUsedInverse: ", one over each value", ", uno entre cada valor";
    cmPlainUsedNone: ", which leaves the values as they are", ", que deja los valores como están";
    cmPlainUsedSquare: ", the square", ", el cuadrado";
    cmPlainUsedOther: "", "";
    cmPlainAfterBell: "After the change the values look close enough to bell-shaped, with most values near the middle.", "Después del cambio los valores se ven lo bastante parecidos a una campana, con la mayoría de los valores cerca del centro.";
    cmPlainAfterNotBell: "Even after the change the values do not look bell-shaped, with most values near the middle: data this far from a bell would turn up {chance} if they really made one. Try the check for other shapes, or the one that reads the spread from the data alone.", "Aun después del cambio los valores no se ven en forma de campana, con la mayoría de los valores cerca del centro: datos tan lejos de una campana saldrían {chance} si de verdad formaran una. Prueba la revisión para otras formas, o la que lee la variación solo de los datos.";
    cmPlainAfterNotBellBelow: "Even after the change the values do not look bell-shaped, with most values near the middle: data this far from a bell would turn up less often than {chance} if they really made one. Try the check for other shapes, or the one that reads the spread from the data alone.", "Aun después del cambio los valores no se ven en forma de campana, con la mayoría de los valores cerca del centro: datos tan lejos de una campana saldrían menos de {chance} si de verdad formaran una. Prueba la revisión para otras formas, o la que lee la variación solo de los datos.";
    cmPlainBoxCoxScore: "With the specification, the range of values the customer accepts, changed the same way, the main score, Ppk, is {ppk}. It counts how many times three typical distances fit between the average and the nearer end of the specification: at 1 the ordinary spread just reaches that end, and 1.33 or more is the usual minimum.", "Con la especificación, el rango de valores que el cliente acepta, cambiada de la misma manera, la calificación principal, Ppk, es {ppk}. Cuenta cuántas veces caben tres distancias típicas entre el promedio y el extremo más cercano de la especificación: en 1 la variación ordinaria apenas llega a ese extremo, y 1.33 o más es el mínimo usual.";
    cmPlainBoxCoxPpm: "That predicts about {ppm} parts per million outside the specification.", "Eso predice unas {ppm} piezas por millón fuera de la especificación.";
    cmPlainBoxCoxNext: "Next: give the specification limits to see how well the process fits inside them, or chart the changed values on a control chart, which plots them in time order.", "Siguiente paso: da los límites de especificación para ver qué tan bien cabe el proceso dentro de ellos, o grafica los valores cambiados en una gráfica de control, que los grafica en el orden en que se tomaron.";
    cmPlainSubgroups: "The {n} values of {name} come in {k} subgroups, small groups measured together, such as a few parts made at the same time.", "Los {n} valores de {name} vienen en {k} subgrupos, grupos pequeños medidos juntos, como unas cuantas piezas hechas al mismo tiempo.";
    cmPlainWithin: "Inside a subgroup the values sit a typical distance of {within} from their own average.", "Dentro de un subgrupo los valores quedan a una distancia típica de {within} de su propio promedio.";
    cmPlainBetween: "The subgroup averages move more than that alone explains, which adds a typical distance of {between} from one subgroup to the next; together the two give {bw}.", "Los promedios de los subgrupos se mueven más de lo que eso solo explica, lo que suma una distancia típica de {between} de un subgrupo al siguiente; juntas las dos dan {bw}.";
    cmPlainNoBetween: "The subgroup averages move no more than the variation inside them explains, so nothing is added between subgroups.", "Los promedios de los subgrupos no se mueven más de lo que explica la variación dentro de ellos, así que no se suma nada entre subgrupos.";
    cmPlainBwScore: "Counting both kinds, the main score, Cpk, is {cpk}. It counts how many times three of those typical distances fit between the average and the nearer end of the specification: at 1 the ordinary spread just reaches that end, and 1.33 or more is the usual minimum.", "Contando los dos tipos, la calificación principal, Cpk, es {cpk}. Cuenta cuántas veces caben tres de esas distancias típicas entre el promedio y el extremo más cercano de la especificación: en 1 la variación ordinaria apenas llega a ese extremo, y 1.33 o más es el mínimo usual.";
    cmPlainWithinOnly: "Counting only the variation inside a subgroup it would be {wk}, which makes the process look better than what customers get.", "Contando solo la variación dentro de un subgrupo sería {wk}, lo que hace ver al proceso mejor de lo que reciben los clientes.";
    cmPlainOverall: "Over all the values together the long-run score, Ppk, is {ppk}.", "Con todos los valores juntos la calificación de largo plazo, Ppk, es {ppk}.";
    cmPlainNextBetween: "Next: most of the spread comes from differences between subgroups, so look first at what changes from one to the next, such as material, setup or line speed.", "Siguiente paso: la mayor parte de la variación viene de diferencias entre subgrupos, así que mira primero qué cambia de uno al siguiente, como el material, el ajuste o la velocidad de la línea.";
    cmPlainBatches: "The {n} values of {name} come from {k} batches.", "Los {n} valores de {name} vienen de {k} lotes.";
    cmPlainBatchesDiffer: "The batch averages differ by more than the scatter inside them explains: if every batch really had the same average, averages this far apart would turn up {chance}.", "Los promedios de los lotes difieren más de lo que explica la dispersión dentro de ellos: si todos los lotes de verdad tuvieran el mismo promedio, promedios tan separados saldrían {chance}.";
    cmPlainBatchesAlike: "The batch averages differ no more than the scatter inside them would make them differ by luck alone: averages this far apart would turn up {chance} even if every batch had the same average.", "Los promedios de los lotes no difieren más de lo que la dispersión dentro de ellos los haría diferir por puro azar: promedios así de separados saldrían {chance} aunque todos los lotes tuvieran el mismo promedio.";
    cmPlainBatchScore: "Counting the scatter inside a batch and the differences between batches, the main score, Ppk, is {total}; inside a single batch it is {within}. Each counts how many times three typical distances fit between the average and the nearer end of the specification: at 1 the ordinary spread just reaches that end, and 1.33 or more is the usual minimum.", "Contando la dispersión dentro de un lote y las diferencias entre lotes, la calificación principal, Ppk, es {total}; dentro de un solo lote es {within}. Cada una cuenta cuántas veces caben tres distancias típicas entre el promedio y el extremo más cercano de la especificación: en 1 la variación ordinaria apenas llega a ese extremo, y 1.33 o más es el mínimo usual.";
    cmPlainWorstBatch: "Batch {batch} is the worst, with about {ppm} parts per million expected outside the specification.", "El lote {batch} es el peor, con unas {ppm} piezas por millón esperadas fuera de la especificación.";
    cmPlainNextBatches: "Next: find what sets the batches apart, such as raw material, recipe or setup, and bring them together; that raises the score most.", "Siguiente paso: busca qué separa a los lotes, como la materia prima, la receta o el ajuste, y júntalos; eso es lo que más sube la calificación.";
    cmPlainBinomial: "This check measures the share of defective items, counted in {name}: {d} of {total} items in {samples} samples, {percent} percent, about {ppm} parts per million.", "Esta revisión mide la parte de artículos defectuosos, contados en {name}: {d} de {total} artículos en {samples} muestras, {percent} por ciento, unas {ppm} piezas por millón.";
    cmPlainBinomialRange: "The true percent defective is likely between {lower} and {upper}, a range worked out so that it catches the true value {share} times.", "El porcentaje defectuoso verdadero probablemente está entre {lower} y {upper}, un rango calculado para que atrape el valor verdadero {share} veces.";
    cmPlainProcessZ: "On the usual scale where higher is better, that share gives a score of {z}: a bell-shaped curve, with most values near the middle, leaves this share beyond {z} of its typical distances from the middle.", "En la escala usual donde más alto es mejor, esa parte da una calificación de {z}: una curva en forma de campana, con la mayoría de los valores cerca del centro, deja esta parte más allá de {z} de sus distancias típicas desde el centro.";
    cmPlainPoisson: "This check measures how many defects turn up, counted in {name}: {c} defects on {total} units in {samples} samples, an average of {dpu} defects per unit.", "Esta revisión mide cuántos defectos aparecen, contados en {name}: {c} defectos en {total} unidades en {samples} muestras, un promedio de {dpu} defectos por unidad.";
    cmPlainPoissonRange: "The true average is likely between {lower} and {upper} defects per unit, a range worked out so that it catches the true value {share} times.", "El promedio verdadero probablemente está entre {lower} y {upper} defectos por unidad, un rango calculado para que atrape el valor verdadero {share} veces.";
    cmPlainYield: "If defects strike at random, about {yield} percent of units come through with no defect at all.", "Si los defectos llegan al azar, cerca de {yield} por ciento de las unidades sale sin ningún defecto.";
    cmPlainDpmo: "With {opportunities} chances for a defect on each unit, that is about {dpmo} defects per million chances.", "Con {opportunities} oportunidades de un defecto en cada unidad, son unos {dpmo} defectos por millón de oportunidades.";
    cmPlainSteady: "On the chart of each sample, a control chart, which plots the samples in the order they were taken, no sample falls beyond the limits of ordinary, expected variation, so the rate looks steady and these numbers describe it.", "En la gráfica de cada muestra, una gráfica de control, que grafica las muestras en el orden en que se tomaron, ninguna muestra cae fuera de los límites de la variación ordinaria y esperada, así que la tasa se ve estable y estas cifras la describen.";
    cmPlainUnsteady: "On the chart of each sample, a control chart, which plots the samples in the order they were taken, {count} samples fall beyond the limits of ordinary, expected variation, so the rate was not steady and these numbers may not hold later.", "En la gráfica de cada muestra, una gráfica de control, que grafica las muestras en el orden en que se tomaron, {count} muestras caen fuera de los límites de la variación ordinaria y esperada, así que la tasa no estuvo estable y estas cifras quizá no valgan después.";
    cmPlainUnsteadyOne: "On the chart of each sample, a control chart, which plots the samples in the order they were taken, one sample falls beyond the limits of ordinary, expected variation, so the rate was not fully steady and these numbers may not hold later.", "En la gráfica de cada muestra, una gráfica de control, que grafica las muestras en el orden en que se tomaron, una muestra cae fuera de los límites de la variación ordinaria y esperada, así que la tasa no estuvo del todo estable y estas cifras quizá no valgan después.";
    cmPlainNextRate: "Next: sort the defects by kind and fix the most frequent first; then check again.", "Siguiente paso: ordena los defectos por tipo y corrige primero los más frecuentes; luego vuelve a revisar.";
    // The details.
    detailsCmLognormal: "Lognormal fitted by maximum likelihood: ln x has mean μ = {a} and standard deviation σ = {b} (divisor n).", "Lognormal ajustada por máxima verosimilitud: ln x tiene media μ = {a} y desviación estándar σ = {b} (divisor n).";
    detailsCmWeibull: "Weibull fitted by maximum likelihood: shape β = {a}, scale η = {b}.", "Weibull ajustada por máxima verosimilitud: forma β = {a}, escala η = {b}.";
    detailsCmGamma: "Gamma fitted by maximum likelihood: shape k = {a} from ln k − ψ(k) = ln x̄ − mean(ln x), scale θ = x̄/k = {b}.", "Gamma ajustada por máxima verosimilitud: forma k = {a} de ln k − ψ(k) = ln x̄ − media(ln x), escala θ = x̄/k = {b}.";
    detailsCmExponential: "Exponential fitted by maximum likelihood: mean θ = x̄ = {b}.", "Exponencial ajustada por máxima verosimilitud: media θ = x̄ = {b}.";
    detailsCmExtreme: "{dist} distribution fitted by maximum likelihood: location {a}, scale {b}.", "Distribución de {dist} ajustada por máxima verosimilitud: ubicación {a}, escala {b}.";
    detailsCmPercentile: "Percentile method: X₀.₀₀₁₃₅ = {p1}, median {p2}, X₀.₉₉₈₆₅ = {p3}; Pp = (USL − LSL)/(X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅), PPL = (median − LSL)/(median − X₀.₀₀₁₃₅), PPU = (USL − median)/(X₀.₉₉₈₆₅ − median), Ppk = min(PPL, PPU) = {ppk}.", "Método de percentiles: X₀.₀₀₁₃₅ = {p1}, mediana {p2}, X₀.₉₉₈₆₅ = {p3}; Pp = (LSE − LIE)/(X₀.₉₉₈₆₅ − X₀.₀₀₁₃₅), PPL = (mediana − LIE)/(mediana − X₀.₀₀₁₃₅), PPU = (LSE − mediana)/(X₀.₉₉₈₆₅ − mediana), Ppk = mín(PPL, PPU) = {ppk}.";
    detailsCmZ: "Z method: Z.LSL = Φ⁻¹(1 − P(X < LSL)) and Z.USL = Φ⁻¹(1 − P(X > USL)) from the fit, Ppk = min(Z.LSL, Z.USL)/3 = {zk}, and Z.bench = Φ⁻¹(1 − P(out)) = {zbench}; the fit expects {ppm} PPM outside, and {observed} PPM were observed.", "Método Z: Z.LIE = Φ⁻¹(1 − P(X < LIE)) y Z.LSE = Φ⁻¹(1 − P(X > LSE)) del ajuste, Ppk = mín(Z.LIE, Z.LSE)/3 = {zk}, y Z.bench = Φ⁻¹(1 − P(fuera)) = {zbench}; el ajuste espera {ppm} PPM fuera, y se observaron {observed} PPM.";
    detailsCmAdLog: "Anderson-Darling test of normality of ln x: A² = {ad}, p = {p}.", "Prueba de normalidad de Anderson-Darling de ln x: A² = {ad}, p = {p}.";
    detailsCmAdLogBelow: "Anderson-Darling test of normality of ln x: A² = {ad}, p < 0.005.", "Prueba de normalidad de Anderson-Darling de ln x: A² = {ad}, p < 0.005.";
    detailsCmAdFit: "Anderson-Darling statistic of the fitted distribution: A² = {ad} (with the parameters estimated, its p-value has no simple form; compare A² between fits, the lower the better).", "Estadístico de Anderson-Darling de la distribución ajustada: A² = {ad} (con los parámetros estimados, su valor p no tiene una forma simple; compara A² entre ajustes, mientras más bajo mejor).";
    detailsCmNonparametric: "Nonparametric method: the data's own percentiles at rank (n + 1)p, interpolated and held within the smallest and largest values, X₀.₀₀₁₃₅ = {p1}, median {p2}, X₀.₉₉₈₆₅ = {p3}; Ppk = {ppk}, against Ppk = {normal} from the mean ± 3s.", "Método no paramétrico: los percentiles de los propios datos en el rango (n + 1)p, interpolados y dentro del valor más chico y el más grande, X₀.₀₀₁₃₅ = {p1}, mediana {p2}, X₀.₉₉₈₆₅ = {p3}; Ppk = {ppk}, contra Ppk = {normal} con la media ± 3s.";
    detailsCmBound: "{k} of {n} values outside the limits; the one-sided Clopper-Pearson bound on the share outside at {level} is {bound} (I_b(k + 1, n − k) = {level}), {ppm} PPM.", "{k} de {n} valores fuera de los límites; el límite unilateral de Clopper-Pearson de la parte fuera al {level} es {bound} (I_b(k + 1, n − k) = {level}), {ppm} PPM.";
    detailsCmBoxCox: "Box-Cox: λ̂ = {lambda} maximizes ℓ(λ) = −(n/2)·ln σ̂²(λ), σ̂²(λ) the variance by n of (x^λ − 1)/(λ·ẋ^(λ−1)), ẋ the geometric mean; the 95% interval is where ℓ(λ̂) − ℓ(λ) ≤ χ²₁(0.95)/2 = 1.9207{interval}. Transformed with λ = {used} (y = x^λ, ln x at 0).", "Box-Cox: λ̂ = {lambda} maximiza ℓ(λ) = −(n/2)·ln σ̂²(λ), σ̂²(λ) la varianza con divisor n de (x^λ − 1)/(λ·ẋ^(λ−1)), ẋ la media geométrica; el intervalo de 95% es donde ℓ(λ̂) − ℓ(λ) ≤ χ²₁(0.95)/2 = 1.9207{interval}. Transformado con λ = {used} (y = x^λ, ln x en 0).";
    detailsCmInterval: ": from {lower} to {upper}", ": de {lower} a {upper}";
    detailsCmIntervalLow: ": from {lower} up (past 5 at the top)", ": de {lower} hacia arriba (pasa de 5 arriba)";
    detailsCmIntervalHigh: ": up to {upper} (past −5 at the bottom)", ": hasta {upper} (pasa de −5 abajo)";
    detailsCmIntervalNone: ", past both ends of −5 to 5", ", más allá de ambos extremos de −5 a 5";
    detailsCmTransformed: "The transformed data have mean {mean} and s = {sd}; Anderson-Darling A² = {ad}, p {pv}.", "Los datos transformados tienen media {mean} y s = {sd}; A² de Anderson-Darling = {ad}, p {pv}.";
    detailsCmTransformedIndices: "Against the transformed limits (a negative λ swaps them): Ppk = {ppk}, {ppm} PPM expected outside.", "Contra los límites transformados (una λ negativa los intercambia): Ppk = {ppk}, {ppm} PPM esperadas fuera.";
    detailsCmMinimum: "An index of 1 means the process's 99.73% spread just reaches a limit; 1.33 is the usual minimum, and 1.67 is often asked of a new process.", "Un índice de 1 significa que la variación del 99.73% del proceso apenas llega a un límite; 1.33 es el mínimo usual, y a un proceso nuevo se le pide a menudo 1.67.";
    detailsCmPIs: "= {p}", "= {p}";
    detailsCmPBelow: "< 0.005", "< 0.005";
    detailsCmBw: "Between/within: σ_W = {within} ({method}), σ_x̄ = MR̄/d₂(2) = {means} from the subgroup means' moving ranges, σ_B = √max(0, σ_x̄² − σ_W²·mean(1/nᵢ)) = {between}, σ_B/W = √(σ_B² + σ_W²) = {bw}; Cpk = {cpk}, the within-only Cpk {wk}, and Ppk = {ppk} from the overall s = {overall}.", "Entre/dentro: σ_D = {within} ({method}), σ_x̄ = MR̄/d₂(2) = {means} de los rangos móviles de las medias de los subgrupos, σ_E = √máx(0, σ_x̄² − σ_D²·media(1/nᵢ)) = {between}, σ_E/D = √(σ_E² + σ_D²) = {bw}; Cpk = {cpk}, el Cpk solo dentro {wk}, y Ppk = {ppk} con la s general = {overall}.";
    detailsCmMethodPooled: "pooled standard deviation / c₄", "desviación estándar combinada / c₄";
    detailsCmMethodPlain: "pooled standard deviation", "desviación estándar combinada";
    detailsCmMethodRbar: "Rbar", "Rbar";
    detailsCmMethodSbar: "Sbar", "Sbar";
    detailsCmBatch: "Batch capability: the one-way random-effects analysis of variance gives MSB = {msb} and MSW = {msw}, F = {f}, p = {p}; σ_W = √MSW = {within}, σ_B = √max(0, (MSB − MSW)/n₀) = {between} with n₀ = {n0}, σ_total = √(σ_B² + σ_W²) = {total}; Ppk within batches {wk}, in total {tk}.", "Capacidad por lotes: el análisis de varianza de un factor con efectos aleatorios da CMB = {msb} y CMD = {msw}, F = {f}, p = {p}; σ_D = √CMD = {within}, σ_E = √máx(0, (CMB − CMD)/n₀) = {between} con n₀ = {n0}, σ_total = √(σ_E² + σ_D²) = {total}; Ppk dentro de los lotes {wk}, total {tk}.";
    detailsCmBinomial: "Binomial: p̄ = Σd/Σn = {p} with Clopper and Pearson's exact {level} interval {lower} to {upper}; process Z = Φ⁻¹(1 − p̄) = {z}. The P chart's limits are p̄ ± 3√(p̄(1 − p̄)/nᵢ); {out} of {samples} samples fall beyond them.", "Binomial: p̄ = Σd/Σn = {p} con el intervalo exacto de Clopper y Pearson al {level} de {lower} a {upper}; Z del proceso = Φ⁻¹(1 − p̄) = {z}. Los límites de la gráfica P son p̄ ± 3√(p̄(1 − p̄)/nᵢ); {out} de {samples} muestras caen fuera de ellos.";
    detailsCmPoisson: "Poisson: DPU = Σc/Σn = {dpu} with the exact {level} interval {lower} to {upper} from the gamma distribution's quantiles; first-pass yield e^(−DPU) = {yield}. The U chart's limits are DPU ± 3√(DPU/nᵢ); {out} of {samples} samples fall beyond them.", "Poisson: DPU = Σc/Σn = {dpu} con el intervalo exacto al {level} de {lower} a {upper} de los cuantiles de la distribución gamma; rendimiento a la primera e^(−DPU) = {yield}. Los límites de la gráfica U son DPU ± 3√(DPU/nᵢ); {out} de {samples} muestras caen fuera de ellos.";
}

fn f(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or(f64::NAN)
}

fn stat(x: f64) -> Value {
    num("sig6", x)
}

/// The part of the specification the score is read against, as the normal capability's plain words say it.
pub(super) fn what(value: &Value) -> Value {
    match (value["lsl"].as_f64(), value["usl"].as_f64()) {
        (Some(l), Some(u)) => m("plainCapWhatBoth", &[("lsl", stat(l)), ("usl", stat(u))]),
        (Some(l), None) => m("plainCapWhatLower", &[("lsl", stat(l))]),
        (None, Some(u)) => m("plainCapWhatUpper", &[("usl", stat(u))]),
        _ => p("plainEmpty"),
    }
}

/// Good, short of the minimum, or poor.
pub(super) fn verdict(k: f64) -> Value {
    p(if k >= 1.33 {
        "plainCapGood"
    } else if k >= 1.0 {
        "plainCapShort"
    } else {
        "plainCapPoor"
    })
}

/// What to do next from the index on the nearer side and on both sides.
pub(super) fn next(k: f64, spread: f64) -> Value {
    if k >= 1.33 {
        p("plainCapNextGood")
    } else if spread.is_finite() && spread - k > 0.1 * spread {
        p("plainCapNextCenter")
    } else {
        p("plainCapNextSpread")
    }
}

pub(super) fn ppm(value: &Value) -> f64 {
    (value["below"].as_f64().unwrap_or(0.0) + value["above"].as_f64().unwrap_or(0.0)) * 1e6
}

pub(super) fn observed(value: &Value, n: f64) -> Value {
    let count = f(value, "observedBelow") + f(value, "observedAbove");
    let n = stat(n);
    if count == 0.0 {
        m("plainCapObservedNone", &[("n", n)])
    } else if count == 1.0 {
        m("plainCapObservedOne", &[("n", n)])
    } else {
        m("plainCapObserved", &[("count", num("count", count)), ("n", n)])
    }
}

/// How far the data are from a fit, from an Anderson-Darling p-value and its bound.
fn bell_check(value: &Value, good: &str, poor: &str, poor_below: &str) -> Value {
    let pv = f(&value["adP"], "value");
    if value["adP"]["bound"] == json!("<") {
        m(poor_below, &[("chance", cutoff(pv))])
    } else if pv < 0.05 {
        m(poor, &[("chance", chance(pv))])
    } else {
        p(good)
    }
}

fn nonnormal(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let n = f(value, "n");
    let dist = value["distribution"].as_str().unwrap_or("lognormal").replace('-', "_");
    let (ppk, pp) = (f(value, "ppk"), f(value, "pp"));
    let mut plain = vec![join(vec![
        what(value),
        m("cmPlainNonnormal", &[("shape", p(&format!("cmPlainShape_{dist}"))), ("n", stat(n)), ("name", name)]),
    ])];
    plain.push(join(vec![m("cmPlainScore", &[("ppk", stat(ppk))]), verdict(ppk)]));
    let mut fit = vec![m("cmPlainFitPpm", &[("ppm", stat(ppm(value)))]), observed(value, n)];
    fit.push(if dist == "lognormal" {
        bell_check(value, "cmPlainFitGood", "cmPlainFitPoor", "cmPlainFitPoorBelow")
    } else {
        p("cmPlainFitCheck")
    });
    plain.push(join(fit));
    plain.push(next(ppk, pp));

    let parameters = &value["parameters"];
    let (a, b) =
        (stat(f(parameters, if dist == "weibull" || dist == "gamma" { "shape" } else { "location" })), stat(f(parameters, "scale")));
    let mut details = vec![match dist.as_str() {
        "lognormal" => m("detailsCmLognormal", &[("a", a), ("b", b)]),
        "weibull" => m("detailsCmWeibull", &[("a", a), ("b", b)]),
        "gamma" => m("detailsCmGamma", &[("a", a), ("b", b)]),
        "exponential" => m("detailsCmExponential", &[("b", b)]),
        _ => m("detailsCmExtreme", &[("dist", p(&format!("cmDist_{dist}"))), ("a", a), ("b", b)]),
    }];
    let q = &value["percentiles"];
    let pct = |i: usize| stat(q[i].as_f64().unwrap_or(f64::NAN));
    details.push(m("detailsCmPercentile", &[("p1", pct(0)), ("p2", pct(1)), ("p3", pct(2)), ("ppk", stat(ppk))]));
    details.push(m(
        "detailsCmZ",
        &[
            ("zk", stat(f(value, "zk"))),
            ("zbench", stat(f(value, "zbench"))),
            ("ppm", stat(ppm(value))),
            ("observed", stat((f(value, "observedBelow") + f(value, "observedAbove")) / n * 1e6)),
        ],
    ));
    details.push(if dist == "lognormal" {
        if value["adP"]["bound"] == json!("<") {
            m("detailsCmAdLogBelow", &[("ad", stat(f(value, "ad")))])
        } else {
            m("detailsCmAdLog", &[("ad", stat(f(value, "ad"))), ("p", stat(f(&value["adP"], "value")))])
        }
    } else {
        m("detailsCmAdFit", &[("ad", stat(f(value, "ad")))])
    });
    (plain, details)
}

pub(super) fn nonparametric(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let n = f(value, "n");
    let level = meta["confidence"].as_f64().unwrap_or(0.95);
    let (ppk, pp) = (f(value, "ppk"), f(value, "pp"));
    let mut opening = vec![what(value), m("cmPlainDataAlone", &[("n", stat(n)), ("name", name)])];
    if n < 740.0 {
        opening.push(p("cmPlainFew"));
    }
    let mut plain = vec![join(opening)];
    plain.push(join(vec![m("cmPlainScore", &[("ppk", stat(ppk))]), verdict(ppk)]));
    let count = f(value, "observedBelow") + f(value, "observedAbove");
    let bound = stat(f(value, "bound") * 1e6);
    plain.push(join(vec![
        if count == 0.0 {
            m("cmPlainBoundNone", &[("ppm", bound.clone()), ("share", share(level))])
        } else {
            m("cmPlainBound", &[("count", num("count", count)), ("ppm", bound.clone()), ("share", share(level))])
        },
        m("cmPlainIfBell", &[("normal", stat(f(&value["normal"], "ppk")))]),
    ]));
    plain.push(next(ppk, pp));
    let q = &value["percentiles"];
    let pct = |i: usize| stat(q[i].as_f64().unwrap_or(f64::NAN));
    let details = vec![
        m(
            "detailsCmNonparametric",
            &[("p1", pct(0)), ("p2", pct(1)), ("p3", pct(2)), ("ppk", stat(ppk)), ("normal", stat(f(&value["normal"], "ppk")))],
        ),
        m(
            "detailsCmBound",
            &[
                ("k", num("count", count)),
                ("n", num("count", n)),
                ("level", num("percent", level)),
                ("bound", stat(f(value, "bound"))),
                ("ppm", bound),
            ],
        ),
    ];
    (plain, details)
}

pub(super) fn box_cox(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let n = f(value, "n");
    let (lambda, used) = (f(value, "lambda"), f(value, "used"));
    let (lower, upper) = (value["lower"].as_f64(), value["upper"].as_f64());
    let what_used = p(match used {
        0.0 => "cmPlainUsedLog",
        0.5 => "cmPlainUsedRoot",
        -1.0 => "cmPlainUsedInverse",
        1.0 => "cmPlainUsedNone",
        2.0 => "cmPlainUsedSquare",
        _ => "cmPlainUsedOther",
    });
    let mut plain = vec![join(vec![
        m("cmPlainBoxCox", &[("n", stat(n)), ("name", name)]),
        match (lower, upper) {
            (Some(l), Some(u)) => m("cmPlainPowerRange", &[("lambda", stat(lambda)), ("lower", stat(l)), ("upper", stat(u))]),
            _ => m("cmPlainPowerBest", &[("lambda", stat(lambda))]),
        },
        m("cmPlainUsed", &[("used", stat(used)), ("what", what_used)]),
    ])];
    plain.push(bell_check(value, "cmPlainAfterBell", "cmPlainAfterNotBell", "cmPlainAfterNotBellBelow"));
    let limits = value["lsl"].is_number() || value["usl"].is_number();
    if limits {
        let ppk = f(value, "ppk");
        plain.push(join(vec![
            m("cmPlainBoxCoxScore", &[("ppk", stat(ppk))]),
            verdict(ppk),
            m("cmPlainBoxCoxPpm", &[("ppm", stat(ppm(value)))]),
        ]));
        plain.push(next(ppk, f(value, "pp")));
    } else {
        plain.push(p("cmPlainBoxCoxNext"));
    }
    let interval = match (lower, upper) {
        (Some(l), Some(u)) => m("detailsCmInterval", &[("lower", stat(l)), ("upper", stat(u))]),
        (Some(l), None) => m("detailsCmIntervalLow", &[("lower", stat(l))]),
        (None, Some(u)) => m("detailsCmIntervalHigh", &[("upper", stat(u))]),
        (None, None) => p("detailsCmIntervalNone"),
    };
    let pv = if value["adP"]["bound"] == json!("<") {
        p("detailsCmPBelow")
    } else {
        m("detailsCmPIs", &[("p", stat(f(&value["adP"], "value")))])
    };
    let mut details = vec![
        m("detailsCmBoxCox", &[("lambda", stat(lambda)), ("interval", interval), ("used", stat(used))]),
        m(
            "detailsCmTransformed",
            &[("mean", stat(f(value, "mean"))), ("sd", stat(f(value, "sd"))), ("ad", stat(f(value, "ad"))), ("pv", pv)],
        ),
    ];
    if limits {
        details.push(m("detailsCmTransformedIndices", &[("ppk", stat(f(value, "ppk"))), ("ppm", stat(ppm(value)))]));
    }
    (plain, details)
}

fn between_within(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let n = f(value, "n");
    let (within, between, bw) = (f(value, "within"), f(value, "between"), f(value, "bw"));
    let (cpk, wk, ppk) = (f(&value["b"], "k"), f(&value["w"], "k"), f(&value["o"], "k"));
    let mut plain =
        vec![join(vec![what(value), m("cmPlainSubgroups", &[("n", num("count", n)), ("name", name), ("k", stat(f(value, "subgroups")))])])];
    let mut spread = vec![m("cmPlainWithin", &[("within", stat(within))])];
    spread.push(if between > 0.0 { m("cmPlainBetween", &[("between", stat(between)), ("bw", stat(bw))]) } else { p("cmPlainNoBetween") });
    plain.push(join(spread));
    let mut score = vec![m("cmPlainBwScore", &[("cpk", stat(cpk))]), verdict(cpk)];
    if between > 0.0 {
        score.push(m("cmPlainWithinOnly", &[("wk", stat(wk))]));
    }
    score.push(m("cmPlainOverall", &[("ppk", stat(ppk))]));
    plain.push(join(score));
    plain.push(join(vec![
        observed(value, n),
        if cpk < 1.33 && between > within { p("cmPlainNextBetween") } else { next(cpk, f(&value["b"], "spread")) },
    ]));
    let method = match (meta["method"].as_str(), meta["unbiased"].as_bool()) {
        (Some("rbar"), _) => "detailsCmMethodRbar",
        (Some("sbar"), _) => "detailsCmMethodSbar",
        (_, Some(false)) => "detailsCmMethodPlain",
        _ => "detailsCmMethodPooled",
    };
    let details = vec![m(
        "detailsCmBw",
        &[
            ("within", stat(within)),
            ("method", p(method)),
            ("means", stat(f(value, "means"))),
            ("between", stat(between)),
            ("bw", stat(bw)),
            ("cpk", stat(cpk)),
            ("wk", stat(wk)),
            ("ppk", stat(ppk)),
            ("overall", stat(f(value, "overall"))),
        ],
    )];
    (plain, details)
}

fn batch(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let n = f(value, "n");
    let batches = value["batches"].as_array().cloned().unwrap_or_default();
    let pv = f(value, "p");
    let (wk, tk) = (f(&value["w"], "k"), f(&value["t"], "k"));
    let mut plain = vec![join(vec![
        what(value),
        m("cmPlainBatches", &[("n", num("count", n)), ("name", name), ("k", stat(batches.len() as f64))]),
        m(if pv < 0.05 { "cmPlainBatchesDiffer" } else { "cmPlainBatchesAlike" }, &[("chance", chance(pv))]),
    ])];
    plain.push(join(vec![m("cmPlainBatchScore", &[("total", stat(tk)), ("within", stat(wk))]), verdict(tk)]));
    let worst = batches.iter().enumerate().max_by(|a, b| f(a.1, "out").partial_cmp(&f(b.1, "out")).unwrap_or(std::cmp::Ordering::Equal));
    let mut last = Vec::new();
    if let Some((i, b)) = worst {
        let label = meta["labels"].get(i).cloned().unwrap_or_else(|| json!((i + 1).to_string()));
        last.push(m("cmPlainWorstBatch", &[("batch", label), ("ppm", stat(f(b, "out") * 1e6))]));
    }
    last.push(if tk < 1.33 && pv < 0.05 { p("cmPlainNextBatches") } else { next(tk, f(&value["t"], "spread")) });
    plain.push(join(last));
    let details = vec![m(
        "detailsCmBatch",
        &[
            ("msb", stat(f(value, "msb"))),
            ("msw", stat(f(value, "msw"))),
            ("f", stat(f(value, "f"))),
            ("p", stat(pv)),
            ("within", stat(f(value, "within"))),
            ("between", stat(f(value, "between"))),
            ("n0", stat(f(value, "n0"))),
            ("total", stat(f(value, "total"))),
            ("wk", stat(wk)),
            ("tk", stat(tk)),
        ],
    )];
    (plain, details)
}

/// How many samples fall beyond their limits.
fn beyond(value: &Value) -> usize {
    let points = value["points"].as_array().cloned().unwrap_or_default();
    let limits = value["limits"].as_array().cloned().unwrap_or_default();
    points
        .iter()
        .zip(&limits)
        .filter(|(x, l)| {
            let x = x.as_f64().unwrap_or(f64::NAN);
            x < l[0].as_f64().unwrap_or(f64::NEG_INFINITY) || x > l[1].as_f64().unwrap_or(f64::INFINITY)
        })
        .count()
}

fn steady(out: usize) -> Value {
    match out {
        0 => p("cmPlainSteady"),
        1 => p("cmPlainUnsteadyOne"),
        _ => m("cmPlainUnsteady", &[("count", num("count", out as f64))]),
    }
}

fn rates(meta: &Value, value: &Value, binomial: bool) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let level = meta["confidence"].as_f64().unwrap_or(0.95);
    let samples = f(value, "samples");
    let out = beyond(value);
    let mut plain = Vec::new();
    let details = if binomial {
        let pr = f(value, "p");
        plain.push(join(vec![
            m(
                "cmPlainBinomial",
                &[
                    ("name", name),
                    ("d", stat(f(value, "defectives"))),
                    ("total", stat(f(value, "total"))),
                    ("samples", stat(samples)),
                    ("percent", stat(pr * 100.0)),
                    ("ppm", stat(pr * 1e6)),
                ],
            ),
            m(
                "cmPlainBinomialRange",
                &[("lower", stat(f(value, "lower") * 100.0)), ("upper", stat(f(value, "upper") * 100.0)), ("share", share(level))],
            ),
        ]));
        if value["z"].is_number() {
            plain.push(m("cmPlainProcessZ", &[("z", stat(f(value, "z")))]));
        }
        vec![m(
            "detailsCmBinomial",
            &[
                ("p", stat(pr)),
                ("level", num("percent", level)),
                ("lower", stat(f(value, "lower"))),
                ("upper", stat(f(value, "upper"))),
                ("z", stat(f(value, "z"))),
                ("out", num("count", out as f64)),
                ("samples", num("count", samples)),
            ],
        )]
    } else {
        let dpu = f(value, "dpu");
        let mut opening = vec![
            m(
                "cmPlainPoisson",
                &[
                    ("name", name),
                    ("c", stat(f(value, "defects"))),
                    ("total", stat(f(value, "total"))),
                    ("samples", stat(samples)),
                    ("dpu", stat(dpu)),
                ],
            ),
            m("cmPlainPoissonRange", &[("lower", stat(f(value, "lower"))), ("upper", stat(f(value, "upper"))), ("share", share(level))]),
        ];
        opening.push(m("cmPlainYield", &[("yield", stat(f(value, "yield") * 100.0))]));
        if value["dpmo"].is_number() {
            opening.push(m(
                "cmPlainDpmo",
                &[("opportunities", stat(meta["opportunities"].as_f64().unwrap_or(f64::NAN))), ("dpmo", stat(f(value, "dpmo")))],
            ));
        }
        plain.push(join(opening));
        vec![m(
            "detailsCmPoisson",
            &[
                ("dpu", stat(dpu)),
                ("level", num("percent", level)),
                ("lower", stat(f(value, "lower"))),
                ("upper", stat(f(value, "upper"))),
                ("yield", stat(f(value, "yield"))),
                ("out", num("count", out as f64)),
                ("samples", num("count", samples)),
            ],
        )]
    };
    plain.push(join(vec![steady(out), p("cmPlainNextRate")]));
    (plain, details)
}

/// In plain words and The details for one of these analyses.
pub fn story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let analysis = meta["analysis"].as_str().unwrap_or_default();
    let (plain, mut details) = by_analysis(analysis, meta, value);
    let indices = !matches!(analysis, "binomial" | "poisson") && (value["lsl"].is_number() || value["usl"].is_number());
    if indices {
        details.push(p("detailsCmMinimum"));
    }
    (plain, details)
}

fn by_analysis(analysis: &str, meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    match analysis {
        "nonnormal" => nonnormal(meta, value),
        "nonparametric" => nonparametric(meta, value),
        "box-cox" => box_cox(meta, value),
        "between-within" => between_within(meta, value),
        "batch" => batch(meta, value),
        "binomial" => rates(meta, value, true),
        _ => rates(meta, value, false),
    }
}
