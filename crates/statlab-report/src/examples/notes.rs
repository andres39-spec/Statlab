//! The examples' notes, in English and Spanish (v1's `src/examples/notes.ts`): the story, why each
//! analysis comes next and what its result shows. xtask's `example_notes.rs` checks that the
//! results still show the numbers quoted here.
#![allow(non_upper_case_globals)]

/// v1's `SHAFT_NOTES`.
pub mod shaft {
    use crate::examples::example::{ExampleItem, note};

    pub const intro: ExampleItem = note(
        "A CNC lathe turns the bearing seat of a pump shaft to 25.000 ± 0.050 mm. Every hour for a day, from 06:00 on 30 November to 06:00 on 1 December (shifts A, B and C), the operator measured 5 shafts in a row with a micrometer that reads to 0.001 mm (Diameter), measured them again with a caliper that reads to 0.02 mm (Caliper), and wrote down the coolant temperature (Coolant, °C).\n\nThe questions: is the process stable, can it hold the tolerance, and is the caliper good enough for the job? Each note says why the next analysis comes and what it shows. In StatLab, Show code under each result gives the Python behind it, and a change to any value in the worksheet runs the results again.",
        "Un torno CNC maquina el asiento de rodamiento de un eje de bomba a 25.000 ± 0.050 mm. Cada hora durante un día, de las 06:00 del 30 de noviembre a las 06:00 del 1 de diciembre (turnos A, B y C), el operador midió 5 ejes seguidos con un micrómetro que lee a 0.001 mm (Diámetro), los volvió a medir con un calibrador que lee a 0.02 mm (Calibrador) y anotó la temperatura del refrigerante (Refrigerante, °C).\n\nLas preguntas: ¿el proceso es estable, puede cumplir la tolerancia y el calibrador sirve para el trabajo? Cada nota dice por qué sigue el siguiente análisis y qué muestra. En StatLab, Mostrar código bajo cada resultado da el Python que lo produjo, y un cambio a cualquier valor de la hoja de trabajo vuelve a correr los resultados.",
    );
    pub const descriptive: ExampleItem = note(
        "First, the numbers in one table (Stat › Basic Statistics › Descriptive statistics). The 125 diameters average 25.00891 mm with a standard deviation of 0.01216 mm, and all lie between 24.978 and 25.049 mm, inside the tolerance. The mean sits 0.009 mm above the nominal 25.000. The reading flags unusually high and low values; the control charts below show when they happened.",
        "Primero, los números en una tabla (Estadísticas › Estadística básica › Estadísticas descriptivas). Los 125 diámetros promedian 25.00891 mm con una desviación estándar de 0.01216 mm, y todos están entre 24.978 y 25.049 mm, dentro de la tolerancia. La media queda 0.009 mm arriba del nominal de 25.000. La lectura marca valores inusualmente altos y bajos; las gráficas de control de abajo muestran cuándo ocurrieron.",
    );
    pub const histogram: ExampleItem = note(
        "The histogram (Graph › Histogram, with the normal curve) shows one bell-shaped peak around 25.01 mm: no second peak that would hint at two setups mixed together, and no tail cut off as sorting would leave.",
        "El histograma (Gráfica › Histograma, con la curva normal) muestra un solo pico en forma de campana alrededor de 25.01 mm: no hay un segundo pico que sugiera dos ajustes mezclados ni una cola recortada como la que dejaría una selección.",
    );
    pub const normality: ExampleItem = note(
        "Capability indices rest on the normal model, so check it (Stat › Basic Statistics › Normality test, Anderson-Darling). The p-value is 0.507, well above 0.05: the data give no reason to doubt a normal distribution.",
        "Los índices de capacidad se basan en el modelo normal, así que hay que revisarlo (Estadísticas › Estadística básica › Prueba de normalidad, Anderson-Darling). El valor p es 0.507, muy arriba de 0.05: los datos no dan motivo para dudar de una distribución normal.",
    );
    pub const graphicalSummary: ExampleItem = note(
        "The graphical summary (Stat › Basic Statistics › Graphical summary) puts the histogram, the boxplot, the normality test and confidence intervals on one page. Its 95% interval for the mean, 25.00676 to 25.01106 mm, leaves out 25.000: the lathe really runs above nominal, and it is not chance.",
        "El resumen gráfico (Estadísticas › Estadística básica › Resumen gráfico) junta el histograma, la gráfica de caja, la prueba de normalidad y los intervalos de confianza en una página. Su intervalo de 95% para la media, de 25.00676 a 25.01106 mm, deja fuera 25.000: el torno de verdad trabaja arriba del nominal, y no es casualidad.",
    );
    pub const oneT: ExampleItem = note(
        "Is that offset real? The 1-sample t test (Stat › Basic Statistics › 1-sample t) tests the mean against the nominal 25.000 mm. T is 8.19 with 124 degrees of freedom, and the p-value, 0.000, leaves no doubt: the lathe runs above nominal. Its 95% interval, 25.006759 to 25.011065 mm, is the graphical summary’s.",
        "¿Ese desfase es real? La prueba t de 1 muestra (Estadísticas › Estadística básica › t de 1 muestra) prueba la media contra el nominal de 25.000 mm. T es 8.19 con 124 grados de libertad, y el valor p, 0.000, no deja duda: el torno trabaja arriba del nominal. Su intervalo de 95%, de 25.006759 a 25.011065 mm, es el del resumen gráfico.",
    );
    pub const probability: ExampleItem = note(
        "The probability plot (Graph › Probability plot, normal) shows the same from another angle: the points follow the fitted line and stay between its confidence limits. The fit puts 1% of shafts below 24.98062 mm and 1% above 25.03720 mm, both well inside the tolerance.",
        "La gráfica de probabilidad (Gráfica › Gráfica de probabilidad, normal) muestra lo mismo desde otro ángulo: los puntos siguen la línea ajustada y quedan entre sus límites de confianza. El ajuste pone 1% de los ejes abajo de 24.98062 mm y 1% arriba de 25.03720 mm, ambos muy dentro de la tolerancia.",
    );
    pub const timeSeries: ExampleItem = note(
        "Coolant temperature was the first suspect for any drift, so plot it against its time stamps (Graph › Time series plot, stamped by the Hour column). It wanders between 20.6 and 21.5 °C with no trend.",
        "La temperatura del refrigerante era la primera sospechosa de cualquier deriva, así que se grafica contra su hora (Gráfica › Gráfica de series de tiempo, con la columna Hora como marca de tiempo). Se mueve entre 20.6 y 21.5 °C sin tendencia.",
    );
    pub const coolantChart: ExampleItem = note(
        "Is that wandering more than routine? An I-MR chart of the 25 readings (Stat › Control Charts › Variables charts for individuals › I-MR chart) says no: every point is inside the limits, 20.445 to 21.619 °C, and the moving ranges are in control too. Coolant is ruled out.",
        "¿Ese movimiento es más de lo habitual? Una gráfica I-MR de las 25 lecturas (Estadísticas › Gráficas de control › Gráficas de variables para individuos › Gráfica I-MR) dice que no: todos los puntos están dentro de los límites, de 20.445 a 21.619 °C, y los rangos móviles también están bajo control. El refrigerante queda descartado.",
    );
    pub const xbarR: ExampleItem = note(
        "Now the diameters themselves, on an Xbar-R chart with the Subgroup column marking the 25 subgroups. The R chart is in control, so the spread within each hour stayed the same. But subgroup 19, at 00:00 on 1 December, is above the upper limit of 25.02379 mm (test 1). The night log says the cutting insert chipped around midnight and was changed after that check: a special cause, found and removed.",
        "Ahora los diámetros, en una gráfica Xbarra-R con la columna Subgrupo marcando los 25 subgrupos. La gráfica R está bajo control, así que la dispersión dentro de cada hora no cambió. Pero el subgrupo 19, a las 00:00 del 1 de diciembre, pasa el límite superior de 25.02379 mm (prueba 1). La bitácora de la noche dice que el inserto de corte se despostilló cerca de la medianoche y se cambió después de esa revisión: una causa especial, encontrada y eliminada.",
    );
    pub const xbarAndR: ExampleItem = note(
        "The Xbar and R charts are also commands of their own. This Xbar chart uses the pooled standard deviation, its default, and all eight tests for special causes. Test 1 again flags subgroup 19, and test 3 flags subgroup 24: from the high point at 19 the means fell six times in a row, partly an echo of that point. Each test added catches another kind of pattern and adds false alarms too, which is why StatLab starts with test 1 alone. The R chart repeats the lower panel of the Xbar-R chart.",
        "Las gráficas Xbarra y R también son comandos por separado. Esta gráfica Xbarra usa la desviación estándar combinada, su opción por omisión, y las ocho pruebas de causas especiales. La prueba 1 vuelve a marcar el subgrupo 19, y la prueba 3 marca el subgrupo 24: desde el punto alto en 19 las medias bajaron seis veces seguidas, en parte un eco de ese punto. Cada prueba que se agrega detecta otro tipo de patrón y también agrega falsas alarmas; por eso StatLab empieza solo con la prueba 1. La gráfica R repite el panel inferior de la gráfica Xbarra-R.",
    );
    pub const runChart: ExampleItem = note(
        "A run chart of the subgroup means (Stat › Quality Tools › Run chart) looks for patterns without control limits. The runs about the median, 12 against 13.5 expected by chance (p = 0.272 for clustering), show nothing. The runs up or down give p = 0.050 for trends, right at the usual line, from the same fall after subgroup 19.",
        "Una gráfica de corridas de las medias de los subgrupos (Estadísticas › Herramientas de calidad › Gráfica de corridas) busca patrones sin límites de control. Las corridas alrededor de la mediana, 12 contra 13.5 esperadas por azar (p = 0.272 para agrupamiento), no muestran nada. Las corridas hacia arriba o hacia abajo dan p = 0.050 para tendencias, justo en la línea habitual, por la misma bajada después del subgrupo 19.",
    );
    pub const shifts: ExampleItem = note(
        "Do the shifts differ? A boxplot and an individual value plot by Shift, with the means, put the medians within 0.003 mm of each other: 25.00950 (A), 25.00700 (B) and 25.01000 mm (C). Shift C spreads more, with a standard deviation of 0.01459 mm against 0.01124 and 0.00990, and holds all three unusual values, one of them the chipped insert at subgroup 19. Whether the three shifts really differ would take an analysis of variance, which comes in a later phase of StatLab.",
        "¿Los turnos son distintos? Una gráfica de caja y una de valores individuales por Turno, con las medias, ponen las medianas a menos de 0.003 mm entre sí: 25.00950 (A), 25.00700 (B) y 25.01000 mm (C). El turno C se dispersa más, con una desviación estándar de 0.01459 mm contra 0.01124 y 0.00990, y tiene los tres valores inusuales, uno de ellos el inserto despostillado del subgrupo 19. Saber si los tres turnos de verdad difieren pide un análisis de varianza, que llega en una fase posterior de StatLab.",
    );
    pub const chunky: ExampleItem = note(
        "Could the cheaper caliper replace the micrometer for the hourly chart? The chunky-data check (Stat › Quality Tools › Chunky-data check) says no. Read to 0.02 mm, the 125 shafts take only 4 different values, and within the range chart’s limits a range can take only 3 values: severely chunky, so a chart would show the gauge’s steps rather than the process. The micrometer’s readings, in steps of 0.001 mm, allow 55 values: adequate.",
        "¿El calibrador, más barato, podría reemplazar al micrómetro en la gráfica de cada hora? La revisión de resolución de datos (Estadísticas › Herramientas de calidad › Revisión de resolución de datos) dice que no. Leídos a 0.02 mm, los 125 ejes toman solo 4 valores distintos, y dentro de los límites de la gráfica de rangos un rango solo puede tomar 3 valores: datos con resolución muy insuficiente, así que una gráfica mostraría los escalones del instrumento y no el proceso. Las lecturas del micrómetro, en pasos de 0.001 mm, permiten 55 valores: adecuadas.",
    );
    pub const paired: ExampleItem = note(
        "Is the caliper also biased, or only coarse? The same 125 shafts were measured with both instruments, so the paired t test (Stat › Basic Statistics › Paired t) compares them shaft by shaft. The caliper reads 0.000752 mm lower on average, with a 95% interval from −0.001810 to 0.000306 mm, and the p-value, 0.162, is not small enough to show a bias, and any bias there is lies within that interval, under a thousandth of a millimetre either way. Its trouble is resolution, not accuracy.",
        "¿El calibrador también está sesgado, o solo es burdo? Los mismos 125 ejes se midieron con ambos instrumentos, así que la prueba t pareada (Estadísticas › Estadística básica › t pareada) los compara eje por eje. El calibrador lee en promedio 0.000752 mm menos, con un intervalo de 95% de −0.001810 a 0.000306 mm, y el valor p, 0.162, no es lo bastante pequeño para mostrar un sesgo, y el que haya cabe en ese intervalo, menos de una milésima de milímetro hacia cualquier lado. Su problema es la resolución, no la exactitud.",
    );
    pub const capability: ExampleItem = note(
        "With the one special cause explained and normal data, a capability analysis is meaningful (Stat › Quality Tools › Capability analysis › Normal). Cp is 1.48: the spread would fit the tolerance comfortably. Cpk is only 1.21 because the mean sits 0.009 mm above the middle, nearer the upper limit, and Ppk, with the overall spread, is 1.13 (95% interval 0.97 to 1.28). None of the 125 shafts was out of tolerance, but the normal curve expects about 364 per million outside it, nearly all above 25.050 mm.",
        "Con la única causa especial explicada y datos normales, un análisis de capacidad tiene sentido (Estadísticas › Herramientas de calidad › Análisis de capacidad › Normal). Cp es 1.48: la dispersión cabría con holgura en la tolerancia. Cpk es solo 1.21 porque la media queda 0.009 mm arriba del centro, más cerca del límite superior, y Ppk, con la dispersión total, es 1.13 (intervalo de 95% de 0.97 a 1.28). Ninguno de los 125 ejes salió de tolerancia, pero la curva normal espera unas 364 partes por millón fuera de ella, casi todas arriba de 25.050 mm.",
    );
    pub const capabilitySummary: ExampleItem = note(
        "The capability summary gathers the evidence on one page for a review: the Xbar-R chart, the last 25 subgroups, the capability histogram, the normal probability plot (Anderson-Darling p = 0.507) and the capability plot, where the process spread sits off-center in the tolerance.",
        "El resumen de capacidad junta la evidencia en una página para una revisión: la gráfica Xbarra-R, los últimos 25 subgrupos, el histograma de capacidad, la gráfica de probabilidad normal (Anderson-Darling p = 0.507) y la gráfica de capacidad, donde la dispersión del proceso queda descentrada en la tolerancia.",
    );
    pub const conclusion: ExampleItem = note(
        "Findings and actions:\n\n1. Subgroup 19: the insert chipped. Action: check the insert at every shift change.\n2. The lathe runs 0.009 mm above nominal. Action: offset the tool by −0.009 mm. Centered, Cpk would rise toward Cp, 1.48, above the usual minimum of 1.33.\n3. The caliper is too coarse to chart this diameter. Action: keep the micrometer for the hourly checks.\n\nNext: after the offset, collect 25 new subgroups and paste them over the old ones; every result in this project runs again on the new data.",
        "Hallazgos y acciones:\n\n1. Subgrupo 19: el inserto se despostilló. Acción: revisar el inserto en cada cambio de turno.\n2. El torno trabaja 0.009 mm arriba del nominal. Acción: compensar la herramienta −0.009 mm. Centrado, Cpk subiría hacia Cp, 1.48, arriba del mínimo habitual de 1.33.\n3. El calibrador es demasiado burdo para graficar este diámetro. Acción: seguir usando el micrómetro en las revisiones de cada hora.\n\nSiguiente paso: después de la compensación, toma 25 subgrupos nuevos y pégalos sobre los anteriores; todos los resultados de este proyecto vuelven a correr con los datos nuevos.",
    );
}

