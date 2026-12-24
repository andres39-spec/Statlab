//! In plain words and The details for the measurement agreement plot and the realistic tolerance
//! parallelogram (P5), with the words of their tables, readings, plots and glossary.

use serde_json::{Value, json};

use super::{chance, join, m, num, p, p_shown, share};

words! {
    // The measurement agreement plot's tables, readings, plot and glossary.
    mgBands: "The band about the line of agreement", "La banda alrededor de la línea de concordancia";
    mgBand: "Band", "Banda";
    mgDeltaP: "Δp (along)", "Δp (a lo largo)";
    mgDeltaM: "Δm (across)", "Δm (a lo ancho)";
    mgRatio: "Δp/Δm", "Δp/Δm";
    mgBandRange: "Enclosing every point", "Encierra todos los puntos";
    mgBandRangeChosen: "Enclosing every point (used)", "Encierra todos los puntos (usada)";
    mgBandSd: "±3 standard deviations", "±3 desviaciones estándar";
    mgBandSdChosen: "±3 standard deviations (used)", "±3 desviaciones estándar (usada)";
    mgSources: "Where a single reading's spread comes from", "De dónde viene la dispersión de una sola lectura";
    mgSource: "Source", "Fuente";
    mgShare: "% of a reading's StDev", "% de la Desv.Est. de una lectura";
    mgParts: "Parts", "Piezas";
    mgMeasurement: "Measurement", "Medición";
    mgReading: "A single reading", "Una sola lectura";
    mgBias: "Bias between the readings (paired t)", "Sesgo entre las lecturas (t pareada)";
    mgMeanOf: "Mean of {name}", "Media de {name}";
    mgMeanDifference: "Mean difference", "Diferencia media";
    mgSdDifference: "StDev of the differences", "Desv.Est. de las diferencias";
    mgT: "T", "T";
    mgP: "P", "P";
    mgCi: "{level} CI", "IC de {level}";
    mgReadPasses: "Δp/Δm = {ratio}, at least the guide of {guide}: the measurement can tell these parts apart.", "Δp/Δm = {ratio}, al menos la guía de {guide}: la medición puede distinguir estas piezas.";
    mgReadFails: "Δp/Δm = {ratio}, below the guide of {guide}: the measurement cannot tell these parts apart well enough.", "Δp/Δm = {ratio}, por debajo de la guía de {guide}: la medición no distingue estas piezas lo suficiente.";
    mgReadExact: "Every part's two readings are equal, so Δm = 0 and the measurement adds no spread.", "Las dos lecturas de cada pieza son iguales, así que Δm = 0 y la medición no agrega dispersión.";
    mgReadSigmas: "σ_m = {m} for the measurement and σ_p = {p} for the parts.", "σ_m = {m} para la medición y σ_p = {p} para las piezas.";
    mgReadBias: "The mean difference {bias} differs from 0 (p = {p}): one reading runs higher than the other.", "La diferencia media {bias} difiere de 0 (p = {p}): una lectura sale más alta que la otra.";
    mgReadNoBias: "The mean difference {bias} does not differ significantly from 0 (p = {p}).", "La diferencia media {bias} no difiere significativamente de 0 (p = {p}).";
    mgTitle: "Measurement agreement plot of {second} against {first}", "Gráfica de concordancia de mediciones de {second} contra {first}";
    mgLine: "Line of agreement", "Línea de concordancia";
    mgBoxRange: "Band enclosing every point", "Banda que encierra todos los puntos";
    mgBoxSd: "Band of ±3 standard deviations", "Banda de ±3 desviaciones estándar";
    mgKey: "Each point is one part, its first reading across and its second up; the solid line is where the two would agree, and the box about it is Δp long and Δm wide.", "Cada punto es una pieza, su primera lectura a lo ancho y la segunda hacia arriba; la línea continua es donde las dos coincidirían, y la caja a su alrededor mide Δp de largo y Δm de ancho.";
    mgDeltaPTerm: "Δp", "Δp";
    mgDeltaMTerm: "Δm", "Δm";
    glossaryMgDeltaP: "the band's length along the line of agreement: how much the parts differ, as two readings of each see them.", "el largo de la banda a lo largo de la línea de concordancia: cuánto difieren las piezas, según las ven dos lecturas de cada una.";
    glossaryMgDeltaM: "the band's width across the line of agreement: how much two readings of the same part disagree.", "el ancho de la banda a través de la línea de concordancia: cuánto difieren dos lecturas de la misma pieza.";

    // The realistic tolerance parallelogram's tables, readings, plot and glossary.
    tpFit: "The fitted line", "La recta ajustada";
    tpSlope: "Slope", "Pendiente";
    tpIntercept: "Intercept", "Intersección";
    tpS: "S", "S";
    tpRSq: "R-sq (%)", "R-cuad. (%)";
    tpTolerance: "The realistic tolerance", "La tolerancia realista";
    tpBand: "Band", "Banda";
    tpBandShare: "Band's share of the tolerance (%)", "Parte de la tolerancia que ocupa la banda (%)";
    tpHalf: "Half-width h", "Semiancho h";
    tpLow: "Lowest {name}", "{name} mínimo";
    tpHigh: "Highest {name}", "{name} máximo";
    tpBandSigma: "±{k} S", "±{k} S";
    tpBandEnclose: "Enclosing every point", "Encierra todos los puntos";
    tpBandPrediction: "{level} prediction interval", "Intervalo de predicción de {level}";
    tpReadLine: "{y} = {intercept} + {slope} × {x}, S = {s}.", "{y} = {intercept} + {slope} × {x}, S = {s}.";
    tpReadBand: "Band: {band}, h = {half} on each side of the line.", "Banda: {band}, h = {half} a cada lado de la recta.";
    tpReadBoth: "Realistic tolerance for {name}: {low} to {high}.", "Tolerancia realista para {name}: de {low} a {high}.";
    tpReadAbove: "Realistic tolerance for {name}: {low} or more.", "Tolerancia realista para {name}: {low} o más.";
    tpReadBelow: "Realistic tolerance for {name}: {high} or less.", "Tolerancia realista para {name}: {high} o menos.";
    tpReadNone: "The band is wider than the specification: no setting of the cause keeps the whole band inside it.", "La banda es más ancha que la especificación: ningún ajuste de la causa mantiene toda la banda dentro de ella.";
    tpReadFlatFits: "The line is flat and the band lies within the specification: any setting of the cause will do.", "La recta es plana y la banda queda dentro de la especificación: cualquier ajuste de la causa sirve.";
    tpReadFlatFails: "The line is flat and the band reaches past the specification: no setting of the cause fixes it.", "La recta es plana y la banda pasa la especificación: ningún ajuste de la causa lo corrige.";
    tpReadWeak: "The slope is not significant (p = {p}): the tolerance rests on a weak relationship.", "La pendiente no es significativa (p = {p}): la tolerancia descansa en una relación débil.";
    tpReadBeyond: "Part of the tolerance lies outside the settings tried, where the line is extrapolated.", "Parte de la tolerancia queda fuera de los ajustes probados, donde la recta se extrapola.";
    tpTitle: "Realistic tolerance parallelogram of {y} against {x}", "Paralelogramo de tolerancia realista de {y} contra {x}";
    tpLine: "Fitted line", "Recta ajustada";
    tpBandLines: "Band", "Banda";
    tpLsl: "Lower specification limit", "Límite de especificación inferior";
    tpUsl: "Upper specification limit", "Límite de especificación superior";
    tpLimits: "Tolerance for {name}", "Tolerancia para {name}";
    tpKey: "Each point is one pair; the dashed lines parallel to the fitted line make the band, and where they cross the specification limits they mark the realistic tolerance for the cause.", "Cada punto es un par; las líneas punteadas paralelas a la recta ajustada forman la banda, y donde cruzan los límites de especificación marcan la tolerancia realista para la causa.";
    tpTerm: "Realistic tolerance", "Tolerancia realista";
    tpBandTerm: "Band", "Banda";
    glossaryTp: "the range of the cause that keeps the output within its specification, allowing for the scatter about the line that the cause does not explain.", "el rango de la causa que mantiene la salida dentro de su especificación, dejando lugar a la dispersión alrededor de la recta que la causa no explica.";
    glossaryTpBand: "two lines parallel to the fitted line, h above and below it, that take in the scatter the cause does not explain; together with the specification limits they draw the parallelogram.", "dos líneas paralelas a la recta ajustada, h arriba y abajo de ella, que abarcan la dispersión que la causa no explica; junto con los límites de especificación dibujan el paralelogramo.";

    // In plain words: the measurement agreement plot.
    plainMgAsk: "You asked whether your measurement can tell your parts apart: {n} parts each measured twice, first as {first} and then as {second}.", "Preguntaste si tu medición puede distinguir tus piezas: {n} piezas medidas dos veces cada una, primero como {first} y luego como {second}.";
    plainMgChart: "On the plot, each dot is one part, its first reading across and its second up; if the two readings always agreed, every dot would sit on the diagonal line.", "En la gráfica, cada punto es una pieza, su primera lectura a lo ancho y la segunda hacia arriba; si las dos lecturas siempre coincidieran, cada punto quedaría sobre la línea diagonal.";
    plainMgLong: "The dots stretch {dp} along that line, which is how much the parts themselves differ, and spread {dm} across it, which is how much two readings of the same part disagree.", "Los puntos se extienden {dp} a lo largo de esa línea, que es cuánto difieren las piezas mismas, y {dm} a lo ancho, que es cuánto difieren dos lecturas de la misma pieza.";
    plainMgLongSd: "Taking six times the typical distance in each direction, the dots stretch {dp} along that line, which is how much the parts themselves differ, and {dm} across it, which is how much two readings of the same part disagree.", "Tomando seis veces la distancia típica en cada dirección, los puntos se extienden {dp} a lo largo de esa línea, que es cuánto difieren las piezas mismas, y {dm} a lo ancho, que es cuánto difieren dos lecturas de la misma pieza.";
    plainMgPasses: "Along is {ratio} times across, at least the {guide} that Bhote's method asks for, so the measurement can tell these parts apart.", "Lo largo es {ratio} veces lo ancho, al menos el {guide} que pide el método de Bhote, así que la medición puede distinguir estas piezas.";
    plainMgFails: "Along is only {ratio} times across, less than the {guide} that Bhote's method asks for, so the measurement blurs the differences between these parts.", "Lo largo es solo {ratio} veces lo ancho, menos que el {guide} que pide el método de Bhote, así que la medición borra las diferencias entre estas piezas.";
    plainMgExact: "The two readings of every part came out exactly the same, so the measuring adds no doubt at all; check that the gauge shows enough decimals to see real differences.", "Las dos lecturas de cada pieza salieron exactamente iguales, así que la medición no agrega ninguna duda; revisa que el instrumento muestre suficientes decimales para ver diferencias reales.";
    plainMgShare: "Of the scatter you would see in single readings, a typical {m} comes from the measuring and {p} from the parts themselves.", "De la dispersión que verías en lecturas sueltas, unos {m} típicos vienen de la medición y {p} de las piezas mismas.";
    plainMgHigher: "higher", "más altas";
    plainMgLower: "lower", "más bajas";
    plainMgBias: "The second readings run {bias} {way} than the first on average; a gap this size would turn up by luck alone {chance}, so the data give good reason to conclude that the two readings differ: check whether the gauge drifts, is set differently or is used differently the second time.", "Las segundas lecturas salen {bias} {way} que las primeras en promedio; una diferencia de este tamaño aparecería solo por azar {chance}, así que los datos dan buenas razones para concluir que las dos lecturas difieren: revisa si el instrumento se desvía, se ajusta distinto o se usa distinto la segunda vez.";
    plainMgNoBias: "On average the two readings differ by {bias}, a gap that luck alone would give {chance}, so there is no sign that one reading runs higher than the other, though that is not proof.", "En promedio las dos lecturas difieren en {bias}, una diferencia que el azar solo daría {chance}, así que no hay señal de que una lectura salga más alta que la otra, aunque eso no es una prueba.";
    plainMgNextGood: "Next: use this measurement for the search, keeping the same gauge and the same way of measuring throughout.", "Siguiente paso: usa esta medición para la búsqueda, manteniendo el mismo instrumento y la misma forma de medir todo el tiempo.";
    plainMgNextBad: "Next: improve the measuring first (how the part is held, the gauge's smallest step or the method), then repeat this check on the same parts.", "Siguiente paso: mejora primero la medición (cómo se sujeta la pieza, el paso más pequeño del instrumento o el método) y luego repite esta revisión con las mismas piezas.";
    plainMgFew: "With only {n} parts, the box rests on few dots; Bhote's method uses about 30.", "Con solo {n} piezas, la caja descansa en pocos puntos; el método de Bhote usa unas 30.";

    // In plain words: the realistic tolerance parallelogram.
    plainTpAsk: "You asked how tightly {x} must be held so that {y} stays within its specification: {n} pairs of the two, measured together.", "Preguntaste qué tan estrecho hay que mantener {x} para que {y} se quede dentro de su especificación: {n} pares de los dos, medidos juntos.";
    plainTpChart: "On the plot, each dot is one pair; the solid line is the straight line that fits them best, the dashed lines run alongside it on both sides to take in the scatter, and the specification shows as flat lines.", "En la gráfica, cada punto es un par; la línea continua es la recta que mejor los ajusta, las líneas punteadas corren junto a ella por ambos lados para abarcar la dispersión, y la especificación aparece como líneas horizontales.";
    plainTpLine: "Each step of 1 in {x} moves {y} by {slope} on average, and the dots typically sit {s} from the line.", "Cada paso de 1 en {x} mueve {y} en {slope} en promedio, y los puntos suelen quedar a {s} de la recta.";
    plainTpFlat: "The line is flat: in these data, {y} does not move with {x}.", "La recta es plana: en estos datos, {y} no se mueve con {x}.";
    plainTpWeak: "But a slope this size would turn up by luck alone {chance}, so the data do not show that {x} drives {y}, and a tolerance built on this line rests on little.", "Pero una pendiente de este tamaño aparecería solo por azar {chance}, así que los datos no muestran que {x} mueva {y}, y una tolerancia construida sobre esta recta descansa en poco.";
    plainTpBandSigma: "The dashed lines sit {half} above and below the line, {k} times the typical distance of the dots from it.", "Las líneas punteadas quedan a {half} arriba y abajo de la recta, {k} veces la distancia típica de los puntos a ella.";
    plainTpBandEnclose: "The dashed lines sit {half} above and below the line, just far enough to take in every dot.", "Las líneas punteadas quedan a {half} arriba y abajo de la recta, lo justo para abarcar todos los puntos.";
    plainTpBandPrediction: "The dashed lines sit {half} above and below the line, where {share} new outputs would land near the middle of the settings tried.", "Las líneas punteadas quedan a {half} arriba y abajo de la recta, donde caerían {share} salidas nuevas cerca del centro de los ajustes probados.";
    plainTpBoth: "To keep {y} within its specification even at the edges of that band, hold {x} between {low} and {high}.", "Para mantener {y} dentro de su especificación aun en los bordes de esa banda, mantén {x} entre {low} y {high}.";
    plainTpAtLeast: "To keep {y} within its limit even at the edge of that band, keep {x} at {low} or more.", "Para mantener {y} dentro de su límite aun en el borde de esa banda, mantén {x} en {low} o más.";
    plainTpAtMost: "To keep {y} within its limit even at the edge of that band, keep {x} at {high} or less.", "Para mantener {y} dentro de su límite aun en el borde de esa banda, mantén {x} en {high} o menos.";
    plainTpFalling: "Because {y} falls as {x} rises, the upper limit of {y} sets the lowest setting of {x} and the lower limit the highest.", "Como {y} baja cuando {x} sube, el límite superior de {y} fija el ajuste más bajo de {x} y el límite inferior el más alto.";
    plainTpNone: "The band is wider than the specification, so no setting of {x} keeps every part within it: the scatter around the line comes from other causes, and those must shrink first.", "La banda es más ancha que la especificación, así que ningún ajuste de {x} mantiene todas las piezas dentro: la dispersión alrededor de la recta viene de otras causas, y esas deben reducirse primero.";
    plainTpFlatFits: "Since the line is flat and the band sits within the specification, any setting of {x} in this range will do.", "Como la recta es plana y la banda queda dentro de la especificación, cualquier ajuste de {x} en este rango sirve.";
    plainTpFlatFails: "Since the line is flat and the band reaches past the specification, no setting of {x} fixes it: look for another cause.", "Como la recta es plana y la banda pasa la especificación, ningún ajuste de {x} lo corrige: busca otra causa.";
    plainTpShare: "The band takes up {pct}% of the room between the specification limits; the rest is what is left for {x} to move.", "La banda ocupa el {pct}% del espacio entre los límites de especificación; el resto es lo que le queda a {x} para moverse.";
    plainTpBeyond: "Part of that range lies beyond the settings you tried, where the straight line is only a guess: confirm it with a few parts there.", "Parte de ese rango queda más allá de los ajustes que probaste, donde la recta es solo una suposición: confírmalo con unas pocas piezas ahí.";
    plainTpNext: "Next: write the range for {x} into the process instructions and check it with a few runs at its two ends.", "Siguiente paso: escribe el rango de {x} en las instrucciones del proceso y compruébalo con unas pocas corridas en sus dos extremos.";
    plainTpNextWeak: "Next: before writing a range for {x} into the process instructions, check that {x} really drives {y}: set it on purpose, high and low, a few times each, and see whether {y} follows.", "Siguiente paso: antes de escribir un rango de {x} en las instrucciones del proceso, comprueba que {x} realmente mueva {y}: fíjalo a propósito, alto y bajo, unas cuantas veces cada uno, y mira si {y} lo sigue.";
    plainTpNextFlat: "Next: {x} need not be held tightly within the range tried; if {y} must be steadier still, look for what does drive it.", "Siguiente paso: no hace falta mantener {x} estrecho dentro del rango probado; si {y} debe ser aún más estable, busca qué es lo que sí la mueve.";
    plainTpNextNone: "Next: look for the other causes behind the scatter around the line, then repeat this study.", "Siguiente paso: busca las otras causas detrás de la dispersión alrededor de la recta y luego repite este estudio.";

    // The details.
    detailsMgMethod: "Measurement agreement plot of {n} parts read twice, each pair turned onto the line of agreement, u = (x₁ + x₂)/√2 along it and v = (x₂ − x₁)/√2 across it. The band enclosing every point is Δp = √2·R(x̄ᵢ) = {rangeP} long and Δm = R(dᵢ)/√2 = {rangeM} wide (ratio {rangeRatio}); at ±3 standard deviations Δp = 6√2·s_x̄ = {sdP} and Δm = 6·s_d/√2 = {sdM} (ratio {sdRatio}). The {band} band is held to the guide Δp/Δm ≥ {guide}.", "Gráfica de concordancia de mediciones de {n} piezas leídas dos veces, cada par girado sobre la línea de concordancia, u = (x₁ + x₂)/√2 a lo largo y v = (x₂ − x₁)/√2 a lo ancho. La banda que encierra todos los puntos mide Δp = √2·R(x̄ᵢ) = {rangeP} de largo y Δm = R(dᵢ)/√2 = {rangeM} de ancho (cociente {rangeRatio}); con ±3 desviaciones estándar Δp = 6√2·s_x̄ = {sdP} y Δm = 6·s_d/√2 = {sdM} (cociente {sdRatio}). La banda {band} se compara con la guía Δp/Δm ≥ {guide}.";
    detailsMgBandRange: "enclosing every point", "que encierra todos los puntos";
    detailsMgBandSd: "of ±3 standard deviations", "de ±3 desviaciones estándar";
    detailsMgSigmas: "σ_m = s_d/√2 = {m}, σ_p = √(s_x̄² − σ_m²/2) = {p} (0 when negative) and a single reading's σ = √(σ_p² + σ_m²) = {total}; the measurement takes {share}% of it.", "σ_m = s_d/√2 = {m}, σ_p = √(s_x̄² − σ_m²/2) = {p} (0 si es negativa) y la σ de una sola lectura = √(σ_p² + σ_m²) = {total}; la medición se lleva el {share}% de ella.";
    detailsMgBias: "Bias: d̄ = {bias}, s_d = {sd}, t = d̄/(s_d/√n) = {t} on {df} degrees of freedom, p = {p}; the {level} interval for the mean difference runs from {lower} to {upper}.", "Sesgo: d̄ = {bias}, s_d = {sd}, t = d̄/(s_d/√n) = {t} con {df} grados de libertad, p = {p}; el intervalo de {level} para la diferencia media va de {lower} a {upper}.";
    detailsMgNoBias: "Bias: every difference is the same, d̄ = {bias}, so there is no spread to test it against.", "Sesgo: todas las diferencias son iguales, d̄ = {bias}, así que no hay dispersión contra la cual probarlo.";
    detailsMgReference: "After Keki and Adi Bhote, World Class Quality (2nd ed., AMACOM, 2000), which checks the measurement before a dominant-cause search by plotting two readings of each of about 30 parts and asks that the band be at least 6 times as long as it is wide; the band of ±3 standard deviations and the split of the spread follow the usual analysis of paired readings.", "Según Keki y Adi Bhote, World Class Quality (2.ª ed., AMACOM, 2000), que revisa la medición antes de una búsqueda de la causa dominante graficando dos lecturas de cada una de unas 30 piezas y pide que la banda sea al menos 6 veces más larga que ancha; la banda de ±3 desviaciones estándar y la división de la dispersión siguen el análisis usual de lecturas pareadas.";
    detailsTpMethod: "Least squares on {n} pairs: ŷ = b₀ + b₁x with b₁ = Sxy/Sxx = {slope} (SE {se}, t = {t}, p = {p} on {df} degrees of freedom), b₀ = {intercept}, s = √(SSE/(n − 2)) = {s} and R² = {rsq}.", "Mínimos cuadrados con {n} pares: ŷ = b₀ + b₁x con b₁ = Sxy/Sxx = {slope} (EE {se}, t = {t}, p = {p} con {df} grados de libertad), b₀ = {intercept}, s = √(SCE/(n − 2)) = {s} y R² = {rsq}.";
    detailsTpBandSigma: "The band's half-width is h = k·s = {k} × {s} = {half}.", "El semiancho de la banda es h = k·s = {k} × {s} = {half}.";
    detailsTpBandEnclose: "The band's half-width is the largest residual in size, h = max|eᵢ| = {half}, so the parallel lines enclose every point, as Bhote draws them.", "El semiancho de la banda es el residuo más grande en tamaño, h = máx|eᵢ| = {half}, así que las líneas paralelas encierran todos los puntos, como las dibuja Bhote.";
    detailsTpBandPrediction: "The band's half-width is the {level} prediction interval's at x̄, h = t(1 − α/2, n − 2)·s·√(1 + 1/n) = {mult} × {s} = {half}; away from x̄ the interval widens, so the band is narrowest at the center.", "El semiancho de la banda es el del intervalo de predicción de {level} en x̄, h = t(1 − α/2, n − 2)·s·√(1 + 1/n) = {mult} × {s} = {half}; lejos de x̄ el intervalo se ensancha, así que la banda es más estrecha en el centro.";
    detailsTpRising: "With b₁ > 0 the lower band line meets LSL at x = x̄ + (LSL + h − ȳ)/b₁ and the upper band line meets USL at x = x̄ + (USL − h − ȳ)/b₁, with x̄ = {xbar} and ȳ = {ybar}.", "Con b₁ > 0 la línea inferior de la banda cruza LIE en x = x̄ + (LIE + h − ȳ)/b₁ y la superior cruza LSE en x = x̄ + (LSE − h − ȳ)/b₁, con x̄ = {xbar} y ȳ = {ybar}.";
    detailsTpFalling: "With b₁ < 0 the ends swap: the upper band line meets USL at the low end, x = x̄ + (USL − h − ȳ)/b₁, and the lower band line meets LSL at the high end, x = x̄ + (LSL + h − ȳ)/b₁, with x̄ = {xbar} and ȳ = {ybar}.", "Con b₁ < 0 los extremos se intercambian: la línea superior de la banda cruza LSE en el extremo bajo, x = x̄ + (LSE − h − ȳ)/b₁, y la inferior cruza LIE en el extremo alto, x = x̄ + (LIE + h − ȳ)/b₁, con x̄ = {xbar} y ȳ = {ybar}.";
    detailsTpFlat: "With b₁ = 0 no x moves the output: the band ȳ ± h = {ybar} ± {half} either fits the specification or does not.", "Con b₁ = 0 ningún x mueve la salida: la banda ȳ ± h = {ybar} ± {half} cabe en la especificación o no.";
    detailsTpReference: "After Keki and Adi Bhote, World Class Quality (2nd ed., AMACOM, 2000), on setting realistic tolerances from a scatter plot of the dominant cause against the output, and Juran's Quality Handbook (5th ed., 1999), on tolerances set through a regression; the band by a prediction interval follows Montgomery, Peck and Vining, Introduction to Linear Regression Analysis, section 2.5.", "Según Keki y Adi Bhote, World Class Quality (2.ª ed., AMACOM, 2000), sobre fijar tolerancias realistas a partir de un diagrama de dispersión de la causa dominante contra la salida, y el Juran's Quality Handbook (5.ª ed., 1999), sobre tolerancias fijadas mediante una regresión; la banda por un intervalo de predicción sigue a Montgomery, Peck y Vining, Introduction to Linear Regression Analysis, sección 2.5.";
}

