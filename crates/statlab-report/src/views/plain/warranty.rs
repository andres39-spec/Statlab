//! The words of Stat › Reliability/Survival › Warranty analysis (P11): its tables and readings, and
//! In plain words and The details. The reader (`scripts/warranty.rs`) writes them into the saved
//! result.

use serde_json::{Value, json};

use super::{join, m, num, p, share};

words! {
    // The periods.
    waMonth: "month", "mes";
    waMonths: "months", "meses";
    waWeek: "week", "semana";
    waWeeks: "weeks", "semanas";
    waDay: "day", "día";
    waDays: "days", "días";
    waQuarter: "quarter", "trimestre";
    waQuarters: "quarters", "trimestres";
    waYear: "year", "año";
    waYears: "years", "años";
    waPeriodOne: "period", "periodo";
    waPeriods: "periods", "periodos";

    // The tables.
    waItem: "Item", "Concepto";
    waValue: "Value", "Valor";
    waUnitsCaption: "Units and returns so far", "Unidades y devoluciones hasta ahora";
    waShipped: "Units shipped", "Unidades enviadas";
    waReturned: "Units returned", "Unidades devueltas";
    waRunning: "Units still in use", "Unidades aún en uso";
    waLate: "Returned after the warranty (counted as in use at its end)", "Devueltas después de la garantía (se cuentan como en uso a su término)";
    waExpected: "Returns the fit expects so far", "Devoluciones que el ajuste espera hasta ahora";
    waExpectedLower: "{level}% Poisson limits of that, lower", "Límites de Poisson de {level}% de eso, inferior";
    waExpectedUpper: "{level}% Poisson limits of that, upper", "Límites de Poisson de {level}% de eso, superior";
    waCostSoFar: "Cost of the returns so far", "Costo de las devoluciones hasta ahora";
    waFitCaption: "Life distribution fitted to the returns", "Distribución de vida ajustada a las devoluciones";
    waGivenCaption: "Life distribution given", "Distribución de vida dada";
    waEstimate: "Estimate", "Estimación";
    waSe: "Standard error", "Error estándar";
    waLower: "Lower limit", "Límite inferior";
    waUpper: "Upper limit", "Límite superior";
    waShape: "Shape", "Forma";
    waCharacteristic: "Scale (characteristic life)", "Escala (vida característica)";
    waMean: "Mean life", "Vida media";
    waLocation: "Location μ", "Localización μ";
    waSigma: "Scale σ", "Escala σ";
    waAgesCaption: "Returns by age", "Devoluciones por edad";
    waFrom: "After ({unit})", "Después de ({unit})";
    waTo: "By", "Hasta";
    waAtRisk: "Units at risk", "Unidades en riesgo";
    waBack: "Returns", "Devoluciones";
    waRate: "Returned (%)", "Devueltas (%)";
    waFitted: "Expected (%)", "Esperadas (%)";
    waCumulative: "Returned by then (%)", "Devueltas para entonces (%)";
    waRunningCaption: "Units still in use, by age", "Unidades aún en uso, por edad";
    waAge: "Age ({unit})", "Edad ({unit})";
    waUnits: "Units", "Unidades";
    waWithinCaption: "Share returned by an age, with {level}% limits", "Proporción devuelta para una edad, con límites de {level}%";
    waWithinGiven: "Share returned by an age", "Proporción devuelta para una edad";
    waShareBack: "Returned (%)", "Devueltas (%)";
    waOfShipped: "Of the units shipped", "De las unidades enviadas";
    waForecastCaption: "Returns to come, with {level}% limits", "Devoluciones por venir, con límites de {level}%";
    waPeriod: "Ahead ({unit})", "Adelante ({unit})";
    waShipping: "Units to be shipped", "Unidades por enviar";
    waInPeriod: "Returns", "Devoluciones";
    waTotal: "Total returns", "Devoluciones en total";
    waPoissonLower: "Poisson alone, lower", "Solo Poisson, inferior";
    waPoissonUpper: "Poisson alone, upper", "Solo Poisson, superior";
    waCostCaption: "Cost of the returns to come, with {level}% limits", "Costo de las devoluciones por venir, con límites de {level}%";
    waCost: "Total cost", "Costo total";

    // The charts.
    waCurveTitle: "Share returned by age", "Proporción devuelta por edad";
    waCurveFit: "Life distribution", "Distribución de vida";
    waCurveLimits: "{level}% limits", "Límites de {level}%";
    waCurveKey: "Points: the share returned by each age so far, from the units at risk.", "Puntos: la proporción devuelta para cada edad hasta ahora, a partir de las unidades en riesgo.";
    waCurveKeyPlain: "The line gives the share of the units back by each age.", "La línea da la proporción de las unidades devueltas para cada edad.";
    waForecastTitle: "Total returns to come", "Total de devoluciones por venir";
    waForecastLimits: "{level}% limits", "Límites de {level}%";
    waForecastKey: "Counted from today; the limits are for the total by each period.", "Se cuenta desde hoy; los límites son para el total hasta cada periodo.";
    waHistoryTitle: "Returns by calendar period", "Devoluciones por periodo de calendario";
    waCalendar: "Calendar ({unit}; 0 is the last one counted)", "Calendario ({unit}; 0 es el último contado)";
    waSoFar: "So far", "Hasta ahora";
    waToCome: "To come", "Por venir";
    waHistoryKey: "Points: the returns counted. Dashed: the returns expected.", "Puntos: las devoluciones contadas. Línea discontinua: las devoluciones esperadas.";

    // The readings.
    waReadTriangle: "Each return is a life that ended between two ages, and each unit not returned a life still running at its batch's age ({batches} ages).", "Cada devolución es una vida que terminó entre dos edades, y cada unidad no devuelta una vida que sigue a la edad de su lote ({batches} edades).";
    waReadFit: "{family} fitted by maximum likelihood to {returned} returns and {running} units still in use.", "Se ajustó una {family} por máxima verosimilitud a {returned} devoluciones y {running} unidades aún en uso.";
    waReadGiven: "{family} with the parameters given; the returns so far only check it.", "Una {family} con los parámetros dados; las devoluciones hasta ahora solo la comprueban.";
    waReadGivenOff: "The {returned} returns so far lie outside the limits of what it expects ({lower} to {upper}): these parameters do not describe these units.", "Las {returned} devoluciones hasta ahora quedan fuera de los límites de lo que espera ({lower} a {upper}): esos parámetros no describen a estas unidades.";
    waReadLimits: "The limits of the total count both chance and what {returned} returns leave unknown of the distribution; the Poisson ones count chance alone and are too narrow for a fitted distribution.", "Los límites del total cuentan tanto el azar como lo que {returned} devoluciones dejan sin saber de la distribución; los de Poisson cuentan solo el azar y quedan demasiado estrechos para una distribución ajustada.";
    waReadLimitsGiven: "The limits of the total are a Poisson count's: the distribution was given, so they count chance alone.", "Los límites del total son los de un conteo de Poisson: la distribución se dio, así que solo cuentan el azar.";
    waReadWithin: "By {length} {unit} the fit expects {share}% of the units back, from {lower}% to {upper}% with {level}% confidence.", "A los {length} {unit} el ajuste espera de vuelta {share}% de las unidades, de {lower}% a {upper}% con {level}% de confianza.";
    waReadWithinGiven: "By {length} {unit} the distribution given expects {share}% of the units back.", "A los {length} {unit} la distribución dada espera de vuelta {share}% de las unidades.";
    waReadWarranty: "No unit counts past a warranty of {length} {unit}.", "Ninguna unidad cuenta más allá de una garantía de {length} {unit}.";
    waWeibull: "Weibull distribution", "distribución Weibull";
    waExponential: "Exponential distribution", "distribución exponencial";
    waLognormal: "Lognormal distribution", "distribución lognormal";
    waLoglogistic: "Loglogistic distribution", "distribución loglogística";

    // The glossary.
    waTermRisk: "Units at risk", "Unidades en riesgo";
    waTermRiskText: "the units that had not come back by the start of an age and whose batch reached the end of it.", "las unidades que no habían vuelto al empezar una edad y cuyo lote llegó al final de ella.";
    waTermCensored: "Still in use", "Aún en uso";
    waTermCensoredText: "a unit that has not come back: its life is only known to be longer than its age (right-censored).", "una unidad que no ha vuelto: de su vida solo se sabe que es más larga que su edad (censurada por la derecha).";
    waTermLimits: "Poisson limits", "Límites de Poisson";
    waTermLimitsText: "how far a count can stray from what is expected of it by chance alone, when each return comes on its own.", "cuánto puede alejarse un conteo de lo que se espera de él solo por azar, cuando cada devolución llega por su cuenta.";

    // In plain words.
    plainWaSoFar: "Of {units} units shipped, {returned} have come back so far. On its own that count says little, because the last units shipped have hardly begun their lives. So the analysis looks at how old each unit is, and how many came back at each age.", "De {units} unidades enviadas, han vuelto {returned} hasta ahora. Ese conteo por sí solo dice poco, porque las últimas unidades enviadas apenas empiezan su vida. Por eso el análisis mira qué edad tiene cada unidad y cuántas volvieron a cada edad.";
    plainWaSoFarOne: "Of {units} units shipped, only one has come back so far.", "De {units} unidades enviadas, solo ha vuelto una hasta ahora.";
    plainWaSoFarNone: "Of {units} units shipped, none has come back so far.", "De {units} unidades enviadas, no ha vuelto ninguna hasta ahora.";
    plainWaLate: "Another {late} came back after their warranty had run out. They count as units that were still working when it ended.", "Otras {late} volvieron después de vencer su garantía. Cuentan como unidades que seguían funcionando cuando terminó.";
    plainWaOlder: "The older a unit gets, the more likely it is to come back soon: the sign of parts that wear out. Expect the returns to grow as the units age, even if nothing else changes.", "Cuanto más vieja es una unidad, más probable es que vuelva pronto: la señal de piezas que se desgastan. Espera que las devoluciones crezcan conforme las unidades envejecen, aunque nada más cambie.";
    plainWaYounger: "New units are the likeliest to come back, and those that get through their first days of use come back less and less: the sign of units that left the factory with a defect.", "Las unidades nuevas son las que más probablemente vuelven, y las que superan sus primeros días de uso vuelven cada vez menos: la señal de unidades que salieron de fábrica con un defecto.";
    plainWaSteady: "The returns so far cannot tell whether units come back more, less or just as often as they get older. That matters, because the answer changes how many are still to come.", "Las devoluciones hasta ahora no permiten saber si las unidades vuelven más, menos o igual conforme envejecen. Eso importa, porque la respuesta cambia cuántas están por venir.";
    plainWaConstant: "This forecast takes units to come back at the same pace whatever their age. If yours wear out, it will promise too few returns later on.", "Este pronóstico supone que las unidades vuelven al mismo ritmo sin importar su edad. Si las tuyas se desgastan, prometerá muy pocas devoluciones más adelante.";
    plainWaGiven: "How long units last was not worked out from these returns: you gave it.", "Cuánto duran las unidades no se calculó con estas devoluciones: tú lo diste.";
    plainWaGivenFits: "It expects about {expected} returns by now, and {returned} came back, no further from it than luck allows.", "Espera unas {expected} devoluciones hasta hoy y volvieron {returned}, no más lejos de lo que permite la suerte.";
    plainWaGivenHigh: "It expects about {expected} returns by now, and {returned} came back, more than luck explains. The units are lasting less than you said, so the forecast here is too low.", "Espera unas {expected} devoluciones hasta hoy y volvieron {returned}, más de lo que explica la suerte. Las unidades están durando menos de lo que dijiste, así que este pronóstico se queda corto.";
    plainWaGivenLow: "It expects about {expected} returns by now, and {returned} came back, fewer than luck explains. The units are lasting longer than you said, or some returns have not been counted yet.", "Espera unas {expected} devoluciones hasta hoy y volvieron {returned}, menos de lo que explica la suerte. Las unidades están durando más de lo que dijiste, o faltan devoluciones por contar.";
    plainWaWarranty: "By the end of a warranty of {length} {unit}, about {share}% of the units are expected back: some {units} of those shipped so far.", "Al terminar una garantía de {length} {unit}, se espera de vuelta cerca del {share}% de las unidades: unas {units} de las enviadas hasta ahora.";
    plainWaByAge: "By the time they are {length} {unit} old, about {share}% of the units are expected back: some {units} of those shipped so far.", "Para cuando tengan {length} {unit}, se espera de vuelta cerca del {share}% de las unidades: unas {units} de las enviadas hasta ahora.";
    plainWaWithinRange: "These returns would fit anything from {lower}% to {upper}% nearly as well.", "Estas devoluciones encajarían casi igual de bien con cualquier valor entre {lower}% y {upper}%.";
    plainWaBeyond: "No unit is that old yet. The oldest have {oldest} {unit}, so that figure is a guess past what has been seen.", "Ninguna unidad es tan vieja todavía. Las más viejas tienen {oldest} {unit}, así que esa cifra es una conjetura más allá de lo que se ha visto.";
    plainWaForecast: "In {periods} more {unit}, expect about {total} more returns, most likely between {lower} and {upper}.", "En {periods} {unit} más, espera unas {total} devoluciones más, muy probablemente entre {lower} y {upper}.";
    plainWaForecastNone: "In {periods} more {unit}, hardly any more returns are expected.", "En {periods} {unit} más, casi no se esperan más devoluciones.";
    plainWaShipping: "That counts the {units} units you plan to ship meanwhile.", "Eso cuenta las {units} unidades que piensas enviar mientras tanto.";
    plainWaSure: "A range worked out this way holds the true count about {share} times.", "Un rango calculado así contiene el conteo verdadero unas {share} veces.";
    plainWaSureBoth: "It is wide because it allows for luck and for how little a few returns say about the ages still ahead.", "Es ancho porque tiene en cuenta la suerte y lo poco que unas cuantas devoluciones dicen de las edades que faltan.";
    plainWaSureLuck: "It allows for luck only, and takes the life you gave as exact.", "Solo tiene en cuenta la suerte, y toma como exacta la vida que diste.";
    plainWaCost: "At {each} a return, that is about {total}; to be on the safe side, set aside {upper}.", "A {each} por devolución, eso es cerca de {total}; para ir a lo seguro, aparta {upper}.";
    plainWaFew: "With so few returns so far, take every figure here as a rough first guess.", "Con tan pocas devoluciones hasta ahora, toma cada cifra como una primera estimación burda.";
    plainWaNext: "Next: open a few of the units that came back and find out what failed, since one cause may explain most of them. Add each new period to the table and run this again. And look at how each new batch does at first: one that comes back faster than the others points to a problem in the days it was made.", "Siguiente paso: abre algunas de las unidades que volvieron y averigua qué falló, porque una sola causa puede explicar la mayoría. Agrega cada periodo nuevo a la tabla y repite esto. Y mira cómo empieza cada lote nuevo: uno que vuelve más rápido que los demás apunta a un problema en los días en que se fabricó.";

    // The details.
    detailsWaData: "The returns are interval-censored lives, failed in (a − 1, a] or between the ages given, and the {running} units not returned are right-censored at the age they have reached. ln L = Σ r·ln[F(b) − F(a)] + Σ n·ln[1 − F(t)].", "Las devoluciones son vidas censuradas por intervalo, con falla en (a − 1, a] o entre las edades dadas, y las {running} unidades no devueltas están censuradas por la derecha a la edad que han alcanzado. ln L = Σ r·ln[F(b) − F(a)] + Σ n·ln[1 − F(t)].";
    detailsWaFit: "The maximum, found by Newton's method on a concave form of ln L, is {value}. The limits come from the inverse of the observed information: on ln for what must be above 0, on z = (ln t − μ)/σ for the share returned.", "El máximo, hallado por el método de Newton sobre una forma cóncava de ln L, es {value}. Los límites salen de la inversa de la información observada: en ln para lo que debe ser mayor que 0, en z = (ln t − μ)/σ para la proporción devuelta.";
    detailsWaShape: "The shape's {level}% interval, {lower} to {upper}, holds 1, a constant hazard, so an exponential fits these returns too.", "El intervalo de {level}% de la forma, de {lower} a {upper}, contiene 1, una tasa de falla constante, así que una exponencial también se ajusta a estas devoluciones.";
    detailsWaShapeOff: "The shape's {level}% interval, {lower} to {upper}, leaves out 1, a constant hazard.", "El intervalo de {level}% de la forma, de {lower} a {upper}, deja fuera 1, una tasa de falla constante.";
    detailsWaGiven: "The parameters are taken as exact, so nothing here counts their uncertainty. Expected so far: {expected}, with {level}% Poisson limits {lower} to {upper}.", "Los parámetros se toman como exactos, así que nada aquí cuenta su incertidumbre. Esperadas hasta ahora: {expected}, con límites de Poisson de {level}% de {lower} a {upper}.";
    detailsWaExpected: "Expected so far: Σ N·F(age reached) = {expected} against {returned} returned. A fitted distribution always comes close to it; compare the rates by age for lack of fit.", "Esperadas hasta ahora: Σ N·F(edad alcanzada) = {expected} contra {returned} devueltas. Una distribución ajustada siempre queda cerca; compara las tasas por edad para ver si el ajuste falla.";
    detailsWaForecast: "Returns by D periods from now: s = Σ n·[1 − R(t + D)/R(t)] + Σ d·[1 − R(D + 1 − j)], over the units n in use at each age t and the units d to be shipped in period j. For D = {periods}, s = {total}, with a standard error of {se} from the fit (delta method).", "Devoluciones de aquí a D periodos: s = Σ n·[1 − R(t + D)/R(t)] + Σ d·[1 − R(D + 1 − j)], sobre las unidades n en uso a cada edad t y las unidades d por enviar en el periodo j. Para D = {periods}, s = {total}, con un error estándar de {se} por el ajuste (método delta).";
    detailsWaForecastGiven: "Returns by D periods from now: s = Σ n·[1 − R(t + D)/R(t)] + Σ d·[1 − R(D + 1 − j)], over the units n in use at each age t and the units d to be shipped in period j. For D = {periods}, s = {total}.", "Devoluciones de aquí a D periodos: s = Σ n·[1 − R(t + D)/R(t)] + Σ d·[1 − R(D + 1 − j)], sobre las unidades n en uso a cada edad t y las unidades d por enviar en el periodo j. Para D = {periods}, s = {total}.";
    detailsWaLimits: "Poisson limits, ½χ²(α/2; 2s) to ½χ²(1 − α/2; 2(s + 1)), here {lower} to {upper}, are the ones common quality software gives; they take the fit as exact. StatLab's own limits widen the count's spread by c = 1 + v/s = {spread}, v the variance of s from the fit, and are c times the Poisson limits at s/c: {wideLower} to {wideUpper}. In simulated fleets of six batches and about 36 returns, the wider ones held the returns of the next three periods in about 96% of the fleets and the Poisson ones in about 70%.", "Los límites de Poisson, ½χ²(α/2; 2s) a ½χ²(1 − α/2; 2(s + 1)), aquí de {lower} a {upper}, son los que da el software de calidad habitual; toman el ajuste como exacto. Los límites propios de StatLab ensanchan la dispersión del conteo por c = 1 + v/s = {spread}, con v la varianza de s por el ajuste, y son c veces los límites de Poisson en s/c: de {wideLower} a {wideUpper}. En flotas simuladas de seis lotes y unas 36 devoluciones, los más anchos contuvieron las devoluciones de los tres periodos siguientes en cerca del 96% de las flotas, y los de Poisson en cerca del 70%.";
    detailsWaLimitsGiven: "Limits: the exact ones of a Poisson count, ½χ²(α/2; 2s) to ½χ²(1 − α/2; 2(s + 1)): {lower} to {upper}.", "Límites: los exactos de un conteo de Poisson, ½χ²(α/2; 2s) a ½χ²(1 − α/2; 2(s + 1)): de {lower} a {upper}.";
    detailsWaWarranty: "No unit goes past the warranty: units older than it are censored at its end, returns after it are left out of the fit, and R(t + D) stops at R(L). Common quality software fits the ages as they are given.", "Ninguna unidad pasa de la garantía: las unidades más viejas se censuran a su término, las devoluciones posteriores quedan fuera del ajuste, y R(t + D) se detiene en R(L). El software de calidad habitual ajusta las edades tal como se dan.";
    detailsWaAssume: "Assumes the units fail independently, by one life distribution for every batch, that age in use counts from the shipment, and that every return is in the table. A sales lag, late reports or a batch of its own break it.", "Supone que las unidades fallan de manera independiente, con una misma distribución de vida para todos los lotes, que la edad en uso se cuenta desde el envío y que todas las devoluciones están en la tabla. Un retraso en la venta, reportes tardíos o un lote distinto lo rompen.";
    detailsWaReference: "Lawless, Statistical Models and Methods for Lifetime Data (2nd ed., 2003), ch. 4; Meeker and Escobar, Statistical Methods for Reliability Data (1998), ch. 7 and 12.", "Lawless, Statistical Models and Methods for Lifetime Data (2.ª ed., 2003), cap. 4; Meeker y Escobar, Statistical Methods for Reliability Data (1998), caps. 7 y 12.";
}