/// v1's `MOLDING_NOTES`.
pub mod molding {
    use crate::examples::example::{ExampleItem, note};
    use crate::i18n::Localized;

    pub const intro: ExampleItem = note(
        "A four-cavity mold makes 4.2 g polypropylene caps in a cell that runs three shifts. For 25 days, 2 to 26 November, quality recorded the caps inspected and found defective each day, the defectives in a daily audit of 200 caps, blemishes on a reference tray, surface defects under a magnifier, every defect by type and shift with its cost, and the weights of 200 caps taken in order, cavities 1 to 4 from each shot.\n\nThe questions: where do the defects come from, and what should the team fix first?",
        "Un molde de cuatro cavidades hace tapas de polipropileno de 4.2 g en una celda que trabaja tres turnos. Durante 25 días, del 2 al 26 de noviembre, calidad registró las tapas inspeccionadas y las defectuosas de cada día, las defectuosas en una auditoría diaria de 200 tapas, las manchas en una charola de referencia, los defectos de superficie bajo una lupa, cada defecto por tipo y turno con su costo, y el peso de 200 tapas tomadas en orden, cavidades 1 a 4 de cada disparo.\n\nLas preguntas: ¿de dónde vienen los defectos y qué debe arreglar primero el equipo?",
    );
    pub const pChart: ExampleItem = note(
        "The number inspected changes from day to day (500 to 610 caps), so the proportion defective goes on a P chart, with the Inspected column as the subgroup sizes (Stat › Control Charts › Attributes charts › P chart); its limits step in and out with the size. The cell runs at 3.29% defective, and day 17, Wednesday 18 November, is above the upper limit. The dryer log shows the resin dryer tripped that night, so wet resin went into the press. Every other day is in control: about 3.3% is what this process makes, and lowering it takes a change to the process, not a hunt for bad days.",
        "La cantidad inspeccionada cambia de un día a otro (500 a 610 tapas), así que la proporción defectuosa va en una gráfica P, con la columna Inspeccionadas como tamaños de subgrupo (Estadísticas › Gráficas de control › Gráficas de atributos › Gráfica P); sus límites se abren y se cierran con el tamaño. La celda trabaja con 3.29% defectuoso, y el día 17, miércoles 18 de noviembre, pasa el límite superior. La bitácora del secador muestra que se botó esa noche, así que entró resina húmeda a la prensa. Todos los demás días están bajo control: cerca de 3.3% es lo que este proceso produce, y bajarlo pide un cambio al proceso, no buscar días malos.",
    );
    pub const npChart: ExampleItem = note(
        "The daily audit always takes 200 caps, so its count of defectives goes straight on an NP chart. The center line is 6.24 defectives per 200, and day 17 is again above the upper limit, 13.62. Two independent checks point at the same day.",
        "La auditoría diaria siempre toma 200 tapas, así que su conteo de defectuosas va directo en una gráfica NP. La línea central es 6.24 defectuosas por cada 200, y el día 17 vuelve a pasar el límite superior, 13.62. Dos revisiones independientes señalan el mismo día.",
    );
    pub const oneProportion: ExampleItem = note(
        "Does the cell meet the customer’s limit of 0.04 defective? The 1 proportion test (Stat › Basic Statistics › 1 proportion) takes the 25 days’ totals, 458 defective of 13909 inspected, and tests them against 0.04 with the alternative “less than”. The proportion is 0.032928, its exact 95% upper bound 0.035527, and p = 0.000006615: the cell is below the limit, bad day included.",
        "¿La celda cumple el límite del cliente de 0.04 defectuoso? La prueba de 1 proporción (Estadísticas › Estadística básica › 1 proporción) toma los totales de los 25 días, 458 defectuosas de 13909 inspeccionadas, y los prueba contra 0.04 con la alternativa “menor que”. La proporción es 0.032928, su cota superior exacta de 95% es 0.035527, y p = 0.000006615: la celda está abajo del límite, aun con el mal día.",
    );
    pub const twoProportions: ExampleItem = note(
        "Do the daily inspection and the audit see the same rate? The 2 proportions test (Stat › Basic Statistics › 2 proportions) compares 458 of 13909 with the audit’s 156 of 5000: 0.032928 against 0.031200, a difference of 0.001728 with a 95% interval from −0.003930 to 0.007387. Neither the normal approximation (p = 0.549) nor Fisher’s exact test (p = 0.577) finds a difference, so the inspectors and the audit agree.",
        "¿La inspección diaria y la auditoría ven la misma tasa? La prueba de 2 proporciones (Estadísticas › Estadística básica › 2 proporciones) compara 458 de 13909 con las 156 de 5000 de la auditoría: 0.032928 contra 0.031200, una diferencia de 0.001728 con un intervalo de 95% de −0.003930 a 0.007387. Ni la aproximación normal (p = 0.549) ni la prueba exacta de Fisher (p = 0.577) encuentran diferencia, así que los inspectores y la auditoría coinciden.",
    );
    pub const onePoisson: ExampleItem = note(
        "Is the reference tray below its allowance of 5 blemishes? The 1-sample Poisson rate test (Stat › Basic Statistics › 1-sample Poisson rate) reads the Tray blemishes column, one count a day: 100 in 25 days, a rate of 4 a tray, with an exact 95% upper bound of 4.72317. Against 5 with the alternative “less than”, p = 0.012: the rate is below the allowance.",
        "¿La charola de referencia está abajo de su tolerancia de 5 manchas? La prueba de tasa de Poisson de 1 muestra (Estadísticas › Estadística básica › Tasa de Poisson de 1 muestra) lee la columna Manchas charola, un conteo por día: 100 en 25 días, una tasa de 4 por charola, con una cota superior exacta de 95% de 4.72317. Contra 5 con la alternativa “menor que”, p = 0.012: la tasa está abajo de la tolerancia.",
    );
    pub const poissonFit: ExampleItem = note(
        "The C chart below takes its limits from a Poisson distribution, which assumes blemishes come one at a time, independently, at a steady rate. The goodness-of-fit test for Poisson (Stat › Basic Statistics › Goodness-of-fit test for Poisson) checks that on the 25 daily counts: with the mean of 4.0000 it groups them into at most 2, 3, 4 and 5 or more, expecting 5.9526, 4.8842, 4.8842 and 9.2791 days, and compares what was seen. χ² = 5.74758 with 2 degrees of freedom gives p = 0.05648, so the data give no evidence against a Poisson distribution at α = 0.05. With only 25 days, 2 of the 4 categories expect fewer than 5, and the test can miss a modest departure: keep counting.",
        "La gráfica C de abajo toma sus límites de una distribución de Poisson, que supone que las manchas llegan una a una, de forma independiente, a una tasa estable. La prueba de bondad de ajuste para Poisson (Estadísticas › Estadística básica › Prueba de bondad de ajuste para Poisson) lo revisa con los 25 conteos diarios: con la media de 4.0000 los agrupa en a lo más 2, 3, 4 y 5 o más, esperando 5.9526, 4.8842, 4.8842 y 9.2791 días, y lo compara con lo observado. χ² = 5.74758 con 2 grados de libertad da p = 0.05648, así que los datos no dan evidencia en contra de una distribución de Poisson con α = 0.05. Con solo 25 días, 2 de las 4 categorías esperan menos de 5, y la prueba puede no detectar una desviación moderada: hay que seguir contando.",
    );
    pub const twoPoisson: ExampleItem = note(
        "Is the night shift’s rate of short shots really higher, or chance? The 25 days give 40 short shots on shift A and 76 on shift C. The 2-sample Poisson rate test (Stat › Basic Statistics › 2-sample Poisson rate), from those totals with the alternative “less than”, puts A at 1.6 a day and C at 3.04, a difference of −1.44 with a 95% upper bound of −0.731375, and the exact test gives p = 0.0005325. The night’s excess is real, which sends the search for causes to the night shift.",
        "¿La tasa de piezas incompletas del turno de noche de verdad es mayor, o es azar? Los 25 días dan 40 piezas incompletas en el turno A y 76 en el turno C. La prueba de tasa de Poisson de 2 muestras (Estadísticas › Estadística básica › Tasa de Poisson de 2 muestras), con esos totales y la alternativa “menor que”, pone A en 1.6 por día y C en 3.04, una diferencia de −1.44 con una cota superior de 95% de −0.731375, y la prueba exacta da p = 0.0005325. El exceso de la noche es real, lo que lleva la búsqueda de causas al turno de noche.",
    );
    pub const cChart: ExampleItem = note(
        "Blemishes on the reference tray are defects, not defective caps, counted on the same tray of 50 caps every day: a C chart. They average 4.00 a tray, and every day stays below the upper limit of 10.00. No special cause.",
        "Las manchas en la charola de referencia son defectos, no tapas defectuosas, contados en la misma charola de 50 tapas cada día: una gráfica C. Promedian 4.00 por charola, y todos los días quedan abajo del límite superior de 10.00. No hay causa especial.",
    );
    pub const uChart: ExampleItem = note(
        "Surface defects were counted on a different number of caps each day (30 to 59), so a U chart plots defects per cap, with the Caps examined column as the sizes: 0.1299 on average, and every day inside its limits. The wet resin of day 17 did not show up as surface defects.",
        "Los defectos de superficie se contaron en un número distinto de tapas cada día (30 a 59), así que una gráfica U grafica defectos por tapa, con la columna Tapas revisadas como tamaños: 0.1299 en promedio, y todos los días dentro de sus límites. La resina húmeda del día 17 no apareció como defectos de superficie.",
    );
    pub const paretoCount: ExampleItem = note(
        "Which defect matters most? The Pareto chart by count (Stat › Quality Tools › Pareto chart) ranks the 458 defects: short shots lead with 36.0%, but it takes 4 of the 7 types to reach 80%. A flat Pareto chart like this one is a hint to weigh the defects another way.",
        "¿Qué defecto importa más? El diagrama de Pareto por cantidad (Estadísticas › Herramientas de calidad › Diagrama de Pareto) ordena los 458 defectos: las piezas incompletas van primero con 36.0%, pero se necesitan 4 de los 7 tipos para llegar a 80%. Un Pareto plano como este sugiere pesar los defectos de otra forma.",
    );
    pub const paretoCost: ExampleItem = note(
        "Flash is trimmed by hand, which costs 1.10 a cap, while the other defects are scrapped at 0.42. Weighted by the Cost column, flash leads with 42.6% of the 261.04 total, and flash, short shots and sink marks make up 80.2%: the vital few. The two charts rank differently, so agree on the measure that matters before choosing a project.",
        "La rebaba se quita a mano, lo que cuesta 1.10 por tapa, mientras que los demás defectos se desechan a 0.42. Pesada por la columna Costo, la rebaba va primero con 42.6% del total de 261.04, y rebaba, piezas incompletas y rechupes suman 80.2%: los pocos vitales. Los dos diagramas ordenan distinto, así que hay que acordar qué medida importa antes de elegir un proyecto.",
    );
    pub const barChart: ExampleItem = note(
        "Where do they happen? A bar chart of the shift columns by Defect (Graph › Bar chart, values from a table, bars side by side) shows short shots climbing from 40 on shift A and 49 on B to 76 on C, the night shift. Flash peaks on B, with 44.",
        "¿Dónde ocurren? Una gráfica de barras de las columnas de turno por Defecto (Gráfica › Gráfica de barras, valores de una tabla, barras lado a lado) muestra las piezas incompletas subiendo de 40 en el turno A y 49 en el B a 76 en el C, el turno de noche. La rebaba es más alta en el B, con 44.",
    );
    pub const pieChart: ExampleItem = note(
        "Pie charts of the three shifts (Graph › Pie chart) show shares instead of counts: short shots are 29.4% of shift A’s defects, 32.2% of B’s and 44.7% of C’s. Each defect keeps its color in all three pies. For close comparisons, the bar chart or the tables read better than angles.",
        "Las gráficas circulares de los tres turnos (Gráfica › Gráfica circular) muestran proporciones en vez de cantidades: las piezas incompletas son 29.4% de los defectos del turno A, 32.2% de los del B y 44.7% de los del C. Cada defecto conserva su color en las tres gráficas. Para comparar de cerca, la gráfica de barras o las tablas se leen mejor que los ángulos.",
    );
    pub const effect: Localized = Localized { en: "Short shots", es: "Piezas incompletas" };
    pub const causeEffect: ExampleItem = note(
        "Short shots are the most frequent defect and mostly a night-shift problem, so the team brainstormed their causes. The cause-and-effect diagram (Stat › Quality Tools › Cause-and-effect diagram, one worksheet column per branch) holds 12 suspects on 6 branches. Two of them would explain the night: a cold plant and a crew new to the press. A suspect is not a finding; the next step is data, such as the barrel and mold temperatures logged by shift.",
        "Las piezas incompletas son el defecto más frecuente y sobre todo un problema del turno de noche, así que el equipo hizo una lluvia de ideas de sus causas. El diagrama de causa y efecto (Estadísticas › Herramientas de calidad › Diagrama de causa y efecto, una columna de la hoja de trabajo por rama) tiene 12 sospechosas en 6 ramas. Dos de ellas explicarían la noche: una planta fría y un equipo nuevo en la prensa. Una sospechosa no es un hallazgo; el siguiente paso son datos, como las temperaturas del barril y del molde registradas por turno.",
    );
    pub const weightCharts: ExampleItem = note(
        "Cap weight shows whether the cavities fill evenly. The 200 weights, in subgroups of 10 in time order, go on an Xbar-S chart (S rather than R for subgroups this large) and its S chart: both in control, around 4.20291 g. But each subgroup mixes all four cavities, so a difference between cavities sits inside the subgroups, widens the limits and stays out of sight. Subgroups should hold like with like.",
        "El peso de la tapa muestra si las cavidades llenan parejo. Los 200 pesos, en subgrupos de 10 en orden de tiempo, van en una gráfica Xbarra-S (S en vez de R para subgrupos tan grandes) y en su gráfica S: ambas bajo control, alrededor de 4.20291 g. Pero cada subgrupo mezcla las cuatro cavidades, así que una diferencia entre cavidades queda dentro de los subgrupos, abre los límites y no se ve. Cada subgrupo debe juntar lo que es igual.",
    );
    pub const dotplot: ExampleItem = note(
        "A dotplot of weight by cavity (Graph › Dotplot) shows what the charts hide: cavity 4 runs heavier, with a mean of 4.21192 g against 4.19702 to 4.20294 g for the others. A cavity that packs in more plastic is the first place to look for flash.",
        "Una gráfica de puntos del peso por cavidad (Gráfica › Gráfica de puntos) muestra lo que las gráficas de control esconden: la cavidad 4 sale más pesada, con una media de 4.21192 g contra 4.19702 a 4.20294 g de las demás. Una cavidad que mete más plástico es el primer lugar donde buscar rebaba.",
    );
    pub const conclusion: ExampleItem = note(
        "Findings and actions:\n\n1. Day 17: wet resin after the dryer tripped. Action: a dryer alarm that stops the press.\n2. Flash costs the most. Action: the toolroom checks the parting line of cavity 4, the heaviest.\n3. Short shots are mostly a night-shift problem. Action: log temperatures by shift and test the night suspects on the diagram.\n4. The weight chart mixed the cavities. Action: chart each cavity on its own.",
        "Hallazgos y acciones:\n\n1. Día 17: resina húmeda después de que se botó el secador. Acción: una alarma en el secador que detenga la prensa.\n2. La rebaba es lo que más cuesta. Acción: el taller de herramentales revisa la línea de partición de la cavidad 4, la más pesada.\n3. Las piezas incompletas son sobre todo un problema del turno de noche. Acción: registrar temperaturas por turno y probar las sospechosas de la noche del diagrama.\n4. La gráfica de peso mezcló las cavidades. Acción: graficar cada cavidad por separado.",
    );
}

