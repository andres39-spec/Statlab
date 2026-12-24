//! In plain words and The details for the OEE calculator (P5), with the words of its tables, chart
//! and readings.

use serde_json::{Value, json};

use super::{join, list, m, num, p};

words! {
    // Tables.
    oeeSummary: "Overall equipment effectiveness", "Eficiencia general de los equipos";
    oeeItem: "Item", "Elemento";
    oeePercent: "%", "%";
    oeeValue: "Value", "Valor";
    oeeAvailability: "Availability", "Disponibilidad";
    oeePerformance: "Performance", "Rendimiento";
    oeeQuality: "Quality", "Calidad";
    oeeOee: "OEE", "OEE";
    oeeTimes: "Times ({unit}) and counts", "Tiempos ({unit}) y cantidades";
    oeePlanned: "Planned production time", "Tiempo de producción planificado";
    oeeDowntime: "Downtime", "Tiempo de paro";
    oeeRun: "Run time", "Tiempo de operación";
    oeeNet: "Net run time (ideal cycle × total)", "Tiempo neto de operación (ciclo ideal × total)";
    oeeFully: "Fully productive time", "Tiempo plenamente productivo";
    oeeTotal: "Total count", "Cantidad total";
    oeeGood: "Good count", "Cantidad buena";
    oeeLosses: "Losses ({unit})", "Pérdidas ({unit})";
    oeeLoss: "Loss", "Pérdida";
    oeeTimeIn: "Time ({unit})", "Tiempo ({unit})";
    oeeShare: "Share of planned time %", "Parte del tiempo planificado %";
    oeeLossBreakdowns: "Breakdowns", "Averías";
    oeeLossSetups: "Setups and adjustments", "Preparaciones y ajustes";
    oeeLossDowntime: "Downtime (breakdowns, setups and adjustments)", "Tiempo de paro (averías, preparaciones y ajustes)";
    oeeLossSmallStops: "Small stops", "Paradas menores";
    oeeLossReducedSpeed: "Reduced speed", "Velocidad reducida";
    oeeLossSpeed: "Speed losses (small stops and reduced speed)", "Pérdidas de velocidad (paradas menores y velocidad reducida)";
    oeeLossStartup: "Startup rejects", "Rechazos de arranque";
    oeeLossProduction: "Production rejects", "Rechazos de producción";
    oeeLossQuality: "Quality losses (rejects)", "Pérdidas de calidad (rechazos)";
    oeeRows: "Each row", "Cada fila";
    oeeRowLabel: "Row", "Fila";
    oeeAvailabilityPct: "Availability %", "Disponibilidad %";
    oeePerformancePct: "Performance %", "Rendimiento %";
    oeeQualityPct: "Quality %", "Calidad %";
    oeeOeePct: "OEE %", "OEE %";
    oeeCheck: "Check", "Revisar";
    oeeFastMark: "Faster than the ideal cycle", "Más rápido que el ciclo ideal";
    oeeBarsTitle: "From planned time to fully productive time", "Del tiempo planificado al tiempo plenamente productivo";
    oeeUnitMinutes: "minutes", "minutos";
    oeeUnitHours: "hours", "horas";
    oeeUnitSeconds: "seconds", "segundos";
    oeeWordBreakdowns: "breakdowns", "las averías";
    oeeWordSetups: "setups and adjustments", "las preparaciones y ajustes";
    oeeWordDowntime: "downtime", "el tiempo de paro";
    oeeWordSmallStops: "small stops", "las paradas menores";
    oeeWordReducedSpeed: "running below the ideal speed", "operar por debajo de la velocidad ideal";
    oeeWordSpeed: "running slow or stopping briefly", "operar lento o detenerse brevemente";
    oeeWordStartup: "rejects while starting up", "los rechazos de arranque";
    oeeWordProduction: "rejects in steady production", "los rechazos en producción estable";
    oeeWordQuality: "rejects", "los rechazos";
    // Glossary.
    oeeSixLosses: "Six big losses", "Seis grandes pérdidas";
    oeeIdealCycle: "Ideal cycle time", "Tiempo de ciclo ideal";
    glossaryOee: "overall equipment effectiveness: availability × performance × quality, the share of the planned production time spent making good parts at the ideal cycle time (Nakajima, 1988).", "eficiencia general de los equipos: disponibilidad × rendimiento × calidad, la parte del tiempo de producción planificado que se dedica a hacer piezas buenas al tiempo de ciclo ideal (Nakajima, 1988).";
    glossaryOeeSixLosses: "breakdowns and setups and adjustments (availability), small stops and reduced speed (performance), startup and production rejects (quality).", "averías y preparaciones y ajustes (disponibilidad), paradas menores y velocidad reducida (rendimiento), rechazos de arranque y de producción (calidad).";
    glossaryOeeIdealCycle: "the fastest time in which the machine is designed to make one part; a performance above 100% means the time given is too slow.", "el menor tiempo en que la máquina está diseñada para hacer una pieza; un rendimiento mayor que 100% indica que el tiempo dado es demasiado lento.";
    // Readings.
    oeeReadOee: "OEE {oee}% = availability {a}% × performance {p}% × quality {q}%.", "OEE {oee}% = disponibilidad {a}% × rendimiento {p}% × calidad {q}%.";
    oeeReadFast: "Performance is above 100% in some rows: the ideal cycle time given is too slow.", "El rendimiento es mayor que 100% en algunas filas: el tiempo de ciclo ideal dado es demasiado lento.";

    // In plain words.
    plainOeeIntro: "Overall equipment effectiveness, OEE for short, asks what share of the time planned for production went into making good parts at the speed the machine is designed for. It multiplies three shares: how much of the planned time the machine ran, how fast it ran while it ran, and how many of its parts were good.", "La eficiencia general de los equipos, OEE por sus siglas en inglés, pregunta qué parte del tiempo planificado para producir se dedicó a hacer piezas buenas a la velocidad para la que está diseñada la máquina. Multiplica tres partes: cuánto del tiempo planificado operó la máquina, qué tan rápido operó mientras operaba y cuántas de sus piezas salieron buenas.";
    plainOeeOverall: "Over these {rows} rows, {planned} {unit} were planned. The machine ran {a}% of that time, ran at {p}% of its ideal speed while running, and {q}% of its output was good, for an OEE of {oee}%: only {fully} {unit} went into good parts at full speed.", "En estas {rows} filas se planificaron {planned} {unit}. La máquina operó el {a}% de ese tiempo, operó al {p}% de su velocidad ideal mientras operaba y el {q}% de su producción salió buena, para una OEE del {oee}%: solo {fully} {unit} se dedicaron a piezas buenas a toda velocidad.";
    plainOeeOverallOne: "Of {planned} {unit} planned, the machine ran {a}% of the time, ran at {p}% of its ideal speed while running, and {q}% of its output was good, for an OEE of {oee}%: only {fully} {unit} went into good parts at full speed.", "De {planned} {unit} planificados, la máquina operó el {a}% del tiempo, operó al {p}% de su velocidad ideal mientras operaba y el {q}% de su producción salió buena, para una OEE del {oee}%: solo {fully} {unit} se dedicaron a piezas buenas a toda velocidad.";
    plainOeeTop: "The biggest loss is {loss}: {time} {unit}, or {share}% of the planned time.", "La mayor pérdida está en {loss}: {time} {unit}, o el {share}% del tiempo planificado.";
    plainOeeBestWorst: "The best row was {best}, at {bestOee}%, and the weakest {worst}, at {worstOee}%.", "La mejor fila fue {best}, con {bestOee}%, y la más débil {worst}, con {worstOee}%.";
    plainOeeFast: "In {list}, more parts came out than the ideal cycle time allows, so the speed reads above 100%: the ideal cycle time given is slower than the machine really runs. Use the fastest cycle the machine is designed for, or the fastest it has ever kept up.", "En {list} salieron más piezas de las que permite el tiempo de ciclo ideal, así que la velocidad pasa del 100%: el tiempo de ciclo ideal dado es más lento de lo que la máquina realmente opera. Usa el ciclo más rápido para el que está diseñada la máquina, o el más rápido que haya sostenido.";
    plainOeeStopsOver: "In {list}, the small stops given take more time than the whole speed loss, which cannot be: check the small stops and the ideal cycle time.", "En {list}, las paradas menores dadas ocupan más tiempo que toda la pérdida de velocidad, lo cual no puede ser: revisa las paradas menores y el tiempo de ciclo ideal.";
    plainOeeLeftOut: "{count} rows lacked a planned time, a cycle time or a count and were left out.", "A {count} filas les faltaba un tiempo planificado, un tiempo de ciclo o una cantidad y se dejaron fuera.";
    plainOeeLeftOutOne: "One row lacked a planned time, a cycle time or a count and was left out.", "A una fila le faltaba un tiempo planificado, un tiempo de ciclo o una cantidad y se dejó fuera.";
    plainOeeBenchAbove: "An OEE of 85% is often quoted as world class, so this machine is doing very well.", "Una OEE del 85% se cita a menudo como de clase mundial, así que esta máquina va muy bien.";
    plainOeeBenchBelow: "An OEE of 85% is often quoted as world class, so there is room to gain.", "Una OEE del 85% se cita a menudo como de clase mundial, así que hay margen para ganar.";
    plainOeeNextAvailability: "Next: record why and how long the machine stops, and work on the longest stops and the changeovers first.", "Siguiente: registra por qué y cuánto tiempo se detiene la máquina, y trabaja primero en los paros más largos y en los cambios.";
    plainOeeNextPerformance: "Next: watch the machine run for short stops and slow cycles, and find what holds it back from its ideal speed.", "Siguiente: observa la máquina en marcha buscando paradas cortas y ciclos lentos, y averigua qué le impide llegar a su velocidad ideal.";
    plainOeeNextQuality: "Next: sort the rejects by kind and find what makes the most common one; a Pareto chart of the reasons helps.", "Siguiente: clasifica los rechazos por tipo y busca qué causa el más común; ayuda una gráfica de Pareto de las razones.";

    // The details.
    detailsOeeMethod: "OEE after Nakajima (Introduction to TPM, 1988, ch. 2): availability A = run time / planned time = {run}/{planned} = {a}%; performance P = ideal cycle time × total count / run time = {net}/{run} = {p}%; quality Q = fully productive time / net run time = {fully}/{net} = {q}% (good/total when every row has one ideal cycle time); OEE = A × P × Q = fully productive time / planned time = {oee}%.", "OEE según Nakajima (Introduction to TPM, 1988, cap. 2): disponibilidad A = tiempo de operación / tiempo planificado = {run}/{planned} = {a}%; rendimiento P = tiempo de ciclo ideal × cantidad total / tiempo de operación = {net}/{run} = {p}%; calidad Q = tiempo plenamente productivo / tiempo neto de operación = {fully}/{net} = {q}% (buenas/total cuando todas las filas tienen un mismo tiempo de ciclo ideal); OEE = A × P × Q = tiempo plenamente productivo / tiempo planificado = {oee}%.";
    detailsOeeOverall: "The overall figures come from the summed times and counts, so each row weighs by its planned time; the plain mean of the {rows} rows' OEEs is {mean}%.", "Las cifras globales salen de los tiempos y cantidades sumados, así que cada fila pesa según su tiempo planificado; la media simple de las OEE de las {rows} filas es {mean}%.";
    detailsOeeLosses: "Speed losses = run time − net run time = {speed}; with small stops given, reduced speed is what remains. Quality losses = ideal cycle time × rejects = {quality}; with startup rejects given, production rejects are what remains. A performance above 100% (rows {fast}) means the ideal cycle time is set too slow.", "Pérdidas de velocidad = tiempo de operación − tiempo neto de operación = {speed}; con paradas menores dadas, la velocidad reducida es lo que queda. Pérdidas de calidad = tiempo de ciclo ideal × rechazos = {quality}; con rechazos de arranque dados, los rechazos de producción son lo que queda. Un rendimiento mayor que 100% (filas {fast}) indica que el tiempo de ciclo ideal está fijado demasiado lento.";
    detailsOeeLossesPlain: "Speed losses = run time − net run time = {speed}; with small stops given, reduced speed is what remains. Quality losses = ideal cycle time × rejects = {quality}; with startup rejects given, production rejects are what remains.", "Pérdidas de velocidad = tiempo de operación − tiempo neto de operación = {speed}; con paradas menores dadas, la velocidad reducida es lo que queda. Pérdidas de calidad = tiempo de ciclo ideal × rechazos = {quality}; con rechazos de arranque dados, los rechazos de producción son lo que queda.";
    detailsOeeBench: "About 90% availability, 95% performance and 99.9% quality give an OEE of about 85%, the figure TPM writers often quote as world class for discrete manufacturing; it is a rule of thumb, and comparisons hold only between lines that define the ideal cycle time and planned stops alike.", "Cerca de 90% de disponibilidad, 95% de rendimiento y 99.9% de calidad dan una OEE de cerca de 85%, la cifra que los autores de TPM citan a menudo como de clase mundial en manufactura discreta; es una regla práctica, y las comparaciones valen solo entre líneas que definen igual el tiempo de ciclo ideal y los paros planeados.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn pct(value: &Value) -> Value {
    num("fixed1", f(value) * 100.0)
}