fn f(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or(f64::NAN)
}

/// The measurement agreement plot.
pub fn agreement_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let first = json!(meta["first"].as_str().unwrap_or_default());
    let second = json!(meta["second"].as_str().unwrap_or_default());
    let n = f(value, "n");
    let sd_band = value["band"].as_str() == Some("sd");
    let stat = |x: f64| num("stat", x);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    plain.push(join(vec![
        m("plainMgAsk", &[("n", num("count", n)), ("first", first.clone()), ("second", second.clone())]),
        p("plainMgChart"),
    ]));
    let mut said = vec![m(
        if sd_band { "plainMgLongSd" } else { "plainMgLong" },
        &[("dp", stat(f(value, "deltaP"))), ("dm", stat(f(value, "deltaM")))],
    )];
    let passes = value["passes"].as_bool() == Some(true);
    said.push(match value["ratio"].as_f64() {
        Some(ratio) => m(
            if passes { "plainMgPasses" } else { "plainMgFails" },
            &[("ratio", num("fixed1", ratio)), ("guide", num("number", f(value, "guide")))],
        ),
        None => p("plainMgExact"),
    });
    plain.push(join(said));
    let mut said = vec![m("plainMgShare", &[("m", stat(f(value, "sigmaM"))), ("p", stat(f(value, "sigmaP")))])];
    let level = f(value, "level");
    let bias = f(value, "bias");
    if let Some(pv) = value["p"].as_f64() {
        said.push(if pv < 1.0 - level {
            m(
                "plainMgBias",
                &[
                    ("bias", stat(bias.abs())),
                    ("way", p(if bias > 0.0 { "plainMgHigher" } else { "plainMgLower" })),
                    ("chance", chance(pv)),
                ],
            )
        } else {
            m("plainMgNoBias", &[("bias", stat(bias.abs())), ("chance", chance(pv))])
        });
    }
    plain.push(join(said));
    let mut last = vec![p(if passes { "plainMgNextGood" } else { "plainMgNextBad" })];
    if n < 20.0 {
        last.push(m("plainMgFew", &[("n", num("count", n))]));
    }
    plain.push(join(last));

    details.push(m(
        "detailsMgMethod",
        &[
            ("n", num("count", n)),
            ("rangeP", num("sig6", f(value, "rangeP"))),
            ("rangeM", num("sig6", f(value, "rangeM"))),
            ("rangeRatio", num("sig4", f(value, "rangeRatio"))),
            ("sdP", num("sig6", f(value, "sdP"))),
            ("sdM", num("sig6", f(value, "sdM"))),
            ("sdRatio", num("sig4", f(value, "sdRatio"))),
            ("band", p(if sd_band { "detailsMgBandSd" } else { "detailsMgBandRange" })),
            ("guide", num("number", f(value, "guide"))),
        ],
    ));
    let total = f(value, "sigmaTotal");
    details.push(m(
        "detailsMgSigmas",
        &[
            ("m", num("sig6", f(value, "sigmaM"))),
            ("p", num("sig6", f(value, "sigmaP"))),
            ("total", num("sig6", total)),
            ("share", num("fixed2", f(value, "shareM") * 100.0)),
        ],
    ));
    details.push(match value["p"].as_f64() {
        Some(pv) => m(
            "detailsMgBias",
            &[
                ("bias", num("sig6", bias)),
                ("sd", num("sig6", f(value, "sdDifference"))),
                ("t", num("fixed3", f(value, "t"))),
                ("df", num("count", f(value, "df"))),
                ("p", p_shown(pv)),
                ("level", num("percent", level)),
                ("lower", num("sig6", f(value, "biasLower"))),
                ("upper", num("sig6", f(value, "biasUpper"))),
            ],
        ),
        None => m("detailsMgNoBias", &[("bias", num("sig6", bias))]),
    });
    details.push(p("detailsMgReference"));
    (plain, details)
}

