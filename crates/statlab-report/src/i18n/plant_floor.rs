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
    "Lo máximo permitido es {limit}. Separa esta pieza de las buenas.",
);
pub const specLow: Localized = w(
    "The smallest allowed is {limit}. Set this part apart from the good ones.",
    "Lo mínimo permitido es {limit}. Separa esta pieza de las buenas.",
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
    "Llega a {value}, por encima de la línea superior de la gráfica, {limit}. Un proceso estable casi nunca llega ahí: busca ahora qué cambió.",
);
pub const farBelow: Localized = w(
    "It comes to {value}, below the bottom line of the chart, {limit}. A steady process almost never goes there: look now for what changed.",
    "Llega a {value}, por debajo de la línea inferior de la gráfica, {limit}. Un proceso estable casi nunca llega ahí: busca ahora qué cambió.",
);
pub const farBetter: Localized = w(
    "It comes to {value}, below the bottom line of the chart, {limit}. That is good news if it is real: check the count or the gauge, and write down what was different.",
    "Llega a {value}, por debajo de la línea inferior de la gráfica, {limit}. Es buena noticia si es real: revisa el conteo o el instrumento y anota qué fue diferente.",
);

// ---- Alarms: the tests that look at several points --------------------------------------------

pub const sideHigh: Localized = w("9 {what} in a row above the middle line", "9 {what} en fila por encima de la línea central");
pub const sideLow: Localized = w("9 {what} in a row below the middle line", "9 {what} en fila por debajo de la línea central");
pub const sideWhy: Localized = w(
    "If nothing had changed, 9 in a row on one side would come up only about once in 250 times. The process has most likely moved to a new level: look for what changed since these points began.",
    "Si nada hubiera cambiado, 9 en fila de un mismo lado saldrían solo cerca de una vez en 250. Lo más probable es que el proceso se haya movido a otro nivel: busca qué cambió desde que empezaron estos puntos.",
);
pub const trendHigh: Localized =
    w("7 {what} in a row, each above the one before", "7 {what} en fila, cada punto más arriba que el anterior");
pub const trendLow: Localized = w("7 {what} in a row, each below the one before", "7 {what} en fila, cada punto más abajo que el anterior");
pub const trendWhy: Localized = w(
    "The process is drifting. Look for something that changes little by little: a tool that wears, a bath that weakens, a machine that warms up.",
    "El proceso se está corriendo poco a poco. Busca algo que cambie así: una herramienta que se gasta, un baño que se debilita, una máquina que se calienta.",
);
pub const zigzag: Localized = w("15 {what} in a row going up and down in turn", "15 {what} en fila que suben y bajan por turnos");
pub const zigzagWhy: Localized = w(
    "Something is taking turns: two machines, two materials or two people. Chart each one apart.",
    "Algo se está turnando: dos máquinas, dos materiales o dos personas. Grafica cada uno por separado.",
);
pub const twoHigh: Localized =
    w("2 of the last 3 {what} are close to the top line", "2 de los últimos 3 puntos ({what}) están cerca de la línea superior");
pub const twoLow: Localized =
    w("2 of the last 3 {what} are close to the bottom line", "2 de los últimos 3 puntos ({what}) están cerca de la línea inferior");
pub const twoWhy: Localized = w(
    "One so far from the middle line happens now and then; two so close together seldom do without a cause. Look for what changed.",
    "Un punto tan lejos de la línea central ocurre de vez en cuando; dos tan seguidos rara vez ocurren sin una causa. Busca qué cambió.",
);
pub const fourHigh: Localized =
    w("4 of the last 5 {what} lean toward the top line", "4 de los últimos 5 puntos ({what}) se inclinan hacia la línea superior");
pub const fourLow: Localized =
    w("4 of the last 5 {what} lean toward the bottom line", "4 de los últimos 5 puntos ({what}) se inclinan hacia la línea inferior");