/// v1's `RESIN_NOTES`.
pub mod resin {
    use crate::examples::example::{ExampleItem, note};

    pub const intro: ExampleItem = note(
        "A lab must approve a nylon resin for a bracket that needs a tensile strength of at least 45 MPa. Three suppliers, A, B and C, sent pellets, and the lab molded 15 test bars from each, recording the mold temperature, the pellets’ moisture (%), each bar’s cross-section (mm²) and its load (N) and elongation (%) at break. Supplier C has the lowest price, so the worksheet also holds the viscosity on C’s certificates for its last 30 lots (Pa·s) and a fatigue test of 20 of C’s bars (cycles to failure).\n\nThe questions: which suppliers are strong enough, and what should the plant watch once one is approved?",
        "Un laboratorio debe aprobar una resina de nylon para un soporte que necesita una resistencia a la tensión de al menos 45 MPa. Tres proveedores, A, B y C, mandaron pellets, y el laboratorio moldeó 15 probetas de cada uno, registrando la temperatura del molde, la humedad de los pellets (%), la sección de cada probeta (mm²) y su carga (N) y elongación (%) a la ruptura. El proveedor C tiene el precio más bajo, así que la hoja de trabajo también tiene la viscosidad de los certificados de sus últimos 30 lotes (Pa·s) y una prueba de fatiga de 20 probetas de C (ciclos hasta la falla).\n\nLas preguntas: ¿qué proveedores son suficientemente resistentes y qué debe vigilar la planta una vez aprobado uno?",
    );
    pub const calculation: ExampleItem = note(
        "Strength is load over area: N/mm², which is MPa. Calc › Calculator made the Strength column, rounded to 0.01 MPa; the message above logs the formula. A calculated column holds fixed values, so if a load is corrected, run the calculator again.",
        "La resistencia es carga entre área: N/mm², que es MPa. Calc › Calculadora hizo la columna Resistencia, redondeada a 0.01 MPa; el mensaje de arriba registra la fórmula. Una columna calculada guarda valores fijos, así que si se corrige una carga hay que volver a correr la calculadora.",
    );
    pub const descriptive: ExampleItem = note(
        "Across all 45 bars, strength averages 50.88 MPa with a standard deviation of 2.45, and the weakest bar reached 45.64 MPa, just above the minimum. Elongation averages 9.19%. Pooling the suppliers hides their differences, though; the next graphs split them.",
        "En las 45 probetas, la resistencia promedia 50.88 MPa con una desviación estándar de 2.45, y la más débil llegó a 45.64 MPa, apenas arriba del mínimo. La elongación promedia 9.19%. Pero juntar a los proveedores esconde sus diferencias; las siguientes gráficas los separan.",
    );
    pub const interval: ExampleItem = note(
        "The interval plot by Supplier (Graph › Interval plot, with the data beside the intervals) shows each mean with its 95% confidence interval: 52.06 MPa for A, 48.33 for B and 52.25 for C. B’s interval, 47.53 to 49.12, sits clear below the others, so B really is weaker. A’s and C’s overlap almost completely: these data show no difference between them.",
        "La gráfica de intervalos por Proveedor (Gráfica › Gráfica de intervalos, con los datos junto a los intervalos) muestra cada media con su intervalo de confianza de 95%: 52.06 MPa para A, 48.33 para B y 52.25 para C. El intervalo de B, de 47.53 a 49.12, queda claramente abajo de los otros, así que B de verdad es más débil. Los de A y C se traslapan casi por completo: estos datos no muestran diferencia entre ellos.",
    );
    pub const anova: ExampleItem = note(
        "One-way ANOVA (Stat › ANOVA › One-way ANOVA, Strength by Supplier, with Tukey’s comparisons) tests what the interval plot suggests. F = 26.22, and its p-value is far below α = 0.05: the three means are not all equal. Tukey’s comparisons say which differ: B is 3.733 MPa weaker than A and 3.929 weaker than C, while C − A, 0.196 MPa (p = 0.945), is no difference at all. The grouping gives A and C one letter and B another.",
        "El ANOVA de un factor (Estadísticas › ANOVA › ANOVA de un factor, Resistencia por Proveedor, con las comparaciones de Tukey) prueba lo que sugiere la gráfica de intervalos. F = 26.22, y su valor p queda muy abajo de α = 0.05: las tres medias no son todas iguales. Las comparaciones de Tukey dicen cuáles difieren: B es 3.733 MPa más débil que A y 3.929 más débil que C, mientras que C − A, 0.196 MPa (p = 0.945), no es ninguna diferencia. La agrupación da a A y C una letra y a B otra.",
    );
    pub const anom: ExampleItem = note(
        "Analysis of means (Stat › ANOVA › Analysis of means, Strength by Supplier) asks a different question: which supplier differs from the overall mean of 50.88 MPa? Its decision limits, 50.02 to 51.74 MPa (h = 2.429, exact for three balanced levels), hold the risk of a false alarm to α = 0.05 for the chart as a whole. All three means fall outside: B at 48.33 below, A at 52.06 and C at 52.25 above. B pulls the overall mean down so far that the good suppliers stand out above it, which is why ANOVA and Tukey’s comparisons tell this story more plainly.",
        "El análisis de medias (Estadísticas › ANOVA › Análisis de medias, Resistencia por Proveedor) hace otra pregunta: ¿qué proveedor difiere de la media general de 50.88 MPa? Sus límites de decisión, de 50.02 a 51.74 MPa (h = 2.429, exacto para tres niveles balanceados), mantienen el riesgo de una falsa alarma en α = 0.05 para la gráfica completa. Las tres medias quedan fuera: B en 48.33, abajo, y A en 52.06 y C en 52.25, arriba. B jala tanto la media general hacia abajo que los proveedores buenos resaltan arriba de ella; por eso el ANOVA y las comparaciones de Tukey cuentan esta historia con más claridad.",
    );
    pub const scatterplot: ExampleItem = note(
        "Strength against mold temperature, by supplier with least-squares lines (Graph › Scatterplot): hotter molds gave stronger bars, by 0.10 MPa per °C for C (r = 0.742) and 0.056 for B (r = 0.474), but hardly at all for A (r = 0.075). With 15 bars each, slopes this different can be chance. The mold temperature was not controlled (195 to 234 °C); a fair comparison fixes it, or varies it on purpose in a designed experiment.",
        "Resistencia contra temperatura del molde, por proveedor con rectas de mínimos cuadrados (Gráfica › Gráfica de dispersión): los moldes más calientes dieron probetas más resistentes, 0.10 MPa por °C para C (r = 0.742) y 0.056 para B (r = 0.474), pero casi nada para A (r = 0.075). Con 15 probetas cada uno, pendientes así de distintas pueden ser azar. La temperatura del molde no se controló (195 a 234 °C); una comparación justa la fija, o la varía a propósito en un experimento diseñado.",
    );
    pub const matrix: ExampleItem = note(
        "A matrix plot (Graph › Matrix plot, lower half, with lines) shows every pair at once. The closest pair is moisture and elongation, r = 0.948: wet nylon stretches more. Strength falls with moisture (r = −0.50) and with elongation (r = −0.59). Mold temperature and moisture barely moved together (r = −0.21), so their effects can be told apart.",
        "Una gráfica de matriz (Gráfica › Gráfica de matriz, mitad inferior, con rectas) muestra todos los pares a la vez. El par más relacionado es humedad y elongación, r = 0.948: el nylon húmedo se estira más. La resistencia baja con la humedad (r = −0.50) y con la elongación (r = −0.59). La temperatura del molde y la humedad casi no se movieron juntas (r = −0.21), así que sus efectos se pueden distinguir.",
    );
    pub const correlation: ExampleItem = note(
        "How sure are those r values? Correlation (Stat › Basic Statistics › Correlation) gives each pair its 95% interval and a p-value. Moisture and elongation: r = 0.9478, between 0.9064 and 0.9711. Strength and moisture: r = −0.5002, between −0.6921 and −0.2422, with p = 0.0004678, so the drop in strength with moisture is not chance. Mold temperature and moisture: r = −0.2106 with p = 0.165, an interval from −0.4748 to 0.0884 that holds 0: no evidence they moved together.",
        "¿Qué tan seguros son esos valores de r? Correlación (Estadísticas › Estadística básica › Correlación) da a cada par su intervalo de 95% y un valor p. Humedad y elongación: r = 0.9478, entre 0.9064 y 0.9711. Resistencia y humedad: r = −0.5002, entre −0.6921 y −0.2422, con p = 0.0004678, así que la baja de resistencia con la humedad no es azar. Temperatura del molde y humedad: r = −0.2106 con p = 0.165, un intervalo de −0.4748 a 0.0884 que incluye 0: no hay evidencia de que se movieran juntas.",
    );
    pub const bubble: ExampleItem = note(
        "A bubble plot (Graph › Bubble plot) adds a third variable to the scatterplot: each bubble’s area is the pellets’ moisture. The largest bubble, 0.192% moisture, sits low at 49.12 MPa, and the smallest, 0.025%, high at 55.24 MPa: drying the pellets well is part of getting the strength.",
        "Una gráfica de burbujas (Gráfica › Gráfica de burbujas) agrega una tercera variable a la de dispersión: el área de cada burbuja es la humedad de los pellets. La burbuja más grande, 0.192% de humedad, queda abajo en 49.12 MPa, y la más chica, 0.025%, arriba en 55.24 MPa: secar bien los pellets es parte de lograr la resistencia.",
    );
    pub const covariance: ExampleItem = note(
        "Covariance (Stat › Basic Statistics › Covariance) keeps the units a correlation drops. Strength’s variance is 6.02007 MPa², moisture’s 0.0027258 (%)², and their covariance −0.0640705 MPa·%. Divided by the product of their standard deviations it gives back the correlation of −0.5002; on its own its size says little, since it changes with the units.",
        "Covarianza (Estadísticas › Estadística básica › Covarianza) conserva las unidades que la correlación quita. La varianza de la resistencia es 6.02007 MPa², la de la humedad 0.0027258 (%)², y su covarianza −0.0640705 MPa·%. Dividida entre el producto de sus desviaciones estándar devuelve la correlación de −0.5002; sola, su tamaño dice poco, ya que cambia con las unidades.",
    );
    pub const distribution: ExampleItem = note(
        "None of B’s 15 bars was below 45 MPa, but that does not make B safe. A distribution plot (Graph › Distribution plot) of a normal distribution with B’s mean and standard deviation, 48.33 and 1.44 MPa, shades the area below 45: 0.0104, about one bar in a hundred under the minimum.",
        "Ninguna de las 15 probetas de B quedó abajo de 45 MPa, pero eso no hace seguro a B. Una gráfica de distribución (Gráfica › Gráfica de distribución) de una normal con la media y la desviación estándar de B, 48.33 y 1.44 MPa, sombrea el área abajo de 45: 0.0104, cerca de una probeta de cada cien abajo del mínimo.",
    );
    pub const weibull: ExampleItem = note(
        "The lab cycled 20 of C’s bars at a fixed load until each broke. Lifetimes usually follow a Weibull distribution rather than a normal one, so the probability plot uses Weibull (Graph › Probability plot), and the points follow its line. The shape, 1.63, is above 1: failures come from wear-out, more likely as the cycles add up. Half the bars fail by 83,516 cycles and 10% by 26,346, with a 95% interval of 14,166 to 48,999. Against a requirement of 10,000 cycles, even the interval’s lower end leaves room.",
        "El laboratorio cicló 20 probetas de C con una carga fija hasta que cada una se rompió. Los tiempos de vida suelen seguir una distribución de Weibull más que una normal, así que la gráfica de probabilidad usa Weibull (Gráfica › Gráfica de probabilidad), y los puntos siguen su línea. La forma, 1.63, es mayor que 1: las fallas vienen del desgaste, más probables conforme se acumulan los ciclos. La mitad de las probetas falla a los 83,516 ciclos y 10% a los 26,346, con un intervalo de 95% de 14,166 a 48,999. Contra un requisito de 10,000 ciclos, hasta el extremo inferior del intervalo deja margen.",
    );
    pub const lots: ExampleItem = note(
        "Before approving C, the lab charted the viscosity from C’s certificates for its last 30 lots on an Individuals chart and a Moving range chart (Stat › Control Charts › Variables charts for individuals). Lot 22, at 446 Pa·s, is above the upper limit of 436.17. On the moving range chart it fails twice, at 22 and 23: one odd value makes a large range with the lot before it and with the lot after it.",
        "Antes de aprobar a C, el laboratorio graficó la viscosidad de los certificados de sus últimos 30 lotes en una gráfica de individuos y una de rango móvil (Estadísticas › Gráficas de control › Gráficas de variables para individuos). El lote 22, con 446 Pa·s, pasa el límite superior de 436.17. En la gráfica de rango móvil falla dos veces, en 22 y 23: un valor raro hace un rango grande con el lote anterior y otro con el siguiente.",
    );
    pub const conclusion: ExampleItem = note(
        "Findings and decision:\n\n1. B is out: its mean strength, 48.33 MPa, is clearly the lowest, and about 1% of its bars would fall below 45 MPa.\n2. A and C are equally strong, so the lab approves C, the lower price.\n3. Moisture lowers strength. Action: dry the pellets before molding and fix the mold temperature in production.\n4. C had one unusual lot in 30. Action: measure the viscosity of every incoming lot and add it to these charts.",
        "Hallazgos y decisión:\n\n1. B queda fuera: su resistencia media, 48.33 MPa, es claramente la más baja, y cerca de 1% de sus probetas quedaría abajo de 45 MPa.\n2. A y C son igual de resistentes, así que el laboratorio aprueba a C, el de menor precio.\n3. La humedad baja la resistencia. Acción: secar los pellets antes de moldear y fijar la temperatura del molde en producción.\n4. C tuvo un lote inusual de 30. Acción: medir la viscosidad de cada lote que llega y agregarla a estas gráficas.",
    );
}

