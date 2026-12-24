//! In plain words and The details for Pre-Control (P5), with the words of its tables, chart and
//! readings.

use serde_json::{Value, json};

use super::{chance, join, m, num, p};

words! {
    // Tables.
    pcZones: "Zones", "Zonas";
    pcItem: "Item", "Elemento";
    preValue: "Value", "Valor";
    pcLsl: "Lower specification limit", "Límite inferior de especificación";
    pcUsl: "Upper specification limit", "Límite superior de especificación";
    pcLowerLine: "Lower pre-control line", "Línea inferior de precontrol";
    pcUpperLine: "Upper pre-control line", "Línea superior de precontrol";
    pcTargetUpper: "Target (0 if none given)", "Objetivo (0 si no se indica)";
    pcTargetLower: "Target", "Objetivo";
    preCounts: "Counts", "Conteos";
    pcReadings: "Readings", "Lecturas";
    pcGreens: "In the green zone", "En la zona verde";
    pcYellows: "In a yellow zone", "En una zona amarilla";
    pcReds: "In a red zone", "En una zona roja";
    pcQualifiedTimes: "Qualifications passed", "Calificaciones superadas";
    pcQualAdjustments: "Adjustments during qualification", "Ajustes durante la calificación";
    pcPairs: "Pairs checked in running", "Pares revisados en marcha";
    pcContinues: "Pairs that let the process run", "Pares que dejaron seguir el proceso";
    pcAdjustments: "Adjustments (two yellows on one side)", "Ajustes (dos amarillas del mismo lado)";
    pcStops: "Stops for a red", "Paros por una roja";
    pcVariationStops: "Stops to reduce variation (yellows on opposite sides)", "Paros para reducir la variación (amarillas en lados opuestos)";
    pcPairsBetween: "Average pairs before a signal", "Pares promedio antes de una señal";
    pcSteps: "The rules step by step", "Las reglas paso a paso";
    pcStep: "Step", "Paso";
    pcPhase: "Phase", "Fase";
    pcPhaseQualification: "Qualification", "Calificación";
    pcPhaseRunning: "Running", "Marcha";
    pcRows: "Reading no.", "Lectura n.º";
    pcFirst: "Reading", "Lectura";
    pcFirstZone: "Zone", "Zona";
    pcSecond: "Second reading", "Segunda lectura";
    pcSecondZone: "Second zone", "Segunda zona";
    pcDecision: "Decision", "Decisión";
    pcGreen: "Green", "Verde";
    pcYellowLow: "Yellow (low)", "Amarilla (baja)";
    pcYellowHigh: "Yellow (high)", "Amarilla (alta)";
    pcRedLow: "Red (low)", "Roja (baja)";
    pcRedHigh: "Red (high)", "Roja (alta)";
    pcMissing: "", "";
    pcDoCount: "Green {count} in a row", "Verde {count} seguida";
    pcDoQualified: "Five greens: run", "Cinco verdes: producir";
    pcDoRestart: "Yellow: count again", "Amarilla: contar de nuevo";
    pcDoAdjustQualHigh: "Adjust down, qualify again", "Ajustar hacia abajo, calificar de nuevo";
    pcDoAdjustQualLow: "Adjust up, qualify again", "Ajustar hacia arriba, calificar de nuevo";
    pcDoAdjustHigh: "Both yellow high: adjust down", "Ambas amarillas altas: ajustar hacia abajo";
    pcDoAdjustLow: "Both yellow low: adjust up", "Ambas amarillas bajas: ajustar hacia arriba";
    pcDoStopHigh: "Red high: stop", "Roja alta: parar";
    pcDoStopLow: "Red low: stop", "Roja baja: parar";
    pcDoStopVariation: "Yellows on opposite sides: stop, reduce variation", "Amarillas en lados opuestos: parar, reducir la variación";
    pcDoIncomplete: "Waits for the second reading", "Espera la segunda lectura";
    pcDoContinue: "Continue", "Continuar";
    pcChances: "Chance of each decision for a normal process (%)", "Probabilidad de cada decisión para un proceso normal (%)";
    pcProcess: "Process", "Proceso";
    pcCenteredCpk: "Centered, Cpk {cpk}", "Centrado, Cpk {cpk}";
    pcOwnCpk: "These readings, Cpk {cpk}", "Estas lecturas, Cpk {cpk}";
    pcMean: "Mean", "Media";
    pcSd: "Standard deviation", "Desviación estándar";
    pcPGreen: "Green", "Verde";
    pcPYellow: "Yellow", "Amarilla";
    pcPRed: "Red", "Roja";
    pcPContinue: "Pair continues", "El par continúa";
    pcPAdjust: "Pair adjusts", "El par ajusta";
    pcPStop: "Pair stops", "El par para";
    pcPQualify: "First five green", "Primeras cinco verdes";
    pcPCatch: "Pair signals, mean on a PC line", "El par señala, media en una línea PC";
    // The chart.
    pcChart: "Pre-Control chart of {name}", "Gráfica de precontrol de {name}";
    pcReading: "Reading", "Lectura";
    pcValueOf: "{name}", "{name}";
    pcKey: "Each dot is a reading in production order, colored by its zone: green between the dashed pre-control lines, yellow from a line to its specification limit, red beyond. A ring marks a reading that brought a signal; a dashed vertical line, where qualification ended and running began.", "Cada punto es una lectura en el orden de producción, coloreada por su zona: verde entre las líneas de precontrol punteadas, amarilla de una línea a su límite de especificación, roja más allá. Un anillo marca una lectura que trajo una señal; una línea vertical punteada, dónde terminó la calificación y empezó la marcha.";
    pcZoneGreen: "Green", "Verde";
    pcZoneYellow: "Yellow", "Amarilla";
    pcZoneRed: "Red", "Roja";
    pcLineLsl: "LSL", "LIE";
    pcLineLower: "PC", "PC";
    pcLineUpper: "PC", "PC";
    pcLineUsl: "USL", "LSE";
    // Glossary.
    pcGlossZones: "Pre-Control zones", "Zonas de precontrol";
    glossaryPcZones: "green is the middle half of the tolerance, between the pre-control lines at LSL + T/4 and USL − T/4; yellow runs from a line to its limit; red lies beyond the limits. With one limit, the line lies halfway between the target and the limit.", "verde es la mitad central de la tolerancia, entre las líneas de precontrol en LIE + T/4 y LSE − T/4; amarilla va de una línea a su límite; roja queda más allá de los límites. Con un solo límite, la línea queda a medio camino entre el objetivo y el límite.";
    pcGlossQualify: "Qualification", "Calificación";
    glossaryPcQualify: "five consecutive greens before production starts, at the start and after every adjustment or stop; a yellow starts the count again, and a second yellow in a row or a red calls for an adjustment.", "cinco verdes seguidas antes de empezar a producir, al inicio y tras cada ajuste o paro; una amarilla reinicia la cuenta, y una segunda amarilla seguida o una roja piden un ajuste.";
    pcGlossPair: "Two-piece sample", "Muestra de dos piezas";
    glossaryPcPair: "in running, two consecutive pieces at each check: both green, or one green and one yellow, continue; both yellow on one side, adjust; yellows on opposite sides, stop and reduce variation; any red, stop.", "en marcha, dos piezas consecutivas en cada revisión: ambas verdes, o una verde y una amarilla, continuar; ambas amarillas del mismo lado, ajustar; amarillas en lados opuestos, parar y reducir la variación; cualquier roja, parar.";
    // Readings.
    pcReadQuiet: "Every pair in running let the process run.", "Todos los pares en marcha dejaron seguir el proceso.";
    pcReadSignals: "{count} of {pairs} pairs in running brought a signal.", "{count} de {pairs} pares en marcha trajeron una señal.";
    pcReadNotQualified: "The process never passed qualification.", "El proceso nunca superó la calificación.";
    pcReadOwn: "For these readings' own mean and standard deviation, a pair would call for action {pct}% of the time.", "Con la media y la desviación estándar de estas lecturas, un par pediría actuar el {pct}% de las veces.";

    // In plain words.
    plainPcIntroBoth: "Pre-Control sorts each reading of {name} into three zones set from the specification: green, the middle half of the range allowed, from {lower} to {upper}; yellow, the outer quarters out to the limits {lsl} and {usl}; and red, beyond the limits.", "El precontrol clasifica cada lectura de {name} en tres zonas fijadas a partir de la especificación: verde, la mitad central del rango permitido, de {lower} a {upper}; amarilla, los cuartos exteriores hasta los límites {lsl} y {usl}; y roja, más allá de los límites.";
    plainPcIntroUpper: "Pre-Control sorts each reading of {name} into three zones set from its upper limit {usl}: green, up to {upper}, halfway from the target {target} to the limit; yellow, from there to the limit; and red, beyond it.", "El precontrol clasifica cada lectura de {name} en tres zonas fijadas a partir de su límite superior {usl}: verde, hasta {upper}, a medio camino entre el objetivo {target} y el límite; amarilla, de ahí al límite; y roja, más allá de él.";
    plainPcIntroLower: "Pre-Control sorts each reading of {name} into three zones set from its lower limit {lsl}: green, from {lower} up, halfway from the limit to the target {target}; yellow, from the limit to there; and red, below the limit.", "El precontrol clasifica cada lectura de {name} en tres zonas fijadas a partir de su límite inferior {lsl}: verde, desde {lower} hacia arriba, a medio camino entre el límite y el objetivo {target}; amarilla, del límite hasta ahí; y roja, por debajo del límite.";
    plainPcRules: "Production may start once five readings in a row are green; after that, two pieces made one after another are checked at each sample, and the pair says whether to go on, adjust or stop.", "Se puede empezar a producir cuando cinco lecturas seguidas son verdes; después, en cada muestra se revisan dos piezas hechas una tras otra, y el par dice si seguir, ajustar o parar.";
    plainPcCounts: "Of the {n} readings, {green} fell in green, {yellow} in yellow and {red} in red.", "De las {n} lecturas, {green} cayeron en verde, {yellow} en amarillo y {red} en rojo.";
    plainPcNeverQualified: "Five greens in a row never came, so production should not have started on these readings.", "Nunca llegaron cinco verdes seguidas, así que con estas lecturas no se debió empezar a producir.";
    plainPcQualified: "The process passed its five greens {times} times.", "El proceso pasó sus cinco verdes {times} veces.";
    plainPcQualifiedOnce: "The process passed its five greens once.", "El proceso pasó sus cinco verdes una vez.";
    plainPcQualAdjust: "While qualifying, it needed {count} adjustments, after a red or two yellows in a row.", "Al calificar necesitó {count} ajustes, tras una roja o dos amarillas seguidas.";
    plainPcQualAdjustOne: "While qualifying, it needed one adjustment, after a red or two yellows in a row.", "Al calificar necesitó un ajuste, tras una roja o dos amarillas seguidas.";
    plainPcAllRun: "In running, all {pairs} pairs let the process go on.", "En marcha, los {pairs} pares dejaron seguir el proceso.";
    plainPcNoPairs: "No full pair was checked in running yet.", "Todavía no se revisó ningún par completo en marcha.";
    plainPcSignals: "In running, {pairs} pairs were checked and {continues} let the process go on.", "En marcha se revisaron {pairs} pares y {continues} dejaron seguir el proceso.";
    plainPcAdjust: "Both pieces of a pair fell in the same yellow zone {count} times: the average had moved toward that limit, so the setting was adjusted back.", "Las dos piezas de un par cayeron en la misma zona amarilla {count} veces: el promedio se había movido hacia ese límite, así que se reajustó.";
    plainPcStop: "A piece fell in red {count} times: a part was outside the specification, so the line stopped.", "Una pieza cayó en rojo {count} veces: una pieza quedó fuera de la especificación, así que la línea paró.";
    plainPcStopVariation: "The two pieces of a pair fell in yellow on opposite sides {count} times: the parts spread too much, not just drift, so the line stopped to find what makes them vary.", "Las dos piezas de un par cayeron en amarillo en lados opuestos {count} veces: las piezas se dispersan demasiado, no es solo una deriva, así que la línea paró para buscar qué las hace variar.";
    plainPcEndRunning: "At the last reading the process is running.", "En la última lectura el proceso está en marcha.";
    plainPcEndQualifying: "At the last reading it is qualifying again, with {count} greens in a row so far.", "En la última lectura está calificando de nuevo, con {count} verdes seguidas hasta ahora.";
    plainPcEndIncomplete: "The last reading waits for the second piece of its pair.", "La última lectura espera la segunda pieza de su par.";
    plainPcFrequencyMore: "Between signals the line ran about {pairs} pairs; the method aims for about six, so check pairs more often, leaving about {factor} of the present time between checks.", "Entre señales la línea corrió unos {pairs} pares; el método busca unos seis, así que revisa pares más seguido, dejando entre revisiones unos {factor} del tiempo actual.";
    plainPcFrequencyLess: "Between signals the line ran about {pairs} pairs; the method aims for about six, so pairs could be checked less often, about {factor} times as far apart as now.", "Entre señales la línea corrió unos {pairs} pares; el método busca unos seis, así que los pares se podrían revisar menos seguido, unas {factor} veces más espaciados que ahora.";
    plainPcFrequencyRight: "Between signals the line ran about {pairs} pairs, close to the six the method aims for, so the time between checks suits it.", "Entre señales la línea corrió unos {pairs} pares, cerca de los seis que busca el método, así que el tiempo entre revisiones le queda bien.";
    plainPcFalse: "How often do the rules call for action on a steady process that is centered? If nearly all its parts spread as wide as the whole range allowed, a pair asks for action {wide}; if they take up three quarters of it, {narrow}; if half, {half}.", "¿Con qué frecuencia piden actuar las reglas en un proceso estable y centrado? Si casi todas sus piezas se dispersan tanto como todo el rango permitido, un par pide actuar {wide}; si ocupan tres cuartos de él, {narrow}; si la mitad, {half}.";
    plainPcOwn: "These readings average {mean}, with a typical distance of {sd} from that average. A steady process like that would see a pair ask for action {act}, and five greens in a row at the very start {qualify}.", "Estas lecturas promedian {mean}, con una distancia típica de {sd} a ese promedio. Un proceso estable así vería a un par pedir actuar {act}, y cinco verdes seguidas al primer intento {qualify}.";
    plainPcCatch: "If the average drifts onto a pre-control line, a pair notices it {catch}, so a drift is caught within a few checks.", "Si el promedio se desplaza hasta una línea de precontrol, un par lo nota {catch}, así que una deriva se detecta en pocas revisiones.";
    plainPcWide: "That is often for a steady process: the parts spread too wide for Pre-Control to run quietly, so reduce the variation before relying on it.", "Eso es seguido para un proceso estable: las piezas se dispersan demasiado para que el precontrol funcione en calma, así que reduce la variación antes de confiar en él.";
    plainPcNextStop: "Next: find what made the parts vary or leave the limits before restarting, then qualify again with five greens.", "Siguiente: busca qué hizo variar las piezas o salir de los límites antes de reiniciar, y luego califica de nuevo con cinco verdes.";
    plainPcNextAdjust: "Next: find why the setting drifts, so that adjustments are needed less often.", "Siguiente: busca por qué se desplaza el ajuste, para que se necesiten ajustes con menos frecuencia.";
    plainPcNextQuiet: "Next: keep checking two pieces at each sample; the process is holding its zones.", "Siguiente: sigue revisando dos piezas en cada muestra; el proceso se mantiene en sus zonas.";
    plainPcNextQualify: "Next: find out why the readings will not settle in green, then qualify again.", "Siguiente: averigua por qué las lecturas no se asientan en verde y luego califica de nuevo.";

    // The details.
    detailsPreMethod: "Pre-Control after Satterthwaite (\"A simple, effective process control method\", Rath & Strong report 54-1, 1954) as Bhote and Bhote give it (World Class Quality, 2nd ed., 2000, ch. 15). Qualification needs 5 consecutive greens (a yellow restarts the count; a second consecutive yellow or a red calls for an adjustment); in running, two consecutive pieces: GG or GY continue, YY on one side adjust, YY on opposite sides stop to reduce variation, any R stops; every signal returns to qualification.", "Precontrol según Satterthwaite (\"A simple, effective process control method\", informe 54-1 de Rath & Strong, 1954) como lo dan Bhote y Bhote (World Class Quality, 2.ª ed., 2000, cap. 15). La calificación pide 5 verdes consecutivas (una amarilla reinicia la cuenta; una segunda amarilla consecutiva o una roja piden un ajuste); en marcha, dos piezas consecutivas: VV o VA continúan, AA del mismo lado ajustan, AA en lados opuestos paran para reducir la variación, cualquier R para; toda señal vuelve a la calificación.";
    detailsPcLinesBoth: "T = USL − LSL = {tol}; the PC lines at LSL + T/4 = {lower} and USL − T/4 = {upper}. A reading on a PC line counts as green, one on a limit as yellow.", "T = LSE − LIE = {tol}; las líneas PC en LIE + T/4 = {lower} y LSE − T/4 = {upper}. Una lectura sobre una línea PC cuenta como verde, una sobre un límite como amarilla.";
    detailsPcLinesUpper: "One-sided: the PC line at (target + USL)/2 = {upper}, the target {target} (0 when none is given).", "Unilateral: la línea PC en (objetivo + LSE)/2 = {upper}, con objetivo {target} (0 si no se indica).";
    detailsPcLinesLower: "One-sided: the PC line at (LSL + target)/2 = {lower}, the target {target}.", "Unilateral: la línea PC en (LIE + objetivo)/2 = {lower}, con objetivo {target}.";
    detailsPcChances: "For a normal process with zone probabilities g, y_L, y_U and r = r_L + r_U: P(continue) = g² + 2g(y_L + y_U), P(adjust) = y_L² + y_U², P(stop) = 2·y_L·y_U + 1 − (1 − r)², P(first five green) = g⁵, each Φ taken from the tail where both bounds lie. Centered at Cpk c, σ = T/(6c) (one-sided, (USL − target)/(3c) or (target − LSL)/(3c)): at Cpk 1.00, P(action) = 1 − P(continue) = {wide}%; at 1.33, {narrow}%; at 1.67, {mid}%; at 2.00, {half}%. The last column puts the mean on the nearer PC line.", "Para un proceso normal con probabilidades de zona g, y_L, y_U y r = r_L + r_U: P(continuar) = g² + 2g(y_L + y_U), P(ajustar) = y_L² + y_U², P(parar) = 2·y_L·y_U + 1 − (1 − r)², P(primeras cinco verdes) = g⁵, cada Φ tomada de la cola donde caen ambos extremos. Centrado con Cpk c, σ = T/(6c) (unilateral, (LSE − objetivo)/(3c) u (objetivo − LIE)/(3c)): con Cpk 1.00, P(actuar) = 1 − P(continuar) = {wide}%; con 1.33, {narrow}%; con 1.67, {mid}%; con 2.00, {half}%. La última columna pone la media en la línea PC más cercana.";
    detailsPcOwn: "From the {n} readings: x̄ = {mean}, s = {sd}, Cpk = {cpk}; with N(x̄, s²), P(action) = {act}%. Pre-Control assumes no special order in the readings; the chances hold for a stable normal process.", "De las {n} lecturas: x̄ = {mean}, s = {sd}, Cpk = {cpk}; con N(x̄, s²), P(actuar) = {act}%. El precontrol no supone ningún orden especial en las lecturas; las probabilidades valen para un proceso normal estable.";
    detailsPcFrequency: "Pairs before each signal: {list}; average {pairs}. The rule of thumb sets the interval between pairs to the time between signals over 6: {ratio} times the present interval.", "Pares antes de cada señal: {list}; promedio {pairs}. La regla práctica fija el intervalo entre pares en el tiempo entre señales entre 6: {ratio} veces el intervalo actual.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn stat(x: f64) -> Value {
    num("stat", x)
}