pub const fourWhy: Localized = w(
    "The process has probably moved a little to that side. Look for a small change: a setting, a new lot, another gauge.",
    "Es probable que el proceso se haya movido un poco hacia ese lado. Busca un cambio pequeño: un ajuste, un lote nuevo, otro instrumento.",
);
pub const huddle: Localized = w("15 {what} in a row very close to the middle line", "15 {what} en fila muy cerca de la línea central");
pub const huddleWhy: Localized = w(
    "Points should spread over more of the chart. The lines may be out of date, or each sample may mix parts from different machines: tell the person who set up this station.",
    "Los puntos deberían repartirse más en la gráfica. Las líneas pueden estar atrasadas, o cada muestra puede mezclar piezas de distintas máquinas: avisa a quien configuró esta estación.",
);
pub const avoid: Localized =
    w("8 {what} in a row, none near the middle line", "8 {what} en fila, sin ningún punto cerca de la línea central");
pub const avoidWhy: Localized = w(
    "The points seem to come from two different processes, one high and one low. Check whether machines, materials or people are being mixed.",
    "Los puntos parecen venir de dos procesos distintos, uno alto y uno bajo. Revisa si se están mezclando máquinas, materiales o personas.",
);

// ---- Alarms: Pre-Control ----------------------------------------------------------------------

pub const pcAdjustHigh: Localized = w("Adjust the process: it runs high", "Ajusta el proceso: está alto");
pub const pcAdjustLow: Localized = w("Adjust the process: it runs low", "Ajusta el proceso: está bajo");
pub const pcAdjustWhy: Localized = w(
    "Both parts of the pair fell in the yellow zone on the same side. Adjust, then get 5 parts in a row in the green zone before going on.",
    "Las dos piezas del par cayeron en la zona amarilla del mismo lado. Ajusta y luego consigue 5 piezas seguidas en la zona verde antes de seguir.",
);
pub const pcNotReady: Localized = w("Not ready to start: adjust the process", "Todavía no puede arrancar: ajusta el proceso");
pub const pcNotReadyWhy: Localized = w(
    "Production starts with 5 parts in a row in the green zone. Adjust, and begin counting again.",
    "La producción arranca con 5 piezas seguidas en la zona verde. Ajusta y vuelve a contar desde el principio.",
);
pub const pcStop: Localized = w("Stop the process: a part is in the red zone", "Detén el proceso: una pieza está en la zona roja");
pub const pcStopWhy: Localized = w(
    "A part in the red zone is out of specification. Find why and correct it, then get 5 parts in a row in the green zone.",
    "Una pieza en la zona roja está fuera de especificación. Encuentra por qué y corrígelo; luego consigue 5 piezas seguidas en la zona verde.",
);
pub const pcScatter: Localized = w("Stop the process: it varies too much", "Detén el proceso: varía demasiado");
pub const pcScatterWhy: Localized = w(
    "One part of the pair fell in the yellow zone on the high side and the other on the low side. Adjusting will not help: find what makes the parts so different, then get 5 parts in a row in the green zone.",
    "Una pieza del par cayó en la zona amarilla del lado alto y la otra en la del lado bajo. Ajustar no ayuda: encuentra qué hace tan distintas a las piezas y luego consigue 5 piezas seguidas en la zona verde.",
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
    "El punto {list}, de los que dieron las líneas, se sale de ellas, así que las líneas pueden ser demasiado anchas. Avisa a quien configuró esta estación.",
);
pub const limitsOddMany: Localized = w(
    "Points {list}, among those the lines came from, stand out from them, so the lines may be too wide. Tell the person who set up this station.",
    "Los puntos {list}, de los que dieron las líneas, se salen de ellas, así que las líneas pueden ser demasiado anchas. Avisa a quien configuró esta estación.",
);
pub const steady: Localized = w("No alarm. Go on.", "Sin alarmas. Continúa.");
pub const waitingOne: Localized = w("1 alarm waits for an answer.", "1 alarma espera respuesta.");
pub const waitingMany: Localized = w("{n} alarms wait for an answer.", "{n} alarmas esperan respuesta.");
pub const pcQualify: Localized =
    w("Before starting: {k} of 5 parts in a row in the green zone.", "Antes de arrancar: {k} de 5 piezas seguidas en la zona verde.");