/// The fill-weight example's notes.
pub mod filler {
    use crate::examples::example::{ExampleItem, note};

    pub const intro: ExampleItem = note(
        "A two-head filler puts ground coffee into jars labelled 500 g. The line aims at 502 g so that almost no jar weighs less than its label, and the checkweigher’s long record puts the filler’s standard deviation at 1.5 g. Quality pulled 30 jars from each head (Head 1 and Head 2) and weighed them.\n\nThe questions: is each head on its 502 g target, and do the two heads fill alike? Every gram above the target is coffee given away. Each note says why the next analysis comes and what it shows.",
        "Una llenadora de dos cabezales pone café molido en frascos etiquetados con 500 g. La línea apunta a 502 g para que casi ningún frasco pese menos que su etiqueta, y el largo registro de la báscula de control pone la desviación estándar de la llenadora en 1.5 g. Calidad tomó 30 frascos de cada cabezal (Cabezal 1 y Cabezal 2) y los pesó.\n\nLas preguntas: ¿cada cabezal está en su objetivo de 502 g, y los dos cabezales llenan igual? Cada gramo arriba del objetivo es café regalado. Cada nota dice por qué sigue el siguiente análisis y qué muestra.",
    );

    pub const descriptive: ExampleItem = note(
        "The numbers first (Stat › Basic Statistics › Descriptive statistics). Head 1 averages 502.797 g and Head 2 501.757 g, with standard deviations of 1.262 and 1.378 g, in line with the filler’s 1.5 g. Head 1’s lightest jar, 498.8 g, is flagged as unusually low, though still above the label.",
        "Primero, los números (Estadísticas › Estadística básica › Estadísticas descriptivas). El cabezal 1 promedia 502.797 g y el cabezal 2 501.757 g, con desviaciones estándar de 1.262 y 1.378 g, acordes con los 1.5 g de la llenadora. El frasco más ligero del cabezal 1, de 498.8 g, aparece como inusualmente bajo, aunque sigue arriba de la etiqueta.",
    );