/// The word for so many periods: one or several.
fn unit_of(meta: &Value, several: bool) -> Value {
    let (one, many) = match meta["unit"].as_str() {
        Some("month") => ("waMonth", "waMonths"),
        Some("week") => ("waWeek", "waWeeks"),
        Some("day") => ("waDay", "waDays"),
        Some("quarter") => ("waQuarter", "waQuarters"),
        Some("year") => ("waYear", "waYears"),
        _ => ("waPeriodOne", "waPeriods"),
    };
    p(if several { many } else { one })
}

/// The periods' word for a heading.
pub fn units(meta: &Value) -> Value {
    unit_of(meta, true)
}

fn n(format: &str, value: &Value) -> Value {
    if value.is_number() { num(format, value.as_f64().unwrap_or(f64::NAN)) } else { json!("–") }
}

fn hundred(value: &Value) -> Value {
    num("sig3", 100.0 * value.as_f64().unwrap_or(f64::NAN))
}

fn family(meta: &Value) -> Value {
    p(match meta["family"].as_str() {
        Some("exponential") => "waExponential",
        Some("lognormal") => "waLognormal",
        Some("loglogistic") => "waLoglogistic",
        _ => "waWeibull",
    })
}

/// The readings under the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let given = meta["given"].as_bool() == Some(true);
    let returned = n("count", &value["returned"]);
    let mut out = Vec::new();
    if meta["layout"].as_str() == Some("triangle") {
        out.push(m("waReadTriangle", &[("batches", num("count", value["suspended"].as_array().map_or(0, Vec::len) as f64))]));
    }
    if given {
        out.push(m("waReadGiven", &[("family", family(meta))]));
        let back = value["returned"].as_f64().unwrap_or(0.0);
        let limit = |key: &str| value["expected"][key].as_f64().unwrap_or(f64::NAN);
        if back < limit("lower") || back > limit("upper") {
            out.push(m(
                "waReadGivenOff",
                &[("returned", returned.clone()), ("lower", num("sig4", limit("lower"))), ("upper", num("sig4", limit("upper")))],
            ));
        }
    } else {
        out.push(m("waReadFit", &[("family", family(meta)), ("returned", returned.clone()), ("running", n("count", &value["running"]))]));
    }
    if let Some(row) = value["within"].as_array().and_then(|rows| rows.first()) {
        let age = row["age"].as_f64().unwrap_or(f64::NAN);
        let (length, unit, share) =
            (("length", num("number", age)), ("unit", unit_of(meta, age != 1.0)), ("share", hundred(&row["share"])));
        out.push(if given {
            m("waReadWithinGiven", &[length, unit, share])
        } else {
            let (lower, upper) = (("lower", hundred(&row["lower"])), ("upper", hundred(&row["upper"])));
            m("waReadWithin", &[length, unit, share, lower, upper, ("level", num("number", meta["level"].as_f64().unwrap_or(f64::NAN)))])
        });
    }
    if let Some(length) = meta["warranty"].as_f64() {
        out.push(m("waReadWarranty", &[("length", num("number", length)), ("unit", unit_of(meta, length != 1.0))]));
    }
    if value["forecast"].as_array().is_some_and(|rows| !rows.is_empty()) {
        out.push(if given { p("waReadLimitsGiven") } else { m("waReadLimits", &[("returned", returned)]) });
    }
    out
}