pub const pcRunning: Localized =
    w("Running. Measure two parts in a row at each check.", "En producción. Mide dos piezas seguidas en cada revisión.");
pub const pcHalf: Localized = w("Running. Measure the second part of the pair now.", "En producción. Mide ahora la segunda pieza del par.");

// ---- The chart --------------------------------------------------------------------------------

pub const chartLabel: Localized = w(
    "Live chart of {measure}, {n} points. The last is {value}. {state}",
    "Gráfica en vivo de {measure}, {n} puntos. El último es {value}. {state}",
);
pub const chartEmpty: Localized = w("The chart starts with the first point.", "La gráfica empieza con el primer punto.");
pub const keyAlarm: Localized = w("Red square: an alarm", "Cuadro rojo: una alarma");
pub const keyExplained: Localized = w("✓ answered", "✓ con respuesta");
pub const keySpec: Localized = w("Ring: out of specification", "Anillo: fuera de especificación");

// ---- The setup --------------------------------------------------------------------------------

pub const setupLead: Localized = w(
    "Set the station up once. The operator then sees only a keypad, a live chart and its alarms.",
    "Configura la estación una sola vez. Después el operador solo ve un teclado, una gráfica en vivo y sus alarmas.",
);
pub const setupMeasure: Localized = w("What is measured or counted", "Qué se mide o se cuenta");
pub const setupMeasureHint: Localized = w("Such as Diameter. It names the column.", "Por ejemplo, Diámetro. Da nombre a la columna.");
pub const setupUnit: Localized = w("Unit", "Unidad");
pub const setupChart: Localized = w("Chart", "Gráfica");
pub const chartIMR: Localized = w("I-MR: one measurement at a time", "I-MR: una medición a la vez");
pub const chartXbarR: Localized = w("Xbar-R: samples of a few parts", "Xbar-R: muestras de pocas piezas");
pub const chartXbarS: Localized = w("Xbar-S: larger samples", "Xbar-S: muestras más grandes");
pub const chartP: Localized = w("P: share of defective parts", "P: proporción de piezas defectuosas");
pub const chartNP: Localized = w("NP: number of defective parts", "NP: número de piezas defectuosas");
pub const chartC: Localized = w("C: defects in samples of one size", "C: defectos en muestras de un mismo tamaño");
pub const chartU: Localized = w("U: defects per unit", "U: defectos por unidad");
pub const chartPC: Localized = w("Pre-Control: zones from the specification", "Precontrol: zonas a partir de la especificación");
pub const setupSubgroup: Localized = w("Readings in each sample", "Lecturas en cada muestra");
pub const setupInspected: Localized = w("Parts usually inspected in each sample", "Piezas que se inspeccionan normalmente en cada muestra");
pub const setupUnits: Localized = w("Units usually inspected in each sample", "Unidades que se inspeccionan normalmente en cada muestra");
pub const setupInspectedHint: Localized = w("The operator can change it for a sample.", "El operador puede cambiarlo en una muestra.");
pub const setupLsl: Localized = w("Lower specification limit", "Límite inferior de especificación");
pub const setupUsl: Localized = w("Upper specification limit", "Límite superior de especificación");
pub const setupSpecHint: Localized = w(
    "Optional. A reading beyond it is said apart from the chart's alarms.",
    "Opcional. Una lectura fuera de él se avisa aparte de las alarmas de la gráfica.",
);
pub const setupZonesHint: Localized = w("Both limits, or one with the target.", "Los dos límites, o uno con el objetivo.");
pub const setupTarget: Localized = w("Target, with one limit only", "Objetivo, solo con un límite");
pub const setupDecimals: Localized = w("Decimals shown", "Decimales que se muestran");
pub const setupDecimalsAsTyped: Localized = w("As they are typed", "Los que se escriban");
pub const setupLimits: Localized = w("The chart's limits come from", "Los límites de la gráfica salen de");
pub const setupKeep: Localized = w("The limits in force, kept as they are", "Los límites en uso, tal como están");
pub const setupEstimate: Localized = w("The station's first points, then held", "Los primeros puntos de la estación, y quedan fijos");
pub const setupBaseline: Localized = w("Readings already in the worksheet", "Lecturas que ya están en la hoja");
pub const setupKnown: Localized = w("Known values", "Valores conocidos");
pub const setupPoints: Localized = w("Points to wait for", "Puntos que se esperan");
pub const setupPointsHint: Localized = w(
    "20 to 25 are usual. Until then only the specification raises an alarm.",
    "Lo usual son de 20 a 25. Hasta entonces solo la especificación da alarma.",
);
pub const setupBaselineColumn: Localized = w("Column of readings", "Columna de lecturas");
pub const setupBaselineSizes: Localized = w("Column of numbers inspected", "Columna de números inspeccionados");
pub const setupMean: Localized = w("Process mean (μ)", "Media del proceso (μ)");
pub const setupShare: Localized = w("Share of defective parts, from 0 to 1", "Proporción de piezas defectuosas, de 0 a 1");
pub const setupRateC: Localized = w("Defects in a sample, on average", "Defectos en una muestra, en promedio");
pub const setupRateU: Localized = w("Defects per unit, on average", "Defectos por unidad, en promedio");
pub const setupSigma: Localized = w("Standard deviation of single readings (σ)", "Desviación estándar de lecturas individuales (σ)");
pub const setupTests: Localized = w("Tests that raise an alarm", "Pruebas que dan alarma");
pub const setupTestsHint: Localized = w(
    "Each one added stops a steady process more often for nothing. On the moving range only test 1 counts.",
    "Cada una que se agrega detiene más veces un proceso estable sin motivo. En el rango móvil solo cuenta la prueba 1.",
);
pub const setupFields: Localized = w("Other things to record with each reading", "Otros datos que se anotan con cada lectura");
pub const setupFieldsHint: Localized = w(
    "One a line, with the choices after a colon. For example: Operator: Ana, Luis, Marta",
    "Uno por línea, con las opciones después de dos puntos. Por ejemplo: Operador: Ana, Luis, Marta",
);
pub const setupCauses: Localized = w("What may be found (one a line)", "Lo que se puede encontrar (uno por línea)");
pub const setupActions: Localized = w("What may be done (one a line)", "Lo que se puede hacer (uno por línea)");
pub const setupReaction: Localized = w("Answers to an alarm", "Respuestas a una alarma");
pub const setupColumns: Localized = w("The readings go into", "Las lecturas van a");
pub const setupNewColumns: Localized = w("New columns", "Columnas nuevas");
pub const setupGoOn: Localized =
    w("The station's columns, after its {n} readings", "Las columnas de la estación, después de sus {n} lecturas");
