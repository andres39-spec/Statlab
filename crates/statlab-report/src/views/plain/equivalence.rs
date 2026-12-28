//! In plain words and The details for the equivalence tests (P2g): 1-sample, 2-sample, paired and
//! 2×2 crossover, each by two one-sided t tests. The reader writes them into the saved result.

use serde_json::Value;

use super::{alpha_of, chance, cutoff, join, m, num, p, p_detail, p_value, share};

words! {
    plainEqSubjectOne: "the gap between the true average of {name} and the target {target}", "la diferencia entre el promedio verdadero de {name} y el objetivo {target}";
    plainEqSubjectGap: "the true gap between the averages of {a} and {b} ({a} minus {b})", "la diferencia verdadera entre los promedios de {a} y {b} ({a} menos {b})";
    plainEqSubjectRatio: "the true ratio of the averages of {a} and {b} ({a} divided by {b})", "la razón verdadera de los promedios de {a} y {b} ({a} entre {b})";
    plainEqSubjectPairedGap: "the true average gap between {a} and {b} on the same items ({a} minus {b})", "la diferencia promedio verdadera entre {a} y {b} en los mismos elementos ({a} menos {b})";
    plainEqSubjectPairedRatio: "the true ratio of the averages of {a} and {b} on the same items ({a} divided by {b})", "la razón verdadera de los promedios de {a} y {b} en los mismos elementos ({a} entre {b})";
    plainEqAskBetween: "You asked whether {subject} stays between {lower} and {upper}: close enough that the difference does not matter.", "Preguntaste si {subject} se queda entre {lower} y {upper}: tan cerca que la diferencia no importe.";
    plainEqAskGreater: "You asked whether {subject} stays above {lower}: not worse by more than you allow.", "Preguntaste si {subject} se queda por encima de {lower}: no peor de lo que permites.";
    plainEqAskLess: "You asked whether {subject} stays below {upper}: not higher by more than you allow.", "Preguntaste si {subject} se queda por debajo de {upper}: no más alto de lo que permites.";
    plainEqTurn: "This turns the usual question round: instead of asking whether there is a gap at all, it asks whether any gap is small enough not to matter.", "Esto le da la vuelta a la pregunta de siempre: en lugar de preguntar si hay alguna diferencia, pregunta si la diferencia es tan chica que no importa.";
    plainEqSeenBoth: "The data put it at {estimate}, and counting everything the process makes, not only what you measured, it is likely between {lower} and {upper}.", "Los datos la ponen en {estimate}, y contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que esté entre {lower} y {upper}.";
    plainEqSeenAtLeast: "The data put it at {estimate}, and counting everything the process makes, not only what you measured, it is likely at least {lower}.", "Los datos la ponen en {estimate}, y contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que sea por lo menos {lower}.";
    plainEqSeenAtMost: "The data put it at {estimate}, and counting everything the process makes, not only what you measured, it is likely at most {upper}.", "Los datos la ponen en {estimate}, y contando todo lo que hace el proceso, y no solo lo que mediste, lo más probable es que no pase de {upper}.";
    plainEqLikely: "Likely here means {level} confidence: a range worked out this way catches the true value for {share} samples.", "Lo más probable quiere decir aquí {level} de confianza: un rango calculado así atrapa el valor verdadero en {share} muestras.";
    plainEqShownBetween: "The answer is yes: that whole range sits inside your limits, so the two can be called equivalent.", "La respuesta es sí: todo ese rango queda dentro de tus límites, así que se pueden llamar equivalentes.";
    plainEqShownGreater: "The answer is yes: that whole range sits above {lower}.", "La respuesta es sí: todo ese rango queda por encima de {lower}.";
    plainEqShownLess: "The answer is yes: that whole range sits below {upper}.", "La respuesta es sí: todo ese rango queda por debajo de {upper}.";
    plainEqNotShown: "These data can't show it: the likely range reaches outside your limits. That does not mean the gap is too big; only that these data can't rule it out.", "Estos datos no alcanzan para mostrarlo: el rango probable se sale de tus límites. Eso no quiere decir que la diferencia sea demasiado grande; solo que estos datos no pueden descartarlo.";
    plainEqBeyond: "The answer is no: the data give good reason to conclude that the gap goes past your limit, so measuring more will not make it fit.", "La respuesta es no: los datos dan buenas razones para concluir que la diferencia pasa de tu límite, así que medir más no hará que quepa.";
    plainEqNextBeyond: "Next: look for what causes the gap and fix it; widen the limits only if a gap this size truly does not matter.", "Siguiente paso: busca qué causa la diferencia y corrígelo; amplía los límites solo si una diferencia de ese tamaño de verdad no importa.";
    plainEqHowSure: "The p-value is the chance of a result this close from luck alone, if the true value sat right at the edge of your limits. Here it is {p}, so luck alone would give it {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de un resultado así de cercano solo por azar, si el valor verdadero estuviera justo en la orilla de tus límites. Aquí es {p}, así que el puro azar lo daría {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainEqLeans: "The answer assumes each value was measured on its own and that averages follow a bell-shaped curve, most values near the middle and fewer far from it, which holds for most data once there are about 30 values.", "La respuesta supone que cada valor se midió por separado y que los promedios siguen una curva en forma de campana, la mayoría de los valores cerca del centro y menos lejos de él, lo que se cumple con casi cualquier dato desde unos 30 valores.";
    plainEqCrossoverLeans: "In a crossover, it also assumes the first treatment does not linger into the second period; the table of effects checks that.", "En un diseño cruzado, también supone que el primer tratamiento no se arrastra al segundo periodo; la tabla de efectos lo revisa.";
    plainEqNextShown: "Next: you can treat them as interchangeable within your limits; keep checking that it stays so.", "Siguiente paso: puedes tratarlos como intercambiables dentro de tus límites; sigue revisando que así se mantenga.";
    plainEqNextNotShown: "Next: measure more; with more values the range narrows and may fit inside your limits.", "Siguiente paso: mide más; con más valores el rango se angosta y puede caber dentro de tus límites.";
    plainEqNoTest: "There are too few values to test.", "Hay muy pocos valores para hacer la prueba.";

    detailsEqTost: "Schuirmann's two one-sided tests: for each limit, t = (estimate − limit)/SE with SE = {se} and {df} degrees of freedom; {tests}. The larger p-value, {p}, is compared with α = {alpha}.", "Las dos pruebas unilaterales de Schuirmann: para cada límite, t = (estimación − límite)/EE con EE = {se} y {df} grados de libertad; {tests}. El valor p mayor, {p}, se compara con α = {alpha}.";
    detailsEqTostOne: "Schuirmann's one-sided test: t = (estimate − limit)/SE with SE = {se} and {df} degrees of freedom; {tests}, compared with α = {alpha}.", "La prueba unilateral de Schuirmann: t = (estimación − límite)/EE con EE = {se} y {df} grados de libertad; {tests}, comparado con α = {alpha}.";
    detailsEqTestLimit: "against {limit}, t = {t} and p = {p}", "contra {limit}, t = {t} y p = {p}";
    detailsEqInterval: "The {level} interval for equivalence is Berger and Hsu's [min(C, D_L), max(C, D_U)] = [{lower}, {upper}], where [C, D] is the {level2} interval, [{lower2}, {upper2}].", "El intervalo de {level} para la equivalencia es el de Berger y Hsu [min(C, D_L), max(C, D_U)] = [{lower}, {upper}], donde [C, D] es el intervalo de {level2}, [{lower2}, {upper2}].";
    detailsEqFieller: "The ratio is tested by Fieller's method: each limit θ makes a test of the mean of x − θy, so no log transformation is needed.", "La razón se prueba por el método de Fieller: cada límite θ da una prueba de la media de x − θy, así que no hace falta transformar con logaritmos.";
    detailsEqLog: "The ratio is tested on the logarithms of the values: the difference of their means, and the limits as ln(limit), and the results exponentiated back.", "La razón se prueba con los logaritmos de los valores: la diferencia de sus medias, y los límites como ln(límite), y los resultados se regresan con la exponencial.";
    detailsEqCrossover: "The 2×2 crossover works on each subject's half difference between periods: the treatment effect is the difference of the two sequences' mean half differences; the period effect is {period} (p = {pp}) and the carryover test's p = {pc}.", "El diseño cruzado de 2×2 trabaja con la media diferencia de cada sujeto entre periodos: el efecto del tratamiento es la diferencia de las medias de las dos secuencias; el efecto del periodo es {period} (p = {pp}) y el p de la prueba de arrastre es {pc}.";
    detailsEqReference: "Assumes independent observations and approximately normal means. Reference: Schuirmann (1987), Journal of Pharmacokinetics and Biopharmaceutics 15, 657–680; Berger and Hsu (1996), Statistical Science 11, 283–319; Chow and Liu, Design and Analysis of Bioavailability and Bioequivalence Studies, 3rd ed.", "Supone observaciones independientes y medias aproximadamente normales. Referencia: Schuirmann (1987), Journal of Pharmacokinetics and Biopharmaceutics 15, 657–680; Berger y Hsu (1996), Statistical Science 11, 283–319; Chow y Liu, Design and Analysis of Bioavailability and Bioequivalence Studies, 3.ª ed.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// In plain words and The details of an equivalence test.
pub fn equivalence_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let test = meta["test"].as_str().unwrap_or("one-sample");
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let alpha = alpha_of(level);
    let hypothesis = meta["hypothesis"].as_str().unwrap_or("between");
    let form = meta["form"].as_str().unwrap_or("difference");
    let ratio = form != "difference" && test != "one-sample";
    let format = if ratio { "fixed4" } else { "stat" };
    let names: Vec<Value> = meta["names"].as_array().cloned().unwrap_or_default();
    let named = |index: usize, fallback: &str| names.get(index).filter(|name| name.is_string()).cloned().unwrap_or_else(|| p(fallback));
    let treatments = meta["treatments"].as_array().cloned().unwrap_or_default();
    let subject = match test {
        "one-sample" => m("plainEqSubjectOne", &[("name", named(0, "testSample")), ("target", n("number", &meta["target"]))]),
        "crossover" => {
            let (reference, tested) =
                (treatments.first().cloned().unwrap_or(Value::Null), treatments.get(1).cloned().unwrap_or(Value::Null));
            m(if ratio { "plainEqSubjectRatio" } else { "plainEqSubjectGap" }, &[("a", tested), ("b", reference)])
        }
        "paired" => m(
            if ratio { "plainEqSubjectPairedRatio" } else { "plainEqSubjectPairedGap" },
            &[("a", named(0, "eqTest")), ("b", named(1, "eqReference"))],
        ),
        _ => {
            m(if ratio { "plainEqSubjectRatio" } else { "plainEqSubjectGap" }, &[("a", named(0, "eqTest")), ("b", named(1, "eqReference"))])
        }
    };
    let limit = |v: &Value| num("sig6", v.as_f64().unwrap_or(f64::NAN));
    let (lower_limit, upper_limit) = (limit(&value["lowerLimit"]), limit(&value["upperLimit"]));
    let mut opening = vec![match hypothesis {
        "greater" => m("plainEqAskGreater", &[("subject", subject.clone()), ("lower", lower_limit.clone())]),
        "less" => m("plainEqAskLess", &[("subject", subject.clone()), ("upper", upper_limit.clone())]),
        _ => m("plainEqAskBetween", &[("subject", subject.clone()), ("lower", lower_limit.clone()), ("upper", upper_limit.clone())]),
    }];
    opening.push(p("plainEqTurn"));
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let estimate = n(format, &value["estimate"]);
    let (lower, upper) = (value["lower"].as_f64(), value["upper"].as_f64());
    let seen = match (lower, upper) {
        (Some(lower), Some(upper)) => {
            Some(m("plainEqSeenBoth", &[("estimate", estimate.clone()), ("lower", num(format, lower)), ("upper", num(format, upper))]))
        }
        (Some(lower), None) => Some(m("plainEqSeenAtLeast", &[("estimate", estimate.clone()), ("lower", num(format, lower))])),
        (None, Some(upper)) => Some(m("plainEqSeenAtMost", &[("estimate", estimate.clone()), ("upper", num(format, upper))])),
        _ => None,
    };
    let shown = value["p"].as_f64().map(|pv| pv < alpha);
    // A test at a limit with p above 1 − α: the data put the value past that limit, not merely
    // short of showing it inside (M4 review).
    let beyond = shown == Some(false)
        && value["tests"].as_array().into_iter().flatten().any(|row| row["p"].as_f64().is_some_and(|pl| pl > 1.0 - alpha));
    plain.push(join(opening));
    match (seen, value["p"].as_f64()) {
        (Some(seen), Some(pv)) => {
            plain.push(join(vec![
                seen,
                m("plainEqLikely", &[("level", num("percent", level)), ("share", share(level))]),
                match (pv < alpha, hypothesis) {
                    (true, "greater") => m("plainEqShownGreater", &[("lower", lower_limit.clone())]),
                    (true, "less") => m("plainEqShownLess", &[("upper", upper_limit.clone())]),
                    (true, _) => p("plainEqShownBetween"),
                    (false, _) if beyond => p("plainEqBeyond"),
                    (false, _) => p("plainEqNotShown"),
                },
            ]));
            plain.push(m("plainEqHowSure", &[("p", p_value(pv)), ("chance", chance(pv)), ("cutoff", cutoff(alpha))]));
        }
        _ => plain.push(p("plainEqNoTest")),
    }
    let mut leans = vec![p("plainEqLeans")];
    if test == "crossover" {
        leans.push(p("plainEqCrossoverLeans"));
    }
    plain.push(join(leans));
    plain.push(p(if shown == Some(true) {
        "plainEqNextShown"
    } else if beyond {
        "plainEqNextBeyond"
    } else {
        "plainEqNextNotShown"
    }));

    // The details.
    let tests: Vec<Value> = value["tests"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            m(
                "detailsEqTestLimit",
                &[("limit", limit(&row["limit"])), ("t", n("fixed3", &row["t"])), ("p", p_detail(row["p"].as_f64(), level))],
            )
        })
        .collect();
    let one = tests.len() == 1;
    details.push(m(
        if one { "detailsEqTostOne" } else { "detailsEqTost" },
        &[
            ("se", n("stat", &value["se"])),
            ("df", n("df", &value["df"])),
            ("tests", if one { tests[0].clone() } else { super::list(tests) }),
            ("p", p_detail(value["p"].as_f64(), level)),
            ("alpha", num("number", alpha)),
        ],
    ));
    if hypothesis == "between" {
        details.push(m(
            "detailsEqInterval",
            &[
                ("level", num("percent", level)),
                ("level2", num("percent", 1.0 - 2.0 * alpha)),
                ("lower", n(format, &value["lower"])),
                ("upper", n(format, &value["upper"])),
                ("lower2", n(format, &value["lower2"])),
                ("upper2", n(format, &value["upper2"])),
            ],
        ));
    }
    if ratio {
        details.push(p(if form == "log" { "detailsEqLog" } else { "detailsEqFieller" }));
    }
    if test == "crossover" {
        details.push(m(
            "detailsEqCrossover",
            &[
                ("period", n("stat", &value["period"]["estimate"])),
                ("pp", p_detail(value["period"]["p"].as_f64(), level)),
                ("pc", p_detail(value["carryover"]["p"].as_f64(), level)),
            ],
        ));
    }
    details.push(p("detailsEqReference"));
    (plain, details)
}