    pub const boxplot: ExampleItem = note(
        "A boxplot of both columns (Graph › Boxplot) puts Head 1’s median, 502.950 g, above Head 2’s, 501.750 g, with boxes of about the same height. A picture can’t tell whether a gap of about a gram is more than chance; the tests below can.",
        "Una gráfica de caja de ambas columnas (Gráfica › Gráfica de caja) pone la mediana del cabezal 1, 502.950 g, arriba de la del cabezal 2, 501.750 g, con cajas de casi la misma altura. Una gráfica no puede decir si una diferencia de un gramo es más que azar; las pruebas de abajo sí.",
    );
    pub const outlier: ExampleItem = note(
        "Is Head 1’s 498.8 g jar an outlier, or just the light end of the head? Grubbs’ test (Stat › Basic Statistics › Outlier test) measures the most extreme value of each column in standard deviations from its mean. Head 1’s lightest jar, 498.800 g in row 25, gives G = 3.167 and p = 0.01444: an outlier at α = 0.05. Head 2’s most extreme, 505.000 g in row 1, gives G = 2.354 and p = 0.415, not an outlier. A flag is a question, not a reason to delete: the jar stays in the tests below, and the checkweigher’s record for it is the next thing to read.",
        "¿El frasco de 498.8 g del cabezal 1 es un valor atípico, o solo el extremo ligero del cabezal? La prueba de Grubbs (Estadísticas › Estadística básica › Prueba de valores atípicos) mide el valor más extremo de cada columna en desviaciones estándar desde su media. El frasco más ligero del cabezal 1, 498.800 g en la fila 25, da G = 3.167 y p = 0.01444: un valor atípico con α = 0.05. El más extremo del cabezal 2, 505.000 g en la fila 1, da G = 2.354 y p = 0.415, no es atípico. Una señal es una pregunta, no una razón para borrar: el frasco se queda en las pruebas de abajo, y lo siguiente es leer el registro de la báscula de control para él.",
    );