/// In plain words and The details.
pub fn warranty_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let given = meta["given"].as_bool() == Some(true);
    let level = meta["level"].as_f64().unwrap_or(f64::NAN);
    let units = n("count", &value["units"]);
    let back = value["returned"].as_f64().unwrap_or(0.0);
    let returned = n("count", &value["returned"]);
    let mut opening = vec![if back == 0.0 {
        m("plainWaSoFarNone", &[("units", units)])
    } else if back == 1.0 {
        m("plainWaSoFarOne", &[("units", units)])
    } else {
        m("plainWaSoFar", &[("units", units), ("returned", returned.clone())])
    }];
    if value["late"].as_f64().is_some_and(|late| late > 0.0) {
        opening.push(m("plainWaLate", &[("late", n("count", &value["late"]))]));
    }
    let mut plain = vec![join(opening)];

    // Whether the units come back more or less as they age.
    let shape = value["parameters"].as_array().and_then(|rows| rows.iter().find(|row| row["name"] == "shape"));
    let end = |key: &str| shape.and_then(|row| row[key].as_f64()).unwrap_or(f64::NAN);
    let mut ageing = Vec::new();
    if given {
        ageing.push(p("plainWaGiven"));
        let expected = value["expected"]["value"].as_f64().unwrap_or(f64::NAN);
        let limit = |key: &str| value["expected"][key].as_f64().unwrap_or(f64::NAN);
        let key = if back > limit("upper") {
            "plainWaGivenHigh"
        } else if back < limit("lower") {
            "plainWaGivenLow"
        } else {
            "plainWaGivenFits"
        };
        ageing.push(m(key, &[("expected", num("sig3", expected)), ("returned", returned.clone())]));
    } else if meta["family"].as_str() == Some("exponential") {
        ageing.push(p("plainWaConstant"));
    } else if shape.is_some() {
        ageing.push(p(if end("lower") > 1.0 {
            "plainWaOlder"
        } else if end("upper") < 1.0 {
            "plainWaYounger"
        } else {
            "plainWaSteady"
        }));
    }
    if !ageing.is_empty() {
        plain.push(join(ageing));
    }

    // The share back by the warranty's end, or by the first age asked.
    let oldest = value["suspended"].as_array().and_then(|rows| rows.last()).and_then(|row| row[0].as_f64()).unwrap_or(f64::NAN);
    if let Some(row) = value["within"].as_array().and_then(|rows| rows.first()) {
        let age = row["age"].as_f64().unwrap_or(f64::NAN);
        let mut told = vec![m(
            if meta["warranty"].is_number() { "plainWaWarranty" } else { "plainWaByAge" },
            &[
                ("length", num("number", age)),
                ("unit", unit_of(meta, age != 1.0)),
                ("share", hundred(&row["share"])),
                ("units", n("sig3", &row["units"])),
            ],
        )];
        if !given {
            told.push(m("plainWaWithinRange", &[("lower", hundred(&row["lower"])), ("upper", hundred(&row["upper"]))]));
        }
        if age > oldest {
            told.push(m("plainWaBeyond", &[("oldest", num("number", oldest)), ("unit", unit_of(meta, oldest != 1.0))]));
        }
        plain.push(join(told));
    }

    // To come.
    let last = value["forecast"].as_array().and_then(|rows| rows.last());
    if let Some(last) = last {
        let periods = last["period"].as_f64().unwrap_or(f64::NAN);
        let total = last["cumulative"].as_f64().unwrap_or(f64::NAN);
        let ahead = [("periods", num("count", periods)), ("unit", unit_of(meta, periods != 1.0))];
        let mut told = Vec::new();
        if total < 0.5 {
            told.push(m("plainWaForecastNone", &ahead));
        } else {
            let whole = |v: &Value, up: bool| {
                let v = v.as_f64().unwrap_or(f64::NAN);
                num(
                    "sig3",
                    if v >= 1000.0 {
                        v
                    } else if up {
                        v.ceil()
                    } else {
                        v.floor()
                    },
                )
            };
            let [periods, unit] = ahead;
            told.push(m(
                "plainWaForecast",
                &[
                    periods,
                    unit,
                    ("total", num("sig3", if total < 1000.0 { total.round().max(1.0) } else { total })),
                    ("lower", whole(&last["wideLower"], false)),
                    ("upper", whole(&last["wideUpper"], true)),
                ],
            ));
        }
        let shipping: f64 = value["forecast"].as_array().map_or(0.0, |rows| rows.iter().filter_map(|row| row["production"].as_f64()).sum());
        if shipping > 0.0 {
            told.push(m("plainWaShipping", &[("units", num("count", shipping))]));
        }
        if total >= 0.5 {
            told.push(m("plainWaSure", &[("share", share(level / 100.0))]));
            told.push(p(if given { "plainWaSureLuck" } else { "plainWaSureBoth" }));
        }
        if let Some(cost) = meta["cost"].as_f64()
            && total >= 0.5
        {
            told.push(m(
                "plainWaCost",
                &[("each", num("number", cost)), ("total", n("sig3", &last["cost"])), ("upper", n("sig3", &last["costUpper"]))],
            ));
        }
        plain.push(join(told));
    }
    if !given && back < 10.0 {
        plain.push(p("plainWaFew"));
    }
    plain.push(p("plainWaNext"));

    let mut details = vec![m("detailsWaData", &[("running", n("count", &value["running"]))])];
    let expected = [
        ("expected", n("sig6", &value["expected"]["value"])),
        ("returned", returned),
        ("level", num("number", level)),
        ("lower", n("sig6", &value["expected"]["lower"])),
        ("upper", n("sig6", &value["expected"]["upper"])),
    ];
    if given {
        let [e, _, l, lower, upper] = expected;
        details.push(m("detailsWaGiven", &[e, l, lower, upper]));
    } else {
        details.push(m("detailsWaFit", &[("value", n("sig6", &value["logLikelihood"]))]));
        if shape.is_some() {
            let key = if end("lower") <= 1.0 && end("upper") >= 1.0 { "detailsWaShape" } else { "detailsWaShapeOff" };
            details.push(m(
                key,
                &[("level", num("number", level)), ("lower", num("sig4", end("lower"))), ("upper", num("sig4", end("upper")))],
            ));
        }
        let [e, r, ..] = expected;
        details.push(m("detailsWaExpected", &[e, r]));
    }
    if meta["warranty"].is_number() {
        details.push(p("detailsWaWarranty"));
    }
    if let Some(last) = last {
        let (periods, total) = (n("count", &last["period"]), n("sig6", &last["cumulative"]));
        let (lower, upper) = (n("sig6", &last["lower"]), n("sig6", &last["upper"]));
        if given {
            details.push(m("detailsWaForecastGiven", &[("periods", periods), ("total", total)]));
            details.push(m("detailsWaLimitsGiven", &[("lower", lower), ("upper", upper)]));
        } else {
            details.push(m("detailsWaForecast", &[("periods", periods), ("total", total), ("se", n("sig4", &last["se"]))]));
            let (s, se) = (last["cumulative"].as_f64().unwrap_or(f64::NAN), last["se"].as_f64().unwrap_or(f64::NAN));
            details.push(m(
                "detailsWaLimits",
                &[
                    ("lower", lower),
                    ("upper", upper),
                    ("spread", if s > 0.0 { num("sig4", 1.0 + se * se / s) } else { json!("1") }),
                    ("wideLower", n("sig6", &last["wideLower"])),
                    ("wideUpper", n("sig6", &last["wideUpper"])),
                ],
            ));
        }
    }
    details.push(p("detailsWaAssume"));
    details.push(p("detailsWaReference"));
    (plain, details)
}