/// The realistic tolerance parallelogram.
pub fn parallelogram_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let x = json!(meta["x"].as_str().unwrap_or_default());
    let y = json!(meta["y"].as_str().unwrap_or_default());
    let n = f(value, "n");
    let slope = f(value, "slope");
    let half = f(value, "half");
    let fits = value["fits"].as_bool() == Some(true);
    let (low, high) = (value["low"].as_f64(), value["high"].as_f64());
    let sig = |v: f64| num("sig6", v);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    plain.push(join(vec![m("plainTpAsk", &[("x", x.clone()), ("y", y.clone()), ("n", num("count", n))]), p("plainTpChart")]));
    let mut said = Vec::new();
    if slope == 0.0 {
        said.push(m("plainTpFlat", &[("x", x.clone()), ("y", y.clone())]));
    } else {
        said.push(m("plainTpLine", &[("x", x.clone()), ("y", y.clone()), ("slope", sig(slope)), ("s", sig(f(value, "s")))]));
        if let Some(pv) = value["pSlope"].as_f64().filter(|pv| *pv >= 0.05) {
            said.push(m("plainTpWeak", &[("chance", chance(pv)), ("x", x.clone()), ("y", y.clone())]));
        }
    }
    plain.push(join(said));
    let mut said = vec![match value["band"].as_str() {
        Some("enclose") => m("plainTpBandEnclose", &[("half", sig(half))]),
        Some("prediction") => m("plainTpBandPrediction", &[("half", sig(half)), ("share", share(meta["level"].as_f64().unwrap_or(0.95)))]),
        _ => m("plainTpBandSigma", &[("half", sig(half)), ("k", num("number", f(value, "multiplier")))]),
    }];
    if slope == 0.0 {
        said.push(m(if fits { "plainTpFlatFits" } else { "plainTpFlatFails" }, &[("x", x.clone())]));
    } else if !fits {
        said.push(m("plainTpNone", &[("x", x.clone())]));
    } else {
        said.push(match (low, high) {
            (Some(low), Some(high)) => m("plainTpBoth", &[("y", y.clone()), ("x", x.clone()), ("low", sig(low)), ("high", sig(high))]),
            (Some(low), None) => m("plainTpAtLeast", &[("y", y.clone()), ("x", x.clone()), ("low", sig(low))]),
            (None, Some(high)) => m("plainTpAtMost", &[("y", y.clone()), ("x", x.clone()), ("high", sig(high))]),
            (None, None) => m("plainTpFlatFits", &[("x", x.clone())]),
        });
        if slope < 0.0 && low.is_some() && high.is_some() {
            said.push(m("plainTpFalling", &[("y", y.clone()), ("x", x.clone())]));
        }
        if let Some(share) = value["bandShare"].as_f64() {
            said.push(m("plainTpShare", &[("pct", num("fixed2", share * 100.0)), ("x", x.clone())]));
        }
        let (x_min, x_max) = (f(value, "xMin"), f(value, "xMax"));
        if low.is_some_and(|l| l < x_min) || high.is_some_and(|h| h > x_max) {
            said.push(p("plainTpBeyond"));
        }
    }
    plain.push(join(said));
    // The next step: a range to write down only where the slope stands out from chance.
    let shown = value["pSlope"].as_f64().is_none_or(|pv| pv < 0.05);
    plain.push(if !fits {
        p("plainTpNextNone")
    } else if slope == 0.0 {
        m("plainTpNextFlat", &[("x", x.clone())])
    } else if shown {
        m("plainTpNext", &[("x", x.clone())])
    } else {
        m("plainTpNextWeak", &[("x", x.clone()), ("y", y.clone())])
    });

    details.push(m(
        "detailsTpMethod",
        &[
            ("n", num("count", n)),
            ("slope", sig(slope)),
            ("se", sig(f(value, "seSlope"))),
            ("t", num("fixed3", f(value, "tSlope"))),
            ("p", value["pSlope"].as_f64().map_or_else(|| num("p", f64::NAN), p_shown)),
            ("df", num("count", f(value, "df"))),
            ("intercept", sig(f(value, "intercept"))),
            ("s", sig(f(value, "s"))),
            ("rsq", num("fixed4", f(value, "rSq"))),
        ],
    ));
    details.push(match value["band"].as_str() {
        Some("enclose") => m("detailsTpBandEnclose", &[("half", sig(half))]),
        Some("prediction") => m(
            "detailsTpBandPrediction",
            &[
                ("level", num("percent", meta["level"].as_f64().unwrap_or(0.95))),
                ("mult", num("sig6", f(value, "multiplier"))),
                ("s", sig(f(value, "s"))),
                ("half", sig(half)),
            ],
        ),
        _ => m("detailsTpBandSigma", &[("k", num("number", f(value, "multiplier"))), ("s", sig(f(value, "s"))), ("half", sig(half))]),
    });
    let means = [("xbar", sig(f(value, "xMean"))), ("ybar", sig(f(value, "yMean")))];
    details.push(if slope > 0.0 {
        m("detailsTpRising", &means)
    } else if slope < 0.0 {
        m("detailsTpFalling", &means)
    } else {
        m("detailsTpFlat", &[("ybar", sig(f(value, "yMean"))), ("half", sig(half))])
    });
    details.push(p("detailsTpReference"));
    (plain, details)
}