    pub const oneZ: ExampleItem = note(
        "Is each head on target? The 1-sample Z test (Stat › Basic Statistics › 1-sample Z) takes the filler’s known standard deviation, 1.5 g, rather than estimating it from 30 jars, and tests each head’s mean against 502 g. Head 1: Z = 2.91 and p = 0.004, with its mean between 502.2599 and 503.3334 g at 95% confidence, so it runs high. Head 2: Z = −0.89 and p = 0.374, so the data do not show it off target: its mean is between 501.2199 and 502.2934 g, which holds 502 g.",
        "¿Cada cabezal está en su objetivo? La prueba Z de 1 muestra (Estadísticas › Estadística básica › Z de 1 muestra) toma la desviación estándar conocida de la llenadora, 1.5 g, en vez de estimarla con 30 frascos, y prueba la media de cada cabezal contra 502 g. Cabezal 1: Z = 2.91 y p = 0.004, con su media entre 502.2599 y 503.3334 g con 95% de confianza, así que llena de más. Cabezal 2: Z = −0.89 y p = 0.374, así que los datos no lo muestran fuera del objetivo: su media está entre 501.2199 y 502.2934 g, que incluye 502 g.",
    );

    pub const twoT: ExampleItem = note(
        "Do the two heads differ? The 2-sample t test (Stat › Basic Statistics › 2-sample t), by Welch’s method since nothing says the heads vary alike, puts Head 1 1.04 g above Head 2, with a 95% interval from 0.357 to 1.723 g. T is 3.05 with 57.56 degrees of freedom and p = 0.003: the difference is real.",
        "¿Los dos cabezales son distintos? La prueba t de 2 muestras (Estadísticas › Estadística básica › t de 2 muestras), por el método de Welch, ya que nada dice que los cabezales varíen igual, pone el cabezal 1 1.04 g arriba del cabezal 2, con un intervalo de 95% de 0.357 a 1.723 g. T es 3.05 con 57.56 grados de libertad y p = 0.003: la diferencia es real.",
    );