pub const setupOnto: Localized = w("A column already there, after its readings", "Una columna que ya existe, después de sus lecturas");
pub const setupOntoColumn: Localized = w("Column to go on with", "Columna que se continúa");
pub const setupStart: Localized = w("Open the station", "Abrir la estación");
pub const setupLost: Localized = w(
    "The station's columns ({names}) are no longer in the worksheet, so it starts new ones.",
    "Las columnas de la estación ({names}) ya no están en la hoja, así que empieza otras nuevas.",
);

pub const badNumber: Localized = w("Type a number.", "Escribe un número.");
pub const badMeasure: Localized = w("Say what is measured or counted.", "Di qué se mide o se cuenta.");
pub const badSubgroup: Localized = w("A whole number from 2 to 25.", "Un número entero de 2 a 25.");
pub const badInspected: Localized = w("A whole number above 0.", "Un número entero mayor que 0.");
pub const badUnits: Localized = w("A number above 0.", "Un número mayor que 0.");
pub const badOrder: Localized = w("The upper limit must be above the lower one.", "El límite superior debe ser mayor que el inferior.");
pub const badNoSpec: Localized = w("Pre-Control needs the specification.", "El precontrol necesita la especificación.");
pub const badTarget: Localized =
    w("With one limit only, the target must lie on its good side.", "Con un solo límite, el objetivo debe quedar de su lado bueno.");
