//! In plain words and The details for the VDA 5 study and the acceptance control chart (P8f), with
//! the words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{chance, join, m, num, p};

words! {
    // The VDA 5 study: tables and readings.
    vdBudget: "Uncertainty budget", "Presupuesto de incertidumbre";
    vdComponent: "Component", "Componente";
    vdStage: "Stage", "Etapa";
    vdStageMs: "Measurement system (MS)", "Sistema de medición (MS)";
    vdStageMp: "Measurement process (MP)", "Proceso de medición (MP)";
    vdKind: "Found as", "Obtenido como";
    vdKindStandard: "Standard deviation", "Desviación estándar";
    vdKindExpanded: "Expanded uncertainty", "Incertidumbre expandida";
    vdKindRectangular: "Half-width of limits (÷√3)", "Semiancho de límites (÷√3)";
    vdKindResolution: "Resolution (÷√12)", "Resolución (÷√12)";
    vdKindRepeatability: "Repeatability", "Repetibilidad";
    vdValue: "Value", "Valor";
    vdFactor: "k", "k";
    vdU: "Standard uncertainty u", "Incertidumbre estándar u";
    vdBigU: "Expanded uncertainty U", "Incertidumbre expandida U";
    vdCounted: "Counted in", "Se cuenta en";
    vdCountedBoth: "MS and MP", "MS y MP";
    vdCountedMs: "MS", "MS";
    vdCountedMp: "MP", "MP";
    vdCountedNeither: "Neither (a larger overlapping component counts)", "Ninguna (cuenta un componente traslapado mayor)";
    vdShareMs: "Share of u²(MS) %", "Parte de u²(MS) %";
    vdShareMp: "Share of u²(MP) %", "Parte de u²(MP) %";
    vdFromReadingsRepeatability: "Repeatability on the reference (from the readings)", "Repetibilidad en el patrón (de las lecturas)";
    vdFromReadingsBias: "Bias on the reference (from the readings)", "Sesgo en el patrón (de las lecturas)";
    vdCapability: "Capability ratios", "Índices de capacidad";
    vdQ: "Q = 2U/TOL %", "Q = 2U/TOL %";
    vdQLimit: "Largest Q allowed %", "Q máximo permitido %";
    vdVerdict: "Verdict", "Veredicto";
    vdPass: "Capable", "Capaz";
    vdFail: "Not capable", "No capaz";
    vdSpec: "Specification and conformance zone", "Especificación y zona de conformidad";
    vdItem: "Item", "Concepto";
    vdAmount: "Value", "Valor";
    vdTolerance: "Tolerance TOL", "Tolerancia TOL";
    vdLsl: "Lower specification limit", "Límite inferior de especificación";
    vdUsl: "Upper specification limit", "Límite superior de especificación";
    vdCoverage: "Coverage factor k", "Factor de cobertura k";
    vdZoneLower: "Conformance zone from", "Zona de conformidad desde";
    vdZoneUpper: "Conformance zone to", "Zona de conformidad hasta";
    vdZone: "Conformance zone", "Zona de conformidad";
    vdResolutionCaption: "Resolution", "Resolución";
    vdResolution: "Resolution", "Resolución";
    vdResolutionShare: "Share of the tolerance %", "Parte de la tolerancia %";
    vdResolutionLimit: "Largest share allowed %", "Parte máxima permitida %";
    vdReadingsCaption: "Readings of the reference ({name})", "Lecturas del patrón ({name})";
    vdN: "N", "N";
    vdMean: "Mean", "Media";
    vdSd: "StDev", "Desv. est.";
    vdReference: "Reference", "Referencia";
    vdBias: "Bias", "Sesgo";
    glossaryVdU: "a component's spread as a standard deviation: a standard deviation as it is, an expanded uncertainty over its k, limits' half-width over √3, a resolution over √12.", "la dispersión de un componente como desviación estándar: una desviación estándar tal cual, una incertidumbre expandida entre su k, el semiancho de unos límites entre √3, una resolución entre √12.";
    glossaryVdBigU: "U = k·u, the half-width of the range that holds the true value with the coverage k gives (about 95% for k = 2).", "U = k·u, el semiancho del rango que contiene el valor verdadero con la cobertura que da k (cerca de 95% con k = 2).";
    glossaryVdQ: "the capability ratio Q = 2U/TOL, the share of the tolerance the measurement's uncertainty takes.", "el índice de capacidad Q = 2U/TOL, la parte de la tolerancia que ocupa la incertidumbre de la medición.";
    glossaryVdZone: "the specification less U_MP at each end: a reading inside it proves the part conforms.", "la especificación menos U_MP en cada extremo: una lectura dentro de ella prueba que la pieza cumple.";
    vdReadMs: "Q_MS = {q}% against at most {limit}%: {verdict}.", "Q_MS = {q}% contra un máximo de {limit}%: {verdict}.";
    vdReadMp: "Q_MP = {q}% against at most {limit}%: {verdict}.", "Q_MP = {q}% contra un máximo de {limit}%: {verdict}.";
    vdReadResolution: "The resolution is {share}% of the tolerance against at most {limit}%.", "La resolución es {share}% de la tolerancia contra un máximo de {limit}%.";

    // The VDA 5 study: In plain words.
    plainVdIntro: "This study adds up every source of doubt in a measurement, such as the gauge's calibration, its smallest step and its repeatability, how far its readings scatter when the same part is measured again, into one figure: how far a reading may lie from the true value.", "Este estudio suma todas las fuentes de duda de una medición, como la calibración del instrumento, su paso más pequeño y su repetibilidad, cuánto se dispersan sus lecturas cuando se mide la misma pieza otra vez, en una sola cifra: qué tan lejos puede quedar una lectura del valor verdadero.";
    plainVdMs: "The gauge on its own may read as much as {big} away from the true value, either way; twice that is {q}% of the {tol} the drawing allows between its limits.", "El instrumento por sí solo puede leer hasta {big} lejos del valor verdadero, hacia cualquier lado; el doble de eso es {q}% de los {tol} que el plano permite entre sus límites.";
    plainVdMsPass: "At most {limit}% is allowed, so the gauge is fine enough for this part.", "Se permite como máximo {limit}%, así que el instrumento es lo bastante fino para esta pieza.";
    plainVdMsFail: "At most {limit}% is allowed, so the gauge itself is too coarse for this part, before anything else is counted.", "Se permite como máximo {limit}%, así que el instrumento mismo es demasiado burdo para esta pieza, antes de contar cualquier otra cosa.";
    plainVdMp: "In use on real parts, with the people, the parts' own shape and the room's temperature added, a reading may lie as much as {big} away, {q}% of the room the drawing allows.", "En uso sobre piezas reales, sumando a las personas, la forma propia de las piezas y la temperatura del cuarto, una lectura puede quedar hasta {big} lejos, {q}% del margen que permite el plano.";
    plainVdMpPass: "At most {limit}% is allowed, so the whole way of measuring is good enough.", "Se permite como máximo {limit}%, así que toda la forma de medir es suficientemente buena.";
    plainVdMpFail: "At most {limit}% is allowed, so the whole way of measuring takes too much of the room the drawing allows.", "Se permite como máximo {limit}%, así que toda la forma de medir ocupa demasiado del margen que permite el plano.";
    plainVdMsOnly: "Only the gauge's own sources were given, so this says nothing yet about measuring real parts on the shop floor.", "Solo se dieron las fuentes propias del instrumento, así que esto todavía no dice nada de medir piezas reales en el taller.";
    plainVdResolutionOk: "Its smallest step, {step}, is {share}% of that room, within the {limit}% allowed.", "Su paso más pequeño, {step}, es {share}% de ese margen, dentro del {limit}% permitido.";
    plainVdResolutionPoor: "Its smallest step, {step}, is {share}% of that room, more than the {limit}% allowed: the gauge cannot show small enough changes.", "Su paso más pequeño, {step}, es {share}% de ese margen, más que el {limit}% permitido: el instrumento no puede mostrar cambios lo bastante pequeños.";
    plainVdTop: "The biggest source of doubt is {name}, {share}% of the whole; making it smaller helps most.", "La mayor fuente de duda es {name}, {share}% del total; reducirla es lo que más ayuda.";
    plainVdZoneBoth: "So a reading proves a part is good only between {lower} and {upper}, the limits pulled in by that doubt; a reading between those and the limits cannot tell a good part from a bad one.", "Así que una lectura prueba que una pieza es buena solo entre {lower} y {upper}, los límites recortados por esa duda; una lectura entre esos valores y los límites no distingue una pieza buena de una mala.";
    plainVdZoneLower: "So a reading proves a part is good only above {lower}, the lower limit pulled in by that doubt.", "Así que una lectura prueba que una pieza es buena solo por encima de {lower}, el límite inferior recortado por esa duda.";
    plainVdZoneUpper: "So a reading proves a part is good only below {upper}, the upper limit pulled in by that doubt.", "Así que una lectura prueba que una pieza es buena solo por debajo de {upper}, el límite superior recortado por esa duda.";
    plainVdZoneNone: "The doubt is wider than the room the drawing allows, so no reading can prove a part is good.", "La duda es más ancha que el margen que permite el plano, así que ninguna lectura puede probar que una pieza es buena.";
    plainVdNextPass: "Next: use the gauge, judge parts against the narrower range, and repeat the study when the gauge, the place or the people change.", "Siguiente paso: usa el instrumento, juzga las piezas contra el rango más estrecho y repite el estudio cuando cambien el instrumento, el lugar o las personas.";
    plainVdNextFail: "Next: make the biggest source smaller first, such as a better calibration, a finer gauge, a steadier room or more training, then repeat the study.", "Siguiente paso: reduce primero la mayor fuente, como una mejor calibración, un instrumento más fino, un cuarto más estable o más capacitación, y repite el estudio.";

    // The VDA 5 study: The details.
    detailsVdRules: "Standard uncertainties after the GUM (JCGM 100:2008) as VDA volume 5 and ISO 22514-7 apply them: a standard deviation as it is, U/k, a/√3 for limits ±a, RE/√12 for a resolution; of the resolution and repeatability components only the largest counts, among the system's for u_MS and among all for u_MP.", "Incertidumbres estándar según la GUM (JCGM 100:2008) como las aplican el volumen 5 de VDA e ISO 22514-7: una desviación estándar tal cual, U/k, a/√3 para límites ±a, RE/√12 para una resolución; de los componentes de resolución y repetibilidad solo cuenta el mayor, entre los del sistema para u_MS y entre todos para u_MP.";
    detailsVdReadings: "The {n} readings of the reference {reference} give a mean of {mean}, s = {sd} (the system's repeatability) and a bias of {bias}, counted as |bias|/√3.", "Las {n} lecturas del patrón {reference} dan una media de {mean}, s = {sd} (la repetibilidad del sistema) y un sesgo de {bias}, contado como |sesgo|/√3.";
    detailsVdMs: "u_MS = √Σu² = {u}, U_MS = k·u_MS = {big} with k = {k}, Q_MS = 2U_MS/TOL = {q}% for TOL = {tol} (at most {limit}%).", "u_MS = √Σu² = {u}, U_MS = k·u_MS = {big} con k = {k}, Q_MS = 2U_MS/TOL = {q}% para TOL = {tol} (máximo {limit}%).";
    detailsVdMp: "u_MP = √Σu² = {u}, U_MP = {big}, Q_MP = {q}% (at most {limit}%).", "u_MP = √Σu² = {u}, U_MP = {big}, Q_MP = {q}% (máximo {limit}%).";
    detailsVdResolution: "%RE = RE/TOL = {share}% (at most {limit}%).", "%RE = RE/TOL = {share}% (máximo {limit}%).";
    detailsVdZone: "The conformance zone, where a reading proves conformance (ISO 14253-1), is the specification less U_MP at each end: {share}% of the tolerance is left.", "La zona de conformidad, donde una lectura prueba la conformidad (ISO 14253-1), es la especificación menos U_MP en cada extremo: queda {share}% de la tolerancia.";
    detailsVdZoneOne: "The conformance zone, where a reading proves conformance (ISO 14253-1), ends U_MP inside the one limit given: {share}% of the tolerance is left.", "La zona de conformidad, donde una lectura prueba la conformidad (ISO 14253-1), termina U_MP dentro del único límite dado: queda {share}% de la tolerancia.";

    // The acceptance control chart: tables, charts and readings.
    acSummary: "Summary", "Resumen";
    acSettings: "The chart", "La gráfica";
    acItem: "Item", "Concepto";
    acValue: "Value", "Valor";
    acSigmaGiven: "Standard deviation (given)", "Desviación estándar (dada)";
    acSigmaPooled: "Standard deviation (pooled)", "Desviación estándar (combinada)";
    acSigmaSbar: "Standard deviation (Sbar)", "Desviación estándar (Sbar)";
    acSigmaRbar: "Standard deviation (Rbar)", "Desviación estándar (Rbar)";
    acSigmaMr: "Standard deviation (average moving range)", "Desviación estándar (rango móvil promedio)";
    acLsl: "Lower specification limit", "Límite inferior de especificación";
    acUsl: "Upper specification limit", "Límite superior de especificación";
    acLapl: "Lower acceptable process level (LAPL)", "Nivel aceptable inferior del proceso (LAPL)";
    acUapl: "Upper acceptable process level (UAPL)", "Nivel aceptable superior del proceso (UAPL)";
    acLrpl: "Lower rejectable process level (LRPL)", "Nivel rechazable inferior del proceso (LRPL)";
    acUrpl: "Upper rejectable process level (URPL)", "Nivel rechazable superior del proceso (URPL)";
    acCp: "Cp", "Cp";
    acP1: "Acceptable fraction beyond a limit p₁ (%)", "Fracción aceptable fuera de un límite p₁ (%)";
    acAlpha: "Risk of a false alarm α", "Riesgo de falsa alarma α";
    acZP1: "z(p₁)", "z(p₁)";
    acZAlpha: "z(α)", "z(α)";
    acP2: "Rejectable fraction beyond a limit p₂ (%)", "Fracción rechazable fuera de un límite p₂ (%)";
    acBeta: "Risk of missing it β", "Riesgo de no detectarla β";
    acZP2: "z(p₂)", "z(p₂)";
    acZBeta: "z(β)", "z(β)";
    acNExact: "Subgroup size for both risks (exact)", "Tamaño de subgrupo para ambos riesgos (exacto)";
    acN: "Subgroup size for both risks", "Tamaño de subgrupo para ambos riesgos";
    acSubgroups: "Points charted", "Puntos graficados";
    acBeyondCount: "Means past the limits", "Medias fuera de los límites";
    acPoints: "Points", "Puntos";
    acSubgroup: "Subgroup", "Subgrupo";
    acMean: "Mean", "Media";
    acLacl: "LACL", "LACI";
    acUacl: "UACL", "LACS";
    acPpm: "Expected beyond the specification (PPM)", "Esperado fuera de la especificación (PPM)";
    acBeyond: "Past the limits", "Fuera de los límites";
    acBeyondYes: "Yes", "Sí";
    acChart: "Acceptance control chart of {name}", "Gráfica de control de aceptación de {name}";
    acMiddle: "Middle of the specification", "Centro de la especificación";
    acCenterMean: "Mean", "Media";
    acKey: "Means past the acceptance control limits are red.", "Las medias fuera de los límites de control de aceptación están en rojo.";
    acApl: "Acceptable process level (APL)", "Nivel aceptable del proceso (APL)";
    acAcl: "Acceptance control limit (ACL)", "Límite de control de aceptación (ACL)";
    acRpl: "Rejectable process level (RPL)", "Nivel rechazable del proceso (RPL)";
    glossaryAcApl: "the farthest the process mean may sit from the middle while no more than p₁ of the parts fall beyond the nearer specification limit: USL − z(p₁)σ and LSL + z(p₁)σ.", "lo más lejos del centro que puede estar la media del proceso sin que más de p₁ de las piezas caigan fuera del límite de especificación más cercano: USL − z(p₁)σ y LSL + z(p₁)σ.";
    glossaryAcAcl: "an APL moved out by z(α)σ/√n, so a process at its APL signals only with chance α.", "un APL desplazado hacia afuera z(α)σ/√n, así que un proceso en su APL da señal solo con probabilidad α.";
    glossaryAcRpl: "the process level at which p₂ of the parts fall beyond a limit, which the chart should catch with chance 1 − β.", "el nivel del proceso en que p₂ de las piezas caen fuera de un límite, que la gráfica debe detectar con probabilidad 1 − β.";
    acReadNone: "No mean is past its acceptance control limits.", "Ninguna media está fuera de sus límites de control de aceptación.";
    acReadSome: "Means past their acceptance control limits: {list}.", "Medias fuera de sus límites de control de aceptación: {list}.";
    acReadN: "Subgroups of {n} meet both risks.", "Subgrupos de {n} cumplen ambos riesgos.";

    // The acceptance control chart: In plain words.
    plainAcIntro: "This control chart follows the averages of {name} in time order, each the average of a small group of parts measured together.", "Esta gráfica de control sigue los promedios de {name} en el orden en que se tomaron, cada uno el promedio de un grupo pequeño de piezas medidas juntas.";
    plainAcIntroSingle: "This control chart follows the values of {name} in time order, one at a time.", "Esta gráfica de control sigue los valores de {name} en el orden en que se tomaron, uno por uno.";
    plainAcWhy: "Its lines come from the drawing's limits rather than from the process's own ups and downs: the process may drift, as long as it keeps almost every part inside the limits.", "Sus líneas salen de los límites del plano y no de las subidas y bajadas propias del proceso: el proceso puede moverse, mientras mantenga casi todas las piezas dentro de los límites.";
    plainAcSdGiven: "The typical distance of a single part from its average, its standard deviation, is {sigma}, as you gave it.", "La distancia típica de una pieza a su promedio, su desviación estándar, es {sigma}, como la diste.";
    plainAcSdData: "The typical distance of a single part from its average, its standard deviation, is {sigma}, worked out from the data.", "La distancia típica de una pieza a su promedio, su desviación estándar, es {sigma}, calculada con los datos.";
    plainAcLevelsBoth: "The average may run as low as {lapl} or as high as {uapl} and still leave no more than {p1}% of the parts beyond {lsl} or {usl}; the lines sit a little beyond those, at {lacl} and {uacl}, so an average right at those levels crosses a line by chance only {chance}.", "El promedio puede bajar hasta {lapl} o subir hasta {uapl} y aun así dejar no más de {p1}% de las piezas fuera de {lsl} o {usl}; las líneas quedan un poco más allá, en {lacl} y {uacl}, así que un promedio justo en esos niveles cruza una línea por azar solo {chance}.";
    plainAcLevelsUpper: "The average may run as high as {uapl} and still leave no more than {p1}% of the parts above {usl}; the line sits a little beyond, at {uacl}, so an average right at that level crosses it by chance only {chance}.", "El promedio puede subir hasta {uapl} y aun así dejar no más de {p1}% de las piezas arriba de {usl}; la línea queda un poco más allá, en {uacl}, así que un promedio justo en ese nivel la cruza por azar solo {chance}.";
    plainAcLevelsLower: "The average may run as low as {lapl} and still leave no more than {p1}% of the parts below {lsl}; the line sits a little beyond, at {lacl}, so an average right at that level crosses it by chance only {chance}.", "El promedio puede bajar hasta {lapl} y aun así dejar no más de {p1}% de las piezas abajo de {lsl}; la línea queda un poco más allá, en {lacl}, así que un promedio justo en ese nivel la cruza por azar solo {chance}.";
    plainAcNone: "No average crosses a line: the process is keeping its parts inside the limits, wherever it has drifted.", "Ningún promedio cruza una línea: el proceso mantiene sus piezas dentro de los límites, a donde sea que se haya movido.";
    plainAcUp: "{count} of {points} averages cross the upper line, the first at {first}: the average there, {mean}, would put about {ppm} parts in a million beyond the limits.", "{count} de {points} promedios cruzan la línea superior, el primero en {first}: el promedio ahí, {mean}, pondría cerca de {ppm} piezas por millón fuera de los límites.";
    plainAcDown: "{count} of {points} averages cross the lower line, the first at {first}: the average there, {mean}, would put about {ppm} parts in a million beyond the limits.", "{count} de {points} promedios cruzan la línea inferior, el primero en {first}: el promedio ahí, {mean}, pondría cerca de {ppm} piezas por millón fuera de los límites.";
    plainAcUpOne: "1 of {points} averages crosses the upper line, at {first}: the average there, {mean}, would put about {ppm} parts in a million beyond the limits.", "1 de {points} promedios cruza la línea superior, en {first}: el promedio ahí, {mean}, pondría cerca de {ppm} piezas por millón fuera de los límites.";
    plainAcDownOne: "1 of {points} averages crosses the lower line, at {first}: the average there, {mean}, would put about {ppm} parts in a million beyond the limits.", "1 de {points} promedios cruza la línea inferior, en {first}: el promedio ahí, {mean}, pondría cerca de {ppm} piezas por millón fuera de los límites.";
    plainAcBoth: "{count} of {points} averages cross a line, some above and some below, the first at {first}: the process has wandered too far both ways.", "{count} de {points} promedios cruzan una línea, unos arriba y otros abajo, el primero en {first}: el proceso se alejó demasiado hacia ambos lados.";
    plainAcSize: "To catch a process that puts {p2}% of its parts beyond a limit {catch}, while raising a false alarm on a good one only {chance}, each group needs {n} parts.", "Para detectar un proceso que pone {p2}% de sus piezas fuera de un límite {catch}, dando una falsa alarma en uno bueno solo {chance}, cada grupo necesita {n} piezas.";
    plainAcSizeShort: "Your groups have {have}, fewer than that, so a bad drift is more likely to slip through.", "Tus grupos tienen {have}, menos que eso, así que es más probable que se escape un mal movimiento.";
    plainAcNextQuiet: "Next: keep adding groups to the chart; no adjustment is needed while the averages stay between the lines.", "Siguiente paso: sigue agregando grupos a la gráfica; no hace falta ajustar mientras los promedios queden entre las líneas.";
    plainAcNextShift: "Next: bring the average back toward {center}, and check the parts made since {first}.", "Siguiente paso: regresa el promedio hacia {center} y revisa las piezas hechas desde {first}.";

    // The acceptance control chart: The details.
    detailsAcLevels: "Acceptance control chart (Freund, 1957; Montgomery, Introduction to Statistical Quality Control): APLs USL − z(p₁)σ and LSL + z(p₁)σ with z(p₁) = {z1}, ACLs UAPL + z(α)σ/√n and LAPL − z(α)σ/√n with z(α) = {za}, for p₁ = {p1}% and α = {alpha}.", "Gráfica de control de aceptación (Freund, 1957; Montgomery, Introduction to Statistical Quality Control): APL USL − z(p₁)σ y LSL + z(p₁)σ con z(p₁) = {z1}, ACL UAPL + z(α)σ/√n y LAPL − z(α)σ/√n con z(α) = {za}, para p₁ = {p1}% y α = {alpha}.";
    detailsAcSigmaGiven: "σ = {sigma}, given.", "σ = {sigma}, dada.";
    detailsAcSigmaPooled: "σ = {sigma}, the pooled standard deviation within subgroups over c4(d + 1), d its degrees of freedom.", "σ = {sigma}, la desviación estándar combinada dentro de subgrupos entre c4(d + 1), d sus grados de libertad.";
    detailsAcSigmaSbar: "σ = {sigma} by Sbar: each subgroup's s/c4(n), weighted by c4²/(1 − c4²).", "σ = {sigma} por Sbar: el s/c4(n) de cada subgrupo, ponderado por c4²/(1 − c4²).";
    detailsAcSigmaRbar: "σ = {sigma} by Rbar: each subgroup's R/d2(n), weighted by d2²/d3².", "σ = {sigma} por Rbar: el R/d2(n) de cada subgrupo, ponderado por d2²/d3².";
    detailsAcSigmaMr: "σ = {sigma}, the average moving range of two values over d2(2) = 1.128.", "σ = {sigma}, el rango móvil promedio de dos valores entre d2(2) = 1.128.";
    detailsAcSize: "With p₂ = {p2}% and β = {beta}, RPLs USL − z(p₂)σ and LSL + z(p₂)σ, z(p₂) = {z2}, and n = ⌈((z(α) + z(β))/(z(p₁) − z(p₂)))²⌉ = ⌈{exact}⌉ = {n}.", "Con p₂ = {p2}% y β = {beta}, RPL USL − z(p₂)σ y LSL + z(p₂)σ, z(p₂) = {z2}, y n = ⌈((z(α) + z(β))/(z(p₁) − z(p₂)))²⌉ = ⌈{exact}⌉ = {n}.";
    detailsAcPoints: "{count} of {points} means are past their ACLs; each mean's expected fraction beyond the specification is Φ((LSL − x̄)/σ) + Φ((x̄ − USL)/σ).", "{count} de {points} medias están fuera de sus ACL; la fracción esperada fuera de la especificación de cada media es Φ((LSL − x̄)/σ) + Φ((x̄ − USL)/σ).";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn sig(x: f64) -> Value {
    num("sig6", x)
}

/// A share as a percentage with 2 decimals, as the tables show it.
fn pct(x: f64) -> Value {
    num("fixed2", x * 100.0)
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// The readings of a VDA 5 study: each ratio against its limit.
pub fn vda5_readings(value: &Value) -> Vec<Value> {
    let verdict = |ok: bool| p(if ok { "vdPass" } else { "vdFail" });
    let mut out = vec![m(
        "vdReadMs",
        &[("q", pct(f(&value["qMs"]))), ("limit", pct(f(&value["qMsLimit"]))), ("verdict", verdict(value["msCapable"] == json!(true)))],
    )];
    if value["hasMp"] == json!(true) {
        out.push(m(
            "vdReadMp",
            &[("q", pct(f(&value["qMp"]))), ("limit", pct(f(&value["qMpLimit"]))), ("verdict", verdict(value["mpCapable"] == json!(true)))],
        ));
    }
    if value["resolution"].is_number() {
        out.push(m("vdReadResolution", &[("share", pct(f(&value["resolutionShare"]))), ("limit", pct(f(&value["resolutionLimit"])))]));
    }
    out
}

/// A component's name in words.
fn component_name(name: &Value) -> Value {
    match name["source"].as_str() {
        Some("repeatability") => p("vdFromReadingsRepeatability"),
        Some("bias") => p("vdFromReadingsBias"),
        _ => json!(name.as_str().unwrap_or("")),
    }
}

/// In plain words and The details of a VDA 5 study.
pub fn vda5_story(_meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let has_mp = value["hasMp"] == json!(true);
    let tol = sig(f(&value["tolerance"]));
    let mut plain = vec![p("plainVdIntro")];

    // The gauge alone.
    let ms_ok = value["msCapable"] == json!(true);
    let mut ms = vec![m("plainVdMs", &[("big", sig(f(&value["bigUMs"]))), ("q", pct(f(&value["qMs"]))), ("tol", tol.clone())])];
    ms.push(m(if ms_ok { "plainVdMsPass" } else { "plainVdMsFail" }, &[("limit", pct(f(&value["qMsLimit"])))]));
    if value["resolution"].is_number() {
        ms.push(m(
            if value["resolutionOk"] == json!(true) { "plainVdResolutionOk" } else { "plainVdResolutionPoor" },
            &[
                ("step", sig(f(&value["resolution"]))),
                ("share", pct(f(&value["resolutionShare"]))),
                ("limit", pct(f(&value["resolutionLimit"]))),
            ],
        ));
    }
    plain.push(join(ms));

    // The whole way of measuring.
    let mp_ok = value["mpCapable"] == json!(true);
    if has_mp {
        plain.push(join(vec![
            m("plainVdMp", &[("big", sig(f(&value["bigUMp"]))), ("q", pct(f(&value["qMp"])))]),
            m(if mp_ok { "plainVdMpPass" } else { "plainVdMpFail" }, &[("limit", pct(f(&value["qMpLimit"])))]),
        ]));
    } else {
        plain.push(p("plainVdMsOnly"));
    }

    // The biggest source, by its share of the larger budget.
    let field = if has_mp { "shareMp" } else { "shareMs" };
    let components = value["components"].as_array().cloned().unwrap_or_default();
    if let Some(top) = components.iter().filter(|c| c[field].is_number()).max_by(|a, b| f(&a[field]).total_cmp(&f(&b[field]))) {
        plain.push(m("plainVdTop", &[("name", component_name(&top["name"])), ("share", pct(f(&top[field])))]));
    }

    // Where a reading proves a part good.
    let zone = &value["conformance"];
    let (lower, upper) = (zone["lower"].as_f64(), zone["upper"].as_f64());
    if f(&value["conformanceShare"]) <= 0.0 && lower.is_some() && upper.is_some() {
        plain.push(p("plainVdZoneNone"));
    } else {
        match (lower, upper) {
            (Some(l), Some(u)) => plain.push(m("plainVdZoneBoth", &[("lower", sig(l)), ("upper", sig(u))])),
            (Some(l), None) => plain.push(m("plainVdZoneLower", &[("lower", sig(l))])),
            (None, Some(u)) => plain.push(m("plainVdZoneUpper", &[("upper", sig(u))])),
            _ => {}
        }
    }
    let pass = ms_ok && (!has_mp || mp_ok) && value["resolutionOk"] != json!(false);
    plain.push(p(if pass { "plainVdNextPass" } else { "plainVdNextFail" }));

    // The details.
    let mut details = vec![p("detailsVdRules")];
    if let Some(r) = value["reference"].as_object() {
        details.push(m(
            "detailsVdReadings",
            &[
                ("n", num("count", f(&r["n"]))),
                ("reference", sig(f(&r["reference"]))),
                ("mean", sig(f(&r["mean"]))),
                ("sd", sig(f(&r["sd"]))),
                ("bias", sig(f(&r["bias"]))),
            ],
        ));
    }
    let mut ratios = vec![m(
        "detailsVdMs",
        &[
            ("u", sig(f(&value["uMs"]))),
            ("big", sig(f(&value["bigUMs"]))),
            ("k", num("number", f(&value["k"]))),
            ("q", pct(f(&value["qMs"]))),
            ("tol", tol),
            ("limit", pct(f(&value["qMsLimit"]))),
        ],
    )];
    if has_mp {
        ratios.push(m(
            "detailsVdMp",
            &[
                ("u", sig(f(&value["uMp"]))),
                ("big", sig(f(&value["bigUMp"]))),
                ("q", pct(f(&value["qMp"]))),
                ("limit", pct(f(&value["qMpLimit"]))),
            ],
        ));
    }
    if value["resolution"].is_number() {
        ratios
            .push(m("detailsVdResolution", &[("share", pct(f(&value["resolutionShare"]))), ("limit", pct(f(&value["resolutionLimit"])))]));
    }
    details.push(join(ratios));
    if !zone.is_null() {
        let both = value["lsl"].is_number() && value["usl"].is_number();
        details.push(m(if both { "detailsVdZone" } else { "detailsVdZoneOne" }, &[("share", pct(f(&value["conformanceShare"])))]));
    }
    (plain, details)
}

fn label(meta: &Value, i: usize) -> Value {
    meta["labels"].get(i).cloned().unwrap_or_else(|| json!((i + 1).to_string()))
}

/// The readings of an acceptance control chart: the means past their limits, and the size both
/// risks call for.
pub fn acceptance_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let outside = indices(&value["outside"]);
    let mut out = vec![if outside.is_empty() {
        p("acReadNone")
    } else {
        let names: Vec<String> = outside.iter().map(|&i| label(meta, i).as_str().unwrap_or("").to_owned()).collect();
        m("acReadSome", &[("list", json!(names.join(", ")))])
    }];
    if let Some(n) = value["rejectable"]["n"].as_f64() {
        out.push(m("acReadN", &[("n", num("count", n))]));
    }
    out
}

/// In plain words and The details of an acceptance control chart.
pub fn acceptance_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let stat = |x: f64| num("stat", x);
    let individuals = value["individuals"] == json!(true);
    let sigma = f(&value["sigma"]);
    let last = value["last"].as_u64().unwrap_or(0) as usize;
    let (lacl, uacl) = (f(&value["lower"][last]), f(&value["upper"][last]));
    let (p1, alpha) = (f(&value["p1"]), f(&value["alpha"]));
    let p1_text = num("sig6", p1 * 100.0);
    let mut plain =
        vec![join(vec![m(if individuals { "plainAcIntroSingle" } else { "plainAcIntro" }, &[("name", name)]), p("plainAcWhy")])];

    let mut basis = vec![m(if value["sigmaGiven"] == json!(true) { "plainAcSdGiven" } else { "plainAcSdData" }, &[("sigma", sig(sigma))])];
    let levels = match (value["lsl"].as_f64(), value["usl"].as_f64()) {
        (Some(lsl), Some(usl)) => m(
            "plainAcLevelsBoth",
            &[
                ("lapl", sig(f(&value["lapl"]))),
                ("uapl", sig(f(&value["uapl"]))),
                ("p1", p1_text.clone()),
                ("lsl", sig(lsl)),
                ("usl", sig(usl)),
                ("lacl", stat(lacl)),
                ("uacl", stat(uacl)),
                ("chance", chance(alpha)),
            ],
        ),
        (None, Some(usl)) => m(
            "plainAcLevelsUpper",
            &[
                ("uapl", sig(f(&value["uapl"]))),
                ("p1", p1_text.clone()),
                ("usl", sig(usl)),
                ("uacl", stat(uacl)),
                ("chance", chance(alpha)),
            ],
        ),
        (Some(lsl), _) => m(
            "plainAcLevelsLower",
            &[
                ("lapl", sig(f(&value["lapl"]))),
                ("p1", p1_text.clone()),
                ("lsl", sig(lsl)),
                ("lacl", stat(lacl)),
                ("chance", chance(alpha)),
            ],
        ),
        _ => p("plainEmpty"),
    };
    basis.push(levels);
    plain.push(join(basis));

    // The verdict.
    let (above, below, outside) = (indices(&value["above"]), indices(&value["below"]), indices(&value["outside"]));
    let points = value["plotted"].as_u64().unwrap_or(0) as f64;
    if outside.is_empty() {
        plain.push(p("plainAcNone"));
    } else {
        let first = outside[0];
        let one = outside.len() == 1;
        let key = match (above.is_empty(), below.is_empty()) {
            (false, true) if one => "plainAcUpOne",
            (true, false) if one => "plainAcDownOne",
            (false, true) => "plainAcUp",
            (true, false) => "plainAcDown",
            _ => "plainAcBoth",
        };
        plain.push(m(
            key,
            &[
                ("count", num("count", outside.len() as f64)),
                ("points", num("count", points)),
                ("first", label(meta, first)),
                ("mean", stat(f(&value["means"][first]))),
                ("ppm", num("sig4", f(&value["beyond"][first]) * 1e6)),
            ],
        ));
    }

    // The subgroup size both risks call for.
    if let Some(rejectable) = value["rejectable"].as_object() {
        let n = f(&rejectable["n"]);
        let mut said = vec![m(
            "plainAcSize",
            &[
                ("p2", num("sig6", f(&value["p2"]) * 100.0)),
                ("catch", chance(1.0 - f(&value["beta"]))),
                ("chance", chance(alpha)),
                ("n", num("count", n)),
            ],
        )];
        let smallest =
            value["sizes"].as_array().and_then(|sizes| sizes.iter().filter_map(Value::as_f64).filter(|&s| s > 0.0).reduce(f64::min));
        if let Some(have) = smallest.filter(|&have| have < n) {
            said.push(m("plainAcSizeShort", &[("have", num("count", have))]));
        }
        plain.push(join(said));
    }
    plain.push(if outside.is_empty() {
        p("plainAcNextQuiet")
    } else {
        m("plainAcNextShift", &[("center", sig(f(&value["center"]))), ("first", label(meta, outside[0]))])
    });

    // The details.
    let sigma_key = if value["sigmaGiven"] == json!(true) {
        "detailsAcSigmaGiven"
    } else if individuals {
        "detailsAcSigmaMr"
    } else {
        match meta["sigmaMethod"].as_str() {
            Some("rbar") => "detailsAcSigmaRbar",
            Some("sbar") => "detailsAcSigmaSbar",
            _ => "detailsAcSigmaPooled",
        }
    };
    let mut details = vec![join(vec![
        m("detailsAcLevels", &[("z1", sig(f(&value["zP1"]))), ("za", sig(f(&value["zAlpha"]))), ("p1", p1_text), ("alpha", sig(alpha))]),
        m(sigma_key, &[("sigma", sig(sigma))]),
    ])];
    if let Some(rejectable) = value["rejectable"].as_object() {
        details.push(m(
            "detailsAcSize",
            &[
                ("p2", num("sig6", f(&value["p2"]) * 100.0)),
                ("beta", sig(f(&value["beta"]))),
                ("z2", sig(f(&rejectable["zP2"]))),
                ("exact", sig(f(&rejectable["exact"]))),
                ("n", num("count", f(&rejectable["n"]))),
            ],
        ));
    }
    details.push(m("detailsAcPoints", &[("count", num("count", outside.len() as f64)), ("points", num("count", points))]));
    (plain, details)
}