    pub const oneVariance: ExampleItem = note(
        "Is each head’s spread within the filler’s 1.5 g? The 1 variance test (Stat › Basic Statistics › 1 variance) tests each head’s standard deviation against it, by Bonett’s method, which does not need normal data, and by the chi-square test, which does. Head 1, at 1.2620 g, gives p = 0.444 by Bonett’s method and 0.249 by chi-square; Head 2, at 1.3778 g, 0.590 and 0.589. Neither head’s spread differs from the filler’s record. Head 1’s Bonett interval, 0.8524 to 1.9992 g, is wider than its chi-square one, 1.0051 to 1.6966 g: Bonett’s method allows for the long tail its light jar gives, where the chi-square test assumes normal data.",
        "¿La dispersión de cada cabezal cabe en los 1.5 g de la llenadora? La prueba de 1 varianza (Estadísticas › Estadística básica › 1 varianza) prueba la desviación estándar de cada cabezal contra ese valor, con el método de Bonett, que no necesita datos normales, y con la prueba de chi-cuadrada, que sí. El cabezal 1, con 1.2620 g, da p = 0.444 con Bonett y 0.249 con chi-cuadrada; el cabezal 2, con 1.3778 g, 0.590 y 0.589. La dispersión de ningún cabezal difiere del registro de la llenadora. El intervalo de Bonett del cabezal 1, de 0.8524 a 1.9992 g, es más ancho que el de chi-cuadrada, de 1.0051 a 1.6966 g: el método de Bonett toma en cuenta la cola larga que le da su frasco ligero, donde la prueba de chi-cuadrada supone datos normales.",
    );