fn sig(value: &Value) -> Value {
    num("sig6", f(value))
}

/// A row's label.
fn label(meta: &Value, i: u64) -> Value {
    json!(meta["labels"].get(i as usize).and_then(Value::as_str).map_or_else(|| (i + 1).to_string(), str::to_owned))
}

fn labels(meta: &Value, rows: &Value) -> Value {
    list(rows.as_array().map(|r| r.iter().filter_map(Value::as_u64).map(|i| label(meta, i)).collect()).unwrap_or_default())
}

/// The readings of the OEE calculator.
pub fn oee_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let o = &value["overall"];
    let mut out = vec![m(
        "oeeReadOee",
        &[("oee", pct(&o["oee"])), ("a", pct(&o["availability"])), ("p", pct(&o["performance"])), ("q", pct(&o["quality"]))],
    )];
    if value["fast"].as_array().is_some_and(|f| !f.is_empty()) {
        out.push(p("oeeReadFast"));
    }
    out
}

/// In plain words and The details of the OEE calculator.
pub fn oee_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let o = &value["overall"];
    let unit = p(crate::scripts::oee::unit_word(value["timeUnit"].as_str().unwrap_or("minutes")));
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    let mut plain = vec![p("plainOeeIntro")];

    let figures = [
        ("planned", sig(&o["planned"])),
        ("unit", unit.clone()),
        ("a", pct(&o["availability"])),
        ("p", pct(&o["performance"])),
        ("q", pct(&o["quality"])),
        ("oee", pct(&o["oee"])),
        ("fully", sig(&o["fully"])),
    ];
    let mut overall = if rows.len() > 1 {
        let mut values = vec![("rows", num("count", rows.len() as f64))];
        values.extend(figures.iter().cloned());
        vec![m("plainOeeOverall", &values)]
    } else {
        vec![m("plainOeeOverallOne", &figures)]
    };
    overall.push(p(if f(&o["oee"]) >= 0.85 { "plainOeeBenchAbove" } else { "plainOeeBenchBelow" }));
    plain.push(join(overall));

    // The biggest loss.
    let planned = f(&o["planned"]);
    let losses = crate::scripts::oee::losses(o);
    let top = losses.iter().filter(|(_, time)| time.is_number()).max_by(|a, b| f(&a.1).total_cmp(&f(&b.1)));
    if let Some((key, time)) = top.filter(|(_, time)| f(time) > 0.0) {
        let word = key.replace("oeeLoss", "oeeWord");
        plain.push(m(
            "plainOeeTop",
            &[("loss", p(&word)), ("time", sig(time)), ("unit", unit.clone()), ("share", num("fixed1", f(time) / planned * 100.0))],
        ));
    }

    // Each row.
    if rows.len() > 1 {
        let find = |i: &Value| rows.iter().find(|r| r["row"] == *i).cloned().unwrap_or(Value::Null);
        let (best, worst) = (find(&value["best"]), find(&value["worst"]));
        plain.push(m(
            "plainOeeBestWorst",
            &[
                ("best", label(meta, value["best"].as_u64().unwrap_or(0))),
                ("bestOee", pct(&best["oee"])),
                ("worst", label(meta, value["worst"].as_u64().unwrap_or(0))),
                ("worstOee", pct(&worst["oee"])),
            ],
        ));
    }
    let mut warnings = Vec::new();
    if value["fast"].as_array().is_some_and(|f| !f.is_empty()) {
        warnings.push(m("plainOeeFast", &[("list", labels(meta, &value["fast"]))]));
    }
    if value["stopsOver"].as_array().is_some_and(|f| !f.is_empty()) {
        warnings.push(m("plainOeeStopsOver", &[("list", labels(meta, &value["stopsOver"]))]));
    }
    match value["leftOut"].as_array().map_or(0, Vec::len) {
        0 => {}
        1 => warnings.push(p("plainOeeLeftOutOne")),
        n => warnings.push(m("plainOeeLeftOut", &[("count", num("count", n as f64))])),
    }
    if !warnings.is_empty() {
        plain.push(join(warnings));
    }

    // What to work on: the group with the largest loss.
    let availability = planned - f(&o["run"]);
    let speed = f(&o["speedLoss"]);
    let quality = f(&o["qualityLoss"]);
    plain.push(p(if availability >= speed && availability >= quality {
        "plainOeeNextAvailability"
    } else if speed >= quality {
        "plainOeeNextPerformance"
    } else {
        "plainOeeNextQuality"
    }));

    // The details.
    let mut details = vec![m(
        "detailsOeeMethod",
        &[
            ("run", sig(&o["run"])),
            ("planned", sig(&o["planned"])),
            ("a", pct(&o["availability"])),
            ("net", sig(&o["net"])),
            ("p", pct(&o["performance"])),
            ("fully", sig(&o["fully"])),
            ("q", pct(&o["quality"])),
            ("oee", pct(&o["oee"])),
        ],
    )];
    if rows.len() > 1 {
        let mean = rows.iter().map(|r| f(&r["oee"])).sum::<f64>() / rows.len() as f64;
        details.push(m("detailsOeeOverall", &[("rows", num("count", rows.len() as f64)), ("mean", num("fixed1", mean * 100.0))]));
    }
    let fast: Vec<String> = value["fast"]
        .as_array()
        .map(|r| r.iter().filter_map(Value::as_u64).map(|i| label(meta, i).as_str().unwrap_or("").to_owned()).collect())
        .unwrap_or_default();
    let speed_quality = [("speed", sig(&o["speedLoss"])), ("quality", sig(&o["qualityLoss"]))];
    details.push(if fast.is_empty() {
        m("detailsOeeLossesPlain", &speed_quality)
    } else {
        let mut values = speed_quality.to_vec();
        values.push(("fast", json!(fast.join(", "))));
        m("detailsOeeLosses", &values)
    });
    details.push(p("detailsOeeBench"));
    (plain, details)
}
