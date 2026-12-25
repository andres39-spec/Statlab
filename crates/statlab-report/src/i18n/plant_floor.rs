//! The words of plant-floor data entry (P10): its setup, the entry screen and its alarms. The
//! alarms are read by an operator beside a machine, so they keep the rules of In plain words
//! (`views::plain::check`; `crates/statlab-cli/tests/plant_floor.rs` holds them to it).
#![allow(non_upper_case_globals)]

use super::Localized;

const fn w(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

// ---- Alarms: what is on each panel ------------------------------------------------------------

pub const whatI: Localized = w("readings", "lecturas");
pub const whatXbar: Localized = w("sample averages", "promedios de muestra");
pub const whatMR: Localized = w("steps between readings", "saltos entre lecturas");
pub const whatSpread: Localized = w("spreads within a sample", "dispersiones dentro de la muestra");
pub const whatP: Localized = w("shares of defective parts", "proporciones de piezas defectuosas");
pub const whatNP: Localized = w("counts of defective parts", "conteos de piezas defectuosas");
pub const whatC: Localized = w("counts of defects", "conteos de defectos");
pub const whatU: Localized = w("defects per unit", "conteos de defectos por unidad");

// ---- Alarms: beyond the specification ---------------------------------------------------------

pub const specTitle: Localized = w("Out of specification: {value}", "Fuera de especificación: {value}");
pub const specHigh: Localized = w(
    "The largest allowed is {limit}. Set this part apart from the good ones.",
    "Lo máximo permitido es {limit}. Separe esta pieza de las buenas.",
);
pub const specLow: Localized = w(
    "The smallest allowed is {limit}. Set this part apart from the good ones.",
    "Lo mínimo permitido es {limit}. Separe esta pieza de las buenas.",
);

// ---- Alarms: test 1, by panel -----------------------------------------------------------------

pub const farIHigh: Localized = w("Reading {n} is unusually high", "La lectura {n} es inusualmente alta");
pub const farILow: Localized = w("Reading {n} is unusually low", "La lectura {n} es inusualmente baja");
pub const farXbarHigh: Localized = w("The average of sample {n} is unusually high", "El promedio de la muestra {n} es inusualmente alto");
pub const farXbarLow: Localized = w("The average of sample {n} is unusually low", "El promedio de la muestra {n} es inusualmente bajo");
pub const farMR: Localized =
    w("Readings {before} and {n} are unusually far apart", "Las lecturas {before} y {n} están inusualmente separadas");
pub const farSpreadHigh: Localized =
    w("The parts of sample {n} differ from each other more than usual", "Las piezas de la muestra {n} difieren entre sí más de lo usual");
pub const farSpreadLow: Localized =
    w("The parts of sample {n} are more alike than usual", "Las piezas de la muestra {n} se parecen entre sí más de lo usual");
pub const farPHigh: Localized =
    w("Sample {n} has more defective parts than usual", "La muestra {n} tiene más piezas defectuosas de lo usual");
pub const farPLow: Localized =
    w("Sample {n} has fewer defective parts than usual", "La muestra {n} tiene menos piezas defectuosas de lo usual");
pub const farCHigh: Localized = w("Sample {n} has more defects than usual", "La muestra {n} tiene más defectos de lo usual");
pub const farCLow: Localized = w("Sample {n} has fewer defects than usual", "La muestra {n} tiene menos defectos de lo usual");

pub const farAbove: Localized = w(
    "It comes to {value}, above the top line of the chart, {limit}. A steady process almost never goes there: look now for what changed.",
    "Llega a {value}, por encima de la línea superior de la gráfica, {limit}. Un proceso estable casi nunca llega ahí: busque ahora qué cambió.",
);
pub const farBelow: Localized = w(
    "It comes to {value}, below the bottom line of the chart, {limit}. A steady process almost never goes there: look now for what changed.",
    "Llega a {value}, por debajo de la línea inferior de la gráfica, {limit}. Un proceso estable casi nunca llega ahí: busque ahora qué cambió.",
);
pub const farBetter: Localized = w(
    "It comes to {value}, below the bottom line of the chart, {limit}. That is good news if it is real: check the count or the gauge, and write down what was different.",
    "Llega a {value}, por debajo de la línea inferior de la gráfica, {limit}. Es buena noticia si es real: revise el conteo o el instrumento y anote qué fue diferente.",
);

// ---- Alarms: the tests that look at several points --------------------------------------------

pub const sideHigh: Localized = w("9 {what} in a row above the middle line", "9 {what} en fila por encima de la línea central");
pub const sideLow: Localized = w("9 {what} in a row below the middle line", "9 {what} en fila por debajo de la línea central");
pub const sideWhy: Localized = w(
    "If nothing had changed, 9 in a row on one side would come up only about once in 250 times. The process has most likely moved to a new level: look for what changed since these points began.",
    "Si nada hubiera cambiado, 9 en fila de un mismo lado saldrían solo cerca de una vez en 250. Lo más probable es que el proceso se haya movido a otro nivel: busque qué cambió desde que empezaron estos puntos.",
);
pub const trendHigh: Localized =
    w("7 {what} in a row, each above the one before", "7 {what} en fila, cada punto más arriba que el anterior");
pub const trendLow: Localized = w("7 {what} in a row, each below the one before", "7 {what} en fila, cada punto más abajo que el anterior");
pub const trendWhy: Localized = w(
    "The process is drifting. Look for something that changes little by little: a tool that wears, a bath that weakens, a machine that warms up.",
    "El proceso se está corriendo poco a poco. Busque algo que cambie así: una herramienta que se gasta, un baño que se debilita, una máquina que se calienta.",
);
pub const zigzag: Localized = w("15 {what} in a row going up and down in turn", "15 {what} en fila que suben y bajan por turnos");
pub const zigzagWhy: Localized = w(
    "Something is taking turns: two machines, two materials or two people. Chart each one apart.",
    "Algo se está turnando: dos máquinas, dos materiales o dos personas. Grafique cada uno por separado.",
);
pub const twoHigh: Localized =
    w("2 of the last 3 {what} are close to the top line", "2 de los últimos 3 puntos ({what}) están cerca de la línea superior");
pub const twoLow: Localized =
    w("2 of the last 3 {what} are close to the bottom line", "2 de los últimos 3 puntos ({what}) están cerca de la línea inferior");
pub const twoWhy: Localized = w(
    "One so far from the middle line happens now and then; two so close together seldom do without a cause. Look for what changed.",
    "Un punto tan lejos de la línea central ocurre de vez en cuando; dos tan seguidos rara vez ocurren sin una causa. Busque qué cambió.",
);
pub const fourHigh: Localized =
    w("4 of the last 5 {what} lean toward the top line", "4 de los últimos 5 puntos ({what}) se inclinan hacia la línea superior");
pub const fourLow: Localized =
    w("4 of the last 5 {what} lean toward the bottom line", "4 de los últimos 5 puntos ({what}) se inclinan hacia la línea inferior");
pub const fourWhy: Localized = w(
    "The process has probably moved a little to that side. Look for a small change: a setting, a new lot, another gauge.",
    "Es probable que el proceso se haya movido un poco hacia ese lado. Busque un cambio pequeño: un ajuste, un lote nuevo, otro instrumento.",
);
pub const huddle: Localized = w("15 {what} in a row very close to the middle line", "15 {what} en fila muy cerca de la línea central");
pub const huddleWhy: Localized = w(
    "Points should spread over more of the chart. The lines may be out of date, or each sample may mix parts from different machines: tell the person who set up this station.",
    "Los puntos deberían repartirse más en la gráfica. Las líneas pueden estar atrasadas, o cada muestra puede mezclar piezas de distintas máquinas: avise a quien configuró esta estación.",
);
pub const avoid: Localized =
    w("8 {what} in a row, none near the middle line", "8 {what} en fila, sin ningún punto cerca de la línea central");
pub const avoidWhy: Localized = w(
    "The points seem to come from two different processes, one high and one low. Check whether machines, materials or people are being mixed.",
    "Los puntos parecen venir de dos procesos distintos, uno alto y uno bajo. Revise si se están mezclando máquinas, materiales o personas.",
);

// ---- Alarms: Pre-Control ----------------------------------------------------------------------

pub const pcAdjustHigh: Localized = w("Adjust the process: it runs high", "Ajuste el proceso: está alto");
pub const pcAdjustLow: Localized = w("Adjust the process: it runs low", "Ajuste el proceso: está bajo");
pub const pcAdjustWhy: Localized = w(
    "Both parts of the pair fell in the yellow zone on the same side. Adjust, then get 5 parts in a row in the green zone before going on.",
    "Las dos piezas del par cayeron en la zona amarilla del mismo lado. Ajuste y luego consiga 5 piezas seguidas en la zona verde antes de seguir.",
);
pub const pcNotReady: Localized = w("Not ready to start: adjust the process", "Todavía no puede arrancar: ajuste el proceso");
pub const pcNotReadyWhy: Localized = w(
    "Production starts with 5 parts in a row in the green zone. Adjust, and begin counting again.",
    "La producción arranca con 5 piezas seguidas en la zona verde. Ajuste y vuelva a contar desde el principio.",
);
pub const pcStop: Localized = w("Stop the process: a part is in the red zone", "Pare el proceso: una pieza está en la zona roja");
pub const pcStopWhy: Localized = w(
    "A part in the red zone is out of specification. Find why and correct it, then get 5 parts in a row in the green zone.",
    "Una pieza en la zona roja está fuera de especificación. Encuentre por qué y corríjalo; luego consiga 5 piezas seguidas en la zona verde.",
);
pub const pcScatter: Localized = w("Stop the process: it varies too much", "Pare el proceso: varía demasiado");
pub const pcScatterWhy: Localized = w(
    "One part of the pair fell in the yellow zone on the high side and the other on the low side. Adjusting will not help: find what makes the parts so different, then get 5 parts in a row in the green zone.",
    "Una pieza del par cayó en la zona amarilla del lado alto y la otra en la del lado bajo. Ajustar no ayuda: encuentre qué hace tan distintas a las piezas y luego consiga 5 piezas seguidas en la zona verde.",
);

// ---- Where the station stands -----------------------------------------------------------------

pub const nextReading: Localized = w("Reading {n}", "Lectura {n}");
pub const nextOfSample: Localized = w("Sample {n}: reading {k} of {size}", "Muestra {n}: lectura {k} de {size}");
pub const nextSample: Localized = w("Sample {n}", "Muestra {n}");

pub const limitsWait: Localized = w(
    "The chart's lines are still being worked out: point {n} of {points}. Until then only the specification raises an alarm.",
    "Las líneas de la gráfica todavía se están calculando: punto {n} de {points}. Hasta entonces solo la especificación da alarma.",
);
pub const limitsWaitCounts: Localized = w(
    "The chart's lines are still being worked out: point {n} of {points}. No alarm comes before then.",
    "Las líneas de la gráfica todavía se están calculando: punto {n} de {points}. Antes de eso no hay alarmas.",
);
pub const limitsFlat: Localized = w(
    "The lines cannot be worked out yet: the points show no difference between them. The station keeps waiting.",
    "Las líneas todavía no se pueden calcular: los puntos no muestran ninguna diferencia. La estación sigue esperando.",
);
pub const limitsFrom: Localized =
    w("Lines from {points} points, held since then.", "Líneas calculadas con {points} puntos, fijas desde entonces.");
pub const limitsKnown: Localized = w("Lines from the values given in the setup.", "Líneas con los valores dados en la configuración.");
pub const limitsOdd: Localized = w(
    "Point {list}, among those the lines came from, stands out from them, so the lines may be too wide. Tell the person who set up this station.",
    "El punto {list}, de los que dieron las líneas, se sale de ellas, así que las líneas pueden ser demasiado anchas. Avise a quien configuró esta estación.",
);
pub const limitsOddMany: Localized = w(
    "Points {list}, among those the lines came from, stand out from them, so the lines may be too wide. Tell the person who set up this station.",
    "Los puntos {list}, de los que dieron las líneas, se salen de ellas, así que las líneas pueden ser demasiado anchas. Avise a quien configuró esta estación.",
);
pub const steady: Localized = w("No alarm. Go on.", "Sin alarmas. Continúe.");
pub const waitingOne: Localized = w("1 alarm waits for an answer.", "1 alarma espera respuesta.");
pub const waitingMany: Localized = w("{n} alarms wait for an answer.", "{n} alarmas esperan respuesta.");
pub const pcQualify: Localized =
    w("Before starting: {k} of 5 parts in a row in the green zone.", "Antes de arrancar: {k} de 5 piezas seguidas en la zona verde.");
pub const pcRunning: Localized =
    w("Running. Measure two parts in a row at each check.", "En producción. Mida dos piezas seguidas en cada revisión.");
pub const pcHalf: Localized = w("Running. Measure the second part of the pair now.", "En producción. Mida ahora la segunda pieza del par.");

// ---- The chart --------------------------------------------------------------------------------

pub const chartLabel: Localized = w(
    "Live chart of {measure}, {n} points. The last is {value}. {state}",
    "Gráfica en vivo de {measure}, {n} puntos. El último es {value}. {state}",
);
pub const chartEmpty: Localized = w("The chart starts with the first point.", "La gráfica empieza con el primer punto.");
pub const keyAlarm: Localized = w("Red square: an alarm", "Cuadro rojo: una alarma");
pub const keyExplained: Localized = w("✓ answered", "✓ con respuesta");
pub const keySpec: Localized = w("Ring: out of specification", "Anillo: fuera de especificación");