fn sig(x: f64) -> Value {
    num("sig6", x)
}

fn count(x: &Value) -> Value {
    num("count", f(x))
}

/// The share of pairs that call for action, as a percentage in four significant digits.
fn action(row: &Value) -> f64 {
    (1.0 - f(&row["pContinue"])) * 100.0
}

/// The readings of Pre-Control: how many pairs brought a signal, and the false-alarm rate at the
/// readings' own spread.
pub fn pre_control_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let signals = f(&value["adjustments"]) + f(&value["stops"]) + f(&value["variationStops"]);
    let mut out = vec![if f(&value["qualified"]) == 0.0 {
        p("pcReadNotQualified")
    } else if signals == 0.0 {
        p("pcReadQuiet")
    } else {
        m("pcReadSignals", &[("count", num("count", signals)), ("pairs", count(&value["pairs"]))])
    }];
    if let Some(own) = value["table"].as_array().and_then(|rows| rows.iter().find(|r| r["own"] == json!(true))) {
        out.push(m("pcReadOwn", &[("pct", num("sig4", action(own)))]));
    }
    out
}

/// In plain words and The details of Pre-Control.
pub fn pre_control_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let name = meta["name"].clone();
    let sides = value["sides"].as_str().unwrap_or("both");
    let (lsl, usl, lower, upper, center) =
        (f(&value["lsl"]), f(&value["usl"]), f(&value["lowerLine"]), f(&value["upperLine"]), f(&value["center"]));
    let intro = match sides {
        "both" => {
            m("plainPcIntroBoth", &[("name", name), ("lower", stat(lower)), ("upper", stat(upper)), ("lsl", stat(lsl)), ("usl", stat(usl))])
        }
        "upper" => m("plainPcIntroUpper", &[("name", name), ("usl", stat(usl)), ("upper", stat(upper)), ("target", stat(center))]),
        _ => m("plainPcIntroLower", &[("name", name), ("lsl", stat(lsl)), ("lower", stat(lower)), ("target", stat(center))]),
    };
    let mut plain = vec![join(vec![intro, p("plainPcRules")])];

    // What the log did.
    let mut log = vec![m(
        "plainPcCounts",
        &[
            ("n", count(&value["readings"])),
            ("green", count(&value["greens"])),
            ("yellow", count(&value["yellows"])),
            ("red", count(&value["reds"])),
        ],
    )];
    let qualified = f(&value["qualified"]);
    log.push(if qualified == 0.0 {
        p("plainPcNeverQualified")
    } else if qualified == 1.0 {
        p("plainPcQualifiedOnce")
    } else {
        m("plainPcQualified", &[("times", num("count", qualified))])
    });
    match f(&value["qualificationAdjustments"]) {
        0.0 => {}
        1.0 => log.push(p("plainPcQualAdjustOne")),
        n => log.push(m("plainPcQualAdjust", &[("count", num("count", n))])),
    }
    plain.push(join(log));
    let (pairs, adjustments, stops, variation) =
        (f(&value["pairs"]), f(&value["adjustments"]), f(&value["stops"]), f(&value["variationStops"]));
    if qualified > 0.0 {
        let mut running = Vec::new();
        if pairs == 0.0 {
            running.push(p("plainPcNoPairs"));
        } else if adjustments + stops + variation == 0.0 {
            running.push(m("plainPcAllRun", &[("pairs", num("count", pairs))]));
        } else {
            running.push(m("plainPcSignals", &[("pairs", num("count", pairs)), ("continues", count(&value["continues"]))]));
            for (n, key) in [(adjustments, "plainPcAdjust"), (stops, "plainPcStop"), (variation, "plainPcStopVariation")] {
                if n > 0.0 {
                    running.push(m(key, &[("count", num("count", n))]));
                }
            }
        }
        let last = value["steps"].as_array().and_then(|steps| steps.last()).cloned().unwrap_or(Value::Null);
        running.push(if last["decision"] == "incomplete" {
            p("plainPcEndIncomplete")
        } else if value["running"] == json!(true) {
            p("plainPcEndRunning")
        } else {
            m("plainPcEndQualifying", &[("count", count(&value["count"]))])
        });
        plain.push(join(running));
    }
    if let Some(between) = value["pairsBetween"].as_f64() {
        let ratio = between / 6.0;
        plain.push(if between < 5.0 {
            m("plainPcFrequencyMore", &[("pairs", sig(between)), ("factor", sig(ratio))])
        } else if between > 7.0 {
            m("plainPcFrequencyLess", &[("pairs", sig(between)), ("factor", sig(ratio))])
        } else {
            m("plainPcFrequencyRight", &[("pairs", sig(between))])
        });
    }

    // How often the rules call for action.
    let rows = value["table"].as_array().cloned().unwrap_or_default();
    let centered = |k: usize| rows.get(k).map_or(f64::NAN, |r| 1.0 - f(&r["pContinue"]));
    plain.push(m("plainPcFalse", &[("wide", chance(centered(0))), ("narrow", chance(centered(1))), ("half", chance(centered(3)))]));
    let own = rows.iter().find(|r| r["own"] == json!(true));
    if let Some(own) = own {
        let mut said = vec![m(
            "plainPcOwn",
            &[
                ("mean", sig(f(&own["mean"]))),
                ("sd", sig(f(&own["sigma"]))),
                ("act", chance(1.0 - f(&own["pContinue"]))),
                ("qualify", chance(f(&own["pQualify"]))),
            ],
        )];
        if 1.0 - f(&own["pContinue"]) > 0.05 {
            said.push(p("plainPcWide"));
        } else {
            said.push(m("plainPcCatch", &[("catch", chance(f(&own["pCatch"])))]));
        }
        plain.push(join(said));
    }
    plain.push(p(if qualified == 0.0 {
        "plainPcNextQualify"
    } else if stops + variation > 0.0 {
        "plainPcNextStop"
    } else if adjustments > 0.0 {
        "plainPcNextAdjust"
    } else {
        "plainPcNextQuiet"
    }));

    // The details.
    let mut details = vec![p("detailsPreMethod")];
    details.push(match sides {
        "both" => m("detailsPcLinesBoth", &[("tol", stat(usl - lsl)), ("lower", stat(lower)), ("upper", stat(upper))]),
        "upper" => m("detailsPcLinesUpper", &[("upper", stat(upper)), ("target", stat(center))]),
        _ => m("detailsPcLinesLower", &[("lower", stat(lower)), ("target", stat(center))]),
    });
    let pct = |k: usize| rows.get(k).map_or(Value::Null, |r| num("sig4", action(r)));
    details.push(m("detailsPcChances", &[("wide", pct(0)), ("narrow", pct(1)), ("mid", pct(2)), ("half", pct(3))]));
    if let (Some(own), Some(estimate)) = (own, value["estimate"].as_object()) {
        details.push(m(
            "detailsPcOwn",
            &[
                ("n", count(&estimate["n"])),
                ("mean", sig(f(&estimate["mean"]))),
                ("sd", sig(f(&estimate["sd"]))),
                ("cpk", num("fixed2", f(&estimate["cpk"]))),
                ("act", num("sig4", action(own))),
            ],
        ));
    }
    if let Some(between) = value["pairsBetween"].as_f64() {
        let list: Vec<String> =
            value["stretches"].as_array().map(|s| s.iter().filter_map(Value::as_u64).map(|n| n.to_string()).collect()).unwrap_or_default();
        let ratio = between / 6.0;
        details.push(m("detailsPcFrequency", &[("list", json!(list.join(", "))), ("pairs", sig(between)), ("ratio", sig(ratio))]));
    }
    (plain, details)
}