pub const badShare: Localized = w("A number above 0 and below 1.", "Un número mayor que 0 y menor que 1.");
pub const badRate: Localized = w("A number above 0.", "Un número mayor que 0.");
pub const badSigma: Localized = w("A number above 0.", "Un número mayor que 0.");
pub const badPoints: Localized = w("A whole number from 2 to 1000.", "Un número entero de 2 a 1000.");
pub const badFieldNames: Localized = w("Give each line a name of its own.", "Da a cada línea un nombre distinto.");
pub const badFieldCount: Localized = w("No more than 6.", "No más de 6.");
pub const badColumn: Localized = w("Choose a column of numbers.", "Elige una columna de números.");
pub const badBaseline: Localized = w(
    "No limits can be worked out from that column: it needs two points or more that are not all the same.",
    "No se pueden calcular límites con esa columna: necesita dos puntos o más que no sean todos iguales.",
);
pub const engineFailed: Localized = w("The chart could not be worked out: {why}", "La gráfica no se pudo calcular: {why}");

pub const usualCauses: Localized = w(
    "Tool worn or broken\nSetting changed\nNew material or lot\nMeasuring mistake\nChange of shift or operator\nCause not found",
    "Herramienta gastada o rota\nAjuste cambiado\nMaterial o lote nuevo\nError al medir\nCambio de turno o de operador\nCausa no encontrada",
);
pub const usualActions: Localized = w(
    "Adjusted the machine\nChanged the tool\nSet parts apart\nMeasured again\nStopped and called for help\nNothing to do",
    "Se ajustó la máquina\nSe cambió la herramienta\nSe separaron piezas\nSe midió otra vez\nSe paró y se pidió ayuda\nNada que hacer",
);

/// The columns a station makes.
pub const columnTime: Localized = w("Time", "Hora");
pub const columnSize: Localized = w("Inspected", "Inspeccionados");
pub const columnCause: Localized = w("Found", "Encontrado");
pub const columnAction: Localized = w("Done", "Hecho");

// ---- The entry screen -------------------------------------------------------------------------

pub const enterReading: Localized = w("Reading", "Lectura");
pub const enterDefectives: Localized = w("Defective parts", "Piezas defectuosas");
pub const enterDefects: Localized = w("Defects", "Defectos");
pub const enterInspected: Localized = w("Inspected", "Inspeccionados");
pub const enterHint: Localized =
    w("Tap, type, or send it from a gauge, then Enter.", "Toca, escribe o envíala desde un instrumento, y luego Enter.");
pub const enterButton: Localized = w("Enter", "Registrar");
pub const keypad: Localized = w("Keypad", "Teclado");
pub const keyDelete: Localized = w("Delete the last digit", "Borrar el último dígito");
pub const keySign: Localized = w("Change the sign", "Cambiar el signo");
pub const keyMark: Localized = w("Decimal mark", "Signo decimal");
pub const keyPlus: Localized = w("One more", "Uno más");
pub const keyMinus: Localized = w("One fewer", "Uno menos");
pub const undoLast: Localized = w("Undo last reading", "Deshacer la última lectura");
pub const undone: Localized = w("Removed: {value}. Enter it again.", "Se quitó {value}. Regístrala de nuevo.");
pub const written: Localized = w("Written: {value}.", "Registrado: {value}.");
pub const writtenMany: Localized = w("{n} readings written.", "{n} lecturas registradas.");
pub const lastValue: Localized = w("Last", "Última");
pub const pickOne: Localized = w("Choose…", "Elige…");

pub const notANumber: Localized = w("“{text}” is not a number. Nothing was written.", "“{text}” no es un número. No se registró nada.");
pub const notACount: Localized =
    w("A count is a whole number, 0 or more. Nothing was written.", "Un conteo es un número entero, 0 o más. No se registró nada.");
