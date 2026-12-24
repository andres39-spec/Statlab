//! In plain words and The details for the attribute gage study (analytic method, P3), with the
//! words of its tables, readings, plots and glossary.

use serde_json::{Value, json};

use super::{join, m, num, p};

/// The level the bias test is read at.
pub const ALPHA: f64 = 0.05;
/// The parts accepted some of the time but not every time that the manual asks for.
pub const LEAST_INNER: u64 = 6;
/// The R² below which the parts' normal scores are said to follow the line poorly.
pub const GOOD_FIT: f64 = 0.9;

words! {
    // Tables, readings, plots and glossary.
    gageAgPartsCaption: "Parts and their acceptances", "Piezas y sus aceptaciones";
    gageAgAccepted: "Accepted", "Aceptadas";
    gageAgTrials: "Trials", "Ensayos";
    gageAgProportion: "Proportion", "Proporción";
    gageAgAdjusted: "Adjusted Pa′", "Pa′ ajustada";
    gageAgZ: "z = Φ⁻¹(Pa′)", "z = Φ⁻¹(Pa′)";
    gageAgFitCaption: "Fitted line: z against the reference value", "Recta ajustada: z frente al valor de referencia";
    gageAgIntercept: "Intercept", "Ordenada";
    gageAgSlope: "Slope", "Pendiente";
    gageAgRSq: "R-sq (%)", "R-cuad. (%)";
    gageAgS: "S", "S";
    gageAgBiasCaption: "Bias and repeatability", "Sesgo y repetibilidad";
    gageAgBias: "Bias", "Sesgo";
    gageAgPre: "Pre-adjusted repeatability", "Repetibilidad sin ajustar";
    gageAgRepeat: "Repeatability", "Repetibilidad";
    gageAg005: "Accepted 0.5% of the time at", "Aceptada el 0.5% de las veces en";
    gageAgSwitch: "Accepted half the time at", "Aceptada la mitad de las veces en";
    gageAg995: "Accepted 99.5% of the time at", "Aceptada el 99.5% de las veces en";
    gageAgAtLimit: "Accepted at the limit (%)", "Aceptada en el límite (%)";
    gageAgTestCaption: "Test of bias = 0", "Prueba de sesgo = 0";
    gageAgMethod: "Method", "Método";
    gageAgAiag: "AIAG", "AIAG";
    gageAgRegression: "Regression", "Regresión";
    gageAgT: "T", "T";
    gageAgDf: "DF", "GL";
    gageAgP: "P", "P";
    gageAgBiasShown: "Bias = {bias} with p-value {p}, below 0.05: the gauge is biased.", "Sesgo = {bias} con valor p {p}, menor que 0.05: el calibre tiene sesgo.";
    gageAgBiasNone: "Bias = {bias} with p-value {p}, not below 0.05: no evidence of a bias.", "Sesgo = {bias} con valor p {p}, no menor que 0.05: no hay evidencia de sesgo.";
    gageAgNotReady: "The AIAG test of the bias needs the manual's design: 20 trials a part, exactly 6 parts accepted between 1 and 19 times, and one part each never and always accepted. Choose the regression method to test this study's bias.", "La prueba AIAG del sesgo necesita el diseño del manual: 20 ensayos por pieza, exactamente 6 piezas aceptadas entre 1 y 19 veces, y una pieza nunca y otra siempre aceptada. Elige el método de regresión para probar el sesgo de este estudio.";
    gageAgNoScatter: "The parts' normal scores lie exactly on the line, so the regression test of the bias cannot be worked out.", "Las puntuaciones normales de las piezas caen exactamente sobre la recta, así que no se puede calcular la prueba de regresión del sesgo.";
    gageAgFallingLower: "The parts are accepted less often as their reference value rises, which a gauge at a lower limit should not do: check the limit chosen.", "Las piezas se aceptan menos a medida que sube su valor de referencia, lo que un calibre en un límite inferior no debería hacer: revisa el límite elegido.";
    gageAgRisingUpper: "The parts are accepted more often as their reference value rises, which a gauge at an upper limit should not do: check the limit chosen.", "Las piezas se aceptan más a medida que sube su valor de referencia, lo que un calibre en un límite superior no debería hacer: revisa el límite elegido.";
    gageAgFewParts: "Only {inner} parts were accepted some of the time but not every time; the manual asks for at least 6, so the line rests on few points.", "Solo {inner} piezas se aceptaron algunas veces pero no siempre; el manual pide al menos 6, así que la recta se apoya en pocos puntos.";
    gageAgScoresTitle: "Normal scores of the acceptances of {name}", "Puntuaciones normales de las aceptaciones de {name}";
    gageAgScoresY: "z = Φ⁻¹(Pa′)", "z = Φ⁻¹(Pa′)";
    gageAgFittedLine: "Fitted line", "Recta ajustada";
    gageAgScoresKey: "Each dot is a part on the line: its share of acceptances, moved half a count toward one half, as a normal score. If the gauge's verdicts follow a normal curve, the dots lie along the line.", "Cada punto es una pieza de la recta: su proporción de aceptaciones, movida media cuenta hacia un medio, como puntuación normal. Si los veredictos del calibre siguen una curva normal, los puntos quedan sobre la recta.";
    gageAgCurveTitle: "Gauge performance curve of {name}", "Curva de desempeño del calibre de {name}";
    gageAgCurveY: "Probability of acceptance", "Probabilidad de aceptación";
    gageAgCurveFit: "Fitted curve", "Curva ajustada";
    gageAgLowerLimit: "Lower limit", "Límite inferior";
    gageAgUpperLimit: "Upper limit", "Límite superior";
    gageAgHalf: "Accepted half the time", "Aceptada la mitad de las veces";
    gageAgCurveKey: "The curve is the chance that the gauge accepts a part of each reference value; the dots are each part's share of acceptances, and the dashed line is the limit. A perfect gauge would step from 0 to 1 right at the limit.", "La curva es la probabilidad de que el calibre acepte una pieza de cada valor de referencia; los puntos son la proporción de aceptaciones de cada pieza, y la línea punteada es el límite. Un calibre perfecto saltaría de 0 a 1 justo en el límite.";
    gageAgRepeatTerm: "Repeatability", "Repetibilidad";
    gageAgCurveTerm: "Gauge performance curve", "Curva de desempeño del calibre";
    glossaryGageAgBias: "the limit less the reference value the gauge accepts half the time; positive when the gauge reads high, so that it accepts parts just past a lower limit.", "el límite menos el valor de referencia que el calibre acepta la mitad de las veces; positivo cuando el calibre mide de más, de modo que acepta piezas justo por debajo de un límite inferior.";
    glossaryGageAgRepeat: "the width of the gray zone where the gauge's verdict is uncertain, from 0.5% to 99.5% acceptance on the fitted curve, divided by the manual's adjustment factor 1.08.", "el ancho de la zona gris donde el veredicto del calibre es incierto, de 0.5% a 99.5% de aceptación en la curva ajustada, dividido entre el factor de ajuste del manual, 1.08.";
    glossaryGageAgCurve: "the chance of acceptance against the part's true value, Φ(a + b·x) from the fitted line; it shows where and how sharply the gauge switches.", "la probabilidad de aceptación frente al valor verdadero de la pieza, Φ(a + b·x) de la recta ajustada; muestra dónde y con qué nitidez cambia el calibre.";

    // In plain words.
    plainAgAsk: "You asked how well a pass or fail gauge decides at the {side} limit of {limit}: {k} parts ({part}) whose true values ({reference}) were known, from {low} to {high}, were each checked {trials} times ({measurement}).", "Preguntaste qué tan bien decide un calibre de pasa o no pasa en el límite {side} de {limit}: {k} piezas ({part}) cuyos valores verdaderos ({reference}) se conocían, de {low} a {high}, se revisaron {trials} veces cada una ({measurement}).";
    plainAgAskMixed: "You asked how well a pass or fail gauge decides at the {side} limit of {limit}: {k} parts ({part}) whose true values ({reference}) were known, from {low} to {high}, were each checked between {least} and {most} times ({measurement}).", "Preguntaste qué tan bien decide un calibre de pasa o no pasa en el límite {side} de {limit}: {k} piezas ({part}) cuyos valores verdaderos ({reference}) se conocían, de {low} a {high}, se revisaron entre {least} y {most} veces cada una ({measurement}).";
    plainAgLower: "lower", "inferior";
    plainAgUpper: "upper", "superior";
    plainAgSwitch: "A gauge like this does not switch sharply: near the limit it passes the same part some times and fails it others. This one passes a part half the time at {switch}, and a part exactly at the limit {atLimit}% of the time.", "Un calibre así no cambia de golpe: cerca del límite pasa la misma pieza unas veces y la rechaza otras. Este pasa una pieza la mitad de las veces en {switch}, y una pieza justo en el límite el {atLimit}% de las veces.";
    plainAgPassesBad: "Its switch point sits {gap} past the limit, on the side of the bad parts, so it lets through some parts just outside the limit; that gap is the gauge's bias.", "Su punto de cambio queda {gap} más allá del límite, del lado de las piezas malas, así que deja pasar algunas piezas justo fuera del límite; esa diferencia es el sesgo del calibre.";
    plainAgFailsGood: "Its switch point sits {gap} inside the limit, on the side of the good parts, so it fails some good parts just inside the limit; that gap is the gauge's bias.", "Su punto de cambio queda {gap} antes del límite, del lado de las piezas buenas, así que rechaza algunas piezas buenas justo dentro del límite; esa diferencia es el sesgo del calibre.";
    plainAgOnLimit: "Its switch point sits right at the limit, so it has no bias.", "Su punto de cambio queda justo en el límite, así que no tiene sesgo.";
    plainAgReal: "That gap is more than luck in a study of this size would explain, so the data give good reason to conclude the gauge is off.", "Esa diferencia es más de lo que el azar en un estudio de este tamaño explicaría, así que los datos dan buenas razones para concluir que el calibre está desviado.";
    plainAgNoise: "That gap is within what luck in a study of this size can explain, so there is no clear sign the gauge is off.", "Esa diferencia cabe en lo que el azar en un estudio de este tamaño puede explicar, así que no hay señal clara de que el calibre esté desviado.";
    plainAgUntested: "This study is not laid out the way the usual check of that gap needs, so whether it could be luck is not judged here.", "Este estudio no está armado como lo necesita la revisión usual de esa diferencia, así que aquí no se juzga si podría ser azar.";
    plainAgZone: "Between {from} and {to} the gauge's verdict is uncertain: parts on one side of that zone are almost always failed, and on the other almost always passed. The zone is {width} wide; scaled down by the manual's factor, that gives the gauge's repeatability, {repeat}, how much its verdicts disagree when it checks the same part again.", "Entre {from} y {to} el veredicto del calibre es incierto: las piezas de un lado de esa zona casi siempre se rechazan, y las del otro casi siempre pasan. La zona mide {width} de ancho; reducida por el factor del manual, da la repetibilidad del calibre, {repeat}, cuánto discrepan sus veredictos cuando revisa la misma pieza otra vez.";
    plainAgPoorFit: "The parts' shares of acceptances do not follow the smooth S-shaped curve the method assumes very closely, so read these numbers with care.", "Las proporciones de aceptación de las piezas no siguen muy de cerca la curva suave en forma de S que supone el método, así que lee estos números con cuidado.";
    plainAgWrongWay: "The parts were accepted less often as they moved to the good side of the limit, the opposite of what this gauge should do: check that the right limit was chosen.", "Las piezas se aceptaron menos a medida que se movían al lado bueno del límite, lo contrario de lo que este calibre debería hacer: revisa que se eligió el límite correcto.";
    plainAgFew: "Only {inner} parts got mixed verdicts, fewer than the 6 the usual method asks for, so the curve rests on few parts.", "Solo {inner} piezas recibieron veredictos mixtos, menos que las 6 que pide el método usual, así que la curva se apoya en pocas piezas.";
    plainAgNextPassesBad: "Next: reset the gauge so that it switches at the limit or a little inside it, then repeat this study; until then, measure parts near the limit with an instrument that gives a number.", "Siguiente paso: ajusta el calibre para que cambie en el límite o un poco antes, y repite este estudio; mientras tanto, mide las piezas cerca del límite con un instrumento que dé un número.";
    plainAgNextFailsGood: "Next: reset the gauge so that it switches at the limit, then repeat this study; until then it fails some good parts near the limit, which costs scrap or rework.", "Siguiente paso: ajusta el calibre para que cambie en el límite, y repite este estudio; mientras tanto rechaza algunas piezas buenas cerca del límite, lo que cuesta desperdicio o retrabajo.";
    plainAgNextWrongWay: "Next: check that the right limit was chosen and run the analysis again; until then these numbers do not say whether the gauge passes bad parts or fails good ones.", "Siguiente paso: revisa que se eligió el límite correcto y vuelve a hacer el análisis; mientras tanto estos números no dicen si el calibre deja pasar piezas malas o rechaza piezas buenas.";
    plainAgNextOk: "Next: the gauge switches close enough to the limit; keep its uncertain zone in mind, and measure parts that fall inside it with an instrument that gives a number.", "Siguiente paso: el calibre cambia lo bastante cerca del límite; ten presente su zona incierta, y mide las piezas que caen en ella con un instrumento que dé un número.";
    plainAgNextUntested: "Next: to judge whether the gap is real, lay the study out as the usual method asks (20 checks of each part, with 6 parts getting mixed verdicts), or choose the regression method.", "Siguiente paso: para juzgar si la diferencia es real, arma el estudio como lo pide el método usual (20 revisiones de cada pieza, con 6 piezas con veredictos mixtos), o elige el método de regresión.";

    // The details.
    detailsAgFit: "Attribute gage study, analytic method: each part's proportion of acceptances is moved half a count toward 0.5, Pa′ = (a ± 0.5)/m, and z = Φ⁻¹(Pa′) is regressed on the reference value by least squares over {points} parts ({inner} accepted some of the time but not every time, with the nearest part never and always accepted): z = {a} + {b} × reference, R² = {r2}%.", "Estudio de calibre por atributos, método analítico: la proporción de aceptaciones de cada pieza se mueve media cuenta hacia 0.5, Pa′ = (a ± 0.5)/m, y z = Φ⁻¹(Pa′) se ajusta por mínimos cuadrados sobre el valor de referencia en {points} piezas ({inner} aceptadas algunas veces pero no siempre, con la pieza más cercana nunca y siempre aceptada): z = {a} + {b} × referencia, R² = {r2}%.";
    detailsAgBias: "Bias = limit + a/b = {limit} − {switch} = {bias}; pre-adjusted repeatability = |x(Pa = 0.995) − x(Pa = 0.005)| = |{at995} − {at005}| = {pre}, and repeatability = {pre}/1.08 = {repeat}. At the limit, Φ(a + b × {limit}) = {atLimit}.", "Sesgo = límite + a/b = {limit} − {switch} = {bias}; repetibilidad sin ajustar = |x(Pa = 0.995) − x(Pa = 0.005)| = |{at995} − {at005}| = {pre}, y repetibilidad = {pre}/1.08 = {repeat}. En el límite, Φ(a + b × {limit}) = {atLimit}.";
    detailsAgAiag: "AIAG test of bias = 0: t = 31.3 × |bias|/repeatability = {t} on {df} degrees of freedom, p = {p}. The constants 31.3 and 1.08 come from the manual's simulations for its design: 20 trials a part, 6 parts accepted between 1 and 19 times, one never and one always.", "Prueba AIAG de sesgo = 0: t = 31.3 × |sesgo|/repetibilidad = {t} con {df} grados de libertad, p = {p}. Las constantes 31.3 y 1.08 vienen de las simulaciones del manual para su diseño: 20 ensayos por pieza, 6 piezas aceptadas entre 1 y 19 veces, una nunca y otra siempre.";
    detailsAgRegression: "Regression test of bias = 0: t = (a + b × L)/(s × √(1/K + (L − x̄)²/Sxx)) = {t} on K − 2 = {df} degrees of freedom, with s = {s} over the line's K = {points} points, p = {p}.", "Prueba de regresión de sesgo = 0: t = (a + b × L)/(s × √(1/K + (L − x̄)²/Sxx)) = {t} con K − 2 = {df} grados de libertad, con s = {s} sobre los K = {points} puntos de la recta, p = {p}.";
    detailsAgNotReady: "The AIAG test is not given: it needs 20 trials a part, exactly 6 parts accepted between 1 and 19 times and one part each never and always accepted, and this study has {inner} parts accepted some of the time on a line of {points} points.", "La prueba AIAG no se da: necesita 20 ensayos por pieza, exactamente 6 piezas aceptadas entre 1 y 19 veces y una pieza nunca y otra siempre aceptada, y este estudio tiene {inner} piezas aceptadas algunas veces en una recta de {points} puntos.";
    detailsAgNoScatter: "The points lie on the line exactly (s = 0), so the regression test cannot be worked out.", "Los puntos caen exactamente sobre la recta (s = 0), así que no se puede calcular la prueba de regresión.";
    detailsAgReference: "The method is the analytic method of AIAG's Measurement Systems Analysis (4th ed., 2010) for attribute gages; parts never or always accepted beyond the nearest one at each end are left out of the line.", "El método es el método analítico del manual Measurement Systems Analysis de AIAG (4.ª ed., 2010) para calibres por atributos; las piezas nunca o siempre aceptadas más allá de la más cercana en cada extremo quedan fuera de la recta.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// The attribute gage study.
pub fn story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let count = |n: f64| num("count", n);
    let sig = |x: f64| num("sig5", x);
    let at = |x: f64| num("sig6", x);
    let lower = meta["side"].as_str() != Some("upper");
    let limit = f(&meta["limit"]).unwrap_or(f64::NAN);
    let parts: Vec<&Value> = value["parts"].as_array().into_iter().flatten().collect();
    let trials: Vec<f64> = parts.iter().filter_map(|part| f(&part["trials"])).collect();
    let (least, most) = trials.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &t| (lo.min(t), hi.max(t)));
    let low = parts.first().and_then(|part| f(&part["reference"])).unwrap_or(f64::NAN);
    let high = parts.last().and_then(|part| f(&part["reference"])).unwrap_or(f64::NAN);
    let bias = f(&value["bias"]).unwrap_or(f64::NAN);
    let switch = f(&value["switchPoint"]).unwrap_or(f64::NAN);
    let at_limit = f(&value["atLimit"]).unwrap_or(f64::NAN);
    let inner = f(&value["inner"]).unwrap_or(0.0);
    let points = f(&value["points"]).unwrap_or(0.0);
    let test = &value["test"];
    let test_p = f(&test["p"]);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let mut ask = vec![
        ("side", p(if lower { "plainAgLower" } else { "plainAgUpper" })),
        ("limit", at(limit)),
        ("k", count(parts.len() as f64)),
        ("part", json!(meta["part"].as_str().unwrap_or_default())),
        ("reference", json!(meta["reference"].as_str().unwrap_or_default())),
        ("low", at(low)),
        ("high", at(high)),
        ("measurement", json!(meta["measurement"].as_str().unwrap_or_default())),
    ];
    if least == most {
        ask.push(("trials", count(least)));
        plain.push(m("plainAgAsk", &ask));
    } else {
        ask.extend([("least", count(least)), ("most", count(most))]);
        plain.push(m("plainAgAskMixed", &ask));
    }
    // Where the gauge switches, and its bias.
    let mut said = vec![m("plainAgSwitch", &[("switch", at(switch)), ("atLimit", num("fixed1", 100.0 * at_limit))])];
    // A positive bias puts the switch point below the limit: past a lower limit (bad parts pass),
    // inside an upper one (good parts fail).
    let passes_bad = (lower && bias > 0.0) || (!lower && bias < 0.0);
    // Parts accepted less often on the good side: the limit chosen is likely the wrong one, so
    // which way the bias costs is not said, only the warning below.
    let wrong_way = value["rising"].as_bool() != Some(lower);
    if !wrong_way {
        said.push(if bias == 0.0 {
            p("plainAgOnLimit")
        } else {
            m(if passes_bad { "plainAgPassesBad" } else { "plainAgFailsGood" }, &[("gap", sig(bias.abs()))])
        });
    }
    if bias != 0.0 && !wrong_way {
        said.push(p(match test_p {
            Some(p_value) if p_value < ALPHA => "plainAgReal",
            Some(_) => "plainAgNoise",
            None => "plainAgUntested",
        }));
    }
    plain.push(join(said));
    // The gray zone.
    let (at005, at995) = (f(&value["at005"]).unwrap_or(f64::NAN), f(&value["at995"]).unwrap_or(f64::NAN));
    let pre = f(&value["preadjusted"]).unwrap_or(f64::NAN);
    let repeat = f(&value["repeatability"]).unwrap_or(f64::NAN);
    plain.push(m(
        "plainAgZone",
        &[("from", at(at005.min(at995))), ("to", at(at005.max(at995))), ("width", sig(pre)), ("repeat", sig(repeat))],
    ));
    // What may be wrong with the data.
    let r2 = f(&value["rSquared"]);
    let mut warnings = Vec::new();
    if wrong_way {
        warnings.push(p("plainAgWrongWay"));
    }
    if r2.is_some_and(|r2| r2 < GOOD_FIT) {
        warnings.push(p("plainAgPoorFit"));
    }
    if (inner as u64) < LEAST_INNER {
        warnings.push(m("plainAgFew", &[("inner", count(inner))]));
    }
    if !warnings.is_empty() {
        plain.push(join(warnings));
    }
    // What to do next.
    plain.push(p(match test_p {
        _ if wrong_way => "plainAgNextWrongWay",
        Some(p_value) if p_value < ALPHA && passes_bad => "plainAgNextPassesBad",
        Some(p_value) if p_value < ALPHA => "plainAgNextFailsGood",
        Some(_) => "plainAgNextOk",
        None if bias == 0.0 => "plainAgNextOk",
        None => "plainAgNextUntested",
    }));
    // The details.
    details.push(m(
        "detailsAgFit",
        &[
            ("points", count(points)),
            ("inner", count(inner)),
            ("a", num("sig6", f(&value["intercept"]).unwrap_or(f64::NAN))),
            ("b", num("sig6", f(&value["slope"]).unwrap_or(f64::NAN))),
            ("r2", num("fixed2", 100.0 * r2.unwrap_or(f64::NAN))),
        ],
    ));
    details.push(m(
        "detailsAgBias",
        &[
            ("limit", at(limit)),
            ("switch", at(switch)),
            ("bias", sig(bias)),
            ("at995", at(at995)),
            ("at005", at(at005)),
            ("pre", sig(pre)),
            ("repeat", sig(repeat)),
            ("atLimit", num("fixed4", at_limit)),
        ],
    ));
    let df = count(f(&test["df"]).unwrap_or(f64::NAN));
    let t = num("fixed3", f(&test["t"]).unwrap_or(f64::NAN));
    let pv = super::p_shown(test_p.unwrap_or(f64::NAN));
    details.push(match (test["method"].as_str(), meta["method"].as_str()) {
        (Some("aiag"), _) => m("detailsAgAiag", &[("t", t), ("df", df), ("p", pv)]),
        (Some(_), _) => m(
            "detailsAgRegression",
            &[("t", t), ("df", df), ("s", num("sig4", f(&value["s"]).unwrap_or(f64::NAN))), ("points", count(points)), ("p", pv)],
        ),
        (None, Some("aiag")) => m("detailsAgNotReady", &[("inner", count(inner)), ("points", count(points))]),
        (None, _) => p("detailsAgNoScatter"),
    });
    details.push(p("detailsAgReference"));
    (plain, details)
}
