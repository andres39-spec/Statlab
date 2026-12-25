//! The words of Help › Simulators (P10): the panel's, the pictures' and the debriefs' in plain words
//! and in detail.
#![allow(non_upper_case_globals)]

macro_rules! words {
    ($($name:ident: $en:expr, $es:expr;)*) => {
        $(pub const $name: crate::i18n::Localized = crate::i18n::Localized { en: $en, es: $es };)*
        /// Every text, by its key.
        pub const WORDS: &[(&str, crate::i18n::Localized)] = &[$((stringify!($name), $name)),*];
    };
}

words! {
    // ---- The panel ----
    simTitle: "Simulators", "Simuladores";
    simClose: "Close the simulators", "Cerrar los simuladores";
    simIntro: "Three processes to practice on. Each one hides something, writes real readings into your worksheet, and tells you the truth at the end.",
        "Tres procesos para practicar. Cada uno esconde algo, escribe lecturas reales en tu hoja de trabajo y al final te dice la verdad.";
    simWhich: "Simulator", "Simulador";
    simLine: "Machining line", "Línea de maquinado";
    simGage: "Gauge", "Instrumento de medición";
    simCatapult: "Catapult", "Catapulta";
    simLineWhat: "A lathe turns a shaft a minute for two shifts. Take samples, chart them, and decide when to stop and look for what changed.",
        "Un torno hace un eje por minuto durante dos turnos. Toma muestras, grafícalas y decide cuándo parar a buscar qué cambió.";
    simGageWhat: "Pins, people and an instrument. Measure, run a gage study, and find out whether you can trust the readings.",
        "Pernos, personas y un instrumento. Mide, haz un estudio del sistema de medición y averigua si puedes confiar en las lecturas.";
    simCatapultWhat: "Six settings and a ball. Shoot a designed experiment, find what moves the ball, and land it on the target.",
        "Seis ajustes y una pelota. Dispara un experimento diseñado, encuentra qué mueve la pelota y hazla caer en el blanco.";
    simSeed: "Process number (seed)", "Número de proceso (semilla)";
    simSeedHint: "The same number gives everyone the same process: share it with a class. A whole number from 1 to 4,294,967,295.",
        "El mismo número da a todos el mismo proceso: compártelo con un grupo. Un número entero de 1 a 4,294,967,295.";
    simSeedWrong: "The process number must be a whole number from 1 to 4,294,967,295.", "El número de proceso debe ser un número entero de 1 a 4,294,967,295.";
    simNewSeed: "Another number", "Otro número";
    simStart: "Start", "Empezar";
    simStartOver: "New run", "Otra corrida";
    simReveal: "End and show the truth", "Terminar y mostrar la verdad";
    simTryTitle: "What to try", "Qué probar";
    simTruth: "What really happened", "Lo que pasó de verdad";
    simPlain: "In plain words", "En palabras sencillas";
    simDetails: "The details", "Los detalles";
    simLesson: "Read the guided exercise", "Leer el ejercicio guiado";
    simWrote: "The readings are in the columns {names} of your worksheet.", "Las lecturas están en las columnas {names} de tu hoja de trabajo.";
    simLog: "Simulator with process number {seed}: {what}. The readings are in {names}.",
        "Simulador con el número de proceso {seed}: {what}. Las lecturas están en {names}.";
    simChart: "Picture", "Imagen";

    // ---- The machining line ----
    lineLevel: "Level", "Nivel";
    lineEasy: "Easy: one large change", "Fácil: un cambio grande";
    lineMedium: "Medium: one or two changes", "Medio: uno o dos cambios";
    lineHard: "Hard: small changes, or none", "Difícil: cambios pequeños, o ninguno";
    lineSize: "Shafts in each sample", "Ejes en cada muestra";
    lineEvery: "One sample every (shafts)", "Una muestra cada (ejes)";
    linePlanWrong: "Choose from 1 to 10 shafts in each sample.", "Elige de 1 a 10 ejes en cada muestra.";
    lineSpec: "The drawing asks for 20.000 mm, and takes anything from {lower} to {upper} mm.",
        "El plano pide 20.000 mm y acepta desde {lower} hasta {upper} mm.";
    lineNext: "Next sample", "Siguiente muestra";
    lineNextFive: "Next 5 samples", "Siguientes 5 muestras";
    lineStop: "Stop and look for a cause", "Parar y buscar una causa";
    lineAdjust: "Move the setting by (mm)", "Mover el ajuste (mm)";
    lineAdjustDo: "Move it", "Mover";
    lineAdjustWrong: "Type a number of millimeters, from 0.001 to 1, with a minus sign to turn smaller shafts.",
        "Escribe un número de milímetros, de 0.001 a 1, con signo menos para hacer ejes más pequeños.";
    lineCorrect: "Correct the setting after every sample by all it was off", "Corregir el ajuste después de cada muestra por todo lo que se desvió";
    lineCorrectHint: "Many people do this to help. Try it, and compare the scatter at the end.",
        "Mucha gente lo hace para ayudar. Pruébalo y compara la dispersión al final.";
    lineClock: "It is {time}. Shaft {now} of {of}; the setting is moved by {offset} mm.",
        "Son las {time}. Eje {now} de {of}; el ajuste está movido {offset} mm.";
    lineSampled: "Sample {n}: average {mean} mm.", "Muestra {n}: promedio {mean} mm.";
    lineSampledLast: "Samples up to {n}: the last average is {mean} mm.", "Muestras hasta la {n}: el último promedio es {mean} mm.";
    lineMoved: "The setting is now moved by {offset} mm.", "El ajuste ahora está movido {offset} mm.";
    lineCorrecting: "From now on the setting is corrected after every sample.", "Desde ahora el ajuste se corrige después de cada muestra.";
    lineNotCorrecting: "The setting is no longer corrected after every sample.", "El ajuste ya no se corrige después de cada muestra.";
    lineFoundNothing: "You check the lathe, the insert, the steel and the setting for 15 minutes and find nothing wrong.",
        "Revisas 15 minutos el torno, el inserto, el acero y el ajuste, y no encuentras nada mal.";
    lineFoundOffset: "You find nothing wrong but your own moves of the setting ({offset} mm), and take them out.",
        "No encuentras nada mal salvo tus propios movimientos del ajuste ({offset} mm), y los quitas.";
    lineFound: "You found it: {what}. It is put right, and the lathe is set back on the target. It took 15 minutes.",
        "Lo encontraste: {what}. Queda corregido y el torno vuelve a ajustarse al valor objetivo. Tomó 15 minutos.";
    lineFoundSetup: "the lathe had been set wrong from the start", "el torno estaba mal ajustado desde el principio";
    lineFoundWear: "the insert was worn, since its coolant hose had come loose", "el inserto estaba gastado, porque se había soltado su manguera de refrigerante";
    lineFoundChip: "the insert's edge was chipped", "el filo del inserto estaba despostillado";
    lineFoundShift: "the second shift had set the lathe its own way", "el segundo turno había ajustado el torno a su manera";
    lineFoundLot: "a harder lot of steel had come in", "había entrado un lote de acero más duro";
    lineAnd: "and", "y";
    lineOver: "The second shift is over.", "Terminó el segundo turno.";
    lineSample: "Sample", "Muestra";
    linePart: "Shaft", "Eje";
    lineDiameter: "Diameter", "Diámetro";
    linePictureTitle: "The lathe: the last sample against the drawing's limits", "El torno: la última muestra contra los límites del plano";
    linePictureNone: "The lathe, with no sample measured yet.", "El torno, sin ninguna muestra medida todavía.";
    linePictureLabel: "The last sample's average, {mean} mm, drawn between the drawing's limits of {lower} and {upper} mm.",
        "El promedio de la última muestra, {mean} mm, dibujado entre los límites del plano de {lower} y {upper} mm.";
    lineChartTitle: "Every shaft you measured", "Cada eje que mediste";
    lineChartTruth: "Every shaft you measured, and where the lathe really ran", "Cada eje que mediste y por dónde corrió de verdad el torno";
    lineChartLabel: "{n} shafts measured, from {low} to {high} mm, against limits of {lower} and {upper} mm.",
        "{n} ejes medidos, de {low} a {high} mm, contra límites de {lower} y {upper} mm.";
    lineChartNone: "No shafts measured yet.", "Todavía no hay ejes medidos.";
    lineChartX: "Shaft", "Eje";
    lineChartY: "Diameter (mm)", "Diámetro (mm)";
    lineMarkStop: "stop", "paro";
    lineMarkSetup: "wrong setup", "mal ajuste";
    lineMarkWear: "wear begins", "empieza el desgaste";
    lineMarkChip: "chipped insert", "inserto despostillado";
    lineMarkShift: "second shift", "segundo turno";
    lineMarkLot: "harder steel", "acero más duro";

    lineGuide1: "Take 10 samples of 5 and draw an Xbar-R chart of Diameter, with Sample as the subgroups and 20 as the known mean. Leave the chart in the output: it draws itself again after every sample.",
        "Toma 10 muestras de 5 y haz una gráfica Xbarra-R de Diámetro, con Muestra como subgrupos y 20 como media conocida. Deja la gráfica en la salida: se vuelve a dibujar después de cada muestra.";
    lineGuide2: "Keep sampling. While every point stays between the two limits, leave the lathe alone.",
        "Sigue tomando muestras. Mientras todos los puntos queden entre los dos límites, deja el torno en paz.";
    lineGuide3: "When a point crosses a limit, or a long run stays on one side, stop and look for a cause.",
        "Cuando un punto cruce un límite, o muchos seguidos queden de un mismo lado, para y busca una causa.";
    lineGuide4: "At the end, see the truth. Then run the same number again, correcting the setting after every sample, and compare the bad shafts.",
        "Al final, mira la verdad. Luego repite el mismo número corrigiendo el ajuste después de cada muestra y compara los ejes malos.";

    linePlainMade: "You turned {made} shafts, {bad}. A bad shaft is one outside the drawing's limits.",
        "Hiciste {made} ejes, {bad}. Un eje malo es uno fuera de los límites del plano.";
    linePlainBetter: "Had nobody touched the lathe, there would have been {alone}: your stops and moves saved {saved}.",
        "Si nadie hubiera tocado el torno, habría habido {alone}: tus paros y movimientos salvaron {saved}.";
    linePlainWorse: "Had nobody touched the lathe, there would have been {alone}: what you did cost {saved} more.",
        "Si nadie hubiera tocado el torno, habría habido {alone}: lo que hiciste costó {saved} más.";
    linePlainWorseNone: "Had nobody touched the lathe, there would have been no bad shafts: what you did cost {saved}.",
        "Si nadie hubiera tocado el torno, no habría habido ningún eje malo: lo que hiciste costó {saved}.";
    linePlainSame: "Had nobody touched the lathe, there would have been just as many.",
        "Si nadie hubiera tocado el torno, habría habido los mismos.";
    linePlainQuiet: "Nothing special happened in this run. The lathe only had its ordinary scatter, so any odd point you saw was luck, and the best move was to leave it alone.",
        "En esta corrida no pasó nada especial. El torno solo tuvo su dispersión de siempre, así que cualquier punto raro fue azar, y lo mejor era dejarlo en paz.";
    linePlainSetup: "The lathe was set wrong from the first shaft: every shaft came out {size} mm too {way}. A chart that takes its middle from these shafts moves with them and hides it, so give it the target as its known mean.",
        "El torno estaba mal ajustado desde el primer eje: todos salieron {size} mm más {way} de lo debido. Una gráfica que toma su centro de estos mismos ejes se mueve con ellos y lo esconde, así que dale el valor objetivo como media conocida.";
    linePlainWear: "From shaft {start} on the insert was wearing out, so every hundred shafts came out {size} mm larger than the hundred before.",
        "Desde el eje {start} el inserto se fue gastando, así que cada cien ejes salieron {size} mm más grandes que los cien anteriores.";
    linePlainChip: "At shaft {start} the insert chipped, and from there on the shafts came out {size} mm larger.",
        "En el eje {start} se despostilló el inserto, y desde ahí los ejes salieron {size} mm más grandes.";
    linePlainShift: "The second shift, from shaft {start} on, set the lathe its own way, and the shafts came out {size} mm {way}.",
        "El segundo turno, desde el eje {start}, ajustó el torno a su manera, y los ejes salieron {size} mm más {way}.";
    linePlainLot: "At shaft {start} a harder lot of steel came in. The average did not move, but the shafts scattered {size} times as much as before.",
        "En el eje {start} entró un lote de acero más duro. El promedio no se movió, pero los ejes se dispersaron {size} veces más que antes.";
    lineLarge: "large", "grandes";
    lineSmall: "small", "pequeños";
    lineLarger: "larger", "grandes";
    lineSmaller: "smaller", "pequeños";
    linePlainFound: "You stopped after {parts} of those shafts, {bad}.",
        "Paraste después de {parts} de esos ejes, {bad}.";
    linePlainMissed: "You never stopped for it, so {parts} shafts were turned that way, {bad}.",
        "Nunca paraste por eso, así que se hicieron {parts} ejes así, {bad}.";
    lineBadNone: "none of them bad", "ninguno malo";
    lineBadOne: "1 of them bad", "1 de ellos malo";
    lineBadMany: "{n} of them bad", "{n} de ellos malos";
    lineShaftsNone: "no bad shafts", "ningún eje malo";
    lineShaftsOne: "1 bad shaft", "1 eje malo";
    lineShaftsMany: "{n} bad shafts", "{n} ejes malos";
    linePlainAhead: "You ended the run before that.", "Terminaste la corrida antes de eso.";
    linePlainFalseOne: "Once you stopped and there was nothing to find: 15 minutes without shafts. Even a steady process gives an odd point now and then.",
        "Una vez paraste y no había nada que encontrar: 15 minutos sin ejes. Hasta un proceso estable da un punto raro de vez en cuando.";
    linePlainFalse: "You stopped {n} times with nothing to find, 15 minutes without shafts each time. Wait for a point outside the limits before you stop.",
        "Paraste {n} veces sin nada que encontrar, 15 minutos sin ejes cada vez. Espera un punto fuera de los límites antes de parar.";
    linePlainChased: "You moved the setting {n} times, and the shafts ended up scattered {times} times as much as if you had not. Each sample is off a little by luck, and chasing that luck adds it to the next shafts.",
        "Moviste el ajuste {n} veces, y los ejes terminaron {times} veces más dispersos que si no lo hubieras hecho. Cada muestra se desvía un poco por azar, y perseguir ese azar se lo suma a los ejes siguientes.";
    linePlainHelped: "You moved the setting {n} times. Here it hid part of the trouble, but the cause was still there: only a stop takes it away.",
        "Moviste el ajuste {n} veces. Aquí eso tapó parte del problema, pero la causa seguía ahí: solo un paro la quita.";
    linePlainNextMissed: "Next time, take the limits from the first two hours and stop as soon as a point crosses one of them. Larger samples notice small changes sooner.",
        "La próxima vez, toma los límites de las primeras dos horas y para en cuanto un punto cruce uno de ellos. Las muestras más grandes notan antes los cambios pequeños.";
    linePlainNextGood: "Now try a harder level, or smaller samples, and see how much longer the same kind of change takes to show.",
        "Ahora prueba un nivel más difícil, o muestras más pequeñas, y mira cuánto más tarda en notarse el mismo tipo de cambio.";
    linePlainNextHard: "Now try another process number, or smaller samples, and see how much longer the same kind of change takes to show.",
        "Ahora prueba otro número de proceso, o muestras más pequeñas, y mira cuánto más tarda en notarse el mismo tipo de cambio.";
    linePlainNextLeave: "Run the same number again and touch nothing, then compare the two spreads.",
        "Corre otra vez el mismo número sin tocar nada y compara las dos dispersiones.";
    lineDetailsModel: "Model: x(i) = 20 + offset + Σ causes + σ·z(i), rounded to a micrometer, with σ = {sigma} mm for this process number. Left alone and centered, Cp = 0.050/(6σ) = {cp}.",
        "Modelo: x(i) = 20 + ajuste + Σ causas + σ·z(i), redondeado a un micrómetro, con σ = {sigma} mm para este número de proceso. Solo y centrado, Cp = 0.050/(6σ) = {cp}.";
    lineDetailsSpread: "Standard deviation of every shaft turned: {spread} mm, against {alone} mm for the same shafts without your stops and moves.",
        "Desviación estándar de todos los ejes hechos: {spread} mm, contra {alone} mm de los mismos ejes sin tus paros y movimientos.";
    lineDetailsShift: "{cause}: {delta}σ. An Xbar chart of n = {n} with 3-sigma limits signals it on any one sample with probability Φ(−3 + δ√n) + Φ(−3 − δ√n) = {power}, so after {arl} samples on average.",
        "{cause}: {delta}σ. Una gráfica Xbarra con n = {n} y límites a 3 sigmas la detecta en una muestra cualquiera con probabilidad Φ(−3 + δ√n) + Φ(−3 − δ√n) = {power}, es decir, tras {arl} muestras en promedio.";
    lineDetailsWear: "{cause}: {delta}σ every 100 shafts, a trend rather than a step.", "{cause}: {delta}σ cada 100 ejes, una tendencia y no un salto.";
    lineDetailsLot: "{cause}: σ multiplied by {delta}, which the R or S chart shows and the Xbar chart mostly does not.",
        "{cause}: σ multiplicada por {delta}, algo que muestra la gráfica R o S y casi no la Xbarra.";

    // ---- The gauge ----
    gageInstrument: "Instrument", "Instrumento";
    gageGood: "A good one", "Uno bueno";
    gageAverage: "An ordinary one", "Uno común";
    gagePoor: "A poor one", "Uno malo";
    gageUnknown: "Let the number decide", "Que decida el número";
    gageStudy: "What to measure", "Qué medir";
    gageCrossed: "A gage R&R study: everyone reads every pin", "Un estudio R&R: todos leen todos los pernos";
    gageMasters: "Master pins: one person reads five known sizes ten times", "Pernos patrón: una persona lee diez veces cinco tamaños conocidos";
    gageParts: "Pins", "Pernos";
    gageOperators: "People", "Personas";
    gageTrials: "Times each", "Veces cada uno";
    gageShuffled: "Hand the pins over in random order", "Entregar los pernos en orden aleatorio";
    gageShuffledHint: "Otherwise people remember what they read before.", "Si no, las personas recuerdan lo que leyeron antes.";
    gageWrong: "Choose from 2 to 20 pins, 1 to 5 people and 2 to 5 times each.", "Elige de 2 a 20 pernos, de 1 a 5 personas y de 2 a 5 veces cada uno.";
    gageSpec: "The pins are for a size of 25.000 mm, and the drawing takes anything from 24.940 to 25.060 mm.",
        "Los pernos son de 25.000 mm, y el plano acepta desde 24.940 hasta 25.060 mm.";
    gageMeasure: "Measure", "Medir";
    gageMeasured: "{n} readings taken.", "{n} lecturas tomadas.";
    gageWorking: "Working out what your study says…", "Calculando qué dice tu estudio…";
    gagePin: "Pin", "Perno";
    gagePerson: "Person", "Persona";
    gageTrial: "Trial", "Vez";
    gageReading: "Reading", "Lectura";
    gageMaster: "Master size", "Tamaño patrón";
    gagePictureLabel: "The instrument on a pin, showing {value} mm.", "El instrumento sobre un perno, mostrando {value} mm.";
    gagePictureNone: "The instrument, with nothing measured yet.", "El instrumento, sin nada medido todavía.";
    gageChartTitle: "How far each reading was from the pin's true size", "Qué tan lejos quedó cada lectura del tamaño verdadero del perno";
    gageChartX: "True size (mm)", "Tamaño verdadero (mm)";
    gageChartY: "Reading less true size (mm)", "Lectura menos tamaño verdadero (mm)";
    gageChartLabel: "Errors of {n} readings, from {low} to {high} mm, against the pins' true sizes.",
        "Errores de {n} lecturas, de {low} a {high} mm, contra el tamaño verdadero de los pernos.";

    gageGuide1: "Measure 10 pins with 3 people, 3 times each, in random order.", "Mide 10 pernos con 3 personas, 3 veces cada uno, en orden aleatorio.";
    gageGuide2: "Run the crossed gage R&R on Reading, with Pin as the parts and Person as the operators, and the limits 24.94 and 25.06.",
        "Haz el estudio R&R cruzado de Lectura, con Perno como piezas y Persona como operadores, y los límites 24.94 y 25.06.";
    gageGuide3: "Decide: would you use this gauge? Is the trouble in the instrument or in how people use it? Then see the truth.",
        "Decide: ¿usarías este instrumento? ¿El problema está en el instrumento o en cómo lo usan las personas? Luego mira la verdad.";
    gageGuide4: "Now read the master pins with the same number and run Gage linearity and bias: it finds what the first study cannot.",
        "Ahora lee los pernos patrón con el mismo número y haz Linealidad y sesgo: encuentra lo que el primer estudio no puede.";

    gagePlainStudy: "Your study says the gauge's own scatter is {study} percent as large as all the scatter in the readings. The truth for these pins and people is {truth} percent.",
        "Tu estudio dice que la dispersión propia del instrumento es {study} por ciento de toda la dispersión de las lecturas. La verdad para estos pernos y personas es {truth} por ciento.";
    gagePlainTruth: "For these pins and people, the gauge's own scatter is {truth} percent as large as all the scatter in the readings.",
        "Para estos pernos y personas, la dispersión propia del instrumento es {truth} por ciento de toda la dispersión de las lecturas.";
    gagePlainGood: "That is a good gauge: below 10 percent, it tells one pin from another with ease.",
        "Es un buen instrumento: por debajo de 10 por ciento distingue sin problema un perno de otro.";
    gagePlainFair: "That is a gauge for some jobs: between 10 and 30 percent, it depends on what a wrong reading costs.",
        "Es un instrumento para algunos trabajos: entre 10 y 30 por ciento, depende de lo que cueste una lectura equivocada.";
    gagePlainPoor: "That is a poor gauge: above 30 percent, much of the difference you read between two pins is the measuring, not the pins.",
        "Es un mal instrumento: por encima de 30 por ciento, gran parte de la diferencia que lees entre dos pernos es la medición, no los pernos.";
    gagePlainRepeat: "Most of its scatter comes from the instrument: the same person reading the same pin again gets another number. Training will not fix that; repairing or replacing it will.",
        "La mayor parte de su dispersión viene del instrumento: la misma persona lee otra vez el mismo perno y obtiene otro número. La capacitación no lo arregla; repararlo o cambiarlo, sí.";
    gagePlainPeople: "Most of its scatter comes from the people: they hold it differently. {name} reads {size} mm {way} than the others on average. Agree on one way to measure before you buy anything.",
        "La mayor parte de su dispersión viene de las personas: lo sostienen distinto. {name} lee en promedio {size} mm más {way} que los demás. Acuerden una sola forma de medir antes de comprar algo.";
    gageHigher: "higher", "alto";
    gageLower: "lower", "bajo";
    gagePlainMemory: "You handed the pins over in the same order every time, so people remembered their first reading and repeated it. That made the gauge look steadier than it is. Shuffle the pins next time.",
        "Entregaste los pernos en el mismo orden cada vez, así que las personas recordaron su primera lectura y la repitieron. Eso hizo ver al instrumento más estable de lo que es. La próxima vez, revuelve los pernos.";
    gagePlainBias: "What this study cannot show: the gauge reads about {size} mm too {way} for everybody. Comparing repeats and people never reveals that. Only a pin of known size does, so read the master pins next.",
        "Lo que este estudio no puede mostrar: el instrumento lee unos {size} mm de {way} a todos. Comparar repeticiones y personas nunca lo revela. Solo lo hace un perno de tamaño conocido, así que ahora lee los pernos patrón.";
    gageHigh: "high", "más";
    gageLow: "low", "menos";
    gagePlainMasters: "{name} read five pins of known size ten times each. In those hands the gauge reads {low} mm off on the smallest pin, {middle} mm on the middle one and {high} mm on the largest; a minus sign means it reads low.",
        "{name} leyó diez veces cada uno de cinco pernos de tamaño conocido. En esas manos el instrumento se desvía {low} mm en el perno más pequeño, {middle} mm en el del medio y {high} mm en el más grande; un signo menos significa que lee de menos.";
    gagePlainMastersStudy: "Your readings put the average error at {study} mm, and the truth is {truth} mm.",
        "Tus lecturas ponen el error promedio en {study} mm, y la verdad es {truth} mm.";
    gagePlainFlat: "The error is nearly the same all along the range, so setting the zero again on a master pin puts it right.",
        "El error es casi el mismo en todo el rango, así que basta con volver a poner el cero con un perno patrón.";
    gagePlainSloped: "The error changes along the range, so setting the zero again puts right one size and not the others: the gauge needs calibrating.",
        "El error cambia a lo largo del rango, así que volver a poner el cero corrige un tamaño y no los demás: el instrumento necesita calibración.";
    gageDetailsModel: "Model: y = x + b + λ(x − 25) + o(j) + σ·f(j)·z, rounded to {step} mm, with b = {bias} mm, λ = {slope} and σ = {sigma} mm.",
        "Modelo: y = x + b + λ(x − 25) + o(j) + σ·f(j)·z, redondeado a {step} mm, con b = {bias} mm, λ = {slope} y σ = {sigma} mm.";
    gageDetailsPeople: "Habits, o(j) in mm and f(j): {list}.", "Hábitos, o(j) en mm y f(j): {list}.";
    gageDetailsTruth: "True standard deviations, with the study's in brackets: repeatability {repeat}, reproducibility {people}, total gage R&R {gauge}, part to part {part} mm. %Study Var {share}, %Tolerance {tolerance}, {categories} distinct categories. No interaction is built in: a study that finds one found chance.",
        "Desviaciones estándar verdaderas, con las del estudio entre corchetes: repetibilidad {repeat}, reproducibilidad {people}, R&R total {gauge}, pieza a pieza {part} mm. %Var. del estudio {share}, %Tolerancia {tolerance}, {categories} categorías distintas. El modelo no tiene interacción: un estudio que encuentra una encontró azar.";
    gageDetailsSpread: "With {people} operators the reproducibility rests on {df} degrees of freedom, so a study's value can be far from the truth; repeat the exercise with other numbers to see how much it moves.",
        "Con {people} operadores la reproducibilidad descansa en {df} grados de libertad, así que el valor de un estudio puede quedar lejos de la verdad; repite el ejercicio con otros números para ver cuánto se mueve.";
    gageDetailsMasters: "The bias regressed on the reference: slope {slope} in your study against λ = {truth}; its average bias {study} mm against b + λ·mean(x − 25) + o(1) = {bias} mm.",
        "El sesgo contra la referencia: pendiente {slope} en tu estudio contra λ = {truth}; su sesgo promedio {study} mm contra b + λ·media(x − 25) + o(1) = {bias} mm.";

    // ---- The catapult ----
    catPull: "Pull angle", "Ángulo de tiro";
    catStop: "Stop angle", "Ángulo de tope";
    catHook: "Hook height", "Altura del gancho";
    catTension: "Band tension", "Tensión de la banda";
    catCup: "Cup position", "Posición de la copa";
    catBall: "Ball", "Pelota";
    catFoam: "Foam", "Espuma";
    catRubber: "Rubber", "Goma";
    catThePull: "the pull angle", "el ángulo de tiro";
    catTheStop: "the stop angle", "el ángulo de tope";
    catTheHook: "the hook height", "la altura del gancho";
    catTheTension: "the band tension", "la tensión de la banda";
    catTheCup: "the cup position", "la posición de la copa";
    catTheBall: "the ball", "la pelota";
    catUnitDegrees: "degrees", "grados";
    catUnitCentimeters: "cm", "cm";
    catUnitNewtons: "newtons", "newtons";
    catRange: "from {low} to {high}", "de {low} a {high}";
    catSettings: "Settings", "Ajustes";
    catShoot: "Shoot once", "Disparar una vez";
    catAim: "Shoot 5 at the target", "Disparar 5 al blanco";
    catShot: "Shot {n}: {distance} cm.", "Tiro {n}: {distance} cm.";
    catShots: "Shots {from} to {to}: {distances} cm.", "Tiros {from} a {to}: {distances} cm.";
    catWrong: "{name} takes a number {range}.", "{name} lleva un número {range}.";
    catFull: "The catapult takes 200 shots in a session. Start another one.", "La catapulta hace 200 tiros por sesión. Empieza otra.";
    catTarget: "The target is at {target} cm; within 10 cm counts as a hit.", "El blanco está a {target} cm; a no más de 10 cm cuenta como acierto.";
    catCount: "{n} shots taken.", "{n} tiros hechos.";
    catDesign: "Shoot a design", "Disparar un diseño";
    catDesignHint: "Choose the column that holds each setting. A setting without a column stays as it is above. The design's rows are shot from top to bottom.",
        "Elige la columna que tiene cada ajuste. Un ajuste sin columna queda como está arriba. Los renglones del diseño se disparan de arriba abajo.";
    catHeld: "(as set above)", "(como está arriba)";
    catDesignNext: "Shoot the next run", "Disparar la siguiente corrida";
    catDesignAll: "Shoot every run left", "Disparar todas las corridas que faltan";
    catDesignLeft: "{left} of {runs} runs left to shoot.", "Faltan {left} de {runs} corridas por disparar.";
    catDesignDone: "All {runs} runs are shot: their distances are in the column {name}.", "Las {runs} corridas ya se dispararon: sus distancias están en la columna {name}.";
    catDesignEmpty: "Choose at least one column with the settings of your runs.", "Elige al menos una columna con los ajustes de tus corridas.";
    catDesignCell: "Row {row} of {name}: it needs a number {range}.", "Renglón {row} de {name}: necesita un número {range}.";
    catDesignBall: "Row {row} of {name}: the ball is Foam or Rubber.", "Renglón {row} de {name}: la pelota es Espuma o Goma.";
    catDesignLong: "The design has {runs} runs, more than the shots left in this session.", "El diseño tiene {runs} corridas, más que los tiros que quedan en esta sesión.";
    catShotColumn: "Shot", "Tiro";
    catDistance: "Distance", "Distancia";
    catPictureLabel: "The catapult set at a stop angle of {stop} degrees, with the target at {target} cm.",
        "La catapulta con el tope a {stop} grados y el blanco a {target} cm.";
    catPictureShot: "The last shot landed at {distance} cm; the target is at {target} cm.", "El último tiro cayó a {distance} cm; el blanco está a {target} cm.";
    catPictureX: "Distance (cm)", "Distancia (cm)";

    catGuide1: "Create a 2-level factorial design of three or four settings, named as here, with their low and high ends as levels, two or three center points, and the runs in random order.",
        "Crea un diseño factorial de 2 niveles con tres o cuatro ajustes, con los nombres de aquí, sus extremos bajo y alto como niveles, dos o tres puntos centrales y las corridas en orden aleatorio.";
    catGuide2: "Shoot the design: choose the column of each setting and shoot every run.", "Dispara el diseño: elige la columna de cada ajuste y dispara todas las corridas.";
    catGuide3: "Analyze it. Which settings matter, which work together, and do the center points say the response bends?",
        "Analízalo. ¿Qué ajustes importan, cuáles trabajan juntos, y dicen los puntos centrales que la respuesta se curva?";
    catGuide4: "Find settings that should land on the target, with the equation or the response optimizer, and shoot 5 at it. Then see the truth.",
        "Encuentra ajustes que deberían caer en el blanco, con la ecuación o el optimizador de respuestas, y dispara 5. Luego mira la verdad.";

    catPlainNone: "You have not aimed at the target yet, {target} cm away. Here is how this catapult works, so you can.",
        "Todavía no le has tirado al blanco, que está a {target} cm. Así funciona esta catapulta, para que puedas.";
    catPlainAimed: "Your last {n} shots at the target landed at {mean} cm on average, and the target was at {target} cm: {hits}. A hit lands within 10 cm.",
        "Tus últimos {n} tiros al blanco cayeron a {mean} cm en promedio, y el blanco estaba a {target} cm: {hits}. Un acierto cae a no más de 10 cm.";
    catPlainAimedOne: "Your last shot at the target landed at {mean} cm, and the target was at {target} cm.",
        "Tu último tiro al blanco cayó a {mean} cm, y el blanco estaba a {target} cm.";
    catHitsNone: "none of them hit it", "ninguno acertó";
    catHitsOne: "1 of them hit it", "1 acertó";
    catHitsMany: "{n} of them hit it", "{n} acertaron";
    catPlainOn: "Those settings are right: in the long run they land at {truth} cm. What is left is the shots' own scatter.",
        "Esos ajustes son correctos: a la larga caen a {truth} cm. Lo que queda es la dispersión propia de los tiros.";
    catPlainOff: "In the long run those settings land at {truth} cm, {off} cm {way}, so the misses are more than luck: move a setting, don't blame the shot.",
        "A la larga esos ajustes caen a {truth} cm, {off} cm de {way}, así que los fallos son más que azar: mueve un ajuste, no culpes al tiro.";
    catLong: "too far", "más";
    catShort: "too short", "menos";
    catPlainFirst: "From its lowest to its highest end, with the other settings in the middle, {name} does the most: the ball lands {size} cm {way}.",
        "De su extremo más bajo al más alto, con los demás ajustes en medio, {name} es lo que más mueve: la pelota cae {size} cm más {way}.";
    catFarther: "farther", "lejos";
    catNearer: "nearer", "cerca";
    catPlainThen: "Then come {list}.", "Luego siguen {list}.";
    catPlainEach: "{name} ({size} cm {way})", "{name} ({size} cm más {way})";
    catPlainBend: "The stop angle is not a straight line: the ball flies farthest near {best} degrees and falls shorter on both sides. Two levels alone would miss that, which is why a design has center points.",
        "El ángulo de tope no es una línea recta: la pelota llega más lejos cerca de {best} grados y cae antes a ambos lados. Con solo dos niveles no se vería; por eso un diseño lleva puntos centrales.";
    catPlainTogether: "Settings work together: taking {a} from one end to the other adds {low} cm when {b} is at its lowest, and {high} cm when it is at its highest.",
        "Los ajustes trabajan juntos: llevar {a} de un extremo al otro suma {low} cm cuando {b} está en su punto más bajo, y {high} cm cuando está en el más alto.";
    catPlainTires: "The band tires as you shoot: after your {n} shots the same settings land {lost} cm nearer. Shooting the runs in random order keeps that from passing for the effect of a setting.",
        "La banda se cansa al disparar: después de tus {n} tiros, los mismos ajustes caen {lost} cm más cerca. Disparar las corridas en orden aleatorio evita que eso parezca el efecto de un ajuste.";
    catDetailsModel: "Mechanics: the band pulls with T + k(L − 0.15 m) newtons, k = {k} N/m here, and gives the arm E = ∫ from the stop to the pull angle, of which {share} reaches the arm and the ball; the ball leaves at the stop angle less 90° and flies with drag c·v² (fourth-order Runge-Kutta, 2 ms steps).",
        "Mecánica: la banda jala con T + k(L − 0.15 m) newtons, aquí k = {k} N/m, y da al brazo E = ∫ del tope al ángulo de tiro, de la que {share} llega al brazo y la pelota; la pelota sale al ángulo de tope menos 90° y vuela con arrastre c·v² (Runge-Kutta de cuarto orden, pasos de 2 ms).";
    catDetailsNoise: "Scatter of a shot (standard deviations): 0.8% of the speed, 0.4° of launch angle and 1 cm of tape. Each shot takes {tiring} of the fresh band's speed from the next ones, up to the hundredth.",
        "Dispersión de un tiro (desviaciones estándar): 0.8% de la velocidad, 0.4° del ángulo de salida y 1 cm de la cinta. Cada tiro les quita a los siguientes {tiring} de la velocidad de la banda nueva, hasta el centésimo.";
    catDetailsEffects: "True effects, low to high, at the middle of the other settings, fresh band: {list} cm.",
        "Efectos verdaderos, de bajo a alto, con los demás ajustes en medio y banda nueva: {list} cm.";
}