pub const noneTyped: Localized =
    w("Nothing was typed. Press 0 and Enter if there were none.", "No se escribió nada. Pulsa 0 y Registrar si no hubo ninguno.");
pub const moreThanInspected: Localized = w(
    "{value} is more than the number inspected. Nothing was written.",
    "{value} es más que el número inspeccionado. No se registró nada.",
);
pub const badInspectedNow: Localized =
    w("Give the number inspected, above 0. Nothing was written.", "Da el número inspeccionado, mayor que 0. No se registró nada.");

pub const doubtTitle: Localized = w("Is {value} right?", "¿Es correcto {value}?");
pub const doubtWhy: Localized = w("It is far from anything this station expects.", "Está muy lejos de lo que esta estación espera.");
pub const doubtHeld: Localized = w("Answer first. Waiting behind it: {n}.", "Responde primero. En espera: {n}.");
pub const doubtLater: Localized =
    w("{value} is kept. Say first whether {held} is right.", "Se guarda {value}. Di primero si {held} es correcto.");
pub const doubtLaterMany: Localized =
    w("{n} readings are kept. Say first whether {held} is right.", "Se guardan {n} lecturas. Di primero si {held} es correcto.");
pub const doubtLeaving: Localized = w(
    "Before you leave, say whether {held} is right: it is not in the worksheet yet.",
    "Antes de salir, di si {held} es correcto: aún no está en la hoja.",
);
pub const doubtYes: Localized = w("Yes, write {value}", "Sí, registrar {value}");
pub const doubtInstead: Localized = w("It was {value}", "Era {value}");
pub const doubtNo: Localized = w("No, leave it out", "No, no registrarla");
pub const leftOut: Localized = w("{value} was left out.", "{value} no se registró.");

pub const alarmTitle: Localized = w("ALARM", "ALARMA");
pub const alarmOf: Localized = w("{k} of {n}", "{k} de {n}");
pub const alarmSpec: Localized = w("Specification", "Especificación");
pub const alarmChart: Localized = w("Chart", "Gráfica");
pub const alarmAnswer: Localized = w("Write what was found and done", "Anotar lo encontrado y lo hecho");
pub const alarmFound: Localized = w("What was found?", "¿Qué se encontró?");
pub const alarmDone: Localized = w("What was done?", "¿Qué se hizo?");
pub const alarmOther: Localized = w("In your own words", "Con tus palabras");
pub const alarmSave: Localized = w("Save the answer", "Guardar la respuesta");
pub const alarmNeeds: Localized = w("Say what was found or what was done.", "Di qué se encontró o qué se hizo.");
pub const alarmSaved: Localized = w("The answer is beside the reading.", "La respuesta quedó junto a la lectura.");

pub const soundOn: Localized = w("Alarm sound: on", "Sonido de alarma: sí");
pub const soundOff: Localized = w("Alarm sound: off", "Sonido de alarma: no");
pub const sendChart: Localized = w("Send the chart to Output", "Enviar la gráfica a Resultados");
pub const chartSent: Localized = w("The chart is in the Output pane.", "La gráfica está en el panel de resultados.");
pub const changeSetup: Localized = w("Setup…", "Configuración…");
pub const exit: Localized = w("Exit", "Salir");
pub const columnsGone: Localized = w(
    "The station cannot write: {names} is no longer in the worksheet as it was. Open the setup, or exit and undo.",
    "La estación no puede registrar: {names} ya no está en la hoja como estaba. Abre la configuración, o sal y deshaz.",
);
pub const working: Localized = w("Working out the chart…", "Calculando la gráfica…");
pub const stationLost: Localized = w(
    "The plant-floor station in “{name}” could not be read: it may come from a newer StatLab. Saving this project will leave it out.",
    "No se pudo leer la estación de captura en planta de “{name}”: puede venir de un StatLab más nuevo. Si guardas este proyecto, quedará fuera.",
);