    pub const twoVariances: ExampleItem = note(
        "Do the heads vary alike? The 2 variances test (Stat › Basic Statistics › 2 variances) puts the ratio of their standard deviations at 0.915966, and neither Bonett’s test (p = 0.713) nor Levene’s (p = 0.422) finds a difference. Welch’s t test above did not need equal spreads, and the heads have them anyway: moving Head 1’s mean is the whole fix.",
        "¿Los cabezales varían igual? La prueba de 2 varianzas (Estadísticas › Estadística básica › 2 varianzas) pone la razón de sus desviaciones estándar en 0.915966, y ni la prueba de Bonett (p = 0.713) ni la de Levene (p = 0.422) encuentran diferencia. La prueba t de Welch de arriba no necesitaba dispersiones iguales, y de todos modos los cabezales las tienen: mover la media del cabezal 1 es todo el ajuste.",
    );

    pub const conclusion: ExampleItem = note(
        "Findings and actions:\n\n1. Head 1 averages 502.797 g, above the 502 g target and about a gram above Head 2. Action: bring Head 1’s setting down to the target.\n2. Head 2 shows no offset that 30 jars can detect: its mean is between 501.2199 and 502.2934 g. Action: none for now; weigh more jars if a smaller offset matters.\n3. Both heads keep the filler’s 1.5 g spread, and each other’s. Action: none.\n\nNext: weigh 30 new jars from Head 1 and paste them over its column; every result in this project runs again on the new data.",
        "Hallazgos y acciones:\n\n1. El cabezal 1 promedia 502.797 g, arriba del objetivo de 502 g y cerca de un gramo arriba del cabezal 2. Acción: bajar el ajuste del cabezal 1 al objetivo.\n2. El cabezal 2 no muestra un desvío que 30 frascos puedan detectar: su media está entre 501.2199 y 502.2934 g. Acción: ninguna por ahora; pesa más frascos si importa un desvío menor.\n3. Ambos cabezales mantienen la dispersión de 1.5 g de la llenadora, y la misma entre sí. Acción: ninguna.\n\nSiguiente paso: pesa 30 frascos nuevos del cabezal 1 y pégalos sobre su columna; todos los resultados de este proyecto vuelven a correr con los datos nuevos.",
    );
}
